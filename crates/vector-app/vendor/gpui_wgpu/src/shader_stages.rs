//! Every shader stage as a module of its own, read and cut out on spare cores while the app
//! starts. Given the whole WGSL, wgpu copies, trims and checks all of it again for each stage.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock, PoisonError};

#[cfg(not(target_family = "wasm"))]
pub use ahead::read_shaders_ahead;

/// One source's stages, each as wgpu wants it.
pub(crate) struct Stages<'a> {
    device: &'a wgpu::Device,
    wgsl: &'static str,
    #[cfg(not(target_family = "wasm"))]
    ahead: Option<std::sync::Arc<ahead::Reading>>,
    made: Mutex<HashMap<String, wgpu::ShaderModule>>,
    whole: OnceLock<wgpu::ShaderModule>,
}

impl<'a> Stages<'a> {
    pub(crate) fn new(device: &'a wgpu::Device, wgsl: &'static str) -> Self {
        Self {
            device,
            wgsl,
            #[cfg(not(target_family = "wasm"))]
            ahead: ahead::of(wgsl),
            made: Mutex::default(),
            whole: OnceLock::new(),
        }
    }

    /// The module holding `entry`: its own if that was read ahead, else the whole source's.
    pub(crate) fn module(&self, entry: &str) -> wgpu::ShaderModule {
        let made = || self.made.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(module) = made().get(entry) {
            return module.clone();
        }
        #[cfg(not(target_family = "wasm"))]
        if let Some(stage) = self.ahead.as_ref().and_then(|a| a.take(entry)) {
            let module = self.make(entry, wgpu::ShaderSource::Naga(std::borrow::Cow::Owned(stage)));
            made().insert(entry.into(), module.clone());
            return module;
        }
        self.whole.get_or_init(|| self.make("gpui_shaders", wgpu::ShaderSource::Wgsl(self.wgsl.into()))).clone()
    }

    fn make(&self, label: &str, source: wgpu::ShaderSource<'_>) -> wgpu::ShaderModule {
        self.device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some(label), source })
    }
}

/// `names`' stages of `wgsl`: kept from the start, or read and cut out here and now. GL compiles
/// all a module holds, used or not.
#[cfg(not(target_family = "wasm"))]
pub(crate) fn cut<const N: usize>(wgsl: &str, names: [&str; N]) -> Option<[wgpu::naga::Module; N]> {
    if let Some(kept) = ahead::kept(wgsl, &names) {
        return kept.try_into().ok();
    }
    let whole = wgpu::naga::front::wgsl::parse_str(wgsl).ok()?;
    let stages = names.map(|name| {
        let stage = whole.entry_points.iter().find(|e| e.name == name)?.stage;
        Some(ahead::only(&whole, stage, name))
    });
    stages.iter().all(Option::is_some).then(|| stages.map(Option::unwrap))
}

/// Lets go of what the first renderer had no use for.
pub(crate) fn finish() {
    #[cfg(not(target_family = "wasm"))]
    ahead::finish();
}

#[cfg(not(target_family = "wasm"))]
mod ahead {
    use crate::{gl_quads, wgpu_renderer};
    use std::collections::HashMap;
    use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
    use wgpu::naga;

    /// The stages of one source, filled in by the thread that reads it.
    #[derive(Default)]
    pub(super) struct Reading {
        state: Mutex<State>,
        changed: Condvar,
    }

    #[derive(Default)]
    struct State {
        stages: HashMap<String, naga::Module>,
        /// No more are coming, or none are wanted any more.
        over: bool,
    }

    impl Reading {
        fn state(&self) -> MutexGuard<'_, State> {
            self.state.lock().unwrap_or_else(PoisonError::into_inner)
        }

        fn end(&self) {
            let mut state = self.state();
            state.over = true;
            state.stages.clear();
            drop(state);
            self.changed.notify_all();
        }

        /// `name`, waited for while it may still come.
        pub(super) fn take(&self, name: &str) -> Option<naga::Module> {
            let mut state = self.state();
            loop {
                if let Some(module) = state.stages.remove(name) {
                    return Some(module);
                }
                if state.over {
                    return None;
                }
                state = self.changed.wait(state).unwrap_or_else(PoisonError::into_inner);
            }
        }

        fn read(&self, wgsl: &'static str, first: &str, rest: bool) {
            let Ok(whole) = naga::front::wgsl::parse_str(wgsl) else { return };
            let mut stages: Vec<_> = whole.entry_points.iter().map(|e| (e.stage, e.name.clone())).collect();
            stages.retain(|(_, name)| rest || name.contains(first));
            stages.sort_by_key(|(_, name)| !name.contains(first));
            for (stage, name) in stages {
                let late = wgsl == wgpu_renderer::STORAGE_BUFFER_SHADERS && wgpu_renderer::LATE_STAGES.contains(&name.as_str());
                let over = self.state().over;
                if over && !late {
                    continue;
                }
                let module = only(&whole, stage, &name);
                if late {
                    LATE.lock().unwrap_or_else(PoisonError::into_inner).push((wgsl, name.clone(), module.clone()));
                }
                if over {
                    continue;
                }
                self.state().stages.insert(name, module);
                self.changed.notify_all();
            }
        }
    }

    /// `whole` down to what one entry point uses.
    pub(super) fn only(whole: &naga::Module, stage: naga::ShaderStage, name: &str) -> naga::Module {
        let mut module = whole.clone();
        module.entry_points.retain(|e| e.stage == stage && e.name == name);
        naga::compact::compact(&mut module, naga::compact::KeepUnused::No);
        module
    }

    /// Marks a source read to its end however its thread leaves.
    struct EndOfReading(Arc<Reading>);

    impl Drop for EndOfReading {
        fn drop(&mut self) {
            self.0.state().over = true;
            self.0.changed.notify_all();
        }
    }

    /// Stages of pipelines built after the start, whose first use may not wait for a whole source
    /// to be read again.
    static LATE: Mutex<Vec<(&'static str, String, naga::Module)>> = Mutex::new(Vec::new());

    /// `names`' stages if all were kept, which lets go of them.
    pub(super) fn kept(wgsl: &str, names: &[&str]) -> Option<Vec<naga::Module>> {
        let mut late = LATE.lock().unwrap_or_else(PoisonError::into_inner);
        let at = |late: &Vec<(&str, String, _)>, name: &str| late.iter().position(|(s, n, _)| n == name && *s == wgsl);
        if !names.iter().all(|name| at(&late, name).is_some()) {
            return None;
        }
        names.iter().map(|name| at(&late, name).map(|i| late.swap_remove(i).2)).collect()
    }

    static READING: Mutex<Vec<(&'static str, Arc<Reading>)>> = Mutex::new(Vec::new());

    fn reading() -> MutexGuard<'static, Vec<(&'static str, Arc<Reading>)>> {
        READING.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Starts on what this system's first renderer most likely draws with.
    pub fn read_shaders_ahead() {
        // The stages a GL renderer takes from `PLAIN_SHADERS` come first; Vulkan takes them all.
        let mut sources = vec![(wgpu_renderer::PLAIN_SHADERS, "plain", true)];
        if cfg!(target_os = "android") {
            sources.push((wgpu_renderer::STORAGE_BUFFER_SHADERS, "quad", true));
            if gl_quads::remembers() {
                sources.push((gl_quads::LEAN_SHADERS, "quad", false));
            }
        } else {
            sources.push((wgpu_renderer::SUBPIXEL_SHADERS, "subpixel", false));
        }
        for (wgsl, first, rest) in sources {
            let ahead = Arc::new(Reading::default());
            let end = EndOfReading(ahead.clone());
            let read = std::thread::Builder::new().name("shaders".into()).spawn(move || end.0.read(wgsl, first, rest));
            if read.is_ok() {
                reading().push((wgsl, ahead));
            }
        }
    }

    pub(super) fn of(wgsl: &str) -> Option<Arc<Reading>> {
        reading().iter().find(|(s, _)| *s == wgsl).map(|(_, r)| r.clone())
    }

    pub(super) fn finish() {
        for (_, ahead) in reading().drain(..) {
            ahead.end();
        }
    }
}
