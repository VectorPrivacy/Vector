//! Vector Web's encode threads: std can't start any there, so a pool of Web Workers runs them.

use std::sync::OnceLock;

static POOL: OnceLock<Option<rayon::ThreadPool>> = OnceLock::new();

pub fn install() {
    vector_jxl::set_spread(spread);
}

/// The page's own thread may not wait on others, so an encode there runs alone.
fn pool() -> Option<&'static rayon::ThreadPool> {
    if !wasm_thread::is_web_worker_thread() {
        return None;
    }
    let build = || {
        rayon::ThreadPoolBuilder::new()
            .num_threads(super::threads())
            .spawn_handler(|thread| {
                wasm_thread::Builder::new().name("jxl".into()).spawn(move || thread.run())?;
                Ok(())
            })
            .build()
            .inspect_err(|e| log::warn!("jxl workers: {e}"))
            .ok()
    };
    POOL.get_or_init(build).as_ref()
}

fn spread(extra: usize, work: &(dyn Fn() + Sync)) {
    match pool() {
        Some(pool) => pool.scope(|s| {
            for _ in 0..extra {
                s.spawn(|_| work());
            }
            work();
        }),
        None => work(),
    }
}
