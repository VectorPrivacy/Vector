#[cfg(feature = "profiler")]
use crate::DebugFrameOverlayMode;
#[cfg(any(feature = "inspector", debug_assertions))]
use crate::Inspector;
#[cfg(feature = "profiler")]
use crate::profiler;
use crate::subscription::SingleSubscriberSet;
use crate::taffy::TaffyLayoutEngine;
use crate::{
    Action, AtlasKey, AtlasTextureId, ImageId, AnyDrag, AnyElement, AnyImageCache, AnyTooltip, AnyView, App, AppContext, Arena, Asset,
    AsyncWindowContext, AtlasTile, AvailableSpace, Background, BorderStyle, Bounds, BoxShadow,
    Capslock, Context, Corners, CursorHideMode, CursorStyle, Decorations, DevicePixels,
    DispatchActionListener, DispatchNodeId, DispatchTree, DisplayId, Edges, Effect, Entity,
    EntityId, EventEmitter, FileDropEvent, FontId, Global, GlobalElementId, GlyphId, GpuSpecs,
    Hsla, InputHandler, InputPreference, IsZero, KeyBinding, KeyContext, KeyDownEvent, KeyEvent,
    Keystroke, KeystrokeEvent, LayoutId, MediaLayer, LineLayoutIndex, Modifiers, ModifiersChangedEvent,
    MonochromeSprite, MouseButton, MouseEvent, MouseMoveEvent, MouseUpEvent, Path, Pixels,
    PlatformAtlas, PlatformDisplay, PlatformInput, PlatformInputHandler, PlatformWindow, Point,
    PolychromeSprite, Priority, PromptButton, PromptLevel, Quad, Render, RenderGlyphParams,
    RenderImage, RenderImageParams, RenderSvgParams, Replay, ResizeEdge, SMOOTH_SVG_SCALE_FACTOR,
    SUBPIXEL_VARIANTS_X, SUBPIXEL_VARIANTS_Y, ScaledPixels, Scene, Shadow, SharedString, Size, SoftShadows,
    StrikethroughStyle, Style, SubpixelSprite, Subscription, SystemWindowTab,
    SystemWindowTabController, TabStopMap, Task, TextInputConfiguration, TextInputStateChange,
    TextRenderingMode, TextStyle, TextStyleRefinement, ThermalState, TransformationMatrix,
    Underline, UnderlineStyle, WindowAppearance, WindowBackgroundAppearance, WindowBounds,
    WindowControls, WindowDecorations, WindowInsets, WindowOptions, WindowParams, WindowTextSystem,
    WindowVisibility, point, prelude::*, px, rems, size, transparent_black,
};

use crate::scene::Look;
use crate::gestures::{GestureTuning, RecognizedTouchGesture, TouchGestureRecognizer};
use crate::interactive::TouchEvent;
use anyhow::{Context as _, Result, anyhow};
use collections::{FxHashMap, FxHashSet};
use derive_more::{Deref, DerefMut};
use futures::channel::oneshot;
use gpui_util::post_inc;
use gpui_util::{ResultExt, measure};
use itertools::FoldWhile::{Continue, Done};
use itertools::Itertools;
#[cfg(any(target_os = "macos", target_os = "ios"))]
use objc2_core_foundation::CFRetained;
#[cfg(any(target_os = "macos", target_os = "ios"))]
use objc2_core_video::CVPixelBuffer;
use parking_lot::{RwLock, RwLockUpgradableReadGuard};
use raw_window_handle::{HandleError, HasDisplayHandle, HasWindowHandle};
use refineable::Refineable;
use scheduler::Instant;
use slotmap::SlotMap;
use smallvec::SmallVec;
use std::{
    any::{Any, TypeId},
    borrow::Cow,
    cell::{Cell, RefCell},
    cmp,
    fmt::{Debug, Display},
    hash::{Hash, Hasher},
    marker::PhantomData,
    mem,
    ops::Range,
    rc::Rc,
    sync::{
        Arc, Weak,
        atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst},
    },
    thread::AccessError,
    time::Duration,
};
use uuid::Uuid;

pub(crate) mod a11y;
mod prompts;

pub use a11y::{A11ySubtreeBuilder, a11y_building};

use self::a11y::A11y;
use self::a11y::ROOT_NODE_ID;
use crate::util::{
    atomic_incr_if_not_zero, ceil_to_device_pixel, floor_to_device_pixel, round_half_toward_zero,
    round_half_toward_zero_f64, round_stroke_to_device_pixel, round_to_device_pixel,
};
pub use prompts::*;

/// Deferred draws marked [`crate::Deferred::overlay`] paint into a layer of their own above the
/// compositor's pictures, where the platform has one (`VECTOR_OVERLAY_LAYER=0`: in the window's
/// drawing): a tooltip over an animated picture then leaves it on its layer.
static OVERLAY_LAYER: std::sync::LazyLock<bool> =
    std::sync::LazyLock::new(|| std::env::var_os("VECTOR_OVERLAY_LAYER").is_none_or(|v| v != "0"));

/// Overlays painted by the window all the same, for a dev build to compare the two.
static OVERLAY_HELD_OFF: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Off, overlay draws paint in the window's own scene, as where the platform has no layer.
pub fn set_overlay_layer(on: bool) {
    OVERLAY_HELD_OFF.store(!on, std::sync::atomic::Ordering::Relaxed);
}

/// Whether overlay draws may go in a layer of their own: off, an element that defers only to
/// reach the overlay can paint in place instead.
pub fn overlay_layer_enabled() -> bool {
    *OVERLAY_LAYER && !OVERLAY_HELD_OFF.load(std::sync::atomic::Ordering::Relaxed)
}

/// Animations stepping on screen force a full draw every 30 s only with
/// `VECTOR_REST_FULL_DRAW=1`: the caches' sweeps count a stepped picture as on screen instead.
static REST_FULL_DRAW: std::sync::LazyLock<bool> =
    std::sync::LazyLock::new(|| std::env::var_os("VECTOR_REST_FULL_DRAW").is_some_and(|v| v == "1"));

/// Default window size used when no explicit size is provided.
pub const DEFAULT_WINDOW_SIZE: Size<Pixels> = size(px(1536.), px(1095.));

/// A 6:5 aspect ratio minimum window size to be used for functional,
/// additional-to-main-Zed windows, like the settings and rules library windows.
pub const DEFAULT_ADDITIONAL_WINDOW_SIZE: Size<Pixels> = Size {
    width: Pixels(900.),
    height: Pixels(750.),
};

/// Represents the two different phases when dispatching events.
#[derive(Default, Copy, Clone, Debug, Eq, PartialEq)]
pub enum DispatchPhase {
    /// After the capture phase comes the bubble phase, in which mouse event listeners are
    /// invoked front to back and keyboard event listeners are invoked from the focused element
    /// to the root of the element tree. This is the phase you'll most commonly want to use when
    /// registering event listeners.
    #[default]
    Bubble,
    /// During the initial capture phase, mouse event listeners are invoked back to front, and keyboard
    /// listeners are invoked from the root of the tree downward toward the focused element. This phase
    /// is used for special purposes such as clearing the "pressed" state for click events. If
    /// you stop event propagation during this phase, you need to know what you're doing. Handlers
    /// outside of the immediate region may rely on detecting non-local events during this phase.
    Capture,
}

impl DispatchPhase {
    /// Returns true if this represents the "bubble" phase.
    #[inline]
    pub fn bubble(self) -> bool {
        self == DispatchPhase::Bubble
    }

    /// Returns true if this represents the "capture" phase.
    #[inline]
    pub fn capture(self) -> bool {
        self == DispatchPhase::Capture
    }
}

struct WindowInvalidatorInner {
    #[cfg(feature = "profiler")]
    pub window_id: WindowId,
    pub dirty: bool,
    pub draw_phase: DrawPhase,
    pub dirty_views: FxHashSet<EntityId>,
    /// The dirty views told their data changed, not only that they moved.
    pub data_views: FxHashSet<EntityId>,
    /// The dirty views told of a change the cached views inside them have no part in.
    pub alone_views: FxHashSet<EntityId>,
    /// The data views told so by something other than their own animation frame.
    pub changed_views: FxHashSet<EntityId>,
    pub update_count: usize,
    #[cfg(feature = "profiler")]
    pub frame_dirty: FrameDirtyAccumulator,
    pub platform_waker: Option<Rc<dyn Fn()>>,
}

/// Per-frame invalidation bookkeeping, drained at draw time and emitted to the
/// frame profiler. Tracks when the current frame first became dirty and how
/// many invalidations were coalesced into it, whenever the profiler is
/// compiled in. Retention of the resulting per-frame records is what
/// `profiler::trace_enabled()` controls, not this measurement.
#[cfg(feature = "profiler")]
#[derive(Default)]
struct FrameDirtyAccumulator {
    dirty_at: Option<Instant>,
    invalidations: u64,
}

#[derive(Clone)]
pub(crate) struct WindowInvalidator {
    inner: Rc<RefCell<WindowInvalidatorInner>>,
}

impl WindowInvalidator {
    pub fn new(#[allow(unused_variables)] window_id: WindowId) -> Self {
        WindowInvalidator {
            inner: Rc::new(RefCell::new(WindowInvalidatorInner {
                #[cfg(feature = "profiler")]
                window_id,
                dirty: true,
                draw_phase: DrawPhase::None,
                dirty_views: FxHashSet::default(),
                data_views: FxHashSet::default(),
                alone_views: FxHashSet::default(),
                changed_views: FxHashSet::default(),
                update_count: 0,
                #[cfg(feature = "profiler")]
                frame_dirty: FrameDirtyAccumulator::default(),
                platform_waker: None,
            })),
        }
    }

    pub fn invalidate_view(&self, entity: EntityId, cx: &mut App) -> bool {
        let mut inner = self.inner.borrow_mut();
        inner.update_count += 1;
        inner.dirty_views.insert(entity);
        if cx.alone_notify {
            inner.alone_views.insert(entity);
            inner.changed_views.insert(entity);
        } else if !cx.motion_notify {
            inner.data_views.insert(entity);
            if !cx.frame_notify {
                inner.changed_views.insert(entity);
            }
        }
        if inner.draw_phase == DrawPhase::None {
            #[cfg(feature = "profiler")]
            let dirty_at = Self::record_frame_dirty(&mut inner);
            let became_dirty = !inner.dirty;
            inner.dirty = true;
            let waker = became_dirty.then(|| inner.platform_waker.clone()).flatten();
            #[cfg(feature = "profiler")]
            let window_id = inner.window_id;
            drop(inner);
            #[cfg(feature = "profiler")]
            if became_dirty {
                profiler::journal::record_frame_pending(window_id, dirty_at);
            }
            cx.push_effect(Effect::Notify { emitter: entity });
            if let Some(waker) = waker {
                waker();
            }
            true
        } else {
            false
        }
    }

    pub fn is_dirty(&self) -> bool {
        self.inner.borrow().dirty
    }

    pub fn set_dirty(&self, dirty: bool) {
        let mut inner = self.inner.borrow_mut();
        let became_dirty = dirty && !inner.dirty;
        inner.dirty = dirty;
        if dirty {
            inner.update_count += 1;
        }
        #[cfg(feature = "profiler")]
        let dirty_at = dirty.then(|| Self::record_frame_dirty(&mut inner));
        let waker = became_dirty.then(|| inner.platform_waker.clone()).flatten();
        #[cfg(feature = "profiler")]
        let window_id = inner.window_id;
        drop(inner);
        #[cfg(feature = "profiler")]
        if became_dirty && let Some(dirty_at) = dirty_at {
            profiler::journal::record_frame_pending(window_id, dirty_at);
        }
        if let Some(waker) = waker {
            waker();
        }
    }

    pub fn set_platform_waker(&self, waker: Option<Rc<dyn Fn()>>) {
        let mut inner = self.inner.borrow_mut();
        inner.platform_waker = waker;
        let waker = inner.dirty.then(|| inner.platform_waker.clone()).flatten();
        drop(inner);
        if let Some(waker) = waker {
            waker();
        }
    }

    /// Wakes the platform's frame-request source so a frame request is
    /// delivered even if the platform stops requesting frames for idle
    /// windows. No-op on platforms without a frame waker.
    pub fn wake_platform(&self) {
        let waker = self.inner.borrow().platform_waker.clone();
        if let Some(waker) = waker {
            waker();
        }
    }

    pub fn set_phase(&self, phase: DrawPhase) {
        self.inner.borrow_mut().draw_phase = phase
    }

    pub fn update_count(&self) -> usize {
        self.inner.borrow().update_count
    }

    #[cfg(feature = "profiler")]
    fn record_frame_dirty(inner: &mut WindowInvalidatorInner) -> Instant {
        let dirty_at = *inner.frame_dirty.dirty_at.get_or_insert_with(Instant::now);
        inner.frame_dirty.invalidations += 1;
        dirty_at
    }

    #[cfg(feature = "profiler")]
    fn take_frame_dirty(&self) -> FrameDirtyAccumulator {
        mem::take(&mut self.inner.borrow_mut().frame_dirty)
    }

    pub fn take_views(&self) -> FxHashSet<EntityId> {
        mem::take(&mut self.inner.borrow_mut().dirty_views)
    }

    pub fn take_data_views(&self) -> FxHashSet<EntityId> {
        mem::take(&mut self.inner.borrow_mut().data_views)
    }

    pub fn take_alone_views(&self) -> FxHashSet<EntityId> {
        mem::take(&mut self.inner.borrow_mut().alone_views)
    }

    pub fn take_changed_views(&self) -> FxHashSet<EntityId> {
        mem::take(&mut self.inner.borrow_mut().changed_views)
    }

    pub fn replace_views(&self, views: FxHashSet<EntityId>) {
        self.inner.borrow_mut().dirty_views = views;
    }

    pub fn not_drawing(&self) -> bool {
        self.inner.borrow().draw_phase == DrawPhase::None
    }

    #[track_caller]
    pub fn painting(&self) -> bool {
        matches!(self.inner.borrow().draw_phase, DrawPhase::Paint)
    }

    #[track_caller]
    pub fn debug_assert_paint(&self) {
        debug_assert!(
            matches!(self.inner.borrow().draw_phase, DrawPhase::Paint),
            "this method can only be called during paint"
        );
    }

    #[track_caller]
    pub fn debug_assert_prepaint(&self) {
        debug_assert!(
            matches!(self.inner.borrow().draw_phase, DrawPhase::Prepaint),
            "this method can only be called during request_layout, or prepaint"
        );
    }

    #[track_caller]
    pub fn debug_assert_paint_or_prepaint(&self) {
        debug_assert!(
            matches!(
                self.inner.borrow().draw_phase,
                DrawPhase::Paint | DrawPhase::Prepaint
            ),
            "this method can only be called during request_layout, prepaint, or paint"
        );
    }
}

type AnyObserver = Box<dyn FnMut(&mut Window, &mut App) -> bool + 'static>;

pub(crate) type AnyWindowFocusListener =
    Box<dyn FnMut(&WindowFocusEvent, &mut Window, &mut App) -> bool + 'static>;

pub(crate) struct WindowFocusEvent {
    pub(crate) previous_focus_path: SmallVec<[FocusId; 8]>,
    pub(crate) current_focus_path: SmallVec<[FocusId; 8]>,
}

impl WindowFocusEvent {
    pub fn is_focus_in(&self, focus_id: FocusId) -> bool {
        !self.previous_focus_path.contains(&focus_id) && self.current_focus_path.contains(&focus_id)
    }

    pub fn is_focus_out(&self, focus_id: FocusId) -> bool {
        self.previous_focus_path.contains(&focus_id) && !self.current_focus_path.contains(&focus_id)
    }
}

/// This is provided when subscribing for `Context::on_focus_out` events.
pub struct FocusOutEvent {
    /// A weak focus handle representing what was blurred.
    pub blurred: WeakFocusHandle,
}

slotmap::new_key_type! {
    /// A globally unique identifier for a focusable element.
    pub struct FocusId;
}

thread_local! {
    /// Fallback arena used when no app-specific arena is active.
    /// In production, each window draw sets CURRENT_ELEMENT_ARENA to the app's arena.
    pub(crate) static ELEMENT_ARENA: RefCell<Arena> = RefCell::new(Arena::new(1024 * 1024));

    /// Points to the current App's element arena during draw operations.
    /// This allows multiple test Apps to have isolated arenas, preventing
    /// cross-session corruption when the scheduler interleaves their tasks.
    static CURRENT_ELEMENT_ARENA: Cell<Option<*const RefCell<Arena>>> = const { Cell::new(None) };
}

/// Whether a window draw is currently in progress on this thread.
///
/// This holds exactly while an `ElementArenaScope` is active: nested scopes
/// restore the previous (still set) arena pointer, so `CURRENT_ELEMENT_ARENA`
/// is `Some` from the outermost draw's start to its end.
///
/// The `on_request_frame` callback uses this to defer draw requests that
/// arrive re-entrantly while a draw is already on the stack (e.g. via nested
/// message pumping in the Windows window procedure), instead of running a
/// nested draw or panicking on the already-borrowed App.
pub(crate) fn draw_in_progress() -> bool {
    CURRENT_ELEMENT_ARENA.with(|current| current.get().is_some())
}

/// Allocates an element in the current arena. Uses the app-specific arena if one
/// is active (during draw), otherwise falls back to the thread-local ELEMENT_ARENA.
#[inline(always)]
pub(crate) fn with_element_arena<R>(callback: impl FnOnce(&mut Arena) -> R) -> R {
    let mut callback = Some(callback);
    let mut result = None;
    let access = with_element_arena_erased(&mut |arena| {
        result = Some(callback.take().expect("arena callback runs once")(arena));
    });
    drop(callback);
    access.expect("cannot access a Thread Local Storage value during or after destruction");
    result.expect("arena callback produces a result")
}

/// Scope guard that sets CURRENT_ELEMENT_ARENA for the duration of a draw
/// operation and tracks the arena's scope depth, so that a nested draw's
/// `ArenaClearNeeded::clear` is deferred rather than freeing memory the outer
/// draw still references (see `Arena::clear`).
///
/// Call [`ElementArenaScope::exit`] with the same arena that was entered to
/// obtain the [`ArenaClearNeeded`] token the draw now owes; requiring `exit`
/// makes it impossible to request a clear before the scope has ended. The
/// scope's teardown — restoring the thread-local and balancing `begin_scope`
/// with `end_scope` — happens in `Drop`, so the arena's scope depth stays
/// balanced on every path, including when a panic unwinds a draw before `exit`
/// is reached. (If teardown lived only in `exit`, such a panic would leave the
/// scope depth permanently elevated and defer every future clear, leaking
/// memory unboundedly.)
pub(crate) struct ElementArenaScope {
    /// The entered arena: compared against the argument in `exit`, and
    /// dereferenced in `Drop` to end its scope (see the SAFETY note there).
    entered: *const RefCell<Arena>,
    previous: Option<*const RefCell<Arena>>,
    exited: bool,
}

impl ElementArenaScope {
    /// Enter a scope where element allocations use the given arena.
    pub(crate) fn enter(arena: &RefCell<Arena>) -> Self {
        arena.borrow_mut().begin_scope();
        let previous = CURRENT_ELEMENT_ARENA.with(|current| {
            let prev = current.get();
            current.set(Some(arena as *const RefCell<Arena>));
            prev
        });
        Self {
            entered: arena as *const RefCell<Arena>,
            previous,
            exited: false,
        }
    }

    /// End the scope: restores the previously-current arena and ends the
    /// arena's clear-deferral scope. Returns the token for the arena clear the
    /// draw now owes; producing it here makes it impossible to request a clear
    /// before the scope has ended (which would be silently deferred forever).
    ///
    /// Panics if passed a different arena than was entered: ending the scope
    /// of the wrong arena would unbalance two arenas' scope depths, allowing
    /// one of them to clear while a draw still references its memory.
    pub(crate) fn exit(mut self, arena: &RefCell<Arena>) -> ArenaClearNeeded {
        assert!(
            std::ptr::eq(self.entered, arena),
            "ElementArenaScope::exit called with a different arena than was entered"
        );
        self.exited = true;
        // Teardown (restoring the thread-local and ending the arena's
        // clear-deferral scope) runs in `Drop`, which fires both here — `self`
        // is dropped as `exit` returns, before the token reaches the caller —
        // and when a panic unwinds the draw before `exit` is reached.
        ArenaClearNeeded::new(arena)
    }
}

impl Drop for ElementArenaScope {
    fn drop(&mut self) {
        // Teardown lives here (rather than in `exit`) so it runs exactly once on
        // every path: `exit` consumes and drops the guard on the normal path,
        // and unwinding drops it on the panic path. Balancing `begin_scope` here
        // keeps the arena's scope depth correct even when a draw panics; if this
        // only happened in `exit`, a panic between `enter` and `exit` would leave
        // the depth elevated and defer every future clear.
        CURRENT_ELEMENT_ARENA.with(|current| {
            current.set(self.previous);
        });
        // SAFETY: `entered` came from a `&RefCell<Arena>` in `enter`, and the
        // arena (owned by the `App` being drawn) outlives this guard on both the
        // normal and unwinding paths, since the guard is a local of the draw.
        unsafe { &*self.entered }.borrow_mut().end_scope();
        if !self.exited && !std::thread::panicking() {
            debug_assert!(false, "ElementArenaScope dropped without calling exit()");
            log::error!(
                "ElementArenaScope dropped without calling exit(); \
                 the arena clear for this draw was never requested"
            );
        }
    }
}

/// Returned when the element arena has been used and so must be cleared before the next draw.
#[must_use]
pub struct ArenaClearNeeded {
    /// Identity of the arena that was drawn into. Only ever compared against
    /// another pointer in `clear`; never dereferenced.
    arena: *const RefCell<Arena>,
}

impl ArenaClearNeeded {
    /// Create a new ArenaClearNeeded token for the App whose arena was drawn
    /// into. Private: the only way to obtain one is [`ElementArenaScope::exit`].
    fn new(arena: &RefCell<Arena>) -> Self {
        Self {
            arena: arena as *const RefCell<Arena>,
        }
    }

    /// Clear the element arena of the App the draw ran against. If an enclosing
    /// draw is still in progress (this draw was nested inside it), the clear is
    /// deferred to the enclosing draw's own `ArenaClearNeeded` so that its live
    /// allocations aren't freed.
    ///
    /// Panics if passed a different App than the draw ran against, since
    /// clearing another App's arena could free memory its draws still
    /// reference.
    pub fn clear(self, cx: &mut App) {
        assert!(
            std::ptr::eq(self.arena, &*cx.element_arena),
            "ArenaClearNeeded::clear called with a different App than the draw ran against"
        );
        RefCell::borrow_mut(&cx.element_arena).clear();
    }
}

/// What a drawing may read of the window itself: a change of one draws again only who read it.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Facts(u8);

impl Facts {
    pub(crate) const FOCUS: Self = Self(1);
    pub(crate) const INSETS: Self = Self(2);
    /// Whether the last input was a key, the mouse or a finger.
    pub(crate) const MODALITY: Self = Self(4);
    /// Read by what shows a tooltip.
    pub(crate) const TOOLTIP: Self = Self(8);

    pub(crate) fn and(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    pub(crate) fn meets(self, other: Self) -> bool {
        self.0 & other.0 != 0
    }
}

#[derive(Default)]
pub(crate) struct FocusMap {
    pub(crate) handles: SlotMap<FocusId, FocusRef>,
    pub(crate) dropped_handles: Vec<FocusId>,
}

pub(crate) struct FocusRef {
    pub(crate) ref_count: AtomicUsize,
    pub(crate) tab_index: isize,
    pub(crate) tab_stop: bool,
}

impl FocusId {
    /// Obtains whether the element associated with this handle is currently focused.
    pub fn is_focused(&self, window: &Window) -> bool {
        window.reads(Facts::FOCUS);
        window.focus == Some(*self)
    }

    /// Obtains whether the element associated with this handle contains the focused
    /// element or is itself focused.
    pub fn contains_focused(&self, window: &Window, cx: &App) -> bool {
        window
            .focused(cx)
            .is_some_and(|focused| self.contains(focused.id, window))
    }

    /// Obtains whether the element associated with this handle is contained within the
    /// focused element or is itself focused.
    pub fn within_focused(&self, window: &Window, cx: &App) -> bool {
        let focused = window.focused(cx);
        focused.is_some_and(|focused| focused.id.contains(*self, window))
    }

    /// Obtains whether this handle contains the given handle in the most recently rendered frame.
    pub(crate) fn contains(&self, other: Self, window: &Window) -> bool {
        window
            .rendered_frame
            .dispatch_tree
            .focus_contains(*self, other)
    }
}

/// A handle which can be used to track and manipulate the focused element in a window.
pub struct FocusHandle {
    pub(crate) id: FocusId,
    handles: Arc<RwLock<FocusMap>>,
    /// The index of this element in the tab order.
    pub tab_index: isize,
    /// Whether this element can be focused by tab navigation.
    pub tab_stop: bool,
}

impl std::fmt::Debug for FocusHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_fmt(format_args!("FocusHandle({:?})", self.id))
    }
}

impl FocusHandle {
    pub(crate) fn new(handles: &Arc<RwLock<FocusMap>>) -> Self {
        let id = handles.write().handles.insert(FocusRef {
            ref_count: AtomicUsize::new(1),
            tab_index: 0,
            tab_stop: false,
        });

        Self {
            id,
            tab_index: 0,
            tab_stop: false,
            handles: handles.clone(),
        }
    }

    pub(crate) fn for_id(id: FocusId, handles: &Arc<RwLock<FocusMap>>) -> Option<Self> {
        let lock = handles.read();
        let focus = lock.handles.get(id)?;
        if atomic_incr_if_not_zero(&focus.ref_count) == 0 {
            return None;
        }
        Some(Self {
            id,
            tab_index: focus.tab_index,
            tab_stop: focus.tab_stop,
            handles: handles.clone(),
        })
    }

    /// Sets the tab index of the element associated with this handle.
    pub fn tab_index(mut self, index: isize) -> Self {
        self.tab_index = index;
        if let Some(focus) = self.handles.write().handles.get_mut(self.id) {
            focus.tab_index = index;
        }
        self
    }

    /// Sets whether the element associated with this handle is a tab stop.
    ///
    /// When `false`, the element will not be included in the tab order.
    pub fn tab_stop(mut self, tab_stop: bool) -> Self {
        self.tab_stop = tab_stop;
        if let Some(focus) = self.handles.write().handles.get_mut(self.id) {
            focus.tab_stop = tab_stop;
        }
        self
    }

    /// Converts this focus handle into a weak variant, which does not prevent it from being released.
    pub fn downgrade(&self) -> WeakFocusHandle {
        WeakFocusHandle {
            id: self.id,
            handles: Arc::downgrade(&self.handles),
        }
    }

    /// Moves the focus to the element associated with this handle.
    pub fn focus(&self, window: &mut Window, cx: &mut App) {
        window.focus(self, cx)
    }

    /// Obtains whether the element associated with this handle is currently focused.
    pub fn is_focused(&self, window: &Window) -> bool {
        self.id.is_focused(window)
    }

    /// Obtains whether the element associated with this handle contains the focused
    /// element or is itself focused.
    pub fn contains_focused(&self, window: &Window, cx: &App) -> bool {
        self.id.contains_focused(window, cx)
    }

    /// Obtains whether the element associated with this handle is contained within the
    /// focused element or is itself focused.
    pub fn within_focused(&self, window: &Window, cx: &mut App) -> bool {
        self.id.within_focused(window, cx)
    }

    /// Obtains whether this handle contains the given handle in the most recently rendered frame.
    pub fn contains(&self, other: &Self, window: &Window) -> bool {
        self.id.contains(other.id, window)
    }

    /// Dispatch an action on the element that rendered this focus handle
    pub fn dispatch_action(&self, action: &dyn Action, window: &mut Window, cx: &mut App) {
        if let Some(node_id) = window
            .rendered_frame
            .dispatch_tree
            .focusable_node_id(self.id)
        {
            window.dispatch_action_on_node(node_id, action, cx)
        }
    }
}

impl Clone for FocusHandle {
    fn clone(&self) -> Self {
        Self::for_id(self.id, &self.handles).unwrap()
    }
}

impl PartialEq for FocusHandle {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl Eq for FocusHandle {}

impl Drop for FocusHandle {
    fn drop(&mut self) {
        let handles = self.handles.upgradable_read();
        let focus = handles.handles.get(self.id).expect("focus handle missing");
        let previous_count = focus.ref_count.fetch_sub(1, SeqCst);
        assert_ne!(previous_count, 0, "over-released focus handle");
        if previous_count == 1 {
            RwLockUpgradableReadGuard::upgrade(handles)
                .dropped_handles
                .push(self.id);
        }
    }
}

/// A weak reference to a focus handle.
#[derive(Clone, Debug)]
pub struct WeakFocusHandle {
    pub(crate) id: FocusId,
    pub(crate) handles: Weak<RwLock<FocusMap>>,
}

impl WeakFocusHandle {
    /// Attempts to upgrade the [WeakFocusHandle] to a [FocusHandle].
    pub fn upgrade(&self) -> Option<FocusHandle> {
        let handles = self.handles.upgrade()?;
        FocusHandle::for_id(self.id, &handles)
    }
}

impl PartialEq for WeakFocusHandle {
    fn eq(&self, other: &WeakFocusHandle) -> bool {
        self.id == other.id
    }
}

impl Eq for WeakFocusHandle {}

impl PartialEq<FocusHandle> for WeakFocusHandle {
    fn eq(&self, other: &FocusHandle) -> bool {
        self.id == other.id
    }
}

impl PartialEq<WeakFocusHandle> for FocusHandle {
    fn eq(&self, other: &WeakFocusHandle) -> bool {
        self.id == other.id
    }
}

/// Focusable allows users of your view to easily
/// focus it (using window.focus_view(cx, view))
pub trait Focusable: 'static {
    /// Returns the focus handle associated with this view.
    fn focus_handle(&self, cx: &App) -> FocusHandle;
}

impl<V: Focusable> Focusable for Entity<V> {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.read(cx).focus_handle(cx)
    }
}

/// ManagedView is a view (like a Modal, Popover, Menu, etc.)
/// where the lifecycle of the view is handled by another view.
pub trait ManagedView: Focusable + EventEmitter<DismissEvent> + Render {}

impl<M: Focusable + EventEmitter<DismissEvent> + Render> ManagedView for M {}

/// Emitted by implementers of [`ManagedView`] to indicate the view should be dismissed, such as when a view is presented as a modal.
pub struct DismissEvent;

type FrameCallback = Box<dyn FnOnce(&mut Window, &mut App)>;

pub(crate) type AnyMouseListener =
    Box<dyn FnMut(&dyn Any, DispatchPhase, &mut Window, &mut App) + 'static>;

/// Which events a mouse listener hears, kept beside it so the others never call it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct Hears(u8);

impl Hears {
    const NOTHING: Self = Self(0);
    const MOVE: u8 = 1;
    /// A move listener that acts only on a change of what lies under the pointer.
    const HOVER: Self = Self(0x80 | Self::MOVE);
    /// A move listener for moves over its own hitbox, one that [follows](Hitbox::follows).
    const OVER: Self = Self(0x40 | Self::MOVE);

    fn of(event: TypeId) -> Self {
        let kinds = [
            TypeId::of::<MouseMoveEvent>(),
            TypeId::of::<crate::MouseDownEvent>(),
            TypeId::of::<MouseUpEvent>(),
            TypeId::of::<crate::ScrollEvent>(),
            TypeId::of::<crate::MouseExitEvent>(),
            TypeId::of::<crate::MousePressureEvent>(),
            TypeId::of::<crate::PinchEvent>(),
            TypeId::of::<FileDropEvent>(),
            TypeId::of::<crate::TouchDragEvent>(),
            TypeId::of::<crate::BackGestureEvent>(),
            TypeId::of::<crate::LongPressEvent>(),
        ];
        let kind = kinds.iter().position(|k| *k == event);
        debug_assert!(kind.is_some(), "a mouse event type no listener would hear");
        Self(kind.map_or(0, |k| k as u8 + 1))
    }

    fn hears(self, event: Self, settled: bool) -> bool {
        self.0 & 0x3f == event.0 && !(settled && self == Self::HOVER)
    }
}

#[derive(Clone)]
pub(crate) struct CursorStyleRequest {
    pub(crate) hitbox_id: Option<HitboxId>,
    pub(crate) style: CursorStyle,
}

#[derive(Default, Eq, PartialEq)]
pub(crate) struct HitTest {
    pub(crate) ids: SmallVec<[HitboxId; 8]>,
    pub(crate) hover_hitbox_count: usize,
}

/// A type of window control area that corresponds to the platform window.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WindowControlArea {
    /// An area that allows dragging of the platform window.
    Drag,
    /// An area that allows closing of the platform window.
    Close,
    /// An area that allows maximizing of the platform window.
    Max,
    /// An area that allows minimizing of the platform window.
    Min,
}

/// An identifier for a [Hitbox] which also includes [HitboxBehavior].
#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
pub struct HitboxId(u64);

#[cfg(feature = "test-support")]
impl HitboxId {
    /// A placeholder HitboxId exclusively for integration testing API's that
    /// need a hitbox but where the value of the hitbox does not matter. The
    /// alternative is to make the Hitbox optional but that complicates the
    /// implementation.
    pub const fn placeholder() -> Self {
        Self(0)
    }
}

impl HitboxId {
    /// Checks if the hitbox with this ID is currently hovered. Returns `false` during keyboard
    /// input modality so that keyboard navigation suppresses hover highlights. Except when handling
    /// `ScrollEvent`, this is typically what you want when determining whether to handle mouse
    /// events or paint hover styles.
    ///
    /// See [`Hitbox::is_hovered`] for details.
    pub fn is_hovered(self, window: &Window) -> bool {
        // If this hitbox has captured the pointer, it's always considered hovered
        if window.captured_hitbox == Some(self) {
            return true;
        }
        // In this order, so only what the pointer is over depends on the kind of input.
        self.hit_test(window) && !window.last_input_was_keyboard()
    }

    /// Checks if the hitbox with this ID is currently hovered, regardless of the last
    /// input modality used.
    ///
    /// See [`HitboxId::is_hovered`] for more details.
    pub(crate) fn is_hovered_ignoring_last_input(self, window: &Window) -> bool {
        // If this hitbox has captured the pointer, it's always considered hovered
        if window.captured_hitbox == Some(self) {
            return true;
        }
        self.hit_test(window)
    }

    fn hit_test(self, window: &Window) -> bool {
        let hit_test = &window.mouse_hit_test;
        for id in hit_test.ids.iter().take(hit_test.hover_hitbox_count) {
            if self == *id {
                return true;
            }
        }
        false
    }

    /// Checks if the hitbox with this ID contains the mouse and should handle scroll events.
    /// Typically this should only be used when handling `ScrollEvent`, and otherwise
    /// `is_hovered` should be used. See the documentation of `Hitbox::is_hovered` for details about
    /// this distinction.
    pub fn should_handle_scroll(self, window: &Window) -> bool {
        window.mouse_hit_test.ids.contains(&self)
    }

    fn next(self) -> HitboxId {
        HitboxId(self.0.wrapping_add(1))
    }
}

/// A rectangular region that potentially blocks hitboxes inserted prior.
/// See [Window::insert_hitbox] for more details.
#[derive(Clone, Debug, Deref)]
pub struct Hitbox {
    /// A unique identifier for the hitbox.
    pub id: HitboxId,
    /// The bounds of the hitbox.
    #[deref]
    pub bounds: Bounds<Pixels>,
    /// The content mask when the hitbox was inserted.
    pub content_mask: ContentMask<Pixels>,
    /// Flags that specify hitbox behavior.
    pub behavior: HitboxBehavior,
    /// Its clip within each keyed subtree it is in, innermost first: a replay of one of them moves
    /// what is inside it and meets it with the clips now around it.
    pub(crate) clips: SmallVec<[Bounds<Pixels>; 2]>,
    /// What it belongs to reads every move of the pointer over it.
    pub(crate) follows: bool,
}

impl Hitbox {
    /// Checks if the hitbox is currently hovered. Returns `false` during keyboard input modality
    /// so that keyboard navigation suppresses hover highlights. Except when handling
    /// `ScrollEvent`, this is typically what you want when determining whether to handle mouse
    /// events or paint hover styles.
    ///
    /// This can return `false` even when the hitbox contains the mouse, if a hitbox in front of
    /// this sets `HitboxBehavior::BlockMouse` (`InteractiveElement::occlude`) or
    /// `HitboxBehavior::BlockMouseExceptScroll` (`InteractiveElement::block_mouse_except_scroll`),
    /// or if the current input modality is keyboard (see [`Window::last_input_was_keyboard`]).
    ///
    /// Handling of `ScrollEvent` should typically use `should_handle_scroll` instead.
    /// Concretely, this is due to use-cases like overlays that cause the elements under to be
    /// non-interactive while still allowing scrolling. More abstractly, this is because
    /// `is_hovered` is about element interactions directly under the mouse - mouse moves, clicks,
    /// hover styling, etc. In contrast, scrolling is about finding the current outer scrollable
    /// container.
    pub fn is_hovered(&self, window: &Window) -> bool {
        self.id.is_hovered(window)
    }

    /// Checks whether this hitbox would be hovered at `position`, regardless of the current input
    /// modality or mouse position.
    pub fn is_hovered_at(&self, position: Point<Pixels>, window: &Window) -> bool {
        let hit_test = window.rendered_frame.hit_test(position);
        hit_test
            .ids
            .iter()
            .take(hit_test.hover_hitbox_count)
            .any(|id| self.id == *id)
    }

    /// Checks if the hitbox contains the mouse and should handle scroll events. Typically this
    /// should only be used when handling `ScrollEvent`, and otherwise `is_hovered` should be
    /// used. See the documentation of `Hitbox::is_hovered` for details about this distinction.
    ///
    /// This can return `false` even when the hitbox contains the mouse, if a hitbox in front of
    /// this sets `HitboxBehavior::BlockMouse` (`InteractiveElement::occlude`).
    pub fn should_handle_scroll(&self, window: &Window) -> bool {
        self.id.should_handle_scroll(window)
    }
}

/// How the hitbox affects mouse behavior.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum HitboxBehavior {
    /// Normal hitbox mouse behavior, doesn't affect mouse handling for other hitboxes.
    #[default]
    Normal,

    /// All hitboxes behind this hitbox will be ignored and so will have `hitbox.is_hovered() ==
    /// false` and `hitbox.should_handle_scroll() == false`. Typically for elements this causes
    /// skipping of all mouse events, hover styles, and tooltips. This flag is set by
    /// [`InteractiveElement::occlude`].
    ///
    /// For mouse handlers that check those hitboxes, this behaves the same as registering a
    /// bubble-phase handler for every mouse event type:
    ///
    /// ```ignore
    /// window.on_mouse_event(move |_: &EveryMouseEventTypeHere, phase, window, cx| {
    ///     if phase == DispatchPhase::Capture && hitbox.is_hovered(window) {
    ///         cx.stop_propagation();
    ///     }
    /// })
    /// ```
    ///
    /// This has effects beyond event handling - any use of hitbox checking, such as hover
    /// styles and tooltips. These other behaviors are the main point of this mechanism. An
    /// alternative might be to not affect mouse event handling - but this would allow
    /// inconsistent UI where clicks and moves interact with elements that are not considered to
    /// be hovered.
    BlockMouse,

    /// All hitboxes behind this hitbox will have `hitbox.is_hovered() == false`, even when
    /// `hitbox.should_handle_scroll() == true`. Typically for elements this causes all mouse
    /// interaction except scroll events to be ignored - see the documentation of
    /// [`Hitbox::is_hovered`] for details. This flag is set by
    /// [`InteractiveElement::block_mouse_except_scroll`].
    ///
    /// For mouse handlers that check those hitboxes, this behaves the same as registering a
    /// bubble-phase handler for every mouse event type **except** `ScrollEvent`:
    ///
    /// ```ignore
    /// window.on_mouse_event(move |_: &EveryMouseEventTypeExceptScroll, phase, window, cx| {
    ///     if phase == DispatchPhase::Bubble && hitbox.should_handle_scroll(window) {
    ///         cx.stop_propagation();
    ///     }
    /// })
    /// ```
    ///
    /// See the documentation of [`Hitbox::is_hovered`] for details of why `ScrollEvent` is
    /// handled differently than other mouse events. If also blocking these scroll events is
    /// desired, then a `cx.stop_propagation()` handler like the one above can be used.
    ///
    /// This has effects beyond event handling - this affects any use of `is_hovered`, such as
    /// hover styles and tooltips. These other behaviors are the main point of this mechanism.
    /// An alternative might be to not affect mouse event handling - but this would allow
    /// inconsistent UI where clicks and moves interact with elements that are not considered to
    /// be hovered.
    BlockMouseExceptScroll,
}

/// An identifier for a tooltip.
#[derive(Copy, Clone, Debug, Default, Eq, PartialEq)]
pub struct TooltipId(usize);

impl TooltipId {
    /// Checks if the tooltip is currently hovered.
    pub fn is_hovered(&self, window: &Window) -> bool {
        window
            .tooltip_bounds
            .as_ref()
            .is_some_and(|tooltip_bounds| {
                tooltip_bounds.id == *self
                    && tooltip_bounds.bounds.contains(&window.mouse_position())
            })
    }
}

pub(crate) struct TooltipBounds {
    id: TooltipId,
    bounds: Bounds<Pixels>,
}

#[derive(Clone)]
pub(crate) struct TooltipRequest {
    id: TooltipId,
    tooltip: AnyTooltip,
}

/// The ids of the elements being drawn, root first, with the hash of every
/// prefix alongside: a [`GlobalElementId`] for the current element is then
/// the ids cloned out and the hash on top of the stack, without walking the
/// path — the ids of every ancestor, string names byte by byte — for each
/// element on every frame.
#[derive(Clone, Default)]
pub(crate) struct ElementIdStack {
    ids: SmallVec<[ElementId; 32]>,
    hashes: SmallVec<[u64; 32]>,
}

impl ElementIdStack {
    pub(crate) fn push(&mut self, id: ElementId) {
        self.hashes.push(crate::extend_path_hash(self.hash(), &id));
        self.ids.push(id);
    }

    pub(crate) fn pop(&mut self) -> Option<ElementId> {
        self.hashes.pop();
        self.ids.pop()
    }

    pub(crate) fn clear(&mut self) {
        self.ids.clear();
        self.hashes.clear();
    }

    /// The hash of the whole path on the stack.
    fn hash(&self) -> u64 {
        self.hashes
            .last()
            .copied()
            .unwrap_or(crate::EMPTY_PATH_HASH)
    }

    pub(crate) fn global_id(&self) -> GlobalElementId {
        GlobalElementId::with_hash(&self.ids, self.hash())
    }
}

impl std::ops::Deref for ElementIdStack {
    type Target = [ElementId];

    fn deref(&self) -> &Self::Target {
        &self.ids
    }
}

pub(crate) enum ScrollParent {
    Div(Bounds<Pixels>, Rc<RefCell<Point<Pixels>>>),
    List,
}

pub(crate) struct DeferredDraw {
    current_view: EntityId,
    /// Its priority, then its place above the deferred draw it was made within, if that one's
    /// priority is no lower: a popup never paints beneath the layer that opened it.
    priority: (usize, usize),
    parent_node: DispatchNodeId,
    element_id_stack: ElementIdStack,
    text_style_stack: Vec<TextStyleRefinement>,
    content_mask: Option<ContentMask<Pixels>>,
    rem_size: Pixels,
    /// The opacity around the deferral point, as CSS opacity reaches every descendant.
    opacity: f32,
    /// Whether the deferral point was drawn without input.
    input_muted: bool,
    /// Whether the deferral point was inside [`Window::with_true_colors`].
    true_colors: bool,
    zoom: Option<(Point<Pixels>, f32)>,
    element: Option<AnyElement>,
    absolute_offset: Point<Pixels>,
    prepaint_range: Range<PrepaintStateIndex>,
    paint_range: Range<PaintIndex>,
    /// The entities the deferred element accessed while it was last drawn, in
    /// any phase, restored when its prepaint is reused.
    accessed_entities: FxHashSet<EntityId>,
    /// Painted into the overlay scene where the frame has one: [`crate::Deferred::overlay`].
    overlay: bool,
    /// Its `paint_range` is in the overlay scene, where a reuse replays it from.
    in_overlay: bool,
}

/// A glow restyled every frame from `level` without a redraw: [`Window::paint_live_shadows`].
#[derive(Clone)]
pub struct LiveShadow {
    pub level: Rc<Cell<f32>>,
    /// The glow's two shadows at a level.
    pub make: Rc<dyn Fn(f32) -> [BoxShadow; 2]>,
}

/// An animated picture as last painted: enough to swap its frame in the scene without a redraw.
#[derive(Clone)]
pub(crate) struct AnimatedSprite {
    pub(crate) data: Arc<RenderImage>,
    /// The frame shown and when it began, shared with the element's own state.
    pub(crate) clock: Rc<Cell<(usize, Option<Instant>)>>,
    /// This copy's frame: copies of one picture share a clock, but each has its own tile.
    pub(crate) shown: usize,
    /// The frame `tile` holds: behind `shown` while a compositor layer shows the picture.
    pub(crate) drawn: usize,
    pub(crate) tile: AtlasTile,
    pub(crate) at: Bounds<ScaledPixels>,
    pub(crate) visible: Bounds<Pixels>,
    pub(crate) image: Bounds<Pixels>,
    /// A picture someone else steps: [`Window::present_live`] shows whatever it holds now.
    pub(crate) live: Option<LiveImage>,
    /// The compositor layer showing it, its sprite hidden from the render.
    pub(crate) media: Option<u64>,
    /// Its layer has fills laid over it, so only an opaque frame may show there.
    pub(crate) covered: bool,
    /// Painted into the overlay scene: [`Frame::overlay`].
    pub(crate) overlay: bool,
}

/// A picture whose owner swaps it for the next one: [`Window::paint_live_image`].
pub type LiveImage = Rc<RefCell<Arc<RenderImage>>>;

/// Where something was drawn, and what to tell of it; see [`Window::place`].
pub(crate) type Place = (Bounds<Pixels>, Rc<dyn Fn(Bounds<Pixels>)>);

pub(crate) struct Frame {
    /// What overlay deferred draws paint, drawn in a layer of its own above the compositor's
    /// pictures: [`Window::defer_draw_in`].
    pub(crate) overlay: Scene,
    pub(crate) focus: Option<FocusId>,
    pub(crate) window_active: bool,
    pub(crate) element_states: FxHashMap<(GlobalElementId, TypeId), ElementStateBox>,
    accessed_element_states: Vec<(GlobalElementId, TypeId)>,
    pub(crate) mouse_listeners: Vec<Option<AnyMouseListener>>,
    /// What each of `mouse_listeners` hears, at the same index.
    pub(crate) mouse_hears: Vec<Hears>,
    pub(crate) dispatch_tree: DispatchTree,
    pub(crate) scene: Scene,
    pub(crate) hitboxes: Vec<Hitbox>,
    pub(crate) window_control_hitboxes: Vec<(WindowControlArea, Hitbox)>,
    pub(crate) deferred_draws: Vec<DeferredDraw>,
    pub(crate) input_handlers: Vec<Option<PlatformInputHandler>>,
    pub(crate) tooltip_requests: Vec<Option<TooltipRequest>>,
    pub(crate) cursor_styles: Vec<CursorStyleRequest>,
    pub(crate) animated: Vec<AnimatedSprite>,
    pub(crate) places: Vec<Place>,
    /// The keyed subtrees drawn or carried, in prepaint and in paint order.
    pub(crate) keyed_prepaint: Vec<Rc<crate::elements::KeyedSpot>>,
    pub(crate) keyed_paint: Vec<Rc<crate::elements::KeyedSpot>>,
    #[cfg(any(test, feature = "test-support"))]
    pub(crate) debug_bounds: FxHashMap<String, Bounds<Pixels>>,
    #[cfg(any(test, feature = "test-support"))]
    debug_bounds_records: Vec<(String, Bounds<Pixels>)>,
    #[cfg(any(feature = "inspector", debug_assertions))]
    pub(crate) next_inspector_instance_ids: FxHashMap<Rc<crate::InspectorElementPath>, usize>,
    #[cfg(any(feature = "inspector", debug_assertions))]
    pub(crate) inspector_hitboxes: FxHashMap<HitboxId, crate::InspectorElementId>,
    pub(crate) tab_stops: TabStopMap,
}

/// How much a frame held before [`Frame::shed`], so the next draw reserves it at once.
pub(crate) struct FrameRoom {
    element_states: usize,
    mouse_listeners: usize,
    hitboxes: usize,
    nodes: usize,
    scene: crate::scene::SceneRoom,
    overlay: crate::scene::SceneRoom,
    layout_nodes: usize,
}

#[derive(Clone, Default)]
pub(crate) struct PrepaintStateIndex {
    hitboxes_index: usize,
    tooltips_index: usize,
    deferred_draws_index: usize,
    dispatch_tree_index: usize,
    accessed_element_states_index: usize,
    line_layout_index: LineLayoutIndex,
    keyed_index: usize,
}

#[derive(Clone, Default)]
pub(crate) struct PaintIndex {
    scene_index: usize,
    #[cfg(any(test, feature = "test-support"))]
    debug_bounds_index: usize,
    mouse_listeners_index: usize,
    input_handlers_index: usize,
    cursor_styles_index: usize,
    window_control_index: usize,
    accessed_element_states_index: usize,
    tab_handle_index: usize,
    line_layout_index: LineLayoutIndex,
    animated_index: usize,
    keyed_index: usize,
}

impl PrepaintStateIndex {
    /// Where this index, recorded at or after `from`, lands in a copy that starts at `to`.
    pub(crate) fn moved(&self, from: &Self, to: &Self) -> Self {
        let m = |v: usize, f: usize, t: usize| t + v - f;
        Self {
            hitboxes_index: m(self.hitboxes_index, from.hitboxes_index, to.hitboxes_index),
            tooltips_index: m(self.tooltips_index, from.tooltips_index, to.tooltips_index),
            deferred_draws_index: m(self.deferred_draws_index, from.deferred_draws_index, to.deferred_draws_index),
            dispatch_tree_index: m(self.dispatch_tree_index, from.dispatch_tree_index, to.dispatch_tree_index),
            accessed_element_states_index: m(
                self.accessed_element_states_index,
                from.accessed_element_states_index,
                to.accessed_element_states_index,
            ),
            line_layout_index: self.line_layout_index.moved(&from.line_layout_index, &to.line_layout_index),
            keyed_index: m(self.keyed_index, from.keyed_index, to.keyed_index),
        }
    }

    pub(crate) fn dispatch_index(&self) -> usize {
        self.dispatch_tree_index
    }

    /// Past the view's own element state, which a parent's record of the view starts with and
    /// the view's record of itself does not: the view has just taken that state again.
    pub(crate) fn past_own_state(mut self) -> Self {
        self.accessed_element_states_index += 1;
        self
    }

    pub(crate) fn deferred_index(&self) -> usize {
        self.deferred_draws_index
    }
}

impl PaintIndex {
    /// Past the view's own element state, as [`PrepaintStateIndex::past_own_state`].
    pub(crate) fn past_own_state(mut self) -> Self {
        self.accessed_element_states_index += 1;
        self
    }

    /// A sliding view's own record, from between the two operations that hold its outer clip.
    pub(crate) fn within_outer(mut range: Range<Self>) -> Range<Self> {
        range.start.scene_index += 1;
        range.end.scene_index -= 1;
        range
    }

    /// Where this index, recorded at or after `from`, lands in a copy that starts at `to`.
    pub(crate) fn moved(&self, from: &Self, to: &Self) -> Self {
        let m = |v: usize, f: usize, t: usize| t + v - f;
        Self {
            scene_index: m(self.scene_index, from.scene_index, to.scene_index),
            #[cfg(any(test, feature = "test-support"))]
            debug_bounds_index: m(self.debug_bounds_index, from.debug_bounds_index, to.debug_bounds_index),
            mouse_listeners_index: m(self.mouse_listeners_index, from.mouse_listeners_index, to.mouse_listeners_index),
            input_handlers_index: m(self.input_handlers_index, from.input_handlers_index, to.input_handlers_index),
            cursor_styles_index: m(self.cursor_styles_index, from.cursor_styles_index, to.cursor_styles_index),
            window_control_index: m(self.window_control_index, from.window_control_index, to.window_control_index),
            accessed_element_states_index: m(
                self.accessed_element_states_index,
                from.accessed_element_states_index,
                to.accessed_element_states_index,
            ),
            tab_handle_index: m(self.tab_handle_index, from.tab_handle_index, to.tab_handle_index),
            line_layout_index: self.line_layout_index.moved(&from.line_layout_index, &to.line_layout_index),
            animated_index: m(self.animated_index, from.animated_index, to.animated_index),
            keyed_index: m(self.keyed_index, from.keyed_index, to.keyed_index),
        }
    }
}

/// The stacks an element draws within: enough to draw a cached view again on its own, where
/// its parent's drawing is reused around it.
#[derive(Clone)]
pub(crate) struct DrawCtx {
    element_id_stack: ElementIdStack,
    text_style_stack: Vec<TextStyleRefinement>,
    content_mask_stack: Vec<ContentMask<Pixels>>,
    rendered_entity_stack: Vec<EntityId>,
    element_offset_stack: Vec<Point<Pixels>>,
    image_cache_stack: Vec<AnyImageCache>,
    rem_size_override_stack: SmallVec<[Pixels; 8]>,
    opacity: f32,
    input_muted: bool,
    zoom: Option<(Point<Pixels>, f32)>,
    look: Look,
    true_colors: bool,
    keep_ltr: bool,
    keyed_outer: Vec<(ContentMask<Pixels>, Bounds<Pixels>)>,
    keyed_depth: usize,
}

impl DrawCtx {
    /// The same stacks for what a sliding view holds, once the view has moved by `by`.
    pub(crate) fn moved(&self, by: Point<Pixels>) -> Self {
        let mut ctx = self.clone();
        if let Some(offset) = ctx.element_offset_stack.last_mut() {
            *offset = *offset + by;
        }
        if let Some(mask) = ctx.content_mask_stack.last_mut() {
            mask.bounds.origin = mask.bounds.origin + by;
        }
        ctx
    }
}

impl Frame {
    /// Every picture sprite this frame draws, by [`sprite_key`].
    fn drawn_sprites(&self) -> FxHashSet<SpriteKey> {
        self.scene.polychrome_sprites.iter().chain(&self.overlay.polychrome_sprites).map(|s| sprite_key(&s.tile, &s.bounds)).collect()
    }

    /// The tile of every picture this frame drew or kept for a replay: a row held past an outer
    /// clip draws nothing now, yet a scroll replays it into view with the tile it recorded.
    fn held_tiles(&self) -> impl Iterator<Item = (AtlasTextureId, u32)> + '_ {
        let (scene, overlay) = (&self.scene.recorded.polychrome_sprites, &self.overlay.recorded.polychrome_sprites);
        scene.iter().chain(overlay).map(|s| (s.tile.texture_id, s.tile.tile_id.0))
    }

    #[cfg(any(test, feature = "test-support"))]
    pub(crate) fn record_debug_bounds(&mut self, selector: String, bounds: Bounds<Pixels>) {
        self.debug_bounds.insert(selector.clone(), bounds);
        self.debug_bounds_records.push((selector, bounds));
    }

    pub(crate) fn new(dispatch_tree: DispatchTree) -> Self {
        Frame {
            overlay: Scene::default(),
            focus: None,
            window_active: false,
            element_states: FxHashMap::default(),
            accessed_element_states: Vec::new(),
            mouse_listeners: Vec::new(),
            mouse_hears: Vec::new(),
            dispatch_tree,
            scene: Scene::default(),
            hitboxes: Vec::new(),
            window_control_hitboxes: Vec::new(),
            deferred_draws: Vec::new(),
            input_handlers: Vec::new(),
            tooltip_requests: Vec::new(),
            cursor_styles: Vec::new(),
            animated: Vec::new(),
            places: Vec::new(),
            keyed_prepaint: Vec::new(),
            keyed_paint: Vec::new(),

            #[cfg(any(test, feature = "test-support"))]
            debug_bounds: FxHashMap::default(),
            #[cfg(any(test, feature = "test-support"))]
            debug_bounds_records: Vec::new(),

            #[cfg(any(feature = "inspector", debug_assertions))]
            next_inspector_instance_ids: FxHashMap::default(),

            #[cfg(any(feature = "inspector", debug_assertions))]
            inspector_hitboxes: FxHashMap::default(),
            tab_stops: TabStopMap::default(),
        }
    }

    /// A cleared frame's room for the next one, given back: a window drawing nothing for a
    /// while holds only the frame on screen.
    pub(crate) fn shed(&mut self) -> FrameRoom {
        let room = FrameRoom {
            element_states: self.element_states.capacity(),
            mouse_listeners: self.mouse_listeners.capacity(),
            hitboxes: self.hitboxes.capacity(),
            nodes: self.dispatch_tree.shed(),
            scene: self.scene.shed(),
            overlay: self.overlay.shed(),
            layout_nodes: 0,
        };
        self.element_states = FxHashMap::default();
        self.accessed_element_states = Vec::new();
        self.mouse_listeners = Vec::new();
        self.mouse_hears = Vec::new();
        self.hitboxes = Vec::new();
        self.window_control_hitboxes = Vec::new();
        self.deferred_draws = Vec::new();
        self.input_handlers = Vec::new();
        self.tooltip_requests = Vec::new();
        self.cursor_styles = Vec::new();
        self.animated = Vec::new();
        self.places = Vec::new();
        self.tab_stops = TabStopMap::default();
        room
    }

    /// Takes back the room [`Frame::shed`] gave, in one allocation each.
    fn reserve(&mut self, room: &FrameRoom) {
        self.element_states.reserve(room.element_states);
        self.mouse_listeners.reserve(room.mouse_listeners);
        self.mouse_hears.reserve(room.mouse_listeners);
        self.hitboxes.reserve(room.hitboxes);
        self.dispatch_tree.reserve(room.nodes);
        self.scene.reserve(&room.scene);
        self.overlay.reserve(&room.overlay);
    }

    pub(crate) fn clear(&mut self) {
        self.element_states.clear();
        self.accessed_element_states.clear();
        self.mouse_listeners.clear();
        self.mouse_hears.clear();
        self.dispatch_tree.clear();
        self.scene.clear();
        self.overlay.clear();
        self.input_handlers.clear();
        self.tooltip_requests.clear();
        self.cursor_styles.clear();
        self.animated.clear();
        self.places.clear();
        self.keyed_prepaint.clear();
        self.keyed_paint.clear();
        self.hitboxes.clear();
        self.window_control_hitboxes.clear();
        self.deferred_draws.clear();
        self.tab_stops.clear();
        self.focus = None;

        #[cfg(any(test, feature = "test-support"))]
        {
            self.debug_bounds.clear();
            self.debug_bounds_records.clear();
        }

        #[cfg(any(feature = "inspector", debug_assertions))]
        {
            self.next_inspector_instance_ids.clear();
            self.inspector_hitboxes.clear();
        }
    }

    pub(crate) fn cursor_style(&self, window: &Window) -> Option<CursorStyle> {
        self.cursor_styles
            .iter()
            .rev()
            .fold_while(None, |style, request| match request.hitbox_id {
                None => Done(Some(request.style)),
                Some(hitbox_id) => Continue(style.or_else(|| {
                    hitbox_id
                        .is_hovered_ignoring_last_input(window)
                        .then_some(request.style)
                })),
            })
            .into_inner()
    }

    pub(crate) fn hit_test(&self, position: Point<Pixels>) -> HitTest {
        let mut set_hover_hitbox_count = false;
        let mut hit_test = HitTest::default();
        for hitbox in self.hitboxes.iter().rev() {
            let bounds = hitbox.bounds.intersect(&hitbox.content_mask.bounds);
            if bounds.contains(&position) {
                hit_test.ids.push(hitbox.id);
                if !set_hover_hitbox_count
                    && hitbox.behavior == HitboxBehavior::BlockMouseExceptScroll
                {
                    hit_test.hover_hitbox_count = hit_test.ids.len();
                    set_hover_hitbox_count = true;
                }
                if hitbox.behavior == HitboxBehavior::BlockMouse {
                    break;
                }
            }
        }
        if !set_hover_hitbox_count {
            hit_test.hover_hitbox_count = hit_test.ids.len();
        }
        hit_test
    }

    pub(crate) fn focus_path(&self) -> SmallVec<[FocusId; 8]> {
        self.focus
            .map(|focus_id| self.dispatch_tree.focus_path(focus_id))
            .unwrap_or_default()
    }

    pub(crate) fn finish(&mut self, prev_frame: &mut Self, soft: &mut SoftShadows) {
        for element_state_key in &self.accessed_element_states {
            if let Some((element_state_key, element_state)) =
                prev_frame.element_states.remove_entry(element_state_key)
            {
                self.element_states.insert(element_state_key, element_state);
            }
        }

        self.scene.finish_with(Some(soft));
        self.overlay.finish_with(Some(soft));
        soft.turn();
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Ord, PartialOrd)]
enum InputModality {
    Mouse,
    Keyboard,
    Touch,
}

/// Hears touches before gestures do: see [`Window::set_raw_touch`].
pub type RawTouch = Rc<dyn Fn(&TouchEvent, &mut Window, &mut App) -> bool>;

/// Holds the state for a specific window.
pub struct Window {
    pub(crate) handle: AnyWindowHandle,
    pub(crate) invalidator: WindowInvalidator,
    pub(crate) removed: bool,
    pub(crate) platform_window: Box<dyn PlatformWindow>,
    pub(crate) display_id: Option<DisplayId>,
    pub(crate) display_observers: SingleSubscriberSet<AnyObserver>,
    is_resizable: bool,
    is_minimizable: bool,
    sprite_atlas: Arc<dyn PlatformAtlas>,
    soft_shadows: SoftShadows,
    /// Images asked to leave the atlas while still on screen: they go once they aren't.
    deferred_drops: Vec<Arc<RenderImage>>,
    /// Images by when a frame of theirs was last painted, and their frame count.
    anim_painted: FxHashMap<ImageId, (Instant, usize)>,
    /// Frames a big animation stepped off, given back at the next step: by then no presented
    /// frame samples them.
    anim_left: Vec<(ImageId, usize)>,
    /// Whether the platform takes compositor layers, and those it shows now.
    media_layers: bool,
    media_shown: Vec<u64>,
    /// Native views attached ([`Self::attach_native_view`]) and those last shown.
    native_attached: FxHashSet<u32>,
    native_shown: Vec<crate::NativeView>,
    /// One opaque pixel: the tile a native view's hole draws with.
    native_hole: Option<Arc<RenderImage>>,
    /// Each animation's [`RenderImage::ink`] as fractions of its frame, `None` where it fills it.
    media_ink: FxHashMap<ImageId, Option<Bounds<f32>>>,
    media_opaque: FxHashMap<ImageId, bool>,
    /// The frame each animation on a layer has in its tile, which a repaint reuses for its hole.
    media_held: FxHashMap<ImageId, usize>,
    /// The picture and frame each layer last received: a rebuild that moves a record to a
    /// later frame between steps is pushed to its layer here, not lost.
    media_frames: FxHashMap<u64, (ImageId, usize)>,
    /// The last placement's animations by outcome: layered, or why each fell back.
    media_tally: Vec<(&'static str, u32)>,
    /// Where each animation that fell back in the last placement is drawn, and why.
    media_fallbacks: Vec<(&'static str, Bounds<ScaledPixels>)>,
    /// The tally last logged under `GPUI_MEDIA_CENSUS`.
    media_census: Vec<(&'static str, u32)>,
    /// What each layer's frames have blended into them, as a hash: a change shows its frame again.
    media_covers: FxHashMap<u64, u64>,
    /// The drawn frame's layers are placed: a present of the same scene places none afresh.
    media_placed: bool,
    /// Paint lands in the overlay scene: [`Window::defer_draw_in`].
    painting_overlay: bool,
    /// When the hitch census last read the display's frame interval.
    budget_read: Option<Instant>,
    /// What the platform's overlay layer shows: a hash of the scene drawn there.
    overlay_shown: Option<u64>,
    anim_swept: Instant,
    text_system: Rc<WindowTextSystem>,
    text_rendering_mode: Rc<Cell<TextRenderingMode>>,
    rem_size: Pixels,
    /// The stack of override values for the window's rem size.
    ///
    /// This is used by `with_rem_size` to allow rendering an element tree with
    /// a given rem size.
    rem_size_override_stack: SmallVec<[Pixels; 8]>,
    pub(crate) viewport_size: Size<Pixels>,
    layout_engine: Option<TaffyLayoutEngine>,
    /// `draw_count` at the last [`Window::shed_idle_frame`] call, and when it last shed.
    shed_seen: u64,
    /// `draw_count` at the last [`Window::pack_idle_atlas`] call.
    pack_seen: u64,
    shed_at: Option<u64>,
    shed_room: Option<FrameRoom>,
    pub(crate) keep_ltr: bool,
    pub(crate) root: Option<AnyView>,
    pub(crate) element_id_stack: ElementIdStack,
    pub(crate) text_style_stack: Vec<TextStyleRefinement>,
    pub(crate) rendered_entity_stack: Vec<EntityId>,
    pub(crate) element_offset_stack: Vec<Point<Pixels>>,
    pub(crate) element_opacity: f32,
    /// Inside [`Window::with_true_colors`]: nothing painted is shaded.
    true_colors: bool,
    pub(crate) input_muted: bool,
    /// During next-frame callbacks, the refresh their frame is for.
    frame_vsync: Option<Instant>,
    /// The deferred draw being laid out, by its priority: what it defers goes above it.
    deferred_within: Option<(usize, usize)>,
    /// A scaled subtree's map, `p -> a + p * k` in window points, composed with any outer one.
    pub(crate) element_zoom: Option<(Point<Pixels>, f32)>,
    /// How the sliding views being drawn are shown, which what they hold is drawn without.
    pub(crate) look: Look,
    pub(crate) content_mask_stack: Vec<ContentMask<Pixels>>,
    pub(crate) requested_autoscroll: Option<Bounds<Pixels>>,
    /// A tab stop the keyboard just moved to, to be scrolled into view where it next prepaints.
    pub(crate) reveal_focus: Option<FocusId>,
    /// The scrolling boxes around what is prepainting now, innermost last.
    pub(crate) scroll_parents: Vec<ScrollParent>,
    /// The [`TextInputConfiguration`] most recently forwarded to the platform
    /// window, so that only actual changes are forwarded (reconfiguring a live
    /// input session can restart the IME connection).
    last_text_input_configuration: Option<TextInputConfiguration>,
    focused_text_input: Option<FocusId>,
    pub(crate) image_cache_stack: Vec<AnyImageCache>,
    pub(crate) rendered_frame: Frame,
    pub(crate) next_frame: Frame,
    next_hitbox_id: HitboxId,
    pub(crate) next_tooltip_id: TooltipId,
    pub(crate) tooltip_bounds: Option<TooltipBounds>,
    pub(crate) next_frame_callbacks: Rc<RefCell<Vec<FrameCallback>>>,
    pub(crate) dirty_views: FxHashSet<EntityId>,
    focus_listeners: SingleSubscriberSet<AnyWindowFocusListener>,
    pub(crate) focus_lost_listeners: SingleSubscriberSet<AnyObserver>,
    focus_lost_path: SmallVec<[FocusId; 8]>,
    default_prevented: bool,
    mouse_position: Point<Pixels>,
    mouse_hit_test: HitTest,
    /// Every hover listener has heard a move over `mouse_hit_test` in the frame on screen.
    hover_settled: bool,
    /// Moves in a row that told nothing.
    idle_moves: u8,
    /// Where the platform was asked for no moves, and what ends it in time.
    quiet: Option<(Bounds<Pixels>, Task<()>)>,
    /// The platform reports every move, asked or not.
    quiet_refused: bool,
    /// A press went down whose release hasn't come.
    press_held: bool,
    keyboard_inset: Pixels,
    /// The app's own keyboard types into the focused field: see [`Self::set_own_keyboard`].
    own_keyboard: bool,
    own_input_handler: Option<PlatformInputHandler>,
    /// The system's keyboard was asked for since the last frame.
    keyboard_asked: Cell<bool>,
    raw_touch: Option<RawTouch>,
    /// Touches `raw_touch` took, until they end.
    raw_touches: Vec<crate::TouchId>,
    modifiers: Modifiers,
    capslock: Capslock,
    scale_factor: f32,
    pub(crate) bounds_observers: SingleSubscriberSet<AnyObserver>,
    appearance: WindowAppearance,
    pub(crate) appearance_observers: SingleSubscriberSet<AnyObserver>,
    pub(crate) button_layout_observers: SingleSubscriberSet<AnyObserver>,
    active: Rc<Cell<bool>>,
    /// Animations step while another window has focus and nobody touches the app.
    animate_unfocused: Cell<bool>,
    visibility: WindowVisibility,
    pub(crate) visibility_observers:
        SingleSubscriberSet<Box<dyn FnMut(WindowVisibility, &mut Window, &mut App) -> bool>>,
    hovered: Rc<Cell<bool>>,
    pub(crate) needs_present: Rc<Cell<bool>>,
    /// Glows painted live, by the tag their shadows carry: see [`Window::paint_live_shadows`].
    live_shadows: FxHashMap<u32, (LiveShadow, f32)>,
    /// The next frame draws the live paths again: see [`Window::paint_live_path`].
    live_paths_armed: bool,
    /// Live paths wait, as every animation does, for someone to be at the window.
    live_paths_held: bool,
    /// What each projection slot draws through: [`Window::set_projection`].
    projections: [crate::Projection; crate::PROJECTION_SLOTS],
    last_full_draw: Instant,
    /// Tracks recent input event timestamps to determine if input is arriving at a high rate.
    /// Used to selectively enable VRR optimization only when input rate exceeds 60fps.
    pub(crate) input_rate_tracker: Rc<RefCell<InputRateTracker>>,
    #[cfg(feature = "profiler")]
    pub(crate) window_profiler: profiler::WindowProfiler,
    last_input_modality: InputModality,
    input_locked: bool,
    touch_gestures: TouchGestureRecognizer,
    touch_scroll_moved: Option<Bounds<Pixels>>,
    touch_prediction_enabled: bool,
    long_press_timer: Option<Task<()>>,
    long_press_capture: Option<EntityId>,
    touch_lift: bool,
    /// A long press's start is offered to secondary-click listeners before anything else.
    long_press_menus: bool,
    pub(crate) refreshing: bool,
    /// This frame redraws everything for a cause beyond a view's own notify.
    pub(crate) hard_refresh: bool,
    /// Asked for by `refresh`, not implied by a notify: even pure keyed subtrees rebuild.
    pub(crate) forced_refresh: bool,
    /// The views whose data changed for this frame; the rest of the dirty ones only moved.
    pub(crate) data_dirty: FxHashSet<EntityId>,
    /// `data_dirty` less the views that only asked for an animation frame.
    pub(crate) changed: FxHashSet<EntityId>,
    /// The views notified for this frame, as opposed to dirty only for holding one that was.
    pub(crate) notified: FxHashSet<EntityId>,
    /// The clips around the keyed subtrees being drawn, which draw clipped by their own masks.
    pub(crate) keyed_outer: Vec<(ContentMask<Pixels>, Bounds<Pixels>)>,
    /// Counts draws, so a keyed record knows whether the last frame is the one it was made in.
    pub(crate) draw_count: u64,
    /// This draw replaces one that was never shown.
    draws_again: bool,
    /// The draw that brings a hidden window back: what changed off screen shows settled in it.
    shown_draw: Cell<u64>,
    /// When each view's first keyed subtree goes out of date, and the wait for it.
    keyed_due: FxHashMap<EntityId, (scheduler::Instant, Task<()>)>,
    /// How deep in keyed subtrees' own drawing this is, and the frames they asked for.
    pub(crate) keyed_depth: usize,
    pub(crate) keyed_asks: Cell<u64>,
    /// The cached views drawn inside the one being drawn afresh, gathered as they draw.
    pub(crate) view_slots: Vec<Vec<crate::view::ViewSlot>>,
    /// Where each cached view inside the one being painted afresh painted.
    pub(crate) view_paints: Vec<Vec<(EntityId, Range<PaintIndex>)>>,
    /// The last frame's ranges of a cached view drawn alone inside its parent's reuse.
    pub(crate) punch_from: Option<(Range<PrepaintStateIndex>, Range<PaintIndex>)>,
    /// Per view being drawn afresh, where the last frame had the cached views inside it: a view
    /// carried along in its parent's reuse does not know itself.
    pub(crate) view_last: Vec<Vec<crate::view::ViewSlot>>,
    /// The last draw that asked for a slide's next frame.
    slid: Cell<u64>,
    /// Views that draw afresh this frame rather than reuse around the views inside them.
    pub(crate) unpunched: FxHashSet<EntityId>,
    /// The views drawn for a change the cached views inside them have no part in.
    alone: FxHashSet<EntityId>,
    /// What each view read of the window when it was last drawn, and what was read since a keyed
    /// subtree last asked.
    fact_readers: RefCell<FxHashMap<EntityId, Facts>>,
    pub(crate) facts_read: Cell<Facts>,
    /// What changed of it since the last frame.
    pub(crate) facts_changed: Facts,
    asked_by_element: bool,
    each_draw: Option<Box<dyn FnMut(&mut Window, &mut App)>>,
    each_prepaint: Option<Box<dyn FnMut(&mut Window, &mut App)>>,
    cache_root: bool,
    /// When content last scrolled under a pointer that stayed put.
    scrolled_under_pointer: Option<Instant>,
    /// The scroll gesture under way: its axis and the scroller it latched.
    scroll_gesture: ScrollGesture,
    pub(crate) activation_observers: SingleSubscriberSet<AnyObserver>,
    pub(crate) focus: Option<FocusId>,
    focus_enabled: bool,
    /// Every clickable element with an id becomes a keyboard-only tab stop, as buttons are on the web.
    pub(crate) auto_tab_stops: bool,
    /// Drawn around an automatic tab stop while the keyboard holds focus there.
    pub(crate) focus_ring: Option<Hsla>,
    /// Incremented every time focus moves. Used to invalidate a
    /// pending keyboard activation state when focus changes.
    pub(crate) focus_generation: u64,
    pending_input: Option<PendingInput>,
    pending_modifier: ModifierState,
    pub(crate) pending_input_observers: SingleSubscriberSet<AnyObserver>,
    prompt: Option<RenderablePromptHandle>,
    pub(crate) client_inset: Option<Pixels>,
    /// The hitbox that has captured the pointer, if any.
    /// While captured, mouse events route to this hitbox regardless of hit testing.
    captured_hitbox: Option<HitboxId>,
    #[cfg(any(feature = "inspector", debug_assertions))]
    inspector: Option<Entity<Inspector>>,
    #[cfg(feature = "profiler")]
    debug_frame_overlay: crate::debug_overlay::DebugFrameOverlay,
    pub(crate) a11y: A11y,
}

#[derive(Clone, Debug, Default)]
struct ModifierState {
    modifiers: Modifiers,
    saw_other_input: bool,
}

/// Tracks input event timestamps to determine if input is arriving at a high rate.
/// Used for selective VRR (Variable Refresh Rate) optimization.
#[derive(Clone, Debug)]
pub(crate) struct InputRateTracker {
    timestamps: Vec<Instant>,
    window: Duration,
    inputs_per_second: u32,
    sustain_until: Instant,
    sustain_duration: Duration,
}

/// Keeps throttled frames on a stable cadence despite callback delivery jitter.
#[derive(Default)]
struct FramePacer {
    last_frame: Option<Instant>,
}

impl FramePacer {
    fn should_defer(&mut self, now: Instant, minimum_interval: Option<Duration>) -> bool {
        if let Some(interval) = minimum_interval
            && let Some(last_frame) = self.last_frame
        {
            let deadline = last_frame + interval;
            // A busy machine delivers ticks a few milliseconds off, and one refused as early waits
            // a whole refresh more. An eighth is under half a tick up to 120 Hz.
            if now + interval / 8 < deadline {
                return true;
            }
            // Correct small dispatch delays without shifting subsequent deadlines,
            // but bound the correction to a quarter interval. Larger delays restart
            // the cadence so recovery cannot produce closely spaced catch-up frames.
            self.last_frame = Some(if now.saturating_duration_since(deadline) <= interval / 4 {
                deadline
            } else {
                now
            });
        } else {
            self.last_frame = Some(now);
        }
        false
    }
}

/// The frame rate every window aims for: the person's pick, else the display's own.
pub mod frame_target {
    use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
    use std::time::Duration;

    static CHOSEN: AtomicU32 = AtomicU32::new(0);
    /// Nothing limits frames below this.
    const FLOOR: f32 = 30.;

    /// A rate picked by hand in frames a second; 0 follows the display.
    pub fn set(hz: u32) {
        CHOSEN.store(hz, Relaxed);
    }

    /// The pick set, 0 for none.
    pub fn chosen() -> u32 {
        CHOSEN.load(Relaxed)
    }

    /// The rate to aim for on a display whose fastest is `top`. A pick wins; without one,
    /// saving power takes half of the fastest, whatever rate the system left the display at.
    pub fn ceiling(chosen: u32, saving: bool, top: f32) -> f32 {
        let want = match chosen {
            0 if saving => top / 2.,
            0 => top,
            hz => hz as f32,
        };
        want.max(FLOOR).min(top)
    }

    /// The least time between frames, where the aim is under the display's fastest.
    pub fn interval(chosen: u32, saving: bool, top: f32) -> Option<Duration> {
        let rate = ceiling(chosen, saving, top);
        (rate < top - 1.).then(|| Duration::from_secs_f32(1. / rate))
    }
}

fn minimum_frame_interval(
    should_throttle: bool,
    inactive_without_high_rate_input: bool,
    inactive_frame_interval: Option<Duration>,
    low_power_frame_interval: Option<Duration>,
    thermal_frame_interval: Option<Duration>,
    thermal_state: ThermalState,
    power_mode: crate::PowerMode,
) -> Option<Duration> {
    if !should_throttle {
        return None;
    }

    [
        inactive_frame_interval.filter(|_| inactive_without_high_rate_input),
        low_power_frame_interval.filter(|_| power_mode == crate::PowerMode::LowPower),
        thermal_frame_interval.filter(|_| {
            matches!(
                thermal_state,
                ThermalState::Critical | ThermalState::Serious
            )
        }),
    ]
    .into_iter()
    .flatten()
    .max()
}

impl Default for InputRateTracker {
    fn default() -> Self {
        Self {
            timestamps: Vec::new(),
            window: Duration::from_millis(100),
            inputs_per_second: 60,
            sustain_until: Instant::now(),
            sustain_duration: Duration::from_secs(1),
        }
    }
}

impl InputRateTracker {
    pub fn record_input(&mut self) {
        let now = Instant::now();
        self.timestamps.push(now);
        self.prune_old_timestamps(now);

        let min_events = self.inputs_per_second as u128 * self.window.as_millis() / 1000;
        if self.timestamps.len() as u128 >= min_events {
            self.sustain_until = now + self.sustain_duration;
        }
    }

    pub fn is_high_rate(&self) -> bool {
        Instant::now() < self.sustain_until
    }

    fn prune_old_timestamps(&mut self, now: Instant) {
        self.timestamps
            .retain(|&t| now.duration_since(t) <= self.window);
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum DrawPhase {
    None,
    Prepaint,
    Paint,
    Focus,
}

pub(crate) const PENDING_INPUT_TIMEOUT: Duration = Duration::from_secs(1);

/// Pending input for a potential multi-stroke key binding.
pub struct PendingInputStatus<'a> {
    keystrokes: &'a [Keystroke],
    timeout: Option<PendingInputTimeoutStatus>,
}

impl<'a> PendingInputStatus<'a> {
    /// Returns the keystrokes entered so far.
    pub fn keystrokes(&self) -> &'a [Keystroke] {
        self.keystrokes
    }

    /// Returns the timeout state for flushing this input, if it needs a timeout.
    pub fn timeout(&self) -> Option<PendingInputTimeoutStatus> {
        self.timeout
    }
}

/// The timeout state for pending input.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PendingInputTimeoutStatus {
    duration: Duration,
    remaining: Duration,
    started_at: Option<Instant>,
    paused: bool,
}

impl PendingInputTimeoutStatus {
    /// Returns the full timeout duration.
    pub fn duration(&self) -> Duration {
        self.duration
    }

    /// Returns the duration remaining before pending input is flushed.
    pub fn remaining(&self, cx: &App) -> Duration {
        self.started_at
            .map(|started_at| {
                self.remaining
                    .saturating_sub(cx.background_executor().now() - started_at)
            })
            .unwrap_or(self.remaining)
    }

    /// Returns whether the timeout is paused.
    pub fn is_paused(&self) -> bool {
        self.paused
    }
}

#[derive(Debug)]
struct PendingInputTimeout {
    duration: Duration,
    remaining: Duration,
    state: PendingInputTimeoutState,
}

#[derive(Debug)]
enum PendingInputTimeoutState {
    Running { started_at: Instant, task: Task<()> },
    Paused { pause: PendingInputTimeoutPause },
}

#[derive(Debug)]
struct PendingInputTimeoutPause {
    owner_id: EntityId,
    _release_subscription: Subscription,
}

impl PendingInputTimeout {
    fn is_paused(&self) -> bool {
        matches!(&self.state, PendingInputTimeoutState::Paused { .. })
    }

    fn pause(&mut self, pause: PendingInputTimeoutPause, now: Instant) -> bool {
        match std::mem::replace(&mut self.state, PendingInputTimeoutState::Paused { pause }) {
            PendingInputTimeoutState::Running { started_at, task } => {
                self.remaining = self.remaining.saturating_sub(now - started_at);
                drop(task);
                true
            }
            previous_state @ PendingInputTimeoutState::Paused { .. } => {
                self.state = previous_state;
                false
            }
        }
    }

    fn pause_owner_id(&self) -> Option<EntityId> {
        match &self.state {
            PendingInputTimeoutState::Running { .. } => None,
            PendingInputTimeoutState::Paused { pause } => Some(pause.owner_id),
        }
    }

    fn resume(&mut self, owner_id: EntityId, started_at: Instant, task: Task<()>) -> bool {
        match std::mem::replace(
            &mut self.state,
            PendingInputTimeoutState::Running { started_at, task },
        ) {
            PendingInputTimeoutState::Paused { pause } if pause.owner_id == owner_id => true,
            previous_state => {
                self.state = previous_state;
                false
            }
        }
    }

    fn reset_duration(&mut self, duration: Duration) {
        self.duration = duration;
        self.remaining = duration;
    }

    fn status(&self) -> PendingInputTimeoutStatus {
        let (started_at, paused) = match &self.state {
            PendingInputTimeoutState::Running { started_at, .. } => (Some(*started_at), false),
            PendingInputTimeoutState::Paused { .. } => (None, true),
        };
        PendingInputTimeoutStatus {
            duration: self.duration,
            remaining: self.remaining,
            started_at,
            paused,
        }
    }
}

#[derive(Default, Debug)]
struct PendingInput {
    keystrokes: SmallVec<[Keystroke; 1]>,
    focus: Option<FocusId>,
    timeout: Option<PendingInputTimeout>,
}

pub(crate) struct ElementStateBox {
    pub(crate) inner: Box<dyn Any>,
    #[cfg(debug_assertions)]
    pub(crate) type_name: &'static str,
}

fn default_bounds(display_id: Option<DisplayId>, cx: &mut App) -> WindowBounds {
    // TODO, BUG: if you open a window with the currently active window
    // on the stack, this will erroneously fallback to `None`
    //
    // TODO these should be the initial window bounds not considering maximized/fullscreen
    let active_window_bounds = cx
        .active_window()
        .and_then(|w| w.update(cx, |_, window, _| window.window_bounds()).ok());

    const CASCADE_OFFSET: f32 = 25.0;

    let display = display_id
        .map(|id| cx.find_display(id))
        .unwrap_or_else(|| cx.primary_display());

    let default_placement = || Bounds::new(point(px(0.), px(0.)), DEFAULT_WINDOW_SIZE);

    // Use visible_bounds to exclude taskbar/dock areas
    let display_bounds = display
        .as_ref()
        .map(|d| d.visible_bounds())
        .unwrap_or_else(default_placement);

    let (
        Bounds {
            origin: base_origin,
            size: base_size,
        },
        window_bounds_ctor,
    ): (_, fn(Bounds<Pixels>) -> WindowBounds) = match active_window_bounds {
        Some(bounds) => match bounds {
            WindowBounds::Windowed(bounds) => (bounds, WindowBounds::Windowed),
            WindowBounds::Maximized(bounds) => (bounds, WindowBounds::Maximized),
            WindowBounds::Fullscreen(bounds) => (bounds, WindowBounds::Fullscreen),
        },
        None => (
            display
                .as_ref()
                .map(|d| d.default_bounds())
                .unwrap_or_else(default_placement),
            WindowBounds::Windowed,
        ),
    };

    let cascade_offset = point(px(CASCADE_OFFSET), px(CASCADE_OFFSET));
    let proposed_origin = base_origin + cascade_offset;
    let proposed_bounds = Bounds::new(proposed_origin, base_size);

    let display_right = display_bounds.origin.x + display_bounds.size.width;
    let display_bottom = display_bounds.origin.y + display_bounds.size.height;
    let window_right = proposed_bounds.origin.x + proposed_bounds.size.width;
    let window_bottom = proposed_bounds.origin.y + proposed_bounds.size.height;

    let fits_horizontally = window_right <= display_right;
    let fits_vertically = window_bottom <= display_bottom;

    let final_origin = match (fits_horizontally, fits_vertically) {
        (true, true) => proposed_origin,
        (false, true) => point(display_bounds.origin.x, base_origin.y),
        (true, false) => point(base_origin.x, display_bounds.origin.y),
        (false, false) => display_bounds.origin,
    };
    window_bounds_ctor(Bounds::new(final_origin, base_size))
}

#[cfg(not(any(test, feature = "test-support")))]
static UI_ZOOM: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0x3f80_0000);

// Tests share a process, each on a thread of its own.
#[cfg(any(test, feature = "test-support"))]
thread_local! {
    static UI_ZOOM: Cell<f32> = const { Cell::new(1.) };
}

/// How much larger every window draws everything than the platform's own scale: the window lays
/// out in `1 / zoom` as many points, and paints each at `zoom` times the device pixels.
pub fn ui_zoom() -> f32 {
    #[cfg(any(test, feature = "test-support"))]
    return UI_ZOOM.get();
    #[cfg(not(any(test, feature = "test-support")))]
    f32::from_bits(UI_ZOOM.load(std::sync::atomic::Ordering::Relaxed))
}

fn unzoom_point(p: Point<Pixels>) -> Point<Pixels> {
    let z = ui_zoom();
    point(p.x / z, p.y / z)
}

fn unzoom_size(s: Size<Pixels>) -> Size<Pixels> {
    let z = ui_zoom();
    size(s.width / z, s.height / z)
}

fn unzoom_insets(insets: WindowInsets) -> WindowInsets {
    let z = ui_zoom();
    let edges = |e: Edges<Pixels>| e.map(|v| *v / z);
    WindowInsets {
        safe_area: edges(insets.safe_area),
        ime: edges(insets.ime),
        corner_radii: insets.corner_radii.map(|v| *v / z),
    }
}

impl App {
    /// Zooms every window: from now each lays out and draws at `zoom` times its platform scale.
    pub fn set_ui_zoom(&mut self, zoom: f32) {
        let zoom = zoom.clamp(0.5, 4.);
        if zoom == ui_zoom() {
            return;
        }
        #[cfg(any(test, feature = "test-support"))]
        UI_ZOOM.set(zoom);
        #[cfg(not(any(test, feature = "test-support")))]
        UI_ZOOM.store(zoom.to_bits(), std::sync::atomic::Ordering::Relaxed);
        // Deferred: a caller inside a window's update holds that window, which can't be updated
        // again until it returns.
        self.defer(|cx| {
            for handle in cx.windows() {
                handle.update(cx, |_, window, cx| window.bounds_changed(cx)).ok();
            }
        });
    }
}

impl Window {
    pub(crate) fn new(
        handle: AnyWindowHandle,
        options: WindowOptions,
        cx: &mut App,
    ) -> Result<Self> {
        let WindowOptions {
            window_bounds,
            titlebar,
            focus,
            show,
            kind,
            is_movable,
            app_owns_titlebar_drag,
            inactive_frame_interval,
            low_power_frame_interval,
            thermal_frame_interval,
            is_resizable,
            is_minimizable,
            display_id,
            window_background,
            app_id,
            window_min_size,
            window_decorations,
            #[cfg_attr(
                not(any(target_os = "linux", target_os = "freebsd")),
                allow(unused_variables)
            )]
            icon,
            #[cfg_attr(not(target_os = "macos"), allow(unused_variables))]
            tabbing_identifier,
            #[cfg_attr(not(target_os = "macos"), allow(unused_variables))]
            use_display_p3,
        } = options;

        let initial_window_title = titlebar
            .as_ref()
            .and_then(|titlebar| titlebar.title.clone());

        let window_bounds = window_bounds.unwrap_or_else(|| default_bounds(display_id, cx));
        let mut platform_window = cx.platform.open_window(
            handle,
            WindowParams {
                bounds: window_bounds.get_bounds(),
                titlebar,
                kind,
                is_movable,
                app_owns_titlebar_drag,
                is_resizable,
                is_minimizable,
                focus,
                show,
                display_id,
                window_min_size,
                app_id: app_id.clone(),
                icon,
                #[cfg(target_os = "macos")]
                tabbing_identifier,
                #[cfg(target_os = "macos")]
                use_display_p3,
            },
        )?;

        let tab_bar_visible = platform_window.tab_bar_visible();
        SystemWindowTabController::init_visible(cx, tab_bar_visible);
        if let Some(tabs) = platform_window.tabbed_windows() {
            SystemWindowTabController::add_tab(cx, handle.window_id(), tabs);
        }

        let display_id = platform_window.display().map(|display| display.id());
        let sprite_atlas = platform_window.sprite_atlas();
        let media_layers = platform_window.supports_media_layers();
        let mouse_position = unzoom_point(platform_window.mouse_position());
        let modifiers = platform_window.modifiers();
        let capslock = platform_window.capslock();
        let content_size = unzoom_size(platform_window.content_size());
        let scale_factor = platform_window.scale_factor() * ui_zoom();
        let appearance = platform_window.appearance();
        let text_system = Rc::new(WindowTextSystem::new(cx.text_system().clone()));
        let invalidator = WindowInvalidator::new(handle.window_id());
        let active = Rc::new(Cell::new(platform_window.is_active()));
        let visibility = platform_window.visibility();
        #[cfg(feature = "profiler")]
        profiler::journal::record_window_visibility(handle.window_id(), visibility);
        let hovered = Rc::new(Cell::new(platform_window.is_hovered()));
        let needs_present = Rc::new(Cell::new(false));
        let next_frame_callbacks: Rc<RefCell<Vec<FrameCallback>>> = Default::default();
        let input_rate_tracker = Rc::new(RefCell::new(InputRateTracker::default()));

        platform_window
            .request_decorations(window_decorations.unwrap_or(WindowDecorations::Server));
        platform_window.set_background_appearance(window_background);

        match window_bounds {
            WindowBounds::Fullscreen(_) => platform_window.toggle_fullscreen(),
            WindowBounds::Maximized(_) => platform_window.zoom(),
            WindowBounds::Windowed(_) => {}
        }

        let accessibility_force_disabled = cx.accessibility_force_disabled;
        let a11y_active_flag = Arc::new(AtomicBool::new(false));

        if !accessibility_force_disabled {
            let mut initial_root_node = accesskit::Node::new(accesskit::Role::Window);
            if let Some(title) = &initial_window_title {
                initial_root_node.set_label(title.to_string());
            }
            let initial_tree = accesskit::TreeUpdate {
                nodes: vec![(ROOT_NODE_ID, initial_root_node)],
                tree: Some(accesskit::Tree::new(ROOT_NODE_ID)),
                tree_id: accesskit::TreeId::ROOT,
                focus: ROOT_NODE_ID,
            };
            let (activation_sender, activation_receiver) = async_channel::unbounded::<()>();
            let (deactivation_sender, deactivation_receiver) = async_channel::unbounded::<()>();
            let (action_sender, action_receiver) =
                async_channel::unbounded::<accesskit::ActionRequest>();

            platform_window.a11y_init(crate::A11yCallbacks {
                activation: {
                    let active_flag = a11y_active_flag.clone();
                    Box::new(move || {
                        log::info!("Accessibility activated");
                        active_flag.store(true, SeqCst);
                        activation_sender
                            .try_send(()).map_err(|_| anyhow!("accessibility channel closed"))
                            .with_context(|| {
                                format!(
                                    "queuing accessibility activation for window {:?}",
                                    handle.window_id()
                                )
                            })
                            .log_err();
                        Some(initial_tree.clone())
                    })
                },
                action: Box::new(move |request| {
                    action_sender
                        .try_send(request).map_err(|_| anyhow!("accessibility channel closed"))
                        .with_context(|| {
                            format!(
                                "queuing accessibility action for window {:?}",
                                handle.window_id()
                            )
                        })
                        .log_err();
                }),
                deactivation: {
                    let active_flag = a11y_active_flag.clone();
                    Box::new(move || {
                        log::info!("Accessibility deactivated");
                        active_flag.store(false, SeqCst);
                        deactivation_sender
                            .try_send(()).map_err(|_| anyhow!("accessibility channel closed"))
                            .with_context(|| {
                                format!(
                                    "queuing accessibility deactivation for window {:?}",
                                    handle.window_id()
                                )
                            })
                            .log_err();
                    })
                },
            });

            // A11y can be activated at any time, and so we cannot compute a
            // correct `TreeUpdate` on-demand. When this happens, we return a
            // default empty `TreeUpdate`.
            //
            // So we force a new frame, which will then send a correct `TreeUpdate`.
            let mut async_cx = cx.to_async();
            cx.foreground_executor()
                .spawn(async move {
                    while activation_receiver.recv().await.is_ok() {
                        handle
                            .update(&mut async_cx, |_, window, _| window.refresh())
                            .with_context(|| {
                                format!(
                                    "handling accessibility activation for window {:?}",
                                    handle.window_id()
                                )
                            })
                            .log_err();
                    }
                })
                .detach();

            let mut async_cx = cx.to_async();
            cx.foreground_executor()
                .spawn(async move {
                    while deactivation_receiver.recv().await.is_ok() {
                        handle
                            .update(&mut async_cx, |_, window, _| window.refresh())
                            .with_context(|| {
                                format!(
                                    "handling accessibility deactivation for window {:?}",
                                    handle.window_id()
                                )
                            })
                            .log_err();
                    }
                })
                .detach();

            let mut async_cx = cx.to_async();
            cx.foreground_executor()
                .spawn(async move {
                    while let Ok(request) = action_receiver.recv().await {
                        handle
                            .update(&mut async_cx, |_, window, cx| {
                                window.handle_a11y_action(request, cx);
                            })
                            .with_context(|| {
                                format!(
                                    "handling accessibility action for window {:?}",
                                    handle.window_id()
                                )
                            })
                            .log_err();
                    }
                })
                .detach();
        }

        platform_window.on_close(Box::new({
            let window_id = handle.window_id();
            let cx = cx.to_async();
            move || {
                // Native destruction can re-enter while the app is borrowed.
                // Schedule both operations without borrowing the app here.
                cx.spawn(async move |cx| {
                    cx.update(|cx| {
                        // App-driven closure may already have removed the window.
                        if cx.windows.contains_key(window_id) {
                            handle
                                .update(cx, |_, window, _| window.remove_window())
                                .with_context(|| format!("handling close for window {window_id:?}"))
                                .log_err();
                        }
                        SystemWindowTabController::remove_tab(cx, window_id);
                    });
                })
                .detach();
            }
        }));
        platform_window.on_request_frame(Box::new({
            let mut cx = cx.to_async();
            let invalidator = invalidator.clone();
            let active = active.clone();
            let needs_present = needs_present.clone();
            let next_frame_callbacks = next_frame_callbacks.clone();
            let input_rate_tracker = input_rate_tracker.clone();
            let mut deferred_force_render = false;
            let mut frame_pacer = FramePacer::default();
            move |request_frame_options| {
                #[cfg(feature = "profiler")]
                let (_foreground_turn, window_id) = {
                    let foreground_turn = profiler::journal::foreground_turn();
                    let window_id = handle.window_id();
                    profiler::journal::record_platform_signal(profiler::journal::PlatformSignal {
                        window_id,
                        signal_at: request_frame_options.signal_at,
                        handled_at: Instant::now(),
                        source: request_frame_options.signal_source,
                    });
                    (foreground_turn, window_id)
                };
                // This must be checked before accessing App: if this request
                // arrived re-entrantly while a draw is on this thread's stack
                // (e.g. via a nested message pump in the Windows window
                // procedure), drawing would nest draws, and even touching the
                // App would panic on its already-mutable borrow. Skip instead;
                // the platform leaves the window invalidated (or re-invalidates
                // it), so a fresh request arrives once the in-progress draw
                // unwinds. Remember force_render so the deferred frame still
                // bypasses the view cache.
                //
                // Returning here skips `complete_frame`, which on Wayland would
                // stall the window's frame callbacks (no `surface.commit()`) —
                // but calling it would hit the App borrow panic above, and this
                // branch is unreachable there in practice: only Windows pumps
                // platform events (and thus requests frames) mid-draw.
                if draw_in_progress() {
                    log::debug!("deferring re-entrant window draw request");
                    deferred_force_render |= request_frame_options.force_render;
                    #[cfg(feature = "profiler")]
                    profiler::journal::record_reentrant_frame_skipped(window_id, Instant::now());
                    return;
                }
                // Take the deferred flag first: `||` short-circuits, and leaving
                // the flag set when this request already forces a render would
                // force a second, redundant render on the next frame.
                let force_render =
                    mem::take(&mut deferred_force_render) || request_frame_options.force_render;
                let _hitch = hitch::frame();

                let power_state = handle
                    .update(&mut cx, |_, window, cx| {
                        let power_mode = cx.power_mode();
                        // The display is asked only when something limits the rate.
                        let top = (frame_target::chosen() > 0 || power_mode == crate::PowerMode::LowPower)
                            .then(|| window.display(cx).and_then(|d| d.fastest_interval()))
                            .flatten()
                            .map_or(60., |d| 1. / d.as_secs_f32());
                        (cx.thermal_state(), power_mode, top)
                    })
                    .with_context(|| {
                        format!(
                            "reading power state for frame request for window {:?}",
                            handle.window_id()
                        )
                    })
                    .log_err();

                let high_rate_input = input_rate_tracker.borrow_mut().is_high_rate();
                // Presenting the same frame again keeps a ProMotion display from underclocking
                // between inputs. Elsewhere it would only draw identical pixels.
                let hold_rate = high_rate_input && cfg!(target_os = "macos");
                let has_next_frame_callbacks = !next_frame_callbacks.borrow().is_empty();
                let has_frame_demand = invalidator.is_dirty()
                    || force_render
                    || has_next_frame_callbacks
                    || request_frame_options.require_presentation
                    || needs_present.get()
                    || hold_rate;

                let should_throttle = !request_frame_options.require_presentation;
                let inactive_without_high_rate_input =
                    should_throttle && !active.get() && !high_rate_input;
                let (thermal_state, power_mode, top) =
                    power_state.unwrap_or((ThermalState::Nominal, crate::PowerMode::Unknown, 60.));
                // A window with no low-power limit of its own keeps its rate while saving.
                let saving = power_mode == crate::PowerMode::LowPower && low_power_frame_interval.is_some();
                let aimed = should_throttle
                    .then(|| frame_target::interval(frame_target::chosen(), saving, top))
                    .flatten();
                let min_frame_interval = minimum_frame_interval(
                    should_throttle,
                    inactive_without_high_rate_input,
                    inactive_frame_interval,
                    None,
                    thermal_frame_interval,
                    thermal_state,
                    power_mode,
                )
                .max(aimed);

                // The tick's own time: a late dispatch read as `now` would move the deadlines
                // off the vsyncs, and frames would land a refresh early then late.
                let now = request_frame_options.vsync_at.unwrap_or_else(Instant::now);
                // Idle display-link ticks must neither consume a frame slot nor
                // wake a demand-driven frame source.
                if has_frame_demand && frame_pacer.should_defer(now, min_frame_interval) {
                    // Don't lose a pending forced render to throttling.
                    deferred_force_render |= force_render;
                    // Deferred by throttling: ask demand-driven platforms to retry.
                    handle
                        .update(&mut cx, |_, window, _| {
                            window.platform_window.schedule_frame();
                        })
                        .with_context(|| {
                            format!(
                                "rescheduling throttled frame for window {:?}",
                                handle.window_id()
                            )
                        })
                        .log_err();
                    // The demand is still unserved; platforms that stop
                    // requesting frames for idle windows need a wakeup to retry.
                    invalidator.wake_platform();
                    #[cfg(feature = "profiler")]
                    profiler::journal::record_frame_skipped(
                        window_id,
                        Instant::now(),
                        if inactive_without_high_rate_input
                            && inactive_frame_interval == min_frame_interval
                        {
                            profiler::journal::FrameSkipReason::InactiveFrameRateLimit
                        } else if aimed == min_frame_interval {
                            profiler::journal::FrameSkipReason::LowPowerFrameRateLimit
                        } else {
                            profiler::journal::FrameSkipReason::ThermalFrameRateLimit
                        },
                    );
                    return;
                }

                let pending_next_frame_callbacks = next_frame_callbacks.take();
                if !pending_next_frame_callbacks.is_empty() {
                    let callbacks_at = Instant::now();
                    handle
                        .update(&mut cx, |_, window, cx| {
                            window.frame_vsync = request_frame_options.vsync_at;
                            for callback in pending_next_frame_callbacks {
                                callback(window, cx);
                            }
                            window.frame_vsync = None;
                        })
                        .with_context(|| {
                            format!(
                                "running next-frame callbacks for window {:?}",
                                handle.window_id()
                            )
                        })
                        .log_err();
                    hitch::part(hitch::CALLBACKS, callbacks_at.elapsed());
                }

                let should_draw = invalidator.is_dirty() || force_render;
                if force_render {
                    redraw_census::note("forced render", std::panic::Location::caller());
                }
                if hold_rate && !should_draw {
                    redraw_census::note("present: high-rate input", std::panic::Location::caller());
                }
                let needs_present = request_frame_options.require_presentation
                    || needs_present.get()
                    || hold_rate;
                let hold = if should_draw {
                    cx.update(|cx| {
                        let budget = cx.frame_hold.asked.take()?;
                        cx.frame_hold.until = Some(Instant::now() + budget);
                        Some(())
                    })
                } else {
                    None
                };
                if hold.is_some() {
                    measure("frame duration", || {
                        let held_at = Instant::now();
                        let inner = hitch::parts_sum();
                        draw_held(&handle, &mut cx, force_render);
                        // The wait alone: the draw within it is counted by its own parts.
                        let waited = held_at.elapsed().saturating_sub(hitch::parts_sum().saturating_sub(inner));
                        hitch::part(hitch::HOLD, waited);
                        let _ = cx.update(|cx| {
                            let site = cx.frame_hold.site.take();
                            let slowest = cx.frame_hold.slowest.take();
                            hitch::hold(site, waited, slowest);
                        });
                    })
                } else if should_draw {
                    measure("frame duration", || {
                        handle
                            .update(&mut cx, |_, window, cx| {
                                #[cfg(feature = "profiler")]
                                window
                                    .window_profiler
                                    .record_frame_signal(request_frame_options.signal_at);
                                if force_render {
                                    // Bypass cached view reuse so we don't replay stale
                                    // atlas tile references after a GPU device recovery.
                                    window.refresh();
                                }
                                let arena_clear_needed = window.draw(cx);
                                window.present();
                                arena_clear_needed.clear(cx);
                            })
                            .with_context(|| {
                                format!(
                                    "drawing and presenting frame for window {:?}",
                                    handle.window_id()
                                )
                            })
                            .log_err();
                    })
                } else if needs_present {
                    handle
                        .update(&mut cx, |_, window, _| window.present())
                        .with_context(|| {
                            format!("presenting frame for window {:?}", handle.window_id())
                        })
                        .log_err();
                }

                handle
                    .update(&mut cx, |_, window, _| {
                        if window.invalidator.is_dirty()
                            || !window.next_frame_callbacks.borrow().is_empty()
                        {
                            window.platform_window.schedule_frame();
                        }
                    })
                    .with_context(|| {
                        format!(
                            "scheduling follow-up frame for window {:?}",
                            handle.window_id()
                        )
                    })
                    .log_err();

                // Platforms that stop requesting frames for idle windows only
                // deliver another request after a wakeup. If demand remains
                // after this frame (the window was re-invalidated mid-draw, or
                // animations scheduled next-frame callbacks), re-arm the frame
                // source explicitly.
                if invalidator.is_dirty() || !next_frame_callbacks.borrow().is_empty() {
                    invalidator.wake_platform();
                }
                #[cfg(feature = "profiler")]
                if !should_draw {
                    profiler::journal::record_frame_skipped(
                        window_id,
                        Instant::now(),
                        profiler::journal::FrameSkipReason::NoRenderNeeded,
                    );
                }
            }
        }));
        invalidator.set_platform_waker(platform_window.frame_waker());
        platform_window.on_visual_viewport_changed(Box::new({
            let mut cx = cx.to_async();
            move || {
                handle
                    .update(&mut cx, |_, window, _| window.refresh())
                    .with_context(|| {
                        format!(
                            "handling visual viewport change for window {:?}",
                            handle.window_id()
                        )
                    })
                    .log_err();
            }
        }));
        platform_window.on_insets_changed(Box::new({
            let mut cx = cx.to_async();
            move |_| {
                handle
                    .update(&mut cx, |_, window, _| window.fact_changed(Facts::INSETS))
                    .with_context(|| {
                        format!("handling insets change for window {:?}", handle.window_id())
                    })
                    .log_err();
            }
        }));
        platform_window.on_resize(Box::new({
            let mut cx = cx.to_async();
            move |_, _| {
                handle
                    .update(&mut cx, |_, window, cx| window.bounds_changed(cx))
                    .with_context(|| format!("handling resize for window {:?}", handle.window_id()))
                    .log_err();
            }
        }));
        platform_window.on_moved(Box::new({
            let mut cx = cx.to_async();
            move || {
                handle
                    .update(&mut cx, |_, window, cx| window.bounds_changed(cx))
                    .with_context(|| format!("handling move for window {:?}", handle.window_id()))
                    .log_err();
            }
        }));
        platform_window.on_display_changed(Box::new({
            let cx = cx.to_async();
            move || cx.update(|cx| Window::display_changed(handle, cx))
        }));
        platform_window.on_appearance_changed(Box::new({
            let cx = cx.to_async();
            let foreground_executor = cx.foreground_executor().clone();
            move || {
                let mut cx = cx.clone();
                // Defer the update because changing the AppKit appearance may
                // synchronously invoke this callback while App is already borrowed.
                foreground_executor
                    .spawn(async move {
                        handle
                            .update(&mut cx, |_, window, cx| window.appearance_changed(cx))
                            .with_context(|| {
                                format!(
                                    "handling appearance change for window {:?}",
                                    handle.window_id()
                                )
                            })
                            .log_err();
                    })
                    .detach();
            }
        }));
        platform_window.on_button_layout_changed(Box::new({
            let mut cx = cx.to_async();
            move || {
                handle
                    .update(&mut cx, |_, window, cx| window.button_layout_changed(cx))
                    .with_context(|| {
                        format!(
                            "handling button layout change for window {:?}",
                            handle.window_id()
                        )
                    })
                    .log_err();
            }
        }));
        platform_window.on_active_status_change(Box::new({
            let mut cx = cx.to_async();
            move |active| {
                handle
                    .update(&mut cx, |_, window, cx| {
                        window.active.set(active);
                        if active {
                            crate::elements::note_input();
                        }
                        window.modifiers = window.platform_window.modifiers();
                        window.capslock = window.platform_window.capslock();
                        window
                            .activation_observers
                            .clone()
                            .retain(|callback| callback(window, cx));

                        window.bounds_changed(cx);
                        window.refresh();

                        SystemWindowTabController::update_last_active(cx, window.handle.id);
                    })
                    .with_context(|| {
                        format!(
                            "handling active status change for window {:?}",
                            handle.window_id()
                        )
                    })
                    .log_err();
            }
        }));
        platform_window.on_visibility_change(Box::new({
            let mut cx = cx.to_async();
            move |_| {
                handle
                    .update(&mut cx, |_, window, cx| {
                        window.refresh_visibility(cx);
                    })
                    .with_context(|| {
                        format!(
                            "handling visibility change for window {:?}",
                            handle.window_id()
                        )
                    })
                    .log_err();
            }
        }));
        platform_window.on_hover_status_change(Box::new({
            let mut cx = cx.to_async();
            move |active| {
                handle
                    .update(&mut cx, |_, window, cx| {
                        // Only the cursor's shape depends on it: a pointer that leaves is
                        // told of by its exit.
                        window.hovered.set(active);
                        window.reset_cursor_style(cx);
                    })
                    .with_context(|| {
                        format!(
                            "handling hover status change for window {:?}",
                            handle.window_id()
                        )
                    })
                    .log_err();
            }
        }));
        platform_window.on_input({
            let mut cx = cx.to_async();
            Box::new(move |event| {
                let at = Instant::now();
                let result = handle
                    .update(&mut cx, |_, window, cx| window.dispatch_event(event, cx))
                    .with_context(|| {
                        format!("dispatching input for window {:?}", handle.window_id())
                    })
                    .log_err()
                    .unwrap_or(DispatchEventResult::default());
                hitch::input(at.elapsed());
                result
            })
        });
        platform_window.on_hit_test_window_control({
            let mut cx = cx.to_async();
            Box::new(move || {
                handle
                    .update(&mut cx, |_, window, _cx| {
                        // Asked before the pointer's move is dispatched: test where it is now, or
                        // the first press after a refocus lands on a stale area.
                        let hit = window.rendered_frame.hit_test(unzoom_point(window.platform_window.mouse_position()));
                        for (area, hitbox) in &window.rendered_frame.window_control_hitboxes {
                            if hit.ids.contains(&hitbox.id) {
                                return Some(*area);
                            }
                        }
                        None
                    })
                    .with_context(|| {
                        format!(
                            "hit-testing window controls for window {:?}",
                            handle.window_id()
                        )
                    })
                    .log_err()
                    .unwrap_or(None)
            })
        });
        platform_window.on_move_tab_to_new_window({
            let mut cx = cx.to_async();
            Box::new(move || {
                handle
                    .update(&mut cx, |_, _window, cx| {
                        SystemWindowTabController::move_tab_to_new_window(cx, handle.window_id());
                    })
                    .with_context(|| {
                        format!(
                            "moving tab to new window from window {:?}",
                            handle.window_id()
                        )
                    })
                    .log_err();
            })
        });
        platform_window.on_merge_all_windows({
            let mut cx = cx.to_async();
            Box::new(move || {
                handle
                    .update(&mut cx, |_, _window, cx| {
                        SystemWindowTabController::merge_all_windows(cx, handle.window_id());
                    })
                    .with_context(|| {
                        format!("merging all windows into window {:?}", handle.window_id())
                    })
                    .log_err();
            })
        });
        platform_window.on_select_next_tab({
            let mut cx = cx.to_async();
            Box::new(move || {
                handle
                    .update(&mut cx, |_, _window, cx| {
                        SystemWindowTabController::select_next_tab(cx, handle.window_id());
                    })
                    .with_context(|| {
                        format!("selecting next tab for window {:?}", handle.window_id())
                    })
                    .log_err();
            })
        });
        platform_window.on_select_previous_tab({
            let mut cx = cx.to_async();
            Box::new(move || {
                handle
                    .update(&mut cx, |_, _window, cx| {
                        SystemWindowTabController::select_previous_tab(cx, handle.window_id())
                    })
                    .with_context(|| {
                        format!("selecting previous tab for window {:?}", handle.window_id())
                    })
                    .log_err();
            })
        });
        platform_window.on_toggle_tab_bar({
            let mut cx = cx.to_async();
            Box::new(move || {
                handle
                    .update(&mut cx, |_, window, cx| {
                        let tab_bar_visible = window.platform_window.tab_bar_visible();
                        SystemWindowTabController::set_visible(cx, tab_bar_visible);
                    })
                    .with_context(|| {
                        format!("toggling tab bar for window {:?}", handle.window_id())
                    })
                    .log_err();
            })
        });

        if let Some(app_id) = app_id {
            platform_window.set_app_id(&app_id);
        }

        platform_window.map_window().unwrap();

        Ok(Window {
            handle,
            invalidator,
            removed: false,
            platform_window,
            display_id,
            display_observers: SingleSubscriberSet::new(),
            is_resizable,
            is_minimizable,
            soft_shadows: SoftShadows::new(sprite_atlas.clone()),
            sprite_atlas,
            deferred_drops: Vec::new(),
            anim_painted: FxHashMap::default(),
            anim_left: Vec::new(),
            media_layers,
            media_shown: Vec::new(),
            native_attached: FxHashSet::default(),
            native_shown: Vec::new(),
            native_hole: None,
            media_ink: FxHashMap::default(),
            media_opaque: FxHashMap::default(),
            media_held: FxHashMap::default(),
            media_frames: FxHashMap::default(),
            media_tally: Vec::new(),
            media_fallbacks: Vec::new(),
            media_census: Vec::new(),
            media_covers: FxHashMap::default(),
            media_placed: false,
            painting_overlay: false,
            budget_read: None,
            overlay_shown: None,
            anim_swept: Instant::now(),
            text_system,
            text_rendering_mode: cx.text_rendering_mode.clone(),
            rem_size: px(16.),
            rem_size_override_stack: SmallVec::new(),
            viewport_size: content_size,
            layout_engine: Some(TaffyLayoutEngine::new()),
            shed_seen: 0,
            pack_seen: 0,
            shed_at: None,
            shed_room: None,
            keep_ltr: false,
            root: None,
            element_id_stack: ElementIdStack::default(),
            text_style_stack: Vec::new(),
            rendered_entity_stack: Vec::new(),
            element_offset_stack: Vec::new(),
            content_mask_stack: Vec::new(),
            element_opacity: 1.0,
            true_colors: false,
            input_muted: false,
            frame_vsync: None,
            deferred_within: None,
            element_zoom: None,
            look: Look::PLAIN,
            requested_autoscroll: None,
            reveal_focus: None,
            scroll_parents: Vec::new(),
            last_text_input_configuration: None,
            focused_text_input: None,
            rendered_frame: Frame::new(DispatchTree::new(cx.keymap.clone(), cx.actions.clone())),
            next_frame: Frame::new(DispatchTree::new(cx.keymap.clone(), cx.actions.clone())),
            next_frame_callbacks,
            next_hitbox_id: HitboxId(0),
            next_tooltip_id: TooltipId::default(),
            tooltip_bounds: None,
            dirty_views: FxHashSet::default(),
            focus_listeners: SingleSubscriberSet::new(),
            focus_lost_listeners: SingleSubscriberSet::new(),
            focus_lost_path: SmallVec::new(),
            default_prevented: true,
            mouse_position,
            mouse_hit_test: HitTest::default(),
            hover_settled: false,
            idle_moves: 0,
            quiet: None,
            quiet_refused: false,
            press_held: false,
            keyboard_inset: px(0.),
            own_keyboard: false,
            own_input_handler: None,
            keyboard_asked: Cell::new(false),
            raw_touch: None,
            raw_touches: Vec::new(),
            modifiers,
            capslock,
            scale_factor,
            bounds_observers: SingleSubscriberSet::new(),
            appearance,
            appearance_observers: SingleSubscriberSet::new(),
            button_layout_observers: SingleSubscriberSet::new(),
            active,
            animate_unfocused: Cell::new(false),
            visibility,
            visibility_observers: SingleSubscriberSet::new(),
            hovered,
            needs_present,
            live_shadows: FxHashMap::default(),
            live_paths_armed: false,
            live_paths_held: false,
            projections: [crate::Projection::IDENTITY; crate::PROJECTION_SLOTS],
            last_full_draw: Instant::now(),
            input_rate_tracker,
            #[cfg(feature = "profiler")]
            window_profiler: profiler::WindowProfiler::new(handle.window_id())?,
            last_input_modality: InputModality::Mouse,
            input_locked: false,
            touch_gestures: TouchGestureRecognizer::new(
                cx.platform
                    .gestures()
                    .map_or_else(GestureTuning::default, |gestures| gestures.tuning()),
            ),
            touch_scroll_moved: None,
            touch_prediction_enabled: true,
            long_press_timer: None,
            long_press_capture: None,
            touch_lift: false,
            long_press_menus: false,
            refreshing: false,
            hard_refresh: false,
            forced_refresh: false,
            data_dirty: FxHashSet::default(),
            changed: FxHashSet::default(),
            notified: FxHashSet::default(),
            keyed_outer: Vec::new(),
            draw_count: 0,
            draws_again: false,
            shown_draw: Cell::new(u64::MAX),
            keyed_depth: 0,
            keyed_asks: Cell::new(0),
            view_slots: Vec::new(),
            view_paints: Vec::new(),
            punch_from: None,
            view_last: Vec::new(),
            slid: Cell::new(0),
            unpunched: FxHashSet::default(),
            alone: FxHashSet::default(),
            fact_readers: RefCell::default(),
            facts_read: Cell::default(),
            facts_changed: Facts::default(),
            asked_by_element: false,
            each_draw: None,
            each_prepaint: None,
            cache_root: false,
            scrolled_under_pointer: None,
            scroll_gesture: ScrollGesture::default(),
            activation_observers: SingleSubscriberSet::new(),
            focus: None,
            focus_enabled: true,
            auto_tab_stops: false,
            focus_ring: None,
            focus_generation: 0,
            pending_input: None,
            pending_modifier: ModifierState::default(),
            pending_input_observers: SingleSubscriberSet::new(),
            prompt: None,
            client_inset: None,
            image_cache_stack: Vec::new(),
            captured_hitbox: None,
            keyed_due: FxHashMap::default(),
            #[cfg(any(feature = "inspector", debug_assertions))]
            inspector: None,
            #[cfg(feature = "profiler")]
            debug_frame_overlay: crate::debug_overlay::DebugFrameOverlay::new(),
            a11y: A11y::new(
                a11y_active_flag,
                accessibility_force_disabled,
                initial_window_title,
            ),
        })
    }

    pub(crate) fn new_focus_listener(
        &self,
        value: AnyWindowFocusListener,
    ) -> (Subscription, impl FnOnce() + use<>) {
        self.focus_listeners.insert_pending(value)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[expect(missing_docs)]
pub struct DispatchEventResult {
    pub propagate: bool,
    pub default_prevented: bool,
}

/// Indicates which region of the window is visible. Content falling outside of this mask will not be
/// rendered: a rectangle, rounded at its corners as CSS clips `overflow: hidden` to `border-radius`.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
#[repr(C)]
pub struct ContentMask<P: Clone + Debug + Default + PartialEq> {
    /// The bounds
    pub bounds: Bounds<P>,
    /// Each corner's rounding; zero clips square.
    pub corner_radii: Corners<P>,
    /// Alpha ramps at the edges, as CSS `mask-image` fades a scroller's ends.
    pub fade: MaskFade<P>,
}

/// Content fading out toward a mask's edges: transparent at `top`, opaque `top_len` below it,
/// and likewise in from `bottom`, `left` and `right`. A zero length is no ramp.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
#[repr(C)]
pub struct MaskFade<P: Clone + Debug + Default + PartialEq> {
    /// Where the top ramp starts.
    pub top: P,
    /// How far the top ramp runs.
    pub top_len: P,
    /// Where the bottom ramp ends.
    pub bottom: P,
    /// How far the bottom ramp runs.
    pub bottom_len: P,
    /// Where the left ramp starts.
    pub left: P,
    /// How far the left ramp runs.
    pub left_len: P,
    /// Where the right ramp ends.
    pub right: P,
    /// How far the right ramp runs.
    pub right_len: P,
}

impl MaskFade<Pixels> {
    /// Ramps of the given lengths at the edges of `bounds`.
    pub fn within(bounds: Bounds<Pixels>, len: Edges<Pixels>) -> Self {
        MaskFade {
            top: bounds.top(),
            top_len: len.top,
            bottom: bounds.bottom(),
            bottom_len: len.bottom,
            left: bounds.left(),
            left_len: len.left,
            right: bounds.right(),
            right_len: len.right,
        }
    }

    fn scale(&self, factor: f32) -> MaskFade<ScaledPixels> {
        MaskFade {
            top: self.top.scale(factor),
            top_len: self.top_len.scale(factor),
            bottom: self.bottom.scale(factor),
            bottom_len: self.bottom_len.scale(factor),
            left: self.left.scale(factor),
            left_len: self.left_len.scale(factor),
            right: self.right.scale(factor),
            right_len: self.right_len.scale(factor),
        }
    }
}

impl<P: Clone + Copy + Debug + Default + PartialEq> ContentMask<P> {
    /// A square mask.
    pub fn new(bounds: Bounds<P>) -> Self {
        ContentMask {
            bounds,
            corner_radii: Corners::default(),
            fade: MaskFade::default(),
        }
    }
}

macro_rules! shift_mask {
    ($p:ty) => {
        impl MaskFade<$p> {
            fn shift(&mut self, d: Point<$p>) {
                self.top = self.top + d.y;
                self.bottom = self.bottom + d.y;
                self.left = self.left + d.x;
                self.right = self.right + d.x;
            }
        }

        impl ContentMask<$p> {
            /// Move the mask, ramps and all, by `d`.
            pub(crate) fn shift(&mut self, d: Point<$p>) {
                self.bounds.origin = point(self.bounds.origin.x + d.x, self.bounds.origin.y + d.y);
                self.fade.shift(d);
            }

            /// Scale the mask's rectangle and move it, `p -> a + p * k`; its rounding and the
            /// length of its ramps stay.
            pub(crate) fn zoom(&mut self, a: Point<$p>, k: f32) {
                let b = self.bounds;
                self.bounds = Bounds {
                    origin: point(a.x + b.origin.x * k, a.y + b.origin.y * k),
                    size: size(b.size.width * k, b.size.height * k),
                };
                let f = &mut self.fade;
                (f.top, f.bottom, f.left, f.right) = (a.y + f.top * k, a.y + f.bottom * k, a.x + f.left * k, a.x + f.right * k);
            }
        }
    };
}
shift_mask!(Pixels);
shift_mask!(ScaledPixels);

impl ContentMask<ScaledPixels> {
    /// Whether this only clips what is drawn in `area` to its rectangle: no rounded corner or
    /// fade reaches it.
    pub(crate) fn is_square_over(&self, area: &Bounds<ScaledPixels>) -> bool {
        let (r, f) = (&self.corner_radii, &self.fade);
        let radii = [r.top_left.0, r.top_right.0, r.bottom_right.0, r.bottom_left.0];
        let faded = f.top_len.0 > 0. || f.bottom_len.0 > 0. || f.left_len.0 > 0. || f.right_len.0 > 0.;
        if radii == [0.; 4] && !faded {
            return true;
        }
        let edges = |b: &Bounds<ScaledPixels>| {
            [b.origin.x.0, b.origin.y.0, b.origin.x.0 + b.size.width.0, b.origin.y.0 + b.size.height.0]
        };
        let (m, a) = (edges(&self.bounds), edges(&area.intersect(&self.bounds)));
        (radii == [0.; 4] || Self::clear_of_corners(radii, m, a))
            && (f.top_len.0 <= 0. || a[1] >= f.top.0 + f.top_len.0)
            && (f.bottom_len.0 <= 0. || a[3] <= f.bottom.0 - f.bottom_len.0)
            && (f.left_len.0 <= 0. || a[0] >= f.left.0 + f.left_len.0)
            && (f.right_len.0 <= 0. || a[2] <= f.right.0 - f.right_len.0)
    }

    /// Whether a mask `m` rounded by `radii` covers every pixel centred in `a`, within `m`, whole.
    fn clear_of_corners(radii: [f32; 4], m: [f32; 4], a: [f32; 4]) -> bool {
        if radii.iter().any(|r| 2. * r > (m[2] - m[0]).min(m[3] - m[1])) {
            return false;
        }
        // How far `a` stays in from each side.
        let inset = [a[0] - m[0], a[1] - m[1], m[2] - a[2], m[3] - a[3]];
        // A rounded mask antialiases its straight sides too, which shows off whole pixels.
        if inset.iter().zip(m).any(|(inset, side)| *inset < 0.5 && side.fract() != 0.) {
            return false;
        }
        radii.iter().zip([(0, 1), (2, 1), (2, 3), (0, 3)]).all(|(r, (x, y))| {
            let (dx, dy) = (r - inset[x], r - inset[y]);
            // The arc's own antialiasing starts half a pixel inside it.
            dx <= 0. || dy <= 0. || (*r > 0.5 && dx * dx + dy * dy <= (r - 0.5) * (r - 0.5))
        })
    }

    pub(crate) fn unscale(&self, factor: f32) -> ContentMask<Pixels> {
        let u = |v: ScaledPixels| px(v.0 / factor);
        let b = self.bounds;
        let (c, f) = (self.corner_radii, self.fade);
        ContentMask {
            bounds: Bounds { origin: point(u(b.origin.x), u(b.origin.y)), size: size(u(b.size.width), u(b.size.height)) },
            corner_radii: Corners { top_left: u(c.top_left), top_right: u(c.top_right), bottom_right: u(c.bottom_right), bottom_left: u(c.bottom_left) },
            fade: MaskFade {
                top: u(f.top),
                top_len: u(f.top_len),
                bottom: u(f.bottom),
                bottom_len: u(f.bottom_len),
                left: u(f.left),
                left_len: u(f.left_len),
                right: u(f.right),
                right_len: u(f.right_len),
            },
        }
    }
}

impl ContentMask<Pixels> {
    /// Scale the content mask's pixel units by the given scaling factor.
    pub fn scale(&self, factor: f32) -> ContentMask<ScaledPixels> {
        ContentMask {
            bounds: self.bounds.scale(factor),
            corner_radii: self.corner_radii.scale(factor),
            fade: self.fade.scale(factor),
        }
    }

    /// Intersect the content mask with the given content mask. A corner keeps the rounding of the
    /// mask whose corner it is; one inside both masks' corners is square. Where both fade an
    /// edge, the ramp further in holds: the other's lies outside what shows.
    pub fn intersect(&self, other: &Self) -> Self {
        let bounds = self.bounds.intersect(&other.bounds);
        let most = bounds.size.width.min(bounds.size.height) / 2.;
        let near = |a: Point<Pixels>, b: Point<Pixels>| (a.x - b.x).abs() < px(0.5) && (a.y - b.y).abs() < px(0.5);
        let corner = |at: fn(&Bounds<Pixels>) -> Point<Pixels>, radius: fn(&Corners<Pixels>) -> Pixels| {
            let here = at(&bounds);
            let mine = if near(here, at(&self.bounds)) { radius(&self.corner_radii) } else { px(0.) };
            let theirs = if near(here, at(&other.bounds)) { radius(&other.corner_radii) } else { px(0.) };
            mine.max(theirs).min(most)
        };
        let (a, b) = (&self.fade, &other.fade);
        let pick = |a: (Pixels, Pixels), b: (Pixels, Pixels), a_further_in: bool| {
            if b.1 <= px(0.) || (a.1 > px(0.) && a_further_in) { a } else { b }
        };
        let (top, top_len) = pick((a.top, a.top_len), (b.top, b.top_len), a.top >= b.top);
        let (bottom, bottom_len) = pick((a.bottom, a.bottom_len), (b.bottom, b.bottom_len), a.bottom <= b.bottom);
        let (left, left_len) = pick((a.left, a.left_len), (b.left, b.left_len), a.left >= b.left);
        let (right, right_len) = pick((a.right, a.right_len), (b.right, b.right_len), a.right <= b.right);
        ContentMask {
            bounds,
            corner_radii: Corners {
                top_left: corner(|b| b.origin, |c| c.top_left),
                top_right: corner(|b| b.top_right(), |c| c.top_right),
                bottom_right: corner(|b| b.bottom_right(), |c| c.bottom_right),
                bottom_left: corner(|b| b.bottom_left(), |c| c.bottom_left),
            },
            fade: MaskFade { top, top_len, bottom, bottom_len, left, left_len, right, right_len },
        }
    }
}

impl Window {
    fn mark_view_dirty(&mut self, view_id: EntityId) {
        // Mark ancestor views as dirty. If already in the `dirty_views` set, then all its ancestors
        // should already be dirty.
        for view_id in self
            .rendered_frame
            .dispatch_tree
            .view_path_reversed(view_id)
        {
            if !self.dirty_views.insert(view_id) {
                break;
            }
        }
    }

    pub(crate) fn refresh_visibility(&mut self, cx: &mut App) {
        let visibility = self.platform_window.visibility();
        if self.visibility != visibility {
            self.visibility = visibility;
            #[cfg(feature = "profiler")]
            profiler::journal::record_window_visibility(self.handle.window_id(), visibility);
            self.visibility_observers
                .clone()
                .retain(|callback| callback(visibility, self, cx));
        }
        #[cfg(feature = "profiler")]
        if self.invalidator.is_dirty() || self.needs_present.get() {
            profiler::journal::record_frame_pending(self.handle.window_id(), Instant::now());
        }
    }

    /// Whether the platform is presenting this window's frames (see
    /// [`WindowVisibility`]).
    pub fn visibility(&self) -> WindowVisibility {
        self.visibility
    }

    /// Whether frames drawn for this window will be shown.
    ///
    /// This is not the window's shown/hidden state: a shown window that is
    /// fully behind another window, minimized, or on a sleeping display is not
    /// visible here.
    pub fn is_visible(&self) -> bool {
        self.visibility.is_visible()
    }

    /// Registers a callback to be invoked when the window's visibility changes.
    pub fn observe_window_visibility(
        &self,
        mut callback: impl FnMut(WindowVisibility, &mut Window, &mut App) + 'static,
    ) -> Subscription {
        self.visibility_observers
            .insert(Box::new(move |visibility, window, cx| {
                callback(visibility, window, cx);
                true
            }))
    }

    /// Registers a callback to be invoked when the window appearance changes.
    pub fn observe_window_appearance(
        &self,
        mut callback: impl FnMut(&mut Window, &mut App) + 'static,
    ) -> Subscription {
        self.appearance_observers
            .insert(Box::new(move |window, cx| {
                callback(window, cx);
                true
            }))
    }

    /// Registers a callback to be invoked when the window button layout changes.
    pub fn observe_button_layout_changed(
        &self,
        mut callback: impl FnMut(&mut Window, &mut App) + 'static,
    ) -> Subscription {
        self.button_layout_observers
            .insert(Box::new(move |window, cx| {
                callback(window, cx);
                true
            }))
    }

    /// Replaces the root entity of the window with a new one.
    pub fn replace_root<E>(
        &mut self,
        cx: &mut App,
        build_view: impl FnOnce(&mut Window, &mut Context<E>) -> E,
    ) -> Entity<E>
    where
        E: 'static + Render,
    {
        let view = cx.new(|cx| build_view(self, cx));
        self.root = Some(view.clone().into());
        self.refresh();
        view
    }

    /// Returns the root entity of the window, if it has one.
    pub fn root<E>(&self) -> Option<Option<Entity<E>>>
    where
        E: 'static + Render,
    {
        self.root
            .as_ref()
            .map(|view| view.clone().downcast::<E>().ok())
    }

    /// Obtain a handle to the window that belongs to this context.
    pub fn window_handle(&self) -> AnyWindowHandle {
        self.handle
    }

    /// Mark the window as dirty, scheduling it to be redrawn on the next frame.
    #[track_caller]
    pub fn refresh(&mut self) {
        redraw_census::note("refresh", std::panic::Location::caller());
        if self.invalidator.not_drawing() {
            self.refreshing = true;
            self.hard_refresh = true;
            self.forced_refresh = true;
            self.invalidator.set_dirty(true);
        }
    }

    /// Notes that what is being drawn depends on `fact`.
    pub(crate) fn reads(&self, fact: Facts) {
        if let Some(view) = self.rendered_entity_stack.last() {
            self.facts_read.set(self.facts_read.get().and(fact));
            let mut readers = self.fact_readers.borrow_mut();
            let read = readers.entry(*view).or_default();
            *read = read.and(fact);
        }
    }

    /// Has the next frame draw again the views that read `fact`, and in them only the keyed
    /// subtrees that did.
    #[track_caller]
    pub(crate) fn fact_changed(&mut self, fact: Facts) {
        if !self.cache_root || self.a11y.is_active() {
            return self.refresh();
        }
        if self.invalidator.not_drawing() {
            self.facts_changed = self.facts_changed.and(fact);
            self.invalidator.set_dirty(true);
        }
    }

    /// Marks who read what changed. Each reads it again as it draws.
    fn rerender_fact_readers(&mut self) {
        let changed = self.facts_changed;
        if changed == Facts::default() || self.refreshing {
            return;
        }
        let mut readers = Vec::new();
        self.fact_readers.get_mut().retain(|view, read| {
            let reads = read.meets(changed);
            if reads {
                readers.push(*view);
            }
            !reads
        });
        for view in readers {
            if self.rendered_frame.dispatch_tree.has_view(view) {
                self.rerender(view);
            }
        }
    }

    /// Close this window.
    pub fn remove_window(&mut self) {
        self.removed = true;
    }

    /// Obtain the currently focused [`FocusHandle`]. If no elements are focused, returns `None`.
    pub fn focused(&self, cx: &App) -> Option<FocusHandle> {
        self.reads(Facts::FOCUS);
        self.focus
            .and_then(|id| FocusHandle::for_id(id, &cx.focus_handles))
    }

    /// While focus-lost listeners are being dispatched, returns the closest ancestor of the
    /// previously focused element that can still receive focus, making it a suitable target
    /// for focus restoration. Returns `None` at all other times, or when no such ancestor exists.
    pub fn focus_lost_restore_target(&self, cx: &App) -> Option<FocusHandle> {
        let (_leaf, ancestors) = self.focus_lost_path.split_last()?;
        ancestors.iter().rev().find_map(|id| {
            self.rendered_frame.dispatch_tree.focusable_node_id(*id)?;
            FocusHandle::for_id(*id, &cx.focus_handles)
        })
    }

    /// Move focus to the element associated with the given [`FocusHandle`].
    pub fn focus(&mut self, handle: &FocusHandle, cx: &mut App) {
        if self.set_focus(Some(handle), cx) {
            self.refresh();
        }
    }

    /// Remove focus from all elements within this context's window.
    pub fn blur(&mut self, cx: &mut App) {
        self.set_focus(None, cx);
        self.refresh();
    }

    /// [`Self::focus`], or [`Self::blur`] for `None`, drawing again only what shows where the
    /// focus is: for a caller that changed nothing else, or notified what it did.
    #[track_caller]
    pub fn move_focus(&mut self, to: Option<&FocusHandle>, cx: &mut App) {
        if self.set_focus(to, cx) {
            self.fact_changed(Facts::FOCUS);
        }
    }

    fn set_focus(&mut self, to: Option<&FocusHandle>, cx: &mut App) -> bool {
        let to = to.map(|handle| handle.id);
        if to.is_none() {
            self.clear_pending_keystrokes(cx);
        }
        if !self.focus_enabled || self.focus == to {
            return false;
        }
        self.focus = to;
        self.focus_generation = self.focus_generation.wrapping_add(1);
        if to.is_some() {
            self.reveal_focus = None;
            self.clear_pending_keystrokes(cx);
        }
        true
    }

    /// Turns every clickable element with an id into a tab stop that only the keyboard focuses,
    /// ringed in `ring` while focused from the keyboard. Off until asked, so a mouse-only session
    /// keeps no focus handles for its buttons.
    pub fn set_auto_tab_stops(&mut self, ring: Option<Hsla>) {
        self.auto_tab_stops = true;
        self.focus_ring = ring;
    }

    /// Whether [`Self::set_auto_tab_stops`] is on.
    pub fn auto_tab_stops(&self) -> bool {
        self.auto_tab_stops
    }

    /// Blur the window and don't allow anything in it to be focused again.
    pub fn disable_focus(&mut self, cx: &mut App) {
        self.blur(cx);
        self.focus_enabled = false;
    }

    /// Move focus to next tab stop.
    pub fn focus_next(&mut self, cx: &mut App) {
        if !self.focus_enabled {
            return;
        }

        if let Some(handle) = self.rendered_frame.tab_stops.next(self.focus.as_ref()) {
            self.focus(&handle, cx);
            self.reveal_focus = Some(handle.id);
        }
    }

    /// Move focus to previous tab stop.
    pub fn focus_prev(&mut self, cx: &mut App) {
        if !self.focus_enabled {
            return;
        }

        if let Some(handle) = self.rendered_frame.tab_stops.prev(self.focus.as_ref()) {
            self.focus(&handle, cx);
            self.reveal_focus = Some(handle.id);
        }
    }

    /// Accessor for the text system.
    pub fn text_system(&self) -> &Rc<WindowTextSystem> {
        &self.text_system
    }

    /// The current text style. Which is composed of all the style refinements provided to `with_text_style`.
    pub fn text_style(&self) -> TextStyle {
        let mut style = TextStyle::default();
        for refinement in &self.text_style_stack {
            style.refine(refinement);
        }
        style
    }

    /// Check if the platform window is maximized.
    ///
    /// On some platforms (namely Windows) this is different than the bounds being the size of the display
    pub fn is_maximized(&self) -> bool {
        self.platform_window.is_maximized()
    }

    /// request a certain window decoration (Wayland)
    pub fn request_decorations(&self, decorations: WindowDecorations) {
        self.platform_window.request_decorations(decorations);
    }

    /// Set the exclusive zone for a layer-shell surface: how much screen space it
    /// reserves so other surfaces avoid occluding it (e.g. a panel reserving space).
    /// Positive values reserve that distance from the anchored edge, 0 lets the
    /// surface be moved out of others' exclusive zones, and -1 ignores reserved
    /// space and may extend under other surfaces. (Wayland layer-shell windows only)
    pub fn set_exclusive_zone(&self, zone: Pixels) {
        self.platform_window.set_exclusive_zone(zone);
    }

    /// Set which anchored edge a layer-shell surface's exclusive zone applies to.
    /// This is only needed to disambiguate a corner-anchored surface; otherwise the
    /// edge is deduced from the anchor. The edge must be a single edge the surface
    /// is anchored to, or it is ignored. (Wayland layer-shell windows only)
    #[cfg(all(target_os = "linux", feature = "wayland"))]
    pub fn set_exclusive_edge(&self, edge: crate::layer_shell::Anchor) {
        self.platform_window.set_exclusive_edge(edge);
    }

    /// Start an interactive window resize operation if this window is resizable.
    pub fn start_window_resize(&self, edge: ResizeEdge) {
        if self.is_resizable {
            self.platform_window.start_window_resize(edge);
        }
    }

    /// Linux (wayland) only: Set the window's input region, the area that receives pointer
    /// and touch input. Events outside it pass through to whatever is below the window.
    ///
    /// - `Some(rects)` restricts input to the union of `rects`, in window coordinates.
    /// - `Some(&[])` is an empty region, so the window receives no pointer or touch input.
    /// - `None` resets the region to the default, so the whole window receives input again.
    pub fn set_input_region(&self, region: Option<&[Bounds<Pixels>]>) {
        self.platform_window.set_input_region(region);
    }

    /// Return the `WindowBounds` to indicate that how a window should be opened
    /// after it has been closed
    pub fn window_bounds(&self) -> WindowBounds {
        self.platform_window.window_bounds()
    }

    /// Return the `WindowBounds` excluding insets (Wayland and X11)
    pub fn inner_window_bounds(&self) -> WindowBounds {
        self.platform_window.inner_window_bounds()
    }

    /// Encode the window's native restorable state into an opaque blob.
    /// Returns `None` on platforms without native state restoration or if encoding fails.
    pub fn native_window_state(&self) -> Option<Vec<u8>> {
        self.platform_window.native_window_state()
    }

    /// Restore the window's native state from a blob previously produced
    /// by [`Window::native_window_state`]. A no-op on platforms without native state restoration.
    pub fn restore_native_window_state(&self, state: &[u8]) {
        self.platform_window.restore_native_window_state(state);
    }

    /// Dispatch the given action on the currently focused element.
    pub fn dispatch_action(&mut self, action: Box<dyn Action>, cx: &mut App) {
        let focus_id = self.focused(cx).map(|handle| handle.id);

        let window = self.handle;
        cx.defer(move |cx| {
            window
                .update(cx, |_, window, cx| {
                    let node_id = window.focus_node_id_in_rendered_frame(focus_id);
                    window.dispatch_action_on_node(node_id, action.as_ref(), cx);
                })
                .with_context(|| format!("dispatching action for window {:?}", window.window_id()))
                .log_err();
        })
    }

    pub(crate) fn dispatch_keystroke_observers(
        &mut self,
        keystroke: &Keystroke,
        input_preference: InputPreference,
        action: Option<&dyn Action>,
        context_stack: Vec<KeyContext>,
        cx: &mut App,
    ) {
        cx.keystroke_observers.clone().retain(move |callback| {
            (callback)(
                &KeystrokeEvent {
                    keystroke: keystroke.clone(),
                    input_preference,
                    action: action.map(|action| action.boxed_clone()),
                    context_stack: context_stack.clone(),
                },
                self,
                cx,
            )
        });
    }

    pub(crate) fn dispatch_keystroke_interceptors(
        &mut self,
        keystroke: &Keystroke,
        input_preference: InputPreference,
        context_stack: Vec<KeyContext>,
        cx: &mut App,
    ) {
        cx.keystroke_interceptors.clone().retain(move |callback| {
            (callback)(
                &KeystrokeEvent {
                    keystroke: keystroke.clone(),
                    input_preference,
                    action: None,
                    context_stack: context_stack.clone(),
                },
                self,
                cx,
            )
        });
    }

    /// Schedules the given function to be run at the end of the current effect cycle, allowing entities
    /// that are currently on the stack to be returned to the app.
    pub fn defer(&self, cx: &mut App, f: impl FnOnce(&mut Window, &mut App) + 'static) {
        let handle = self.handle;
        cx.defer(move |cx| {
            handle.update(cx, |_, window, cx| f(window, cx)).ok();
        });
    }

    /// Subscribe to events emitted by a entity.
    /// The entity to which you're subscribing must implement the [`EventEmitter`] trait.
    /// The callback will be invoked a handle to the emitting entity, the event, and a window context for the current window.
    pub fn observe<T: 'static>(
        &mut self,
        observed: &Entity<T>,
        cx: &mut App,
        mut on_notify: impl FnMut(Entity<T>, &mut Window, &mut App) + 'static,
    ) -> Subscription {
        let entity_id = observed.entity_id();
        let observed = observed.downgrade();
        let window_handle = self.handle;
        cx.new_observer(
            entity_id,
            Box::new(move |cx| {
                window_handle
                    .update(cx, |_, window, cx| {
                        if let Some(handle) = observed.upgrade() {
                            on_notify(handle, window, cx);
                            true
                        } else {
                            false
                        }
                    })
                    .unwrap_or(false)
            }),
        )
    }

    /// Subscribe to events emitted by a entity.
    /// The entity to which you're subscribing must implement the [`EventEmitter`] trait.
    /// The callback will be invoked a handle to the emitting entity, the event, and a window context for the current window.
    pub fn subscribe<Emitter, Evt>(
        &mut self,
        entity: &Entity<Emitter>,
        cx: &mut App,
        mut on_event: impl FnMut(Entity<Emitter>, &Evt, &mut Window, &mut App) + 'static,
    ) -> Subscription
    where
        Emitter: EventEmitter<Evt>,
        Evt: 'static,
    {
        let entity_id = entity.entity_id();
        let handle = entity.downgrade();
        let window_handle = self.handle;
        cx.new_subscription(
            entity_id,
            (
                TypeId::of::<Evt>(),
                Box::new(move |event, cx| {
                    window_handle
                        .update(cx, |_, window, cx| {
                            if let Some(entity) = handle.upgrade() {
                                let event = event.downcast_ref().expect("invalid event type");
                                on_event(entity, event, window, cx);
                                true
                            } else {
                                false
                            }
                        })
                        .unwrap_or(false)
                }),
            ),
        )
    }

    /// Register a callback to be invoked when the given `Entity` is released.
    pub fn observe_release<T>(
        &self,
        entity: &Entity<T>,
        cx: &mut App,
        on_release: impl FnOnce(&mut T, &mut Window, &mut App) + 'static,
    ) -> Subscription
    where
        T: 'static,
    {
        let entity_id = entity.entity_id();
        let window_handle = self.handle;
        cx.release_listeners.insert(
            entity_id,
            Box::new(move |entity, cx| {
                let entity = entity.downcast_mut().expect("invalid entity type");
                let _ = window_handle.update(cx, |_, window, cx| on_release(entity, window, cx));
            }),
        )
    }

    /// Creates an [`AsyncWindowContext`], which has a static lifetime and can be held across
    /// await points in async code.
    pub fn to_async(&self, cx: &App) -> AsyncWindowContext {
        AsyncWindowContext::new_context(cx.to_async(), self.handle)
    }

    /// Schedule the given closure to be run directly after the current frame is rendered.
    pub fn on_next_frame(&self, callback: impl FnOnce(&mut Window, &mut App) + 'static) {
        RefCell::borrow_mut(&self.next_frame_callbacks).push(Box::new(callback));
        self.platform_window.schedule_frame();
        // Next-frame callbacks create frame demand without dirtying the
        // window, so the platform's frame source must be woken explicitly.
        self.invalidator.wake_platform();
    }

    /// Schedule a frame to be drawn on the next animation frame.
    ///
    /// This is useful for elements that need to animate continuously, such as a video player or an animated GIF.
    /// It will cause the window to redraw on the next frame, even if no other changes have occurred.
    ///
    /// If called from within a view, it will notify that view on the next frame. Otherwise, it will refresh the entire window.
    ///
    /// Callers driving purely decorative animations (spinners, pulses, and the
    /// like) should prefer [`AnimationExt::with_animation`](crate::AnimationExt::with_animation),
    /// which automatically respects [`App::reduce_motion`]. When using this
    /// method directly for decorative motion, check [`App::reduce_motion`]
    /// and skip the frame request when it is set.
    #[track_caller]
    pub fn request_animation_frame(&self) {
        let entity = self.current_view();
        // Asked from inside a keyed subtree, the subtree rebuilds next frame for itself.
        if self.keyed_depth > 0 {
            redraw_census::note("animation frame (keyed)", std::panic::Location::caller());
            self.keyed_asks.set(self.keyed_asks.get() + 1);
            self.on_next_frame(move |_, cx| redraw_census::quiet(|| cx.notify_motion(entity)));
            return;
        }
        redraw_census::note("animation frame", std::panic::Location::caller());
        self.on_next_frame(move |_, cx| redraw_census::quiet(|| cx.notify_frame(entity)));
    }

    /// [`Self::request_animation_frame`] for `view`, asked after it was built.
    #[track_caller]
    pub fn request_animation_frame_for(&self, view: EntityId) {
        redraw_census::note("animation frame", std::panic::Location::caller());
        self.on_next_frame(move |_, cx| redraw_census::quiet(|| cx.notify_frame(view)));
    }

    /// [`Self::request_animation_frame`] for motion of what the view draws itself: the cached
    /// views inside it reuse their drawing, where an animation frame draws every one afresh.
    #[track_caller]
    pub fn request_slide_frame(&self) {
        if self.keyed_depth > 0 {
            return self.request_animation_frame();
        }
        self.request_rerender_frame(self.current_view());
    }

    /// [`Self::rerender`] in the next frame.
    #[track_caller]
    pub fn request_rerender_frame(&self, view: EntityId) {
        redraw_census::note("slide frame", std::panic::Location::caller());
        self.slid.set(self.draw_count);
        self.on_next_frame(move |window, _| window.rerender_soon(view));
    }

    /// The longest that work waits for a slide to end.
    pub(crate) const SLIDE_PATIENCE: Duration = Duration::from_millis(600);

    /// Something asked for a slide's next frame in this draw.
    pub fn sliding(&self) -> bool {
        self.slid.get() == self.draw_count
    }

    /// Runs `f` once the slide under way has stopped, or next frame if nothing slides: for work a
    /// moving frame has no time to spare for.
    pub fn when_still(&self, f: impl FnOnce(&mut Window, &mut App) + 'static) {
        fn wait(window: &Window, since: Instant, f: impl FnOnce(&mut Window, &mut App) + 'static) {
            window.on_next_frame(move |window, cx| {
                if window.sliding() && since.elapsed() < Window::SLIDE_PATIENCE {
                    wait(window, since, f);
                } else {
                    f(window, cx);
                }
            });
        }
        wait(self, Instant::now(), f);
    }

    /// Notifies `view` of motion [`Self::when_still`].
    pub(crate) fn notify_when_still(&self, view: EntityId) {
        self.when_still(move |_, cx| cx.notify_motion(view));
    }

    /// [`Self::rerender`] for input handled between frames.
    pub fn rerender_soon(&mut self, view: EntityId) {
        self.rerender(view);
        self.invalidator.set_dirty(true);
    }

    /// [`Self::request_animation_frame`] that redraws every view next frame: for motion somewhere
    /// below that only the drawing, not a view, knows about.
    #[track_caller]
    pub fn request_refresh_frame(&self) {
        redraw_census::note("refresh frame", std::panic::Location::caller());
        self.on_next_frame(|window, _| redraw_census::quiet(|| window.refresh()));
    }

    /// Runs all callbacks scheduled via [`Self::on_next_frame`], returning how many ran.
    ///
    /// Tests have no platform frame loop, so this simulates the delivery of the
    /// next frame.
    #[cfg(any(test, feature = "test-support"))]
    pub fn simulate_next_frame(&mut self, cx: &mut App) -> usize {
        let callbacks = self.next_frame_callbacks.take();
        let count = callbacks.len();
        for callback in callbacks {
            callback(self, cx);
        }
        count
    }

    /// Spawn the future returned by the given closure on the application thread pool.
    /// The closure is provided a handle to the current window and an `AsyncWindowContext` for
    /// use within your future.
    #[track_caller]
    pub fn spawn<AsyncFn, R>(&self, cx: &App, f: AsyncFn) -> Task<R>
    where
        R: 'static,
        AsyncFn: AsyncFnOnce(&mut AsyncWindowContext) -> R + 'static,
    {
        let handle = self.handle;
        cx.spawn(async move |app| {
            let mut async_window_cx = AsyncWindowContext::new_context(app.clone(), handle);
            f(&mut async_window_cx).await
        })
    }

    /// Spawn the future returned by the given closure on the application thread
    /// pool, with the given priority. The closure is provided a handle to the
    /// current window and an `AsyncWindowContext` for use within your future.
    #[track_caller]
    pub fn spawn_with_priority<AsyncFn, R>(
        &self,
        priority: Priority,
        cx: &App,
        f: AsyncFn,
    ) -> Task<R>
    where
        R: 'static,
        AsyncFn: AsyncFnOnce(&mut AsyncWindowContext) -> R + 'static,
    {
        let handle = self.handle;
        cx.spawn_with_priority(priority, async move |app| {
            let mut async_window_cx = AsyncWindowContext::new_context(app.clone(), handle);
            f(&mut async_window_cx).await
        })
    }

    /// Notify the window that its bounds have changed.
    ///
    /// This updates internal state like `viewport_size` and `scale_factor` from
    /// the platform window, then notifies observers. Normally called automatically
    /// by the platform's resize callback, but exposed publicly for test infrastructure.
    pub fn bounds_changed(&mut self, cx: &mut App) {
        self.scale_factor = self.platform_window.scale_factor() * ui_zoom();
        self.viewport_size = unzoom_size(self.platform_window.content_size());
        self.mouse_position = unzoom_point(self.platform_window.mouse_position());

        self.refresh();

        self.bounds_observers
            .clone()
            .retain(|callback| callback(self, cx));
    }

    fn display_changed(handle: AnyWindowHandle, cx: &mut App) {
        let moved_to = handle
            .update(cx, |_, window, _| {
                let display_id = window.platform_window.display().map(|display| display.id());
                let moved = display_id != window.display_id;
                window.display_id = display_id;
                moved.then_some(display_id)
            })
            .with_context(|| {
                format!(
                    "handling display change for window {:?}",
                    handle.window_id()
                )
            })
            .log_err()
            .flatten();
        let Some(display_id) = moved_to else {
            return;
        };
        // The platform's notifications about the window and about displays
        // arrive in no guaranteed order, so make sure App knows the display
        // before the window's observers read its state.
        if let Some(display_id) = display_id
            && !cx.knows_display(display_id)
        {
            cx.displays_changed();
        }
        handle
            .update(cx, |_, window, cx| window.notify_display_observers(cx))
            .with_context(|| {
                format!(
                    "notifying display observers for window {:?}",
                    handle.window_id()
                )
            })
            .log_err();
    }

    pub(crate) fn notify_display_observers(&mut self, cx: &mut App) {
        self.display_observers
            .clone()
            .retain(|callback| callback(self, cx));
    }

    /// The time between refreshes of the display the window is on, as of the
    /// platform's last display change notification. Variable refresh rate
    /// displays report their maximum rate. Returns `None` when the platform
    /// doesn't report it.
    pub fn refresh_interval(&self, cx: &App) -> Option<Duration> {
        cx.display_refresh_interval(self.display_id?)
    }

    /// Registers a callback invoked when the window moves to another display
    /// or its display's properties change, for example its refresh
    /// interval. [`Self::refresh_interval`] already returns the new value
    /// when the callback runs.
    pub fn observe_window_display(
        &self,
        mut callback: impl FnMut(&mut Window, &mut App) + 'static,
    ) -> Subscription {
        self.display_observers.insert(Box::new(move |window, cx| {
            callback(window, cx);
            true
        }))
    }

    /// Returns the bounds of the current window in the global coordinate space, which could span across multiple displays.
    pub fn bounds(&self) -> Bounds<Pixels> {
        self.platform_window.bounds()
    }

    /// Returns the regions of this window obscured by system UI and the keyboard.
    pub fn insets(&self) -> WindowInsets {
        self.reads(Facts::INSETS);
        let mut insets = unzoom_insets(self.platform_window.insets());
        insets.ime.bottom = insets.ime.bottom.max(self.keyboard_inset);
        insets
    }

    /// The height of a keyboard the app draws itself, told to whoever asks for [`Self::insets`].
    pub fn set_keyboard_inset(&mut self, height: Pixels) {
        if std::mem::replace(&mut self.keyboard_inset, height) != height {
            self.fact_changed(Facts::INSETS);
        }
    }

    /// Keeps the focused field from the platform while the app's own keyboard types into it: the
    /// system's keyboard neither shows nor learns there is a field. Set while painting the field,
    /// it holds from that frame.
    pub fn set_own_keyboard(&mut self, on: bool) {
        self.own_keyboard = on;
    }

    /// Whether [`Self::set_own_keyboard`] holds.
    pub fn own_keyboard(&self) -> bool {
        self.own_keyboard
    }

    /// Offers every touch to `f` first, as it lands. One it takes makes no gesture, and the rest
    /// of that touch goes to `f` alone, so several fingers can be told apart.
    pub fn set_raw_touch(&mut self, f: Option<RawTouch>) {
        self.raw_touch = f;
    }

    /// Whether the platform holds a field to type into.
    #[cfg(any(test, feature = "test-support"))]
    pub fn has_platform_input_handler(&mut self) -> bool {
        let handler = self.platform_window.take_input_handler();
        let held = handler.is_some();
        if let Some(handler) = handler {
            self.platform_window.set_input_handler(handler);
        }
        held
    }

    fn take_input_handler(&mut self) -> Option<PlatformInputHandler> {
        self.own_input_handler.take().or_else(|| self.platform_window.take_input_handler())
    }

    fn put_input_handler(&mut self, handler: PlatformInputHandler) {
        if self.own_keyboard {
            self.own_input_handler = Some(handler);
        } else {
            self.platform_window.set_input_handler(handler);
        }
    }

    /// Renders the current frame's scene to a texture and returns the pixel data as an RGBA image.
    /// This does not present the frame to screen - useful for visual testing where we want
    /// to capture what would be rendered without displaying it or requiring the window to be visible.
    #[cfg(any(test, feature = "test-support"))]
    pub fn render_to_image(&self) -> anyhow::Result<image::RgbaImage> {
        self.platform_window
            .render_to_image(&self.rendered_frame.scene)
    }

    /// Borrows the most recently rendered frame's scene, so benchmarks can validate their
    /// output and report batch counts without cloning it.
    #[cfg(any(test, feature = "test-support", feature = "bench-support"))]
    pub fn rendered_scene(&self) -> &Scene {
        &self.rendered_frame.scene
    }

    /// Runs what waits for the next frame, as the platform's request for one would, without drawing.
    #[cfg(any(test, feature = "test-support"))]
    pub fn run_next_frame_callbacks(&mut self, cx: &mut App) {
        for callback in self.next_frame_callbacks.take() {
            callback(self, cx);
        }
    }

    /// Returns the quads in the most recently rendered frame's scene, so tests can assert on
    /// painted output without rasterizing the frame. Quad bounds are in scaled pixels and are
    /// not clipped; each quad carries the content mask it will be clipped to when drawn. Quads
    /// whose bounds don't intersect their content mask are culled at paint time and won't appear.
    #[cfg(any(test, feature = "test-support"))]
    pub fn painted_quads(&self) -> Vec<Quad> {
        self.rendered_frame.scene.quads.clone()
    }

    /// How many pictures the most recently rendered frame's scene holds.
    #[cfg(any(test, feature = "test-support"))]
    pub fn painted_images(&self) -> usize {
        self.rendered_frame.scene.polychrome_sprites.len()
    }

    /// Returns the underlines in the most recently rendered frame's scene.
    #[cfg(any(test, feature = "test-support"))]
    pub fn painted_underlines(&self) -> Vec<Underline> {
        self.rendered_frame.scene.underlines.clone()
    }

    /// Where this window's frames go when it is [`WindowKind::Offscreen`]: each one rendered is
    /// handed over as premultiplied BGRA, with the rectangle that changed.
    #[cfg(target_os = "linux")]
    pub fn set_frame_sink(&self, sink: crate::FrameSink) {
        self.platform_window.set_frame_sink(sink);
    }

    /// Input for a [`WindowKind::Offscreen`] window, dispatched as its platform's own would be
    /// once the current update returns.
    #[cfg(target_os = "linux")]
    pub fn inject_input(&self, input: PlatformInput) {
        self.platform_window.inject_input(input);
    }

    /// A [`WindowKind::Offscreen`] window's size in its host's device pixels, at the host's scale.
    #[cfg(target_os = "linux")]
    pub fn set_offscreen_size(&self, device: Size<DevicePixels>, scale: f32) {
        let scale = scale.max(1.);
        let to = size(px(device.width.0 as f32 / scale), px(device.height.0 as f32 / scale));
        self.platform_window.set_offscreen_size(to, scale);
    }

    /// Set the content size of the window.
    pub fn resize(&mut self, to: Size<Pixels>) {
        let zoom = ui_zoom();
        self.platform_window.resize(size(to.width * zoom, to.height * zoom));
    }

    /// Returns whether or not the window is currently fullscreen
    pub fn is_fullscreen(&self) -> bool {
        self.platform_window.is_fullscreen()
    }

    /// Returns whether the window is currently in simple (borderless) fullscreen,
    /// where it covers the entire screen including the menu bar and notch area.
    /// Always `false` on platforms other than macOS.
    pub fn is_simple_fullscreen(&self) -> bool {
        self.platform_window.is_simple_fullscreen()
    }

    pub(crate) fn appearance_changed(&mut self, cx: &mut App) {
        self.appearance = self.platform_window.appearance();

        self.appearance_observers
            .clone()
            .retain(|callback| callback(self, cx));
    }

    pub(crate) fn button_layout_changed(&mut self, cx: &mut App) {
        self.button_layout_observers
            .clone()
            .retain(|callback| callback(self, cx));
    }

    /// Returns the appearance of the current window.
    pub fn appearance(&self) -> WindowAppearance {
        self.appearance
    }

    /// Returns the size of the drawable area within the window.
    pub fn viewport_size(&self) -> Size<Pixels> {
        self.viewport_size
    }

    /// Returns the platform's visible viewport in window-local logical pixels.
    ///
    /// Unlike `viewport_size`, this can shrink or move when the keyboard opens.
    /// During drawing this is a consistent frame snapshot. Outside drawing it
    /// reflects the latest platform sample, not a synchronous geometry query.
    pub fn visual_viewport_bounds(&self) -> Bounds<Pixels> {
        let bounds = self.platform_window.visual_viewport_bounds();
        Bounds::new(unzoom_point(bounds.origin), unzoom_size(bounds.size))
    }

    /// Returns a conservative rectangle avoiding platform-known obscured content.
    ///
    /// Intersects the visual viewport with the full layout area inset by system
    /// safe areas and keyboard occlusion. Unknown overlays cannot be excluded.
    pub fn fully_visible_bounds(&self) -> Bounds<Pixels> {
        let insets = self.insets().effective();
        let viewport = self.viewport_size();
        let left = insets.left.max(Pixels::ZERO).min(viewport.width);
        let top = insets.top.max(Pixels::ZERO).min(viewport.height);
        let right = (viewport.width - insets.right.max(Pixels::ZERO)).max(left);
        let bottom = (viewport.height - insets.bottom.max(Pixels::ZERO)).max(top);
        let safe_bounds = Bounds::from_corners(point(left, top), point(right, bottom));
        let mut visible = safe_bounds.intersect(&self.visual_viewport_bounds());
        visible.size.width = visible.size.width.max(Pixels::ZERO);
        visible.size.height = visible.size.height.max(Pixels::ZERO);
        visible
    }

    /// Requests the virtual keyboard for the currently focused text input.
    ///
    /// Call from a user gesture on platforms that require one. The platform may
    /// decline the request; this does not change focus or the layout viewport.
    pub fn request_virtual_keyboard(&self) {
        // Whose field it is for is known once the next frame has painted it.
        self.keyboard_asked.set(true);
        if self.own_keyboard && self.invalidator.not_drawing() {
            self.invalidator.set_dirty(true);
        }
        self.platform_window.show_soft_keyboard();
    }

    /// Requests dismissal of the virtual keyboard without changing GPUI focus.
    pub fn dismiss_virtual_keyboard(&self) {
        self.platform_window.hide_soft_keyboard();
    }

    /// Returns whether this window is focused by the operating system (receiving key events).
    pub fn is_window_active(&self) -> bool {
        self.active.get()
    }

    /// Keeps this window's animations stepping when it isn't focused and input is idle, for a
    /// window that exists to show moving media (a picture-in-picture).
    pub fn set_animate_unfocused(&self, on: bool) {
        self.animate_unfocused.set(on);
    }

    /// Whether animated pictures in this window move now.
    pub fn animations_run(&self) -> bool {
        self.animate_unfocused.get() || (self.is_window_active() && !crate::elements::animations_asleep())
    }

    /// Returns whether this window is considered to be the window
    /// that currently owns the mouse cursor.
    /// On mac, this is equivalent to `is_window_active`.
    pub fn is_window_hovered(&self) -> bool {
        if cfg!(any(
            target_os = "windows",
            target_os = "linux",
            target_os = "freebsd"
        )) {
            self.hovered.get()
        } else {
            self.is_window_active()
        }
    }

    /// Toggle zoom on the window.
    pub fn zoom_window(&self) {
        self.platform_window.zoom();
    }

    /// Opens the native title bar context menu, useful when implementing client side decorations (Wayland and X11)
    pub fn show_window_menu(&self, position: Point<Pixels>) {
        self.platform_window.show_window_menu(position)
    }

    /// Handle window movement for Linux and macOS.
    /// Tells the compositor to take control of window movement (Wayland and X11)
    ///
    /// Events may not be received during a move operation.
    pub fn start_window_move(&self) {
        self.platform_window.start_window_move()
    }

    /// When using client side decorations, set this to the width of the invisible decorations (Wayland and X11)
    pub fn set_client_inset(&mut self, inset: Pixels) {
        self.client_inset = Some(inset);
        self.platform_window.set_client_inset(inset);
    }

    /// Sets the client-drawn corner radii so platform effects can match the window's shape.
    pub fn set_client_corner_radii(&mut self, radii: Corners<Pixels>) {
        self.platform_window.set_client_corner_radii(radii);
    }

    /// Returns the client_inset value by [`Self::set_client_inset`].
    pub fn client_inset(&self) -> Option<Pixels> {
        self.client_inset
    }

    /// Returns whether the title bar window controls need to be rendered by the application (Wayland and X11)
    pub fn window_decorations(&self) -> Decorations {
        self.platform_window.window_decorations()
    }

    /// Returns whether this window is resizable.
    pub fn is_resizable(&self) -> bool {
        self.is_resizable
    }

    /// Returns whether this window is minimizable.
    pub fn is_minimizable(&self) -> bool {
        self.is_minimizable
    }

    /// Returns the controls supported by the platform.
    pub fn window_controls(&self) -> WindowControls {
        self.platform_window.window_controls()
    }

    /// Updates the window's title at the platform level.
    pub fn set_window_title(&mut self, title: &str) {
        self.platform_window.set_title(title);
        self.a11y.set_window_title(title.to_string());
    }

    /// Sets the position of the macOS traffic light buttons.
    #[cfg(target_os = "macos")]
    pub fn set_traffic_light_position(&self, position: Point<Pixels>) {
        self.platform_window.set_traffic_light_position(position);
    }

    /// Sets the application identifier.
    pub fn set_app_id(&mut self, app_id: &str) {
        self.platform_window.set_app_id(app_id);
    }

    /// Sets the window background appearance.
    pub fn set_background_appearance(&self, background_appearance: WindowBackgroundAppearance) {
        self.platform_window
            .set_background_appearance(background_appearance);
    }

    /// Mark the window as dirty at the platform level.
    pub fn set_window_edited(&mut self, edited: bool) {
        self.platform_window.set_edited(edited);
    }

    /// Set the path of the file this window represents.
    /// On macOS, this sets the window's accessibility document property (AXDocument).
    pub fn set_document_path(&self, path: Option<&std::path::Path>) {
        self.platform_window.set_document_path(path);
    }

    /// Determine the display on which the window is visible.
    pub fn display(&self, cx: &App) -> Option<Rc<dyn PlatformDisplay>> {
        cx.platform
            .displays()
            .into_iter()
            .find(|display| Some(display.id()) == self.display_id)
    }

    /// Show the platform character palette.
    pub fn show_character_palette(&self) {
        self.platform_window.show_character_palette();
    }

    /// The scale factor of the display associated with the window. For example, it could
    /// return 2.0 for a "retina" display, indicating that each logical pixel should actually
    /// be rendered as two pixels on screen.
    pub fn scale_factor(&self) -> f32 {
        self.scale_factor
    }

    /// Overrides the display scale factor for tests.
    #[cfg(any(test, feature = "test-support"))]
    pub fn set_scale_factor(&mut self, scale_factor: f32) {
        self.scale_factor = scale_factor;
        self.refresh();
    }

    /// The size of an em for the base font of the application. Adjusting this value allows the
    /// UI to scale, just like zooming a web page.
    pub fn rem_size(&self) -> Pixels {
        self.rem_size_override_stack
            .last()
            .copied()
            .unwrap_or(self.rem_size)
    }

    /// Sets the size of an em for the base font of the application. Adjusting this value allows the
    /// UI to scale, just like zooming a web page.
    pub fn set_rem_size(&mut self, rem_size: impl Into<Pixels>) {
        self.rem_size = rem_size.into();
    }

    /// Acquire a globally unique identifier for the given ElementId.
    /// Only valid for the duration of the provided closure.
    pub fn with_global_id<R>(
        &mut self,
        element_id: ElementId,
        f: impl FnOnce(&GlobalElementId, &mut Self) -> R,
    ) -> R {
        self.with_id(element_id, |this| {
            let global_id = this.element_id_stack.global_id();

            f(&global_id, this)
        })
    }

    /// Calls the provided closure with the element ID pushed on the stack.
    #[inline]
    pub fn with_id<R>(
        &mut self,
        element_id: impl Into<ElementId>,
        f: impl FnOnce(&mut Self) -> R,
    ) -> R {
        self.element_id_stack.push(element_id.into());
        let result = f(self);
        self.element_id_stack.pop();
        result
    }

    /// Executes the provided function with the specified rem size.
    ///
    /// This method must only be called as part of element drawing.
    // This function is called in a highly recursive manner in editor
    // prepainting, make sure its inlined to reduce the stack burden
    #[inline]
    pub fn with_rem_size<F, R>(&mut self, rem_size: Option<impl Into<Pixels>>, f: F) -> R
    where
        F: FnOnce(&mut Self) -> R,
    {
        self.invalidator.debug_assert_paint_or_prepaint();

        if let Some(rem_size) = rem_size {
            self.rem_size_override_stack.push(rem_size.into());
            let result = f(self);
            self.rem_size_override_stack.pop();
            result
        } else {
            f(self)
        }
    }

    /// The line height associated with the current text style.
    pub fn line_height(&self) -> Pixels {
        self.text_style().line_height_in_pixels(self.rem_size())
    }

    /// Rounds a logical value to the nearest device pixel.
    #[inline]
    pub fn pixel_snap(&self, value: Pixels) -> Pixels {
        px(round_to_device_pixel(value.0, self.scale_factor()) / self.scale_factor())
    }

    /// f64 variant of [`Self::pixel_snap`].
    #[inline]
    pub fn pixel_snap_f64(&self, value: f64) -> f64 {
        let scale_factor = f64::from(self.scale_factor());
        round_half_toward_zero_f64(value * scale_factor) / scale_factor
    }

    /// Snaps a bounds' origin and size to the nearest device pixel.
    #[inline]
    pub fn pixel_snap_bounds(&self, bounds: Bounds<Pixels>) -> Bounds<Pixels> {
        bounds.map(|c| self.pixel_snap(c))
    }

    /// Snaps a point's coordinates to the nearest device pixel.
    #[inline]
    pub fn pixel_snap_point(&self, position: Point<Pixels>) -> Point<Pixels> {
        position.map(|c| self.pixel_snap(c))
    }

    /// Returns the snapped device-space bounds used to paint an underline.
    pub fn underline_bounds(
        &self,
        origin: Point<Pixels>,
        width: Pixels,
        style: &UnderlineStyle,
    ) -> Bounds<ScaledPixels> {
        let scale_factor = self.scale_factor();
        let thickness = self.snap_stroke(style.thickness);
        let height = if style.wavy {
            ScaledPixels(thickness.0 * 3.)
        } else {
            thickness
        };
        Bounds {
            origin: origin.map(|c| ScaledPixels(round_to_device_pixel(c.0, scale_factor))),
            size: size(self.snap_stroke(width), height),
        }
    }

    /// Paints an underline excluding absolute device-space horizontal spans.
    pub fn paint_underline_with_exclusions(
        &mut self,
        origin: Point<Pixels>,
        width: Pixels,
        style: &UnderlineStyle,
        exclusions: &[Range<ScaledPixels>],
    ) {
        self.invalidator.debug_assert_paint();
        let underline = self.underline(origin, width, style);
        if exclusions.is_empty() {
            self.next_frame.scene.insert_primitive(underline);
            return;
        }

        let bounds = underline.bounds.intersect(&underline.content_mask.bounds);
        if bounds.is_empty() {
            return;
        }

        let mut exclusions = exclusions
            .iter()
            .filter_map(|span| {
                let start = span.start.max(bounds.left());
                let end = span.end.min(bounds.right());
                (start < end).then_some(start..end)
            })
            .collect::<SmallVec<[_; 4]>>();
        if exclusions.is_empty() {
            self.next_frame.scene.insert_primitive(underline);
            return;
        }
        exclusions.sort_unstable_by_key(|span| span.start);

        let mut paint_span = |start, end| {
            self.next_frame.scene.insert_primitive(Underline {
                content_mask: ContentMask::new(Bounds::from_corners(
                    point(start, bounds.top()),
                    point(end, bounds.bottom()),
                )),
                ..underline
            });
        };
        let mut start = bounds.left();
        for exclusion in exclusions {
            if start < exclusion.start {
                paint_span(start, exclusion.start);
            }
            start = start.max(exclusion.end);
        }
        if start < bounds.right() {
            paint_span(start, bounds.right());
        }
    }

    fn underline(&self, origin: Point<Pixels>, width: Pixels, style: &UnderlineStyle) -> Underline {
        Underline {
            order: 0,
            pad: 0,
            bounds: self.underline_bounds(origin, width, style),
            content_mask: self.snapped_content_mask(),
            color: self.shade(style.color.unwrap_or_default()).opacity(self.element_opacity()),
            thickness: self.snap_stroke(style.thickness),
            wavy: style.wavy.into(),
        }
    }

    #[inline]
    fn snap_bounds(&self, bounds: Bounds<Pixels>) -> Bounds<ScaledPixels> {
        let scale_factor = self.scale_factor();
        let left = round_to_device_pixel(bounds.left().0, scale_factor);
        let top = round_to_device_pixel(bounds.top().0, scale_factor);
        let right = round_to_device_pixel(bounds.right().0, scale_factor).max(left);
        let bottom = round_to_device_pixel(bounds.bottom().0, scale_factor).max(top);
        Bounds::from_corners(
            point(ScaledPixels(left), ScaledPixels(top)),
            point(ScaledPixels(right), ScaledPixels(bottom)),
        )
    }

    /// Rounds half-to-zero but clamps any non-zero input up to 1 dp so thin strokes do not disappear.
    #[inline]
    fn snap_stroke(&self, value: Pixels) -> ScaledPixels {
        ScaledPixels(round_stroke_to_device_pixel(value.0, self.scale_factor()))
    }

    #[inline]
    fn snap_border_widths(&self, edges: Edges<Pixels>) -> Edges<ScaledPixels> {
        edges.map(|e| self.snap_stroke(*e))
    }

    /// Floors the near edge and ceils the far edge, producing a strict superset of the raw region.
    #[inline]
    fn cover_bounds(&self, bounds: Bounds<Pixels>) -> Bounds<ScaledPixels> {
        let scale_factor = self.scale_factor();
        let left = floor_to_device_pixel(bounds.left().0, scale_factor);
        let top = floor_to_device_pixel(bounds.top().0, scale_factor);
        let right = ceil_to_device_pixel(bounds.right().0, scale_factor).max(left);
        let bottom = ceil_to_device_pixel(bounds.bottom().0, scale_factor).max(top);
        Bounds::from_corners(
            point(ScaledPixels(left), ScaledPixels(top)),
            point(ScaledPixels(right), ScaledPixels(bottom)),
        )
    }

    #[inline]
    fn snapped_content_mask(&self) -> ContentMask<ScaledPixels> {
        let mask = self.content_mask();
        ContentMask {
            bounds: self.cover_bounds(mask.bounds),
            corner_radii: mask.corner_radii.scale(self.scale_factor()),
            fade: mask.fade.scale(self.scale_factor()),
        }
    }

    /// Call to prevent the default action of an event. Currently only used to prevent
    /// parent elements from becoming focused on mouse down.
    pub fn prevent_default(&mut self) {
        self.default_prevented = true;
    }

    /// Obtain whether default has been prevented for the event currently being dispatched.
    pub fn default_prevented(&self) -> bool {
        self.default_prevented
    }

    /// Determine whether the given action is available along the dispatch path to the currently focused element.
    pub fn is_action_available(&self, action: &dyn Action, cx: &App) -> bool {
        let node_id =
            self.focus_node_id_in_rendered_frame(self.focused(cx).map(|handle| handle.id));
        self.rendered_frame
            .dispatch_tree
            .is_action_available(action, node_id)
    }

    /// Determine whether the given action is available along the dispatch path to the given focus_handle.
    pub fn is_action_available_in(&self, action: &dyn Action, focus_handle: &FocusHandle) -> bool {
        let node_id = self.focus_node_id_in_rendered_frame(Some(focus_handle.id));
        self.rendered_frame
            .dispatch_tree
            .is_action_available(action, node_id)
    }

    /// The position of the mouse relative to the window.
    pub fn mouse_position(&self) -> Point<Pixels> {
        if self.quiet.is_some() {
            return unzoom_point(self.platform_window.mouse_position());
        }
        self.mouse_position
    }

    /// The area round the pointer in which its moves tell nothing: every hitbox either holds all
    /// of it or none, and nothing in it follows the pointer. `None` for one too small to be worth
    /// it, or while a listener anywhere hears every move.
    fn quiet_area(&self) -> Option<Bounds<Pixels>> {
        const WORTHWHILE: Pixels = px(24.);
        let frame = &self.rendered_frame;
        if frame.mouse_hears.contains(&Hears(Hears::MOVE)) {
            return None;
        }
        let at = self.mouse_position;
        let mut area = Bounds::new(Point::default(), self.viewport_size);
        if !area.contains(&at) {
            return None;
        }
        for hitbox in &frame.hitboxes {
            let bounds = hitbox.bounds.intersect(&hitbox.content_mask.bounds);
            if bounds.is_empty() {
                continue;
            }
            if bounds.contains(&at) {
                if hitbox.follows {
                    return None;
                }
                area = area.intersect(&bounds);
            } else if area.intersects(&bounds) {
                // Of the sides it lies wholly beyond, cut back the one that leaves the most.
                let (l, t, r, b) = (area.left(), area.top(), area.right(), area.bottom());
                let cut = |l, t, r, b| Bounds::from_corners(point(l, t), point(r, b));
                let sides = [
                    (bounds.right() <= at.x).then(|| cut(bounds.right(), t, r, b)),
                    (bounds.left() > at.x).then(|| cut(l, t, bounds.left(), b)),
                    (bounds.bottom() <= at.y).then(|| cut(l, bounds.bottom(), r, b)),
                    (bounds.top() > at.y).then(|| cut(l, t, r, bounds.top())),
                ];
                let room = |b: &Bounds<Pixels>| b.size.width.0 * b.size.height.0;
                area = sides.into_iter().flatten().max_by(|a, b| room(a).total_cmp(&room(b)))?;
            }
        }
        (area.size.width >= WORTHWHILE && area.size.height >= WORTHWHILE).then_some(area)
    }

    /// Asks the platform for no moves where they tell nothing.
    fn quiet_pointer(&mut self, cx: &mut App) {
        /// Asked again this often, so a pointer that wanders there still counts as input.
        const HOLDS: Duration = Duration::from_secs(30);
        const LOOKS: Duration = Duration::from_secs(1);
        let Some(area) = self.quiet_area() else { return };
        let zoom = ui_zoom();
        if !self.platform_window.still_pointer(Some(area.map(|v| v * zoom))) {
            self.quiet_refused = true;
            return;
        }
        let handle = self.handle;
        let mut was = self.mouse_position();
        let ends = cx.spawn(async move |cx| {
            // Looked at now and then: a platform that fails to say the pointer left is found out,
            // and one that rests is heard again, so nothing runs for it.
            for _ in 0..HOLDS.as_secs() {
                cx.background_executor().timer(LOOKS).await;
                let stays = handle.update(cx, |_, window, _| {
                    let now = window.mouse_position();
                    now != std::mem::replace(&mut was, now) && area.contains(&now)
                });
                if !matches!(stays, Ok(true)) {
                    break;
                }
            }
            handle.update(cx, |_, window, cx| window.hear_pointer(cx)).ok();
        });
        self.quiet = Some((area, ends));
        if !area.contains(&self.mouse_position()) {
            self.hear_pointer(cx);
        }
    }

    /// Has every move of the pointer reported again.
    fn hear_pointer(&mut self, cx: &mut App) {
        self.idle_moves = 0;
        if self.quiet.is_none() {
            return;
        }
        // Read once moves are reported again, or one made in between would go unheard.
        self.platform_window.still_pointer(None);
        self.mouse_position = self.mouse_position();
        let Some((area, _)) = self.quiet.take() else { return };
        if !area.contains(&self.mouse_position) {
            let (position, modifiers) = (self.mouse_position, self.modifiers);
            self.hover_settled = false;
            self.defer(cx, move |window, cx| {
                // Unless a move there was heard meanwhile.
                if window.mouse_position == position && !window.hover_settled {
                    let moved = MouseMoveEvent { position, pressed_button: None, modifiers };
                    window.dispatch_input(PlatformInput::MouseMove(moved), cx);
                }
            });
        }
    }

    /// Where the platform was last asked for no moves, if it still is.
    #[cfg(any(test, feature = "test-support"))]
    pub fn quiet_pointer_area(&self) -> Option<Bounds<Pixels>> {
        self.quiet.as_ref().map(|(area, _)| *area)
    }

    /// Captures the pointer for the given hitbox. While captured, all mouse move and mouse up
    /// events will be routed to listeners that check this hitbox's `is_hovered` status,
    /// regardless of actual hit testing. This enables drag operations that continue
    /// even when the pointer moves outside the element's bounds.
    ///
    /// The capture is automatically released on mouse up.
    pub fn capture_pointer(&mut self, hitbox_id: HitboxId) {
        self.captured_hitbox = Some(hitbox_id);
        self.hover_settled = false;
    }

    /// Releases any active pointer capture.
    pub fn release_pointer(&mut self) {
        self.captured_hitbox = None;
        self.hover_settled = false;
    }

    /// Returns the hitbox that has captured the pointer, if any.
    pub fn captured_hitbox(&self) -> Option<HitboxId> {
        self.captured_hitbox
    }

    /// Captures the current long press for the given entity.
    ///
    /// The capture is released when the gesture ends or is cancelled, or when
    /// a replacement touch begins. A listener must also call
    /// [`Self::prevent_default`] on the started event to claim the gesture.
    pub fn capture_long_press<T: 'static>(&mut self, entity: &Entity<T>) {
        self.long_press_capture = Some(entity.entity_id());
    }

    /// Returns whether the given entity has captured the current long press.
    pub fn has_long_press_capture<T: 'static>(&self, entity: &Entity<T>) -> bool {
        self.long_press_capture == Some(entity.entity_id())
    }

    /// The held long press now carries a drag: its moves and release reach drag listeners as a
    /// pressed pointer's.
    pub(crate) fn lift_touch_drag(&mut self) {
        self.touch_lift = true;
        self.haptic(crate::Haptic::Lift);
    }

    /// Where the finger of the touch under way is now. A pan's scroll steps hold to one axis and
    /// name where it began; this follows the finger itself, for a pan that moves something freely.
    pub fn touch_position(&self) -> Option<Point<Pixels>> {
        self.touch_gestures.finger()
    }

    /// A short tactile tick, where the platform has one.
    pub fn haptic(&self, kind: crate::Haptic) {
        self.platform_window.haptic(kind);
    }

    /// Whether the long press being dispatched is on offer to secondary-click listeners: a touch
    /// screen's press and hold is its right click, which comes before a tooltip.
    pub fn long_press_menus(&self) -> bool {
        self.long_press_menus
    }

    /// The current state of the keyboard's modifiers
    pub fn modifiers(&self) -> Modifiers {
        self.modifiers
    }

    /// Returns true if the last input event was keyboard-based (key press, tab navigation, etc.)
    /// This is used for focus-visible styling to show focus indicators only for keyboard navigation.
    pub fn last_input_was_keyboard(&self) -> bool {
        self.reads(Facts::MODALITY);
        self.last_input_modality == InputModality::Keyboard
    }

    /// Gives back the room the next frame's buffers and layout tree keep for it, once the window
    /// has drawn nothing since the last call: call it on a slow timer. True if it let go.
    pub fn shed_idle_frame(&mut self) -> bool {
        let drawn = std::mem::replace(&mut self.shed_seen, self.draw_count) != self.draw_count;
        if drawn || self.shed_at == Some(self.draw_count) || self.layout_engine.is_none() {
            return false;
        }
        let mut room = self.next_frame.shed();
        room.layout_nodes = self.layout_engine.as_ref().map_or(0, |l| l.last_nodes());
        self.layout_engine = Some(TaffyLayoutEngine::new());
        self.shed_room = Some(room);
        self.shed_at = Some(self.draw_count);
        true
    }

    /// Gives back the tiles of pictures this window no longer shows. Drawing does so as it goes,
    /// which a window at rest never reaches: call it on a slow timer.
    pub fn release_unseen_tiles(&mut self) {
        for image in std::mem::take(&mut self.deferred_drops) {
            if self.image_on_screen(&image) {
                self.deferred_drops.push(image);
            } else {
                self.release_image(&image);
            }
        }
        self.sweep_animation_tiles(Instant::now());
    }

    /// Packs the atlas onto fewer pages once the window has drawn nothing since the last call:
    /// call it on a slow timer. The pixels move as they are, so nothing needs drawing again.
    pub fn pack_idle_atlas(&mut self) -> bool {
        let drawn = std::mem::replace(&mut self.pack_seen, self.draw_count) != self.draw_count;
        if drawn {
            return false;
        }
        let moves = self.sprite_atlas.pack();
        if moves.is_empty() {
            return false;
        }
        for frame in [&mut self.rendered_frame, &mut self.next_frame] {
            for scene in [&mut frame.scene, &mut frame.overlay] {
                scene.follow_atlas(&moves);
            }
            for r in &mut frame.animated {
                moves.follow(&mut r.tile);
            }
        }
        true
    }

    /// The atlas's pages, for a memory census.
    pub fn atlas_pages(&self) -> Vec<crate::AtlasPage> {
        self.sprite_atlas.pages()
    }

    /// Whether content is scrolling under a pointer that has not moved: hover then flips
    /// without a fade, so a row the content carries away is not left animating.
    pub fn scrolling_under_pointer(&self) -> bool {
        self.scrolled_under_pointer.is_some_and(|t| t.elapsed() < Duration::from_millis(200))
    }

    /// Returns whether the last input event came from a touch screen.
    pub fn last_input_was_touch(&self) -> bool {
        self.reads(Facts::MODALITY);
        self.last_input_modality == InputModality::Touch
    }

    /// The current state of the keyboard's capslock
    pub fn capslock(&self) -> Capslock {
        self.capslock
    }

    /// Which draw this is, and whether it replaces one that was never shown: a held frame's.
    pub fn motion_frame(&self) -> (u64, bool) {
        (self.draw_count, self.draws_again)
    }

    /// Produces a new frame and assigns it to `rendered_frame`. To actually show
    /// the contents of the new [`Scene`], use [`Self::present`].
    #[profiling::function]
    pub fn draw(&mut self, cx: &mut App) -> ArenaClearNeeded {
        if let Some(room) = self.shed_room.take() {
            self.next_frame.reserve(&room);
            self.layout_engine = Some(TaffyLayoutEngine::with_capacity(room.layout_nodes));
        }
        self.last_full_draw = Instant::now();
        self.draw_count += 1;
        self.hear_pointer(cx);
        if self.live_paths_held && self.animations_run() {
            self.live_paths_held = false;
            self.arm_live_paths();
        }
        self.sweep_animation_tiles(self.last_full_draw);
        let _timed = draw_stats::Timed::start();
        redraw_census::frame_begins();
        // Drain every draw in profiler builds so a previous frame's
        // first-invalidation timestamp can't be attributed to this one.
        #[cfg(feature = "profiler")]
        let frame_dirty = self.invalidator.take_frame_dirty();
        #[cfg(feature = "profiler")]
        self.window_profiler.begin_draw();

        // Set up the per-App arena for element allocation during this draw.
        // This ensures that multiple test Apps have isolated arenas.
        let arena_scope = ElementArenaScope::enter(&cx.element_arena);

        if self.platform_window.prepare_frame() {
            self.refresh();
        }
        self.invalidate_entities();
        self.rerender_fact_readers();
        cx.entities.clear_accessed();
        debug_assert!(self.rendered_entity_stack.is_empty());
        self.invalidator.set_dirty(false);
        self.requested_autoscroll = None;

        // Restore the previously-used input handler.
        // Place it back into a None slot (left by a previous .take()) so that
        // cached paint_range indices in reuse_paint find the handler at the
        // expected position.
        if let Some(input_handler) = self.take_input_handler() {
            if let Some(slot) = self
                .rendered_frame
                .input_handlers
                .iter_mut()
                .rev()
                .find(|h| h.is_none())
            {
                *slot = Some(input_handler);
            } else {
                self.rendered_frame.input_handlers.push(Some(input_handler));
            }
        }
        if !cx.mode.skip_drawing() {
            self.draw_roots(cx);
            #[cfg(feature = "profiler")]
            {
                let viewport_size = self.viewport_size;
                let scale_factor = self.scale_factor();
                self.debug_frame_overlay.paint(
                    &mut self.next_frame.scene,
                    viewport_size,
                    scale_factor,
                );
            }
        }
        self.dirty_views.clear();
        self.next_frame.window_active = self.active.get();

        // Register requested input handler with the platform window.
        // Use .take() instead of .pop() to preserve Vec length, so that cached
        // paint_range indices remain valid for reuse_paint on the next frame.
        // Search backwards to find the last Some entry, since reuse_paint may
        // have copied None slots from the previous frame. (Fixes #50456)
        let focused_text_input = if let Some(mut input_handler) = self
            .next_frame
            .input_handlers
            .iter_mut()
            .rev()
            .find_map(|h| h.take())
        {
            let accepts_text_input = input_handler.accepts_text_input(self, cx);
            self.put_input_handler(input_handler);
            self.focus.filter(|_| accepts_text_input && !self.own_keyboard)
        } else {
            None
        };
        if focused_text_input.is_some() && focused_text_input != self.focused_text_input {
            self.platform_window.text_input_moved();
        }
        self.apply_text_input_configuration(cx);
        let previous = mem::replace(&mut self.focused_text_input, focused_text_input);
        if previous.is_some() != focused_text_input.is_some() {
            self.platform_window
                .text_input_state_changed(if focused_text_input.is_some() {
                    TextInputStateChange::FocusGained
                } else {
                    TextInputStateChange::FocusLost
                });
        }
        let asked = self.keyboard_asked.replace(false);
        if asked && self.own_keyboard {
            self.platform_window.hide_soft_keyboard();
        }

        self.layout_engine.as_mut().unwrap().clear();
        self.text_system().finish_frame();
        let target = self.viewport_size.scale(self.scale_factor());
        self.next_frame.scene.target = size(target.width.floor(), target.height.floor());
        self.next_frame.finish(&mut self.rendered_frame, &mut self.soft_shadows);

        self.invalidator.set_phase(DrawPhase::Focus);
        let previous_focus_path = self.rendered_frame.focus_path();
        let previous_window_active = self.rendered_frame.window_active;
        mem::swap(&mut self.rendered_frame, &mut self.next_frame);
        self.hover_settled = false;
        self.next_frame.clear();
        let current_focus_path = self.rendered_frame.focus_path();
        let current_window_active = self.rendered_frame.window_active;
        let mut focus_before_listeners = self.focus;

        if previous_focus_path != current_focus_path
            || previous_window_active != current_window_active
        {
            if !previous_focus_path.is_empty() && current_focus_path.is_empty() {
                self.focus_lost_path = previous_focus_path.clone();
                self.focus_lost_listeners
                    .clone()
                    .retain(|listener| listener(self, cx));
                self.focus_lost_path = SmallVec::new();
                // The focus-lost fallback (e.g. a workspace refocusing itself) may target
                // an element that isn't part of the element tree, in which case scheduling
                // a redraw below would dispatch focus-lost again, looping forever. Only
                // track focus movement caused by the focus listeners.
                focus_before_listeners = self.focus;
            }

            let event = WindowFocusEvent {
                previous_focus_path: if previous_window_active {
                    previous_focus_path
                } else {
                    Default::default()
                },
                current_focus_path: if current_window_active {
                    current_focus_path
                } else {
                    Default::default()
                },
            };
            self.focus_listeners
                .clone()
                .retain(|listener| listener(&event, self, cx));
        }

        debug_assert!(self.rendered_entity_stack.is_empty());
        self.record_entities_accessed(cx);
        self.reset_cursor_style(cx);
        self.refreshing = false;
        self.hard_refresh = false;
        self.forced_refresh = false;
        self.facts_changed = Facts::default();
        self.data_dirty.clear();
        self.changed.clear();
        self.notified.clear();
        self.unpunched.clear();
        self.alone.clear();
        self.invalidator.set_phase(DrawPhase::None);
        // Focus listeners may move focus (e.g. a dock forwarding focus to its active
        // panel). `Window::focus` suppresses `refresh` while a draw is in progress, so
        // schedule another frame here to render the new focus state and dispatch the
        // resulting focus events.
        if self.focus != focus_before_listeners {
            self.refresh();
        }
        // Replayed rows run no layout, so nothing else restarts a stepping chain that ended
        // while no animation was on screen.
        if animations_held().is_none()
            && self.animations_run()
            && !cx.reduce_motion()
            && self.rendered_frame.animated.iter().any(|r| r.data.frame_count() > 1)
        {
            crate::elements::wake_animations_in(self, cx, crate::elements::anim_tick());
        }
        self.media_placed = false;
        self.needs_present.set(true);

        #[cfg(feature = "profiler")]
        {
            self.window_profiler
                .set_refresh_interval(self.refresh_interval(cx));
            let draw_duration = self
                .window_profiler
                .end_draw(frame_dirty.dirty_at, frame_dirty.invalidations);
            self.debug_frame_overlay.record_frame(draw_duration);
        }

        // Exit the scope to obtain the arena-clear token this draw owes; the
        // scope's teardown itself happens in `ElementArenaScope::drop`.
        arena_scope.exit(&cx.element_arena)
    }

    fn record_entities_accessed(&mut self, cx: &mut App) {
        let entities = cx.entities.take_accessed();
        let handle = self.handle;
        cx.record_entities_accessed(
            handle,
            // Try moving window invalidator into the Window
            self.invalidator.clone(),
            &entities,
        );
        cx.entities.restore_accessed(entities);
    }

    fn invalidate_entities(&mut self) {
        let mut views = self.invalidator.take_views();
        self.data_dirty.extend(self.invalidator.take_data_views());
        self.changed.extend(self.invalidator.take_changed_views());
        self.alone = self.invalidator.take_alone_views();
        self.alone.retain(|view| !self.data_dirty.contains(view));
        let root = self.root.as_ref().map(|r| r.entity_id());
        for entity in views.drain() {
            // A cached root that only moved or asked for a frame renders again around the
            // views inside it, which nothing told of a change.
            if self.cache_root && Some(entity) == root && !self.changed.contains(&entity) {
                self.unpunched.insert(entity);
            } else if Some(entity) != root
                && self.alone.contains(&entity)
                && self.rendered_frame.dispatch_tree.has_view(entity)
            {
                self.rerender(entity);
                continue;
            } else if Some(entity) == root || !self.rendered_frame.dispatch_tree.has_view(entity) {
                // Cached views learn of change only through their own notify, so a change to the
                // root or to a model they may read redraws them all, as an uncached tree would.
                if !self.refreshing {
                    draw_stats::whole(Some(entity) == root);
                }
                self.refreshing = true;
                self.hard_refresh = true;
            }
            self.notified.insert(entity);
            self.mark_view_dirty(entity);
        }
        self.invalidator.replace_views(views);
    }

    #[profiling::function]
    fn present(&mut self) {
        #[cfg(feature = "profiler")]
        let _foreground_turn = profiler::journal::foreground_turn();
        #[cfg(feature = "profiler")]
        let present_start = Instant::now();
        let presenting = Instant::now();
        if hitch::on() && self.budget_read.is_none_or(|at| at.elapsed() > Duration::from_secs(1)) {
            self.budget_read = Some(presenting);
            if let Some(interval) = self.platform_window.display().and_then(|d| d.refresh_interval()) {
                hitch::set_budget(interval);
            }
        }
        if !self.media_placed {
            self.media_placed = true;
            let probe = draw_stats::probe_start();
            self.place_media_layers();
            draw_stats::probe_since("place_media_layers", probe);
            hitch::part(hitch::PLACE, presenting.elapsed());
            self.draw_held_frames();
            self.place_native_views();
        }
        // Drawn again only when what it shows changed: each drawing waits on the GPU and makes
        // the window's present join the compositor's transaction.
        let overlay = &self.rendered_frame.overlay;
        let shows = (!overlay.is_empty()).then(|| overlay.primitives_hash());
        if shows != self.overlay_shown {
            let probe = draw_stats::probe_start();
            self.overlay_shown = shows;
            let at = Instant::now();
            self.platform_window.draw_overlay(shows.is_some().then_some(overlay));
            hitch::part(hitch::OVERLAY, at.elapsed());
            draw_stats::probe_since("overlay_draw", probe);
            // A drawing that waits on the compositor holds every frame behind it.
            if at.elapsed() > Duration::from_millis(20) && draw_stats::probe_start().is_some() {
                draw_stats::probe("overlay_draw_over_20ms", at.elapsed());
            }
        }
        let probe = draw_stats::probe_start();
        let drawing = Instant::now();
        self.rendered_frame.scene.projections = self.projections;
        self.platform_window.draw(&self.rendered_frame.scene);
        hitch::part(hitch::DRAW, drawing.elapsed());
        draw_stats::probe_since("platform_draw", probe);
        let more = self.invalidator.is_dirty() || !self.next_frame_callbacks.borrow().is_empty();
        draw_stats::presented(presenting.elapsed(), more);
        redraw_census::presented();
        if frame_trace::on() {
            frame_trace::presented();
            for r in self.rendered_frame.animated.iter().filter(|r| r.media.is_none() && r.live.is_none()) {
                let key = (r.data.id.0 as u64) << 32 ^ (r.at.origin.x.0 as i64 as u64) << 16 ^ r.at.origin.y.0 as i64 as u64 | 1 << 63;
                frame_trace::drawn(key, &r.data, r.drawn);
            }
        }
        #[cfg(feature = "profiler")]
        self.window_profiler.record_present(
            present_start,
            Instant::now(),
            self.active.get(),
            !self.next_frame_callbacks.borrow().is_empty(),
        );
        self.needs_present.set(false);
        profiling::finish_frame!();
    }

    /// Presents the most recently drawn frame if it hasn't been presented yet.
    #[cfg(all(test, feature = "profiler"))]
    pub fn present_if_needed(&mut self) {
        if self.needs_present.get() {
            self.present();
        }
    }

    /// Returns a snapshot of the current input-latency histograms.
    #[cfg(feature = "profiler")]
    pub fn input_latency_snapshot(&self) -> profiler::InputLatencySnapshot {
        self.window_profiler.input_latency_snapshot()
    }

    /// Returns a snapshot of the current frame-duration histograms.
    #[cfg(feature = "profiler")]
    pub fn frame_duration_snapshot(&self) -> profiler::FrameDurationSnapshot {
        self.window_profiler.frame_duration_snapshot()
    }

    /// Returns the current mode of the debug frame overlay.
    #[cfg(feature = "profiler")]
    pub fn debug_frame_overlay_mode(&self) -> DebugFrameOverlayMode {
        self.debug_frame_overlay.mode()
    }

    /// Sets the mode of the debug frame overlay and schedules a redraw.
    #[cfg(feature = "profiler")]
    pub fn set_debug_frame_overlay_mode(&mut self, mode: DebugFrameOverlayMode) {
        self.debug_frame_overlay.set_mode(mode);
        self.refresh();
    }

    /// Advances the debug frame overlay through its hidden, frame-time-only,
    /// and detailed modes.
    #[cfg(feature = "profiler")]
    pub fn cycle_debug_frame_overlay_mode(&mut self) {
        self.set_debug_frame_overlay_mode(self.debug_frame_overlay.mode().next());
    }

    /// Clears the debug frame overlay's frame-time statistics, except for the
    /// total frame count, and schedules a redraw.
    #[cfg(feature = "profiler")]
    pub fn reset_debug_frame_overlay_stats(&mut self) {
        self.debug_frame_overlay.reset_stats();
        self.refresh();
    }

    fn draw_roots(&mut self, cx: &mut App) {
        self.invalidator.set_phase(DrawPhase::Prepaint);
        self.tooltip_bounds.take();

        if let Some(wait) = self.a11y.pace(cx.background_executor().now()) {
            self.spawn(cx, async move |cx| {
                let mut wait = Some(wait);
                while let Some(left) = wait {
                    cx.background_executor().timer(left).await;
                    wait = cx
                        .update(|window, cx| {
                            let (more, due) = window.a11y.settle(cx.background_executor().now());
                            if due {
                                window.refresh();
                            }
                            more
                        })
                        .ok()
                        .flatten();
                }
            })
            .detach();
        }
        if self.a11y.is_active() {
            self.a11y.begin_frame();
        }

        let _inspector_width: Pixels = rems(30.0).to_pixels(self.rem_size());
        let root_size = {
            #[cfg(any(feature = "inspector", debug_assertions))]
            {
                if self.inspector.is_some() {
                    let mut size = self.viewport_size;
                    size.width = (size.width - _inspector_width).max(px(0.0));
                    size
                } else {
                    self.viewport_size
                }
            }
            #[cfg(not(any(feature = "inspector", debug_assertions)))]
            {
                self.viewport_size
            }
        };

        // Layout all root elements. Like the root element on the web, which
        // stretches to fill the viewport unless explicitly sized, window roots
        // fill the window when their size is `auto`.
        let scale_factor = self.scale_factor();
        #[cfg(feature = "profiler")]
        let request_layout_start = Instant::now();
        let phase_at = Instant::now();
        let root = self.root.as_ref().unwrap().clone();
        let root_id = root.entity_id();
        if let Some(mut each) = self.each_draw.take() {
            self.with_rendered_view(root_id, |window| each(window, cx));
            self.each_draw.get_or_insert(each);
        }
        let mut root_element = if self.cache_root {
            {
                use crate::Styled as _;
                root.cached(crate::StyleRefinement::default().size_full()).into_any_element()
            }
        } else {
            root.into_any_element()
        };
        let root_layout_id = root_element.request_layout(self, cx);
        let requested_at = Instant::now();
        #[cfg(feature = "profiler")]
        let prepaint_start = Instant::now();
        self.layout_engine
            .as_mut()
            .unwrap()
            .stretch_auto_size_to_fill(root_layout_id, root_size, scale_factor);
        root_element.layout_as_root(root_size.into(), self, cx);
        let laid_out_at = Instant::now();
        self.with_absolute_element_offset(Point::default(), |window| root_element.prepaint(window, cx));
        let prepainted_at = Instant::now();

        #[cfg(any(feature = "inspector", debug_assertions))]
        let inspector_element = self.prepaint_inspector(_inspector_width, cx);
        #[cfg(any(feature = "inspector", debug_assertions))]
        let inspecting = inspector_element.is_some();
        #[cfg(not(any(feature = "inspector", debug_assertions)))]
        let inspecting = false;

        self.prepaint_deferred_draws(cx);
        if let Some(mut each) = self.each_prepaint.take() {
            self.with_rendered_view(root_id, |window| each(window, cx));
            self.each_prepaint.get_or_insert(each);
        }

        let mut prompt_element = None;
        let mut active_drag_element = None;
        let mut tooltip_element = None;
        if let Some(prompt) = self.prompt.take() {
            let mut element = prompt.view.any_view().into_any_element();
            let prompt_layout_id = element.request_layout(self, cx);
            self.layout_engine
                .as_mut()
                .unwrap()
                .stretch_auto_size_to_fill(prompt_layout_id, root_size, scale_factor);
            element.prepaint_as_root(Point::default(), root_size.into(), self, cx);
            prompt_element = Some(element);
            self.prompt = Some(prompt);
        } else if let Some(active_drag) = cx.active_drag.take() {
            let mut element = active_drag.view.clone().into_any_element();
            let offset = self.mouse_position() - active_drag.cursor_offset;
            element.prepaint_as_root(offset, AvailableSpace::min_size(), self, cx);
            active_drag_element = Some(element);
            cx.active_drag = Some(active_drag);
        } else {
            tooltip_element = self.prepaint_tooltip(cx);
        }

        self.mouse_hit_test = self.next_frame.hit_test(self.mouse_position);

        // Now actually paint the elements.
        #[cfg(feature = "profiler")]
        let paint_start = Instant::now();
        self.invalidator.set_phase(DrawPhase::Paint);
        let paint_at = Instant::now();
        root_element.paint(self, cx);
        let (nested_render, nested_layout) = hitch::nested_take();
        let prepaint = (prepainted_at - laid_out_at).saturating_sub(nested_render + nested_layout);
        let phases = [requested_at - phase_at + nested_render, laid_out_at - requested_at + nested_layout, prepaint, paint_at.elapsed()];
        for (i, took) in phases.iter().enumerate() {
            hitch::part(hitch::RENDER + i, *took);
        }
        draw_stats::phases(phases);

        #[cfg(any(feature = "inspector", debug_assertions))]
        self.paint_inspector(inspector_element, cx);

        // Whatever paints after the deferred draws sits over them, so it can't be under a layer.
        let overlay_ok = overlay_layer_enabled()
            && self.platform_window.supports_overlay_layer()
            && prompt_element.is_none()
            && active_drag_element.is_none()
            && tooltip_element.is_none()
            && !inspecting;
        self.paint_deferred_draws(overlay_ok, cx);

        if let Some(mut prompt_element) = prompt_element {
            prompt_element.paint(self, cx);
        } else if let Some(mut drag_element) = active_drag_element {
            drag_element.paint(self, cx);
        } else if let Some(mut tooltip_element) = tooltip_element {
            tooltip_element.paint(self, cx);
        }

        #[cfg(any(feature = "inspector", debug_assertions))]
        self.paint_inspector_hitbox(cx);

        #[cfg(feature = "profiler")]
        self.window_profiler
            .record_draw_phases(profiler::DrawPhases {
                request_layout: prepaint_start.duration_since(request_layout_start),
                prepaint: paint_start.duration_since(prepaint_start),
                paint: Instant::now().duration_since(paint_start),
            });

        // a11y may have been activated/deactivated halfway through the frame
        let a11y_active_start_of_frame = self.a11y.is_active();
        self.a11y.sync_active_flag();
        let a11y_active_end_of_frame = self.a11y.is_active();

        let should_send_a11y_update = a11y_active_start_of_frame && a11y_active_end_of_frame;

        if a11y_active_start_of_frame {
            // Harvest frame metadata for the debug dump while the live window
            // and frame are still in scope.
            let frame_info = crate::window::a11y::debug::FrameDebugInfo {
                viewport_size: self.viewport_size,
                scale_factor: self.scale_factor,
                tab_stop_count: self.next_frame.tab_stops.tab_stop_count(),
            };
            // clear the builder state regardless
            let tree_update = self.a11y.end_frame(frame_info);

            if should_send_a11y_update {
                log::debug!(
                    "Sending a11y tree update: {} nodes",
                    tree_update.nodes.len()
                );
                self.platform_window.a11y_tree_update(tree_update);
            }
        }
    }

    fn prepaint_tooltip(&mut self, cx: &mut App) -> Option<AnyElement> {
        // Use indexing instead of iteration to avoid borrowing self for the duration of the loop.
        for tooltip_request_index in (0..self.next_frame.tooltip_requests.len()).rev() {
            let Some(Some(tooltip_request)) = self
                .next_frame
                .tooltip_requests
                .get(tooltip_request_index)
                .cloned()
            else {
                log::error!("Unexpectedly absent TooltipRequest");
                continue;
            };
            let mut element = tooltip_request.tooltip.view.clone().into_any_element();
            let mouse_position = tooltip_request.tooltip.mouse_position;
            let tooltip_size = element.layout_as_root(AvailableSpace::min_size(), self, cx);

            let mut tooltip_bounds =
                Bounds::new(mouse_position + point(px(1.), px(1.)), tooltip_size);
            let window_bounds = Bounds {
                origin: Point::default(),
                size: self.viewport_size(),
            };

            let before = mouse_position.x - tooltip_bounds.size.width - px(1.);
            if crate::layout_rtl() && before >= Pixels::ZERO {
                tooltip_bounds.origin.x = before;
            } else if tooltip_bounds.right() > window_bounds.right() {
                let new_x = before;
                if new_x >= Pixels::ZERO {
                    tooltip_bounds.origin.x = new_x;
                } else {
                    tooltip_bounds.origin.x = cmp::max(
                        Pixels::ZERO,
                        tooltip_bounds.origin.x - tooltip_bounds.right() - window_bounds.right(),
                    );
                }
            }

            if tooltip_bounds.bottom() > window_bounds.bottom() {
                let new_y = mouse_position.y - tooltip_bounds.size.height - px(1.);
                if new_y >= Pixels::ZERO {
                    tooltip_bounds.origin.y = new_y;
                } else {
                    tooltip_bounds.origin.y = cmp::max(
                        Pixels::ZERO,
                        tooltip_bounds.origin.y - tooltip_bounds.bottom() - window_bounds.bottom(),
                    );
                }
            }

            // It's possible for an element to have an active tooltip while not being painted (e.g.
            // via the `visible_on_hover` method). Since mouse listeners are not active in this
            // case, instead update the tooltip's visibility here.
            let is_visible =
                (tooltip_request.tooltip.check_visible_and_update)(tooltip_bounds, self, cx);
            if !is_visible {
                continue;
            }

            self.with_absolute_element_offset(tooltip_bounds.origin, |window| {
                element.prepaint(window, cx)
            });

            self.tooltip_bounds = Some(TooltipBounds {
                id: tooltip_request.id,
                bounds: tooltip_bounds,
            });
            return Some(element);
        }
        None
    }

    fn prepaint_deferred_draws(&mut self, cx: &mut App) {
        assert_eq!(self.element_id_stack.len(), 0);

        // Process deferred draws in multiple rounds to support nesting.
        // Each round processes all current deferred draws, which may push new ones.
        //
        // The draws are processed in place rather than being moved out of
        // `next_frame.deferred_draws`: `prepaint_index` snapshots that vector's
        // length, so any prepaint range recorded during a round (view caches,
        // nested deferred draws) must index the same vector `reuse_prepaint`
        // slices on the next frame. Moving the draws out and re-appending them
        // shifts the indices of nested draws, causing reused subtrees to graft
        // the wrong deferred draws and panic in the dispatch tree.
        let mut round_start = 0;
        let mut depth = 0;
        loop {
            let round_end = self.next_frame.deferred_draws.len();
            if round_start == round_end {
                break;
            }
            // Limit maximum nesting depth to prevent infinite loops.
            assert!(depth < 10, "Exceeded maximum (10) deferred depth");
            depth += 1;

            // Sort this round by priority.
            let mut traversal_order = (round_start..round_end).collect::<SmallVec<[usize; 8]>>();
            traversal_order.sort_by_key(|ix| self.next_frame.deferred_draws[*ix].priority);

            for deferred_draw_ix in traversal_order {
                let (element, parent_node, current_view, rem_size, absolute_offset, prepaint_range, opacity, zoom, muted, content_mask) = {
                    let deferred_draw = &mut self.next_frame.deferred_draws[deferred_draw_ix];
                    self.element_id_stack
                        .clone_from(&deferred_draw.element_id_stack);
                    self.text_style_stack
                        .clone_from(&deferred_draw.text_style_stack);
                    (
                        deferred_draw.element.take(),
                        deferred_draw.parent_node,
                        deferred_draw.current_view,
                        deferred_draw.rem_size,
                        deferred_draw.absolute_offset,
                        deferred_draw.prepaint_range.clone(),
                        deferred_draw.opacity,
                        deferred_draw.zoom,
                        deferred_draw.input_muted,
                        deferred_draw.content_mask.clone(),
                    )
                };
                self.next_frame.dispatch_tree.set_active_node(parent_node);

                let prepaint_start = self.prepaint_index();
                if let Some(mut element) = element {
                    self.deferred_within = Some(self.next_frame.deferred_draws[deferred_draw_ix].priority);
                    let outer_colors = mem::replace(&mut self.true_colors, self.next_frame.deferred_draws[deferred_draw_ix].true_colors);
                    let ((), accessed_entities) = cx.detect_accessed_entities(|cx| {
                        self.with_rendered_view(current_view, |window| {
                            // Hit areas take the clip its painting does.
                            window.with_content_mask(content_mask, |window| {
                                window.with_rem_size(Some(rem_size), |window| {
                                    window.with_absolute_element_offset(absolute_offset, |window| {
                                        let opacity = (opacity < 1.).then_some(opacity);
                                        window.with_zoom_state(zoom, |window| {
                                            window.with_input_muted(muted, |window| {
                                                window.with_element_opacity(opacity, |window| element.prepaint(window, cx))
                                            })
                                        });
                                    });
                                });
                            });
                        });
                    });
                    self.deferred_within = None;
                    self.true_colors = outer_colors;
                    self.next_frame.deferred_draws[deferred_draw_ix].accessed_entities =
                        accessed_entities;
                    self.next_frame.deferred_draws[deferred_draw_ix].element = Some(element);
                } else {
                    cx.entities.extend_accessed(
                        self.next_frame.deferred_draws[deferred_draw_ix]
                            .accessed_entities
                            .iter()
                            .copied(),
                    );
                    self.reuse_prepaint(prepaint_range);
                }
                let prepaint_end = self.prepaint_index();
                self.next_frame.deferred_draws[deferred_draw_ix].prepaint_range =
                    prepaint_start..prepaint_end;
            }

            self.element_id_stack.clear();
            self.text_style_stack.clear();
            round_start = round_end;
        }
    }

    fn paint_deferred_draws(&mut self, overlay_ok: bool, cx: &mut App) {
        assert_eq!(self.element_id_stack.len(), 0);

        // Paint all deferred draws in priority order.
        // Since prepaint has already processed nested deferreds, we just paint them all.
        if self.next_frame.deferred_draws.len() == 0 {
            return;
        }

        let traversal_order = self.deferred_draw_traversal_order();
        let mut deferred_draws = mem::take(&mut self.next_frame.deferred_draws);
        // Only overlay draws with none but overlay draws after them go in the overlay: one
        // drawn over them by the window would show under the layer.
        let overlay_from = if overlay_ok {
            traversal_order.iter().rposition(|&ix| !deferred_draws[ix].overlay).map_or(0, |i| i + 1)
        } else {
            traversal_order.len()
        };
        for (step, deferred_draw_ix) in traversal_order.into_iter().enumerate() {
            // Painted into one scene, it may replay what it painted last frame from the other.
            let into = step >= overlay_from;
            let from = deferred_draws[deferred_draw_ix].in_overlay;
            if into {
                mem::swap(&mut self.next_frame.scene, &mut self.next_frame.overlay);
            }
            if from {
                mem::swap(&mut self.rendered_frame.scene, &mut self.rendered_frame.overlay);
            }
            self.painting_overlay = into;
            let deferred_draw = &mut deferred_draws[deferred_draw_ix];
            self.element_id_stack
                .clone_from(&deferred_draw.element_id_stack);
            self.next_frame
                .dispatch_tree
                .set_active_node(deferred_draw.parent_node);

            let paint_start = self.paint_index();
            let content_mask = deferred_draw.content_mask;
            if let Some(element) = deferred_draw.element.as_mut() {
                let ((), accessed_entities) = cx.detect_accessed_entities(|cx| {
                    self.with_rendered_view(deferred_draw.current_view, |window| {
                        window.with_content_mask(content_mask, |window| {
                            window.with_rem_size(Some(deferred_draw.rem_size), |window| {
                                let opacity = (deferred_draw.opacity < 1.).then_some(deferred_draw.opacity);
                                window.with_zoom_state(deferred_draw.zoom, |window| {
                                    window.with_input_muted(deferred_draw.input_muted, |window| {
                                        window.with_element_opacity(opacity, |window| {
                                            let outer = mem::replace(&mut window.true_colors, deferred_draw.true_colors);
                                            element.paint(window, cx);
                                            window.true_colors = outer;
                                        })
                                    })
                                });
                            });
                        })
                    })
                });
                deferred_draw.accessed_entities.extend(accessed_entities);
            } else {
                self.reuse_paint(deferred_draw.paint_range.clone());
            }
            let paint_end = self.paint_index();
            // Replayed pictures go where they are drawn now.
            for r in &mut self.next_frame.animated[paint_start.animated_index..paint_end.animated_index] {
                r.overlay = into;
            }
            deferred_draw.paint_range = paint_start..paint_end;
            deferred_draw.in_overlay = into;
            if into {
                mem::swap(&mut self.next_frame.scene, &mut self.next_frame.overlay);
            }
            if from {
                mem::swap(&mut self.rendered_frame.scene, &mut self.rendered_frame.overlay);
            }
            self.painting_overlay = false;
        }
        self.next_frame.deferred_draws = deferred_draws;
        self.element_id_stack.clear();
        // What a layer of its own can't draw, the window draws over the rest after all.
        // The overlay keeps its paint operations, which a reused draw replays next frame.
        if self.next_frame.overlay.needs_window() {
            let frame = &mut self.next_frame;
            frame.scene.append_over(&frame.overlay);
            frame.overlay.drop_primitives();
            for r in &mut frame.animated {
                r.overlay = false;
            }
        }
    }

    fn deferred_draw_traversal_order(&mut self) -> SmallVec<[usize; 8]> {
        let deferred_count = self.next_frame.deferred_draws.len();
        let mut sorted_indices = (0..deferred_count).collect::<SmallVec<[_; 8]>>();
        sorted_indices.sort_by_key(|ix| self.next_frame.deferred_draws[*ix].priority);
        sorted_indices
    }

    pub(crate) fn prepaint_index(&self) -> PrepaintStateIndex {
        PrepaintStateIndex {
            hitboxes_index: self.next_frame.hitboxes.len(),
            tooltips_index: self.next_frame.tooltip_requests.len(),
            deferred_draws_index: self.next_frame.deferred_draws.len(),
            dispatch_tree_index: self.next_frame.dispatch_tree.len(),
            accessed_element_states_index: self.next_frame.accessed_element_states.len(),
            line_layout_index: self.text_system.layout_index(),
            keyed_index: self.next_frame.keyed_prepaint.len(),
        }
    }

    pub(crate) fn draw_ctx(&self) -> DrawCtx {
        DrawCtx {
            element_id_stack: self.element_id_stack.clone(),
            text_style_stack: self.text_style_stack.clone(),
            content_mask_stack: self.content_mask_stack.clone(),
            rendered_entity_stack: self.rendered_entity_stack.clone(),
            element_offset_stack: self.element_offset_stack.clone(),
            image_cache_stack: self.image_cache_stack.clone(),
            rem_size_override_stack: self.rem_size_override_stack.clone(),
            opacity: self.element_opacity,
            input_muted: self.input_muted,
            zoom: self.element_zoom,
            look: self.look,
            true_colors: self.true_colors,
            keep_ltr: self.keep_ltr,
            keyed_outer: self.keyed_outer.clone(),
            keyed_depth: self.keyed_depth,
        }
    }

    /// Runs `f` within the stacks `ctx` recorded, then puts the current ones back.
    pub(crate) fn with_draw_ctx<R>(&mut self, ctx: &DrawCtx, f: impl FnOnce(&mut Self) -> R) -> R {
        let saved = self.draw_ctx();
        self.element_id_stack.clone_from(&ctx.element_id_stack);
        self.text_style_stack.clone_from(&ctx.text_style_stack);
        self.content_mask_stack.clone_from(&ctx.content_mask_stack);
        self.rendered_entity_stack.clone_from(&ctx.rendered_entity_stack);
        self.element_offset_stack.clone_from(&ctx.element_offset_stack);
        self.image_cache_stack.clone_from(&ctx.image_cache_stack);
        self.rem_size_override_stack.clone_from(&ctx.rem_size_override_stack);
        self.element_opacity = ctx.opacity;
        self.input_muted = ctx.input_muted;
        self.element_zoom = ctx.zoom;
        self.look = ctx.look;
        self.true_colors = ctx.true_colors;
        self.keep_ltr = ctx.keep_ltr;
        self.keyed_outer.clone_from(&ctx.keyed_outer);
        self.keyed_depth = ctx.keyed_depth;
        self.note_drawing_view();
        let result = f(self);
        let DrawCtx {
            element_id_stack,
            text_style_stack,
            content_mask_stack,
            rendered_entity_stack,
            element_offset_stack,
            image_cache_stack,
            rem_size_override_stack,
            opacity,
            input_muted,
            zoom,
            look,
            true_colors,
            keep_ltr,
            keyed_outer,
            keyed_depth,
        } = saved;
        self.element_id_stack = element_id_stack;
        self.text_style_stack = text_style_stack;
        self.content_mask_stack = content_mask_stack;
        self.rendered_entity_stack = rendered_entity_stack;
        self.note_drawing_view();
        self.element_offset_stack = element_offset_stack;
        self.image_cache_stack = image_cache_stack;
        self.rem_size_override_stack = rem_size_override_stack;
        self.element_opacity = opacity;
        self.input_muted = input_muted;
        self.element_zoom = zoom;
        self.look = look;
        self.true_colors = true_colors;
        self.keep_ltr = keep_ltr;
        self.keyed_outer = keyed_outer;
        self.keyed_depth = keyed_depth;
        result
    }

    /// Whether a cached view dirty only for a view inside it may reuse its drawing around that
    /// view: not while everything redraws, nor where a reused drawing cannot be trusted.
    pub(crate) fn may_punch(&self, view: EntityId, cx: &App) -> bool {
        !no_replay()
            && !no_punch()
            && !self.refreshing
            && self.keyed_depth == 0
            && self.keyed_outer.is_empty()
            && !self.a11y.is_active()
            && self.element_zoom.is_none()
            && !self.notified.contains(&view)
            && !self.unpunched.contains(&view)
            && !self.is_inspector_picking(cx)
    }

    /// The view just inside `view` on the way to each dirty view inside it: what must be drawn
    /// afresh for `view` to reuse the rest. `None` when one lies in a dirty view that is not.
    pub(crate) fn dirty_inside(&self, view: EntityId) -> Option<FxHashSet<EntityId>> {
        let mut inside = FxHashSet::default();
        for &dirty in &self.dirty_views {
            if dirty == view {
                continue;
            }
            let mut below = None;
            for on_path in self.rendered_frame.dispatch_tree.view_path_reversed(dirty) {
                if on_path == view {
                    if let Some(below) = below {
                        inside.insert(below);
                    }
                    break;
                }
                below = Some(on_path);
            }
        }
        Some(inside)
    }

    /// Draws `view` afresh in the frame being drawn, along with the views holding it. Call it
    /// before prepaint, from a render: a notify then reaches only the next frame.
    pub fn redraw_now(&mut self, view: EntityId) {
        self.notified.insert(view);
        self.mark_view_dirty(view);
    }

    /// Renders `view` again in the frame being drawn, rather than reuse its drawing around the
    /// views inside it; those that did not change still reuse theirs. Call it before prepaint.
    pub fn rerender(&mut self, view: EntityId) {
        self.mark_view_dirty(view);
        self.unpunched.insert(view);
    }

    /// Runs `f` as the root view at the start of every draw, whether the root renders or reuses
    /// its drawing: the place for per-frame work a cached root would otherwise skip.
    pub fn on_each_draw(&mut self, f: impl FnMut(&mut Window, &mut App) + 'static) {
        self.each_draw = Some(Box::new(f));
    }

    /// Runs `f` as the root view once every draw's prepaint is done, deferred draws included.
    pub fn after_each_prepaint(&mut self, f: impl FnMut(&mut Window, &mut App) + 'static) {
        self.each_prepaint = Some(Box::new(f));
    }

    /// Draws the root as a cached view: a frame dirty only for cached views inside it reuses
    /// the rest of its drawing. Its render then runs only when it is notified or refreshed.
    pub fn cache_root(&mut self, on: bool) {
        self.cache_root = on;
    }

    /// Whether `view` draws afresh this frame.
    pub fn view_redraws(&self, view: EntityId) -> bool {
        self.dirty_views.contains(&view)
    }

    /// Renders every view again in the frame being drawn. Keyed subtrees whose keys hold still
    /// replay: nothing they read changed, only what draws them. Call it before layout.
    pub fn rerender_all(&mut self) {
        self.refreshing = true;
    }

    /// Whether any view was told its data changed this frame, not only that it moved.
    pub fn data_changed(&self) -> bool {
        !self.changed.is_empty() || !self.invalidator.inner.borrow().changed_views.is_empty()
    }

    /// One piece of a cached view's reuse around views drawn afresh inside it.
    /// Copies the keyed records of a span of the last frame to `start`. Every one is copied, so
    /// that the ranges recorded around them keep their counts; only those drawn or carried in
    /// that frame move with it, `by` further on and `deeper` in keyed subtrees than they were.
    fn carry_keyed_prepaint(&mut self, range: &Range<PrepaintStateIndex>, start: &PrepaintStateIndex, by: Point<Pixels>, deeper: isize) {
        for spot in &self.rendered_frame.keyed_prepaint[range.start.keyed_index..range.end.keyed_index] {
            if spot.drawn.get() + 1 == self.draw_count {
                let moved = {
                    let at = spot.prepaint.borrow();
                    at.start.moved(&range.start, start)..at.end.moved(&range.start, start)
                };
                *spot.prepaint.borrow_mut() = moved;
                spot.moved.set(spot.moved.get() + by);
                spot.depth.set(spot.depth.get().saturating_add_signed(deeper));
                spot.drawn.set(self.draw_count);
            }
            self.next_frame.keyed_prepaint.push(spot.clone());
        }
    }

    fn carry_keyed_paint(&mut self, range: &Range<PaintIndex>, start: &PaintIndex) {
        for spot in &self.rendered_frame.keyed_paint[range.start.keyed_index..range.end.keyed_index] {
            if spot.drawn.get() == self.draw_count {
                let moved = {
                    let at = spot.paint.borrow();
                    at.start.moved(&range.start, start)..at.end.moved(&range.start, start)
                };
                *spot.paint.borrow_mut() = moved;
            }
            self.next_frame.keyed_paint.push(spot.clone());
        }
    }

    pub(crate) fn reuse_prepaint_open(&mut self, range: Range<PrepaintStateIndex>, open: &mut crate::key_dispatch::OpenReuse) {
        let start = self.prepaint_index();
        self.next_frame.hitboxes.extend(
            self.rendered_frame.hitboxes[range.start.hitboxes_index..range.end.hitboxes_index]
                .iter()
                .cloned(),
        );
        self.next_frame.tooltip_requests.extend(
            self.rendered_frame.tooltip_requests[range.start.tooltips_index..range.end.tooltips_index]
                .iter_mut()
                .map(|request| request.take()),
        );
        self.next_frame.accessed_element_states.extend(
            self.rendered_frame.accessed_element_states
                [range.start.accessed_element_states_index..range.end.accessed_element_states_index]
                .iter()
                .map(|(id, type_id)| (id.clone(), *type_id)),
        );
        self.text_system
            .reuse_layouts(range.start.line_layout_index.clone()..range.end.line_layout_index.clone());
        self.next_frame.dispatch_tree.reuse_open(
            range.start.dispatch_tree_index..range.end.dispatch_tree_index,
            &mut self.rendered_frame.dispatch_tree,
            self.focus,
            open,
        );
        let deferred = &self.rendered_frame.deferred_draws[range.start.deferred_draws_index..range.end.deferred_draws_index];
        self.next_frame.deferred_draws.extend(deferred.iter().map(|d| DeferredDraw {
            current_view: d.current_view,
            parent_node: open.map(d.parent_node).unwrap_or(d.parent_node),
            element_id_stack: d.element_id_stack.clone(),
            text_style_stack: d.text_style_stack.clone(),
            content_mask: d.content_mask,
            rem_size: d.rem_size,
            opacity: d.opacity,
            input_muted: d.input_muted,
            true_colors: d.true_colors,
            zoom: d.zoom,
            priority: d.priority,
            element: None,
            absolute_offset: d.absolute_offset,
            prepaint_range: d.prepaint_range.clone(),
            paint_range: d.paint_range.clone(),
            accessed_entities: d.accessed_entities.clone(),
            overlay: d.overlay,
            in_overlay: d.in_overlay,
        }));
        self.carry_keyed_prepaint(&range, &start, Point::default(), 0);
    }

    /// Whether every deferred draw recorded in `deferred` (indices of the last frame) hangs
    /// off a node in one of `pieces`, so a reuse in those pieces can carry it.
    pub(crate) fn deferred_within(&self, deferred: Range<usize>, pieces: &[Range<usize>]) -> bool {
        self.rendered_frame.deferred_draws[deferred]
            .iter()
            .all(|d| pieces.iter().any(|p| p.contains(&d.parent_node.index())))
    }

    pub(crate) fn reuse_prepaint_close(&mut self, open: &mut crate::key_dispatch::OpenReuse) {
        if self.next_frame.dispatch_tree.reuse_close(open) {
            self.next_frame.focus = self.focus;
        }
    }

    pub(crate) fn reuse_prepaint(&mut self, range: Range<PrepaintStateIndex>) {
        let start = self.prepaint_index();
        self.replay_prepaint(range.clone());
        self.carry_keyed_prepaint(&range, &start, Point::default(), 0);
    }

    fn replay_prepaint(&mut self, range: Range<PrepaintStateIndex>) {
        self.next_frame.hitboxes.extend(
            self.rendered_frame.hitboxes[range.start.hitboxes_index..range.end.hitboxes_index]
                .iter()
                .cloned(),
        );
        self.next_frame.tooltip_requests.extend(
            self.rendered_frame.tooltip_requests
                [range.start.tooltips_index..range.end.tooltips_index]
                .iter_mut()
                .map(|request| request.take()),
        );
        self.next_frame.accessed_element_states.extend(
            self.rendered_frame.accessed_element_states[range.start.accessed_element_states_index
                ..range.end.accessed_element_states_index]
                .iter()
                .map(|(id, type_id)| (id.clone(), *type_id)),
        );
        self.text_system
            .reuse_layouts(range.start.line_layout_index..range.end.line_layout_index);

        let reused_subtree = self.next_frame.dispatch_tree.reuse_subtree(
            range.start.dispatch_tree_index..range.end.dispatch_tree_index,
            &mut self.rendered_frame.dispatch_tree,
            self.focus,
        );

        if reused_subtree.contains_focus() {
            self.next_frame.focus = self.focus;
        }

        self.next_frame.deferred_draws.extend(
            self.rendered_frame.deferred_draws
                [range.start.deferred_draws_index..range.end.deferred_draws_index]
                .iter()
                .map(|deferred_draw| DeferredDraw {
                    current_view: deferred_draw.current_view,
                    parent_node: reused_subtree.refresh_node_id(deferred_draw.parent_node),
                    element_id_stack: deferred_draw.element_id_stack.clone(),
                    text_style_stack: deferred_draw.text_style_stack.clone(),
                    content_mask: deferred_draw.content_mask,
                    rem_size: deferred_draw.rem_size,
                    opacity: deferred_draw.opacity,
                    input_muted: deferred_draw.input_muted,
                    true_colors: deferred_draw.true_colors,
                    zoom: deferred_draw.zoom,
                    priority: deferred_draw.priority,
                    element: None,
                    absolute_offset: deferred_draw.absolute_offset,
                    prepaint_range: deferred_draw.prepaint_range.clone(),
                    paint_range: deferred_draw.paint_range.clone(),
                    accessed_entities: deferred_draw.accessed_entities.clone(),
                    overlay: deferred_draw.overlay,
                    in_overlay: deferred_draw.in_overlay,
                }),
        );
    }

    pub(crate) fn paint_index(&self) -> PaintIndex {
        PaintIndex {
            scene_index: self.next_frame.scene.len(),
            #[cfg(any(test, feature = "test-support"))]
            debug_bounds_index: self.next_frame.debug_bounds_records.len(),
            mouse_listeners_index: self.next_frame.mouse_listeners.len(),
            input_handlers_index: self.next_frame.input_handlers.len(),
            cursor_styles_index: self.next_frame.cursor_styles.len(),
            window_control_index: self.next_frame.window_control_hitboxes.len(),
            accessed_element_states_index: self.next_frame.accessed_element_states.len(),
            tab_handle_index: self.next_frame.tab_stops.paint_index(),
            line_layout_index: self.text_system.layout_index(),
            animated_index: self.next_frame.animated.len(),
            keyed_index: self.next_frame.keyed_paint.len(),
        }
    }

    /// The clip a keyed subtree drawn here sits in, whatever subtree encloses it.
    pub(crate) fn keyed_clip(&self) -> ContentMask<Pixels> {
        let mask = self.content_mask();
        match self.keyed_outer.last() {
            Some((outer, _)) => mask.intersect(outer),
            None => mask,
        }
    }

    /// Prepaints a keyed subtree inside `outer`, everything that clips it.
    pub(crate) fn within_outer<R>(&mut self, outer: ContentMask<Pixels>, f: impl FnOnce(&mut Self) -> R) -> R {
        let own = self.content_mask().bounds;
        self.keyed_outer.push((outer, own));
        let result = f(self);
        self.keyed_outer.pop();
        result
    }

    /// Whether this frame may replay keyed subtrees: nothing redraws everything, and no view
    /// drawing this one was told its data changed.
    pub(crate) fn keyed_may_replay(&self) -> bool {
        self.keyed_may_replay_if(false)
    }

    pub(crate) fn keyed_may_replay_if(&self, pure: bool) -> bool {
        let root = self.root.as_ref().map(|r| r.entity_id());
        !no_replay()
            && !(if pure { self.forced_refresh } else { self.hard_refresh })
            && self.captured_hitbox.is_none()
            && !self.a11y.is_active()
            && !self
                .rendered_entity_stack
                .iter()
                .any(|view| self.data_dirty.contains(view) && !(pure && Some(*view) == root))
            && !self.rendered_entity_stack.last().is_some_and(|view| self.alone.contains(view))
    }

    /// Draws the view being drawn again at `due`, when a keyed subtree in it goes out of date.
    pub(crate) fn redraw_when_due(&mut self, due: scheduler::Instant, cx: &mut App) {
        let view = self.current_view();
        let now = cx.background_executor().now();
        if self.keyed_due.get(&view).is_some_and(|(at, _)| *at <= due && *at > now) {
            return;
        }
        let timer = cx.background_executor().timer(due.saturating_duration_since(now));
        let task = cx.spawn(async move |cx| {
            timer.await;
            cx.update(|cx| cx.notify_motion(view));
        });
        self.keyed_due.insert(view, (due, task));
    }

    /// Why [`Self::keyed_may_replay_if`] said no.
    pub(crate) fn keyed_refused(&self, pure: bool) -> &'static str {
        if self.a11y.is_active() {
            "screen reader"
        } else if self.captured_hitbox.is_some() {
            "captured pointer"
        } else if if pure { self.forced_refresh } else { self.hard_refresh } {
            "whole window redrawn"
        } else {
            "view's data changed"
        }
    }

    /// [`Self::keyed_replays`] for [`crate::Keyed::pure`] subtrees.
    pub fn keyed_replays_pure(&self) -> bool {
        self.keyed_may_replay_if(true)
    }

    /// Whether an accessibility client asked for the tree: then every frame builds it, and
    /// nothing replays.
    pub fn a11y_active(&self) -> bool {
        self.a11y.is_active()
    }

    /// Whether keyed subtrees built now may replay their last drawing; when not, plain elements
    /// draw the same for less.
    pub fn keyed_replays(&self) -> bool {
        self.keyed_may_replay()
    }

    /// Whether a cached view redrawn for this frame redraws the cached views inside it too:
    /// only when it was notified itself. One redrawn for holding a notified view renders as it
    /// did, so what it hands the views inside is unchanged.
    pub(crate) fn refreshes_inside(&self, view: EntityId) -> bool {
        self.refreshing || no_replay() || self.notified.contains(&view)
    }

    /// Tells `told` where something is drawn, now and whenever a keyed subtree holding it is
    /// replayed elsewhere, for what keeps its own record of where things are (text selection).
    /// Call during prepaint.
    pub fn place(&mut self, bounds: Bounds<Pixels>, told: Rc<dyn Fn(Bounds<Pixels>)>) {
        told(bounds);
        self.next_frame.places.push((bounds, told));
    }

    pub(crate) fn places_index(&self) -> usize {
        self.next_frame.places.len()
    }

    /// The places told in this frame from `index` on.
    pub(crate) fn places_since(&self, index: usize) -> Vec<Place> {
        self.next_frame.places[index..].to_vec()
    }

    /// Tells `places` that they moved by `by`.
    pub(crate) fn replay_places(&mut self, places: &mut [Place], by: Point<Pixels>) {
        for (bounds, told) in &mut *places {
            bounds.origin = bounds.origin + by;
            told(*bounds);
        }
        // For a keyed subtree being built around this one.
        self.next_frame.places.extend_from_slice(places);
    }

    /// Runs `f` clipped by nothing, so what it draws carries its own masks alone.
    pub(crate) fn keyed_root<R>(&mut self, f: impl FnOnce(&mut Self) -> R) -> R {
        let all = Bounds { origin: point(px(-1e7), px(-1e7)), size: size(px(2e7), px(2e7)) };
        self.content_mask_stack.push(ContentMask::new(all));
        self.keyed_depth += 1;
        let result = f(self);
        self.keyed_depth -= 1;
        self.content_mask_stack.pop();
        result
    }

    /// Paints a keyed subtree: its primitives keep their own masks and take `outer` on top, shown
    /// through `look`.
    pub(crate) fn keyed_paint(&mut self, outer: ContentMask<Pixels>, look: Look, f: impl FnOnce(&mut Self)) {
        let scale = self.scale_factor();
        self.next_frame.scene.push_outer(outer, scale, look);
        self.keyed_root(f);
        self.next_frame.scene.pop_outer();
    }

    /// Whether a prepaint record holds what a moved replay cannot carry.
    pub(crate) fn prepaint_pins(&self, start: &PrepaintStateIndex, end: &PrepaintStateIndex) -> bool {
        end.tooltips_index > start.tooltips_index || end.deferred_draws_index > start.deferred_draws_index
    }

    /// Everything a prepaint record can be hovered over: its hit areas reach past its bounds
    /// where something hangs outside them.
    pub(crate) fn prepaint_extent(&self, bounds: Bounds<Pixels>, start: &PrepaintStateIndex, end: &PrepaintStateIndex) -> Bounds<Pixels> {
        self.next_frame.hitboxes[start.hitboxes_index..end.hitboxes_index]
            .iter()
            .fold(bounds, |extent, hitbox| extent.union(&hitbox.bounds.intersect(&hitbox.clips[0])))
    }

    /// Whether a paint record holds what a moved replay cannot carry.
    pub(crate) fn paint_pins(&self, start: &PaintIndex, end: &PaintIndex) -> bool {
        end.input_handlers_index > start.input_handlers_index
    }

    pub(crate) fn reuse_paint(&mut self, range: Range<PaintIndex>) {
        let start = self.paint_index();
        self.reuse_paint_by(range.clone(), None);
        self.carry_keyed_paint(&range, &start);
    }

    /// Replays a keyed subtree's last prepaint moved by `by`, its hit areas clipped by the
    /// clip it now sits in. `depth` keyed subtrees, itself included, held it when it was recorded.
    pub(crate) fn reuse_prepaint_shifted(&mut self, range: Range<PrepaintStateIndex>, by: Point<Pixels>, depth: usize) {
        let first = self.next_frame.hitboxes.len();
        let start = self.prepaint_index();
        self.replay_prepaint(range.clone());
        let deeper = self.keyed_outer.len() as isize - depth as isize;
        self.carry_keyed_prepaint(&range, &start, by, deeper);
        let around = self.keyed_outer.get(1..).unwrap_or_default();
        let outer = self.keyed_outer.last().map(|(outer, _)| outer.bounds);
        for hitbox in &mut self.next_frame.hitboxes[first..] {
            hitbox.bounds.origin = hitbox.bounds.origin + by;
            let inside = (hitbox.clips.len() + 1).saturating_sub(depth).max(1);
            hitbox.clips.truncate(inside);
            for clip in &mut hitbox.clips {
                clip.origin = clip.origin + by;
            }
            let own = hitbox.clips.iter().copied().reduce(|a, b| a.intersect(&b)).unwrap_or_default();
            hitbox.content_mask = ContentMask::new(outer.map_or(own, |outer| own.intersect(&outer)));
            hitbox.clips.extend(around.iter().rev().map(|(_, own)| *own));
        }
    }

    pub(crate) fn reuse_paint_shifted(&mut self, range: Range<PaintIndex>, by: Point<Pixels>) {
        let start = self.paint_index();
        self.reuse_paint_by(range.clone(), Some(by));
        self.carry_keyed_paint(&range, &start);
    }

    fn reuse_paint_by(&mut self, range: Range<PaintIndex>, by: Option<Point<Pixels>>) {
        // Cached elements still exist in the frame even when their paint methods don't run.
        #[cfg(any(test, feature = "test-support"))]
        for (selector, bounds) in &self.rendered_frame.debug_bounds_records
            [range.start.debug_bounds_index..range.end.debug_bounds_index]
        {
            self.next_frame
                .record_debug_bounds(selector.clone(), *bounds);
        }
        self.next_frame.cursor_styles.extend(
            self.rendered_frame.cursor_styles
                [range.start.cursor_styles_index..range.end.cursor_styles_index]
                .iter()
                .cloned(),
        );
        self.next_frame.window_control_hitboxes.extend_from_slice(
            &self.rendered_frame.window_control_hitboxes
                [range.start.window_control_index..range.end.window_control_index],
        );
        self.next_frame.input_handlers.extend(
            self.rendered_frame.input_handlers
                [range.start.input_handlers_index..range.end.input_handlers_index]
                .iter_mut()
                .map(|handler| handler.take()),
        );
        self.next_frame.mouse_listeners.extend(
            self.rendered_frame.mouse_listeners
                [range.start.mouse_listeners_index..range.end.mouse_listeners_index]
                .iter_mut()
                .map(|listener| listener.take()),
        );
        self.next_frame.mouse_hears.extend_from_slice(
            &self.rendered_frame.mouse_hears
                [range.start.mouse_listeners_index..range.end.mouse_listeners_index],
        );
        self.next_frame.accessed_element_states.extend(
            self.rendered_frame.accessed_element_states[range.start.accessed_element_states_index
                ..range.end.accessed_element_states_index]
                .iter()
                .map(|(id, type_id)| (id.clone(), *type_id)),
        );
        self.next_frame.tab_stops.replay(
            &self.rendered_frame.tab_stops.insertion_history
                [range.start.tab_handle_index..range.end.tab_handle_index],
        );

        self.text_system
            .reuse_layouts(range.start.line_layout_index..range.end.line_layout_index);
        let scenes = range.start.scene_index..range.end.scene_index;
        match by {
            None => self.next_frame.scene.replay(scenes, &self.rendered_frame.scene),
            Some(by) => {
                let scale = self.scale_factor();
                self.next_frame.scene.replay_shifted(scenes, &self.rendered_frame.scene, by, scale)
            }
        }
        let first = self.next_frame.animated.len();
        self.next_frame.animated.extend(
            self.rendered_frame.animated[range.start.animated_index..range.end.animated_index]
                .iter()
                .cloned(),
        );
        if let Some(by) = by {
            let scaled = point(ScaledPixels(by.x.0 * self.scale_factor()), ScaledPixels(by.y.0 * self.scale_factor()));
            for sprite in &mut self.next_frame.animated[first..] {
                sprite.at.origin = point(sprite.at.origin.x + scaled.x, sprite.at.origin.y + scaled.y);
                sprite.visible.origin = sprite.visible.origin + by;
                sprite.image.origin = sprite.image.origin + by;
            }
        }
    }

    /// Push a text style onto the stack, and call a function with that style active.
    /// Use [`Window::text_style`] to get the current, combined text style. This method
    /// should only be called as part of element drawing.
    pub fn with_text_style<F, R>(&mut self, style: Option<TextStyleRefinement>, f: F) -> R
    where
        F: FnOnce(&mut Self) -> R,
    {
        self.invalidator.debug_assert_paint_or_prepaint();
        if let Some(style) = style {
            self.text_style_stack.push(style);
            let result = f(self);
            self.text_style_stack.pop();
            result
        } else {
            f(self)
        }
    }

    /// Updates the cursor style at the platform level. This method should only be called
    /// during the paint phase of element drawing.
    pub fn set_cursor_style(&mut self, style: CursorStyle, hitbox: &Hitbox) {
        self.invalidator.debug_assert_paint();
        self.next_frame.cursor_styles.push(CursorStyleRequest {
            hitbox_id: Some(hitbox.id),
            style,
        });
    }

    /// Updates the cursor style for the entire window at the platform level. A cursor
    /// style using this method will have precedence over any cursor style set using
    /// `set_cursor_style`. This method should only be called during the paint
    /// phase of element drawing.
    pub fn set_window_cursor_style(&mut self, style: CursorStyle) {
        self.invalidator.debug_assert_paint();
        self.next_frame.cursor_styles.push(CursorStyleRequest {
            hitbox_id: None,
            style,
        })
    }

    /// Sets a tooltip to be rendered for the upcoming frame. This method should only be called
    /// during the paint phase of element drawing.
    pub fn set_tooltip(&mut self, tooltip: AnyTooltip) -> TooltipId {
        self.invalidator.debug_assert_prepaint();
        let id = TooltipId(post_inc(&mut self.next_tooltip_id.0));
        self.next_frame
            .tooltip_requests
            .push(Some(TooltipRequest { id, tooltip }));
        id
    }

    /// Invoke the given function with the given content mask after intersecting it
    /// with the current mask. This method should only be called during element drawing.
    // This function is called in a highly recursive manner in editor
    // prepainting, make sure its inlined to reduce the stack burden
    #[inline]
    pub fn with_content_mask<R>(
        &mut self,
        mask: Option<ContentMask<Pixels>>,
        f: impl FnOnce(&mut Self) -> R,
    ) -> R {
        self.invalidator.debug_assert_paint_or_prepaint();
        if let Some(mut mask) = mask {
            if let Some((a, k)) = self.element_zoom
                && self.invalidator.painting()
            {
                let b = mask.bounds;
                mask.bounds = Bounds { origin: point(a.x + b.origin.x * k, a.y + b.origin.y * k), size: size(b.size.width * k, b.size.height * k) };
            }
            let mask = mask.intersect(&self.content_mask());
            self.content_mask_stack.push(mask);
            let result = f(self);
            self.content_mask_stack.pop();
            result
        } else {
            f(self)
        }
    }

    /// Runs `f` with the current clip grown by `by` on every side: for a glow that spills past
    /// the box its owner is clipped to, by no more than its own reach.
    pub fn with_content_mask_grown<R>(&mut self, by: Pixels, f: impl FnOnce(&mut Self) -> R) -> R {
        self.invalidator.debug_assert_paint_or_prepaint();
        let mut mask = self.content_mask();
        mask.bounds = mask.bounds.dilate(by);
        self.content_mask_stack.push(mask);
        let result = f(self);
        self.content_mask_stack.pop();
        result
    }

    /// Updates the global element offset relative to the current offset. This is used to implement
    /// scrolling. This method should only be called during the prepaint phase of element drawing.
    pub fn with_element_offset<R>(
        &mut self,
        offset: Point<Pixels>,
        f: impl FnOnce(&mut Self) -> R,
    ) -> R {
        self.invalidator.debug_assert_prepaint();

        if offset.is_zero() {
            return f(self);
        };

        let abs_offset = self.element_offset() + offset;
        self.with_absolute_element_offset(abs_offset, f)
    }

    /// Updates the global element offset based on the given offset. This is used to implement
    /// drag handles and other manual painting of elements. This method should only be called during
    /// the prepaint phase of element drawing.
    pub fn with_absolute_element_offset<R>(
        &mut self,
        offset: Point<Pixels>,
        f: impl FnOnce(&mut Self) -> R,
    ) -> R {
        self.invalidator.debug_assert_prepaint();
        self.element_offset_stack.push(offset);
        let result = f(self);
        self.element_offset_stack.pop();
        result
    }

    /// Draw `f` scaled by `scale` about `pivot` (CSS `transform: scale()`): painting only, layout and
    /// hit testing keep the unscaled boxes.
    pub fn with_element_zoom<R>(&mut self, pivot: Point<Pixels>, scale: f32, f: impl FnOnce(&mut Self) -> R) -> R {
        self.with_element_transform(pivot, scale, Point::default(), f)
    }

    /// [`Self::with_element_zoom`], the result then moved by `shift`.
    pub fn with_element_transform<R>(
        &mut self,
        pivot: Point<Pixels>,
        scale: f32,
        shift: Point<Pixels>,
        f: impl FnOnce(&mut Self) -> R,
    ) -> R {
        if scale == 1. && shift == Point::default() {
            return f(self);
        }
        let (a, k) = self.element_zoom.unwrap_or((Point::default(), 1.));
        let zoom = (
            point(a.x + (pivot.x * (1. - scale) + shift.x) * k, a.y + (pivot.y * (1. - scale) + shift.y) * k),
            k * scale,
        );
        self.with_zoom_state(Some(zoom), f)
    }

    fn with_zoom_state<R>(&mut self, zoom: Option<(Point<Pixels>, f32)>, f: impl FnOnce(&mut Self) -> R) -> R {
        let previous = std::mem::replace(&mut self.element_zoom, zoom);
        let sf = self.scale_factor();
        let device = zoom.map(|(a, k)| (a.scale(sf), k));
        let previous_device = std::mem::replace(&mut self.next_frame.scene.zoom, device);
        let result = f(self);
        self.next_frame.scene.zoom = previous_device;
        self.element_zoom = previous;
        result
    }

    /// Runs `f` as if nothing around it scaled, moved or faded it: whoever shows its drawing
    /// gives it the look that this hands to `f`.
    pub(crate) fn with_look<R>(&mut self, f: impl FnOnce(&mut Self, Look) -> R) -> R {
        let own = Look::new(self.element_zoom, self.element_opacity);
        let whole = own.within(&self.look);
        let look = std::mem::replace(&mut self.look, whole);
        let opacity = std::mem::replace(&mut self.element_opacity, 1.);
        let result = self.with_zoom_state(None, |window| f(window, own));
        self.element_opacity = opacity;
        self.look = look;
        result
    }

    /// Runs `f` free of every ancestor's opacity, for what it defers to draw over the window.
    pub fn out_of_fades<R>(&mut self, f: impl FnOnce(&mut Self) -> R) -> R {
        let element = std::mem::replace(&mut self.element_opacity, 1.);
        let look = std::mem::replace(&mut self.look.opacity, 1.);
        let result = f(self);
        self.element_opacity = element;
        self.look.opacity = look;
        result
    }

    pub(crate) fn with_element_opacity<R>(
        &mut self,
        opacity: Option<f32>,
        f: impl FnOnce(&mut Self) -> R,
    ) -> R {
        self.invalidator.debug_assert_paint_or_prepaint();

        let Some(opacity) = opacity else {
            return f(self);
        };

        let previous_opacity = self.element_opacity;
        self.element_opacity = previous_opacity * opacity;
        let result = f(self);
        self.element_opacity = previous_opacity;
        result
    }

    /// Perform prepaint on child elements in a "retryable" manner, so that any side effects
    /// of prepaints can be discarded before prepainting again. This is used to support autoscroll
    /// where we need to prepaint children to detect the autoscroll bounds, then adjust the
    /// element offset and prepaint again. See [`crate::List`] for an example. This method should only be
    /// called during the prepaint phase of element drawing.
    pub fn transact<T, U>(&mut self, f: impl FnOnce(&mut Self) -> Result<T, U>) -> Result<T, U> {
        self.invalidator.debug_assert_prepaint();
        let index = self.prepaint_index();
        let result = f(self);
        if result.is_err() {
            self.next_frame.hitboxes.truncate(index.hitboxes_index);
            self.next_frame
                .tooltip_requests
                .truncate(index.tooltips_index);
            self.next_frame
                .deferred_draws
                .truncate(index.deferred_draws_index);
            self.next_frame
                .dispatch_tree
                .truncate(index.dispatch_tree_index);
            self.next_frame
                .accessed_element_states
                .truncate(index.accessed_element_states_index);
            self.text_system.truncate_layouts(index.line_layout_index);
        }
        result
    }

    /// When you call this method during [`Element::prepaint`], containing elements will attempt to
    /// scroll to cause the specified bounds to become visible. When they decide to autoscroll, they will call
    /// [`Element::prepaint`] again with a new set of bounds. See [`crate::List`] for an example of an element
    /// that supports this method being called on the elements it contains. This method should only be
    /// called during the prepaint phase of element drawing.
    /// Scroll `bounds`, a keyboard-focused box, into its nearest scrolling parent with a little room
    /// (`scrollIntoView({ block: "nearest" })`).
    pub(crate) fn reveal(&mut self, bounds: Bounds<Pixels>) {
        self.reveal_within(bounds, 0);
    }

    /// Scroll `bounds` into the scrolling parent `skip` levels above the nearest, with a little
    /// room: for a field with a scroller of its own. Call during prepaint.
    pub fn reveal_within(&mut self, bounds: Bounds<Pixels>, skip: usize) {
        let room = px(8.);
        match self.scroll_parents.iter().rev().nth(skip) {
            Some(ScrollParent::Div(area, offset)) => {
                let mut o = offset.borrow_mut();
                let before = *o;
                if bounds.bottom() > area.bottom() && bounds.size.height <= area.size.height {
                    o.y -= bounds.bottom() - area.bottom() + room;
                } else if bounds.top() < area.top() {
                    o.y += area.top() - bounds.top() + room;
                }
                if bounds.right() > area.right() && bounds.size.width <= area.size.width {
                    o.x -= bounds.right() - area.right() + room;
                } else if bounds.left() < area.left() {
                    o.x += area.left() - bounds.left() + room;
                }
                if *o != before {
                    drop(o);
                    self.request_animation_frame();
                }
            }
            Some(ScrollParent::List) => self.request_autoscroll(bounds),
            None => {}
        }
    }

    /// Asks the containing list to scroll `bounds` into view; see [`Self::take_autoscroll`].
    pub fn request_autoscroll(&mut self, bounds: Bounds<Pixels>) {
        self.invalidator.debug_assert_prepaint();
        self.requested_autoscroll = Some(bounds);
    }

    /// This method can be called from a containing element such as [`crate::List`] to support the autoscroll behavior
    /// described in [`Self::request_autoscroll`].
    pub fn take_autoscroll(&mut self) -> Option<Bounds<Pixels>> {
        self.invalidator.debug_assert_prepaint();
        self.requested_autoscroll.take()
    }

    /// Asynchronously load an asset, if the asset hasn't finished loading this will return None.
    /// Your view will be re-drawn once the asset has finished loading.
    ///
    /// Note that the multiple calls to this method will only result in one `Asset::load` call at a
    /// time.
    pub fn use_asset<A: Asset>(&mut self, source: &A::Source, cx: &mut App) -> Option<A::Output> {
        self.use_load(cx.asset_entry::<A>(source))
    }

    /// Runs `f` for an element that draws the assets it asks for itself, so what the root hands
    /// the views inside it doesn't turn on them.
    pub(crate) fn for_element<R>(&mut self, f: impl FnOnce(&mut Self) -> R) -> R {
        let outer = std::mem::replace(&mut self.asked_by_element, true);
        let result = f(self);
        self.asked_by_element = outer;
        result
    }

    /// The load's result, or this view told once it lands.
    pub(crate) fn use_load<T: Clone + Send + 'static>(&self, load: &crate::asset_cache::CachedLoad<T>) -> Option<T> {
        let view = self.current_view();
        let root = !self.asked_by_element && self.root.as_ref().map(|r| r.entity_id()) == Some(view);
        let loaded = load.use_by(view, root);
        if loaded.is_none() {
            keyed_volatile();
        }
        loaded
    }

    /// Asynchronously load an asset, if the asset hasn't finished loading or doesn't exist this will return None.
    /// Your view will not be re-drawn once the asset has finished loading.
    ///
    /// Note that the multiple calls to this method will only result in one `Asset::load` call at a
    /// time.
    pub fn get_asset<A: Asset>(&mut self, source: &A::Source, cx: &mut App) -> Option<A::Output> {
        cx.fetch_asset::<A>(source)
    }
    /// Obtain the current element offset. This method should only be called during the
    /// prepaint phase of element drawing.
    pub fn element_offset(&self) -> Point<Pixels> {
        self.invalidator.debug_assert_prepaint();
        self.element_offset_stack
            .last()
            .copied()
            .unwrap_or_default()
    }

    /// Obtain the current element opacity. This method should only be called during the
    /// prepaint phase of element drawing.
    #[inline]
    pub(crate) fn element_opacity(&self) -> f32 {
        self.invalidator.debug_assert_paint_or_prepaint();
        self.element_opacity
    }

    /// Obtain the current content mask. This method should only be called during element drawing.
    pub fn content_mask(&self) -> ContentMask<Pixels> {
        self.invalidator.debug_assert_paint_or_prepaint();
        self.content_mask_stack
            .last()
            .cloned()
            .unwrap_or_else(|| {
                ContentMask::new(Bounds {
                    origin: Point::default(),
                    size: self.viewport_size,
                })
            })
    }

    /// Provide elements in the called function with a new namespace in which their identifiers must be unique.
    /// This can be used within a custom element to distinguish multiple sets of child elements.
    pub fn with_element_namespace<R>(
        &mut self,
        element_id: impl Into<ElementId>,
        f: impl FnOnce(&mut Self) -> R,
    ) -> R {
        self.element_id_stack.push(element_id.into());
        let result = f(self);
        self.element_id_stack.pop();
        result
    }

    /// Use a piece of state that exists as long this element is being rendered in consecutive frames.
    pub fn use_keyed_state<S: 'static>(
        &mut self,
        key: impl Into<ElementId>,
        cx: &mut App,
        init: impl FnOnce(&mut Self, &mut Context<S>) -> S,
    ) -> Entity<S> {
        let current_view = self.current_view();
        self.with_global_id(key.into(), |global_id, window| {
            window.with_element_state(global_id, |state: Option<Entity<S>>, window| {
                if let Some(state) = state {
                    (state.clone(), state)
                } else {
                    let new_state = cx.new(|cx| init(window, cx));
                    Self::observe_keyed_state(&new_state, current_view, cx);
                    (new_state.clone(), new_state)
                }
            })
        })
    }

    /// Use a piece of state that exists as long this element is being rendered in consecutive frames, without needing to specify a key
    ///
    /// NOTE: This method uses the location of the caller to generate an ID for this state.
    ///       If this is not sufficient to identify your state (e.g. you're rendering a list item),
    ///       you can provide a custom ElementID using the `use_keyed_state` method.
    #[track_caller]
    pub fn use_state<S: 'static>(
        &mut self,
        cx: &mut App,
        init: impl FnOnce(&mut Self, &mut Context<S>) -> S,
    ) -> Entity<S> {
        self.use_keyed_state(
            ElementId::CodeLocation(*core::panic::Location::caller()),
            cx,
            init,
        )
    }

    /// Updates or initializes state for an element with the given id that lives across multiple
    /// frames. If an element with this ID existed in the rendered frame, its state will be passed
    /// to the given closure. The state returned by the closure will be stored so it can be referenced
    /// when drawing the next frame. This method should only be called as part of element drawing.
    #[inline(always)]
    pub fn with_element_state<S, R>(
        &mut self,
        global_id: &GlobalElementId,
        f: impl FnOnce(Option<S>, &mut Self) -> (R, S),
    ) -> R
    where
        S: 'static,
    {
        self.invalidator.debug_assert_paint_or_prepaint();

        let (key, state) = self.take_element_state(global_id, TypeId::of::<S>());

        if let Some(any) = state {
            let ElementStateBox {
                inner,
                #[cfg(debug_assertions)]
                type_name,
            } = any;
            // Using the extra inner option to avoid needing to reallocate a new box.
            let mut state_box = inner
                .downcast::<Option<S>>()
                .map_err(|_| {
                    #[cfg(debug_assertions)]
                    {
                        anyhow::anyhow!(
                            "invalid element state type for id, requested {:?}, actual: {:?}",
                            std::any::type_name::<S>(),
                            type_name
                        )
                    }

                    #[cfg(not(debug_assertions))]
                    {
                        anyhow::anyhow!(
                            "invalid element state type for id, requested {:?}",
                            std::any::type_name::<S>(),
                        )
                    }
                })
                .unwrap();

            let state = state_box.take().expect(
                "reentrant call to with_element_state for the same state type and element id",
            );
            let (result, state) = f(Some(state), self);
            state_box.replace(state);
            self.insert_element_state(
                key,
                ElementStateBox {
                    inner: state_box,
                    #[cfg(debug_assertions)]
                    type_name,
                },
            );
            result
        } else {
            let (result, state) = f(None, self);
            self.insert_element_state(
                key,
                ElementStateBox {
                    inner: Box::new(Some(state)),
                    #[cfg(debug_assertions)]
                    type_name: std::any::type_name::<S>(),
                },
            );
            result
        }
    }

    /// A variant of `with_element_state` that allows the element's id to be optional. This is a convenience
    /// method for elements where the element id may or may not be assigned. Prefer using `with_element_state`
    /// when the element is guaranteed to have an id.
    ///
    /// The first option means 'no ID provided'
    /// The second option means 'not yet initialized'
    pub fn with_optional_element_state<S, R>(
        &mut self,
        global_id: Option<&GlobalElementId>,
        f: impl FnOnce(Option<Option<S>>, &mut Self) -> (R, Option<S>),
    ) -> R
    where
        S: 'static,
    {
        self.invalidator.debug_assert_paint_or_prepaint();

        if let Some(global_id) = global_id {
            self.with_element_state(global_id, |state, cx| {
                let (result, state) = f(Some(state), cx);
                let state =
                    state.expect("you must return some state when you pass some element id");
                (result, state)
            })
        } else {
            let (result, state) = f(None, self);
            debug_assert!(
                state.is_none(),
                "you must not return an element state when passing None for the global id"
            );
            result
        }
    }

    /// Executes the given closure within the context of a tab group.
    #[inline]
    pub fn with_tab_group<R>(&mut self, index: Option<isize>, f: impl FnOnce(&mut Self) -> R) -> R {
        if let Some(index) = index {
            self.next_frame.tab_stops.begin_group(index);
            let result = f(self);
            self.next_frame.tab_stops.end_group();
            result
        } else {
            f(self)
        }
    }

    /// Defers the drawing of the given element, scheduling it to be painted on top of the currently-drawn tree
    /// at a later time. The `priority` parameter determines the drawing order relative to other deferred elements,
    /// with higher values being drawn on top.
    ///
    /// When `content_mask` is provided, the deferred element will be clipped to that region during
    /// both prepaint and paint. When `None`, no additional clipping is applied.
    ///
    /// This method should only be called as part of the prepaint phase of element drawing.
    pub fn defer_draw(
        &mut self,
        element: AnyElement,
        absolute_offset: Point<Pixels>,
        priority: usize,
        content_mask: Option<ContentMask<Pixels>>,
    ) {
        self.defer_draw_in(element, absolute_offset, priority, content_mask, false);
    }

    /// [`Self::defer_draw`], into the overlay scene when `overlay` and the frame has one: drawn
    /// in a layer of its own above the compositor's pictures.
    pub fn defer_draw_in(
        &mut self,
        element: AnyElement,
        absolute_offset: Point<Pixels>,
        priority: usize,
        content_mask: Option<ContentMask<Pixels>>,
        overlay: bool,
    ) {
        self.invalidator.debug_assert_prepaint();
        let parent_node = self.next_frame.dispatch_tree.active_node_id().unwrap();
        let priority = match self.deferred_within {
            Some((layer, above)) if priority <= layer => (layer, above.max(priority + 1)),
            _ => (priority, 0),
        };
        self.next_frame.deferred_draws.push(DeferredDraw {
            current_view: self.current_view(),
            parent_node,
            element_id_stack: self.element_id_stack.clone(),
            text_style_stack: self.text_style_stack.clone(),
            content_mask,
            rem_size: self.rem_size(),
            opacity: self.element_opacity * self.look.opacity,
            input_muted: self.input_muted,
            true_colors: self.true_colors,
            zoom: self.look.zoom(self.element_zoom),
            priority,
            element: Some(element),
            absolute_offset,
            prepaint_range: PrepaintStateIndex::default()..PrepaintStateIndex::default(),
            paint_range: PaintIndex::default()..PaintIndex::default(),
            accessed_entities: FxHashSet::default(),
            overlay,
            in_overlay: false,
        });
    }

    /// Creates a new painting layer for the specified bounds. A "layer" is a batch
    /// of geometry that are non-overlapping and have the same draw order. This is typically used
    /// for performance reasons.
    ///
    /// This method should only be called as part of the paint phase of element drawing.
    /// Paints `f` in the colours as written, whatever shade the window wears: what lies over a
    /// picture or video, or shows a colour someone picked.
    pub fn with_true_colors<R>(&mut self, f: impl FnOnce(&mut Self) -> R) -> R {
        let outer = std::mem::replace(&mut self.true_colors, true);
        let result = f(self);
        self.true_colors = outer;
        result
    }

    fn shade(&self, color: Hsla) -> Hsla {
        if self.true_colors { color } else { crate::shaded(color) }
    }

    fn shade_ink(&self, color: Hsla) -> Hsla {
        if self.true_colors { color } else { crate::shade::shaded_ink(color) }
    }

    fn shade_shadow(&self, color: Hsla) -> Hsla {
        if self.true_colors { color } else { crate::shade::shaded_shadow(color) }
    }

    fn shade_background(&self, background: Background) -> Background {
        if self.true_colors { background } else { crate::shade::shaded_background(background) }
    }

    pub fn paint_layer<R>(&mut self, bounds: Bounds<Pixels>, f: impl FnOnce(&mut Self) -> R) -> R {
        self.invalidator.debug_assert_paint();

        let content_mask = self.content_mask();
        let clipped_bounds = bounds.intersect(&content_mask.bounds);
        if !clipped_bounds.is_empty() {
            self.next_frame
                .scene
                .push_layer(self.cover_bounds(clipped_bounds));
        }

        let result = f(self);

        if !clipped_bounds.is_empty() {
            self.next_frame.scene.pop_layer();
        }

        result
    }

    /// Paint the drop (non-inset) shadows from `shadows` into the scene at the current
    /// z-index. Inset shadows are skipped; paint those with [`Self::paint_inset_shadows`]
    /// after the element's background so they layer on top of the fill.
    ///
    /// This method should only be called as part of the paint phase of element drawing.
    pub fn paint_drop_shadows(
        &mut self,
        bounds: Bounds<Pixels>,
        corner_radii: Corners<Pixels>,
        shadows: &[BoxShadow],
    ) {
        self.paint_outset_shadows(bounds, corner_radii, shadows, 0);
    }

    /// Paints `shadows` as an element's `box-shadow`: like [`Self::paint_drop_shadows`], but
    /// nothing lands under the element itself, so a see-through box shows no shadow inside.
    pub fn paint_box_shadows(
        &mut self,
        bounds: Bounds<Pixels>,
        corner_radii: Corners<Pixels>,
        shadows: &[BoxShadow],
    ) {
        self.paint_outset_shadows(bounds, corner_radii, shadows, 2);
    }

    /// Paints `live`'s two shadows as [`Self::paint_box_shadows`] would, then lets
    /// [`Self::present_live`] restyle them from `live.level` each frame without a redraw. `key`
    /// names the glow while its view goes unredrawn: the same key paints the same glow.
    pub fn paint_live_shadows(&mut self, bounds: Bounds<Pixels>, corner_radii: Corners<Pixels>, key: u64, live: LiveShadow) {
        self.paint_live(bounds, corner_radii, key, live, false);
    }

    /// [`Self::paint_live_shadows`] for inset shadows: each `make` gives must be `inset`, and
    /// its offset and spread move the hole live as well as its colour and blur.
    pub fn paint_live_inset_shadows(&mut self, bounds: Bounds<Pixels>, corner_radii: Corners<Pixels>, key: u64, live: LiveShadow) {
        self.paint_live(bounds, corner_radii, key, live, true);
    }

    fn paint_live(&mut self, bounds: Bounds<Pixels>, corner_radii: Corners<Pixels>, key: u64, live: LiveShadow, inset: bool) {
        let tag = ((key ^ (key >> 32)) as u32 & 0x7fff_fffe) | 1;
        let shadows = (live.make)(live.level.get());
        self.live_shadows.insert(tag, (live, self.element_opacity()));
        let first = self.next_frame.scene.recorded.shadows.len();
        if inset {
            self.paint_inset_shadows(bounds, corner_radii, &shadows);
        } else {
            self.paint_outset_shadows(bounds, corner_radii, &shadows, 2);
        }
        let mut nth = 0u32;
        for s in &mut self.next_frame.scene.recorded.shadows[first..] {
            s.pad = tag | (nth << 31);
            nth += 1;
        }
        // Only those that landed: one scrolled out of its mask is never inserted.
        for s in self.next_frame.scene.shadows.iter_mut().rev().take(nth as usize) {
            nth -= 1;
            s.pad = tag | (nth << 31);
        }
    }

    /// Paints `f` through projection `slot` (1 to [`crate::PROJECTION_SLOTS`]): its quads,
    /// glyphs and pictures draw in perspective, as [`Self::set_projection`] sets the slot, which
    /// presents the frame again without a redraw. Hit testing keeps the flat layout.
    pub fn with_projection<R>(&mut self, slot: u8, f: impl FnOnce(&mut Self) -> R) -> R {
        debug_assert!((1..=crate::PROJECTION_SLOTS as u8).contains(&slot));
        let outer = std::mem::replace(&mut self.next_frame.scene.projecting, slot);
        let result = f(self);
        self.next_frame.scene.projecting = outer;
        result
    }

    /// What projection `slot` draws through from the next present on. Presents again, with no
    /// render, layout or paint, when it changed.
    pub fn set_projection(&mut self, slot: u8, projection: crate::Projection) {
        let Some(at) = self.projections.get_mut((slot as usize).wrapping_sub(1)) else { return };
        if *at == projection {
            return;
        }
        *at = projection;
        if !self.invalidator.is_dirty() {
            redraw_census::note("present: projection", std::panic::Location::caller());
            self.needs_present.set(true);
            self.invalidator.wake_platform();
        }
    }

    /// Restyles every live glow on screen from its level and presents the frame as drawn:
    /// no render, layout or paint. Whether anything changed.
    pub fn present_live(&mut self) -> bool {
        let swapped = self.swap_live_images();
        if self.live_shadows.is_empty() {
            if swapped && !self.invalidator.is_dirty() {
                redraw_census::note("present: live picture", std::panic::Location::caller());
                self.needs_present.set(true);
                self.invalidator.wake_platform();
            }
            return swapped;
        }
        let scale = self.scale_factor();
        let live = &self.live_shadows;
        let mut changed = false;
        let mut restyle = |s: &mut Shadow| {
            if s.pad == 0 {
                return;
            }
            let Some((l, opacity)) = live.get(&(s.pad & 0x7fff_ffff)) else { return };
            let all = (l.make)(l.level.get());
            let Some(shadow) = all.get((s.pad >> 31) as usize) else { return };
            let spread = ScaledPixels(shadow.spread_radius.0 * scale);
            let color = crate::shade::shaded_shadow(shadow.color).opacity(*opacity);
            let blur = shadow.blur_radius.scale(scale);
            let at = s.element_bounds + shadow.offset.scale(scale);
            let inset = s.inset == 1;
            let bounds = at.dilate(if inset { ScaledPixels(-spread.0) } else { spread });
            let grow = |r: ScaledPixels| match () {
                _ if inset => ScaledPixels((r.0 - spread.0).max(0.)),
                _ if r > ScaledPixels(0.) => ScaledPixels((r.0 + spread.0).max(0.)),
                _ => r,
            };
            if s.color != color || s.blur_radius != blur || s.bounds != bounds {
                changed = true;
            }
            s.color = color;
            s.blur_radius = blur;
            s.bounds = bounds;
            let r = s.element_corner_radii;
            s.corner_radii = Corners { top_left: grow(r.top_left), top_right: grow(r.top_right), bottom_right: grow(r.bottom_right), bottom_left: grow(r.bottom_left) };
        };
        let scene = &mut self.rendered_frame.scene;
        for s in scene.shadows.iter_mut() {
            restyle(s);
        }
        // A cached view's next frame replays these recorded copies.
        for s in scene.recorded.shadows.iter_mut() {
            restyle(s);
        }
        let changed = changed || swapped;
        if changed && !self.invalidator.is_dirty() {
            redraw_census::note("present: live glow", std::panic::Location::caller());
            self.needs_present.set(true);
            self.invalidator.wake_platform();
        }
        changed
    }

    /// Whether animated pictures may play on compositor layers; off, the window draws them, as
    /// a reference to compare the layers against. Answers how many layers were showing.
    pub fn set_media_layers_allowed(&mut self, allowed: bool) -> usize {
        let shown = self.media_shown.len();
        self.media_layers = allowed && self.platform_window.supports_media_layers();
        if !self.media_layers && !self.media_shown.is_empty() {
            self.platform_window.set_media_layers(&[]);
            self.media_shown.clear();
            self.media_frames.clear();
            self.media_covers.clear();
            for r in &mut self.rendered_frame.animated {
                r.media = None;
            }
        }
        self.refresh();
        shown
    }

    /// The last placement's animations on screen by outcome: how many became layers and why
    /// each other fell back to the window's drawing.
    pub fn media_tally(&self) -> Vec<(&'static str, u32)> {
        self.media_tally.clone()
    }

    /// Where each animation that fell back in the last placement is drawn, and why.
    pub fn media_fallbacks(&self) -> Vec<(&'static str, Bounds<ScaledPixels>)> {
        self.media_fallbacks.clone()
    }

    /// Hands each animation on screen that nothing draws over to the compositor, its sprite
    /// hidden from the render: its frames then show with no present. Others draw as before.
    fn place_media_layers(&mut self) {
        self.media_tally.clear();
        self.media_fallbacks.clear();
        if !self.media_layers {
            return;
        }
        // A platform can lose the means at run time: the window then draws them all.
        if !self.platform_window.supports_media_layers() {
            if !self.media_shown.is_empty() {
                self.platform_window.set_media_layers(&[]);
                self.media_shown.clear();
                self.media_frames.clear();
                self.media_covers.clear();
            }
            for r in &mut self.rendered_frame.animated {
                r.media = None;
            }
            self.media_held.clear();
            return;
        }
        if self.platform_window.media_layers_lost() {
            self.media_shown.clear();
            self.media_frames.clear();
            self.media_covers.clear();
        }
        let below = self.platform_window.media_layers_below();
        let unit = self.platform_window.media_layer_unit();
        let mut records = std::mem::take(&mut self.rendered_frame.animated);
        let mut copies: FxHashMap<u64, u64> = FxHashMap::default();
        let mut was_ink = std::mem::take(&mut self.media_ink);
        let mut was_opaque = std::mem::take(&mut self.media_opaque);
        let mut layers: Vec<MediaLayer> = Vec::with_capacity(records.len());
        let mut fresh: Vec<(u64, Arc<RenderImage>, usize)> = Vec::new();
        let mut was_covers = std::mem::take(&mut self.media_covers);
        for r in &mut records {
            r.media = None;
            r.covered = false;
        }
        // The window's scene, then the overlay's: pictures there show above the overlay layer.
        let overlay_empty = self.rendered_frame.overlay.is_empty();
        for pass in [false, true] {
            let scene = if pass { &mut self.rendered_frame.overlay } else { &mut self.rendered_frame.scene };
            if pass && (below || overlay_empty) {
                for r in records.iter().filter(|r| r.overlay) {
                    if r.live.is_some() || r.data.frame_count() > 1 {
                        tally(&mut self.media_tally, "in an overlay drawn by the window");
                    }
                }
                continue;
            }
            // (record, sprite, layer id, frame shown, placement)
            let mut candidates = Vec::new();
            let mut index: Option<crate::media_place::Index> = None;
            // Each sprite by where it is drawn: a record finds its own without a scan.
            let key = |b: &Bounds<ScaledPixels>| [b.origin.x.0.to_bits(), b.origin.y.0.to_bits(), b.size.width.0.to_bits(), b.size.height.0.to_bits()];
            let mut at: FxHashMap<[u32; 4], smallvec::SmallVec<[usize; 1]>> = FxHashMap::default();
            if records.iter().any(|r| r.live.is_some() || r.data.frame_count() > 1) {
                for (i, s) in scene.polychrome_sprites.iter().enumerate() {
                    at.entry(key(&s.bounds)).or_default().push(i);
                }
            }
            for (k, r) in records.iter_mut().enumerate() {
                if r.overlay != pass || (r.live.is_none() && r.data.frame_count() < 2) {
                    continue;
                }
                let source = r.live.as_ref().map_or(r.data.id.0 as u64, |l| Rc::as_ptr(l) as usize as u64 | 1 << 63);
                let nth = copies.entry(source).or_default();
                let id = source.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ *nth;
                *nth += 1;
                let found = at.get(&key(&r.at)).and_then(|ixs| ixs.iter().copied().find(|&i| scene.polychrome_sprites[i].tile == r.tile));
                let Some(ix) = found else {
                    tally(&mut self.media_tally, "not drawn");
                    continue;
                };
                let frame = if r.live.is_some() { 0 } else { r.shown.min(r.data.frame_count() - 1) };
                let (image, shown, size) = (r.image.scale(1.), r.visible.scale(1.), r.data.size(frame));
                // A hole shows what is behind the window: only opaque pixels may play below one.
                let see_through = below
                    && !match r.live {
                        Some(_) => r.data.is_opaque(),
                        None => *self.media_opaque.entry(r.data.id).or_insert_with(|| was_opaque.remove(&r.data.id).unwrap_or_else(|| r.data.is_opaque())),
                    };
                if see_through {
                    tally(&mut self.media_tally, "transparent over a hole");
                    self.media_fallbacks.push(("transparent over a hole", r.at));
                    continue;
                }
                let placed = if below {
                    crate::media_place::place_below(scene, ix, id, image, shown, size, unit)
                } else {
                    // What is drawn over only its clear pixels shows the same either way.
                    let ink = if r.live.is_some() {
                        None
                    } else {
                        // Copies of one picture share its entry: each looks only once.
                        *self.media_ink.entry(r.data.id).or_insert_with(|| was_ink.remove(&r.data.id).unwrap_or_else(|| ink_part(&r.data)))
                    };
                    let index = index.get_or_insert_with(|| crate::media_place::Index::new(scene));
                    let pixels = r.live.is_none().then_some(&*r.data);
                    crate::media_place::place(scene, ix, id, image, shown, size, ink, pixels, index)
                };
                let Some(placed) = placed else {
                    tally(&mut self.media_tally, crate::media_place::why_not());
                    self.media_fallbacks.push((crate::media_place::why_not(), r.at));
                    continue;
                };
                candidates.push((k, ix, id, frame, placed));
            }
            if below {
                // A native view lies under every layer: a picture its hole is painted over is drawn
                // by the window, or it would show in place of the view.
                let native: Vec<_> = scene.polychrome_sprites.iter().filter(|s| s.hole >= 2).map(|s| (s.order, s.bounds.intersect(&s.content_mask.bounds))).collect();
                candidates.retain(|c| {
                    let l = &c.4.layer;
                    let area = l.bounds.intersect(&l.clip).dilate(ScaledPixels(1.));
                    let under = scene.polychrome_sprites[c.1].order;
                    let free = !native.iter().any(|(order, hole)| *order > under && hole.intersects(&area));
                    if !free {
                        tally(&mut self.media_tally, "under a native view");
                    }
                    free
                });
            }
            // A picture drawn over another shows as drawn only as a layer stacked above it and
            // above its covers; each one that falls back can drop those it was drawn over.
            loop {
                let on: FxHashSet<usize> = candidates.iter().map(|c| c.1).collect();
                let before = candidates.len();
                candidates.retain(|(_, _, _, _, p)| {
                    p.above.iter().all(|u| {
                        on.contains(u) && p.last_cover.is_none_or(|c| c <= scene.polychrome_sprites[*u].order)
                    })
                });
                for _ in candidates.len()..before {
                    tally(&mut self.media_tally, "under a picture drawn by the window");
                }
                if candidates.len() == before {
                    break;
                }
            }
            candidates.sort_by_key(|c| (scene.polychrome_sprites[c.1].order, c.1));
            if below {
                // A layer below the window shows its whole rectangle through the holes above it:
                // one under another's would show where the window draws the other's rounding.
                let mut taken: Vec<Bounds<ScaledPixels>> = Vec::new();
                candidates.retain(|c| {
                    let l = &c.4.layer;
                    let area = l.bounds.intersect(&l.clip).dilate(ScaledPixels(1.));
                    let free = taken.iter().all(|t| !t.intersects(&area));
                    if free {
                        taken.push(area);
                    } else {
                        tally(&mut self.media_tally, "overlaps a layer below");
                    }
                    free
                });
            }
            for (k, ix, id, frame, placed) in candidates {
                let r = &mut records[k];
                if below {
                    scene.polychrome_sprites[ix].hole = 1;
                } else {
                    scene.polychrome_sprites[ix].opacity = 0.;
                }
                let covers = covers_hash(&placed.layer.covers);
                if !self.media_shown.contains(&id) {
                    frame_trace::forget(id);
                }
                if !self.media_shown.contains(&id)
                    || was_covers.remove(&id) != Some(covers)
                    || self.media_frames.get(&id) != Some(&(r.data.id, frame))
                {
                    fresh.push((id, r.data.clone(), frame));
                }
                self.media_covers.insert(id, covers);
                r.media = Some(id);
                r.covered = placed.covered;
                tally(&mut self.media_tally, if placed.covered { "layered, covers baked" } else { "layered" });
                let mut layer = placed.layer;
                layer.picture = r.live.as_ref().map_or(r.data.id.0 as u64, |l| Rc::as_ptr(l) as usize as u64 | 1 << 63);
                layer.over_overlay = pass;
                layers.push(layer);
            }
        }
        self.media_held.clear();
        for r in records.iter().filter(|r| r.media.is_some() && r.live.is_none()) {
            self.media_held.insert(r.data.id, r.drawn);
        }
        self.rendered_frame.animated = records;
        // GPUI_MEDIA_CENSUS=1: each change in the animations' outcomes, counts only, to stderr.
        static CENSUS: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| std::env::var_os("GPUI_MEDIA_CENSUS").is_some_and(|v| v != "0"));
        redraw_census::media(&self.media_tally);
        if *CENSUS && self.media_tally != self.media_census {
            self.media_census = self.media_tally.clone();
            eprintln!("media census: {:?}", self.media_census);
        }
        if layers.is_empty() && self.media_shown.is_empty() {
            return;
        }
        let probe = draw_stats::probe_start();
        self.platform_window.set_media_layers(&layers);
        draw_stats::probe_since("set_media_layers", probe);
        for (id, data, frame) in fresh {
            let key = frame_key(&data, frame);
            if data.with_media_frame(frame, |pixels| self.platform_window.show_media_frame_keyed(id, key, pixels)).is_some() {
                self.media_frames.insert(id, (data.id, frame));
                frame_trace::shown(id, &data, frame);
            }
        }
        self.media_shown = layers.iter().map(|l| l.id).collect();
        self.media_frames.retain(|id, _| self.media_shown.contains(id));
    }

    /// Each live picture whose owner moved on, its new picture's tile swapped in.
    fn swap_live_images(&mut self) -> bool {
        let mut swaps: Vec<(AtlasTile, Bounds<ScaledPixels>, AtlasTile)> = Vec::new();
        let mut records = std::mem::take(&mut self.rendered_frame.animated);
        for r in &mut records {
            let Some(live) = &r.live else { continue };
            let now = live.borrow().clone();
            if Arc::ptr_eq(&now, &r.data) {
                continue;
            }
            if let Some(id) = r.media {
                if self.platform_window.media_layers_below() && !now.is_opaque() {
                    // Redrawn without the layer: a clear frame must not reach the hole.
                    r.data = now;
                    self.refresh();
                    self.invalidator.wake_platform();
                    continue;
                }
                let probe = draw_stats::probe_start();
                let key = frame_key(&now, 0);
                if now.with_media_frame(0, |frame| self.platform_window.show_media_frame_keyed(id, key, frame)).is_some() {
                    draw_stats::probe_since("show_media_frame", probe);
                    self.media_frames.insert(id, (now.id, 0));
                }
                r.data = now;
                continue;
            }
            if let Ok(Some(tile)) = image_tile(&*self.sprite_atlas, &now, 0) {
                let sub = sub_tile(tile, r.visible, r.image);
                swaps.push((r.tile, r.at, sub));
                r.tile = sub;
                r.data = now;
            }
        }
        self.rendered_frame.animated = records;
        if swaps.is_empty() {
            return false;
        }
        let due = |tile: &AtlasTile, at: &Bounds<ScaledPixels>| swaps.iter().find(|(shown, w, _)| shown == tile && w == at).map(|s| s.2);
        let frame = &mut self.rendered_frame;
        for scene in [&mut frame.scene, &mut frame.overlay] {
            for sprite in scene.polychrome_sprites.iter_mut() {
                if let Some(tile) = due(&sprite.tile, &sprite.bounds) {
                    sprite.tile = tile;
                }
            }
            for sprite in scene.recorded.polychrome_sprites.iter_mut() {
                if let Some(tile) = due(&sprite.tile, &sprite.bounds) {
                    sprite.tile = tile;
                }
            }
        }
        true
    }

    fn paint_outset_shadows(
        &mut self,
        bounds: Bounds<Pixels>,
        corner_radii: Corners<Pixels>,
        shadows: &[BoxShadow],
        mode: u32,
    ) {
        self.invalidator.debug_assert_paint();

        let scale_factor = self.scale_factor();
        let content_mask = self.snapped_content_mask();
        let opacity = self.element_opacity();
        let element_bounds = self.cover_bounds(bounds);
        let element_corner_radii = corner_radii.scale(scale_factor);
        for shadow in shadows {
            if shadow.inset {
                continue;
            }
            let shadow_bounds = (bounds + shadow.offset).dilate(shadow.spread_radius);
            self.next_frame.scene.insert_primitive(Shadow {
                order: 0,
                blur_radius: shadow.blur_radius.scale(scale_factor),
                bounds: self.cover_bounds(shadow_bounds),
                content_mask,
                corner_radii: if mode == 2 {
                    // CSS grows a spread shadow's corners with it, so a ring keeps its width.
                    let grow = |r: Pixels| if r > Pixels::ZERO { (r + shadow.spread_radius).max(Pixels::ZERO) } else { r };
                    Corners {
                        top_left: grow(corner_radii.top_left),
                        top_right: grow(corner_radii.top_right),
                        bottom_right: grow(corner_radii.bottom_right),
                        bottom_left: grow(corner_radii.bottom_left),
                    }
                    .scale(scale_factor)
                } else {
                    corner_radii.scale(scale_factor)
                },
                color: self.shade_shadow(shadow.color).opacity(opacity),
                element_bounds,
                element_corner_radii,
                inset: mode,
                pad: 0,
            });
        }
    }

    /// Paint the inset shadows from `shadows` into the scene at the current z-index. Should
    /// be called after the element's background so the shadow layers on top of the fill.
    /// Drop shadows are skipped; paint those with [`Self::paint_drop_shadows`] before the background.
    pub fn paint_inset_shadows(
        &mut self,
        bounds: Bounds<Pixels>,
        corner_radii: Corners<Pixels>,
        shadows: &[BoxShadow],
    ) {
        self.invalidator.debug_assert_paint();

        let scale_factor = self.scale_factor();
        let content_mask = self.snapped_content_mask();
        let opacity = self.element_opacity();
        let element_bounds = self.cover_bounds(bounds);
        let element_corner_radii = corner_radii.scale(scale_factor);
        for shadow in shadows {
            if !shadow.inset {
                continue;
            }
            let hole = (bounds + shadow.offset).dilate(-shadow.spread_radius);
            // Clamp at zero so a large spread can't produce negative radii, which would
            // break the SDF in the shader.
            let zero = Pixels::ZERO;
            let hole_corner_radii = Corners {
                top_left: (corner_radii.top_left - shadow.spread_radius).max(zero),
                top_right: (corner_radii.top_right - shadow.spread_radius).max(zero),
                bottom_right: (corner_radii.bottom_right - shadow.spread_radius).max(zero),
                bottom_left: (corner_radii.bottom_left - shadow.spread_radius).max(zero),
            };
            self.next_frame.scene.insert_primitive(Shadow {
                order: 0,
                blur_radius: shadow.blur_radius.scale(scale_factor),
                bounds: self.cover_bounds(hole),
                content_mask,
                corner_radii: hole_corner_radii.scale(scale_factor),
                color: self.shade_shadow(shadow.color).opacity(opacity),
                element_bounds,
                element_corner_radii,
                inset: 1,
                pad: 0,
            });
        }
    }

    fn largest_border_interior(quad: &Quad) -> Bounds<ScaledPixels> {
        let radii = &quad.corner_radii;
        let widths = &quad.border_widths;
        let edge_radii = Edges {
            top: radii.top_left.max(radii.top_right),
            right: radii.top_right.max(radii.bottom_right),
            bottom: radii.bottom_left.max(radii.bottom_right),
            left: radii.top_left.max(radii.bottom_left),
        };

        let antialias_inset = point(ScaledPixels(1.0), ScaledPixels(1.0));
        let inset_bounds = |top_left_inset, bottom_right_inset| {
            Bounds::from_corners(
                quad.bounds.origin + top_left_inset + antialias_inset,
                quad.bounds.bottom_right() - bottom_right_inset - antialias_inset,
            )
        };

        // Rounded corners need only be excluded on one axis. Either candidate
        // is empty of border pixels, so use the larger interior.
        let horizontal_band = inset_bounds(
            point(widths.left, widths.top.max(edge_radii.top)),
            point(widths.right, widths.bottom.max(edge_radii.bottom)),
        );
        let vertical_band = inset_bounds(
            point(widths.left.max(edge_radii.left), widths.top),
            point(widths.right.max(edge_radii.right), widths.bottom),
        );

        let area = |bounds: &Bounds<ScaledPixels>| {
            bounds.size.width.0.max(0.) * bounds.size.height.0.max(0.)
        };
        if area(&horizontal_band) >= area(&vertical_band) {
            horizontal_band
        } else {
            vertical_band
        }
    }

    /// Blurs what is already drawn under `bounds`, rounded at `corner_radii`, by a standard
    /// deviation of `blur_radius`: CSS `backdrop-filter: blur()`. Paint it before the element's
    /// own fill, which then tints the blur. Costs a few small passes on frames that draw one.
    /// With `held`, the blur is made once when it first shows and kept while it stays in place.
    pub fn paint_backdrop(&mut self, bounds: Bounds<Pixels>, corner_radii: Corners<Pixels>, blur_radius: Pixels, held: bool) {
        self.invalidator.debug_assert_paint();
        static OFF: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        // `GPUI_NO_BACKDROP=1` leaves backdrops sharp, to compare against.
        if blur_radius <= px(0.) || *OFF.get_or_init(|| std::env::var_os("GPUI_NO_BACKDROP").is_some()) {
            return;
        }
        let scale = self.scale_factor();
        self.next_frame.scene.insert_primitive(crate::Backdrop {
            order: 0,
            bounds: self.snap_bounds(bounds),
            corner_radii: corner_radii.scale(scale),
            content_mask: self.snapped_content_mask(),
            blur_radius: ScaledPixels(blur_radius.0 * scale),
            held,
            glitch: None,
        });
    }

    /// Tears what is already drawn under `bounds` apart (see [`crate::Glitch`]); a renderer that
    /// can't read back what it drew leaves it as it is.
    pub fn paint_glitch(&mut self, bounds: Bounds<Pixels>, glitch: crate::Glitch) {
        self.invalidator.debug_assert_paint();
        if glitch.amount <= 0. {
            return;
        }
        self.next_frame.scene.insert_primitive(crate::Backdrop {
            order: 0,
            bounds: self.snap_bounds(bounds),
            corner_radii: Default::default(),
            content_mask: self.snapped_content_mask(),
            blur_radius: ScaledPixels(0.),
            held: false,
            glitch: Some(glitch),
        });
    }

    /// Paint one or more quads into the scene for the next frame at the current stacking context.
    /// Quads are colored rectangular regions with an optional background, border, and corner radius.
    /// see [`fill`], [`outline`], and [`quad`] to construct this type.
    ///
    /// This method should only be called as part of the paint phase of element drawing.
    ///
    /// Note that the `quad.corner_radii` are allowed to exceed the bounds, creating sharp corners
    /// where the circular arcs meet. This will not display well when combined with dashed borders.
    /// Use `Corners::clamp_radii_for_quad_size` if the radii should fit within the bounds.
    pub fn paint_quad(&mut self, quad: PaintQuad) {
        self.invalidator.debug_assert_paint();

        let opacity = self.element_opacity();
        let snapped_bounds = self.snap_bounds(quad.bounds);
        let snapped_border_widths = self.snap_border_widths(quad.border_widths);
        let quad = Quad {
            order: 0,
            bounds: snapped_bounds,
            content_mask: self.snapped_content_mask(),
            background: self.shade_background(quad.background).opacity(opacity),
            border_color: self.shade(quad.border_color).opacity(opacity),
            corner_radii: quad.corner_radii.scale(self.scale_factor()),
            border_widths: snapped_border_widths,
            border_style: quad.border_style,
        };

        // Nothing to see still costs a blend per pixel: a hover fill eased to zero, say.
        let bw = &quad.border_widths;
        let no_border = quad.border_color.a < 0.5 / 255. || bw.top.0 <= 0. && bw.right.0 <= 0. && bw.bottom.0 <= 0. && bw.left.0 <= 0.;
        if quad.background.is_invisible() && no_border {
            return;
        }

        // A zoomed quad's strips would clip to unzoomed bounds; a strip can't carry a rounded mask.
        if !quad.background.is_transparent()
            || self.next_frame.scene.zoom.is_some()
            || quad.content_mask.corner_radii != Corners::default()
            || quad.content_mask.fade != MaskFade::default()
        {
            self.next_frame.scene.insert_primitive(quad);
            return;
        }

        // Splitting a border-only quad around its empty interior avoids shading
        // every transparent pixel inside large outlines.
        let outer_bounds = quad.bounds;
        let inner_bounds = Self::largest_border_interior(&quad);

        if inner_bounds.is_empty() {
            self.next_frame.scene.insert_primitive(quad);
            return;
        }

        let strips = [
            // Top
            Bounds::from_corners(
                outer_bounds.origin,
                point(outer_bounds.right(), inner_bounds.top()),
            ),
            // Bottom
            Bounds::from_corners(
                point(outer_bounds.left(), inner_bounds.bottom()),
                outer_bounds.bottom_right(),
            ),
            // Left
            Bounds::from_corners(
                point(outer_bounds.left(), inner_bounds.top()),
                inner_bounds.bottom_left(),
            ),
            // Right
            Bounds::from_corners(
                inner_bounds.top_right(),
                point(outer_bounds.right(), inner_bounds.bottom()),
            ),
        ];

        for strip in strips {
            let content_mask_bounds = quad.content_mask.bounds.intersect(&strip);
            if !content_mask_bounds.is_empty() {
                self.next_frame.scene.insert_primitive(Quad {
                    content_mask: ContentMask::new(content_mask_bounds),
                    ..quad
                });
            }
        }
    }

    /// Paint the given `Path` into the scene for the next frame at the current z-index.
    ///
    /// This method should only be called as part of the paint phase of element drawing.
    pub fn paint_path(&mut self, mut path: Path<Pixels>, color: impl Into<Background>) {
        self.invalidator.debug_assert_paint();

        let scale_factor = self.scale_factor();
        let content_mask = self.content_mask();
        let opacity = self.element_opacity();
        path.content_mask = content_mask;
        let color: Background = color.into();
        path.color = self.shade_background(color).opacity(opacity);
        self.next_frame
            .scene
            .insert_primitive(path.scale(scale_factor));
    }

    /// Paints what `make` draws in `bounds`, and again on every frame after with no render, layout
    /// or paint: only the frame is presented anew. Drawn within `bounds`, whatever `make` draws.
    /// Holds still while [`Self::animations_run`] says pictures do.
    pub fn paint_live_path(
        &mut self,
        bounds: Bounds<Pixels>,
        color: impl Into<Background>,
        make: impl Fn(Bounds<Pixels>) -> Option<Path<Pixels>> + 'static,
    ) {
        self.invalidator.debug_assert_paint();
        let scale = self.scale_factor();
        let mut path = make(bounds).unwrap_or_else(|| Path::new(bounds.origin));
        path.bounds = bounds;
        path.content_mask = self.content_mask();
        path.color = self.shade_background(color.into()).opacity(self.element_opacity());
        let mut path = path.scale(scale);
        path.live = Some(crate::scene::LivePath { make: Rc::new(make), bounds, scale, moved: Point::default(), zoomed: 1. });
        self.next_frame.scene.insert_primitive(path);
        self.arm_live_paths();
    }

    fn arm_live_paths(&mut self) {
        if !std::mem::replace(&mut self.live_paths_armed, true) {
            self.on_next_frame(|window, _| window.step_live_paths());
        }
    }

    fn step_live_paths(&mut self) {
        self.live_paths_armed = false;
        self.live_paths_held = !self.animations_run();
        if self.live_paths_held {
            return;
        }
        let (shown, held) = self.rendered_frame.scene.step_live_paths();
        let (over_shown, over_held) = self.rendered_frame.overlay.step_live_paths();
        if held || over_held {
            self.arm_live_paths();
        }
        // A pending redraw replays the paths just stepped.
        if (shown || over_shown) && !self.invalidator.is_dirty() {
            redraw_census::note("present: live path", std::panic::Location::caller());
            self.needs_present.set(true);
        }
    }

    /// Paint an underline into the scene for the next frame at the current z-index.
    ///
    /// This method should only be called as part of the paint phase of element drawing.
    pub fn paint_underline(
        &mut self,
        origin: Point<Pixels>,
        width: Pixels,
        style: &UnderlineStyle,
    ) {
        self.invalidator.debug_assert_paint();
        let underline = self.underline(origin, width, style);
        self.next_frame.scene.insert_primitive(underline);
    }

    /// Paint a strikethrough into the scene for the next frame at the current z-index.
    ///
    /// This method should only be called as part of the paint phase of element drawing.
    pub fn paint_strikethrough(
        &mut self,
        origin: Point<Pixels>,
        width: Pixels,
        style: &StrikethroughStyle,
    ) {
        self.invalidator.debug_assert_paint();

        let scale_factor = self.scale_factor();
        let height = style.thickness;
        let bounds = Bounds {
            origin: origin.map(|c| ScaledPixels(round_to_device_pixel(c.0, scale_factor))),
            size: size(self.snap_stroke(width), self.snap_stroke(height)),
        };
        let opacity = self.element_opacity();

        self.next_frame.scene.insert_primitive(Underline {
            order: 0,
            pad: 0,
            bounds,
            content_mask: self.snapped_content_mask(),
            thickness: self.snap_stroke(style.thickness),
            color: self.shade(style.color.unwrap_or_default()).opacity(opacity),
            wavy: false.into(),
        });
    }

    /// Paints a monochrome (non-emoji) glyph into the scene for the next frame at the current z-index.
    ///
    /// The y component of the origin is the baseline of the glyph.
    /// You should generally prefer to use the [`ShapedLine::paint`](crate::ShapedLine::paint) or
    /// [`WrappedLine::paint`](crate::WrappedLine::paint) methods in the [`TextSystem`](crate::TextSystem).
    /// This method is only useful if you need to paint a single glyph that has already been shaped.
    ///
    /// This method should only be called as part of the paint phase of element drawing.
    pub fn paint_glyph(
        &mut self,
        origin: Point<Pixels>,
        font_id: FontId,
        glyph_id: GlyphId,
        font_size: Pixels,
        color: Hsla,
    ) -> Result<()> {
        self.invalidator.debug_assert_paint();

        let color = self.shade_ink(color);
        let element_opacity = self.element_opacity();
        let scale_factor = self.scale_factor();
        let glyph_origin = origin.scale(scale_factor);

        // Rounded down, so that a glyph past the left edge is the one it is once slid inside.
        let steps = Point::new(
            (glyph_origin.x.0 * SUBPIXEL_VARIANTS_X as f32 - 0.5).ceil(),
            round_half_toward_zero(glyph_origin.y.0 * SUBPIXEL_VARIANTS_Y as f32),
        );
        let variants = Point::new(SUBPIXEL_VARIANTS_X as f32, SUBPIXEL_VARIANTS_Y as f32);
        let whole = Point::new((steps.x / variants.x).floor(), (steps.y / variants.y).floor());
        let subpixel_variant = Point::new(
            (steps.x - whole.x * variants.x) as u8,
            (steps.y - whole.y * variants.y) as u8,
        );
        let integer_origin = whole.map(ScaledPixels);
        let subpixel_rendering = self.should_use_subpixel_rendering(font_id, font_size);
        let dilation = self.text_system().glyph_dilation_for_color(color);
        let params = RenderGlyphParams {
            font_id,
            glyph_id,
            font_size,
            subpixel_variant,
            scale_factor,
            is_emoji: false,
            subpixel_rendering,
            dilation,
        };

        let raster_bounds = self.text_system().raster_bounds(&params)?;
        if !raster_bounds.is_zero() {
            let tile = self
                .sprite_atlas
                .get_or_insert_with(params.clone().into(), &mut || {
                    let (size, bytes) = self.text_system().rasterize_glyph(&params)?;
                    Ok(Some((size, Cow::Owned(bytes))))
                })?
                .expect("Callback above only errors or returns Some");
            let bounds = Bounds {
                origin: integer_origin + raster_bounds.origin.map(Into::into),
                size: tile.bounds.size.map(Into::into),
            };
            let content_mask = self.snapped_content_mask();

            if subpixel_rendering {
                self.next_frame.scene.insert_primitive(SubpixelSprite {
                    order: 0,
                    pad: 0,
                    bounds,
                    content_mask,
                    color: color.opacity(element_opacity),
                    tile,
                    transformation: TransformationMatrix::unit(),
                });
            } else {
                self.next_frame.scene.insert_primitive(MonochromeSprite {
                    order: 0,
                    pad: 0,
                    bounds,
                    content_mask,
                    color: color.opacity(element_opacity),
                    tile,
                    transformation: TransformationMatrix::unit(),
                });
            }
        }
        Ok(())
    }

    /// Puts the glyphs of a line of text in the atlas, at every subpixel offset, ahead of the
    /// frame that first shows them.
    pub fn warm_glyphs(&mut self, text: SharedString, font_size: Pixels, run: &crate::TextRun) -> Result<()> {
        let line = self.text_system().shape_line(text, font_size, std::slice::from_ref(run), None);
        let dilation = self.text_system().glyph_dilation_for_color(run.color);
        for shaped in &line.runs {
            let subpixel_rendering = self.should_use_subpixel_rendering(shaped.font_id, font_size);
            for glyph in shaped.glyphs.iter().filter(|glyph| !glyph.is_emoji) {
                for x in 0..SUBPIXEL_VARIANTS_X {
                    let params = RenderGlyphParams {
                        font_id: shaped.font_id,
                        glyph_id: glyph.id,
                        font_size,
                        subpixel_variant: Point::new(x, 0),
                        scale_factor: self.scale_factor(),
                        is_emoji: false,
                        subpixel_rendering,
                        dilation,
                    };
                    if self.text_system().raster_bounds(&params)?.is_zero() {
                        continue;
                    }
                    self.sprite_atlas.get_or_insert_with(params.clone().into(), &mut || {
                        let (size, bytes) = self.text_system().rasterize_glyph(&params)?;
                        Ok(Some((size, Cow::Owned(bytes))))
                    })?;
                }
            }
        }
        Ok(())
    }

    /// Puts an icon in the atlas at `size`, ahead of the frame that first shows it.
    pub fn warm_svg(&mut self, path: SharedString, size: Size<Pixels>, cx: &App) -> Result<()> {
        let scale_factor = self.scale_factor();
        let params = RenderSvgParams {
            path,
            size: size.map(|side| {
                DevicePixels::from((round_to_device_pixel(side.0, scale_factor) * SMOOTH_SVG_SCALE_FACTOR).ceil() as i32)
            }),
        };
        self.sprite_atlas.get_or_insert_with(params.clone().into(), &mut || {
            Ok(cx.svg_renderer.render_alpha_mask(&params, None)?.map(|(size, bytes)| (size, Cow::Owned(bytes))))
        })?;
        Ok(())
    }

    fn should_use_subpixel_rendering(&self, font_id: FontId, font_size: Pixels) -> bool {
        // Checked first because it's cheap, while some platforms lock the window to read its
        // background appearance, and this runs for every glyph.
        if !self.platform_window.is_subpixel_rendering_supported() {
            return false;
        }

        if self.platform_window.background_appearance() != WindowBackgroundAppearance::Opaque {
            return false;
        }

        let mode = match self.text_rendering_mode.get() {
            TextRenderingMode::PlatformDefault => self
                .text_system()
                .recommended_rendering_mode(font_id, font_size),
            mode => mode,
        };

        mode == TextRenderingMode::Subpixel
    }

    /// Paints an emoji glyph into the scene for the next frame at the current z-index.
    ///
    /// The y component of the origin is the baseline of the glyph.
    /// You should generally prefer to use the [`ShapedLine::paint`](crate::ShapedLine::paint) or
    /// [`WrappedLine::paint`](crate::WrappedLine::paint) methods in the [`TextSystem`](crate::TextSystem).
    /// This method is only useful if you need to paint a single emoji that has already been shaped.
    ///
    /// This method should only be called as part of the paint phase of element drawing.
    pub fn paint_emoji(
        &mut self,
        origin: Point<Pixels>,
        font_id: FontId,
        glyph_id: GlyphId,
        font_size: Pixels,
    ) -> Result<()> {
        self.invalidator.debug_assert_paint();

        let scale_factor = self.scale_factor();
        let glyph_origin = origin.scale(scale_factor);
        let integer_origin = glyph_origin.map(|c| ScaledPixels(round_half_toward_zero(c.0)));
        let params = RenderGlyphParams {
            font_id,
            glyph_id,
            font_size,
            subpixel_variant: Default::default(),
            scale_factor,
            is_emoji: true,
            subpixel_rendering: false,
            dilation: 0,
        };

        let raster_bounds = self.text_system().raster_bounds(&params)?;
        if !raster_bounds.is_zero() {
            let tile = self
                .sprite_atlas
                .get_or_insert_with(params.clone().into(), &mut || {
                    let (size, bytes) = self.text_system().rasterize_glyph(&params)?;
                    Ok(Some((size, Cow::Owned(bytes))))
                })?
                .expect("Callback above only errors or returns Some");

            let bounds = Bounds {
                origin: integer_origin + raster_bounds.origin.map(Into::into),
                size: tile.bounds.size.map(Into::into),
            };
            let content_mask = self.snapped_content_mask();
            let opacity = self.element_opacity();

            self.next_frame.scene.insert_primitive(PolychromeSprite {
                order: 0,
                hole: 0,
                grayscale: false.into(),
                bounds,
                corner_radii: Default::default(),
                content_mask,
                tile,
                opacity,
            });
        }
        Ok(())
    }

    /// Paint a monochrome SVG into the scene for the next frame at the current stacking context.
    ///
    /// This method should only be called as part of the paint phase of element drawing.
    pub fn paint_svg(
        &mut self,
        bounds: Bounds<Pixels>,
        path: SharedString,
        data: Option<&[u8]>,
        transformation: TransformationMatrix,
        color: Hsla,
        cx: &App,
    ) -> Result<()> {
        self.invalidator.debug_assert_paint();

        let element_opacity = self.element_opacity();
        let bounds = self.snap_bounds(bounds);

        let params = RenderSvgParams {
            path,
            size: bounds.size.map(|pixels| {
                DevicePixels::from((pixels.0 * SMOOTH_SVG_SCALE_FACTOR).ceil() as i32)
            }),
        };

        let Some(tile) =
            self.sprite_atlas
                .get_or_insert_with(params.clone().into(), &mut || {
                    let Some((size, bytes)) = cx.svg_renderer.render_alpha_mask(&params, data)?
                    else {
                        return Ok(None);
                    };
                    Ok(Some((size, Cow::Owned(bytes))))
                })?
        else {
            return Ok(());
        };
        let content_mask = self.snapped_content_mask();
        let svg_bounds = Bounds {
            origin: bounds.center()
                - Point::new(
                    ScaledPixels(tile.bounds.size.width.0 as f32 / SMOOTH_SVG_SCALE_FACTOR / 2.),
                    ScaledPixels(tile.bounds.size.height.0 as f32 / SMOOTH_SVG_SCALE_FACTOR / 2.),
                ),
            size: tile
                .bounds
                .size
                .map(|value| ScaledPixels(value.0 as f32 / SMOOTH_SVG_SCALE_FACTOR)),
        };
        let final_bounds = svg_bounds
            .map_origin(|value| ScaledPixels(round_half_toward_zero(value.0)))
            .map_size(|size| size.ceil());

        self.next_frame.scene.insert_primitive(MonochromeSprite {
            order: 0,
            pad: 0,
            bounds: final_bounds,
            content_mask,
            color: self.shade_ink(color).opacity(element_opacity),
            tile,
            transformation,
        });

        Ok(())
    }

    /// Paint an image into the scene for the next frame at the current z-index.
    /// This method will panic if the frame_index is not valid
    ///
    /// This method should only be called as part of the paint phase of element drawing.
    /// Paint an image into `bounds`, positioning and scaling it according to `image_bounds`.
    ///
    /// The visible region rendered is `bounds.intersect(&image_bounds)`, with `corner_radii`
    /// applied to `bounds`.
    pub(crate) fn paint_animated_image(
        &mut self,
        bounds: Bounds<Pixels>,
        image_bounds: Bounds<Pixels>,
        corner_radii: Corners<Pixels>,
        data: Arc<RenderImage>,
        clock: Rc<Cell<(usize, Option<Instant>)>>,
        grayscale: bool,
    ) -> Result<()> {
        let frame_index = clock.get().0;
        // On a compositor layer the window only punches its hole: the frame its tile already
        // holds will do, rather than one decoded and uploaded for nothing. Should it come off
        // the layer, `draw_held_frames` puts its due frame in.
        let drawn = self.media_held.get(&data.id).copied().unwrap_or(frame_index);
        let before = self.next_frame.scene.recorded.polychrome_sprites.len();
        // A layer takes its picture's one sprite; a window that draws them all may cut it up.
        let solid = !self.media_layers && data.is_known_opaque();
        let whole = self.media_layers && data.frame_count() > 1;
        self.paint_picture(bounds, image_bounds, corner_radii, data.clone(), drawn, grayscale, solid, whole)?;
        // As recorded for replay, so a picture this frame's clip hides counts too.
        if let Some((tile, at)) = self.next_frame.scene.recorded.polychrome_sprites.get(before).map(|s| (s.tile, s.bounds)) {
            self.next_frame.animated.push(AnimatedSprite {
                data,
                clock,
                shown: frame_index,
                drawn,
                tile,
                at,
                visible: bounds.intersect(&image_bounds),
                image: image_bounds,
                live: None,
                media: None,
                covered: false,
                overlay: self.painting_overlay,
            });
        }
        Ok(())
    }

    /// A glyph's coverage at one pixel per point, for effects composited on the CPU: where its
    /// top left lands for a baseline at `origin`, its size, and a byte per pixel.
    pub fn glyph_mask(&self, origin: Point<f32>, font_id: FontId, glyph_id: GlyphId, font_size: Pixels) -> Option<(Point<i32>, Size<i32>, Vec<u8>)> {
        let step = (origin.x * SUBPIXEL_VARIANTS_X as f32).round();
        let whole = (step / SUBPIXEL_VARIANTS_X as f32).floor();
        let params = RenderGlyphParams {
            font_id,
            glyph_id,
            font_size,
            subpixel_variant: Point::new((step - whole * SUBPIXEL_VARIANTS_X as f32) as u8, 0),
            scale_factor: 1.,
            is_emoji: false,
            subpixel_rendering: false,
            dilation: 0,
        };
        let bounds = self.text_system().raster_bounds(&params).ok()?;
        if bounds.is_zero() {
            return None;
        }
        let (size, bytes) = self.text_system().rasterize_glyph(&params).ok()?;
        let at = point(whole as i32 + bounds.origin.x.0, origin.y.round() as i32 + bounds.origin.y.0);
        Some((at, crate::size(size.width.0, size.height.0), bytes))
    }

    /// The decoded pixels of `source`, or nothing while it loads (the view redraws when it lands).
    pub fn image_pixels(&mut self, source: &crate::ImageSource, cx: &mut App) -> Option<Arc<RenderImage>> {
        source.use_data(None, self, cx)?.ok()
    }

    /// Paints what `live` holds, and lets [`Self::present_live`] show whatever it holds later
    /// by swapping its tile in the presented frame: no render, layout or paint.
    pub fn paint_live_image(&mut self, bounds: Bounds<Pixels>, corner_radii: Corners<Pixels>, live: LiveImage) -> Result<()> {
        self.paint_live_image_in(bounds, bounds, corner_radii, live)
    }

    /// [`Window::paint_live_image`] drawn at `image_bounds` and clipped to `bounds`, as
    /// [`ObjectFit::Cover`] places it.
    pub fn paint_live_image_in(
        &mut self,
        bounds: Bounds<Pixels>,
        image_bounds: Bounds<Pixels>,
        corner_radii: Corners<Pixels>,
        live: LiveImage,
    ) -> Result<()> {
        let data = live.borrow().clone();
        let before = self.next_frame.scene.recorded.polychrome_sprites.len();
        self.paint_picture(bounds, image_bounds, corner_radii, data.clone(), 0, false, false, self.media_layers)?;
        // As recorded for replay, so a picture this frame's clip hides counts too.
        if let Some((tile, at)) = self.next_frame.scene.recorded.polychrome_sprites.get(before).map(|s| (s.tile, s.bounds)) {
            self.next_frame.animated.push(AnimatedSprite {
                data,
                clock: Rc::default(),
                shown: 0,
                drawn: 0,
                tile,
                at,
                visible: bounds.intersect(&image_bounds),
                image: image_bounds,
                live: Some(live),
                media: None,
                covered: false,
                overlay: self.painting_overlay,
            });
        }
        Ok(())
    }

    /// Whether the presented frame shows `live`.
    pub fn live_shown(&self, live: &LiveImage) -> bool {
        let mut records = self.rendered_frame.animated.iter().filter(|a| a.live.as_ref().is_some_and(|l| Rc::ptr_eq(l, live))).peekable();
        if records.peek().is_none() {
            return false;
        }
        let drawn = self.rendered_frame.drawn_sprites();
        records.any(|a| drawn.contains(&sprite_key(&a.tile, &a.at)))
    }

    /// Moves every animated picture on screen to its due frame by swapping tiles in the
    /// presented scene: no render, layout or paint unless something else asked for one.
    pub(crate) fn step_animations(&mut self, cx: &mut App) {
        let probe = draw_stats::probe_start();
        self.step_animations_now(cx);
        draw_stats::probe_since("step_animations", probe);
    }

    fn step_animations_now(&mut self, cx: &mut App) {
        const FULL_DRAW_EVERY: Duration = Duration::from_secs(30);
        let held = ANIMATIONS_HELD.get();
        // A pending redraw still steps first: cached panes replay these tiles, so a hover
        // elsewhere that redraws the window must not hold them on their old frame.
        let dirty = self.invalidator.is_dirty();
        if !self.animations_run()
            || cx.reduce_motion()
            || (*REST_FULL_DRAW && self.last_full_draw.elapsed() > FULL_DRAW_EVERY)
        {
            self.refresh();
            return;
        }
        let now = Instant::now();
        let since = held.unwrap_or_else(|| now.saturating_duration_since(crate::elements::anim_epoch()));
        let mut next: Option<Duration> = None;
        let mut changed = false;
        let mut records = std::mem::take(&mut self.rendered_frame.animated);
        // One tick for all, so they step together. Any one picture's delay would hold the
        // others for uneven times.
        let tick = records
            .iter()
            .filter(|r| r.data.frame_count() > 1)
            .map(|r| crate::elements::frame_grain(&r.data))
            .fold(Duration::ZERO, crate::elements::common_tick);
        if !tick.is_zero() {
            crate::elements::set_anim_tick(tick);
        }
        let tick = crate::elements::anim_tick();
        self.release_left_frames(&records);
        // A replayed row keeps records for pictures its clip hides: those wait.
        let on_screen = self.rendered_frame.drawn_sprites();
        // (tile shown, where, tile due): applied in one pass over the scene below.
        let mut swaps: Vec<(AtlasTile, Bounds<ScaledPixels>, AtlasTile)> = Vec::new();
        for r in &mut records {
            let count = r.data.frame_count();
            if count < 2 || !on_screen.contains(&sprite_key(&r.tile, &r.at)) {
                continue;
            }
            let shown = r.shown.min(count - 1);
            let (ix, due) = crate::elements::ticked_frame(&r.data, since, tick);
            if let Some(id) = r.media {
                // What the layer holds, not the record: a rebuild may have moved the record on.
                if self.media_frames.get(&id) != Some(&(r.data.id, ix))
                {
                    let probe = draw_stats::probe_start();
                    let key = frame_key(&r.data, ix);
                    if r.data.with_media_frame(ix, |frame| self.platform_window.show_media_frame_keyed(id, key, frame)).is_some() {
                        draw_stats::probe_since("show_media_frame", probe);
                        self.media_frames.insert(id, (r.data.id, ix));
                        frame_trace::shown(id, &r.data, ix);
                    }
                }
                r.shown = ix;
            } else if ix != shown {
                let data = r.data.clone();
                if let Ok(Some(tile)) = image_tile(&*self.sprite_atlas, &data, ix) {
                    let sub = sub_tile(tile, r.visible, r.image);
                    swaps.push((r.tile, r.at, sub));
                    r.tile = sub;
                    let left = std::mem::replace(&mut r.drawn, ix);
                    r.shown = ix;
                    changed = true;
                    if streams_frames(&data) && !self.anim_left.contains(&(data.id, left)) {
                        self.anim_left.push((data.id, left));
                    }
                }
            }
            r.clock.set((ix, Some(now)));
            next = Some(next.map_or(due, |n| n.min(due)));
        }
        if !swaps.is_empty() {
            let due = |tile: &AtlasTile, at: &Bounds<ScaledPixels>| {
                swaps.iter().find(|(shown, where_, _)| shown == tile && where_ == at).map(|s| s.2)
            };
            let frame = &mut self.rendered_frame;
            for scene in [&mut frame.scene, &mut frame.overlay] {
                for sprite in scene.polychrome_sprites.iter_mut() {
                    if let Some(tile) = due(&sprite.tile, &sprite.bounds) {
                        sprite.tile = tile;
                    }
                }
                // A cached view's next frame replays these recorded copies, not the sprites above.
                for sprite in scene.recorded.polychrome_sprites.iter_mut() {
                    if let Some(tile) = due(&sprite.tile, &sprite.bounds) {
                        sprite.tile = tile;
                    }
                }
            }
        }
        self.rendered_frame.animated = records;
        // A pending redraw replays the tiles just stepped; a refresh would re-render every cached pane.
        if changed && !dirty {
            redraw_census::note("present: animation stepped off layers", std::panic::Location::caller());
            self.needs_present.set(true);
            self.invalidator.wake_platform();
        }
        if let Some(due) = next.filter(|_| held.is_none()) {
            crate::elements::wake_animations_after(self, cx, now, due);
        }
    }

    /// Pictures painted with the frame they held for a layer, now drawn by the window: each
    /// one's due frame swapped in before the scene is drawn.
    fn draw_held_frames(&mut self) {
        let mut swaps: Vec<(AtlasTile, Bounds<ScaledPixels>, AtlasTile)> = Vec::new();
        let mut records = std::mem::take(&mut self.rendered_frame.animated);
        for r in &mut records {
            let count = r.data.frame_count();
            if r.media.is_some() || r.live.is_some() || count < 2 || r.drawn == r.shown.min(count - 1) {
                continue;
            }
            let frame = r.shown.min(count - 1);
            if let Ok(Some(tile)) = image_tile(&*self.sprite_atlas, &r.data, frame) {
                let sub = sub_tile(tile, r.visible, r.image);
                swaps.push((r.tile, r.at, sub));
                r.tile = sub;
                r.drawn = frame;
            }
        }
        self.rendered_frame.animated = records;
        if swaps.is_empty() {
            return;
        }
        let due = |tile: &AtlasTile, at: &Bounds<ScaledPixels>| {
            swaps.iter().find(|(shown, where_, _)| shown == tile && where_ == at).map(|s| s.2)
        };
        let frame = &mut self.rendered_frame;
        for scene in [&mut frame.scene, &mut frame.overlay] {
            for sprite in scene.polychrome_sprites.iter_mut() {
                if let Some(tile) = due(&sprite.tile, &sprite.bounds) {
                    sprite.tile = tile;
                }
            }
            for sprite in scene.recorded.polychrome_sprites.iter_mut() {
                if let Some(tile) = due(&sprite.tile, &sprite.bounds) {
                    sprite.tile = tile;
                }
            }
        }
    }

    /// The frames big animations stepped off last time, out of the atlas unless something on
    /// screen still shows them: one such animation holds a tile or two, not one per frame.
    fn release_left_frames(&mut self, records: &[AnimatedSprite]) {
        if self.anim_left.is_empty() {
            return;
        }
        let kept: FxHashSet<(AtlasTextureId, u32)> = self.rendered_frame.held_tiles().collect();
        for (id, frame_index) in std::mem::take(&mut self.anim_left) {
            if records.iter().any(|r| r.data.id == id && r.shown == frame_index) {
                continue;
            }
            let key: AtlasKey = RenderImageParams { image_id: id, frame_index }.into();
            let held = matches!(self.sprite_atlas.get_or_insert_with(key.clone(), &mut || Ok(None)),
                Ok(Some(t)) if kept.contains(&(t.texture_id, t.tile_id.0)));
            if !held {
                self.sprite_atlas.remove(&key);
            }
        }
    }

    /// Whether native views can show in this window: [`Self::paint_native_view`].
    pub fn supports_native_views(&self) -> bool {
        self.platform_window.supports_native_views()
    }

    /// Hands the window native view `view` (an `NSView *` on macOS) as `id`, shown only where a
    /// frame paints its hole. The caller keeps it alive until [`Self::detach_native_view`].
    pub fn attach_native_view(&mut self, id: u32, view: *mut std::ffi::c_void) {
        if id < u32::MAX - 2 && self.native_attached.insert(id) {
            self.platform_window.attach_native_view(id, view);
        }
    }

    /// Hands the window `view`, composited below its drawing as `id` and shown only where a
    /// frame paints its hole: [`Self::attach_native_view`] for a window that composites itself.
    pub fn attach_composited_view(&mut self, id: u32, view: std::rc::Rc<dyn crate::CompositedView>) {
        if id < u32::MAX - 2 && self.native_attached.insert(id) {
            self.platform_window.attach_composited_view(id, view);
        }
    }

    /// The native views the last frame showed, with their bounds in device pixels.
    pub fn native_views_shown(&self) -> Vec<(u32, Bounds<ScaledPixels>)> {
        self.native_shown.iter().map(|v| (v.id, v.bounds)).collect()
    }

    /// Sends the wheel over native views' holes to the views: a page that scrolls itself, with
    /// nothing of the window's over it.
    pub fn set_native_wheel(&self, through: bool) {
        self.platform_window.set_native_wheel(through);
    }

    /// Lets presses fall through the whole window to the windows under it: an overlay at rest.
    pub fn set_hit_through(&self, through: bool) {
        self.platform_window.set_hit_through(through);
    }

    /// Takes native view `id` back: it leaves the window.
    pub fn detach_native_view(&mut self, id: u32) {
        if self.native_attached.remove(&id) {
            self.platform_window.detach_native_view(id);
            self.native_shown.retain(|v| v.id != id);
        }
    }

    /// Punches a hole through the window at `bounds` (within the content mask, rounded by
    /// `corner_radii`) where native view `id` shows, at `bounds`' size: whatever paints later
    /// shows over it, as anything drawn over a picture does.
    pub fn paint_native_view(&mut self, id: u32, bounds: Bounds<Pixels>, corner_radii: Corners<Pixels>) -> Result<()> {
        self.invalidator.debug_assert_paint();
        // Before the view is attached there is nothing under the hole but the desktop.
        if bounds.size.width <= Pixels::ZERO || bounds.size.height <= Pixels::ZERO || !self.native_attached.contains(&id) {
            return Ok(());
        }
        let data = self
            .native_hole
            .get_or_insert_with(|| {
                let white = image::RgbaImage::from_pixel(1, 1, image::Rgba([255; 4]));
                Arc::new(RenderImage::new(smallvec::smallvec![image::Frame::new(white)]))
            })
            .clone();
        let Some(tile) = image_tile(&*self.sprite_atlas, &data, 0)? else { return Ok(()) };
        let corner_radii = corner_radii.clamp_radii_for_quad_size(bounds.size).scale(self.scale_factor());
        self.next_frame.scene.insert_primitive(PolychromeSprite {
            order: 0,
            hole: id + 2,
            grayscale: false.into(),
            bounds: self.snap_bounds(bounds),
            content_mask: self.snapped_content_mask(),
            corner_radii,
            tile,
            opacity: 1.,
        });
        Ok(())
    }

    /// Shows each attached native view where this frame punched its hole, with what is drawn
    /// over the hole, and hides the rest.
    fn place_native_views(&mut self) {
        if self.native_attached.is_empty() {
            return;
        }
        const MOST: usize = 32;
        let scene = &self.rendered_frame.scene;
        let mut views: Vec<crate::NativeView> = Vec::new();
        for s in scene.polychrome_sprites.iter().filter(|s| s.hole >= 2) {
            let id = s.hole - 2;
            let clip = s.bounds.intersect(&s.content_mask.bounds);
            if clip.is_empty() || !self.native_attached.contains(&id) || views.iter().any(|v| v.id == id) {
                continue;
            }
            let mut over: Vec<Bounds<ScaledPixels>> = Vec::new();
            let mut covered = false;
            let mut add = |order: crate::DrawOrder, b: Bounds<ScaledPixels>, overlay: bool| {
                if covered || (!overlay && order <= s.order) {
                    return;
                }
                let b = b.intersect(&clip);
                if b.is_empty() {
                    return;
                }
                if over.len() == MOST {
                    covered = true;
                    over.clear();
                } else {
                    over.push(b);
                }
            };
            for (scene, overlay) in [(scene, false), (&self.rendered_frame.overlay, true)] {
                for q in &scene.quads {
                    add(q.order, q.bounds.intersect(&q.content_mask.bounds), overlay);
                }
                for p in &scene.polychrome_sprites {
                    add(p.order, p.bounds.intersect(&p.content_mask.bounds), overlay);
                }
                for p in &scene.paths {
                    add(p.order, p.bounds.intersect(&p.content_mask.bounds), overlay);
                }
                for p in &scene.surfaces {
                    add(p.order, p.bounds.intersect(&p.content_mask.bounds), overlay);
                }
                for p in &scene.backdrops {
                    add(p.order, p.bounds.intersect(&p.content_mask.bounds), overlay);
                }
            }
            views.push(crate::NativeView { id, bounds: s.bounds, clip, over, covered });
        }
        if views != self.native_shown {
            self.platform_window.set_native_views(&views);
            self.native_shown = views;
        }
    }

    /// Paints the visible part of `image_bounds` within `bounds`: one frame of `data`.
    pub fn paint_image(
        &mut self,
        bounds: Bounds<Pixels>,
        image_bounds: Bounds<Pixels>,
        corner_radii: Corners<Pixels>,
        data: Arc<RenderImage>,
        frame_index: usize,
        grayscale: bool,
    ) -> Result<()> {
        let still = !data.partial && (data.frame_count() == 1 || data.is_known_opaque());
        self.paint_picture(bounds, image_bounds, corner_radii, data, frame_index, grayscale, still, false)
    }

    /// [`Self::paint_image`], where a `still` picture stays opaque, if it is, until the next frame,
    /// and a `whole` one is never cut into pieces.
    #[allow(clippy::too_many_arguments)]
    fn paint_picture(
        &mut self,
        bounds: Bounds<Pixels>,
        image_bounds: Bounds<Pixels>,
        corner_radii: Corners<Pixels>,
        data: Arc<RenderImage>,
        frame_index: usize,
        grayscale: bool,
        still: bool,
        whole: bool,
    ) -> Result<()> {
        self.invalidator.debug_assert_paint();

        let visible_bounds = bounds.intersect(&image_bounds);
        if visible_bounds.size.width <= Pixels::ZERO || visible_bounds.size.height <= Pixels::ZERO {
            return Ok(());
        }
        if image_bounds.size.width <= Pixels::ZERO || image_bounds.size.height <= Pixels::ZERO {
            return Ok(());
        }

        let tile = image_tile(&*self.sprite_atlas, &data, frame_index)?
            .expect("It's the caller's job to pass a valid frame index");
        self.anim_painted.insert(data.id, (self.last_full_draw, data.frame_count()));

        let mut visible_bounds_snapped = self.snap_bounds(visible_bounds);
        // Made at the pixels it shows, it is drawn on exactly as many, whichever way a box of
        // part pixels rounds where it stands.
        if visible_bounds == image_bounds {
            let own = tile.bounds.size.map(|n| ScaledPixels(n.0 as f32));
            let off = visible_bounds_snapped.size;
            if (own.width.0 - off.width.0).abs() <= 1. && (own.height.0 - off.height.0).abs() <= 1. {
                visible_bounds_snapped.size = own;
            }
        }
        let sub_tile = sub_tile(tile, visible_bounds, image_bounds);

        let content_mask = self.snapped_content_mask();
        let corner_radii = corner_radii
            .clamp_radii_for_quad_size(visible_bounds.size)
            .scale(self.scale_factor());
        let opacity = self.element_opacity();

        let mut flags = crate::PaddedBool32::picture(grayscale, still && data.is_opaque());
        if whole {
            flags.keep_whole();
        }
        self.next_frame.scene.insert_primitive(PolychromeSprite {
            order: 0,
            hole: 0,
            grayscale: flags,
            bounds: visible_bounds_snapped,
            content_mask,
            corner_radii,
            tile: sub_tile,
            opacity,
        });
        Ok(())
    }

    /// Paints `data`, the part at `at` of a `whole`-sized image shown at `image_bounds`, on the
    /// very pixels [`Self::paint_image`] would put that part of the whole.
    pub fn paint_image_part(
        &mut self,
        bounds: Bounds<Pixels>,
        image_bounds: Bounds<Pixels>,
        whole: Size<DevicePixels>,
        at: Point<DevicePixels>,
        data: Arc<RenderImage>,
    ) -> Result<()> {
        self.invalidator.debug_assert_paint();
        let visible = bounds.intersect(&image_bounds);
        if visible.size.width <= Pixels::ZERO || visible.size.height <= Pixels::ZERO {
            return Ok(());
        }
        let tile = image_tile(&*self.sprite_atlas, &data, 0)?.context("an image with no frame")?;
        self.anim_painted.insert(data.id, (self.last_full_draw, data.frame_count()));
        // What the whole would draw: these device pixels from these texels of it.
        let on = self.snap_bounds(visible);
        let from = Bounds { origin: Point::default(), size: whole };
        let from = sub_tile(AtlasTile { bounds: from, ..tile }, visible, image_bounds).bounds;
        if from.size.width.0 <= 0 || from.size.height.0 <= 0 {
            return Ok(());
        }
        let (sx, sy) = (on.size.width.0 / from.size.width.0 as f32, on.size.height.0 / from.size.height.0 as f32);
        let part = Bounds {
            origin: point(
                ScaledPixels(on.origin.x.0 + (at.x.0 - from.origin.x.0) as f32 * sx),
                ScaledPixels(on.origin.y.0 + (at.y.0 - from.origin.y.0) as f32 * sy),
            ),
            size: size(
                ScaledPixels(tile.bounds.size.width.0 as f32 * sx),
                ScaledPixels(tile.bounds.size.height.0 as f32 * sy),
            ),
        };
        let mask = self.snapped_content_mask();
        let content_mask = ContentMask { bounds: mask.bounds.intersect(&on), ..mask };
        let opacity = self.element_opacity();
        self.next_frame.scene.insert_primitive(PolychromeSprite {
            order: 0,
            hole: 0,
            grayscale: crate::PaddedBool32::picture(false, data.is_opaque()),
            bounds: part,
            content_mask,
            corner_radii: Corners::default(),
            tile,
            opacity,
        });
        Ok(())
    }

    /// Paint a surface into the scene for the next frame at the current z-index.
    ///
    /// This method should only be called as part of the paint phase of element drawing.
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    pub fn paint_surface(
        &mut self,
        bounds: Bounds<Pixels>,
        image_buffer: CFRetained<CVPixelBuffer>,
    ) {
        use crate::PaintSurface;

        self.invalidator.debug_assert_paint();

        let bounds = self.snap_bounds(bounds);
        let content_mask = self.snapped_content_mask();
        self.next_frame.scene.insert_primitive(PaintSurface {
            order: 0,
            bounds,
            content_mask,
            image_buffer,
        });
    }

    /// Removes an image from the sprite atlas.
    pub fn drop_image(&mut self, data: Arc<RenderImage>) -> Result<()> {
        // One still drawn keeps its tiles: freed, their space would take another image's
        // pixels while the presented frame (and its animation's tile swaps) still sample it.
        let waiting = std::mem::take(&mut self.deferred_drops);
        for image in waiting.into_iter().chain(std::iter::once(data)) {
            if self.image_on_screen(&image) {
                if !self.deferred_drops.iter().any(|d| d.id == image.id) {
                    self.deferred_drops.push(image);
                }
            } else {
                self.release_image(&image);
            }
        }
        Ok(())
    }

    /// A painted image keeps its tiles while it lives (a cache's idle sweep, often a minute or
    /// more), a copy of pixels the cache holds anyway. One off screen for a few seconds (an
    /// animation, each frame its own tile, sooner) gives its tiles back; drawn again, it uploads
    /// again.
    fn sweep_animation_tiles(&mut self, now: Instant) {
        const IDLE: Duration = Duration::from_secs(2);
        const IDLE_STILL: Duration = Duration::from_secs(5);
        // An icon or a face costs little to keep, and a list scrolled back shows it again.
        const IDLE_SMALL: Duration = Duration::from_secs(30);
        const SMALL: i32 = 256;
        if self.anim_painted.is_empty() || now.duration_since(self.anim_swept) < Duration::from_secs(1) {
            return;
        }
        self.anim_swept = now;
        // A cached view or kept row replays without painting, so what is on screen is seen now.
        let held: FxHashSet<(AtlasTextureId, u32)> = self.rendered_frame.held_tiles().collect();
        // A compositor layer may be showing one in place of its sprite.
        let layered: FxHashSet<ImageId> = self.rendered_frame.animated.iter().map(|a| a.data.id).collect();
        let atlas = &self.sprite_atlas;
        self.anim_painted.retain(|&id, (seen, frames)| {
            let key = |frame_index| -> AtlasKey { RenderImageParams { image_id: id, frame_index }.into() };
            let tile = |frame_index| atlas.get_or_insert_with(key(frame_index), &mut || Ok(None)).ok().flatten();
            if layered.contains(&id) || (0..*frames).any(|f| tile(f).is_some_and(|t| held.contains(&(t.texture_id, t.tile_id.0)))) {
                *seen = now;
                return true;
            }
            let small = || tile(0).is_some_and(|t| t.bounds.size.width.0 <= SMALL && t.bounds.size.height.0 <= SMALL);
            let idle = if *frames > 1 { IDLE } else if small() { IDLE_SMALL } else { IDLE_STILL };
            if now.duration_since(*seen) <= idle {
                return true;
            }
            for f in 0..*frames {
                atlas.remove(&key(f));
            }
            false
        });
    }

    /// Whether any frame of `data` is in the scene on screen, or in what the next may replay.
    pub fn image_on_screen(&self, data: &RenderImage) -> bool {
        // A picture stepping on screen (its tile swapped in, or a compositor layer showing it)
        // is drawn still, with no render to stamp its caches' use.
        if self.rendered_frame.animated.iter().any(|a| a.data.id == data.id) {
            return true;
        }
        let tiles: Vec<(AtlasTextureId, u32)> = (0..data.frame_count())
            .filter_map(|frame_index| {
                let key = RenderImageParams { image_id: data.id, frame_index }.into();
                let tile = self.sprite_atlas.get_or_insert_with(key, &mut || Ok(None)).ok().flatten()?;
                Some((tile.texture_id, tile.tile_id.0))
            })
            .collect();
        // Mid-draw, the frame being built counts too; at rest it is empty.
        !tiles.is_empty() && self.rendered_frame.held_tiles().chain(self.next_frame.held_tiles()).any(|t| tiles.contains(&t))
    }

    fn release_image(&mut self, data: &RenderImage) {
        self.anim_painted.remove(&data.id);
        for frame_index in 0..data.frame_count() {
            let params = RenderImageParams {
                image_id: data.id,
                frame_index,
            };

            self.sprite_atlas.remove(&params.clone().into());
        }
    }

    /// Returns whether every frame of an image is present in the sprite atlas.
    #[cfg(any(test, feature = "test-support"))]
    pub fn has_image_atlas_entry(&self, data: &RenderImage) -> bool {
        data.frame_count() > 0
            && (0..data.frame_count()).all(|frame_index| {
                self.sprite_atlas.contains(
                    &RenderImageParams {
                        image_id: data.id,
                        frame_index,
                    }
                    .into(),
                )
            })
    }

    /// Add a node to the layout tree for the current frame. Takes the `Style` of the element for which
    /// layout is being requested, along with the layout ids of any children. This method is called during
    /// calls to the [`Element::request_layout`] trait method and enables any element to participate in layout.
    ///
    /// This method should only be called as part of the request_layout or prepaint phase of element drawing.
    #[must_use]
    pub fn request_layout(
        &mut self,
        style: Style,
        children: impl IntoIterator<Item = LayoutId>,
        cx: &mut App,
    ) -> LayoutId {
        self.invalidator.debug_assert_prepaint();

        cx.layout_id_buffer.clear();
        cx.layout_id_buffer.extend(children);
        let rem_size = self.rem_size();
        let scale_factor = self.scale_factor();

        self.layout_engine.as_mut().unwrap().request_layout(
            style,
            rem_size,
            scale_factor,
            &cx.layout_id_buffer,
        )
    }

    /// Add a node to the layout tree for the current frame. Instead of taking a `Style` and children,
    /// this variant takes a function that is invoked during layout so you can use arbitrary logic to
    /// determine the element's size. One place this is used internally is when measuring text.
    ///
    /// The given closure is invoked at layout time with the known dimensions and available space and
    /// returns a `Size`.
    ///
    /// This method should only be called as part of the request_layout or prepaint phase of element drawing.
    pub fn request_measured_layout<F>(&mut self, style: Style, measure: F) -> LayoutId
    where
        F: Fn(Size<Option<Pixels>>, Size<AvailableSpace>, &mut Window, &mut App) -> Size<Pixels>
            + 'static,
    {
        self.invalidator.debug_assert_prepaint();

        let rem_size = self.rem_size();
        let scale_factor = self.scale_factor();
        self.layout_engine
            .as_mut()
            .unwrap()
            .request_measured_layout(style, rem_size, scale_factor, measure)
    }

    /// Compute the layout for the given id within the given available space.
    /// This method is called for its side effect, typically by the framework prior to painting.
    /// After calling it, you can request the bounds of the given layout node id or any descendant.
    ///
    /// This method should only be called as part of the prepaint phase of element drawing.
    pub fn compute_layout(
        &mut self,
        layout_id: LayoutId,
        available_space: Size<AvailableSpace>,
        cx: &mut App,
    ) {
        self.invalidator.debug_assert_prepaint();

        let mut layout_engine = self.layout_engine.take().unwrap();
        layout_engine.compute_layout(layout_id, available_space, self, cx);
        self.layout_engine = Some(layout_engine);
    }

    /// Whether the element being drawn is laid out right to left: the window is mirrored
    /// and no ancestor opted out with [`crate::Styled::keep_ltr`].
    pub fn mirrored(&self) -> bool {
        crate::layout_rtl() && !self.keep_ltr
    }

    pub(crate) fn keeps_ltr(&self, layout_id: LayoutId) -> bool {
        self.layout_engine.as_ref().is_some_and(|e| e.keeps_ltr(layout_id))
    }

    /// Obtain the bounds computed for the given LayoutId relative to the window. This method will usually be invoked by
    /// GPUI itself automatically in order to pass your element its `Bounds` automatically.
    ///
    /// This method should only be called as part of element drawing.
    /// The margins around a laid-out element, as [`Window::layout_bounds`] leaves them out.
    pub fn layout_margin(&self, layout_id: LayoutId) -> Edges<Pixels> {
        self.layout_engine.as_ref().unwrap().layout_margin(layout_id, self.scale_factor())
    }

    pub fn layout_bounds(&mut self, layout_id: LayoutId) -> Bounds<Pixels> {
        self.invalidator.debug_assert_prepaint();

        let scale_factor = self.scale_factor();
        let mut bounds = self
            .layout_engine
            .as_mut()
            .unwrap()
            .layout_bounds(layout_id, scale_factor)
            .map(Into::into);
        let snapped_offset = self.pixel_snap_point(self.element_offset());
        bounds.origin += snapped_offset;
        bounds
    }

    /// This method should be called during `prepaint`. You can use
    /// the returned [Hitbox] during `paint` or in an event handler
    /// to determine whether the inserted hitbox was the topmost.
    ///
    /// This method should only be called as part of the prepaint phase of element drawing.
    pub fn insert_hitbox(&mut self, bounds: Bounds<Pixels>, behavior: HitboxBehavior) -> Hitbox {
        self.invalidator.debug_assert_prepaint();

        let mut content_mask = self.content_mask();
        let mut clips = SmallVec::new();
        clips.push(content_mask.bounds);
        if let Some((outer, _)) = self.keyed_outer.last() {
            content_mask = content_mask.intersect(outer);
            clips.extend(self.keyed_outer[1..].iter().rev().map(|(_, own)| *own));
        }
        let id = self.next_hitbox_id;
        self.next_hitbox_id = self.next_hitbox_id.next();
        // A muted subtree's hitboxes contain no point, so nothing in it is hovered or hit.
        let bounds = if self.input_muted { Bounds::new(bounds.origin, Size::default()) } else { bounds };
        let hitbox = Hitbox {
            id,
            bounds,
            content_mask,
            behavior,
            clips,
            follows: false,
        };
        self.next_frame.hitboxes.push(hitbox.clone());
        hitbox
    }

    /// Marks `hitbox`, just inserted, as one [followed](Self::on_move_over) by a listener.
    pub(crate) fn follow_hitbox(&mut self, hitbox: &mut Hitbox) {
        hitbox.follows = true;
        if let Some(last) = self.next_frame.hitboxes.last_mut().filter(|last| last.id == hitbox.id) {
            last.follows = true;
        }
    }

    /// The platform window's control areas as the frame on screen holds them.
    #[cfg(any(test, feature = "test-support"))]
    pub fn rendered_window_controls(&self) -> Vec<WindowControlArea> {
        self.rendered_frame.window_control_hitboxes.iter().map(|(area, _)| *area).collect()
    }

    /// Set a hitbox which will act as a control area of the platform window.
    ///
    /// This method should only be called as part of the paint phase of element drawing.
    pub fn insert_window_control_hitbox(&mut self, area: WindowControlArea, hitbox: Hitbox) {
        self.invalidator.debug_assert_paint();
        self.next_frame.window_control_hitboxes.push((area, hitbox));
    }

    /// Sets the key context for the current element. This context will be used to translate
    /// keybindings into actions.
    ///
    /// This method should only be called as part of the paint phase of element drawing.
    pub fn set_key_context(&mut self, context: KeyContext) {
        self.invalidator.debug_assert_paint();
        self.next_frame.dispatch_tree.set_key_context(context);
    }

    /// Sets the focus handle for the current element. This handle will be used to manage focus state
    /// and keyboard event dispatch for the element.
    ///
    /// This method should only be called as part of the prepaint phase of element drawing.
    pub fn set_focus_handle(&mut self, focus_handle: &FocusHandle, _: &App) {
        self.invalidator.debug_assert_prepaint();
        if focus_handle.is_focused(self) {
            self.next_frame.focus = Some(focus_handle.id);
        }
        self.next_frame.dispatch_tree.set_focus_id(focus_handle.id);
    }

    /// Sets the view id for the current element, which will be used to manage view caching.
    ///
    /// This method should only be called as part of element prepaint. We plan on removing this
    /// method eventually when we solve some issues that require us to construct editor elements
    /// directly instead of always using editors via views.
    pub fn set_view_id(&mut self, view_id: EntityId) {
        self.invalidator.debug_assert_prepaint();
        self.next_frame.dispatch_tree.set_view_id(view_id);
    }

    /// Get the entity ID for the currently rendering view
    pub fn current_view(&self) -> EntityId {
        self.invalidator.debug_assert_paint_or_prepaint();
        self.rendered_entity_stack.last().copied().unwrap()
    }

    #[inline]
    pub(crate) fn with_rendered_view<R>(
        &mut self,
        id: EntityId,
        f: impl FnOnce(&mut Self) -> R,
    ) -> R {
        self.rendered_entity_stack.push(id);
        self.note_drawing_view();
        let result = f(self);
        self.rendered_entity_stack.pop();
        self.note_drawing_view();
        result
    }

    fn note_drawing_view(&self) {
        let root = self.root.as_ref().map(|r| r.entity_id());
        DRAWING_VIEW.with(|v| v.set(self.rendered_entity_stack.last().copied().filter(|id| Some(*id) != root)));
    }

    /// Executes the provided function with the specified image cache.
    pub fn with_image_cache<F, R>(&mut self, image_cache: Option<AnyImageCache>, f: F) -> R
    where
        F: FnOnce(&mut Self) -> R,
    {
        if let Some(image_cache) = image_cache {
            self.image_cache_stack.push(image_cache);
            let result = f(self);
            self.image_cache_stack.pop();
            result
        } else {
            f(self)
        }
    }

    /// Sets an input handler, such as [`ElementInputHandler`][element_input_handler], which interfaces with the
    /// platform to receive textual input with proper integration with concerns such
    /// as IME interactions. This handler will be active for the upcoming frame until the following frame is
    /// rendered.
    ///
    /// This method should only be called as part of the paint phase of element drawing.
    ///
    /// [element_input_handler]: crate::ElementInputHandler
    pub fn handle_input(
        &mut self,
        focus_handle: &FocusHandle,
        input_handler: impl InputHandler,
        cx: &App,
    ) {
        self.invalidator.debug_assert_paint();

        if focus_handle.is_focused(self) {
            let cx = self.to_async(cx);
            self.next_frame.input_handlers.push(Some(
                PlatformInputHandler::new(cx, Box::new(input_handler)).with_focus(focus_handle.id),
            ));
        }
    }

    /// Notifies native text services that the focused component's text changed.
    ///
    /// Text components should call this after application-driven edits, in addition
    /// to notifying GPUI to redraw. Unfocused or unregistered components are ignored.
    pub fn notify_text_input_changed(&self, focus_handle: &FocusHandle) {
        if self.focused_text_input == Some(focus_handle.id) && focus_handle.is_focused(self) {
            self.platform_window
                .text_input_state_changed(TextInputStateChange::ContentChanged);
        }
    }

    /// Notifies native text services that the focused component's selection changed.
    ///
    /// Text components should call this after application-driven selection changes,
    /// in addition to notifying GPUI to redraw.
    pub fn notify_text_selection_changed(&self, focus_handle: &FocusHandle) {
        if self.focused_text_input == Some(focus_handle.id) && focus_handle.is_focused(self) {
            self.platform_window
                .text_input_state_changed(TextInputStateChange::SelectionChanged);
        }
    }

    /// Forwards the focused input handler's [`TextInputConfiguration`] to the
    /// platform window when it differs from the last forwarded value. With no
    /// input handler the default configuration applies, so a field's
    /// preferences don't outlive its focus.
    fn apply_text_input_configuration(&mut self, cx: &mut App) {
        let configuration = match self.take_input_handler() {
            Some(mut input_handler) => {
                let configuration = input_handler.text_input_configuration(self, cx);
                self.put_input_handler(input_handler);
                configuration
            }
            None => TextInputConfiguration::default(),
        };
        if self.last_text_input_configuration.as_ref() != Some(&configuration) {
            self.platform_window
                .set_text_input_configuration(configuration.clone());
            self.last_text_input_configuration = Some(configuration);
        }
    }

    /// Register a mouse event listener on the window for the next frame. The type of event
    /// is determined by the first parameter of the given listener. When the next frame is rendered
    /// the listener will be cleared.
    ///
    /// This method should only be called as part of the paint phase of element drawing.
    pub fn on_mouse_event<Event: MouseEvent>(
        &mut self,
        listener: impl FnMut(&Event, DispatchPhase, &mut Window, &mut App) + 'static,
    ) {
        self.push_mouse_listener(Hears::of(TypeId::of::<Event>()), listener);
    }

    /// [`Self::on_mouse_event`] for a move listener that acts only when what lies under the
    /// pointer changed, or while something is pressed or dragged: any other move passes it by.
    /// Never for one that reads the position of a free pointer.
    pub fn on_hover_change(
        &mut self,
        listener: impl FnMut(&MouseMoveEvent, DispatchPhase, &mut Window, &mut App) + 'static,
    ) {
        self.push_mouse_listener(Hears::HOVER, listener);
    }

    /// [`Self::on_mouse_event`] for a listener that acts only on moves over a hitbox given to
    /// [`Self::follow_hitbox`].
    pub(crate) fn on_move_over(
        &mut self,
        listener: impl FnMut(&MouseMoveEvent, DispatchPhase, &mut Window, &mut App) + 'static,
    ) {
        self.push_mouse_listener(Hears::OVER, listener);
    }

    fn push_mouse_listener<Event: MouseEvent>(
        &mut self,
        hears: Hears,
        mut listener: impl FnMut(&Event, DispatchPhase, &mut Window, &mut App) + 'static,
    ) {
        self.invalidator.debug_assert_paint();

        if self.input_muted {
            // A listener that never runs keeps the indices cached paint ranges replay.
            self.next_frame.mouse_hears.push(Hears::NOTHING);
            self.next_frame
                .mouse_listeners
                .push(Some(Box::new(|_: &dyn Any, _, _: &mut Window, _: &mut App| {})));
            return;
        }
        self.next_frame.mouse_hears.push(hears);
        self.next_frame.mouse_listeners.push(Some(Box::new(
            move |event: &dyn Any, phase: DispatchPhase, window: &mut Window, cx: &mut App| {
                if let Some(event) = event.downcast_ref() {
                    listener(event, phase, window, cx)
                }
            },
        )));
    }

    /// Draws `f` without input when `muted`: what it lays out still shows, but takes no pointer
    /// events, which pass to whatever lies beneath (CSS `pointer-events: none`).
    pub fn with_input_muted<R>(&mut self, muted: bool, f: impl FnOnce(&mut Self) -> R) -> R {
        if !muted || self.input_muted {
            return f(self);
        }
        self.input_muted = true;
        let result = f(self);
        self.input_muted = false;
        result
    }

    /// Register a key event listener on this node for the next frame. The type of event
    /// is determined by the first parameter of the given listener. When the next frame is rendered
    /// the listener will be cleared.
    ///
    /// This is a fairly low-level method, so prefer using event handlers on elements unless you have
    /// a specific need to register a listener yourself.
    ///
    /// This method should only be called as part of the paint phase of element drawing.
    pub fn on_key_event<Event: KeyEvent>(
        &mut self,
        listener: impl Fn(&Event, DispatchPhase, &mut Window, &mut App) + 'static,
    ) {
        self.invalidator.debug_assert_paint();

        self.next_frame.dispatch_tree.on_key_event(Rc::new(
            move |event: &dyn Any, phase, window: &mut Window, cx: &mut App| {
                if let Some(event) = event.downcast_ref::<Event>() {
                    listener(event, phase, window, cx)
                }
            },
        ));
    }

    /// Register a modifiers changed event listener on the window for the next frame.
    ///
    /// This is a fairly low-level method, so prefer using event handlers on elements unless you have
    /// a specific need to register a global listener.
    ///
    /// This method should only be called as part of the paint phase of element drawing.
    pub fn on_modifiers_changed(
        &mut self,
        listener: impl Fn(&ModifiersChangedEvent, &mut Window, &mut App) + 'static,
    ) {
        self.invalidator.debug_assert_paint();

        self.next_frame.dispatch_tree.on_modifiers_changed(Rc::new(
            move |event: &ModifiersChangedEvent, window: &mut Window, cx: &mut App| {
                listener(event, window, cx)
            },
        ));
    }

    /// Register a listener to be called when the given focus handle or one of its descendants receives focus.
    /// This does not fire if the given focus handle - or one of its descendants - was previously focused.
    /// Returns a subscription and persists until the subscription is dropped.
    pub fn on_focus_in(
        &mut self,
        handle: &FocusHandle,
        cx: &mut App,
        mut listener: impl FnMut(&mut Window, &mut App) + 'static,
    ) -> Subscription {
        let focus_id = handle.id;
        let (subscription, activate) =
            self.new_focus_listener(Box::new(move |event, window, cx| {
                if event.is_focus_in(focus_id) {
                    listener(window, cx);
                }
                true
            }));
        cx.defer(move |_| activate());
        subscription
    }

    /// Register a listener to be called when the given focus handle or one of its descendants loses focus.
    /// Returns a subscription and persists until the subscription is dropped.
    pub fn on_focus_out(
        &mut self,
        handle: &FocusHandle,
        cx: &mut App,
        mut listener: impl FnMut(FocusOutEvent, &mut Window, &mut App) + 'static,
    ) -> Subscription {
        let focus_id = handle.id;
        let (subscription, activate) =
            self.new_focus_listener(Box::new(move |event, window, cx| {
                if let Some(blurred_id) = event.previous_focus_path.last().copied()
                    && event.is_focus_out(focus_id)
                {
                    let event = FocusOutEvent {
                        blurred: WeakFocusHandle {
                            id: blurred_id,
                            handles: Arc::downgrade(&cx.focus_handles),
                        },
                    };
                    listener(event, window, cx)
                }
                true
            }));
        cx.defer(move |_| activate());
        subscription
    }

    fn reset_cursor_style(&self, cx: &mut App) {
        // Set the cursor only if we're the active window.
        if self.is_window_hovered() {
            // A drag can start before the next paint records its cursor in the frame.
            let style = cx
                .active_drag_cursor_style()
                .or_else(|| self.rendered_frame.cursor_style(self))
                .unwrap_or(CursorStyle::Arrow);
            cx.platform.set_cursor_style(style);
        }
    }

    /// Dispatch a given keystroke as though the user had typed it.
    /// You can create a keystroke with Keystroke::parse("").
    pub fn dispatch_keystroke(&mut self, keystroke: Keystroke, cx: &mut App) -> bool {
        let keystroke = keystroke.with_simulated_ime();
        let result = self.dispatch_event(
            PlatformInput::KeyDown(KeyDownEvent {
                keystroke: keystroke.clone(),
                is_held: false,
                prefer_character_input: false,
            }),
            cx,
        );
        if !result.propagate {
            return true;
        }

        if let Some(input) = keystroke.key_char
            && let Some(mut input_handler) = self.take_input_handler()
        {
            input_handler.dispatch_input(&input, self, cx);
            self.put_input_handler(input_handler);
            return true;
        }

        false
    }

    /// Return a key binding string for an action, to display in the UI. Uses the highest precedence
    /// binding for the action (last binding added to the keymap).
    pub fn keystroke_text_for(&self, action: &dyn Action, cx: &App) -> String {
        self.highest_precedence_binding_for_action(action)
            .map(|binding| {
                binding
                    .keystrokes()
                    .iter()
                    .map(|keystroke| keystroke.display(cx.platform_info().os).to_string())
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .unwrap_or_else(|| action.name().to_string())
    }

    /// Dispatch a mouse, keyboard, or touch event on the window.
    #[profiling::function]
    /// Drops every input event while locked: pointer, touch, keys and scrolls alike. The
    /// pointer leaves, so no hover holds while the window moves under it; deferred, as its move
    /// handlers may update whatever is calling this.
    pub fn lock_input(&mut self, locked: bool, cx: &mut App) {
        if locked && !self.input_locked {
            self.defer(cx, |window, cx| {
                let away = MouseMoveEvent { position: point(px(-1.), px(-1.)), pressed_button: None, modifiers: Modifiers::default() };
                window.dispatch_input(PlatformInput::MouseMove(away), cx);
            });
        }
        self.input_locked = locked;
    }

    /// Whether [`Self::lock_input`] holds the window.
    pub fn input_locked(&self) -> bool {
        self.input_locked
    }

    pub fn dispatch_event(&mut self, event: PlatformInput, cx: &mut App) -> DispatchEventResult {
        let zoom = ui_zoom();
        let event = if zoom == 1. { event } else { event.unzoomed(zoom) };
        if self.quiet.is_some() {
            self.hear_pointer(cx);
        }
        if self.input_locked {
            return DispatchEventResult { propagate: false, default_prevented: true };
        }
        // Input wakes held animations onto the shared clock.
        if crate::elements::animations_asleep() {
            self.refresh();
        }
        crate::elements::note_input();
        // A pointer that has left the window is nowhere over it: follow the exit with a move off
        // the window, so hover styles clear (and return) through the same path as any move. A
        // drag keeps tracking it, and macOS's edge resize zones report exits from inside.
        if let PlatformInput::MouseExited(exit) = &event {
            let (p, size) = (exit.position, self.viewport_size);
            let left = p.x <= px(0.) || p.y <= px(0.) || p.x >= size.width || p.y >= size.height;
            if left && exit.pressed_button.is_none() {
                let away = MouseMoveEvent { position: point(px(-1.), px(-1.)), pressed_button: None, modifiers: exit.modifiers };
                let result = self.dispatch_input(event, cx);
                self.dispatch_input(PlatformInput::MouseMove(away), cx);
                return result;
            }
        }
        // The platform types a key's text through the field it was given, and it has none.
        let typed = match &event {
            PlatformInput::KeyDown(e) if self.own_keyboard && e.keystroke.modifiers.is_subset_of(&Modifiers::shift()) => e.keystroke.key_char.clone(),
            _ => None,
        };
        let mut result = self.dispatch_input(event, cx);
        if result.propagate
            && let Some(text) = typed
            && let Some(mut input_handler) = self.own_input_handler.take()
        {
            input_handler.dispatch_input(&text, self, cx);
            self.put_input_handler(input_handler);
            result.propagate = false;
        }
        result
    }

    fn dispatch_input(&mut self, event: PlatformInput, cx: &mut App) -> DispatchEventResult {
        #[cfg(feature = "profiler")]
        self.window_profiler.begin_input(event.kind_name());
        let update_count_before = self.invalidator.update_count();
        self.hover_settled &= matches!(event, PlatformInput::MouseMove(_));
        // Track input modality for focus-visible styling and hover suppression.
        // Hover is suppressed during keyboard modality so that keyboard navigation
        // doesn't show hover highlights on the item under the mouse cursor.
        let old_modality = self.last_input_modality;
        self.last_input_modality = match &event {
            PlatformInput::KeyDown(_) => InputModality::Keyboard,
            PlatformInput::MouseMove(_) | PlatformInput::MouseDown(_) => InputModality::Mouse,
            PlatformInput::Touch(_) => InputModality::Touch,
            _ => self.last_input_modality,
        };
        if self.last_input_modality != old_modality {
            self.fact_changed(Facts::MODALITY);
        }

        // Handlers may set this to false by calling `stop_propagation`.
        cx.propagate_event = true;
        // Handlers may set this to true by calling `prevent_default`.
        self.default_prevented = false;

        let event = match event {
            // Track the mouse position with our own state, since accessing the platform
            // API for the mouse position can only occur on the main thread.
            PlatformInput::MouseMove(mouse_move) => {
                if mouse_move.position != self.mouse_position {
                    self.scrolled_under_pointer = None;
                }
                self.mouse_position = mouse_move.position;
                self.modifiers = mouse_move.modifiers;
                PlatformInput::MouseMove(mouse_move)
            }
            PlatformInput::MouseDown(mouse_down) => {
                self.mouse_position = mouse_down.position;
                self.modifiers = mouse_down.modifiers;
                PlatformInput::MouseDown(mouse_down)
            }
            PlatformInput::MouseUp(mouse_up) => {
                self.mouse_position = mouse_up.position;
                self.modifiers = mouse_up.modifiers;
                PlatformInput::MouseUp(mouse_up)
            }
            PlatformInput::MousePressure(mouse_pressure) => {
                PlatformInput::MousePressure(mouse_pressure)
            }
            PlatformInput::MouseExited(mouse_exited) => {
                self.modifiers = mouse_exited.modifiers;
                PlatformInput::MouseExited(mouse_exited)
            }
            PlatformInput::ModifiersChanged(modifiers_changed) => {
                self.modifiers = modifiers_changed.modifiers;
                self.capslock = modifiers_changed.capslock;
                PlatformInput::ModifiersChanged(modifiers_changed)
            }
            PlatformInput::Scroll(scroll_wheel) => {
                if scroll_wheel.position == self.mouse_position {
                    self.scrolled_under_pointer = Some(Instant::now());
                }
                self.mouse_position = scroll_wheel.position;
                self.modifiers = scroll_wheel.modifiers;
                PlatformInput::Scroll(self.scroll_gesture.filter(scroll_wheel, Instant::now()))
            }
            PlatformInput::Pinch(pinch) => {
                self.mouse_position = pinch.position;
                self.modifiers = pinch.modifiers;
                PlatformInput::Pinch(pinch)
            }
            // Translate dragging and dropping of external files from the operating system
            // to internal drag and drop events.
            PlatformInput::FileDrop(file_drop) => match file_drop {
                FileDropEvent::Entered { position, paths } => {
                    self.mouse_position = position;
                    let source_window = self.handle.window_id();
                    if !cx.restore_platform_drag(source_window) && cx.active_drag.is_none() {
                        cx.active_drag = Some(AnyDrag {
                            value: Arc::new(paths.clone()),
                            view: cx.new(|_| paths).into(),
                            cursor_offset: position,
                            cursor_style: None,
                            external_payload_source: None,
                        });
                    }
                    PlatformInput::MouseMove(MouseMoveEvent {
                        position,
                        pressed_button: Some(MouseButton::Left),
                        modifiers: Modifiers::default(),
                    })
                }
                FileDropEvent::Pending { position } => {
                    self.mouse_position = position;
                    PlatformInput::MouseMove(MouseMoveEvent {
                        position,
                        pressed_button: Some(MouseButton::Left),
                        modifiers: Modifiers::default(),
                    })
                }
                FileDropEvent::Submit { position } => {
                    cx.activate(true);
                    // The app the files came from keeps the keyboard otherwise, and Enter
                    // opens them there. Activating the app alone does nothing off macOS.
                    self.activate_window();
                    self.mouse_position = position;
                    PlatformInput::MouseUp(MouseUpEvent {
                        button: MouseButton::Left,
                        position,
                        modifiers: Modifiers::default(),
                        click_count: 1,
                    })
                }
                FileDropEvent::Exited => {
                    if !cx.hand_restored_drag_to_platform(self.handle.window_id()) {
                        cx.active_drag.take();
                    }
                    self.refresh();
                    PlatformInput::FileDrop(FileDropEvent::Exited)
                }
                FileDropEvent::Ended => {
                    cx.end_platform_drag(self.handle.window_id());
                    self.refresh();
                    PlatformInput::FileDrop(FileDropEvent::Ended)
                }
            },
            PlatformInput::Touch(touch) => PlatformInput::Touch(touch),
            PlatformInput::LongPress(long_press) => {
                self.mouse_position = if long_press.phase == crate::TouchPhase::Started {
                    long_press.start_position
                } else {
                    long_press.position
                };
                if long_press.phase == crate::TouchPhase::Started {
                    self.long_press_capture = None;
                }
                PlatformInput::LongPress(long_press)
            }
            PlatformInput::TouchDrag(touch_drag) => {
                self.mouse_position = touch_drag.start_position;
                PlatformInput::TouchDrag(touch_drag)
            }
            PlatformInput::BackGesture(back) => {
                self.mouse_position = back.start_position;
                PlatformInput::BackGesture(back)
            }
            PlatformInput::KeyDown(_) | PlatformInput::KeyUp(_) => event,
        };

        if let Some(any_mouse_event) = event.mouse_event() {
            self.dispatch_mouse_event(any_mouse_event, cx);
        } else if let Some(any_key_event) = event.keyboard_event() {
            self.dispatch_key_event(any_key_event, cx);
        } else if let Some(touch_event) = event.touch_event() {
            self.dispatch_touch_event(touch_event, cx);
        }
        if let PlatformInput::LongPress(long_press) = &event {
            match long_press.phase {
                crate::TouchPhase::Started if !self.default_prevented => {
                    self.long_press_capture = None;
                }
                crate::TouchPhase::Ended | crate::TouchPhase::Cancelled => {
                    self.long_press_capture = None;
                }
                crate::TouchPhase::Started | crate::TouchPhase::Moved => {}
            }
        }

        // Must run after the move is dispatched: the platform owns the gesture afterwards, so this
        // is the last chance for drag listeners to see the pointer leave and reset their state.
        self.promote_external_drag_to_platform(&event, cx);

        let caused_invalidation = self.invalidator.update_count() > update_count_before;
        if caused_invalidation {
            self.input_rate_tracker.borrow_mut().record_input();
        }
        #[cfg(feature = "profiler")]
        self.window_profiler.end_input(caused_invalidation);

        DispatchEventResult {
            propagate: cx.propagate_event,
            default_prevented: self.default_prevented,
        }
    }

    fn promote_external_drag_to_platform(&mut self, event: &PlatformInput, cx: &mut App) {
        let PlatformInput::MouseMove(mouse_move) = event else {
            return;
        };
        if mouse_move.pressed_button != Some(MouseButton::Left) {
            return;
        }
        if Bounds::new(Point::default(), self.viewport_size).contains(&mouse_move.position) {
            return;
        }
        if !self.platform_window.can_start_external_drag() {
            return;
        }
        let Some(payload_source) = cx
            .active_drag
            .as_mut()
            .and_then(|drag| drag.external_payload_source.take())
        else {
            return;
        };
        let Some(payload) = payload_source(self, cx) else {
            return;
        };
        if self.platform_window.start_external_drag(&payload)
            && cx.hand_active_drag_to_platform(self.handle.window_id())
        {
            self.refresh();
        }
    }

    /// A scroll listener moved its content: the scroller's `bounds`. A touch catches a fling
    /// only over what it still moves, and a fling that moves nothing ends.
    pub fn report_scroll_moved(&mut self, bounds: Bounds<Pixels>) {
        self.touch_scroll_moved = Some(bounds);
    }

    /// Whether a finger is down that has not moved: it may still turn out to tap.
    pub fn touch_may_tap(&self) -> bool {
        self.touch_gestures.pending_long_press().is_some()
    }

    /// Whether recognized touch pans may use the platform's predicted touch
    /// positions ([`TouchEvent::predicted_position`]) to compensate for input
    /// latency. Defaults to true.
    pub fn touch_prediction_enabled(&self) -> bool {
        self.touch_prediction_enabled
    }

    /// Sets whether recognized touch pans may use the platform's predicted
    /// touch positions. Disabling drops [`TouchEvent::predicted_position`]
    /// before gesture recognition, so pans track only raw touch positions.
    pub fn set_touch_prediction_enabled(&mut self, enabled: bool) {
        self.touch_prediction_enabled = enabled;
    }

    /// Runs the portable gesture recognizer over a raw touch event and
    /// dispatches whatever it resolves (scroll steps, synthesized taps)
    /// through the ordinary mouse-event path.
    fn dispatch_touch_event(&mut self, event: &TouchEvent, cx: &mut App) {
        let mut event = event.clone();
        if !self.touch_prediction_enabled {
            event.predicted_position = None;
        }
        if let Some(raw) = self.raw_touch.clone().filter(|_| event.phase == crate::TouchPhase::Started || self.raw_touches.contains(&event.id)) {
            let taken = raw(&event, self, cx);
            match event.phase {
                crate::TouchPhase::Started if !taken => {}
                crate::TouchPhase::Started => return self.raw_touches.push(event.id),
                crate::TouchPhase::Moved => return,
                _ => return self.raw_touches.retain(|id| *id != event.id),
            }
        } else if self.raw_touches.contains(&event.id) {
            // Whoever took it has gone.
            if matches!(event.phase, crate::TouchPhase::Ended | crate::TouchPhase::Cancelled) {
                self.raw_touches.retain(|id| *id != event.id);
            }
            return;
        }
        let recognized_gestures = self.touch_gestures.handle_event(&event);
        if event.phase == crate::TouchPhase::Started
            && let Some(touch_drag) = self.touch_gestures.offer_touch_drag(event.id)
        {
            self.dispatch_recognized_touch_gesture(touch_drag, cx);
        }
        if event.phase == crate::TouchPhase::Started
            && self.touch_gestures.pending_long_press().is_some()
        {
            self.long_press_capture = None;
        }
        let mut tapped = false;
        for gesture in recognized_gestures {
            tapped |= matches!(gesture, RecognizedTouchGesture::Tap { .. });
            self.dispatch_recognized_touch_gesture(gesture, cx);
        }
        if event.phase == crate::TouchPhase::Started {
            self.schedule_long_press_timer(cx);
        } else if self.touch_gestures.pending_long_press().is_none() {
            self.long_press_timer.take();
        }
        // The platform's touch-release handler may inspect the input handler
        // as soon as this dispatch returns (the web platform decides virtual
        // keyboard visibility there, inside the user gesture). Input handlers
        // are registered during draw, so draw now to make them reflect any
        // focus change the tap just caused.
        if tapped && self.invalidator.is_dirty() {
            self.draw(cx).clear(cx);
        }
        if self.touch_gestures.has_momentum() {
            self.schedule_touch_momentum_tick();
        }
    }

    fn dispatch_recognized_touch_gesture(&mut self, gesture: RecognizedTouchGesture, cx: &mut App) {
        match gesture {
            RecognizedTouchGesture::Scroll(scroll_wheel) => {
                // Through the gesture filter like any scroll: a pan's Started frees the latch.
                let scroll_wheel = self.scroll_gesture.filter(scroll_wheel, Instant::now());
                self.mouse_position = scroll_wheel.position;
                cx.propagate_event = true;
                let moves = !scroll_wheel.delta.pixel_delta(px(1.)).is_zero();
                self.touch_scroll_moved = None;
                self.dispatch_mouse_event(&scroll_wheel, cx);
                // A finger that scrolls points at nothing: what glides under it is not hovered.
                self.mouse_position = point(px(-1.), px(-1.));
                if moves {
                    self.touch_gestures.scrolled(self.touch_scroll_moved.take());
                }
            }
            RecognizedTouchGesture::Tap { down, up } => {
                self.mouse_position = up.position;
                cx.propagate_event = true;
                self.dispatch_mouse_event(&down, cx);
                cx.propagate_event = true;
                self.dispatch_mouse_event(&up, cx);
            }
            RecognizedTouchGesture::TouchDrag(touch_drag) => {
                self.mouse_position = touch_drag.start_position;
                cx.propagate_event = true;
                self.default_prevented = false;
                let started = touch_drag.phase == crate::TouchPhase::Started;
                self.dispatch_mouse_event(&touch_drag, cx);
                if started {
                    self.touch_gestures
                        .resolve_touch_drag(self.default_prevented);
                }
            }
            RecognizedTouchGesture::LongPress(long_press) => {
                self.mouse_position = if long_press.phase == crate::TouchPhase::Started {
                    long_press.start_position
                } else {
                    long_press.position
                };
                cx.propagate_event = true;
                self.default_prevented = false;
                let started = long_press.phase == crate::TouchPhase::Started;
                let ended = matches!(
                    long_press.phase,
                    crate::TouchPhase::Ended | crate::TouchPhase::Cancelled
                );
                if started {
                    self.long_press_menus = true;
                    self.dispatch_mouse_event(&long_press, cx);
                    self.long_press_menus = false;
                }
                if !started || !self.default_prevented {
                    cx.propagate_event = true;
                    self.dispatch_mouse_event(&long_press, cx);
                }
                if started {
                    let claimed = self.default_prevented;
                    self.touch_gestures.resolve_long_press(claimed);
                    if claimed {
                        self.haptic(crate::Haptic::Press);
                    } else {
                        self.long_press_capture = None;
                    }
                }
                if self.touch_lift {
                    self.carry_touch_lift(&long_press, cx);
                }
                if ended {
                    self.long_press_capture = None;
                }
            }
        }
    }

    fn carry_touch_lift(&mut self, long_press: &crate::LongPressEvent, cx: &mut App) {
        if !cx.has_active_drag() {
            self.touch_lift = false;
            return;
        }
        self.mouse_position = long_press.position;
        cx.propagate_event = true;
        self.default_prevented = false;
        match long_press.phase {
            crate::TouchPhase::Started => {}
            crate::TouchPhase::Moved => self.dispatch_mouse_event(
                &MouseMoveEvent {
                    position: long_press.position,
                    pressed_button: Some(MouseButton::Left),
                    modifiers: Modifiers::default(),
                },
                cx,
            ),
            crate::TouchPhase::Ended => {
                self.touch_lift = false;
                self.dispatch_mouse_event(
                    &MouseUpEvent {
                        button: MouseButton::Left,
                        position: long_press.position,
                        modifiers: Modifiers::default(),
                        click_count: 1,
                    },
                    cx,
                );
            }
            crate::TouchPhase::Cancelled => {
                self.touch_lift = false;
                cx.active_drag = None;
                self.refresh();
            }
        }
    }

    fn schedule_long_press_timer(&mut self, cx: &mut App) {
        self.long_press_timer.take();
        let Some((touch_id, duration)) = self.touch_gestures.pending_long_press() else {
            return;
        };
        self.long_press_timer = Some(self.spawn(cx, async move |cx| {
            cx.background_executor.timer(duration).await;
            cx.update(move |window, cx| {
                window.long_press_timer.take();
                if let Some(gesture) = window.touch_gestures.offer_long_press(touch_id) {
                    window.dispatch_recognized_touch_gesture(gesture, cx);
                }
            })
            .with_context(|| {
                format!(
                    "handling long-press timer for window {:?}",
                    cx.window_handle().window_id()
                )
            })
            .log_err();
        }));
    }

    fn schedule_touch_momentum_tick(&mut self) {
        self.on_next_frame(|window, cx| {
            // By the refresh, not the clock: frames start unevenly but show evenly.
            let now = window.frame_vsync.unwrap_or_else(Instant::now);
            if let Some(gesture) = window.touch_gestures.tick_momentum(now) {
                window.dispatch_recognized_touch_gesture(gesture, cx);
            }
            if let Some(end) = window.touch_gestures.end_stalled_momentum() {
                window.dispatch_recognized_touch_gesture(end, cx);
            }
            if window.touch_gestures.has_momentum() {
                window.schedule_touch_momentum_tick();
            }
        });
    }

    /// Whether the scroller keyed `key` takes the scroll gesture under way. The first one under
    /// the pointer that `can_move` along the gesture's axis takes it, and keeps it until the
    /// gesture ends: its ancestors get nothing, even once it reaches an edge.
    pub fn latch_scroll(&mut self, key: usize, can_move: bool) -> bool {
        let g = &mut self.scroll_gesture;
        match g.latched {
            Some((k, _)) => k == key,
            None if can_move => {
                g.latched = Some((key, false));
                g.cross = None;
                true
            }
            None => false,
        }
    }

    /// Whether the gesture under way latched `key` through [`Window::offer_cross_scroll`].
    pub fn scroll_latched_across(&self, key: usize) -> bool {
        self.scroll_gesture.latched == Some((key, true))
    }

    /// A one-axis scroller under a wheel turned along the other axis: it takes the gesture, moving
    /// along its own axis, only when no scroller along the wheel's axis does. The innermost offer
    /// stands.
    pub fn offer_cross_scroll(&mut self, key: usize, scroll: impl FnOnce(&mut Window, &mut App) + 'static) {
        let g = &mut self.scroll_gesture;
        if g.latched.is_none() && g.cross.is_none() {
            g.cross = Some(Box::new(move |window, cx| {
                window.scroll_gesture.latched = Some((key, true));
                scroll(window, cx);
            }));
        }
    }

    fn dispatch_mouse_event(&mut self, event: &dyn Any, cx: &mut App) {
        let hit_test = self.rendered_frame.hit_test(self.mouse_position());
        // Hover listeners heard a move over these very hitboxes since the frame was drawn.
        let same = self.hover_settled && self.mouse_hit_test == hit_test;
        self.mouse_hit_test = hit_test;
        self.hover_settled = false;
        if event.is::<crate::MouseDownEvent>() {
            self.press_held = true;
        } else if event.is::<MouseUpEvent>() {
            self.press_held = false;
        }
        let free_move = event
            .downcast_ref::<MouseMoveEvent>()
            .is_some_and(|e| e.pressed_button.is_none())
            && !self.press_held
            && self.captured_hitbox.is_none()
            && self.tooltip_bounds.is_none()
            && !cx.has_active_drag();
        let settled = same && free_move;

        #[cfg(any(feature = "inspector", debug_assertions))]
        if self.is_inspector_picking(cx) {
            self.reset_cursor_style(cx);
            self.handle_inspector_mouse_event(event, cx);
            // When inspector is picking, all other mouse handling is skipped.
            return;
        }

        let mut mouse_listeners = mem::take(&mut self.rendered_frame.mouse_listeners);
        let mouse_hears = mem::take(&mut self.rendered_frame.mouse_hears);
        let kind = Hears::of((*event).type_id());

        // Capture phase, events bubble from back to front. Handlers for this phase are used for
        // special purposes, such as detecting events outside of a given Bounds.
        for (at, hears) in mouse_hears.iter().enumerate() {
            if !hears.hears(kind, settled) {
                continue;
            }
            let listener = mouse_listeners[at].as_mut().unwrap();
            listener(event, DispatchPhase::Capture, self, cx);
            if !cx.propagate_event {
                break;
            }
        }

        // Bubble phase, where most normal handlers do their work.
        if cx.propagate_event {
            for (at, hears) in mouse_hears.iter().enumerate().rev() {
                if !hears.hears(kind, settled) {
                    continue;
                }
                let listener = mouse_listeners[at].as_mut().unwrap();
                listener(event, DispatchPhase::Bubble, self, cx);
                if !cx.propagate_event {
                    break;
                }
            }
        }

        self.rendered_frame.mouse_listeners = mouse_listeners;
        self.rendered_frame.mouse_hears = mouse_hears;
        // Stopped short, some of them never heard this one.
        self.hover_settled = free_move && cx.propagate_event && !cx.has_active_drag();
        self.idle_moves = if settled && self.hover_settled { self.idle_moves + 1 } else { 0 };
        // A few in a row: one passing through on its way elsewhere is not worth asking for.
        if self.idle_moves == 8 {
            self.idle_moves = 0;
            if !self.quiet_refused && !self.invalidator.is_dirty() {
                self.quiet_pointer(cx);
            }
        }

        // A wheel turned over a one-axis scroller no scroller along that axis took moves it
        // along its own.
        if let Some(cross) = self.scroll_gesture.cross.take()
            && self.scroll_gesture.latched.is_none()
        {
            cross(self, cx);
        }

        if cx.has_active_drag() {
            if event.is::<MouseMoveEvent>() {
                // If this was a mouse move event, redraw the window so that the
                // active drag can follow the mouse cursor.
                self.refresh();
            } else if event.is::<MouseUpEvent>() {
                // If this was a mouse up event, cancel the active drag and redraw
                // the window.
                cx.active_drag = None;
                self.refresh();
            }
        }

        // Auto-release pointer capture on mouse up
        if event.is::<MouseUpEvent>() && self.captured_hitbox.is_some() {
            self.captured_hitbox = None;
        }

        // Runs after the listeners so that a drag they start takes effect in this event. Resolving
        // the cursor any earlier would briefly select whatever is under the pointer instead.
        self.reset_cursor_style(cx);
    }

    // If modifiers are not excessive (e.g. AltGr), and the input handler is accepting text input,
    // we prefer the text input over bindings.
    fn input_preference(&mut self, event: &dyn Any, cx: &mut App) -> InputPreference {
        let prefer_character_input = event
            .downcast_ref::<KeyDownEvent>()
            .is_some_and(|key_down_event| key_down_event.prefer_character_input);
        if !prefer_character_input {
            return InputPreference::KeyBindings;
        }
        let Some(mut input_handler) = self.take_input_handler() else {
            return InputPreference::KeyBindings;
        };
        let accepts_text_input = input_handler.accepts_text_input(self, cx);
        self.put_input_handler(input_handler);
        if accepts_text_input {
            InputPreference::CharacterInput
        } else {
            InputPreference::KeyBindings
        }
    }

    fn dispatch_key_event(&mut self, event: &dyn Any, cx: &mut App) {
        if self.invalidator.is_dirty() {
            self.draw(cx).clear(cx);
        }

        let node_id = self.focus_node_id_in_rendered_frame(self.focus);
        let dispatch_path = self.rendered_frame.dispatch_tree.dispatch_path(node_id);

        let mut keystroke: Option<Keystroke> = None;

        if let Some(event) = event.downcast_ref::<ModifiersChangedEvent>() {
            if event.modifiers.number_of_modifiers() == 0
                && self.pending_modifier.modifiers.number_of_modifiers() == 1
                && !self.pending_modifier.saw_other_input
            {
                let key = match self.pending_modifier.modifiers {
                    modifiers if modifiers.shift => Some("shift"),
                    modifiers if modifiers.control => Some("control"),
                    modifiers if modifiers.alt => Some("alt"),
                    modifiers if modifiers.platform => Some("platform"),
                    modifiers if modifiers.function => Some("function"),
                    _ => None,
                };
                if let Some(key) = key {
                    keystroke = Some(Keystroke {
                        key: key.to_string(),
                        key_char: None,
                        modifiers: Modifiers::default(),
                    });
                }
            }

            if self.pending_modifier.modifiers.number_of_modifiers() == 0
                && event.modifiers.number_of_modifiers() == 1
            {
                self.pending_modifier.saw_other_input = false
            } else if event.modifiers.number_of_modifiers() > 1 {
                self.pending_modifier.saw_other_input = true
            }
            self.pending_modifier.modifiers = event.modifiers
        } else if let Some(key_down_event) = event.downcast_ref::<KeyDownEvent>() {
            self.pending_modifier.saw_other_input = true;
            keystroke = Some(key_down_event.keystroke.clone());
            if key_down_event.keystroke.key_char.is_some()
                && matches!(
                    cx.cursor_hide_mode,
                    CursorHideMode::OnTyping | CursorHideMode::OnTypingAndAction
                )
            {
                cx.platform.hide_cursor_until_mouse_moves();
            }
        }

        let Some(keystroke) = keystroke else {
            self.finish_dispatch_key_event(
                event,
                None,
                InputPreference::KeyBindings,
                dispatch_path,
                self.context_stack(),
                cx,
            );
            return;
        };

        let input_preference = self.input_preference(event, cx);

        cx.propagate_event = true;
        self.dispatch_keystroke_interceptors(
            &keystroke,
            input_preference,
            self.context_stack(),
            cx,
        );
        // An interceptor that stops the keystroke keeps it from every key listener too.
        if !cx.propagate_event {
            return;
        }

        let mut currently_pending = self.pending_input.take().unwrap_or_default();
        if currently_pending.focus.is_some() && currently_pending.focus != self.focus {
            currently_pending = PendingInput::default();
        }

        let match_result = self.rendered_frame.dispatch_tree.dispatch_key(
            currently_pending.keystrokes,
            keystroke.clone(),
            &dispatch_path,
        );

        if !match_result.to_replay.is_empty() {
            self.replay_pending_input(match_result.to_replay, cx);
            cx.propagate_event = true;
        }

        if !match_result.pending.is_empty() {
            let previous_timeout = currently_pending.timeout.take();
            currently_pending.keystrokes = match_result.pending;
            currently_pending.focus = self.focus;

            let text_input_requires_timeout = event
                .downcast_ref::<KeyDownEvent>()
                .filter(|key_down| key_down.keystroke.key_char.is_some())
                .and_then(|_| self.take_input_handler())
                .map_or(false, |mut input_handler| {
                    let accepts = input_handler.accepts_text_input(self, cx);
                    self.put_input_handler(input_handler);
                    accepts
                });

            let standalone_modifier = matches!(currently_pending.keystrokes.as_slice(), [keystroke] if keystroke.is_modifier_key());
            let needs_timeout = previous_timeout.is_some()
                || match_result.pending_has_binding
                || text_input_requires_timeout
                || standalone_modifier;
            currently_pending.timeout = if needs_timeout {
                match previous_timeout {
                    Some(mut timeout) if timeout.is_paused() => {
                        timeout.reset_duration(PENDING_INPUT_TIMEOUT);
                        Some(timeout)
                    }
                    previous_timeout => {
                        drop(previous_timeout);
                        Some(self.new_pending_input_timeout(PENDING_INPUT_TIMEOUT, cx))
                    }
                }
            } else {
                None
            };
            self.pending_input = Some(currently_pending);
            self.pending_input_changed(cx);
            cx.propagate_event = false;
            return;
        }

        // Interceptors or replayed actions may have changed whether the input handler accepts text.
        let input_preference = self.input_preference(event, cx);
        if input_preference == InputPreference::KeyBindings {
            for binding in match_result.bindings {
                self.dispatch_action_on_node(node_id, binding.action.as_ref(), cx);
                if !cx.propagate_event {
                    self.dispatch_keystroke_observers(
                        &keystroke,
                        input_preference,
                        Some(binding.action.as_ref()),
                        match_result.context_stack,
                        cx,
                    );
                    self.pending_input_changed(cx);
                    return;
                }
            }
        }

        self.finish_dispatch_key_event(
            event,
            Some(&keystroke),
            input_preference,
            dispatch_path,
            match_result.context_stack,
            cx,
        );
        self.pending_input_changed(cx);
    }

    fn new_pending_input_timeout(&self, duration: Duration, cx: &App) -> PendingInputTimeout {
        let (started_at, task) = self.start_pending_input_timeout(duration, cx);
        PendingInputTimeout {
            duration,
            remaining: duration,
            state: PendingInputTimeoutState::Running { started_at, task },
        }
    }

    fn start_pending_input_timeout(&self, remaining: Duration, cx: &App) -> (Instant, Task<()>) {
        let started_at = cx.background_executor().now();
        let task = self.spawn(cx, async move |cx| {
            cx.background_executor.timer(remaining).await;
            cx.update(move |window, cx| {
                let Some(currently_pending) = window
                    .pending_input
                    .take()
                    .filter(|pending| pending.focus == window.focus)
                else {
                    return;
                };

                let node_id = window.focus_node_id_in_rendered_frame(window.focus);
                let dispatch_path = window.rendered_frame.dispatch_tree.dispatch_path(node_id);

                let to_replay = window
                    .rendered_frame
                    .dispatch_tree
                    .flush_dispatch(currently_pending.keystrokes, &dispatch_path);

                window.pending_input_changed(cx);
                window.replay_pending_input(to_replay, cx)
            })
            .with_context(|| {
                format!(
                    "handling pending input timeout for window {:?}",
                    cx.window_handle().window_id()
                )
            })
            .log_err();
        });
        (started_at, task)
    }

    fn finish_dispatch_key_event(
        &mut self,
        event: &dyn Any,
        recognized_keystroke: Option<&Keystroke>,
        input_preference: InputPreference,
        dispatch_path: SmallVec<[DispatchNodeId; 32]>,
        context_stack: Vec<KeyContext>,
        cx: &mut App,
    ) {
        self.dispatch_key_down_up_event(event, &dispatch_path, cx);
        if !cx.propagate_event {
            return;
        }

        self.dispatch_modifiers_changed_event(event, &dispatch_path, cx);
        if !cx.propagate_event {
            return;
        }

        if let Some(keystroke) = recognized_keystroke {
            self.dispatch_keystroke_observers(keystroke, input_preference, None, context_stack, cx);
        }
    }

    pub(crate) fn pending_input_changed(&mut self, cx: &mut App) {
        self.pending_input_observers
            .clone()
            .retain(|callback| callback(self, cx));
    }

    fn defer_pending_input_changed(&self, cx: &mut App) {
        // Avoid re-entrant entity updates by deferring observer notifications to the end of the
        // current effect cycle, and only for this window.
        let window_handle = self.handle;
        cx.defer(move |cx| {
            window_handle
                .update(cx, |_, window, cx| {
                    window.pending_input_changed(cx);
                })
                .ok();
        });
    }

    fn dispatch_key_down_up_event(
        &mut self,
        event: &dyn Any,
        dispatch_path: &SmallVec<[DispatchNodeId; 32]>,
        cx: &mut App,
    ) {
        // Capture phase
        for node_id in dispatch_path {
            let node = self.rendered_frame.dispatch_tree.node(*node_id);

            for key_listener in node.key_listeners.clone() {
                key_listener(event, DispatchPhase::Capture, self, cx);
                if !cx.propagate_event {
                    return;
                }
            }
        }

        // Bubble phase
        for node_id in dispatch_path.iter().rev() {
            // Handle low level key events
            let node = self.rendered_frame.dispatch_tree.node(*node_id);
            for key_listener in node.key_listeners.clone() {
                key_listener(event, DispatchPhase::Bubble, self, cx);
                if !cx.propagate_event {
                    return;
                }
            }
        }
    }

    fn dispatch_modifiers_changed_event(
        &mut self,
        event: &dyn Any,
        dispatch_path: &SmallVec<[DispatchNodeId; 32]>,
        cx: &mut App,
    ) {
        let Some(event) = event.downcast_ref::<ModifiersChangedEvent>() else {
            return;
        };
        for node_id in dispatch_path.iter().rev() {
            let node = self.rendered_frame.dispatch_tree.node(*node_id);
            for listener in node.modifiers_changed_listeners.clone() {
                listener(event, self, cx);
                if !cx.propagate_event {
                    return;
                }
            }
        }
    }

    /// Determine whether a potential multi-stroke key binding is in progress on this window.
    pub fn has_pending_keystrokes(&self) -> bool {
        self.pending_input().is_some()
    }

    #[cfg(test)]
    pub(crate) fn pending_input_is_none(&self) -> bool {
        self.pending_input.is_none()
    }

    pub(crate) fn clear_pending_keystrokes(&mut self, cx: &mut App) {
        if self.pending_input.take().is_some() {
            self.defer_pending_input_changed(cx);
        }
    }

    /// Returns pending input that can still complete a multi-stroke key binding. Input left over
    /// from a previous focus can never complete one.
    pub fn pending_input(&self) -> Option<PendingInputStatus<'_>> {
        self.pending_input
            .as_ref()
            .filter(|pending_input| pending_input.focus == self.focus)
            .map(|pending_input| PendingInputStatus {
                keystrokes: pending_input.keystrokes.as_slice(),
                timeout: pending_input
                    .timeout
                    .as_ref()
                    .map(PendingInputTimeout::status),
            })
    }

    /// Pauses or resumes the current pending input timeout on behalf of `owner`.
    ///
    /// A paused timeout resumes automatically if `owner` is released. Returns whether the timeout
    /// state changed. A timeout paused by one owner cannot be resumed by another.
    pub fn set_pending_input_timeout_paused<T: 'static>(
        &mut self,
        owner: &Entity<T>,
        paused: bool,
        cx: &mut App,
    ) -> bool {
        let owner_id = owner.entity_id();
        if !paused {
            return self.resume_pending_input_timeout(owner_id, cx);
        }

        let timeout = self
            .pending_input
            .as_ref()
            .filter(|pending_input| pending_input.focus == self.focus)
            .and_then(|pending_input| pending_input.timeout.as_ref());
        let Some(timeout) = timeout else {
            return false;
        };
        if timeout.is_paused() {
            return false;
        }

        let release_subscription = self.observe_release(owner, cx, move |_, window, cx| {
            window.resume_pending_input_timeout(owner_id, cx);
        });
        let now = cx.background_executor().now();
        let changed = self
            .pending_input
            .as_mut()
            .filter(|pending_input| pending_input.focus == self.focus)
            .and_then(|pending_input| pending_input.timeout.as_mut())
            .is_some_and(|timeout| {
                timeout.pause(
                    PendingInputTimeoutPause {
                        owner_id,
                        _release_subscription: release_subscription,
                    },
                    now,
                )
            });

        if changed {
            self.defer_pending_input_changed(cx);
        }
        changed
    }

    fn resume_pending_input_timeout(&mut self, owner_id: EntityId, cx: &mut App) -> bool {
        let Some(remaining) = self
            .pending_input
            .as_ref()
            .and_then(|pending_input| pending_input.timeout.as_ref())
            .filter(|timeout| timeout.pause_owner_id() == Some(owner_id))
            .map(|timeout| timeout.remaining)
        else {
            return false;
        };

        let (started_at, task) = self.start_pending_input_timeout(remaining, cx);
        let changed = self
            .pending_input
            .as_mut()
            .and_then(|pending_input| pending_input.timeout.as_mut())
            .is_some_and(|timeout| timeout.resume(owner_id, started_at, task));

        if changed {
            self.defer_pending_input_changed(cx);
        }
        changed
    }

    /// Returns the currently pending input keystrokes that might result in a multi-stroke key binding.
    pub fn pending_input_keystrokes(&self) -> Option<&[Keystroke]> {
        self.pending_input()
            .map(|pending_input| pending_input.keystrokes())
    }

    fn replay_pending_input(&mut self, replays: SmallVec<[Replay; 1]>, cx: &mut App) {
        let node_id = self.focus_node_id_in_rendered_frame(self.focus);
        let dispatch_path = self.rendered_frame.dispatch_tree.dispatch_path(node_id);

        'replay: for replay in replays {
            let event = KeyDownEvent {
                keystroke: replay.keystroke.clone(),
                is_held: false,
                prefer_character_input: true,
            };

            cx.propagate_event = true;
            for binding in replay.bindings {
                self.dispatch_action_on_node(node_id, binding.action.as_ref(), cx);
                if !cx.propagate_event {
                    self.dispatch_keystroke_observers(
                        &replay.keystroke,
                        InputPreference::KeyBindings,
                        Some(binding.action.as_ref()),
                        Vec::default(),
                        cx,
                    );
                    continue 'replay;
                }
            }

            self.dispatch_key_down_up_event(&event, &dispatch_path, cx);
            if !cx.propagate_event {
                continue 'replay;
            }
            if let Some(input) = replay.keystroke.key_char.as_ref().cloned()
                && let Some(mut input_handler) = self.take_input_handler()
            {
                input_handler.dispatch_input(&input, self, cx);
                self.put_input_handler(input_handler)
            }
        }
    }

    fn focus_node_id_in_rendered_frame(&self, focus_id: Option<FocusId>) -> DispatchNodeId {
        focus_id
            .and_then(|focus_id| {
                self.rendered_frame
                    .dispatch_tree
                    .focusable_node_id(focus_id)
            })
            .unwrap_or_else(|| self.rendered_frame.dispatch_tree.root_node_id())
    }

    fn dispatch_action_on_node(
        &mut self,
        node_id: DispatchNodeId,
        action: &dyn Action,
        cx: &mut App,
    ) {
        self.dispatch_action_on_node_inner(node_id, action, cx);

        if !cx.propagate_event
            && cx.cursor_hide_mode == CursorHideMode::OnTypingAndAction
            && self.last_input_was_keyboard()
        {
            cx.platform.hide_cursor_until_mouse_moves();
        }
    }

    fn dispatch_action_on_node_inner(
        &mut self,
        node_id: DispatchNodeId,
        action: &dyn Action,
        cx: &mut App,
    ) {
        let dispatch_path = self.rendered_frame.dispatch_tree.dispatch_path(node_id);

        // Capture phase for global actions.
        cx.propagate_event = true;
        if let Some(mut global_listeners) = cx
            .global_action_listeners
            .remove(&action.as_any().type_id())
        {
            for listener in &global_listeners {
                #[cfg(feature = "profiler")]
                self.window_profiler.begin_action_handler(action, cx);
                listener(action.as_any(), DispatchPhase::Capture, cx);
                #[cfg(feature = "profiler")]
                self.window_profiler.end_action_handler();
                if !cx.propagate_event {
                    break;
                }
            }

            global_listeners.extend(
                cx.global_action_listeners
                    .remove(&action.as_any().type_id())
                    .unwrap_or_default(),
            );

            cx.global_action_listeners
                .insert(action.as_any().type_id(), global_listeners);
        }

        if !cx.propagate_event {
            return;
        }

        // Capture phase for window actions.
        for node_id in &dispatch_path {
            let node = self.rendered_frame.dispatch_tree.node(*node_id);
            for DispatchActionListener {
                action_type,
                listener,
            } in node.action_listeners.clone()
            {
                let any_action = action.as_any();
                if action_type == any_action.type_id() {
                    #[cfg(feature = "profiler")]
                    self.window_profiler.begin_action_handler(action, cx);
                    listener(any_action, DispatchPhase::Capture, self, cx);
                    #[cfg(feature = "profiler")]
                    self.window_profiler.end_action_handler();

                    if !cx.propagate_event {
                        return;
                    }
                }
            }
        }

        // Bubble phase for window actions.
        for node_id in dispatch_path.iter().rev() {
            let node = self.rendered_frame.dispatch_tree.node(*node_id);
            for DispatchActionListener {
                action_type,
                listener,
            } in node.action_listeners.clone()
            {
                let any_action = action.as_any();
                if action_type == any_action.type_id() {
                    cx.propagate_event = false; // Actions stop propagation by default during the bubble phase
                    #[cfg(feature = "profiler")]
                    self.window_profiler.begin_action_handler(action, cx);
                    listener(any_action, DispatchPhase::Bubble, self, cx);
                    #[cfg(feature = "profiler")]
                    self.window_profiler.end_action_handler();

                    if !cx.propagate_event {
                        return;
                    }
                }
            }
        }

        // Bubble phase for global actions.
        if let Some(mut global_listeners) = cx
            .global_action_listeners
            .remove(&action.as_any().type_id())
        {
            for listener in global_listeners.iter().rev() {
                cx.propagate_event = false; // Actions stop propagation by default during the bubble phase

                #[cfg(feature = "profiler")]
                self.window_profiler.begin_action_handler(action, cx);
                listener(action.as_any(), DispatchPhase::Bubble, cx);
                #[cfg(feature = "profiler")]
                self.window_profiler.end_action_handler();
                if !cx.propagate_event {
                    break;
                }
            }

            global_listeners.extend(
                cx.global_action_listeners
                    .remove(&action.as_any().type_id())
                    .unwrap_or_default(),
            );

            cx.global_action_listeners
                .insert(action.as_any().type_id(), global_listeners);
        }
    }

    /// Register the given handler to be invoked whenever the global of the given type
    /// is updated.
    pub fn observe_global<G: Global>(
        &mut self,
        cx: &mut App,
        f: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Subscription {
        let window_handle = self.handle;
        let (subscription, activate) = cx.global_observers.insert_pending(
            TypeId::of::<G>(),
            Box::new(move |cx| {
                window_handle
                    .update(cx, |_, window, cx| f(window, cx))
                    .is_ok()
            }),
        );
        cx.defer(move |_| activate());
        subscription
    }

    /// Focus the current window and bring it to the foreground at the platform level.
    pub fn activate_window(&self) {
        if self.platform_window.is_hidden() {
            self.show_window();
        } else {
            self.platform_window.activate();
        }
    }

    /// Takes the window off screen and out of the taskbar, still open: it draws nothing until
    /// [`Self::show_window`] (or [`Self::activate_window`]) brings it back.
    pub fn hide_window(&self) {
        self.platform_window.hide();
    }

    /// Brings a hidden window back, raised and focused, its first frame drawn before it shows.
    pub fn show_window(&self) {
        if self.platform_window.is_hidden() {
            self.shown_draw.set(self.draw_count + 1);
        }
        if self.invalidator.not_drawing() {
            self.invalidator.set_dirty(true);
        }
        self.platform_window.show();
    }

    /// Whether this draw is the one [`Self::show_window`] brings the window back with. Changes
    /// made while it was hidden land settled here: a transition or entrance would replay them.
    pub fn is_first_shown_frame(&self) -> bool {
        self.shown_draw.get() == self.draw_count
    }

    /// Whether [`Self::hide_window`] holds the window off screen.
    pub fn is_window_hidden(&self) -> bool {
        self.platform_window.is_hidden()
    }

    /// Requests that the operating system draw attention to this window.
    pub fn request_attention(&self) {
        self.platform_window.request_attention();
    }

    /// Minimize the current window at the platform level.
    pub fn minimize_window(&self) {
        self.platform_window.minimize();
    }

    /// Takes the system's Back (Android's button and gesture) for `f`, which runs outside any
    /// update. An app with nowhere to go back to calls [`Self::minimize_window`], as Android's
    /// own Back would.
    pub fn on_system_back(&self, cx: &App, mut f: impl FnMut(&mut Window, &mut App) + 'static) {
        let handle = self.handle;
        let mut cx = cx.to_async();
        self.platform_window.set_back_handler(Box::new(move || {
            handle.update(&mut cx, |_, window, cx| if !window.input_locked { f(window, cx) }).log_err();
        }));
        self.platform_window.set_back_enabled(true);
    }

    /// Toggle full screen status on the current window at the platform level.
    pub fn toggle_fullscreen(&self) {
        self.platform_window.toggle_fullscreen();
    }

    /// Toggle simple (borderless) fullscreen, where the window covers the entire
    /// screen including the menu bar and, on notched displays, the area around the
    /// notch. Unlike [`Window::toggle_fullscreen`], this does not move the window
    /// into its own Mission Control space. Only has an effect on macOS.
    pub fn toggle_simple_fullscreen(&self) {
        self.platform_window.toggle_simple_fullscreen();
    }

    /// Updates the IME panel position suggestions for languages like japanese, chinese.
    pub fn invalidate_character_coordinates(&self) {
        self.on_next_frame(|window, cx| {
            if let Some(mut input_handler) = window.take_input_handler() {
                if let Some(bounds) = input_handler.selected_bounds(window, cx) {
                    let zoom = ui_zoom();
                    window.platform_window.update_ime_position(Bounds::new(point(bounds.origin.x * zoom, bounds.origin.y * zoom), size(bounds.size.width * zoom, bounds.size.height * zoom)));
                }
                window.put_input_handler(input_handler);
            }
        });
    }

    /// Present a platform dialog.
    /// The provided message will be presented, along with buttons for each answer.
    /// When a button is clicked, the returned Receiver will receive the index of the clicked button.
    pub fn prompt<T>(
        &mut self,
        level: PromptLevel,
        message: &str,
        detail: Option<&str>,
        answers: &[T],
        cx: &mut App,
    ) -> oneshot::Receiver<usize>
    where
        T: Clone + Into<PromptButton>,
    {
        let prompt_builder = cx.prompt_builder.take();
        let Some(prompt_builder) = prompt_builder else {
            unreachable!("Re-entrant window prompting is not supported by GPUI");
        };

        let answers = answers
            .iter()
            .map(|answer| answer.clone().into())
            .collect::<Vec<_>>();

        let receiver = match &prompt_builder {
            PromptBuilder::Default => self
                .platform_window
                .prompt(level, message, detail, &answers)
                .unwrap_or_else(|| {
                    self.build_custom_prompt(&prompt_builder, level, message, detail, &answers, cx)
                }),
            PromptBuilder::Custom(_) => {
                self.build_custom_prompt(&prompt_builder, level, message, detail, &answers, cx)
            }
        };

        cx.prompt_builder = Some(prompt_builder);

        receiver
    }

    fn build_custom_prompt(
        &mut self,
        prompt_builder: &PromptBuilder,
        level: PromptLevel,
        message: &str,
        detail: Option<&str>,
        answers: &[PromptButton],
        cx: &mut App,
    ) -> oneshot::Receiver<usize> {
        let (sender, receiver) = oneshot::channel();
        let handle = PromptHandle::new(sender);
        let handle = (prompt_builder)(level, message, detail, answers, handle, self, cx);
        self.prompt = Some(handle);
        receiver
    }

    /// Returns whether a prompt rendered by GPUI is currently active in this window.
    ///
    /// This is only true for prompts rendered in the window (see
    /// [`App::set_prompt_builder`]), not for platform-native prompt dialogs.
    pub fn has_active_prompt(&self) -> bool {
        self.prompt.is_some()
    }

    /// Returns the current context stack.
    pub fn context_stack(&self) -> Vec<KeyContext> {
        let node_id = self.focus_node_id_in_rendered_frame(self.focus);
        let dispatch_tree = &self.rendered_frame.dispatch_tree;
        dispatch_tree
            .dispatch_path(node_id)
            .iter()
            .filter_map(move |&node_id| dispatch_tree.node(node_id).context.clone())
            .collect()
    }

    /// Returns all available actions for the focused element.
    pub fn available_actions(&self, cx: &App) -> Vec<Box<dyn Action>> {
        let node_id = self.focus_node_id_in_rendered_frame(self.focus);
        let mut actions = self.rendered_frame.dispatch_tree.available_actions(node_id);
        for action_type in cx.global_action_listeners.keys() {
            if let Err(ix) = actions.binary_search_by_key(action_type, |a| a.as_any().type_id()) {
                let action = cx.actions.build_action_type(action_type).ok();
                if let Some(action) = action {
                    actions.insert(ix, action);
                }
            }
        }
        actions
    }

    /// Returns key bindings that invoke an action on the currently focused element. Bindings are
    /// returned in the order they were added. For display, the last binding should take precedence.
    pub fn bindings_for_action(&self, action: &dyn Action) -> Vec<KeyBinding> {
        self.rendered_frame
            .dispatch_tree
            .bindings_for_action(action, &self.rendered_frame.dispatch_tree.context_stack)
    }

    /// Returns the highest precedence key binding that invokes an action on the currently focused
    /// element. This is more efficient than getting the last result of `bindings_for_action`.
    pub fn highest_precedence_binding_for_action(&self, action: &dyn Action) -> Option<KeyBinding> {
        self.rendered_frame
            .dispatch_tree
            .highest_precedence_binding_for_action(
                action,
                &self.rendered_frame.dispatch_tree.context_stack,
            )
    }

    /// Returns the key bindings for an action in a context.
    pub fn bindings_for_action_in_context(
        &self,
        action: &dyn Action,
        context: KeyContext,
    ) -> Vec<KeyBinding> {
        let dispatch_tree = &self.rendered_frame.dispatch_tree;
        dispatch_tree.bindings_for_action(action, &[context])
    }

    /// Returns the highest precedence key binding for an action in a context. This is more
    /// efficient than getting the last result of `bindings_for_action_in_context`.
    pub fn highest_precedence_binding_for_action_in_context(
        &self,
        action: &dyn Action,
        context: KeyContext,
    ) -> Option<KeyBinding> {
        let dispatch_tree = &self.rendered_frame.dispatch_tree;
        dispatch_tree.highest_precedence_binding_for_action(action, &[context])
    }

    /// Returns any bindings that would invoke an action on the given focus handle if it were
    /// focused. Bindings are returned in the order they were added. For display, the last binding
    /// should take precedence.
    pub fn bindings_for_action_in(
        &self,
        action: &dyn Action,
        focus_handle: &FocusHandle,
    ) -> Vec<KeyBinding> {
        let dispatch_tree = &self.rendered_frame.dispatch_tree;
        let Some(context_stack) = self.context_stack_for_focus_handle(focus_handle) else {
            return vec![];
        };
        dispatch_tree.bindings_for_action(action, &context_stack)
    }

    /// Returns the highest precedence key binding that would invoke an action on the given focus
    /// handle if it were focused. This is more efficient than getting the last result of
    /// `bindings_for_action_in`.
    pub fn highest_precedence_binding_for_action_in(
        &self,
        action: &dyn Action,
        focus_handle: &FocusHandle,
    ) -> Option<KeyBinding> {
        let dispatch_tree = &self.rendered_frame.dispatch_tree;
        let context_stack = self.context_stack_for_focus_handle(focus_handle)?;
        dispatch_tree.highest_precedence_binding_for_action(action, &context_stack)
    }

    /// Find the bindings that can follow the current input sequence for the current context stack.
    pub fn possible_bindings_for_input(&self, input: &[Keystroke]) -> Vec<KeyBinding> {
        self.rendered_frame
            .dispatch_tree
            .possible_next_bindings_for_input(input, &self.context_stack())
    }

    fn context_stack_for_focus_handle(
        &self,
        focus_handle: &FocusHandle,
    ) -> Option<Vec<KeyContext>> {
        let dispatch_tree = &self.rendered_frame.dispatch_tree;
        let node_id = dispatch_tree.focusable_node_id(focus_handle.id)?;
        let context_stack: Vec<_> = dispatch_tree
            .dispatch_path(node_id)
            .into_iter()
            .filter_map(|node_id| dispatch_tree.node(node_id).context.clone())
            .collect();
        Some(context_stack)
    }

    /// Returns a generic event listener that invokes the given listener with the view and context associated with the given view handle.
    pub fn listener_for<T: 'static, E>(
        &self,
        view: &Entity<T>,
        f: impl Fn(&mut T, &E, &mut Window, &mut Context<T>) + 'static,
    ) -> impl Fn(&E, &mut Window, &mut App) + 'static {
        let view = view.downgrade();
        move |e: &E, window: &mut Window, cx: &mut App| {
            view.update(cx, |view, cx| f(view, e, window, cx)).ok();
        }
    }

    /// Returns a generic handler that invokes the given handler with the view and context associated with the given view handle.
    pub fn handler_for<E: 'static, Callback: Fn(&mut E, &mut Window, &mut Context<E>) + 'static>(
        &self,
        entity: &Entity<E>,
        f: Callback,
    ) -> impl Fn(&mut Window, &mut App) + 'static {
        let entity = entity.downgrade();
        move |window: &mut Window, cx: &mut App| {
            entity.update(cx, |entity, cx| f(entity, window, cx)).ok();
        }
    }

    /// Register a callback that can interrupt the closing of the current window based the returned boolean.
    /// If the callback returns false, the window won't be closed.
    pub fn on_window_should_close(
        &self,
        cx: &App,
        f: impl Fn(&mut Window, &mut App) -> bool + 'static,
    ) {
        let mut cx = self.to_async(cx);
        self.platform_window.on_should_close(Box::new(move || {
            cx.update(|window, cx| f(window, cx)).unwrap_or(true)
        }))
    }

    /// Register an action listener on this node for the next frame. The type of action
    /// is determined by the first parameter of the given listener. When the next frame is rendered
    /// the listener will be cleared.
    ///
    /// This is a fairly low-level method, so prefer using action handlers on elements unless you have
    /// a specific need to register a listener yourself.
    ///
    /// This method should only be called as part of the paint phase of element drawing.
    pub fn on_action(
        &mut self,
        action_type: TypeId,
        listener: impl Fn(&dyn Any, DispatchPhase, &mut Window, &mut App) + 'static,
    ) {
        self.invalidator.debug_assert_paint();

        self.next_frame
            .dispatch_tree
            .on_action(action_type, Rc::new(listener));
    }

    /// Register a capturing action listener on this node for the next frame if the condition is true.
    /// The type of action is determined by the first parameter of the given listener. When the next
    /// frame is rendered the listener will be cleared.
    ///
    /// This is a fairly low-level method, so prefer using action handlers on elements unless you have
    /// a specific need to register a listener yourself.
    ///
    /// This method should only be called as part of the paint phase of element drawing.
    pub fn on_action_when(
        &mut self,
        condition: bool,
        action_type: TypeId,
        listener: impl Fn(&dyn Any, DispatchPhase, &mut Window, &mut App) + 'static,
    ) {
        self.invalidator.debug_assert_paint();

        if condition {
            self.next_frame
                .dispatch_tree
                .on_action(action_type, Rc::new(listener));
        }
    }

    /// Read information about the GPU backing this window.
    /// Currently returns None on Mac and Windows.
    pub fn gpu_specs(&self) -> Option<GpuSpecs> {
        self.platform_window.gpu_specs()
    }

    /// Perform titlebar double-click action.
    /// This is macOS specific.
    pub fn titlebar_double_click(&self) {
        self.platform_window
            .titlebar_double_click(self.is_resizable, self.is_minimizable);
    }

    /// Gets the window's title at the platform level.
    /// This is macOS specific.
    pub fn window_title(&self) -> String {
        self.platform_window.get_title()
    }

    /// Returns a list of all tabbed windows and their titles.
    /// This is macOS specific.
    pub fn tabbed_windows(&self) -> Option<Vec<SystemWindowTab>> {
        self.platform_window.tabbed_windows()
    }

    /// Returns the tab bar visibility.
    /// This is macOS specific.
    pub fn tab_bar_visible(&self) -> bool {
        self.platform_window.tab_bar_visible()
    }

    /// Merges all open windows into a single tabbed window.
    /// This is macOS specific.
    pub fn merge_all_windows(&self) {
        self.platform_window.merge_all_windows()
    }

    /// Moves the tab to a new containing window.
    /// This is macOS specific.
    pub fn move_tab_to_new_window(&self) {
        self.platform_window.move_tab_to_new_window()
    }

    /// Shows or hides the window tab overview.
    /// This is macOS specific.
    pub fn toggle_window_tab_overview(&self) {
        self.platform_window.toggle_window_tab_overview()
    }

    /// Sets the tabbing identifier for the window.
    /// This is macOS specific.
    pub fn set_tabbing_identifier(&self, tabbing_identifier: Option<String>) {
        self.platform_window
            .set_tabbing_identifier(tabbing_identifier)
    }

    /// Request the OS to play an alert sound. On some platforms this is associated
    /// with the window, for others it's just a simple global function call.
    pub fn play_system_bell(&self) {
        self.platform_window.play_system_bell()
    }

    /// Returns whether accessibility support is enabled for this window.
    ///
    /// This is false when the app was created with [`crate::Application::new_inaccessible`].
    /// Unlike [`Self::is_a11y_active`], this does not depend on whether assistive
    /// technology is currently connected, so it can be used to gate subscriptions
    /// that are only needed for accessibility.
    pub fn is_a11y_enabled(&self) -> bool {
        self.a11y.is_enabled()
    }

    /// Returns whether accessibility features are active for this frame,
    /// i.e. whether assistive technology (such as a screen reader) is
    /// connected and an accessibility tree is being built.
    ///
    /// Use this to skip computing data during rendering that is only
    /// observable through the accessibility tree. When accessibility is
    /// activated, a redraw is forced, so gated work is recomputed before the
    /// next tree update is sent to the platform.
    ///
    /// See the [accessibility guide](crate::_accessibility) for an overview.
    pub fn is_a11y_active(&self) -> bool {
        self.a11y.is_active()
    }

    /// Whether an assistive technology is connected. Unlike [`Self::is_a11y_active`], it holds
    /// through the frames that build no tree: use it for what the window draws.
    pub fn a11y_connected(&self) -> bool {
        self.a11y.is_connected()
    }

    /// Build the accessibility tree from the next frame on as if assistive technology had
    /// connected, for inspecting it with [`Self::debug_a11y_tree_json`].
    pub fn force_a11y_active(&mut self) {
        self.a11y.force_active();
        self.refresh();
    }

    /// Report text a custom element paints at `bounds`, as the built-in text elements do:
    /// a `Label` of the innermost accessible element, which names a button from its text.
    pub fn report_a11y_text(&mut self, text: &str, bounds: Bounds<Pixels>) {
        a11y::report_text(self, text, bounds);
    }

    /// Report an editor's whole text, with its selection as byte offsets (`focus` is the caret).
    pub fn report_a11y_editable_text(&mut self, text: &str, anchor: usize, focus: usize, bounds: Bounds<Pixels>) {
        a11y::report_editable(self, text, anchor, focus, bounds);
    }

    /// Debug representation of the last frame's accessibility information.
    pub fn debug_a11y_tree_json(&self) -> Option<String> {
        self.a11y.debug_tree_json()
    }

    /// Register a listener for an accessibility action on a specific node.
    /// The listener will be called when a screen reader requests the given
    /// action on the node identified by `node_id`.
    ///
    /// See the [accessibility guide](crate::_accessibility) for an overview.
    pub fn on_a11y_action(
        &mut self,
        node_id: accesskit::NodeId,
        action: accesskit::Action,
        listener: impl FnMut(Option<&accesskit::ActionData>, &mut Window, &mut App) + 'static,
    ) {
        self.a11y
            .action_listeners
            .entry(node_id)
            .or_default()
            .push((action, Box::new(listener)));
    }

    pub(crate) fn handle_a11y_action(&mut self, request: accesskit::ActionRequest, cx: &mut App) {
        // Take listeners out temporarily so the closures can borrow Window
        // mutably, then restore them afterward.
        if let Some(mut listeners) = self.a11y.action_listeners.remove(&request.target_node) {
            let extra_data = request.data.as_ref();
            let mut matched = false;
            for (action, listener) in &mut listeners {
                if *action == request.action {
                    listener(extra_data, self, cx);
                    matched = true;
                }
            }
            self.a11y
                .action_listeners
                .insert(request.target_node, listeners);
            if matched {
                return;
            }
        }

        // Fall back to built-in action handling.
        match request.action {
            accesskit::Action::Click => {
                if let Some(bounds) = self.a11y.node_bounds.get(&request.target_node).copied() {
                    let center = bounds.center();
                    let mouse_down = PlatformInput::MouseDown(crate::MouseDownEvent {
                        button: MouseButton::Left,
                        position: center,
                        modifiers: Modifiers::default(),
                        click_count: 1,
                        first_mouse: false,
                    });
                    let mouse_up = PlatformInput::MouseUp(MouseUpEvent {
                        button: MouseButton::Left,
                        position: center,
                        modifiers: Modifiers::default(),
                        click_count: 1,
                    });
                    let zoom = ui_zoom();
                    self.dispatch_event(mouse_down.as_platform(zoom), cx);
                    self.dispatch_event(mouse_up.as_platform(zoom), cx);
                }
            }
            accesskit::Action::Focus => {
                if let Some(focus_id) = self.a11y.focus_ids.get(&request.target_node).copied()
                    && let Some(handle) = FocusHandle::for_id(focus_id, &cx.focus_handles)
                {
                    self.focus(&handle, cx);
                }
            }
            accesskit::Action::Blur => {
                self.blur(cx);
            }
            _ => {
                log::debug!(
                    "Unhandled a11y action: {:?} on {:?}",
                    request.action,
                    request.target_node
                );
            }
        }
    }

    /// Toggles the inspector mode on this window.
    #[cfg(any(feature = "inspector", debug_assertions))]
    pub fn toggle_inspector(&mut self, cx: &mut App) {
        self.inspector = match self.inspector {
            None => Some(cx.new(|_| Inspector::new())),
            Some(_) => {
                self.rendered_frame.next_inspector_instance_ids = FxHashMap::default();
                self.rendered_frame.inspector_hitboxes = FxHashMap::default();
                self.next_frame.next_inspector_instance_ids = FxHashMap::default();
                self.next_frame.inspector_hitboxes = FxHashMap::default();
                None
            }
        };
        self.refresh();
    }

    /// Returns true if the window is in inspector mode.
    pub fn is_inspector_picking(&self, _cx: &App) -> bool {
        #[cfg(any(feature = "inspector", debug_assertions))]
        {
            if let Some(inspector) = &self.inspector {
                return inspector.read(_cx).is_picking();
            }
        }
        false
    }

    /// Executes the provided function with mutable access to an inspector state.
    #[cfg(any(feature = "inspector", debug_assertions))]
    pub fn with_inspector_state<T: 'static, R>(
        &mut self,
        inspector_id: Option<&crate::InspectorElementId>,
        cx: &mut App,
        f: impl FnOnce(&mut Option<T>, &mut Self) -> R,
    ) -> Option<R> {
        let inspector_id = inspector_id?;
        let inspector = self.inspector.as_ref()?;
        if inspector.read(cx).active_element_id() != Some(inspector_id) {
            return None;
        }
        let inspector = inspector.clone();
        Some(inspector.update(cx, |inspector, _cx| {
            inspector.with_active_element_state(self, f)
        }))
    }

    #[cfg(any(feature = "inspector", debug_assertions))]
    pub(crate) fn inspector_enabled(&self) -> bool {
        self.inspector.is_some()
    }

    #[cfg(any(feature = "inspector", debug_assertions))]
    pub(crate) fn build_inspector_element_id(
        &mut self,
        path: crate::InspectorElementPath,
    ) -> crate::InspectorElementId {
        self.invalidator.debug_assert_paint_or_prepaint();
        let path = Rc::new(path);
        let next_instance_id = self
            .next_frame
            .next_inspector_instance_ids
            .entry(path.clone())
            .or_insert(0);
        let instance_id = *next_instance_id;
        *next_instance_id += 1;
        crate::InspectorElementId { path, instance_id }
    }

    #[cfg(any(feature = "inspector", debug_assertions))]
    fn prepaint_inspector(&mut self, inspector_width: Pixels, cx: &mut App) -> Option<AnyElement> {
        if let Some(inspector) = self.inspector.take() {
            let mut inspector_element = AnyView::from(inspector.clone()).into_any_element();
            inspector_element.prepaint_as_root(
                point(self.viewport_size.width - inspector_width, px(0.0)),
                size(inspector_width, self.viewport_size.height).into(),
                self,
                cx,
            );
            self.inspector = Some(inspector);
            Some(inspector_element)
        } else {
            None
        }
    }

    #[cfg(any(feature = "inspector", debug_assertions))]
    fn paint_inspector(&mut self, inspector_element: Option<AnyElement>, cx: &mut App) {
        if let Some(mut inspector_element) = inspector_element {
            inspector_element.paint(self, cx);
        };
    }

    /// Registers a hitbox that can be used for inspector picking mode, allowing users to select and
    /// inspect UI elements by clicking on them.
    #[cfg(any(feature = "inspector", debug_assertions))]
    pub fn insert_inspector_hitbox(
        &mut self,
        hitbox_id: HitboxId,
        inspector_id: Option<&crate::InspectorElementId>,
        cx: &App,
    ) {
        self.invalidator.debug_assert_paint_or_prepaint();
        if !self.is_inspector_picking(cx) {
            return;
        }
        if let Some(inspector_id) = inspector_id {
            self.next_frame
                .inspector_hitboxes
                .insert(hitbox_id, inspector_id.clone());
        }
    }

    #[cfg(any(feature = "inspector", debug_assertions))]
    fn paint_inspector_hitbox(&mut self, cx: &App) {
        if let Some(inspector) = self.inspector.as_ref() {
            let inspector = inspector.read(cx);
            if let Some((hitbox_id, _)) = self.hovered_inspector_hitbox(inspector, &self.next_frame)
                && let Some(hitbox) = self
                    .next_frame
                    .hitboxes
                    .iter()
                    .find(|hitbox| hitbox.id == hitbox_id)
            {
                self.paint_quad(crate::fill(hitbox.bounds, crate::rgba(0x61afef4d)));
            }
        }
    }

    #[cfg(any(feature = "inspector", debug_assertions))]
    fn handle_inspector_mouse_event(&mut self, event: &dyn Any, cx: &mut App) {
        let Some(inspector) = self.inspector.clone() else {
            return;
        };
        if event.downcast_ref::<MouseMoveEvent>().is_some() {
            inspector.update(cx, |inspector, _cx| {
                if let Some((_, inspector_id)) =
                    self.hovered_inspector_hitbox(inspector, &self.rendered_frame)
                {
                    inspector.hover(inspector_id, self);
                }
            });
        } else if event.downcast_ref::<crate::MouseDownEvent>().is_some() {
            inspector.update(cx, |inspector, _cx| {
                if let Some((_, inspector_id)) =
                    self.hovered_inspector_hitbox(inspector, &self.rendered_frame)
                {
                    inspector.select(inspector_id, self);
                }
            });
        } else if let Some(event) = event.downcast_ref::<crate::ScrollEvent>() {
            // This should be kept in sync with SCROLL_LINES in x11 platform.
            const SCROLL_LINES: f32 = 3.0;
            const SCROLL_PIXELS_PER_LAYER: f32 = 36.0;
            let delta_y = event
                .delta
                .pixel_delta(px(SCROLL_PIXELS_PER_LAYER / SCROLL_LINES))
                .y;
            if let Some(inspector) = self.inspector.clone() {
                inspector.update(cx, |inspector, _cx| {
                    if let Some(depth) = inspector.pick_depth.as_mut() {
                        *depth += f32::from(delta_y) / SCROLL_PIXELS_PER_LAYER;
                        let max_depth = self.mouse_hit_test.ids.len() as f32 - 0.5;
                        if *depth < 0.0 {
                            *depth = 0.0;
                        } else if *depth > max_depth {
                            *depth = max_depth;
                        }
                        if let Some((_, inspector_id)) =
                            self.hovered_inspector_hitbox(inspector, &self.rendered_frame)
                        {
                            inspector.set_active_element_id(inspector_id, self);
                        }
                    }
                });
            }
        }
    }

    #[cfg(any(feature = "inspector", debug_assertions))]
    fn hovered_inspector_hitbox(
        &self,
        inspector: &Inspector,
        frame: &Frame,
    ) -> Option<(HitboxId, crate::InspectorElementId)> {
        if let Some(pick_depth) = inspector.pick_depth {
            let depth = (pick_depth as i64).try_into().unwrap_or(0);
            let max_skipped = self.mouse_hit_test.ids.len().saturating_sub(1);
            let skip_count = (depth as usize).min(max_skipped);
            for hitbox_id in self.mouse_hit_test.ids.iter().skip(skip_count) {
                if let Some(inspector_id) = frame.inspector_hitboxes.get(hitbox_id) {
                    return Some((*hitbox_id, inspector_id.clone()));
                }
            }
        }
        None
    }

    /// For testing: set the current modifier keys state.
    /// This does not generate any events.
    #[cfg(any(test, feature = "test-support"))]
    pub fn set_modifiers(&mut self, modifiers: Modifiers) {
        self.modifiers = modifiers;
    }

    /// For testing: simulate a mouse move event to the given position.
    /// This dispatches the event through the normal event handling path,
    /// which will trigger hover states and tooltips.
    #[cfg(any(test, feature = "test-support"))]
    pub fn simulate_mouse_move(&mut self, position: Point<Pixels>, cx: &mut App) {
        let event = PlatformInput::MouseMove(MouseMoveEvent {
            position,
            modifiers: self.modifiers,
            pressed_button: None,
        });
        let _ = self.dispatch_event(event, cx);
    }

    #[inline(never)]
    /// Reads an element's state without taking it, as its next prepaint will.
    pub(crate) fn peek_element_state<S: 'static, R>(&self, global_id: &GlobalElementId, f: impl FnOnce(&S) -> R) -> Option<R> {
        let key = (global_id.clone(), TypeId::of::<S>());
        let any = self.next_frame.element_states.get(&key).or_else(|| self.rendered_frame.element_states.get(&key))?;
        Some(f(any.inner.downcast_ref::<Option<S>>()?.as_ref()?))
    }

    fn take_element_state(
        &mut self,
        global_id: &GlobalElementId,
        state_type: TypeId,
    ) -> ((GlobalElementId, TypeId), Option<ElementStateBox>) {
        let key = (global_id.clone(), state_type);
        self.next_frame.accessed_element_states.push(key.clone());
        let state = self
            .next_frame
            .element_states
            .remove(&key)
            .or_else(|| self.rendered_frame.element_states.remove(&key));
        (key, state)
    }

    #[inline(never)]
    fn insert_element_state(
        &mut self,
        key: (GlobalElementId, TypeId),
        state: ElementStateBox,
    ) -> Option<ElementStateBox> {
        self.next_frame.element_states.insert(key, state)
    }

    #[inline(never)]
    fn observe_keyed_state<S: 'static>(state: &Entity<S>, current_view: EntityId, cx: &mut App) {
        cx.observe(state, move |_, cx| {
            cx.notify(current_view);
        })
        .detach();
    }
}

// #[derive(Clone, Copy, Eq, PartialEq, Hash)]
slotmap::new_key_type! {
    /// A unique identifier for a window.
    pub struct WindowId;
}

impl WindowId {
    /// Converts this window ID to a `u64`.
    pub fn as_u64(&self) -> u64 {
        self.0.as_ffi()
    }
}

impl From<u64> for WindowId {
    fn from(value: u64) -> Self {
        WindowId(slotmap::KeyData::from_ffi(value))
    }
}

/// A handle to a window with a specific root view type.
/// Note that this does not keep the window alive on its own.
#[derive(Deref, DerefMut)]
pub struct WindowHandle<V> {
    #[deref]
    #[deref_mut]
    pub(crate) any_handle: AnyWindowHandle,
    state_type: PhantomData<fn(V) -> V>,
}

impl<V> Debug for WindowHandle<V> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WindowHandle")
            .field("any_handle", &self.any_handle.id.as_u64())
            .finish()
    }
}

impl<V: 'static + Render> WindowHandle<V> {
    /// Creates a new handle from a window ID.
    /// This does not check if the root type of the window is `V`.
    pub fn new(id: WindowId) -> Self {
        WindowHandle {
            any_handle: AnyWindowHandle {
                id,
                state_type: TypeId::of::<V>(),
                root_entity_type_name: std::any::type_name::<V>(),
            },
            state_type: PhantomData,
        }
    }

    /// Get the root view out of this window.
    ///
    /// This will fail if the window is closed or if the root view's type does not match `V`.
    #[cfg(any(test, feature = "test-support"))]
    pub fn root<C>(&self, cx: &mut C) -> Result<Entity<V>>
    where
        C: AppContext,
    {
        cx.update_window(self.any_handle, |root_view, _, _| {
            root_view
                .downcast::<V>()
                .map_err(|_| anyhow!("the type of the window's root view has changed"))
        })?
    }

    /// Updates the root view of this window.
    ///
    /// This will fail if the window has been closed or if the root view's type does not match
    #[track_caller]
    pub fn update<C, R>(
        &self,
        cx: &mut C,
        update: impl FnOnce(&mut V, &mut Window, &mut Context<V>) -> R,
    ) -> Result<R>
    where
        C: AppContext,
    {
        cx.update_window(self.any_handle, |root_view, window, cx| {
            let view = root_view
                .downcast::<V>()
                .map_err(|_| anyhow!("the type of the window's root view has changed"))?;

            Ok(view.update(cx, |view, cx| update(view, window, cx)))
        })?
    }

    /// Read the root view out of this window.
    ///
    /// This will fail if the window is closed or if the root view's type does not match `V`.
    pub fn read<'a>(&self, cx: &'a App) -> Result<&'a V> {
        let x = cx
            .windows
            .get(self.id)
            .and_then(|window| {
                window
                    .as_deref()
                    .and_then(|window| window.root.clone())
                    .map(|root_view| root_view.downcast::<V>())
            })
            .context("window not found")?
            .map_err(|_| anyhow!("the type of the window's root view has changed"))?;

        Ok(x.read(cx))
    }

    /// Read the root view out of this window, with a callback
    ///
    /// This will fail if the window is closed or if the root view's type does not match `V`.
    pub fn read_with<C, R>(&self, cx: &C, read_with: impl FnOnce(&V, &App) -> R) -> Result<R>
    where
        C: AppContext,
    {
        cx.read_window(self, |root_view, cx| read_with(root_view.read(cx), cx))
    }

    /// Read the root view pointer off of this window.
    ///
    /// This will fail if the window is closed or if the root view's type does not match `V`.
    pub fn entity<C>(&self, cx: &C) -> Result<Entity<V>>
    where
        C: AppContext,
    {
        cx.read_window(self, |root_view, _cx| root_view)
    }

    /// Check if this window is 'active'.
    ///
    /// Will return `None` if the window is closed or currently
    /// borrowed.
    pub fn is_active(&self, cx: &mut App) -> Option<bool> {
        cx.update_window(self.any_handle, |_, window, _| window.is_window_active())
            .ok()
    }
}

impl<V> Copy for WindowHandle<V> {}

impl<V> Clone for WindowHandle<V> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<V> PartialEq for WindowHandle<V> {
    fn eq(&self, other: &Self) -> bool {
        self.any_handle == other.any_handle
    }
}

impl<V> Eq for WindowHandle<V> {}

impl<V> Hash for WindowHandle<V> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.any_handle.hash(state);
    }
}

impl<V: 'static> From<WindowHandle<V>> for AnyWindowHandle {
    fn from(val: WindowHandle<V>) -> Self {
        val.any_handle
    }
}

/// A handle to a window with any root view type, which can be downcast to a window with a specific root view type.
#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
pub struct AnyWindowHandle {
    pub(crate) id: WindowId,
    state_type: TypeId,
    root_entity_type_name: &'static str,
}

impl AnyWindowHandle {
    /// Get the ID of this window.
    pub fn window_id(&self) -> WindowId {
        self.id
    }

    /// Returns the name of the window's declared root entity type.
    pub fn root_entity_type_name(&self) -> &'static str {
        self.root_entity_type_name
    }

    /// Attempt to convert this handle to a window handle with a specific root view type.
    /// If the types do not match, this will return `None`.
    pub fn downcast<T: 'static>(&self) -> Option<WindowHandle<T>> {
        if TypeId::of::<T>() == self.state_type {
            Some(WindowHandle {
                any_handle: *self,
                state_type: PhantomData,
            })
        } else {
            None
        }
    }

    /// Updates the state of the root view of this window.
    ///
    /// This will fail if the window has been closed.
    #[track_caller]
    pub fn update<C, R>(
        self,
        cx: &mut C,
        update: impl FnOnce(AnyView, &mut Window, &mut App) -> R,
    ) -> Result<R>
    where
        C: AppContext,
    {
        cx.update_window(self, update)
    }

    /// Read the state of the root view of this window.
    ///
    /// This will fail if the window has been closed.
    pub fn read<T, C, R>(self, cx: &C, read: impl FnOnce(Entity<T>, &App) -> R) -> Result<R>
    where
        C: AppContext,
        T: 'static,
    {
        let view = self
            .downcast::<T>()
            .context("the type of the window's root view has changed")?;

        cx.read_window(&view, read)
    }
}

impl HasWindowHandle for Window {
    fn window_handle(&self) -> Result<raw_window_handle::WindowHandle<'_>, HandleError> {
        self.platform_window.window_handle()
    }
}

impl HasDisplayHandle for Window {
    fn display_handle(
        &self,
    ) -> std::result::Result<raw_window_handle::DisplayHandle<'_>, HandleError> {
        self.platform_window.display_handle()
    }
}

/// An identifier for an [`Element`].
///
/// Can be constructed with a string, a number, or both, as well
/// as other internal representations.
#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub enum ElementId {
    /// The ID of a View element
    View(EntityId),
    /// An integer ID.
    Integer(u64),
    /// A string based ID.
    Name(SharedString),
    /// A UUID.
    Uuid(Uuid),
    /// An ID that's equated with a focus handle.
    FocusHandle(FocusId),
    /// A combination of a name and an integer.
    NamedInteger(SharedString, u64),
    /// A path.
    Path(Arc<std::path::Path>),
    /// A code location.
    CodeLocation(core::panic::Location<'static>),
    /// A labeled child of an element.
    NamedChild(Arc<ElementId>, SharedString),
    /// A byte array ID (used for text-anchors)
    OpaqueId([u8; 20]),
}

impl ElementId {
    /// Constructs an `ElementId::NamedInteger` from a name and `usize`.
    pub fn named_usize(name: impl Into<SharedString>, integer: usize) -> ElementId {
        Self::NamedInteger(name.into(), integer as u64)
    }
}

impl Display for ElementId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ElementId::View(entity_id) => write!(f, "view-{}", entity_id)?,
            ElementId::Integer(ix) => write!(f, "{}", ix)?,
            ElementId::Name(name) => write!(f, "{}", name)?,
            ElementId::FocusHandle(_) => write!(f, "FocusHandle")?,
            ElementId::NamedInteger(s, i) => write!(f, "{}-{}", s, i)?,
            ElementId::Uuid(uuid) => write!(f, "{}", uuid)?,
            ElementId::Path(path) => write!(f, "{}", path.display())?,
            ElementId::CodeLocation(location) => write!(f, "{}", location)?,
            ElementId::NamedChild(id, name) => write!(f, "{}-{}", id, name)?,
            ElementId::OpaqueId(opaque_id) => write!(f, "{:x?}", opaque_id)?,
        }

        Ok(())
    }
}

impl TryInto<SharedString> for ElementId {
    type Error = anyhow::Error;

    fn try_into(self) -> anyhow::Result<SharedString> {
        if let ElementId::Name(name) = self {
            Ok(name)
        } else {
            anyhow::bail!("element id is not string")
        }
    }
}

impl From<u64> for ElementId {
    fn from(id: u64) -> Self {
        ElementId::Integer(id)
    }
}

impl From<usize> for ElementId {
    fn from(id: usize) -> Self {
        ElementId::Integer(id as u64)
    }
}

impl From<i32> for ElementId {
    fn from(id: i32) -> Self {
        Self::Integer(id as u64)
    }
}

impl From<SharedString> for ElementId {
    fn from(name: SharedString) -> Self {
        ElementId::Name(name)
    }
}

impl From<String> for ElementId {
    fn from(name: String) -> Self {
        ElementId::Name(name.into())
    }
}

impl From<Arc<str>> for ElementId {
    fn from(name: Arc<str>) -> Self {
        ElementId::Name(name.into())
    }
}

impl From<Arc<std::path::Path>> for ElementId {
    fn from(path: Arc<std::path::Path>) -> Self {
        ElementId::Path(path)
    }
}

impl From<&'static str> for ElementId {
    fn from(name: &'static str) -> Self {
        ElementId::Name(SharedString::new_static(name))
    }
}

impl<'a> From<&'a FocusHandle> for ElementId {
    fn from(handle: &'a FocusHandle) -> Self {
        ElementId::FocusHandle(handle.id)
    }
}

impl From<(&'static str, EntityId)> for ElementId {
    fn from((name, id): (&'static str, EntityId)) -> Self {
        ElementId::NamedInteger(SharedString::new_static(name), id.as_u64())
    }
}

impl From<(&'static str, usize)> for ElementId {
    fn from((name, id): (&'static str, usize)) -> Self {
        ElementId::NamedInteger(SharedString::new_static(name), id as u64)
    }
}

impl From<(SharedString, usize)> for ElementId {
    fn from((name, id): (SharedString, usize)) -> Self {
        ElementId::NamedInteger(name, id as u64)
    }
}

impl From<(&'static str, u64)> for ElementId {
    fn from((name, id): (&'static str, u64)) -> Self {
        ElementId::NamedInteger(SharedString::new_static(name), id)
    }
}

impl From<Uuid> for ElementId {
    fn from(value: Uuid) -> Self {
        Self::Uuid(value)
    }
}

impl From<(&'static str, u32)> for ElementId {
    fn from((name, id): (&'static str, u32)) -> Self {
        ElementId::NamedInteger(SharedString::new_static(name), u64::from(id))
    }
}

impl<T: Into<SharedString>> From<(ElementId, T)> for ElementId {
    fn from((id, name): (ElementId, T)) -> Self {
        ElementId::NamedChild(Arc::new(id), name.into())
    }
}

impl From<&'static core::panic::Location<'static>> for ElementId {
    fn from(location: &'static core::panic::Location<'static>) -> Self {
        ElementId::CodeLocation(*location)
    }
}

impl From<[u8; 20]> for ElementId {
    fn from(opaque_id: [u8; 20]) -> Self {
        ElementId::OpaqueId(opaque_id)
    }
}

/// A rectangle to be rendered in the window at the given position and size.
/// Passed as an argument [`Window::paint_quad`].
#[derive(Clone)]
pub struct PaintQuad {
    /// The bounds of the quad within the window.
    pub bounds: Bounds<Pixels>,
    /// The radii of the quad's corners.
    pub corner_radii: Corners<Pixels>,
    /// The background color of the quad.
    pub background: Background,
    /// The widths of the quad's borders.
    pub border_widths: Edges<Pixels>,
    /// The color of the quad's borders.
    pub border_color: Hsla,
    /// The style of the quad's borders.
    pub border_style: BorderStyle,
}

impl PaintQuad {
    /// Sets the corner radii of the quad.
    pub fn corner_radii(self, corner_radii: impl Into<Corners<Pixels>>) -> Self {
        PaintQuad {
            corner_radii: corner_radii.into(),
            ..self
        }
    }

    /// Sets the border widths of the quad.
    pub fn border_widths(self, border_widths: impl Into<Edges<Pixels>>) -> Self {
        PaintQuad {
            border_widths: border_widths.into(),
            ..self
        }
    }

    /// Sets the border color of the quad.
    pub fn border_color(self, border_color: impl Into<Hsla>) -> Self {
        PaintQuad {
            border_color: border_color.into(),
            ..self
        }
    }

    /// Sets the background color of the quad.
    pub fn background(self, background: impl Into<Background>) -> Self {
        PaintQuad {
            background: background.into(),
            ..self
        }
    }
}

/// Creates a quad with the given parameters.
pub fn quad(
    bounds: Bounds<Pixels>,
    corner_radii: impl Into<Corners<Pixels>>,
    background: impl Into<Background>,
    border_widths: impl Into<Edges<Pixels>>,
    border_color: impl Into<Hsla>,
    border_style: BorderStyle,
) -> PaintQuad {
    PaintQuad {
        bounds,
        corner_radii: corner_radii.into(),
        background: background.into(),
        border_widths: border_widths.into(),
        border_color: border_color.into(),
        border_style,
    }
}

/// Creates a filled quad with the given bounds and background color.
pub fn fill(bounds: impl Into<Bounds<Pixels>>, background: impl Into<Background>) -> PaintQuad {
    PaintQuad {
        bounds: bounds.into(),
        corner_radii: (0.).into(),
        background: background.into(),
        border_widths: (0.).into(),
        border_color: transparent_black(),
        border_style: BorderStyle::default(),
    }
}

/// Creates a rectangle outline with the given bounds, border color, and a 1px border width
pub fn outline(
    bounds: impl Into<Bounds<Pixels>>,
    border_color: impl Into<Hsla>,
    border_style: BorderStyle,
) -> PaintQuad {
    PaintQuad {
        bounds: bounds.into(),
        corner_radii: (0.).into(),
        background: transparent_black().into(),
        border_widths: (1.).into(),
        border_color: border_color.into(),
        border_style,
    }
}

#[inline(never)]
fn with_element_arena_erased(callback: &mut dyn FnMut(&mut Arena)) -> Result<(), AccessError> {
    if let Some(arena_pointer) = CURRENT_ELEMENT_ARENA.try_with(Cell::get)? {
        // SAFETY: The pointer is valid for the duration of the draw operation
        // that set it, and we're being called during that same draw.
        let arena_cell = unsafe { &*arena_pointer };
        callback(&mut arena_cell.borrow_mut());
        Ok(())
    } else {
        ELEMENT_ARENA.try_with(|arena| callback(&mut arena.borrow_mut()))
    }
}

#[cfg(test)]
mod tests {
    use std::{
        cell::{Cell, RefCell},
        path::PathBuf,
        rc::Rc,
        time::Duration,
    };

    use crate::{
        AnyWindowHandle, AppContext as _, BackGestureEvent, BackGesturePhase, Bounds, ContentMask,
        Context, CursorStyle, DispatchPhase, DragMoveEvent, Empty, ExternalDragPayload,
        ExternalPaths, FileDragPaths, FileDropEvent, FocusHandle, InputEvent as _,
        InteractiveElement as _, IntoElement, KeyDownEvent, Keystroke, LongPressEvent, MouseButton,
        MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement, Pixels, PlatformInput, Point,
        Render, RequestFrameOptions, ScaledPixels, StatefulInteractiveElement as _, Styled,
        TestAppContext, ThermalState, TouchDragEvent, TouchEvent, TouchId, TouchPhase, Underline,
        UnderlineStyle, Window, WindowAppearance, WindowOptions, canvas, div, hsla, point, px,
        size,
    };

    #[gpui::test]
    async fn test_focus_handle_release(cx: &mut TestAppContext) {
        let (handle, survivor) = cx.update(|cx| (cx.focus_handle(), cx.focus_handle()));
        let handle_id = handle.id;
        let weak_handle = handle.downgrade();
        let retained = handle.clone();
        drop(handle);

        cx.update(|_| {});
        cx.read(|cx| {
            let handles = cx.focus_handles.read();
            assert_eq!(handles.handles.len(), 2);
            assert!(handles.dropped_handles.is_empty());
        });
        assert_eq!(weak_handle.upgrade().as_ref(), Some(&retained));

        cx.background_spawn(async move { drop(retained) }).await;
        assert_eq!(weak_handle.upgrade(), None);
        cx.read(|cx| {
            assert_eq!(cx.focus_handles.read().dropped_handles, [handle_id]);
        });
        cx.update(|_| {});
        cx.read(|cx| {
            let handles = cx.focus_handles.read();
            assert_eq!(handles.handles.keys().collect::<Vec<_>>(), [survivor.id]);
            assert!(handles.dropped_handles.is_empty());
        });

        let replacements = cx.update(|cx| [cx.focus_handle(), cx.focus_handle()]);
        assert_eq!(weak_handle.upgrade(), None);
        cx.update(|cx| {
            drop(replacements);
            cx.defer(move |_| drop(survivor));
        });
        cx.read(|cx| {
            let handles = cx.focus_handles.read();
            assert_eq!(handles.handles.len(), 0);
            assert!(handles.dropped_handles.is_empty());
        });
    }

    #[gpui::test]
    fn test_dropped_focus_handle_blurs_only_its_windows(cx: &mut TestAppContext) {
        let windows = [
            cx.add_window(|_, _| EmptyView),
            cx.add_window(|_, _| EmptyView),
            cx.add_window(|_, _| EmptyView),
            cx.add_window(|_, _| EmptyView),
            cx.add_window(|_, _| EmptyView),
        ];
        let (handle, other_handle, survivor) =
            cx.update(|cx| (cx.focus_handle(), cx.focus_handle(), cx.focus_handle()));
        for window in &windows[..2] {
            window
                .update(cx, |_, window, cx| window.focus(&handle, cx))
                .expect("window exists");
        }
        windows[2]
            .update(cx, |_, window, cx| window.focus(&other_handle, cx))
            .expect("window exists");
        windows[3]
            .update(cx, |_, window, cx| window.focus(&survivor, cx))
            .expect("window exists");

        cx.update(|cx| {
            for _ in 0..1_000 {
                drop(cx.focus_handle());
            }
            drop((handle, other_handle));
        });
        for window in &windows[..3] {
            window
                .update(cx, |_, window, _| assert_eq!(window.focus, None))
                .expect("window exists");
        }
        windows[3]
            .update(cx, |_, window, cx| {
                assert_eq!(window.focused(cx).as_ref(), Some(&survivor));
                assert_eq!(window.focus_generation, 1);
            })
            .expect("window exists");
        windows[4]
            .update(cx, |_, window, _| {
                assert_eq!(window.focus, None);
                assert_eq!(window.focus_generation, 0);
            })
            .expect("window exists");
    }

    #[gpui::test]
    fn test_native_close_defers_app_access(cx: &mut TestAppContext) {
        let window = cx.add_window(|_, _| EmptyView);
        let platform_window = cx.test_window(window.into());
        {
            let app = cx.app.borrow_mut();
            platform_window.simulate_close();
            assert!(app.windows.contains_key(window.window_id()));
        }
        cx.run_until_parked();
        assert!(!cx.app.borrow().windows.contains_key(window.window_id()));
    }

    #[cfg(feature = "profiler")]
    #[gpui::test]
    fn test_frame_requests_and_skips_are_journaled(cx: &mut TestAppContext) {
        use crate::FrameRequestSource;
        use crate::profiler::journal::{
            self, ForegroundJournalEntry, FrameSkipReason, IntervalBoundary,
        };
        use scheduler::Instant;

        cx.app.borrow_mut().mode = crate::app::GpuiMode::Production;
        let window = cx.add_window(|_, _| EmptyView);
        let platform_window = cx.test_window(window.into());
        platform_window.simulate_frame_request(RequestFrameOptions::default());
        let (journal, _guard) = journal::install_test_foreground_journal(64, 4);
        let mut collector = journal.collector();

        for (signal_at, source) in [
            (Some(Instant::now()), FrameRequestSource::NativeCallback),
            (Some(Instant::now()), FrameRequestSource::LocalSchedule),
            (None, FrameRequestSource::NativeCallback),
        ] {
            platform_window.simulate_frame_request(RequestFrameOptions {
                signal_at,
                signal_source: source,
                require_presentation: true,
                ..Default::default()
            });
            let entries = collector.collect_unseen().entries;
            let signal_index = entries
                .iter()
                .position(|entry| {
                    matches!(
                        entry,
                        ForegroundJournalEntry::PlatformSignal(signal)
                            if signal.window_id == window.window_id()
                                && signal.signal_at == signal_at
                                && signal.source == source
                                && signal_at.is_none_or(|at| signal.handled_at >= at)
                    )
                })
                .expect("frame request metadata");
            let skip_index = entries
                .iter()
                .position(|entry| {
                    matches!(
                        entry,
                        ForegroundJournalEntry::Boundary(IntervalBoundary::FrameSkipped(skipped))
                            if skipped.window_id == window.window_id()
                                && skipped.reason == FrameSkipReason::NoRenderNeeded
                    )
                })
                .expect("completed no-render boundary");
            assert!(signal_index < skip_index);
        }
    }

    #[cfg(feature = "profiler")]
    #[gpui::test]
    fn test_frame_demand_survives_throttling(cx: &mut TestAppContext) {
        use crate::profiler::journal::{
            self, ForegroundJournalEntry, FrameSkipReason, IntervalBoundary,
        };
        use scheduler::Instant;

        // Test mode draws during effect flushing, bypassing platform frame throttling.
        cx.app.borrow_mut().mode = crate::app::GpuiMode::Production;
        let (journal, _guard) = journal::install_test_foreground_journal(256, 4);
        let mut collector = journal.collector();
        for (initially_dirty, schedule_callback) in [(true, false), (false, true)] {
            // Keep the throttle closed without depending on short wall-clock deadlines.
            let window = cx
                .app
                .borrow_mut()
                .open_window(
                    WindowOptions {
                        inactive_frame_interval: Some(Duration::from_secs(3600)),
                        ..Default::default()
                    },
                    |_, cx| cx.new(|_| EmptyView),
                )
                .expect("open inactive test window");
            let platform_window = cx.test_window(window.into());
            platform_window.simulate_active_status_change(false);
            platform_window.simulate_frame_request(RequestFrameOptions::default());
            let callback_ran = Rc::new(Cell::new(false));
            let draws_before = window
                .update(cx, |_, window, _| {
                    let draws_before = window
                        .frame_duration_snapshot()
                        .draw_duration_histogram
                        .len();
                    if initially_dirty {
                        window.refresh();
                    }
                    if schedule_callback {
                        window.on_next_frame({
                            let callback_ran = callback_ran.clone();
                            move |window, _| {
                                callback_ran.set(true);
                                window.refresh();
                            }
                        });
                    }
                    draws_before
                })
                .expect("schedule throttled frame");
            // Skips only seal retained work, so give the throttled skip some.
            let input_at = Instant::now();
            journal::record_input(journal::InputTiming {
                kind: "test",
                start: input_at,
                end: input_at,
                caused_invalidation: false,
            });
            collector.collect_unseen();
            let wakes_before = platform_window.frame_wake_count();
            platform_window.simulate_frame_request(RequestFrameOptions {
                signal_at: Some(Instant::now()),
                ..Default::default()
            });
            window
                .update(cx, |_, window, _| {
                    assert_eq!(
                        window
                            .frame_duration_snapshot()
                            .draw_duration_histogram
                            .len(),
                        draws_before,
                    );
                })
                .expect("inspect deferred frame");
            assert!(!callback_ran.get());
            assert!(platform_window.frame_scheduled());
            assert!(platform_window.frame_wake_count() > wakes_before);
            assert!(collector.collect_unseen().entries.iter().any(|entry| {
                matches!(
                    entry,
                    ForegroundJournalEntry::Boundary(IntervalBoundary::FrameSkipped(skipped))
                        if skipped.window_id == window.window_id()
                            && skipped.reason == FrameSkipReason::InactiveFrameRateLimit
                )
            }));
            platform_window.simulate_frame_request(RequestFrameOptions {
                signal_at: Some(Instant::now()),
                require_presentation: true,
                ..Default::default()
            });
            window
                .update(cx, |_, window, _| {
                    assert_eq!(
                        window
                            .frame_duration_snapshot()
                            .draw_duration_histogram
                            .len(),
                        draws_before + 1,
                    );
                })
                .expect("inspect presented frame");
            assert_eq!(callback_ran.get(), schedule_callback);
        }
    }

    /// Visibility transitions reach observers exactly once each, with the new
    /// state already stored on the window, and never wake the platform for a
    /// frame: the platform requests one itself when it resumes presenting.
    #[gpui::test]
    fn test_window_visibility(cx: &mut TestAppContext) {
        use crate::WindowVisibility;

        let window = cx.add_window(|_, _| EmptyView);
        let observed = Rc::new(RefCell::new(Vec::new()));
        let _subscription = window
            .update(cx, {
                let observed = observed.clone();
                move |_, window, _| {
                    assert_eq!(window.visibility(), WindowVisibility::Visible);
                    assert!(window.is_visible());
                    window.observe_window_visibility(move |visibility, window, _| {
                        assert_eq!(window.visibility(), visibility);
                        observed.borrow_mut().push(visibility);
                    })
                }
            })
            .unwrap();
        let test_window = cx.test_window(window.into());
        let frame_wake_count = test_window.frame_wake_count();

        test_window.simulate_visibility_change(WindowVisibility::Hidden);
        assert_eq!(*observed.borrow(), [WindowVisibility::Hidden]);
        window
            .update(cx, |_, window, _| assert!(!window.is_visible()))
            .unwrap();

        // Platforms may report the same state again; observers only see changes.
        test_window.simulate_visibility_change(WindowVisibility::Hidden);
        assert_eq!(observed.borrow().len(), 1);

        test_window.simulate_visibility_change(WindowVisibility::Visible);
        assert_eq!(
            *observed.borrow(),
            [WindowVisibility::Hidden, WindowVisibility::Visible]
        );
        window
            .update(cx, |_, window, _| assert!(window.is_visible()))
            .unwrap();
        assert_eq!(test_window.frame_wake_count(), frame_wake_count);
    }

    /// App learns display state from the platform's display notifications,
    /// and a window from the platform's report of which display it is on.
    #[gpui::test]
    fn test_display_tracking(cx: &mut TestAppContext) {
        use crate::{DisplayChanges, DisplayEvent, DisplayId, Subscription};

        let sixty_hertz = Duration::from_secs(1) / 60;
        let one_hundred_twenty_hertz = Duration::from_secs(1) / 120;
        let one_hundred_forty_four_hertz = Duration::from_secs(1) / 144;

        let display_events = Rc::new(RefCell::new(Vec::new()));
        let _display_subscription = cx.update({
            let display_events = display_events.clone();
            move |cx| cx.observe_displays(move |event, _| display_events.borrow_mut().push(event))
        });

        let window = cx.add_window(|window, cx| DisplayTracker {
            refresh_intervals: Vec::new(),
            _subscription: cx.observe_window_display(
                window,
                |tracker: &mut DisplayTracker, window, cx| {
                    tracker.refresh_intervals.push(window.refresh_interval(cx));
                },
            ),
        });
        let window_notifications = Rc::new(RefCell::new(Vec::new()));
        let _window_subscription = window
            .update(cx, {
                let window_notifications = window_notifications.clone();
                move |_, window, cx| {
                    assert_eq!(window.refresh_interval(cx), Some(sixty_hertz));
                    window.observe_window_display(move |window, cx| {
                        window_notifications
                            .borrow_mut()
                            .push((window.display_id, window.refresh_interval(cx)));
                    })
                }
            })
            .unwrap();
        let test_window = cx.test_window(window.into());

        // The window may hear that it moved before App hears the display was
        // connected. App learns about the display before the window's
        // observers run, and the platform's later notification changes
        // nothing.
        cx.test_platform()
            .connect_display(DisplayId(2), Some(one_hundred_twenty_hertz));
        test_window.simulate_move_to_display(DisplayId(2));
        assert_eq!(
            window_notifications.take(),
            [(Some(DisplayId(2)), Some(one_hundred_twenty_hertz))]
        );
        assert_eq!(display_events.take(), [DisplayEvent::Added(DisplayId(2))]);
        cx.simulate_display_refresh_interval_change(DisplayId(2), Some(one_hundred_twenty_hertz));
        assert!(window_notifications.borrow().is_empty());

        // Platforms may report a move that isn't one.
        test_window.simulate_move_to_display(DisplayId(2));
        assert!(window_notifications.borrow().is_empty());

        cx.simulate_display_refresh_interval_change(
            DisplayId(2),
            Some(one_hundred_forty_four_hertz),
        );
        assert_eq!(
            window_notifications.take(),
            [(Some(DisplayId(2)), Some(one_hundred_forty_four_hertz))]
        );

        // Changes to a display the window isn't on don't notify it.
        cx.simulate_display_refresh_interval_change(DisplayId(1), Some(one_hundred_twenty_hertz));
        cx.simulate_display_removed(DisplayId(1));
        assert!(window_notifications.borrow().is_empty());

        assert_eq!(
            display_events.take(),
            [
                DisplayEvent::Changed {
                    id: DisplayId(2),
                    changes: DisplayChanges::REFRESH_INTERVAL,
                },
                DisplayEvent::Changed {
                    id: DisplayId(1),
                    changes: DisplayChanges::REFRESH_INTERVAL,
                },
                DisplayEvent::Removed(DisplayId(1)),
            ]
        );
        window
            .update(cx, |tracker, _, _| {
                assert_eq!(
                    tracker.refresh_intervals,
                    [
                        Some(one_hundred_twenty_hertz),
                        Some(one_hundred_forty_four_hertz)
                    ]
                );
            })
            .unwrap();

        struct DisplayTracker {
            refresh_intervals: Vec<Option<Duration>>,
            _subscription: Subscription,
        }

        impl Render for DisplayTracker {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                Empty
            }
        }
    }

    #[gpui::test]
    fn test_fully_visible_bounds_preserve_layout_viewport(cx: &mut TestAppContext) {
        let window = cx.add_window(|_, _| EmptyView);
        let mut platform_window = cx.test_window(window.into());
        platform_window.simulate_resize(size(px(400.), px(800.)));
        window
            .update(cx, |_, window, _| {
                assert_eq!(
                    window.visual_viewport_bounds(),
                    Bounds::new(Point::default(), size(px(400.), px(800.)))
                );
                assert_eq!(
                    window.fully_visible_bounds(),
                    window.visual_viewport_bounds()
                );
            })
            .unwrap();

        platform_window.simulate_frame_request(RequestFrameOptions::default());
        let wakes = platform_window.frame_wake_count();
        let visual_bounds = Bounds::new(point(px(10.), px(40.)), size(px(380.), px(460.)));
        platform_window.simulate_visual_viewport_change(visual_bounds);
        assert!(platform_window.frame_wake_count() > wakes);
        platform_window.simulate_frame_request(RequestFrameOptions::default());
        let wakes = platform_window.frame_wake_count();
        let insets = crate::WindowInsets {
            safe_area: crate::Edges {
                top: px(60.),
                right: px(20.),
                bottom: px(30.),
                left: px(-10.),
            },
            ime: crate::Edges {
                bottom: px(350.),
                ..Default::default()
            },
            ..Default::default()
        };
        platform_window.simulate_insets_change(insets.clone());
        assert!(platform_window.frame_wake_count() > wakes);
        window
            .update(cx, |_, window, cx| {
                let focus = cx.focus_handle();
                window.focus(&focus, cx);
                assert_eq!(window.insets(), insets);
                assert_eq!(window.viewport_size(), size(px(400.), px(800.)));
                assert_eq!(window.visual_viewport_bounds(), visual_bounds);
                assert_eq!(
                    window.fully_visible_bounds(),
                    Bounds::new(point(px(10.), px(60.)), size(px(370.), px(390.)))
                );
                window.request_virtual_keyboard();
                window.dismiss_virtual_keyboard();
                assert!(focus.is_focused(window));
                assert_eq!(window.viewport_size(), size(px(400.), px(800.)));
            })
            .unwrap();
        assert_eq!(platform_window.virtual_keyboard_requests(), 1);
        assert_eq!(platform_window.virtual_keyboard_dismissals(), 1);

        platform_window.simulate_insets_change(crate::WindowInsets {
            safe_area: crate::Edges {
                top: px(900.),
                left: px(500.),
                ..Default::default()
            },
            ..Default::default()
        });
        window
            .update(cx, |_, window, _| {
                assert_eq!(
                    window.fully_visible_bounds().size,
                    size(Pixels::ZERO, Pixels::ZERO)
                );
            })
            .unwrap();

        // Some backends update geometry snapshots without delivering inset callbacks.
        use crate::PlatformWindow as _;
        platform_window.on_insets_changed(Box::new(|_| {}));
        platform_window.simulate_insets_change(crate::WindowInsets::default());
        window
            .update(cx, |_, window, _| {
                assert_eq!(window.insets(), crate::WindowInsets::default());
            })
            .unwrap();
    }

    #[test]
    fn frame_throttle_tracks_display_refreshes() {
        let start = super::Instant::now();
        for (elapsed, interval) in [
            (Duration::from_micros(16_666), Duration::from_micros(16_667)),
            (Duration::from_micros(33_332), Duration::from_micros(33_333)),
        ] {
            let mut pacer = super::FramePacer::default();
            assert!(!pacer.should_defer(start, Some(interval)));
            assert!(pacer.should_defer(start + elapsed / 2, Some(interval)));
            assert!(!pacer.should_defer(start + elapsed, Some(interval)));
        }
    }

    #[test]
    fn frame_throttle_takes_every_second_tick_however_unevenly_they_come() {
        let start = super::Instant::now();
        for (hz, every) in [(60., 2), (120., 4)] {
            let mut pacer = super::FramePacer::default();
            let shown: Vec<usize> = (0..200)
                .filter(|i| {
                    let late = [3.4, 0.2, 1.9, 0.1, 2.8, 0.6, 3.1][i % 7];
                    let at = start + Duration::from_secs_f64(*i as f64 / hz + late / 1e3);
                    !pacer.should_defer(at, Some(Duration::from_micros(33_333)))
                })
                .collect();
            assert!(shown.windows(2).all(|w| w[1] - w[0] == every), "{hz}: {shown:?}");
        }
    }

    #[test]
    fn frame_throttle_preserves_cadence_without_catching_up_after_stalls() {
        let start = super::Instant::now();
        let interval = Duration::from_micros(33_333);
        let mut pacer = super::FramePacer::default();
        assert!(!pacer.should_defer(start, Some(interval)));
        let delayed_frame = start + interval + Duration::from_millis(5);
        assert!(!pacer.should_defer(delayed_frame, Some(interval)));
        assert!(pacer.should_defer(start + interval + interval / 2, Some(interval)));
        assert!(!pacer.should_defer(start + interval * 2, Some(interval)));

        // Even a stall just short of another full interval must not cause a burst.
        let after_stall = start + interval * 4 - Duration::from_millis(1);
        assert!(!pacer.should_defer(after_stall, Some(interval)));
        assert!(pacer.should_defer(after_stall + interval / 2, Some(interval)));
        assert!(!pacer.should_defer(after_stall + interval, Some(interval)));
        // Mandatory presentation bypasses the limit and establishes a fresh cadence.
        let mandatory_frame = after_stall + interval + Duration::from_millis(2);
        assert!(!pacer.should_defer(mandatory_frame, None));
        assert!(pacer.should_defer(mandatory_frame + interval / 2, Some(interval)));
    }

    #[test]
    fn power_modes_preserve_frame_limits() {
        let options = WindowOptions::default();
        for (power_mode, active_interval, thermal_interval) in [
            (
                crate::PowerMode::LowPower,
                Some(Duration::from_micros(33_333)),
                Duration::from_micros(33_333),
            ),
            (
                crate::PowerMode::Unknown,
                None,
                Duration::from_micros(16_667),
            ),
            (
                crate::PowerMode::Balanced,
                None,
                Duration::from_micros(16_667),
            ),
            (
                crate::PowerMode::HighPower,
                None,
                Duration::from_micros(16_667),
            ),
        ] {
            assert_eq!(
                super::minimum_frame_interval(
                    true,
                    false,
                    options.inactive_frame_interval,
                    options.low_power_frame_interval,
                    options.thermal_frame_interval,
                    ThermalState::Nominal,
                    power_mode,
                ),
                active_interval,
            );
            assert_eq!(
                super::minimum_frame_interval(
                    true,
                    false,
                    options.inactive_frame_interval,
                    options.low_power_frame_interval,
                    options.thermal_frame_interval,
                    ThermalState::Serious,
                    power_mode,
                ),
                Some(thermal_interval),
            );
        }
    }

    #[test]
    fn frame_limits_combine_enabled_intervals() {
        let short = Some(Duration::from_millis(10));
        let long = Some(Duration::from_millis(100));
        for (inactive, low_power, thermal, expected) in [
            (long, short, short, long),
            (short, long, short, long),
            (short, short, long, long),
            (long, None, None, long),
            (None, long, None, long),
            (None, None, long, long),
            (None, None, None, None),
        ] {
            assert_eq!(
                super::minimum_frame_interval(
                    true,
                    true,
                    inactive,
                    low_power,
                    thermal,
                    ThermalState::Critical,
                    crate::PowerMode::LowPower,
                ),
                expected,
            );
        }
        assert_eq!(
            super::minimum_frame_interval(
                false,
                true,
                long,
                long,
                long,
                ThermalState::Critical,
                crate::PowerMode::LowPower,
            ),
            None,
        );
    }

    struct EmptyView;

    impl Render for EmptyView {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            div()
        }
    }

    struct OpensWindowOnPaint {
        opened: Rc<Cell<bool>>,
    }

    impl Render for OpensWindowOnPaint {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            let opened = self.opened.clone();
            div()
                .size_full()
                .child(canvas(
                    |_, _, _| {},
                    move |_, _, _window, cx| {
                        if !opened.replace(true) {
                            cx.open_window(WindowOptions::default(), |_, cx| cx.new(|_| EmptyView))
                                .unwrap();
                        }
                    },
                ))
                // Siblings painted after the canvas: their elements were
                // allocated in the arena before the nested draw, so they detect
                // a mid-draw arena clear when painted afterwards.
                .child(div().child("after"))
        }
    }

    /// Opening a window synchronously draws it and requests an element arena
    /// clear. When that happens from within another window's draw (here: from
    /// an element's paint), the clear must be deferred until the outer draw
    /// finishes, or the outer draw's arena-allocated elements would be freed
    /// out from under it.
    #[test]
    fn test_window_opened_during_draw_defers_arena_clear() {
        let mut cx = TestAppContext::single();

        let opened = Rc::new(Cell::new(false));
        // add_window draws once, which runs the nested open_window mid-draw.
        let window = cx.add_window({
            let opened = opened.clone();
            move |_, _| OpensWindowOnPaint { opened }
        });

        assert!(opened.get());
        assert_eq!(cx.windows().len(), 2);

        // The deferred clear must actually run once the outer draw unwinds:
        // subsequent draws of both windows work against a fresh arena.
        cx.update_window(window.into(), |_, window, cx| window.draw(cx).clear(cx))
            .unwrap();
    }

    #[test]
    fn test_scale_factor_change_preserves_bounds_and_survives_resize() {
        let mut cx = TestAppContext::single();
        let window = cx.add_window(|_, _| EmptyView);
        let handle: AnyWindowHandle = window.into();
        let window_state = |cx: &mut TestAppContext| {
            cx.update_window(handle, |_, window, _| {
                (
                    window.scale_factor(),
                    window.bounds(),
                    window.viewport_size(),
                )
            })
            .unwrap()
        };

        let (scale_factor, mut expected_bounds, _) = window_state(&mut cx);
        assert_eq!(scale_factor, 2.0);

        for (scale_factor, resized_size) in [
            (1.0, size(px(800.), px(600.))),
            (1.25, size(px(640.), px(480.))),
            (2.0, size(px(1024.), px(768.))),
        ] {
            cx.simulate_window_scale_factor_change(handle, scale_factor);
            assert_eq!(
                window_state(&mut cx),
                (scale_factor, expected_bounds, expected_bounds.size)
            );

            cx.simulate_window_resize(handle, resized_size);
            expected_bounds.size = resized_size;
            assert_eq!(
                window_state(&mut cx),
                (scale_factor, expected_bounds, resized_size)
            );
        }
    }

    /// Platforms that stop requesting frames for idle windows (currently web)
    /// rely on the frame waker firing whenever frame demand arises; a demand
    /// source that skips the waker shows up there as a window that silently
    /// stops repainting until unrelated activity wakes it.
    #[gpui::test]
    fn test_frame_waker_fires_on_frame_demand(cx: &mut TestAppContext) {
        let window = cx.add_window(|_, _| EmptyView);
        let test_window = cx.test_window(window.into());
        // This test exercises idle wakeups, not the inactive-window frame limit.
        test_window.simulate_active_status_change(true);

        // Windows start dirty, and that can predate waker installation;
        // installing the waker must deliver the pending wake or the first
        // frame would never be requested.
        assert!(
            test_window.frame_wake_count() >= 1,
            "opening a window must wake the frame source for the initial frame"
        );

        // Serve outstanding demand (present the frame drawn by `add_window`).
        test_window.simulate_frame_request(RequestFrameOptions::default());

        // An idle window must not wake on clean frames or plain updates, or
        // the frame source could never stop.
        let baseline = test_window.frame_wake_count();
        test_window.simulate_frame_request(RequestFrameOptions::default());
        window.update(cx, |_, _, _| {}).unwrap();
        assert_eq!(
            test_window.frame_wake_count(),
            baseline,
            "clean frames and non-notifying updates must not wake the frame source"
        );

        // Notifying a view in an idle window is the core demand signal.
        window.update(cx, |_, _, cx| cx.notify()).unwrap();
        assert!(
            test_window.frame_wake_count() > baseline,
            "notifying a view in an idle window must wake the frame source"
        );

        // Serving that demand returns to idle without further wakes.
        test_window.simulate_frame_request(RequestFrameOptions::default());
        let baseline = test_window.frame_wake_count();
        test_window.simulate_frame_request(RequestFrameOptions::default());
        assert_eq!(
            test_window.frame_wake_count(),
            baseline,
            "serving demand must return the window to idle"
        );

        // Next-frame callbacks create demand without dirtying the window.
        window
            .update(cx, |_, window, _| window.on_next_frame(|_, _| {}))
            .unwrap();
        assert!(
            test_window.frame_wake_count() > baseline,
            "scheduling a next-frame callback in an idle window must wake the frame source"
        );
    }

    /// A frame request that arrives while next-frame callbacks are pending
    /// must never strand them: either the frame runs them, or (when the
    /// inactive-window frame-rate throttle defers the frame) the waker fires
    /// so another request is delivered.
    #[gpui::test]
    fn test_pending_next_frame_callbacks_are_not_stranded(cx: &mut TestAppContext) {
        let window = cx.add_window(|_, _| EmptyView);
        let test_window = cx.test_window(window.into());
        // Establish a recent last-frame time so the inactive-window throttle
        // can engage on the next request.
        test_window.simulate_frame_request(RequestFrameOptions::default());

        let callback_ran = Rc::new(Cell::new(false));
        window
            .update(cx, {
                let callback_ran = callback_ran.clone();
                move |_, window, _| {
                    window.on_next_frame(move |_, _| callback_ran.set(true));
                }
            })
            .unwrap();

        let baseline = test_window.frame_wake_count();
        test_window.simulate_frame_request(RequestFrameOptions::default());
        // The test window is inactive, so this request throttles to ~30fps
        // when it lands within the throttle interval of the previous frame
        // (the common case here, but timing-dependent): the callback is
        // deferred and the waker must re-arm the frame source. On a slow run
        // the request instead lands outside the interval and runs the
        // callback directly.
        assert!(
            test_window.frame_wake_count() > baseline || callback_ran.get(),
            "a frame request with pending next-frame callbacks must either run them or re-arm the frame source"
        );
    }

    #[gpui::test]
    fn test_window_reports_no_raw_handle_instead_of_panicking(cx: &mut TestAppContext) {
        use raw_window_handle::{HandleError, HasDisplayHandle as _, HasWindowHandle as _};

        let window = cx.add_window(|_, _| EmptyView);
        window
            .update(cx, |_, window, _| {
                assert!(matches!(
                    window.window_handle(),
                    Err(HandleError::NotSupported)
                ));
                assert!(matches!(
                    window.display_handle(),
                    Err(HandleError::NotSupported)
                ));
            })
            .unwrap();
    }

    #[gpui::test]
    fn test_appearance_change_runs_after_app_update(cx: &mut TestAppContext) {
        let window = cx.add_window(|_, _| EmptyView);
        let observed_appearance = Rc::new(Cell::new(None));
        let _subscription = window
            .update(cx, {
                let observed_appearance = observed_appearance.clone();
                move |_, window, _| {
                    window.observe_window_appearance(move |window, _| {
                        observed_appearance.set(Some(window.appearance()));
                    })
                }
            })
            .unwrap();
        let test_window = cx.test_window(window.into());

        cx.update(|_| {
            test_window.simulate_appearance_change(WindowAppearance::Dark);
            assert_eq!(observed_appearance.get(), None);
        });
        cx.run_until_parked();

        assert_eq!(observed_appearance.get(), Some(WindowAppearance::Dark));
    }

    #[gpui::test]
    fn queued_frame_callback_wakes_a_parked_render_loop(cx: &mut TestAppContext) {
        let window = cx.add_window(|_, _| Empty);
        let test_window = cx.test_window(window.into());

        assert!(test_window.simulate_scheduled_frame());
        assert!(test_window.simulate_scheduled_frame());
        assert!(!test_window.frame_scheduled());

        cx.update_window(window.into(), |_, window, _| {
            window.active.set(true);
            window.on_next_frame(|_, _| {});
        })
        .unwrap();
        assert!(
            test_window.frame_scheduled(),
            "queuing work on a parked window must wake the render loop"
        );

        assert!(test_window.simulate_scheduled_frame());
        assert!(
            test_window.frame_scheduled(),
            "presenting the frame must await one compositor callback"
        );
        assert!(test_window.simulate_scheduled_frame());
        assert!(!test_window.frame_scheduled());
    }

    #[gpui::test]
    fn pending_presentation_wakes_a_parked_render_loop(cx: &mut TestAppContext) {
        let window = cx.add_window(|_, _| Empty);
        let test_window = cx.test_window(window.into());

        assert!(test_window.simulate_scheduled_frame());
        assert!(test_window.simulate_scheduled_frame());
        assert!(!test_window.frame_scheduled());

        cx.update_window(window.into(), |_, window, cx| window.draw(cx).clear(cx))
            .unwrap();

        assert!(
            test_window.frame_scheduled(),
            "a rendered scene awaiting presentation must wake the render loop"
        );
    }

    #[gpui::test]
    fn callback_queued_during_a_frame_requests_a_follow_up(cx: &mut TestAppContext) {
        let window = cx.add_window(|_, _| Empty);
        let test_window = cx.test_window(window.into());

        let callback_ran = Rc::new(Cell::new(false));
        cx.update_window(window.into(), |_, window, _| {
            // Inactive windows are frame-rate throttled, which would defer the
            // ticks this test drives manually.
            window.active.set(true);
            let callback_ran = callback_ran.clone();
            window.on_next_frame(move |window, _| {
                window.on_next_frame(move |_, _| callback_ran.set(true));
            });
        })
        .unwrap();

        assert!(test_window.simulate_scheduled_frame());
        assert!(!callback_ran.get());
        assert!(
            test_window.frame_scheduled(),
            "a callback queued mid-frame must schedule a follow-up before the loop parks"
        );

        assert!(test_window.simulate_scheduled_frame());
        assert!(callback_ran.get());
    }

    struct RootView {
        explicit_size: bool,
        child_bounds: Rc<Cell<Bounds<Pixels>>>,
    }

    impl Render for RootView {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let child_bounds = self.child_bounds.clone();
            let root = div().flex().flex_col().child(
                canvas(
                    move |bounds, _, _| child_bounds.set(bounds),
                    |_, _, _, _| {},
                )
                .size_full(),
            );
            if self.explicit_size {
                root.w(px(300.)).h(px(200.))
            } else {
                root
            }
        }
    }

    #[test]
    fn auto_sized_window_root_fills_the_window() {
        let mut cx = TestAppContext::single();
        let child_bounds = Rc::new(Cell::new(Bounds::default()));
        let window = cx.add_window({
            let child_bounds = child_bounds.clone();
            move |_, _| RootView {
                explicit_size: false,
                child_bounds,
            }
        });

        let viewport_size = cx
            .update_window(window.into(), |_, window, cx| {
                window.draw(cx).clear(cx);
                window.viewport_size()
            })
            .unwrap();

        assert_eq!(child_bounds.get().size, viewport_size);
    }

    #[test]
    fn explicitly_sized_window_root_keeps_its_size() {
        let mut cx = TestAppContext::single();
        let child_bounds = Rc::new(Cell::new(Bounds::default()));
        let window = cx.add_window({
            let child_bounds = child_bounds.clone();
            move |_, _| RootView {
                explicit_size: true,
                child_bounds,
            }
        });

        cx.update_window(window.into(), |_, window, cx| {
            window.draw(cx).clear(cx);
        })
        .unwrap();

        assert_eq!(child_bounds.get().size, size(px(300.), px(200.)));
    }

    struct FileDragView {
        path: PathBuf,
        observed_drag_moves: Rc<RefCell<Vec<Point<Pixels>>>>,
        observed_drops: Rc<RefCell<Vec<PathBuf>>>,
    }

    struct FileDropExitView(Rc<Cell<usize>>);

    impl Render for FileDropExitView {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().size_full().on_file_drop_exit({
                let observed_file_drop_exit = self.0.clone();
                move |_, _, _| observed_file_drop_exit.set(observed_file_drop_exit.get() + 1)
            })
        }
    }

    impl Render for FileDragView {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .id("file-drag")
                .size_full()
                .on_drag(self.path.clone(), |_, _, _, cx| cx.new(|_| Empty))
                .external_drag_payload(|path: &PathBuf, _, _| {
                    Some(ExternalDragPayload::Files(FileDragPaths::new([(
                        path.clone(),
                        true,
                    )])))
                })
                .on_drag_move({
                    let observed_drag_moves = self.observed_drag_moves.clone();
                    move |event: &DragMoveEvent<PathBuf>, _, _| {
                        observed_drag_moves.borrow_mut().push(event.event.position);
                    }
                })
                .on_drop({
                    let observed_drops = self.observed_drops.clone();
                    move |path: &PathBuf, _, _| observed_drops.borrow_mut().push(path.clone())
                })
        }
    }

    #[gpui::test]
    fn file_drag_is_promoted_once_and_restored_in_source_window(cx: &mut TestAppContext) {
        struct Drag {
            window: AnyWindowHandle,
            observed_drag_moves: Rc<RefCell<Vec<Point<Pixels>>>>,
            observed_drops: Rc<RefCell<Vec<PathBuf>>>,
        }

        fn start_drag(cx: &mut TestAppContext, path: PathBuf, platform_result: bool) -> Drag {
            let observed_drag_moves = Rc::new(RefCell::new(Vec::new()));
            let observed_drops = Rc::new(RefCell::new(Vec::new()));
            let window: AnyWindowHandle = cx
                .add_window({
                    let observed_drag_moves = observed_drag_moves.clone();
                    let observed_drops = observed_drops.clone();
                    move |_, _| FileDragView {
                        path,
                        observed_drag_moves,
                        observed_drops,
                    }
                })
                .into();
            cx.test_window(window)
                .set_start_external_drag_result(platform_result);

            let update_result = cx.update_window(window, |_, window, cx| {
                window.draw(cx).clear(cx);
                window.dispatch_event(
                    MouseDownEvent {
                        position: point(px(10.), px(10.)),
                        button: MouseButton::Left,
                        modifiers: Default::default(),
                        click_count: 1,
                        first_mouse: false,
                    }
                    .to_platform_input(),
                    cx,
                );
                window.dispatch_event(
                    MouseMoveEvent {
                        position: point(px(20.), px(20.)),
                        pressed_button: Some(MouseButton::Left),
                        modifiers: Default::default(),
                    }
                    .to_platform_input(),
                    cx,
                );
                assert!(cx.active_drag.is_some());
            });
            assert!(
                update_result.is_ok(),
                "failed to start drag: {update_result:?}"
            );

            assert!(cx.test_window(window).external_drag_files().is_empty());
            Drag {
                window,
                observed_drag_moves,
                observed_drops,
            }
        }

        let successful_path = PathBuf::from("/tmp/successful-drag");
        let successful = start_drag(cx, successful_path.clone(), true);
        let outside_position = point(px(-1.), px(20.));
        let update_result = cx.update_window(successful.window, |_, window, cx| {
            window.dispatch_event(
                MouseMoveEvent {
                    position: outside_position,
                    pressed_button: Some(MouseButton::Left),
                    modifiers: Default::default(),
                }
                .to_platform_input(),
                cx,
            );
            assert!(cx.active_drag.is_none());
        });
        assert!(
            update_result.is_ok(),
            "failed to promote drag: {update_result:?}"
        );
        assert_eq!(
            cx.test_window(successful.window).external_drag_files(),
            [(successful_path.clone(), true)]
        );
        // Views must still see the move that leaves the window, otherwise they never learn to tear
        // down the drag state they built up while the pointer was inside.
        assert_eq!(
            successful.observed_drag_moves.borrow().last(),
            Some(&outside_position)
        );

        let first_destination_exit_count = Rc::new(Cell::new(0));
        let first_destination: AnyWindowHandle = cx
            .add_window({
                let first_destination_exit_count = first_destination_exit_count.clone();
                move |_, _| FileDropExitView(first_destination_exit_count)
            })
            .into();
        let second_destination_exit_count = Rc::new(Cell::new(0));
        let second_destination: AnyWindowHandle = cx
            .add_window({
                let second_destination_exit_count = second_destination_exit_count.clone();
                move |_, _| FileDropExitView(second_destination_exit_count)
            })
            .into();
        let reentry_position = point(px(30.), px(30.));
        let external_paths = || ExternalPaths([successful_path.clone()].into_iter().collect());
        let update_result = cx.update_window(first_destination, |_, window, cx| {
            window.draw(cx).clear(cx);
            window.dispatch_event(
                FileDropEvent::Entered {
                    position: reentry_position,
                    paths: external_paths(),
                }
                .to_platform_input(),
                cx,
            );
            assert!(
                cx.active_drag
                    .as_ref()
                    .is_some_and(|drag| drag.value.downcast_ref::<ExternalPaths>().is_some())
            );
            window.dispatch_event(FileDropEvent::Exited.to_platform_input(), cx);
            assert!(cx.active_drag.is_none());
            assert_eq!(first_destination_exit_count.get(), 1);
            assert_eq!(second_destination_exit_count.get(), 0);
        });
        assert!(
            update_result.is_ok(),
            "failed to handle drag in first destination window: {update_result:?}"
        );

        let update_result = cx.update_window(second_destination, |_, window, cx| {
            window.draw(cx).clear(cx);
            window.dispatch_event(
                PlatformInput::KeyDown(KeyDownEvent {
                    keystroke: Keystroke::parse("down").expect("valid keystroke"),
                    is_held: false,
                    prefer_character_input: false,
                }),
                cx,
            );
            window.dispatch_event(
                FileDropEvent::Entered {
                    position: reentry_position,
                    paths: external_paths(),
                }
                .to_platform_input(),
                cx,
            );
            assert!(
                cx.active_drag
                    .as_ref()
                    .is_some_and(|drag| drag.value.downcast_ref::<ExternalPaths>().is_some())
            );
            assert_eq!(first_destination_exit_count.get(), 1);
            assert_eq!(second_destination_exit_count.get(), 0);

            window.dispatch_event(FileDropEvent::Exited.to_platform_input(), cx);
            assert!(cx.active_drag.is_none());
            assert_eq!(first_destination_exit_count.get(), 1);
            assert_eq!(second_destination_exit_count.get(), 1);
        });
        assert!(
            update_result.is_ok(),
            "failed to handle drag in second destination window: {update_result:?}"
        );

        let update_result = cx.update_window(successful.window, |_, window, cx| {
            window.dispatch_event(
                FileDropEvent::Entered {
                    position: reentry_position,
                    paths: external_paths(),
                }
                .to_platform_input(),
                cx,
            );
            assert!(
                cx.active_drag
                    .as_ref()
                    .is_some_and(|drag| drag.value.downcast_ref::<PathBuf>().is_some())
            );
            assert_eq!(
                successful.observed_drag_moves.borrow().last(),
                Some(&reentry_position)
            );

            window.dispatch_event(FileDropEvent::Exited.to_platform_input(), cx);
            assert!(cx.active_drag.is_none());

            window.dispatch_event(
                FileDropEvent::Entered {
                    position: reentry_position,
                    paths: external_paths(),
                }
                .to_platform_input(),
                cx,
            );
            assert!(
                cx.active_drag
                    .as_ref()
                    .is_some_and(|drag| drag.value.downcast_ref::<PathBuf>().is_some())
            );

            window.dispatch_event(
                FileDropEvent::Submit {
                    position: reentry_position,
                }
                .to_platform_input(),
                cx,
            );
            assert_eq!(
                successful.observed_drops.borrow().as_slice(),
                std::slice::from_ref(&successful_path)
            );
            assert!(cx.active_drag.is_none());

            window.dispatch_event(FileDropEvent::Exited.to_platform_input(), cx);
            assert!(cx.active_drag.is_none());
            window.dispatch_event(FileDropEvent::Ended.to_platform_input(), cx);
            assert!(cx.active_drag.is_none());

            window.dispatch_event(
                FileDropEvent::Entered {
                    position: reentry_position,
                    paths: external_paths(),
                }
                .to_platform_input(),
                cx,
            );
            assert!(
                cx.active_drag
                    .as_ref()
                    .is_some_and(|drag| drag.value.downcast_ref::<ExternalPaths>().is_some())
            );
            window.dispatch_event(FileDropEvent::Exited.to_platform_input(), cx);
        });
        assert!(
            update_result.is_ok(),
            "failed to restore drag in source window: {update_result:?}"
        );

        let cancelled_path = PathBuf::from("/tmp/cancelled-drag");
        let cancelled = start_drag(cx, cancelled_path.clone(), true);
        let update_result = cx.update_window(cancelled.window, |_, window, cx| {
            window.dispatch_event(
                MouseMoveEvent {
                    position: outside_position,
                    pressed_button: Some(MouseButton::Left),
                    modifiers: Default::default(),
                }
                .to_platform_input(),
                cx,
            );
            assert!(cx.active_drag.is_none());

            window.dispatch_event(
                FileDropEvent::Entered {
                    position: reentry_position,
                    paths: ExternalPaths([cancelled_path].into_iter().collect()),
                }
                .to_platform_input(),
                cx,
            );
            assert!(
                cx.active_drag
                    .as_ref()
                    .is_some_and(|drag| drag.value.downcast_ref::<PathBuf>().is_some())
            );
            assert!(cx.stop_active_drag(window));
            assert!(cx.active_drag.is_none());
        });
        assert!(
            update_result.is_ok(),
            "failed to cancel restored drag: {update_result:?}"
        );
        assert!(!cx.update(|cx| cx.end_platform_drag(cancelled.window.window_id())));

        let removed_path = PathBuf::from("/tmp/removed-window-drag");
        let removed = start_drag(cx, removed_path, true);
        let removed_window_id = removed.window.window_id();
        let update_result = cx.update_window(removed.window, |_, window, cx| {
            window.dispatch_event(
                MouseMoveEvent {
                    position: outside_position,
                    pressed_button: Some(MouseButton::Left),
                    modifiers: Default::default(),
                }
                .to_platform_input(),
                cx,
            );
            assert!(cx.active_drag.is_none());
            window.remove_window();
        });
        assert!(
            update_result.is_ok(),
            "failed to remove drag source window: {update_result:?}"
        );
        assert!(!cx.update(|cx| cx.end_platform_drag(removed_window_id)));

        let failed_path = PathBuf::from("/tmp/failed-drag");
        let failed = start_drag(cx, failed_path.clone(), false);
        let update_result = cx.update_window(failed.window, |_, window, cx| {
            for x_position in [-1., -2.] {
                window.dispatch_event(
                    MouseMoveEvent {
                        position: point(px(x_position), px(20.)),
                        pressed_button: Some(MouseButton::Left),
                        modifiers: Default::default(),
                    }
                    .to_platform_input(),
                    cx,
                );
            }
            assert!(cx.active_drag.is_some());
        });
        assert!(
            update_result.is_ok(),
            "failed to retain drag after platform failure: {update_result:?}"
        );
        assert_eq!(
            cx.test_window(failed.window).external_drag_files(),
            [(failed_path, true)]
        );
    }

    struct FocusForwarder {
        a: FocusHandle,
        b: FocusHandle,
    }

    impl Render for FocusForwarder {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .child(div().w(px(50.)).h(px(50.)).track_focus(&self.a))
                .child(div().w(px(50.)).h(px(50.)).track_focus(&self.b))
        }
    }

    /// When a focus listener moves focus again (e.g. a dock forwarding focus to its
    /// active panel), the resulting focus events must be dispatched without waiting
    /// for an unrelated redraw of the window.
    #[gpui::test]
    fn test_focus_moved_by_focus_listener_is_dispatched(cx: &mut TestAppContext) {
        let b_focus_count = Rc::new(Cell::new(0));
        let window = cx.add_window({
            let b_focus_count = b_focus_count.clone();
            move |window, cx| {
                let a = cx.focus_handle();
                let b = cx.focus_handle();
                cx.on_focus(&a, window, |this: &mut FocusForwarder, window, cx| {
                    let b = this.b.clone();
                    window.focus(&b, cx);
                })
                .detach();
                cx.on_focus(&b, window, move |_, _, _| {
                    b_focus_count.set(b_focus_count.get() + 1);
                })
                .detach();
                FocusForwarder { a, b }
            }
        });

        window
            .update(cx, |_, window, _| window.activate_window())
            .unwrap();
        cx.executor().run_until_parked();

        window
            .update(cx, |this, window, cx| {
                let a = this.a.clone();
                window.focus(&a, cx);
            })
            .unwrap();
        cx.executor().run_until_parked();

        window
            .update(cx, |this, window, _| {
                assert!(this.b.is_focused(window));
            })
            .unwrap();
        assert_eq!(b_focus_count.get(), 1);
    }

    #[gpui::test]
    fn claimed_touch_drag_receives_movement_and_release(cx: &mut TestAppContext) {
        let events = Rc::new(RefCell::new(Vec::new()));
        let window = cx.add_window({
            let events = events.clone();
            move |_, _| TouchDragListener { events }
        });
        let touch = TouchId(1);

        dispatch_touch(window, cx, touch, TouchPhase::Started, 10.);
        dispatch_touch(window, cx, touch, TouchPhase::Moved, 30.);
        dispatch_touch(window, cx, touch, TouchPhase::Ended, 40.);

        assert_eq!(
            events.borrow().as_slice(),
            [
                (TouchPhase::Started, px(10.)),
                (TouchPhase::Moved, px(30.)),
                (TouchPhase::Ended, px(40.)),
            ]
        );
    }

    #[gpui::test]
    fn back_gesture_is_claimed_by_the_innermost_listener(cx: &mut TestAppContext) {
        let claims = Rc::new(RefCell::new(Vec::new()));
        let window = cx.add_window({
            let claims = claims.clone();
            move |_, _| BackListeners { claims }
        });
        let dispatch_back = |cx: &mut TestAppContext, x: f32| {
            window
                .update(cx, |_, window, cx| {
                    window
                        .dispatch_event(
                            BackGestureEvent {
                                phase: BackGesturePhase::Started,
                                start_position: point(px(x), px(10.)),
                                progress: 0.,
                            }
                            .to_platform_input(),
                            cx,
                        )
                        .default_prevented
                })
                .unwrap()
        };
        assert!(dispatch_back(cx, 10.));
        assert!(dispatch_back(cx, 80.));
        assert!(!dispatch_back(cx, 150.));
        assert_eq!(claims.borrow().as_slice(), ["inner", "outer"]);
    }

    struct BackListeners {
        claims: Rc<RefCell<Vec<&'static str>>>,
    }

    impl Render for BackListeners {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            let claim = |name: &'static str| {
                let claims = self.claims.clone();
                move |_: &BackGestureEvent, _: &mut Window, _: &mut crate::App| {
                    claims.borrow_mut().push(name)
                }
            };
            div().size_full().child(
                div()
                    .w(px(100.))
                    .h_full()
                    .on_back_gesture(claim("outer"))
                    .child(div().w(px(50.)).h_full().on_back_gesture(claim("inner"))),
            )
        }
    }

    struct TouchDragListener {
        events: Rc<RefCell<Vec<(TouchPhase, Pixels)>>>,
    }

    impl Render for TouchDragListener {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            let events = self.events.clone();
            canvas(
                |_, _, _| {},
                move |_, _, window, _| {
                    window.on_mouse_event(move |event: &TouchDragEvent, phase, window, _cx| {
                        if phase != DispatchPhase::Bubble {
                            return;
                        }
                        events.borrow_mut().push((event.phase, event.position.x));
                        if event.phase == TouchPhase::Started {
                            window.prevent_default();
                        }
                    });
                },
            )
        }
    }

    #[gpui::test]
    fn long_press_is_claimed_only_when_started_prevents_default(cx: &mut TestAppContext) {
        for response in [
            LongPressResponse::PreventDefault,
            LongPressResponse::StopPropagation,
            LongPressResponse::None,
        ] {
            let phases = Rc::new(RefCell::new(Vec::new()));
            let window = cx.add_window({
                let phases = phases.clone();
                move |_, _| LongPressListener { phases, response }
            });
            dispatch_touch(window, cx, TouchId(1), TouchPhase::Started, 0.);
            cx.executor().advance_clock(Duration::from_millis(501));
            cx.executor().run_until_parked();
            window
                .update(cx, |_, window, _| {
                    assert_eq!(
                        window.long_press_capture.is_some(),
                        response == LongPressResponse::PreventDefault
                    );
                })
                .unwrap();
            dispatch_touch(window, cx, TouchId(1), TouchPhase::Moved, 2.);
            dispatch_touch(window, cx, TouchId(1), TouchPhase::Ended, 2.);
            window
                .update(cx, |_, window, _| {
                    assert!(window.long_press_capture.is_none());
                })
                .unwrap();

            let phases = phases.borrow();
            if response == LongPressResponse::PreventDefault {
                assert_eq!(
                    phases.as_slice(),
                    [TouchPhase::Started, TouchPhase::Moved, TouchPhase::Ended]
                );
            } else {
                assert_eq!(phases.as_slice(), [TouchPhase::Started]);
            }
        }
    }

    #[gpui::test]
    fn stale_default_prevention_does_not_claim_long_press(cx: &mut TestAppContext) {
        let phases = Rc::new(RefCell::new(Vec::new()));
        let window = cx.add_window({
            let phases = phases.clone();
            move |_, _| LongPressListener {
                phases,
                response: LongPressResponse::None,
            }
        });
        window
            .update(cx, |_, window, _| {
                window.prevent_default();
            })
            .unwrap();

        dispatch_touch(window, cx, TouchId(1), TouchPhase::Started, 0.);
        cx.executor().advance_clock(Duration::from_millis(501));
        cx.executor().run_until_parked();
        dispatch_touch(window, cx, TouchId(1), TouchPhase::Moved, 2.);

        assert_eq!(phases.borrow().as_slice(), [TouchPhase::Started]);
    }

    #[gpui::test]
    fn resolved_touch_cancels_scheduled_long_press(cx: &mut TestAppContext) {
        for (phase, position) in [
            (TouchPhase::Ended, 0.),
            (TouchPhase::Cancelled, 0.),
            (TouchPhase::Moved, 20.),
        ] {
            let phases = Rc::new(RefCell::new(Vec::new()));
            let window = cx.add_window({
                let phases = phases.clone();
                move |_, _| LongPressListener {
                    phases,
                    response: LongPressResponse::PreventDefault,
                }
            });
            dispatch_touch(window, cx, TouchId(1), TouchPhase::Started, 0.);
            dispatch_touch(window, cx, TouchId(1), phase, position);
            cx.executor().advance_clock(Duration::from_millis(501));
            cx.executor().run_until_parked();

            assert!(phases.borrow().is_empty(), "{phase:?} allowed long press");
        }
    }

    #[gpui::test]
    fn stale_long_press_timer_cannot_affect_replacement_touch(cx: &mut TestAppContext) {
        let phases = Rc::new(RefCell::new(Vec::new()));
        let window = cx.add_window({
            let phases = phases.clone();
            move |_, _| LongPressListener {
                phases,
                response: LongPressResponse::PreventDefault,
            }
        });
        let first_touch = TouchId(1);
        dispatch_touch(window, cx, first_touch, TouchPhase::Started, 0.);
        cx.executor().advance_clock(Duration::from_millis(250));
        dispatch_touch(window, cx, first_touch, TouchPhase::Cancelled, 0.);
        dispatch_touch(window, cx, TouchId(2), TouchPhase::Started, 10.);

        cx.executor().advance_clock(Duration::from_millis(251));
        cx.executor().run_until_parked();
        assert!(phases.borrow().is_empty());

        cx.executor().advance_clock(Duration::from_millis(250));
        cx.executor().run_until_parked();
        assert_eq!(phases.borrow().as_slice(), [TouchPhase::Started]);
    }

    #[gpui::test]
    fn test_underline_exclusions_preserve_device_geometry(cx: &mut TestAppContext) {
        test_underline_paint_at_scales(cx, |window| {
            let (numerator, denominator) = match window.scale_factor() {
                1.0 => (1, 1),
                1.25 => (5, 4),
                1.5 => (3, 2),
                2.0 => (2, 1),
                3.0 => (3, 1),
                scale => panic!("unexpected scale {scale}"),
            };
            let snap = |quarters: i32| {
                let scaled = quarters * numerator;
                let divisor = 4 * denominator;
                let rounded =
                    scaled.abs() / divisor + i32::from(2 * (scaled.abs() % divisor) > divisor);
                ScaledPixels((scaled.signum() * rounded) as f32)
            };
            let stroke = |quarters| {
                if quarters == 0 {
                    ScaledPixels(0.)
                } else {
                    snap(quarters).max(ScaledPixels(1.))
                }
            };

            for origin in [-101, -3, -2, -1, 0, 1, 2, 3, 101] {
                for width in [0, 1, 3, 84] {
                    for thickness in [0, 1, 4, 7] {
                        for wavy in [false, true] {
                            let style = UnderlineStyle {
                                thickness: px(thickness as f32 / 4.),
                                color: Some(hsla(0.25, 0.5, 0.75, 0.5)),
                                wavy,
                            };
                            let bounds = Bounds::new(
                                point(snap(origin), snap(-origin)),
                                size(
                                    stroke(width),
                                    stroke(thickness) * if wavy { 3. } else { 1. },
                                ),
                            );
                            let origin = point(px(origin as f32 / 4.), px(-origin as f32 / 4.));
                            let width = px(width as f32 / 4.);
                            assert_eq!(window.underline_bounds(origin, width, &style), bounds);
                            let original = paint_test_underlines(window, |window| {
                                window.paint_underline(origin, width, &style);
                            })
                            .to_vec();
                            assert_eq!(original.len(), usize::from(!bounds.is_empty()));
                            if let Some(underline) = original.first() {
                                assert_eq!(underline.bounds, bounds);
                                assert_eq!(underline.thickness, stroke(thickness));
                                assert_eq!(underline.wavy, wavy.into());
                                assert_eq!(underline.color, hsla(0.25, 0.5, 0.75, 0.5));
                            }

                            let underlines = paint_test_underlines(window, |window| {
                                window.paint_underline_with_exclusions(origin, width, &style, &[]);
                            });
                            assert_eq!(underlines.len(), original.len());
                            for (actual, original) in underlines.iter().zip(&original) {
                                assert_same_underline_geometry(actual, original);
                                assert_eq!(actual.content_mask, original.content_mask);
                            }

                            let left = bounds.left().0 as i32;
                            let right = bounds.right().0 as i32;
                            let exclusions = [
                                (15, 25),
                                (3, 7),
                                (5, 10),
                                (10, 12),
                                (0, 0),
                                (4, 2),
                                (-50, -1),
                                (70, 100),
                            ]
                            .map(|(start, end)| {
                                ScaledPixels((left + start) as f32)
                                    ..ScaledPixels((left + end) as f32)
                            });
                            let underlines = paint_test_underlines(window, |window| {
                                window.paint_underline_with_exclusions(
                                    origin,
                                    width,
                                    &style,
                                    &exclusions,
                                );
                            });
                            let expected = (left..right)
                                .filter(|column| {
                                    !bounds.is_empty()
                                        && !exclusions.iter().any(|span| {
                                            span.contains(&ScaledPixels(*column as f32))
                                        })
                                })
                                .collect::<Vec<_>>();
                            assert_eq!(underline_device_columns(underlines), expected);
                            for underline in underlines {
                                assert_same_underline_geometry(underline, &original[0]);
                            }
                        }
                    }
                }
            }
        });
    }

    #[gpui::test]
    fn test_underline_exclusions_preserve_helvetica_warning_edge(cx: &mut TestAppContext) {
        test_underline_paint_at_scales(cx, |window| {
            if window.scale_factor() != 2.0 {
                return;
            }
            let style = UnderlineStyle {
                thickness: px(1.),
                color: None,
                wavy: true,
            };
            let origin = point(px(2.888_183_8), px(15.357_917));
            let width = px(23.848_145) - origin.x;
            let original = paint_test_underlines(window, |window| {
                window.paint_underline(origin, width, &style);
            })[0];
            assert_eq!(original.bounds.left(), ScaledPixels(6.));
            assert_eq!(original.bounds.right(), ScaledPixels(48.));
            let point_bounds = window.underline_bounds(origin, px(10.829_102), &style);
            assert_eq!(point_bounds.left(), ScaledPixels(6.));
            assert_eq!(point_bounds.right(), ScaledPixels(28.));

            let underlines = paint_test_underlines(window, |window| {
                window.paint_underline_with_exclusions(
                    origin,
                    width,
                    &style,
                    &[point_bounds.left()..point_bounds.right()],
                );
            });
            assert_eq!(underlines.len(), 1);
            assert_same_underline_geometry(&underlines[0], &original);
            assert_eq!(
                underline_device_columns(underlines),
                (28..48).collect::<Vec<_>>()
            );
        });
    }

    #[gpui::test]
    fn test_underline_exclusions_preserve_content_mask_and_opacity(cx: &mut TestAppContext) {
        test_underline_paint_at_scales(cx, |window| {
            let scale = window.scale_factor();
            let original_mask = window.content_mask();
            let original_opacity = window.element_opacity();
            let mask = ContentMask::new(Bounds::from_corners(point(px(4.), px(10.)), point(px(16.), px(12.))));
            let style = UnderlineStyle {
                thickness: px(2.),
                color: Some(hsla(0.25, 0.5, 0.75, 0.5)),
                wavy: true,
            };
            let origin = point(px(-1.25), px(9.25));
            let width = px(24.);
            window.with_content_mask(Some(mask), |window| {
                window.with_element_opacity(Some(0.5), |window| {
                    window.with_element_opacity(Some(0.5), |window| {
                        let original = paint_test_underlines(window, |window| {
                            window.paint_underline(origin, width, &style);
                        })[0];
                        assert_eq!(original.color, hsla(0.25, 0.5, 0.75, 0.125));
                        let underlines = paint_test_underlines(window, |window| {
                            window.paint_underline_with_exclusions(
                                origin,
                                width,
                                &style,
                                &[ScaledPixels(6. * scale)..ScaledPixels(8. * scale)],
                            );
                        });
                        assert_eq!(underlines.len(), 2);
                        let expected = [(4. * scale, 6. * scale), (8. * scale, 16. * scale)].map(
                            |(left, right)| {
                                Bounds::from_corners(
                                    point(ScaledPixels(left), ScaledPixels((10. * scale).floor())),
                                    point(ScaledPixels(right), ScaledPixels((12. * scale).ceil())),
                                )
                            },
                        );
                        assert_eq!(
                            underlines
                                .iter()
                                .map(|underline| underline.content_mask.bounds)
                                .collect::<Vec<_>>(),
                            expected
                        );
                        for underline in underlines {
                            assert_same_underline_geometry(underline, &original);
                        }
                    });
                });
            });
            assert_eq!(window.content_mask(), original_mask);
            assert_eq!(window.element_opacity(), original_opacity);
        });
    }

    #[gpui::test]
    fn test_underline_exclusions_adversarial_permutations(cx: &mut TestAppContext) {
        test_underline_paint_at_scales(cx, |window| {
            let style = UnderlineStyle {
                thickness: px(1.),
                color: None,
                wavy: true,
            };
            let origin = point(px(-4.), px(-1.));
            let width = px(8.);
            let left = (-4. * window.scale_factor()) as i32;
            let right = (4. * window.scale_factor()) as i32;
            let endpoints = [-16, -8, -1, 0, 1, 8, 16];
            for first_start in endpoints {
                for first_end in endpoints {
                    for second_start in endpoints {
                        for second_end in endpoints {
                            let exclusions = [first_start..first_end, second_start..second_end];
                            let expected = (left..right)
                                .filter(|column| {
                                    !exclusions.iter().any(|span| span.contains(column))
                                })
                                .collect::<Vec<_>>();
                            let exclusions = exclusions.map(|span| {
                                ScaledPixels(span.start as f32)..ScaledPixels(span.end as f32)
                            });
                            let underlines = paint_test_underlines(window, |window| {
                                window.paint_underline_with_exclusions(
                                    origin,
                                    width,
                                    &style,
                                    &exclusions,
                                );
                            });
                            assert_eq!(
                                underline_device_columns(underlines),
                                expected,
                                "{exclusions:?}"
                            );
                        }
                    }
                }
            }
        });
    }

    #[derive(Clone, Copy, PartialEq)]
    enum LongPressResponse {
        PreventDefault,
        StopPropagation,
        None,
    }

    struct LongPressListener {
        phases: Rc<RefCell<Vec<TouchPhase>>>,
        response: LongPressResponse,
    }

    impl Render for LongPressListener {
        fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let entity = cx.entity();
            let phases = self.phases.clone();
            let response = self.response;
            canvas(
                |_, _, _| {},
                move |_, _, window, _| {
                    window.on_mouse_event(move |event: &LongPressEvent, phase, window, cx| {
                        if phase != DispatchPhase::Bubble {
                            return;
                        }
                        phases.borrow_mut().push(event.phase);
                        match response {
                            LongPressResponse::PreventDefault => {
                                window.capture_long_press(&entity);
                                window.prevent_default();
                            }
                            LongPressResponse::StopPropagation => cx.stop_propagation(),
                            LongPressResponse::None => {}
                        }
                    });
                },
            )
        }
    }

    struct UnderlineTestView(Rc<dyn Fn(&mut Window)>);

    impl Render for UnderlineTestView {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let paint = self.0.clone();
            canvas(
                |_, _, _| {},
                move |_, _, window, _| {
                    window.content_mask_stack.push(ContentMask::new(Bounds::from_corners(
                        point(px(-1000.), px(-1000.)),
                        point(px(1000.), px(1000.)),
                    )));
                    paint(window);
                    window.content_mask_stack.pop();
                },
            )
            .size_full()
        }
    }

    fn test_underline_paint_at_scales(
        cx: &mut TestAppContext,
        paint: impl Fn(&mut Window) + 'static,
    ) {
        let window = cx.add_window(move |_, _| UnderlineTestView(Rc::new(paint)));
        for scale in [1., 1.25, 1.5, 2., 3.] {
            cx.simulate_window_scale_factor_change(window.into(), scale);
            cx.update_window(window.into(), |_, window, cx| window.draw(cx).clear(cx))
                .unwrap();
        }
    }

    fn paint_test_underlines(window: &mut Window, paint: impl FnOnce(&mut Window)) -> &[Underline] {
        window.next_frame.scene.clear();
        paint(window);
        &window.next_frame.scene.underlines
    }

    fn assert_same_underline_geometry(actual: &Underline, expected: &Underline) {
        assert_eq!(actual.bounds, expected.bounds);
        assert_eq!(actual.thickness, expected.thickness);
        assert_eq!(actual.wavy, expected.wavy);
        assert_eq!(actual.color, expected.color);
        assert_eq!(actual.pad, expected.pad);
    }

    fn underline_device_columns(underlines: &[Underline]) -> Vec<i32> {
        underlines
            .iter()
            .flat_map(|underline| {
                let bounds = underline.bounds.intersect(&underline.content_mask.bounds);
                bounds.left().0 as i32..bounds.right().0 as i32
            })
            .collect()
    }

    actions!(window_test, [StandaloneModifierAction]);

    struct StandaloneModifierView {
        focus_handle: FocusHandle,
        action_count: usize,
    }

    impl Render for StandaloneModifierView {
        fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .key_context("StandaloneModifier")
                .track_focus(&self.focus_handle)
                .on_action(cx.listener(|this, _: &StandaloneModifierAction, _, _| {
                    this.action_count += 1;
                }))
        }
    }

    #[gpui::test]
    fn test_standalone_modifier_sequence_timeout_and_recovery(cx: &mut TestAppContext) {
        use crate::{KeyBinding, Modifiers};

        cx.update(|cx| {
            cx.bind_keys([KeyBinding::new(
                "shift shift",
                StandaloneModifierAction,
                Some("StandaloneModifier"),
            )]);
        });
        let (view, cx) = cx.add_window_view(|window, cx| {
            let focus_handle = cx.focus_handle();
            window.focus(&focus_handle, cx);
            StandaloneModifierView {
                focus_handle,
                action_count: 0,
            }
        });
        let shift = Modifiers {
            shift: true,
            ..Modifiers::default()
        };
        cx.simulate_modifiers_change(shift);
        cx.simulate_modifiers_change(Modifiers::default());
        cx.update(|window, _| {
            assert_eq!(
                window.pending_input_keystrokes(),
                Some([Keystroke::parse("shift").expect("valid keystroke")].as_slice())
            );
        });
        cx.background_executor.advance_clock(Duration::from_secs(2));
        cx.run_until_parked();
        cx.update(|window, cx| {
            assert!(!window.has_pending_keystrokes());
            assert_eq!(view.read(cx).action_count, 0);
        });

        cx.simulate_modifiers_change(shift);
        cx.simulate_modifiers_change(Modifiers::default());
        cx.update(|window, cx| {
            assert!(window.has_pending_keystrokes());
            assert_eq!(view.read(cx).action_count, 0);
        });

        cx.simulate_modifiers_change(shift);
        cx.simulate_modifiers_change(Modifiers::default());
        cx.update(|window, cx| {
            assert!(!window.has_pending_keystrokes());
            assert_eq!(view.read(cx).action_count, 1);
        });
    }

    #[gpui::test]
    fn test_standalone_modifier_sequence_dispatches_before_timeout(cx: &mut TestAppContext) {
        use crate::{KeyBinding, Modifiers};

        cx.update(|cx| {
            cx.bind_keys([KeyBinding::new(
                "shift shift",
                StandaloneModifierAction,
                Some("StandaloneModifier"),
            )]);
        });
        let (view, cx) = cx.add_window_view(|window, cx| {
            let focus_handle = cx.focus_handle();
            window.focus(&focus_handle, cx);
            StandaloneModifierView {
                focus_handle,
                action_count: 0,
            }
        });
        let shift = Modifiers {
            shift: true,
            ..Modifiers::default()
        };
        cx.simulate_modifiers_change(shift);
        cx.simulate_modifiers_change(Modifiers::default());
        cx.background_executor
            .advance_clock(Duration::from_millis(500));
        cx.update(|window, cx| {
            assert!(window.has_pending_keystrokes());
            assert_eq!(view.read(cx).action_count, 0);
        });
        cx.simulate_modifiers_change(shift);
        cx.simulate_modifiers_change(Modifiers::default());
        cx.update(|window, cx| {
            assert!(!window.has_pending_keystrokes());
            assert_eq!(view.read(cx).action_count, 1);
        });
        cx.background_executor.advance_clock(Duration::from_secs(2));
        cx.run_until_parked();
        cx.update(|window, cx| {
            assert!(!window.has_pending_keystrokes());
            assert_eq!(view.read(cx).action_count, 1);
        });
    }

    #[gpui::test]
    fn touch_pan_frees_the_previous_scroll_latch(cx: &mut TestAppContext) {
        struct Empty;
        impl Render for Empty {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div().size_full()
            }
        }
        let window = cx.add_window(|_, _| Empty);
        window
            .update(cx, |_, window, _| assert!(window.latch_scroll(1, true)))
            .unwrap();

        let touch = TouchId(1);
        dispatch_touch(window, cx, touch, TouchPhase::Started, 10.);
        dispatch_touch(window, cx, touch, TouchPhase::Moved, 40.);
        dispatch_touch(window, cx, touch, TouchPhase::Ended, 40.);

        window
            .update(cx, |_, window, _| {
                assert!(window.latch_scroll(2, true), "a new pan must not stay with the old scroller");
            })
            .unwrap();
    }

    struct Lifted;

    struct LiftRows {
        menu: bool,
        log: Rc<RefCell<Vec<&'static str>>>,
    }

    impl Render for LiftRows {
        fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let log = self.log.clone();
            let mut held = div()
                .id("held")
                .w(px(100.))
                .h(px(40.))
                .on_drag(Lifted, |_, _, _, cx| cx.new(|_| crate::Empty));
            if self.menu {
                let log = log.clone();
                held = held.on_mouse_down(MouseButton::Right, move |_, _, _| log.borrow_mut().push("menu"));
            }
            let _ = cx;
            div().flex().flex_col().child(held).child(
                div()
                    .id("target")
                    .w(px(100.))
                    .h(px(40.))
                    .on_drop(move |_: &Lifted, _, _| log.borrow_mut().push("drop")),
            )
        }
    }

    fn finger<T: 'static>(window: crate::WindowHandle<T>, cx: &mut TestAppContext, phase: TouchPhase, y: f32) {
        window
            .update(cx, |_, window, cx| {
                window.dispatch_event(
                    TouchEvent {
                        id: TouchId(7),
                        phase,
                        position: point(px(10.), px(y)),
                        predicted_position: None,
                        force: None,
                        time: None,
                    }
                    .to_platform_input(),
                    cx,
                );
            })
            .unwrap();
    }

    #[gpui::test]
    fn a_held_press_lifts_a_draggable_and_drops_it(cx: &mut TestAppContext) {
        for menu in [true, false] {
            let log = Rc::new(RefCell::new(Vec::new()));
            let window = cx.add_window({
                let log = log.clone();
                move |_, _| LiftRows { menu, log }
            });
            cx.run_until_parked();
            finger(window, cx, TouchPhase::Started, 10.);
            cx.executor().advance_clock(Duration::from_millis(501));
            cx.executor().run_until_parked();
            // Within a menu's wobble the menu stays and nothing lifts.
            finger(window, cx, TouchPhase::Moved, 19.);
            window.update(cx, |_, _, cx| assert_eq!(cx.has_active_drag(), !menu)).unwrap();
            finger(window, cx, TouchPhase::Moved, 40.);
            finger(window, cx, TouchPhase::Moved, 60.);
            window.update(cx, |_, _, cx| assert!(cx.has_active_drag())).unwrap();
            finger(window, cx, TouchPhase::Ended, 60.);
            window.update(cx, |_, _, cx| assert!(!cx.has_active_drag())).unwrap();
            let want: &[&str] = if menu { &["menu", "drop"] } else { &["drop"] };
            assert_eq!(log.borrow().as_slice(), want);
        }
    }

    #[gpui::test]
    fn a_quick_pan_over_a_draggable_lifts_nothing(cx: &mut TestAppContext) {
        let log = Rc::new(RefCell::new(Vec::new()));
        let window = cx.add_window({
            let log = log.clone();
            move |_, _| LiftRows { menu: true, log }
        });
        cx.run_until_parked();
        finger(window, cx, TouchPhase::Started, 10.);
        finger(window, cx, TouchPhase::Moved, 60.);
        cx.executor().advance_clock(Duration::from_millis(501));
        cx.executor().run_until_parked();
        finger(window, cx, TouchPhase::Ended, 60.);
        window.update(cx, |_, _, cx| assert!(!cx.has_active_drag())).unwrap();
        assert!(log.borrow().is_empty());
    }

    fn dispatch_touch<T: 'static>(
        window: crate::WindowHandle<T>,
        cx: &mut TestAppContext,
        id: TouchId,
        phase: TouchPhase,
        x: f32,
    ) {
        window
            .update(cx, |_, window, cx| {
                window.dispatch_event(
                    TouchEvent {
                        id,
                        phase,
                        position: point(px(x), px(0.)),
                        predicted_position: None,
                        force: None,
                        time: None,
                    }
                    .to_platform_input(),
                    cx,
                );
            })
            .unwrap();
    }

    #[gpui::test]
    fn cached_view_follows_inherited_opacity(cx: &mut TestAppContext) {
        struct Child {
            renders: usize,
        }

        impl Render for Child {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                self.renders += 1;
                div().size_full().bg(crate::rgb(0xff0000))
            }
        }

        struct Root {
            opacity: f32,
            width: Pixels,
            child: crate::Entity<Child>,
        }

        impl Render for Root {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div()
                    .w(self.width)
                    .h(px(200.))
                    .opacity(self.opacity)
                    .hover(|style| style.opacity(1.))
                    .child(
                        self.child
                            .clone()
                            .cached(crate::StyleRefinement::default().size(px(100.))),
                    )
            }
        }

        /// Updates the root, draws until no more frames are requested, and returns the
        /// child's painted alpha and how many times it has rendered.
        fn update_and_draw(
            window: crate::WindowHandle<Root>,
            child: &crate::Entity<Child>,
            cx: &mut TestAppContext,
            update: impl FnOnce(&mut Root, &mut Window, &mut Context<Root>),
        ) -> (f32, usize) {
            window
                .update(cx, |root, window, cx| {
                    update(root, window, cx);
                    cx.notify();
                })
                .expect("update root");
            for _ in 0..3 {
                let (alpha, renders, requested_frames) = cx
                    .update_window(window.into(), |_, window, cx| {
                        window.draw(cx).clear(cx);
                        let quads = &window.rendered_frame.scene.quads;
                        assert_eq!(quads.len(), 1);
                        let alpha = quads.first().expect("child quad").background.solid.a;
                        (
                            alpha,
                            child.read(cx).renders,
                            window.simulate_next_frame(cx),
                        )
                    })
                    .expect("draw window");
                if requested_frames == 0 {
                    return (alpha, renders);
                }
            }
            panic!("cached child kept requesting frames");
        }

        let child = cx.new(|_| Child { renders: 0 });
        let window = cx.add_window(|_, _| Root {
            opacity: 1.,
            width: px(200.),
            child: child.clone(),
        });
        let outside = point(px(500.), px(500.));
        let inside = point(px(50.), px(50.));
        let beside = point(px(250.), px(50.));

        // Changing the wrapper's opacity redraws the child; unchanged opacity reuses it.
        let move_outside = |_: &mut Root, window: &mut Window, cx: &mut Context<Root>| {
            window.simulate_mouse_move(outside, cx)
        };
        assert_eq!(update_and_draw(window, &child, cx, move_outside), (1., 1));
        assert_eq!(update_and_draw(window, &child, cx, |_, _, _| {}), (1., 1));
        let fade = |root: &mut Root, _: &mut Window, _: &mut Context<Root>| root.opacity = 0.5;
        assert_eq!(update_and_draw(window, &child, cx, fade), (0.5, 2));
        assert_eq!(update_and_draw(window, &child, cx, |_, _, _| {}), (0.5, 2));

        // Hover opacity applies when the mouse enters and leaves.
        let move_inside = |_: &mut Root, window: &mut Window, cx: &mut Context<Root>| {
            window.simulate_mouse_move(inside, cx)
        };
        assert_eq!(update_and_draw(window, &child, cx, move_inside).0, 1.);
        let move_beside = |_: &mut Root, window: &mut Window, cx: &mut Context<Root>| {
            window.simulate_mouse_move(beside, cx)
        };
        assert_eq!(update_and_draw(window, &child, cx, move_beside).0, 0.5);

        // Widening the wrapper puts it under a still mouse, so only paint's hit test sees
        // the hover.
        let widen = |root: &mut Root, _: &mut Window, _: &mut Context<Root>| root.width = px(300.);
        assert_eq!(update_and_draw(window, &child, cx, widen).0, 1.);
    }

    #[gpui::test]
    fn test_drag_cursor_applies_before_next_paint(cx: &mut TestAppContext) {
        struct ResizeHandle;

        impl Render for ResizeHandle {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div().size_full().cursor_text().child(
                    div()
                        .id("resize-handle")
                        .w(px(4.))
                        .h_full()
                        .cursor_col_resize()
                        .on_drag((), |_, _, _, cx| cx.new(|_| Empty)),
                )
            }
        }

        let window = cx.add_window(|_, _| ResizeHandle);
        let handle_position = point(px(1.), px(10.));
        let drag_position = point(px(20.), px(10.));
        let cursor_observer = cx.clone();

        let update_result = cx.update_window(window.into(), |_, window, cx| {
            window.hovered.set(true);
            window.active.set(true);
            window.draw(cx).clear(cx);
            window.dispatch_event(
                MouseMoveEvent {
                    position: handle_position,
                    ..Default::default()
                }
                .to_platform_input(),
                cx,
            );
            window.dispatch_event(
                MouseDownEvent {
                    position: handle_position,
                    button: MouseButton::Left,
                    ..Default::default()
                }
                .to_platform_input(),
                cx,
            );
            window.dispatch_event(
                MouseMoveEvent {
                    position: drag_position,
                    pressed_button: Some(MouseButton::Left),
                    ..Default::default()
                }
                .to_platform_input(),
                cx,
            );
            assert!(cx.has_active_drag());
            // Asserted here because leaving this update flushes effects, which paints a frame.
            assert_eq!(
                cursor_observer.test_platform().cursor_style(),
                CursorStyle::ResizeColumn
            );

            window.draw(cx).clear(cx);
            window.dispatch_event(
                MouseUpEvent {
                    position: drag_position,
                    button: MouseButton::Left,
                    ..Default::default()
                }
                .to_platform_input(),
                cx,
            );
            window.draw(cx).clear(cx);
        });
        assert!(
            update_result.is_ok(),
            "failed to run drag: {update_result:?}"
        );
        assert_eq!(
            cursor_observer.test_platform().cursor_style(),
            CursorStyle::IBeam
        );
    }
}

#[cfg(all(test, any(feature = "inspector", debug_assertions)))]
mod inspector_tests {
    use super::*;
    use crate::{
        DivInspectorState, InspectorElementId, MouseDownEvent, StyleRefinement, TestAppContext, div,
    };

    #[gpui::test]
    fn inspector_only_tracks_its_open_window(cx: &mut TestAppContext) {
        let windows = [
            cx.add_window(|_, cx| InspectorTestRoot {
                child: cx.new(|_| InspectorTestView::default()),
            }),
            cx.add_window(|_, cx| InspectorTestRoot {
                child: cx.new(|_| InspectorTestView::default()),
            }),
        ];
        for window in windows {
            assert_closed_inspector(window.into(), cx);
        }
        for _ in 0..2 {
            cx.update_window(windows[0].into(), |root, window, cx| {
                let root = root.downcast::<InspectorTestRoot>().expect("test root");
                let child_widths = root.read(cx).child.read(cx).child_widths.clone();
                window.toggle_inspector(cx);
                window.draw(cx).clear(cx);
                assert_eq!(child_widths.borrow().as_slice(), &[px(10.); 3]);
                let path = window
                    .rendered_frame
                    .next_inspector_instance_ids
                    .iter()
                    .find_map(|(path, count)| (*count == 3).then(|| path.clone()))
                    .expect("anonymous siblings share an inspector path");
                let selected_id = InspectorElementId {
                    path,
                    instance_id: 1,
                };
                let position = window
                    .rendered_frame
                    .hitboxes
                    .iter()
                    .find(|hitbox| {
                        window.rendered_frame.inspector_hitboxes.get(&hitbox.id)
                            == Some(&selected_id)
                    })
                    .expect("middle sibling is pickable")
                    .bounds
                    .center();
                window.simulate_mouse_move(position, cx);
                window.dispatch_event(
                    PlatformInput::MouseDown(MouseDownEvent {
                        position,
                        button: MouseButton::Left,
                        modifiers: Modifiers::default(),
                        click_count: 1,
                        first_mouse: false,
                    }),
                    cx,
                );
                window.dispatch_event(
                    PlatformInput::MouseUp(MouseUpEvent {
                        position,
                        button: MouseButton::Left,
                        modifiers: Modifiers::default(),
                        click_count: 1,
                    }),
                    cx,
                );
                assert!(!window.is_inspector_picking(cx));
                assert_eq!(
                    window
                        .inspector
                        .as_ref()
                        .expect("open inspector")
                        .read(cx)
                        .active_element_id(),
                    Some(&selected_id)
                );
                window.draw(cx).clear(cx);
                window.with_inspector_state::<DivInspectorState, _>(
                    Some(&selected_id),
                    cx,
                    |state, _| {
                        let state = state.as_mut().expect("selected div has style state");
                        assert_eq!(
                            state.base_style.size.width,
                            Some(crate::Length::from(px(10.)))
                        );
                        state.base_style.size.width = Some(crate::Length::from(px(25.)));
                    },
                );
                window.refresh();
                window.draw(cx).clear(cx);
                assert_eq!(
                    child_widths.borrow().as_slice(),
                    &[px(10.), px(25.), px(10.)]
                );
            })
            .expect("pick and edit a cached child");
            assert_closed_inspector(windows[1].into(), cx);
            windows[0]
                .update(cx, |_, window, cx| window.toggle_inspector(cx))
                .expect("close inspector");
            assert_closed_inspector(windows[0].into(), cx);
        }
    }

    struct InspectorTestRoot {
        child: Entity<InspectorTestView>,
    }

    impl Render for InspectorTestRoot {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            self.child
                .clone()
                .cached(StyleRefinement::default().size(px(100.)))
        }
    }

    #[derive(Default)]
    struct InspectorTestView {
        child_widths: Rc<RefCell<Vec<Pixels>>>,
    }

    impl Render for InspectorTestView {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            let child_widths = self.child_widths.clone();
            div()
                .on_children_prepainted(move |bounds, _, _| {
                    *child_widths.borrow_mut() =
                        bounds.iter().map(|bounds| bounds.size.width).collect();
                })
                .with_dynamic_prepaint_order(|_, _| SmallVec::from_iter([2, 0, 1]))
                .id("inspector-root")
                .flex()
                .children((0..3).map(|_| div().size(px(10.)).flex_shrink_0()))
        }
    }

    fn assert_closed_inspector(window: AnyWindowHandle, cx: &mut TestAppContext) {
        cx.update_window(window, |root, window, cx| {
            window.draw(cx).clear(cx);
            window.draw(cx).clear(cx);
            let root = root.downcast::<InspectorTestRoot>().expect("test root");
            assert_eq!(
                root.read(cx)
                    .child
                    .read(cx)
                    .child_widths
                    .borrow()
                    .as_slice(),
                &[px(10.); 3]
            );
            for frame in [&window.rendered_frame, &window.next_frame] {
                assert_eq!(frame.next_inspector_instance_ids.capacity(), 0);
                assert_eq!(frame.inspector_hitboxes.capacity(), 0);
            }
        })
        .expect("closed inspector has no bookkeeping and no style overrides");
    }
}

/// An image frame's tile, bordered by its own edges: the linear sampler at the edge of a scaled
/// sprite then reads the image, never a neighbouring tile or the leftovers of a freed one.
fn image_tile(atlas: &dyn PlatformAtlas, data: &RenderImage, ix: usize) -> Result<Option<AtlasTile>> {
    let params = RenderImageParams { image_id: data.id, frame_index: ix };
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    if let Some(frame) = data.yuv(ix) {
        return atlas.get_or_insert_yuv(params.into(), frame);
    }
    atlas.get_or_insert_padded_with(params.into(), &mut || {
        Ok(data.as_bytes(ix).map(|bytes| (data.size(ix), bytes)))
    })
}

/// A sprite by its atlas tile and where it sits.
type SpriteKey = (AtlasTextureId, u32, [u32; 4]);

fn sprite_key(tile: &AtlasTile, at: &Bounds<ScaledPixels>) -> SpriteKey {
    let at = [at.origin.x.0, at.origin.y.0, at.size.width.0, at.size.height.0].map(f32::to_bits);
    (tile.texture_id, tile.tile_id.0, at)
}

/// The part of `tile` that shows when an image laid out at `image_bounds` is cut to `visible_bounds`.
fn sub_tile(tile: AtlasTile, visible_bounds: Bounds<Pixels>, image_bounds: Bounds<Pixels>) -> AtlasTile {
    if visible_bounds == image_bounds {
        tile
    } else {
        let x_offset_ratio =
            (visible_bounds.origin.x - image_bounds.origin.x) / image_bounds.size.width;
        let y_offset_ratio =
            (visible_bounds.origin.y - image_bounds.origin.y) / image_bounds.size.height;
        let width_ratio = visible_bounds.size.width / image_bounds.size.width;
        let height_ratio = visible_bounds.size.height / image_bounds.size.height;

        let tile_origin_x = tile.bounds.origin.x.0;
        let tile_origin_y = tile.bounds.origin.y.0;
        let tile_width = tile.bounds.size.width.0;
        let tile_height = tile.bounds.size.height.0;

        let sub_origin_x = tile_origin_x + (x_offset_ratio * tile_width as f32).round() as i32;
        let sub_origin_y = tile_origin_y + (y_offset_ratio * tile_height as f32).round() as i32;
        let sub_width = (width_ratio * tile_width as f32).round() as i32;
        let sub_height = (height_ratio * tile_height as f32).round() as i32;

        let max_x = tile_origin_x + tile_width;
        let max_y = tile_origin_y + tile_height;

        let clamped_origin_x = sub_origin_x.clamp(tile_origin_x, max_x);
        let clamped_origin_y = sub_origin_y.clamp(tile_origin_y, max_y);
        let clamped_width = sub_width.min(max_x - clamped_origin_x).max(0);
        let clamped_height = sub_height.min(max_y - clamped_origin_y).max(0);

        AtlasTile {
            bounds: Bounds {
                origin: point(
                    DevicePixels(clamped_origin_x),
                    DevicePixels(clamped_origin_y),
                ),
                size: size(DevicePixels(clamped_width), DevicePixels(clamped_height)),
            },
            ..tile
        }
    }
}

/// Whole-window draws, the time they took, and presents (a draw's or a re-shown scene's), for a
/// dev build's own measurements.
thread_local! {
    static KEYED_VOLATILE: Cell<u64> = const { Cell::new(0) };
}

/// The keyed subtree being built shows something that changes without a notify (a picture
/// still loading, a window onto a long block): it draws afresh next frame rather than replay.
pub fn keyed_volatile() {
    KEYED_VOLATILE.with(|v| v.set(v.get() + 1));
}

thread_local! {
    static KEYED_FOR: Cell<Option<Duration>> = const { Cell::new(None) };
}

/// The keyed subtree being built shows something the clock changes (a "2m ago") that holds for
/// `time`: it replays until then, and its view is drawn again when it is due.
pub fn keyed_for(time: Duration) {
    KEYED_FOR.with(|k| k.set(Some(k.get().map_or(time, |t| t.min(time)))));
}

/// Runs `f`, returning how long what it drew holds: [`keyed_for`]. What is drawn around it holds
/// no longer.
pub(crate) fn holding<R>(f: impl FnOnce() -> R) -> (R, Option<Duration>) {
    let around = KEYED_FOR.with(|k| k.take());
    let result = f();
    let inside = KEYED_FOR.with(|k| k.replace(around));
    if let Some(time) = inside {
        keyed_for(time);
    }
    (result, inside)
}

thread_local! {
    static DRAWING_VIEW: Cell<Option<EntityId>> = const { Cell::new(None) };
}

/// The view being drawn, for a cache that is asked for things while drawing and tells who asked
/// once they load. None outside a draw, and in the window's root, which may hand what it read
/// on to views inside it.
pub fn drawing_view() -> Option<EntityId> {
    DRAWING_VIEW.with(Cell::get)
}

pub(crate) fn keyed_volatile_count() -> u64 {
    KEYED_VOLATILE.with(Cell::get)
}

/// `GPUI_NO_PUNCH=1` redraws a cached view whole when a view inside it changes, to compare against.
pub fn no_punch() -> bool {
    static OFF: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *OFF.get_or_init(|| std::env::var_os("GPUI_NO_PUNCH").is_some())
}

/// `GPUI_NO_REPLAY=1` draws every keyed subtree and cached view afresh, to compare against.
pub fn no_replay() -> bool {
    static OFF: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *OFF.get_or_init(|| std::env::var_os("GPUI_NO_REPLAY").is_some())
}

/// A pause this long between scroll events ends a gesture that reports no phases (a wheel).
const SCROLL_GESTURE_GAP: Duration = Duration::from_millis(150);

/// One scroll gesture, from its first event through its momentum: the axis it moves along, and
/// the scroller that took it (keyed by its state, which outlives a frame's hitbox ids).
#[derive(Default)]
struct ScrollGesture {
    last: Option<Instant>,
    axis: Option<crate::Axis>,
    /// Movement so far along each axis, until the axis is decided.
    seen: Point<Pixels>,
    /// The scroller that took it, and whether it took it across axes.
    latched: Option<(usize, bool)>,
    cross: Option<Box<dyn FnOnce(&mut Window, &mut App)>>,
}

impl ScrollGesture {
    /// `event` held to the gesture's axis, a new gesture begun when this one has ended.
    fn filter(&mut self, mut event: crate::ScrollEvent, now: Instant) -> crate::ScrollEvent {
        let ended = self.last.is_none_or(|t| now.saturating_duration_since(t) > SCROLL_GESTURE_GAP);
        if event.touch_phase == crate::TouchPhase::Started || ended {
            *self = Self::default();
        }
        self.last = Some(now);
        self.cross = None;
        // A finger's pan keeps the touch recognizer's own axis rules.
        if event.source == crate::ScrollSource::Touch {
            return event;
        }
        if self.axis.is_none() {
            let d = event.delta.pixel_delta(px(20.));
            self.seen += point(d.x.abs(), d.y.abs());
            let (x, y) = (self.seen.x, self.seen.y);
            self.axis = if x > y * 1.5 && x >= px(2.) {
                Some(crate::Axis::Horizontal)
            } else if y > x * 1.5 && y >= px(2.) {
                Some(crate::Axis::Vertical)
            } else if x + y >= px(8.) || !event.delta.precise() && x + y > Pixels::ZERO {
                Some(if x > y { crate::Axis::Horizontal } else { crate::Axis::Vertical })
            } else {
                None
            };
        }
        let keep = |p: Point<f32>| match self.axis {
            Some(crate::Axis::Horizontal) => point(p.x, 0.),
            Some(crate::Axis::Vertical) => point(0., p.y),
            None => point(0., 0.),
        };
        event.delta = match event.delta {
            crate::ScrollDelta::Pixels(p) => crate::ScrollDelta::Pixels(keep(p.map(f32::from)).map(px)),
            crate::ScrollDelta::Lines(l) => crate::ScrollDelta::Lines(keep(l)),
        };
        event
    }
}

/// Dev measurement: when each animated picture's shown frame changes, per layer or atlas
/// copy, to find frames held past their delay (stalls) and frames never shown (skips).
pub mod frame_trace {
    use super::*;
    use std::sync::Mutex;

    #[derive(Default)]
    struct Trace {
        /// Per picture: the frame shown, since when, and the present it was last seen at.
        last: FxHashMap<u64, (usize, Instant, u64)>,
        present: u64,
        changes: u32,
        stalls: u32,
        /// Held two frames' worth or more: past what the shared tick grid can explain.
        long: u32,
        skips: u32,
        worst: Duration,
        worst_ratio: f32,
    }

    static TRACE: Mutex<Option<Trace>> = Mutex::new(None);

    pub(crate) fn on() -> bool {
        TRACE.lock().is_ok_and(|t| t.is_some())
    }

    /// A new present: an atlas copy not seen at the last one was off screen or on a layer.
    pub(crate) fn presented() {
        if let Ok(mut t) = TRACE.lock()
            && let Some(t) = t.as_mut()
        {
            t.present += 1;
        }
    }

    /// Picture `key` starts over: shown anew, its last frame no measure of a hold.
    pub(crate) fn forget(key: u64) {
        if let Ok(mut t) = TRACE.lock()
            && let Some(t) = t.as_mut()
        {
            t.last.remove(&key);
        }
    }

    /// Atlas copy `key` shows `frame` of `data` at this present.
    pub(crate) fn drawn(key: u64, data: &RenderImage, frame: usize) {
        let gap = TRACE.lock().ok().and_then(|t| {
            let t = t.as_ref()?;
            t.last.get(&key).map(|e| e.2 + 1 < t.present)
        });
        if gap == Some(true) {
            forget(key);
        }
        shown(key, data, frame);
    }

    /// Picture `key` now shows `frame` of `data`.
    pub(crate) fn shown(key: u64, data: &RenderImage, frame: usize) {
        let Ok(mut t) = TRACE.lock() else { return };
        let Some(t) = t.as_mut() else { return };
        let now = Instant::now();
        let count = data.frame_count().max(1);
        let present = t.present;
        match t.last.insert(key, (frame, now, present)) {
            Some((was, at, _)) if was != frame => {
                let held = now - at;
                let delay = crate::elements::frame_delay(data, was);
                t.changes += 1;
                if held.as_secs_f32() > delay.as_secs_f32() * 1.5 {
                    t.stalls += 1;
                }
                if held >= delay * 2 {
                    t.long += 1;
                }
                if held > t.worst {
                    t.worst = held;
                }
                t.worst_ratio = t.worst_ratio.max(held.as_secs_f32() / delay.as_secs_f32().max(1e-3));
                t.skips += ((frame + count - was) % count).saturating_sub(1) as u32;
            }
            Some((was, at, _)) if was == frame => {
                t.last.insert(key, (was, at, present));
            }
            _ => {}
        }
    }

    /// Starts a trace, or ends one and answers `(changes, stalls, held 2x+, skips, worst ms,
    /// worst held over its delay)`.
    pub fn toggle(start: bool) -> Option<(u32, u32, u32, u32, f32, f32)> {
        let mut t = TRACE.lock().ok()?;
        let done = t.take().map(|t| (t.changes, t.stalls, t.long, t.skips, t.worst.as_secs_f32() * 1000., t.worst_ratio));
        if start {
            *t = Some(Trace::default());
        }
        done
    }
}

/// `GPUI_MEDIA_CENSUS=1`: every 10 s of frames, to stderr, what asked for them: draws and
/// presents per second, each cause by the code site that raised it, the animations' layer
/// outcomes, and the layers' surfaces. Counts and source locations only, never content.
pub mod redraw_census {
    /// `census at HH:MM:SSZ`: printed before each report, so its lines can be lined up with
    /// what else ran then.
    pub fn stamp() {
        let secs = web_time::SystemTime::now().duration_since(web_time::UNIX_EPOCH).map_or(0, |d| d.as_secs()) % 86_400;
        eprintln!("census at {:02}:{:02}:{:02}Z", secs / 3600, secs / 60 % 60, secs % 60);
    }

    use std::cell::{Cell, RefCell};
    use std::panic::Location;
    use scheduler::Instant;
    use std::time::Duration;

    use collections::FxHashMap;

    const EVERY: Duration = Duration::from_secs(10);

    /// Whether the census is on.
    pub fn on() -> bool {
        static ON: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| std::env::var_os("GPUI_MEDIA_CENSUS").is_some_and(|v| v != "0"));
        *ON
    }

    #[derive(Default)]
    struct Tally {
        since: Option<Instant>,
        draws: u64,
        presents: u64,
        causes: FxHashMap<(&'static str, &'static Location<'static>), u32>,
        layers: (usize, usize, usize),
        media: Vec<(&'static str, u32)>,
    }

    /// Picture loads since the last report: all, those of a picture evicted before, and the
    /// largest of those in decoded bytes.
    static LOADS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    static RELOADS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    static RELOAD_MAX: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

    /// A picture's load began; `evicted` holds its decoded bytes if eviction had dropped it.
    pub fn image_load(evicted: Option<usize>) {
        use std::sync::atomic::Ordering::Relaxed;
        LOADS.fetch_add(1, Relaxed);
        if let Some(bytes) = evicted {
            RELOADS.fetch_add(1, Relaxed);
            RELOAD_MAX.fetch_max(bytes, Relaxed);
        }
    }

    /// `(loads, reloads, largest reload bytes)` since the last call.
    pub fn image_loads_take() -> (u64, u64, usize) {
        use std::sync::atomic::Ordering::Relaxed;
        (LOADS.swap(0, Relaxed), RELOADS.swap(0, Relaxed), RELOAD_MAX.swap(0, Relaxed))
    }

    thread_local! {
        static TALLY: RefCell<Tally> = RefCell::new(Tally::default());
        static QUIET: Cell<bool> = const { Cell::new(false) };
        /// Under `GPUI_FRAME_LOG`, what asked for the next draw, and for the one under way.
        static ASKED: RefCell<[Vec<(&'static str, &'static Location<'static>)>; 2]> = const { RefCell::new([Vec::new(), Vec::new()]) };
    }

    /// What kept the windows drawing since the last [`kept_take`], counted in every build.
    #[derive(Default)]
    struct Kept {
        presents: u32,
        /// Seconds that had a present: the GPU driver holds its pool through each.
        seconds: u32,
        last: Option<Instant>,
        causes: FxHashMap<(&'static str, usize), (u32, &'static Location<'static>)>,
    }

    thread_local! {
        static KEPT: RefCell<Kept> = RefCell::new(Kept::default());
    }

    /// Presents since the last call, the seconds they fell in, and the `most` that asked for
    /// frames most often. Counts and source locations only.
    pub fn kept_take(most: usize) -> String {
        let kept = KEPT.take();
        let mut causes: Vec<_> = kept.causes.into_iter().map(|((cause, _), (n, at))| (n, cause, at)).collect();
        causes.sort_unstable_by_key(|c| std::cmp::Reverse(c.0));
        let causes: Vec<String> = causes
            .iter()
            .take(most)
            .map(|(n, cause, at)| {
                let file = at.file().rsplit(['/', '\\']).next().unwrap_or_default();
                format!("{cause} {file}:{} x{n}", at.line())
            })
            .collect();
        format!("{} presents in {} s: {}", kept.presents, kept.seconds, if causes.is_empty() { "none".into() } else { causes.join(", ") })
    }

    /// A draw begins: what was asked for so far caused it.
    pub(crate) fn frame_begins() {
        if super::draw_stats::frame_log() {
            ASKED.with_borrow_mut(|[next, now]| *now = std::mem::take(next));
        }
    }

    pub(crate) fn frame_causes() -> String {
        let place = |(cause, at): &(&str, &Location)| {
            let file = at.file().rsplit('/').next().unwrap_or_default();
            format!("{cause} {file}:{}", at.line())
        };
        ASKED.with_borrow(|[_, now]| now.iter().map(place).collect::<Vec<_>>().join("; "))
    }

    /// One `cause` raised at `at`: a notify, an animation frame asked for, a present.
    pub fn note(cause: &'static str, at: &'static Location<'static>) {
        if QUIET.get() {
            return;
        }
        if super::draw_stats::frame_log() {
            ASKED.with_borrow_mut(|[next, _]| next.push((cause, at)));
        }
        super::hitch::asked(cause, at);
        KEPT.with_borrow_mut(|k| k.causes.entry((cause, at as *const _ as usize)).or_insert((0, at)).0 += 1);
        if !on() {
            return;
        }
        TALLY.with(|t| *t.borrow_mut().causes.entry((cause, at)).or_default() += 1);
    }

    /// `f` without its notifies counted: they carry out a request already counted.
    pub(crate) fn quiet<R>(f: impl FnOnce() -> R) -> R {
        let was = QUIET.replace(true);
        let r = f();
        QUIET.set(was);
        r
    }

    pub(crate) fn drew() {
        if on() {
            TALLY.with(|t| t.borrow_mut().draws += 1);
        }
    }

    pub(crate) fn presented() {
        KEPT.with_borrow_mut(|k| {
            k.presents += 1;
            let now = Instant::now();
            if k.last.is_none_or(|at| now.duration_since(at) >= Duration::from_secs(1)) {
                k.last = Some(now);
                k.seconds += 1;
            }
        });
        if on() {
            TALLY.with(|t| t.borrow_mut().presents += 1);
        }
        tick();
    }

    /// The animations' layer outcomes at the last placement.
    pub(crate) fn media(tally: &[(&'static str, u32)]) {
        if on() {
            TALLY.with(|t| t.borrow_mut().media = tally.to_vec());
        }
    }

    /// Compositor layers held, their surfaces, and those surfaces' bytes.
    pub fn layers(layers: usize, surfaces: usize, bytes: usize) {
        if on() {
            TALLY.with(|t| t.borrow_mut().layers = (layers, surfaces, bytes));
        }
    }

    fn tick() {
        if !on() {
            // Kept in memory only (`hitch::keep`): its tally rolls into the session's.
            if super::hitch::on() {
                super::hitch::report(Instant::now());
            }
            return;
        }
        TALLY.with(|t| {
            let mut t = t.borrow_mut();
            let now = Instant::now();
            let since = *t.since.get_or_insert(now);
            let span = now.duration_since(since);
            if span < EVERY {
                return;
            }
            let secs = span.as_secs_f64();
            let mut causes: Vec<_> = t.causes.drain().collect();
            causes.sort_unstable_by(|a, b| b.1.cmp(&a.1));
            let causes: Vec<String> = causes
                .iter()
                .take(24)
                .map(|((cause, at), n)| format!("{cause} {}:{} {:.1}/s", at.file(), at.line(), *n as f64 / secs))
                .collect();
            let (layers, surfaces, bytes) = t.layers;
            stamp();
            eprintln!(
                "redraw census {secs:.0}s: draws {:.1}/s presents {:.1}/s | causes: {} | media: {:?} | layers {layers} surfaces {surfaces} {:.1} MB",
                t.draws as f64 / secs,
                t.presents as f64 / secs,
                if causes.is_empty() { "none".into() } else { causes.join("; ") },
                t.media,
                bytes as f64 / 1048576.,
            );
            t.draws = 0;
            t.presents = 0;
            t.since = Some(now);
        });
        super::hitch::report(Instant::now());
    }
}

/// `GPUI_MEDIA_CENSUS=1`: every main-thread stretch over 20 ms, by what it was. Frames (each
/// section's share), foreground tasks (by where they were spawned) and input dispatch; counts
/// and times only, printed with the redraw census.
pub mod hitch {
    use std::cell::RefCell;
    use std::panic::Location;
    use scheduler::Instant;
    use std::time::Duration;

    use collections::FxHashMap;

    /// `GPUI_HITCH_MS`, for a closer look than the display's own frame.
    static FIXED_MS: std::sync::LazyLock<Option<Duration>> =
        std::sync::LazyLock::new(|| std::env::var("GPUI_HITCH_MS").ok().and_then(|v| v.parse().ok()).map(Duration::from_millis));

    thread_local! {
        /// The display's frame interval, as the window last read it: 8.3 ms at 120 Hz.
        static BUDGET: std::cell::Cell<Duration> = const { std::cell::Cell::new(Duration::from_micros(16_667)) };
    }

    /// What a frame may take: one refresh of the window's display.
    fn budget() -> Duration {
        FIXED_MS.unwrap_or_else(|| BUDGET.get())
    }

    /// The display's frame interval, read by the window now and then.
    pub(crate) fn set_budget(interval: Duration) {
        GLASS_BUDGET.store(interval.as_micros() as u64, std::sync::atomic::Ordering::Relaxed);
        BUDGET.set(interval);
    }

    /// The parts of a frame, in [`Frame`]'s order.
    pub const NAMES: [&str; 14] = [
        "frame callbacks", "render", "layout", "prepaint", "paint", "frame hold", "layer placement",
        "overlay draw", "platform draw", "other", "drawable wait", "present wait", "GPU submit", "GPU hand-off",
    ];
    pub(crate) const CALLBACKS: usize = 0;
    pub(crate) const RENDER: usize = 1;
    pub(crate) const HOLD: usize = 5;
    pub(crate) const PLACE: usize = 6;
    pub(crate) const OVERLAY: usize = 7;
    pub(crate) const DRAW: usize = 8;
    const OTHER: usize = 9;
    /// Within platform draw: waiting for a drawable (the display's pacing), and for the GPU to
    /// schedule a present that joins the compositor's transaction.
    pub const DRAWABLE_WAIT: usize = 10;
    pub const PRESENT_WAIT: usize = 11;
    /// Within platform draw: the driver taking the recorded frame, and passing it to the compositor.
    pub const SUBMIT: usize = 12;
    pub const HAND_OFF: usize = 13;
    const PARTS: usize = 14;

    /// Tiles a frame made for the atlas, glyphs then pictures: how many, their bytes, and how
    /// long rasterizing or converting and uploading them took.
    #[derive(Default, Clone, Copy)]
    struct Fresh([(u32, usize, Duration); 2]);

    impl Fresh {
        fn merge(&mut self, o: &Fresh) {
            for (a, b) in self.0.iter_mut().zip(o.0) {
                *a = (a.0 + b.0, a.1 + b.1, a.2 + b.2);
            }
        }

        fn line(&self) -> String {
            ["glyphs", "pictures"]
                .iter()
                .zip(self.0)
                .filter(|(_, (n, ..))| *n > 0)
                .map(|(what, (n, bytes, took))| {
                    format!("; new {what} {n} ({} KB) {} ms", bytes >> 10, (took.as_secs_f64() * 1e4).round() / 10.)
                })
                .collect()
        }
    }

    thread_local! {
        static FRESH: std::cell::Cell<Fresh> = const { std::cell::Cell::new(Fresh([(0, 0, Duration::ZERO); 2])) };
    }

    /// `n` new tiles of `bytes` in all, or part of the work on one (`n` 0).
    pub(crate) fn fresh(picture: bool, n: u32, bytes: usize, from: Instant) {
        FRESH.with(|f| {
            let mut fresh = f.get();
            let e = &mut fresh.0[picture as usize];
            *e = (e.0 + n, e.1 + bytes, e.2 + from.elapsed());
            f.set(fresh);
        });
    }

    #[derive(Default, Clone)]
    struct Tally {
        frames: u32,
        /// Frames over twice and four times the budget.
        frames_2x: u32,
        frames_4x: u32,
        /// Over-budget frames by their largest part.
        by_cause: [u32; PARTS],
        frame_sum: [Duration; PARTS],
        worst_frame: (Duration, [Duration; PARTS], Fresh),
        fresh: Fresh,
        tasks: FxHashMap<&'static Location<'static>, (u32, Duration)>,
        inputs: (u32, Duration),
        /// Frames that waited over 100 ms for a drawable (the display's pacing, or a layer the
        /// compositor holds every drawable of): how many, and the longest wait.
        long_waits: (u32, Duration),
        /// Frames over budget only by their drawable wait.
        paced: u32,
        /// Held frames that waited past the budget, by where the hold was asked for: how many,
        /// the longest wait, and the slowest thing that longest one waited on.
        holds: FxHashMap<Option<&'static Location<'static>>, (u32, Duration, String)>,
        /// Over-budget frames whose prepaint was mostly one view's own (children excluded):
        /// that view, how many frames, its summed and longest own time, and keyed rows built.
        views: FxHashMap<&'static str, (u32, Duration, Duration, u64, Duration, Duration)>,
        /// Keyed rows built, by why their last drawing wouldn't do.
        keyed: FxHashMap<&'static str, u32>,
        /// What asked for frames.
        asked: FxHashMap<(&'static str, &'static Location<'static>), u32>,
        events: FxHashMap<String, u32>,
        since: Option<Instant>,
    }

    /// The frame under way: each timed view's own prepaint, children excluded, and the keyed
    /// rows it built rather than replayed.
    #[derive(Default)]
    struct FrameViews {
        stack: Vec<Duration>,
        own: Vec<(&'static str, u64, Duration)>,
        keyed_built: u64,
        /// A cached view renders and lays itself out inside its prepaint: how long each took.
        split: Vec<(u64, Duration, Duration)>,
        nested: (Duration, Duration),
    }

    thread_local! {
        static VIEWS: RefCell<FrameViews> = RefCell::new(FrameViews::default());
        static VIEW_NAMES: RefCell<FxHashMap<u64, &'static str>> = RefCell::new(FxHashMap::default());
    }

    /// A view the census names by its role (a pane) rather than its type.
    pub fn name_view(entity: u64, name: &'static str) {
        VIEW_NAMES.with(|n| n.borrow_mut().insert(entity, name));
    }

    pub(crate) fn view_enter() {
        VIEWS.with(|v| v.borrow_mut().stack.push(Duration::ZERO));
    }

    pub(crate) fn view_exit(name: &'static str, entity: u64, took: Duration) {
        VIEWS.with(|v| {
            let mut v = v.borrow_mut();
            let children = v.stack.pop().unwrap_or_default();
            if let Some(parent) = v.stack.last_mut() {
                *parent += took;
            }
            let own = took.saturating_sub(children);
            match v.own.iter_mut().find(|(_, e, _)| *e == entity) {
                Some(slot) => slot.2 += own,
                None => v.own.push((name, entity, own)),
            }
        });
    }

    /// A cached view drawn afresh: the render and layout its prepaint included.
    pub(crate) fn view_split(entity: u64, render: Duration, layout: Duration) {
        VIEWS.with(|v| {
            let mut v = v.borrow_mut();
            v.nested.0 += render;
            v.nested.1 += layout;
            match v.split.iter_mut().find(|(e, _, _)| *e == entity) {
                Some(slot) => {
                    slot.1 += render;
                    slot.2 += layout;
                }
                None => v.split.push((entity, render, layout)),
            }
        });
    }

    /// The render and layout cached views did inside this frame's prepaint so far.
    pub(crate) fn nested_take() -> (Duration, Duration) {
        VIEWS.with(|v| std::mem::take(&mut v.borrow_mut().nested))
    }

    pub(crate) fn keyed_built() {
        VIEWS.with(|v| v.borrow_mut().keyed_built += 1);
    }

    /// A keyed subtree was built rather than replayed, in any frame.
    pub(crate) fn keyed_why(why: &'static str) {
        TALLY.with(|t| *t.borrow_mut().keyed.entry(why).or_default() += 1);
    }

    /// The app's event `name` redraws the whole window.
    pub fn redrew_all(name: &str) {
        if on() {
            TALLY.with(|t| *t.borrow_mut().events.entry(name.to_string()).or_default() += 1);
        }
    }

    /// A draw or a present was asked for: what kind, and where.
    pub(crate) fn asked(cause: &'static str, at: &'static Location<'static>) {
        if on() {
            TALLY.with(|t| *t.borrow_mut().asked.entry((cause, at)).or_default() += 1);
        }
    }

    thread_local! {
        static FRAME: RefCell<Option<(Instant, [Duration; PARTS])>> = const { RefCell::new(None) };
        static TALLY: RefCell<Tally> = RefCell::new(Tally::default());
        /// Every report's tally since counting began, for [`session`].
        static SESSION: RefCell<Tally> = RefCell::new(Tally::default());
        /// The newest frames over the budget: when each began, how long it took, its parts.
        static SLOW: RefCell<std::collections::VecDeque<(Instant, Duration, [Duration; PARTS], Fresh)>> = const { RefCell::new(std::collections::VecDeque::new()) };
    }

    impl Tally {
        fn merge(&mut self, o: &Tally) {
            self.frames += o.frames;
            self.frames_2x += o.frames_2x;
            self.frames_4x += o.frames_4x;
            for (a, b) in self.by_cause.iter_mut().zip(o.by_cause) {
                *a += b;
            }
            for (a, b) in self.frame_sum.iter_mut().zip(o.frame_sum) {
                *a += b;
            }
            if o.worst_frame.0 > self.worst_frame.0 {
                self.worst_frame = o.worst_frame;
            }
            self.fresh.merge(&o.fresh);
            for (why, n) in &o.keyed {
                *self.keyed.entry(*why).or_default() += n;
            }
            for (what, n) in &o.asked {
                *self.asked.entry(*what).or_default() += n;
            }
            for (name, n) in &o.events {
                *self.events.entry(name.clone()).or_default() += n;
            }
            for (at, (n, worst)) in &o.tasks {
                let e = self.tasks.entry(*at).or_default();
                e.0 += n;
                e.1 = e.1.max(*worst);
            }
            self.paced += o.paced;
            self.long_waits.0 += o.long_waits.0;
            self.long_waits.1 = self.long_waits.1.max(o.long_waits.1);
            self.inputs.0 += o.inputs.0;
            self.inputs.1 = self.inputs.1.max(o.inputs.1);
            for (at, (n, worst, what)) in &o.holds {
                let e = self.holds.entry(*at).or_default();
                e.0 += n;
                if *worst > e.1 {
                    e.1 = *worst;
                    e.2 = what.clone();
                }
            }
            for (name, (n, sum, worst, built, render, layout)) in &o.views {
                let e = self.views.entry(*name).or_default();
                e.4 += *render;
                e.5 += *layout;
                e.0 += n;
                e.1 += *sum;
                e.2 = e.2.max(*worst);
                e.3 += built;
            }
            self.since = match (self.since, o.since) {
                (Some(a), Some(b)) => Some(a.min(b)),
                (a, b) => a.or(b),
            };
        }

        /// The report's lines: frames, then (when any) views and holds. Counts, durations, code
        /// sites and type names only.
        fn lines(&self, secs: f64) -> Vec<String> {
            let t = self;
            let ms = |d: Duration| (d.as_secs_f64() * 1e4).round() / 10.;
            let over = (budget().as_secs_f64() * 1e4).round() / 10.;
            let parts = |p: &[Duration; PARTS]| {
                NAMES.iter().zip(p).filter(|(_, d)| **d >= Duration::from_micros(500)).map(|(n, d)| format!("{n} {}", ms(*d))).collect::<Vec<_>>().join(", ")
            };
            let mut tasks: Vec<_> = t.tasks.iter().collect();
            tasks.sort_unstable_by(|a, b| b.1.1.cmp(&a.1.1));
            let tasks: Vec<String> = tasks.iter().take(6).map(|(at, (n, worst))| format!("{}:{} {n}x worst {}", at.file(), at.line(), ms(*worst))).collect();
            let mut out = vec![format!(
                "hitch census {secs:.0}s: frames over {over} ms {} (2x {}, 4x {}; by largest part: {}) (worst {} ms: {}{}; all: {}{}) | tasks over {over} ms: {} | input over {over} ms {} (worst {} ms) | drawable waits over 100 ms {} (worst {} ms) | paced by the display {}",
                t.frames,
                t.frames_2x,
                t.frames_4x,
                NAMES.iter().zip(t.by_cause).filter(|(_, n)| *n > 0).map(|(name, n)| format!("{name} {n}")).collect::<Vec<_>>().join(", "),
                ms(t.worst_frame.0),
                parts(&t.worst_frame.1),
                t.worst_frame.2.line(),
                parts(&t.frame_sum),
                t.fresh.line(),
                if tasks.is_empty() { "none".into() } else { tasks.join("; ") },
                t.inputs.0,
                ms(t.inputs.1),
                t.long_waits.0,
                ms(t.long_waits.1),
                t.paced,
            )];
            if !t.views.is_empty() {
                let mut views: Vec<_> = t.views.iter().collect();
                views.sort_unstable_by(|a, b| b.1.0.cmp(&a.1.0));
                let views: Vec<String> = views
                    .iter()
                    .take(6)
                    .map(|(name, (n, sum, worst, built, render, layout))| {
                        let name = name.rsplit("::").next().unwrap_or(name);
                        format!(
                            "{name} {n}x avg {} (render {}, layout {}) worst {} (rows built {})",
                            ms(*sum / *n),
                            ms(*render / *n),
                            ms(*layout / *n),
                            ms(*worst),
                            built / u64::from(*n)
                        )
                    })
                    .collect();
                out.push(format!("hitch census frames over {over} ms by own prepaint: {}", views.join("; ")));
            }
            if !t.keyed.is_empty() {
                let mut why: Vec<_> = t.keyed.iter().collect();
                why.sort_unstable_by(|a, b| b.1.cmp(a.1));
                let why: Vec<String> = why.iter().map(|(why, n)| format!("{why} {n}")).collect();
                out.push(format!("hitch census rows built, all frames: {}", why.join(", ")));
            }
            if !t.asked.is_empty() {
                let mut asked: Vec<_> = t.asked.iter().collect();
                asked.sort_unstable_by(|a, b| b.1.cmp(a.1));
                let asked: Vec<String> = asked.iter().take(12).map(|((what, at), n)| format!("{what} {}:{} {n}", at.file(), at.line())).collect();
                out.push(format!("hitch census frames asked for by: {}", asked.join("; ")));
            }
            if !t.events.is_empty() {
                let mut events: Vec<_> = t.events.iter().collect();
                events.sort_unstable_by(|a, b| b.1.cmp(a.1));
                let events: Vec<String> = events.iter().take(12).map(|(name, n)| format!("{name} {n}")).collect();
                out.push(format!("hitch census events that redrew the whole window: {}", events.join(", ")));
            }
            if !t.holds.is_empty() {
                let mut holds: Vec<_> = t.holds.iter().collect();
                holds.sort_unstable_by(|a, b| b.1.1.cmp(&a.1.1));
                let holds: Vec<String> = holds
                    .iter()
                    .take(6)
                    .map(|(at, (n, worst, what))| {
                        let at = at.map_or_else(|| "?".into(), |at| format!("{}:{}", at.file(), at.line()));
                        format!("{at} {n}x worst {} (slowest: {what})", ms(*worst))
                    })
                    .collect();
                out.push(format!("hitch census holds over {over} ms: {}", holds.join("; ")));
            }
            out
        }
    }

    const SLOW_KEPT: usize = 48;

    /// Starts the counting over, for a test that measures one action.
    pub fn restart() {
        let fresh = || Tally { since: Some(Instant::now()), ..Default::default() };
        SESSION.set(fresh());
        TALLY.set(fresh());
        SLOW.take();
    }

    /// The newest frames over the budget one by one, each timed from when counting began.
    pub fn slow_frames() -> Vec<String> {
        let since = SESSION.with_borrow(|s| s.since).or(TALLY.with_borrow(|t| t.since));
        let ms = |d: Duration| (d.as_secs_f64() * 1e4).round() / 10.;
        SLOW.with_borrow(|s| {
            s.iter()
                .map(|(at, total, parts, fresh)| {
                    let parts: Vec<String> = NAMES.iter().zip(parts).filter(|(_, d)| **d >= Duration::from_micros(500)).map(|(n, d)| format!("{n} {}", ms(*d))).collect();
                    let at = since.map_or(Duration::ZERO, |s| at.saturating_duration_since(s));
                    format!("at {} ms: {} ms, {}{}", ms(at), ms(*total), parts.join(", "), fresh.line())
                })
                .collect()
        })
    }

    /// Everything counted since counting began, the last report's tally and the frames since
    /// it together: how long that was, and the report's lines.
    pub fn session() -> (Duration, Vec<String>) {
        let mut all = SESSION.with(|s| s.borrow().clone());
        TALLY.with(|t| all.merge(&t.borrow()));
        let secs = all.since.map_or(Duration::ZERO, |s| s.elapsed());
        let mut lines = all.lines(secs.as_secs_f64());
        let s = *GLASS_SESSION.lock().unwrap_or_else(|e| e.into_inner());
        let g = GLASS.lock().unwrap_or_else(|e| e.into_inner());
        if s.0 + s.1 + g.1 + g.2 > 0 {
            lines.push(format!("hitch census on glass: refreshes missed in motion {}, frames never shown {}", s.0 + g.1, s.1 + g.2));
        }
        (secs, lines)
    }

    static KEPT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

    /// On glass, from the drawables' presented times (any thread): the last frame shown, and
    /// since the last report the refreshes missed between frames in motion and the frames never
    /// shown. What the eye sees, apart from how long frames took to make.
    static GLASS: std::sync::Mutex<(f64, u32, u32)> = std::sync::Mutex::new((0., 0, 0));
    static GLASS_SESSION: std::sync::Mutex<(u32, u32)> = std::sync::Mutex::new((0, 0));
    static GLASS_BUDGET: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(16_667);

    /// Whether the platform should report frames' presented times.
    pub fn glass_wanted() -> bool {
        on()
    }

    /// A frame reached the display at host-clock second `at` (0: it was never shown).
    pub fn shown(at: f64) {
        let refresh = GLASS_BUDGET.load(std::sync::atomic::Ordering::Relaxed) as f64 / 1e6;
        let mut g = GLASS.lock().unwrap_or_else(|e| e.into_inner());
        if at <= 0. {
            g.2 += 1;
            return;
        }
        let gap = at - g.0;
        // Frames 100 ms apart or more are a window at rest, not motion.
        if g.0 > 0. && gap > refresh * 1.5 && gap < 0.1 {
            g.1 += ((gap / refresh).round() as u32).saturating_sub(1).max(1);
        }
        g.0 = at;
    }

    /// `(missed refreshes, frames never shown)` since the last call, kept for [`session`] too.
    fn glass_take() -> (u32, u32) {
        let mut g = GLASS.lock().unwrap_or_else(|e| e.into_inner());
        let out = (g.1, g.2);
        g.1 = 0;
        g.2 = 0;
        drop(g);
        let mut s = GLASS_SESSION.lock().unwrap_or_else(|e| e.into_inner());
        s.0 += out.0;
        s.1 += out.1;
        out
    }

    pub(crate) fn on() -> bool {
        super::redraw_census::on() || KEPT.load(std::sync::atomic::Ordering::Relaxed)
    }

    /// Counts hitches from now on without `GPUI_MEDIA_CENSUS`, in memory only: nothing is
    /// printed, and [`session`] reads the tally.
    pub fn keep() {
        KEPT.store(true, std::sync::atomic::Ordering::Relaxed);
    }

    /// Whether hitches are counted, by the census or by [`keep`].
    pub fn counting() -> bool {
        on()
    }

    /// The display's frame interval the census measures against, in milliseconds.
    pub fn budget_ms() -> f64 {
        budget().as_secs_f64() * 1e3
    }

    /// Times one frame callback from here to the guard's drop.
    pub(crate) fn frame() -> Option<FrameGuard> {
        if !on() {
            return None;
        }
        FRAME.with(|f| *f.borrow_mut() = Some((Instant::now(), [Duration::ZERO; PARTS])));
        VIEWS.with(|v| *v.borrow_mut() = FrameViews::default());
        FRESH.take();
        Some(FrameGuard)
    }

    /// `took` spent in part `ix` of the frame under way.
    pub fn part(ix: usize, took: Duration) {
        FRAME.with(|f| {
            if let Some((_, parts)) = f.borrow_mut().as_mut() {
                parts[ix] += took;
            }
        });
    }

    /// What the frame under way has counted in its parts so far.
    pub(crate) fn parts_sum() -> Duration {
        FRAME.with(|f| f.borrow().as_ref().map_or(Duration::ZERO, |(_, p)| p[..OTHER].iter().sum()))
    }

    /// Leaves the frame under way uncounted: it did more than draw.
    pub fn forget_frame() {
        FRAME.with(|f| f.borrow_mut().take());
    }

    pub(crate) struct FrameGuard;

    impl Drop for FrameGuard {
        fn drop(&mut self) {
            let Some((start, mut parts)) = FRAME.with(|f| f.borrow_mut().take()) else { return };
            let total = start.elapsed();
            let budget = budget();
            if total <= budget {
                return;
            }
            // Over only by up to two refreshes' wait for a drawable: the display pacing the
            // frame, which the glass tally judges. Counted apart; a longer wait is a stall.
            if total.saturating_sub(parts[DRAWABLE_WAIT]) <= budget && parts[DRAWABLE_WAIT] <= budget * 2 {
                TALLY.with(|t| t.borrow_mut().paced += 1);
                return;
            }
            let known: Duration = parts[..OTHER].iter().sum();
            parts[OTHER] = total.saturating_sub(known);
            let wait = parts[DRAWABLE_WAIT];
            // The parts past `OTHER` are within platform draw: it keeps what is left, its encoding.
            parts[DRAW] = parts[DRAW].saturating_sub(parts[OTHER + 1..].iter().sum());
            TALLY.with(|t| {
                let mut t = t.borrow_mut();
                t.frames += 1;
                t.frames_2x += u32::from(total > budget * 2);
                t.frames_4x += u32::from(total > budget * 4);
                if wait > Duration::from_millis(100) {
                    t.long_waits.0 += 1;
                    t.long_waits.1 = t.long_waits.1.max(wait);
                }
                let cause = (0..parts.len()).max_by_key(|&i| parts[i]).unwrap_or(OTHER);
                t.by_cause[cause] += 1;
                for (sum, p) in t.frame_sum.iter_mut().zip(parts) {
                    *sum += p;
                }
                let fresh = FRESH.get();
                t.fresh.merge(&fresh);
                SLOW.with_borrow_mut(|s| {
                    if s.len() == SLOW_KEPT {
                        s.pop_front();
                    }
                    s.push_back((start, total, parts, fresh));
                });
                if total > t.worst_frame.0 {
                    t.worst_frame = (total, parts, fresh);
                }
                VIEWS.with(|v| {
                    let v = v.borrow();
                    if let Some(&(name, entity, own)) = v.own.iter().max_by_key(|(_, _, d)| *d) {
                        let name = VIEW_NAMES.with(|n| n.borrow().get(&entity).copied()).unwrap_or(name);
                        let e = t.views.entry(name).or_default();
                        e.0 += 1;
                        e.1 += own;
                        e.2 = e.2.max(own);
                        e.3 += v.keyed_built;
                        if let Some(&(_, render, layout)) = v.split.iter().find(|(e, _, _)| *e == entity) {
                            e.4 += render;
                            e.5 += layout;
                        }
                    }
                });
            });
        }
    }

    /// A foreground task that ran `took`, spawned at `at`.
    pub fn task(at: &'static Location<'static>, took: Duration) {
        if !on() || took <= budget() {
            return;
        }
        TALLY.with(|t| {
            let mut t = t.borrow_mut();
            let e = t.tasks.entry(at).or_default();
            e.0 += 1;
            e.1 = e.1.max(took);
        });
    }

    /// A held frame waited `waited` beyond its own drawing; `slowest` is what took longest.
    pub(crate) fn hold(site: Option<&'static Location<'static>>, waited: Duration, slowest: Option<(Duration, String)>) {
        if !on() || waited <= budget() {
            return;
        }
        TALLY.with(|t| {
            let mut t = t.borrow_mut();
            let e = t.holds.entry(site).or_default();
            e.0 += 1;
            if waited > e.1 {
                e.1 = waited;
                e.2 = slowest.map_or_else(|| "nothing".into(), |(d, what)| format!("{what} {} ms", (d.as_secs_f64() * 1e4).round() / 10.));
            }
        });
    }

    /// An input event whose dispatch took `took`.
    pub(crate) fn input(took: Duration) {
        if !on() || took <= budget() {
            return;
        }
        TALLY.with(|t| {
            let mut t = t.borrow_mut();
            t.inputs.0 += 1;
            t.inputs.1 = t.inputs.1.max(took);
        });
    }

    pub(crate) fn report(now: Instant) {
        TALLY.with(|t| {
            let mut t = t.borrow_mut();
            let since = *t.since.get_or_insert(now);
            if now.duration_since(since) < Duration::from_secs(10) {
                return;
            }
            let (missed, unseen) = glass_take();
            if super::redraw_census::on() {
                super::redraw_census::stamp();
                for line in t.lines(now.duration_since(since).as_secs_f64()) {
                    eprintln!("{line}");
                }
                eprintln!("hitch census on glass: refreshes missed in motion {missed}, frames never shown {unseen}");
            }
            SESSION.with(|s| s.borrow_mut().merge(&t));
            *t = Tally { since: Some(now), ..Tally::default() };
        });
    }
}

pub mod draw_stats {
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicU64, Ordering};
    use scheduler::Instant;

    static PROBING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    static PROBES: Mutex<Vec<(&'static str, u64, u64)>> = Mutex::new(Vec::new());

    /// Starts or stops [`probe`] and [`probe_since`] recording.
    pub fn probes_on(on: bool) {
        PROBING.store(on, Ordering::Relaxed);
    }

    /// When probes record, now: hand it to [`probe_since`] when the work is done.
    pub fn probe_start() -> Option<Instant> {
        PROBING.load(Ordering::Relaxed).then(Instant::now)
    }

    /// One run of `name`, timed from [`probe_start`].
    pub fn probe_since(name: &'static str, from: Option<Instant>) {
        if let Some(from) = from {
            probe(name, from.elapsed());
        }
    }

    /// One run of `name` that took `took`; any thread.
    pub fn probe(name: &'static str, took: std::time::Duration) {
        if !PROBING.load(Ordering::Relaxed) {
            return;
        }
        let mut v = PROBES.lock().unwrap_or_else(|e| e.into_inner());
        match v.iter_mut().find(|p| p.0 == name) {
            Some(p) => {
                p.1 += 1;
                p.2 += took.as_nanos() as u64;
            }
            None => v.push((name, 1, took.as_nanos() as u64)),
        }
    }

    /// Each probe's `(name, runs, nanoseconds)` since the last call.
    pub fn probes_take() -> Vec<(&'static str, u64, u64)> {
        std::mem::take(&mut *PROBES.lock().unwrap_or_else(|e| e.into_inner()))
    }

    static DRAWS: AtomicU64 = AtomicU64::new(0);
    static NANOS: AtomicU64 = AtomicU64::new(0);
    static PRESENTS: AtomicU64 = AtomicU64::new(0);
    static ROOT: AtomicU64 = AtomicU64::new(0);
    static MODEL: AtomicU64 = AtomicU64::new(0);

    /// A draw that redrew every view because the root, or a model, changed.
    pub(crate) fn whole(root: bool) {
        if root { &ROOT } else { &MODEL }.fetch_add(1, Ordering::Relaxed);
    }

    /// `(root, model)` whole-window draws since the last call.
    pub fn whole_take() -> (u64, u64) {
        (ROOT.swap(0, Ordering::Relaxed), MODEL.swap(0, Ordering::Relaxed))
    }

    static PHASES: [AtomicU64; 4] = [const { AtomicU64::new(0) }; 4];

    /// `GPUI_FRAME_LOG`: each draw's time and phases on stderr.
    pub fn frame_log() -> bool {
        static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        *ON.get_or_init(|| std::env::var_os("GPUI_FRAME_LOG").is_some())
    }

    /// Time in the root's request layout (renders included), layout, prepaint, and paint.
    pub(crate) fn phases(took: [std::time::Duration; 4]) {
        for (sum, t) in PHASES.iter().zip(took) {
            sum.fetch_add(t.as_nanos() as u64, Ordering::Relaxed);
        }
        if frame_log() {
            let why = super::redraw_census::frame_causes();
            eprintln!("[phases] {:?} {why}", took.map(|t| (t.as_secs_f64() * 1e5).round() / 1e2));
        }
    }

    /// Nanoseconds in each of [`phases`] since the last call.
    pub fn phases_take() -> [u64; 4] {
        PHASES.each_ref().map(|p| p.swap(0, Ordering::Relaxed))
    }

    static VIEWS_ON: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    static VIEWS: Mutex<Vec<(&'static str, u64, [u64; 2], u32)>> = Mutex::new(Vec::new());

    /// Whether views time their prepaint and paint, for [`views_take`].
    pub fn views_on() -> bool {
        VIEWS_ON.load(Ordering::Relaxed) || super::hitch::on()
    }

    /// Starts or stops timing each view's prepaint and paint, children included.
    pub fn views_time(on: bool) {
        VIEWS_ON.store(on, Ordering::Relaxed);
    }

    pub(crate) fn view(name: &'static str, entity: u64, phase: usize, took: std::time::Duration) {
        if !VIEWS_ON.load(Ordering::Relaxed) {
            return;
        }
        let mut v = VIEWS.lock().unwrap_or_else(|e| e.into_inner());
        let at = match v.iter().position(|(n, e, ..)| *n == name && *e == entity) {
            Some(at) => at,
            None => {
                v.push((name, entity, [0; 2], 0));
                v.len() - 1
            }
        };
        v[at].2[phase] += took.as_nanos() as u64;
        v[at].3 += (phase == 0) as u32;
    }

    /// Each timed view's `(type, entity, [prepaint, paint] nanoseconds, prepaints)` since the last call.
    pub fn views_take() -> Vec<(&'static str, u64, [u64; 2], u32)> {
        std::mem::take(&mut *VIEWS.lock().unwrap_or_else(|e| e.into_inner()))
    }

    static LIST: [AtomicU64; 3] = [const { AtomicU64::new(0) }; 3];

    pub(crate) fn list(phase: usize, took: std::time::Duration) {
        LIST[phase].fetch_add(took.as_nanos() as u64, Ordering::Relaxed);
    }

    /// Nanoseconds lists spent building, laying out and prepainting the items they draw.
    pub fn list_take() -> [u64; 3] {
        LIST.each_ref().map(|p| p.swap(0, Ordering::Relaxed))
    }

    static KEYED_BUILT: AtomicU64 = AtomicU64::new(0);
    static KEYED_REPLAYED: AtomicU64 = AtomicU64::new(0);

    pub(crate) fn keyed(replayed: bool) {
        if !replayed {
            super::hitch::keyed_built();
        }
        if replayed { &KEYED_REPLAYED } else { &KEYED_BUILT }.fetch_add(1, Ordering::Relaxed);
    }

    /// `(built, replayed)` keyed subtrees since the last call.
    pub fn keyed_take() -> (u64, u64) {
        (KEYED_BUILT.swap(0, Ordering::Relaxed), KEYED_REPLAYED.swap(0, Ordering::Relaxed))
    }

    /// `more`: another frame is already asked for. A gap counts only after such a frame; after any
    /// other, nothing was due, however soon the next one came.
    pub(crate) fn presented(took: std::time::Duration, more: bool) {
        PRESENTS.fetch_add(1, Ordering::Relaxed);
        keep(&PRESENT_MICROS, took);
        let now = Instant::now();
        let last = LAST_PRESENT.lock().unwrap_or_else(|e| e.into_inner()).replace((now, more));
        if let Some((last, true)) = last {
            keep(&GAP_MICROS, now - last);
        }
    }

    static LAST_PRESENT: Mutex<Option<(Instant, bool)>> = Mutex::new(None);
    static GAP_MICROS: Mutex<Vec<u32>> = Mutex::new(Vec::new());

    /// Gaps between presents in motion (under 100 ms; longer ones are a window at rest) since
    /// the last call: `[p50, p95, p99, max]` milliseconds, and how many took over one and a half
    /// `frame_ms`, a missed vsync.
    pub fn motion_take(frame_ms: f64) -> ([f64; 4], usize, usize) {
        let mut v: Vec<u32> = std::mem::take(&mut *GAP_MICROS.lock().unwrap_or_else(|e| e.into_inner()))
            .into_iter()
            .filter(|us| *us < 100_000)
            .collect();
        if v.is_empty() {
            return ([0.; 4], 0, 0);
        }
        v.sort_unstable();
        let at = |q: f64| v[((v.len() - 1) as f64 * q).round() as usize] as f64 / 1000.;
        let missed = v.iter().filter(|us| **us as f64 / 1000. > frame_ms * 1.5).count();
        ([at(0.5), at(0.95), at(0.99), at(1.)], missed, v.len())
    }

    /// Stages of a draw timed on their own: copying clean views' primitives, the scene's sort.
    pub(crate) const REPLAY: usize = 0;
    pub(crate) const FINISH: usize = 1;
    static STAGE_NANOS: [AtomicU64; 2] = [AtomicU64::new(0), AtomicU64::new(0)];
    static STAGE_ITEMS: [AtomicU64; 2] = [AtomicU64::new(0), AtomicU64::new(0)];

    pub(crate) struct Stage(usize, Instant);

    impl Stage {
        pub(crate) fn start(stage: usize, items: usize) -> Self {
            STAGE_ITEMS[stage].fetch_add(items as u64, Ordering::Relaxed);
            Self(stage, Instant::now())
        }
    }

    impl Drop for Stage {
        fn drop(&mut self) {
            STAGE_NANOS[self.0].fetch_add(self.1.elapsed().as_nanos() as u64, Ordering::Relaxed);
        }
    }

    /// `[(ms, items)]` per stage since the last call: replay, then finish.
    pub fn stages_take() -> [(f64, u64); 2] {
        [0, 1].map(|i| (STAGE_NANOS[i].swap(0, Ordering::Relaxed) as f64 / 1e6, STAGE_ITEMS[i].swap(0, Ordering::Relaxed)))
    }

    const KEPT: usize = 4096;
    static DRAW_MICROS: Mutex<Vec<u32>> = Mutex::new(Vec::new());
    static PRESENT_MICROS: Mutex<Vec<u32>> = Mutex::new(Vec::new());

    fn keep(into: &Mutex<Vec<u32>>, took: std::time::Duration) {
        let mut v = into.lock().unwrap_or_else(|e| e.into_inner());
        if v.len() < KEPT {
            v.push(took.as_micros().min(u32::MAX as u128) as u32);
        }
    }

    fn spread(from: &Mutex<Vec<u32>>) -> [f64; 3] {
        let mut v = std::mem::take(&mut *from.lock().unwrap_or_else(|e| e.into_inner()));
        if v.is_empty() {
            return [0.; 3];
        }
        v.sort_unstable();
        let at = |q: f64| v[((v.len() - 1) as f64 * q).round() as usize] as f64 / 1000.;
        [at(0.5), at(0.95), at(1.)]
    }

    /// Texture writes, their bytes and nanoseconds; atlas pages made, and theirs.
    static UPLOADS: [AtomicU64; 5] = [const { AtomicU64::new(0) }; 5];

    /// A texture write from the CPU: atlas tiles, pictures, video frames.
    pub fn uploaded(bytes: usize, took: std::time::Duration) {
        UPLOADS[0].fetch_add(1, Ordering::Relaxed);
        UPLOADS[1].fetch_add(bytes as u64, Ordering::Relaxed);
        UPLOADS[2].fetch_add(took.as_nanos() as u64, Ordering::Relaxed);
    }

    /// The atlas made another page.
    pub fn page_made(took: std::time::Duration) {
        UPLOADS[3].fetch_add(1, Ordering::Relaxed);
        UPLOADS[4].fetch_add(took.as_nanos() as u64, Ordering::Relaxed);
    }

    /// 0 unknown, 1 storage buffers, 2 a texture: how the renderer hands the GPU its instances.
    static TRANSPORT: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

    pub fn set_instance_transport(texture: bool) {
        TRANSPORT.store(if texture { 2 } else { 1 }, std::sync::atomic::Ordering::Relaxed);
    }

    /// Whether instances go to the GPU in a texture (GLES without vertex storage buffers).
    pub fn instance_transport() -> Option<bool> {
        match TRANSPORT.load(std::sync::atomic::Ordering::Relaxed) {
            0 => None,
            v => Some(v == 2),
        }
    }

    static PRESENT_PARTS: Mutex<(u32, [std::time::Duration; 3])> = Mutex::new((0, [std::time::Duration::ZERO; 3]));

    /// A platform draw's parts: waiting for a buffer, recording and submitting the GPU's work,
    /// and handing the frame to the compositor.
    pub fn present_parts(parts: [std::time::Duration; 3]) {
        let mut p = PRESENT_PARTS.lock().unwrap_or_else(|e| e.into_inner());
        p.0 += 1;
        for (sum, d) in p.1.iter_mut().zip(parts) {
            *sum += d;
        }
    }

    /// How many platform draws since the last call, and their parts' summed time.
    pub fn present_parts_take() -> (u32, [std::time::Duration; 3]) {
        std::mem::take(&mut *PRESENT_PARTS.lock().unwrap_or_else(|e| e.into_inner()))
    }

    static SELF_TEST_ASKED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    static SELF_TEST: Mutex<Option<Vec<String>>> = Mutex::new(None);

    /// Asks the platform to time the GPU on its next frame drawn (where it can).
    pub fn ask_self_test() {
        SELF_TEST_ASKED.store(true, std::sync::atomic::Ordering::Relaxed);
    }

    /// Whether a self-test was asked for since the last call.
    pub fn self_test_asked() -> bool {
        SELF_TEST_ASKED.swap(false, std::sync::atomic::Ordering::Relaxed)
    }

    /// The asked self-test's lines.
    pub fn self_test_done(lines: Vec<String>) {
        *SELF_TEST.lock().unwrap_or_else(|e| e.into_inner()) = Some(lines);
    }

    /// The asked self-test's lines, once it has run.
    pub fn self_test_take() -> Option<Vec<String>> {
        SELF_TEST.lock().unwrap_or_else(|e| e.into_inner()).take()
    }

    static FILL: Mutex<(u32, [f64; 7])> = Mutex::new((0, [0.; 7]));

    /// A drawn frame's [`crate::Scene::fill`], and the share of the target it redrew.
    pub fn fill(kinds: [f32; 6], redrawn: f32) {
        let mut f = FILL.lock().unwrap_or_else(|e| e.into_inner());
        f.0 += 1;
        for (sum, v) in f.1.iter_mut().zip(kinds.into_iter().chain([redrawn])) {
            *sum += f64::from(v);
        }
    }

    /// Mean per frame since the last call of each [`fill`] figure, and how many frames.
    pub fn fill_take() -> (u32, [f64; 7]) {
        let (n, sums) = std::mem::take(&mut *FILL.lock().unwrap_or_else(|e| e.into_inner()));
        (n, sums.map(|v| if n == 0 { 0. } else { v / f64::from(n) }))
    }

    static KEYBOARD: Mutex<Vec<(std::time::Duration, std::time::Duration)>> = Mutex::new(Vec::new());

    /// A soft keyboard came up: how long from the finger's lift to the ask, and from the ask to
    /// the keyboard's first inset.
    pub fn keyboard(tap: std::time::Duration, shown: std::time::Duration) {
        let mut k = KEYBOARD.lock().unwrap_or_else(|e| e.into_inner());
        if k.len() >= 16 {
            k.remove(0);
        }
        k.push((tap, shown));
    }

    /// The last keyboard openings, oldest first.
    pub fn keyboards() -> Vec<(std::time::Duration, std::time::Duration)> {
        KEYBOARD.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    /// Since the last call: texture writes, their bytes and nanoseconds; atlas pages made, and
    /// theirs.
    pub fn uploads_take() -> [u64; 5] {
        std::array::from_fn(|i| UPLOADS[i].swap(0, Ordering::Relaxed))
    }

    /// Each draw's and each present's time in microseconds since the last call (at most 4096
    /// of each), and the gaps between presents.
    pub fn micros_take() -> (Vec<u32>, Vec<u32>, Vec<u32>) {
        let take = |m: &Mutex<Vec<u32>>| std::mem::take(&mut *m.lock().unwrap_or_else(|e| e.into_inner()));
        (take(&DRAW_MICROS), take(&PRESENT_MICROS), take(&GAP_MICROS))
    }

    /// `[p50, p95, max]` milliseconds of draws and of presents since the last call.
    pub fn spread_take() -> ([f64; 3], [f64; 3]) {
        (spread(&DRAW_MICROS), spread(&PRESENT_MICROS))
    }

    pub(crate) struct Timed(Instant);

    impl Timed {
        pub(crate) fn start() -> Self {
            Self(Instant::now())
        }
    }

    impl Drop for Timed {
        fn drop(&mut self) {
            super::redraw_census::drew();
            DRAWS.fetch_add(1, Ordering::Relaxed);
            NANOS.fetch_add(self.0.elapsed().as_nanos() as u64, Ordering::Relaxed);
            if frame_log() {
                eprintln!("[frame] {:.3} ms", self.0.elapsed().as_secs_f64() * 1e3);
            }
            keep(&DRAW_MICROS, self.0.elapsed());
        }
    }

    /// `(draws, nanoseconds drawing, presents)` since the last take.
    pub fn take() -> (u64, u64, u64) {
        (
            DRAWS.swap(0, Ordering::Relaxed),
            NANOS.swap(0, Ordering::Relaxed),
            PRESENTS.swap(0, Ordering::Relaxed),
        )
    }
}

/// An animation whose frames together pass this many bytes uploads each frame as it is shown
/// and gives the last one back, rather than keeping a tile per frame.
const STREAM_FRAMES_FROM: usize = 2 << 20;

thread_local! {
    static ANIMATIONS_HELD: Cell<Option<Duration>> = const { Cell::new(None) };
}

/// Held, animations keep the frame they show and stay where they are drawn, so two renders of
/// one frame can be compared.
pub fn hold_animations(held: bool) {
    let at = Instant::now().saturating_duration_since(crate::elements::anim_epoch());
    ANIMATIONS_HELD.set(held.then_some(at));
}

/// Where on the shared animation clock a hold stopped it.
pub fn animations_held() -> Option<Duration> {
    ANIMATIONS_HELD.get()
}

/// Names frame `frame` of `image` among every frame a compositor layer is handed.
fn frame_key(image: &RenderImage, frame: usize) -> u64 {
    (image.id.0 as u64) << 24 | frame as u64 & 0xFF_FFFF
}

/// `image`'s ink as fractions of its frame: `None` where it reaches every edge, an empty
/// rectangle where every pixel is clear.
fn ink_part(image: &RenderImage) -> Option<Bounds<f32>> {
    let (w, h) = (image.size(0).width.0 as f32, image.size(0).height.0 as f32);
    match image.ink() {
        Some([0, 0, r, b]) if r as f32 == w && b as f32 == h => None,
        Some([l, t, r, b]) => Some(Bounds {
            origin: point(l as f32 / w, t as f32 / h),
            size: size((r - l) as f32 / w, (b - t) as f32 / h),
        }),
        None => Some(Bounds::default()),
    }
}

fn tally(t: &mut Vec<(&'static str, u32)>, why: &'static str) {
    match t.iter_mut().find(|(w, _)| *w == why) {
        Some((_, n)) => *n += 1,
        None => t.push((why, 1)),
    }
}

fn covers_hash(covers: &[crate::MediaCover]) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = collections::FxHasher::default();
    for c in covers {
        (c.rect.origin.x.0, c.rect.origin.y.0, c.rect.size.width.0, c.rect.size.height.0).hash(&mut h);
        for b in &c.blend {
            b.map(f32::to_bits).hash(&mut h);
        }
    }
    h.finish()
}

fn streams_frames(data: &RenderImage) -> bool {
    let s = data.size(0);
    s.width.0.max(0) as usize * s.height.0.max(0) as usize * 4 * data.frame_count() > STREAM_FRAMES_FROM
}

/// A held frame: drawn, then drawn again as what it waits for lands (each draw's effects
/// flushed, so work they defer can join), and shown once complete or out of time.
fn draw_held(handle: &AnyWindowHandle, cx: &mut crate::AsyncApp, force_render: bool) {
    let mut arena = handle
        .update(cx, |_, window, cx| {
            if force_render {
                window.refresh();
            }
            window.draw(cx)
        })
        .log_err();
    while arena.is_some() && cx.update(|cx| cx.settle_held()) {
        arena = handle
            .update(cx, |_, window, cx| {
                if let Some(a) = arena.take() {
                    a.clear(cx);
                }
                let sliding = window.sliding();
                window.draws_again = true;
                let arena = window.draw(cx);
                window.draws_again = false;
                // A slide under way is not over for a draw that had nothing of it to redo.
                if sliding {
                    window.slid.set(window.draw_count);
                }
                arena
            })
            .log_err();
    }
    cx.update(|cx| {
        cx.frame_hold.until = None;
        cx.frame_hold.fresh.clear();
        // Out of time: each runs once more without waiting, so it hands its work back.
        let now = Instant::now();
        for (wait, _) in std::mem::take(&mut cx.frame_hold.waits) {
            wait(cx, now);
        }
    });
    handle
        .update(cx, |_, window, cx| {
            window.present();
            if let Some(a) = arena {
                a.clear(cx);
            }
        })
        .log_err();
}
