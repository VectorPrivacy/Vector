use crate::{App, EntityId, SharedString, SharedUri, Task};
use collections::FxHashMap;
use futures::{Future, TryFutureExt};

use std::cell::RefCell;
use std::fmt::Debug;
use std::hash::{BuildHasher, Hash};
use std::marker::PhantomData;
use std::mem;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::{Arc, Condvar, Mutex};

/// The views drawing without an asset, and whether each is its window's root.
pub(crate) type Askers = FxHashMap<EntityId, bool>;

/// Redraws what drew without an asset. Keyed rows waiting on it marked themselves volatile, so
/// the rest replay. A root that asked while rendering, not through an element of its own, may
/// have handed the gap on to views inside it, so it redraws whole.
#[track_caller]
pub(crate) fn tell(views: Askers, cx: &mut App) {
    for (view, root) in views {
        if root { cx.notify(view) } else { cx.notify_motion(view) }
    }
}

pub(crate) struct CachedLoad<T> {
    state: Rc<RefCell<CachedLoadState<T>>>,
    done: Arc<Done<T>>,
    // Keep the owner outside the state so publishing a result cannot cancel its own task.
    _task: Task<()>,
}

enum CachedLoadState<T> {
    Loading(Askers),
    Loaded(T),
}

/// Where the background load leaves its result, so a held frame can take it without the
/// foreground hop.
struct Done<T> {
    slot: Mutex<Option<T>>,
    ready: Condvar,
}

impl<T: Clone + Send + 'static> CachedLoad<T> {
    pub(crate) fn new(future: impl Future<Output = T> + Send + 'static, cx: &App) -> Self {
        let state = Rc::new(RefCell::new(CachedLoadState::Loading(Askers::default())));
        let done = Arc::new(Done { slot: Mutex::new(None), ready: Condvar::new() });
        let task = cx.background_executor().spawn({
            let done = done.clone();
            async move {
                let result = future.await;
                *done.slot.lock().unwrap_or_else(|e| e.into_inner()) = Some(result);
                done.ready.notify_all();
            }
        });
        let task = cx.spawn({
            let state = Rc::downgrade(&state);
            let done = done.clone();
            async move |cx| {
                task.await;
                let Some(state) = state.upgrade() else {
                    return;
                };
                let Some(views) = publish(&state, &done) else {
                    return;
                };
                cx.update(|cx| {
                    tell(views, cx);
                });
            }
        });
        Self { state, done, _task: task }
    }

    /// Wait for the load until `deadline`; returns the views to notify once it lands.
    pub(crate) fn settle(&self, deadline: scheduler::Instant) -> Option<Askers> {
        if matches!(&*self.state.borrow(), CachedLoadState::Loaded(_)) {
            return None;
        }
        {
            let mut slot = self.done.slot.lock().unwrap_or_else(|e| e.into_inner());
            // A browser's UI thread may not block: only a load already done counts.
            if cfg!(target_family = "wasm") && slot.is_none() {
                return None;
            }
            while slot.is_none() {
                let left = deadline.saturating_duration_since(scheduler::Instant::now());
                if left.is_zero() {
                    return None;
                }
                slot = self.done.ready.wait_timeout(slot, left).unwrap_or_else(|e| e.into_inner()).0;
            }
        }
        publish(&self.state, &self.done)
    }

    /// Whether there is nothing to draw yet. A finished load that no view drew without is taken
    /// at once, ahead of the foreground hop that would bring it.
    pub(crate) fn is_loading(&self) -> bool {
        let unseen = match &*self.state.borrow() {
            CachedLoadState::Loaded(_) => return false,
            CachedLoadState::Loading(views) => views.is_empty(),
        };
        !(unseen && publish(&self.state, &self.done).is_some())
    }

    pub(crate) fn get(&self) -> Option<T> {
        match &*self.state.borrow() {
            CachedLoadState::Loading(_) => None,
            CachedLoadState::Loaded(result) => Some(result.clone()),
        }
    }

    pub(crate) fn use_by(&self, view: EntityId, root: bool) -> Option<T> {
        match &mut *self.state.borrow_mut() {
            CachedLoadState::Loading(views) => {
                *views.entry(view).or_default() |= root;
                None
            }
            CachedLoadState::Loaded(result) => Some(result.clone()),
        }
    }
}

fn publish<T>(state: &RefCell<CachedLoadState<T>>, done: &Done<T>) -> Option<Askers> {
    if matches!(&*state.borrow(), CachedLoadState::Loaded(_)) {
        return None;
    }
    let result = done.slot.lock().unwrap_or_else(|e| e.into_inner()).take()?;
    match mem::replace(&mut *state.borrow_mut(), CachedLoadState::Loaded(result)) {
        CachedLoadState::Loading(views) => Some(views),
        CachedLoadState::Loaded(_) => None,
    }
}

/// An enum representing
#[derive(Debug, PartialEq, Eq, Hash, Clone)]
pub enum Resource {
    /// This resource is at a given URI
    Uri(SharedUri),
    /// This resource is at a given path in the file system
    Path(Arc<Path>),
    /// This resource is embedded in the application binary
    Embedded(SharedString),
}

impl From<SharedUri> for Resource {
    fn from(value: SharedUri) -> Self {
        Self::Uri(value)
    }
}

impl From<PathBuf> for Resource {
    fn from(value: PathBuf) -> Self {
        Self::Path(value.into())
    }
}

impl From<Arc<Path>> for Resource {
    fn from(value: Arc<Path>) -> Self {
        Self::Path(value)
    }
}

/// A trait for asynchronous asset loading.
pub trait Asset: 'static {
    /// The source of the asset.
    type Source: Clone + Hash + Send;

    /// The loaded asset
    type Output: Clone + Send;

    /// Load the asset asynchronously
    fn load(
        source: Self::Source,
        cx: &mut App,
    ) -> impl Future<Output = Self::Output> + Send + 'static;

    /// Whether a held frame ([`App::hold_next_frame`]) waits for this load: true for local
    /// work, false for anything on the network.
    fn holds_frame(_source: &Self::Source) -> bool {
        false
    }
}

/// An asset Loader which logs the [`Err`] variant of a [`Result`] during loading
pub enum AssetLogger<T> {
    #[doc(hidden)]
    _Phantom(PhantomData<T>, &'static dyn crate::seal::Sealed),
}

impl<T, R, E> Asset for AssetLogger<T>
where
    T: Asset<Output = Result<R, E>>,
    R: Clone + Send,
    E: Clone + Send + Debug,
{
    type Source = T::Source;

    type Output = T::Output;

    fn load(
        source: Self::Source,
        cx: &mut App,
    ) -> impl Future<Output = Self::Output> + Send + 'static {
        let load = T::load(source, cx);
        load.inspect_err(|e| log::error!("Failed to load asset: {:?}", e))
    }

    fn holds_frame(source: &Self::Source) -> bool {
        T::holds_frame(source)
    }
}

/// Use a quick, non-cryptographically secure hash function to get an identifier from data
pub fn hash<T: Hash>(data: &T) -> u64 {
    collections::FxBuildHasher.hash_one(data)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AppContext, TestAppContext};
    use futures::channel::oneshot;
    use std::{
        cell::Cell,
        collections::VecDeque,
        hash::{Hash, Hasher},
        rc::Rc,
        sync::{
            Arc, Mutex,
            atomic::{AtomicUsize, Ordering},
        },
    };

    #[gpui::test]
    fn cached_load_caches_success_and_error(cx: &mut TestAppContext) {
        let successful_load =
            cx.update(|cx| CachedLoad::new(async { Ok::<_, &'static str>(42) }, cx));
        let failed_load =
            cx.update(|cx| CachedLoad::new(async { Err::<i32, _>("load failed") }, cx));

        assert_eq!(successful_load.get(), None);
        assert_eq!(failed_load.get(), None);

        cx.run_until_parked();

        assert_eq!(successful_load.get(), Some(Ok(42)));
        assert_eq!(successful_load.get(), Some(Ok(42)));
        assert_eq!(failed_load.get(), Some(Err("load failed")));
        assert_eq!(failed_load.get(), Some(Err("load failed")));
    }

    #[gpui::test]
    fn a_finished_load_is_taken_before_the_foreground_hears_unless_a_view_waits(cx: &mut TestAppContext) {
        let [unseen, waited] = std::array::from_fn(|_| cx.update(|cx| CachedLoad::new(std::future::pending::<i32>(), cx)));
        assert!(unseen.is_loading());
        assert_eq!(waited.use_by(cx.update(|cx| cx.new(|_| ())).entity_id(), false), None);
        for load in [&unseen, &waited] {
            *load.done.slot.lock().unwrap() = Some(42);
        }
        assert!(!unseen.is_loading());
        assert_eq!(unseen.get(), Some(42));
        assert!(waited.is_loading(), "the view that drew without it is still to be told");
        assert!(waited.settle(scheduler::Instant::now()).is_some_and(|views| views.len() == 1));
        assert_eq!(waited.get(), Some(42));
    }

    #[gpui::test]
    fn completed_load_without_subscribers_is_cached_and_deduplicated(cx: &mut TestAppContext) {
        let (sender, receiver) = oneshot::channel();
        let source = TestAssetSource::new(1, [receiver]);

        assert_eq!(cx.update(|cx| cx.fetch_asset::<TestAsset>(&source)), None);
        assert_eq!(cx.update(|cx| cx.fetch_asset::<TestAsset>(&source)), None);
        assert_eq!(source.load_count(), 1);

        assert!(sender.send(Ok(42)).is_ok());
        cx.run_until_parked();

        assert_eq!(
            cx.update(|cx| cx.fetch_asset::<TestAsset>(&source)),
            Some(Ok(42))
        );
        assert_eq!(
            cx.update(|cx| cx.fetch_asset::<TestAsset>(&source)),
            Some(Ok(42))
        );
        assert_eq!(source.load_count(), 1);
    }

    #[gpui::test]
    fn load_completion_notifies_each_observing_entity_once(cx: &mut TestAppContext) {
        let (sender, receiver) = oneshot::channel::<i32>();
        let load = cx.update(|cx| {
            CachedLoad::new(
                async move { receiver.await.expect("test sends a result") },
                cx,
            )
        });
        let first_notification_count = Rc::new(Cell::new(0));
        let second_notification_count = Rc::new(Cell::new(0));
        let (first_entity, second_entity) = cx.update(|cx| {
            let first_entity = cx.new(|_| ());
            let second_entity = cx.new(|_| ());
            cx.observe(&first_entity, {
                let first_notification_count = first_notification_count.clone();
                move |_, _| first_notification_count.set(first_notification_count.get() + 1)
            })
            .detach();
            cx.observe(&second_entity, {
                let second_notification_count = second_notification_count.clone();
                move |_, _| second_notification_count.set(second_notification_count.get() + 1)
            })
            .detach();
            (first_entity, second_entity)
        });

        assert_eq!(load.use_by(first_entity.entity_id(), false), None);
        assert_eq!(load.use_by(first_entity.entity_id(), false), None);
        assert_eq!(load.use_by(second_entity.entity_id(), false), None);

        assert!(sender.send(42).is_ok());
        cx.run_until_parked();

        assert_eq!(first_notification_count.get(), 1);
        assert_eq!(second_notification_count.get(), 1);
        assert_eq!(load.use_by(first_entity.entity_id(), false), Some(42));
        assert_eq!(load.use_by(second_entity.entity_id(), false), Some(42));
    }

    #[gpui::test]
    fn removing_pending_asset_cancels_it_and_replacement_ignores_stale_completion(
        cx: &mut TestAppContext,
    ) {
        let (stale_sender, stale_receiver) = oneshot::channel();
        let (replacement_sender, replacement_receiver) = oneshot::channel();
        let source = TestAssetSource::new(2, [stale_receiver, replacement_receiver]);

        assert_eq!(cx.update(|cx| cx.fetch_asset::<TestAsset>(&source)), None);
        assert_eq!(source.load_count(), 1);
        cx.run_until_parked();

        cx.update(|cx| cx.remove_asset::<TestAsset>(&source));
        assert!(!cx.update(|cx| cx.has_asset::<TestAsset>(&source)));
        cx.run_until_parked();
        assert!(stale_sender.send(Ok(1)).is_err());

        assert_eq!(cx.update(|cx| cx.fetch_asset::<TestAsset>(&source)), None);
        assert_eq!(source.load_count(), 2);

        assert!(replacement_sender.send(Err("replacement failed")).is_ok());
        cx.run_until_parked();

        assert_eq!(
            cx.update(|cx| cx.fetch_asset::<TestAsset>(&source)),
            Some(Err("replacement failed"))
        );
        assert_eq!(source.load_count(), 2);
    }

    #[gpui::test]
    fn eviction_after_worker_completion_does_not_publish_into_replacement(cx: &mut TestAppContext) {
        let (sender, receiver) = oneshot::channel();
        let (replacement_sender, replacement_receiver) = oneshot::channel();
        let source = TestAssetSource::new(3, [receiver, replacement_receiver]);

        assert_eq!(cx.update(|cx| cx.fetch_asset::<TestAsset>(&source)), None);
        assert!(sender.send(Ok(1)).is_ok());
        while source.completion_count.load(Ordering::SeqCst) == 0 {
            assert!(cx.background_executor.tick());
        }

        cx.update(|cx| {
            cx.remove_asset::<TestAsset>(&source);
            assert_eq!(cx.fetch_asset::<TestAsset>(&source), None);
        });
        cx.run_until_parked();
        assert_eq!(cx.update(|cx| cx.fetch_asset::<TestAsset>(&source)), None);

        assert!(replacement_sender.send(Ok(2)).is_ok());
        cx.run_until_parked();
        assert_eq!(
            cx.update(|cx| cx.fetch_asset::<TestAsset>(&source)),
            Some(Ok(2))
        );
        assert_eq!(source.load_count(), 2);
    }

    struct TestAsset;

    #[derive(Clone)]
    struct TestAssetSource {
        id: usize,
        load_count: Arc<AtomicUsize>,
        completion_count: Arc<AtomicUsize>,
        receivers: Arc<Mutex<VecDeque<oneshot::Receiver<Result<i32, &'static str>>>>>,
    }

    impl TestAssetSource {
        fn new(
            id: usize,
            receivers: impl IntoIterator<Item = oneshot::Receiver<Result<i32, &'static str>>>,
        ) -> Self {
            Self {
                id,
                load_count: Arc::new(AtomicUsize::new(0)),
                completion_count: Arc::new(AtomicUsize::new(0)),
                receivers: Arc::new(Mutex::new(receivers.into_iter().collect())),
            }
        }

        fn load_count(&self) -> usize {
            self.load_count.load(Ordering::SeqCst)
        }
    }

    impl Hash for TestAssetSource {
        fn hash<H: Hasher>(&self, state: &mut H) {
            self.id.hash(state);
        }
    }

    impl Asset for TestAsset {
        type Source = TestAssetSource;
        type Output = Result<i32, &'static str>;

        fn load(
            source: Self::Source,
            _cx: &mut App,
        ) -> impl Future<Output = Self::Output> + Send + 'static {
            source.load_count.fetch_add(1, Ordering::SeqCst);
            let receiver = source
                .receivers
                .lock()
                .expect("test receiver mutex should not be poisoned")
                .pop_front()
                .expect("each test load should have a receiver");
            async move {
                let result = match receiver.await {
                    Ok(result) => result,
                    Err(_) => Err("cancelled"),
                };
                source.completion_count.fetch_add(1, Ordering::SeqCst);
                result
            }
        }
    }
}

/// What a held frame's picture loads were, for the census and `VECTOR_HOLD_TRACE=1`: by the
/// load's source hash, its format, sizes, and where its time went. No names or paths.
pub mod hold_trace {
    use collections::FxHashMap;
    use std::sync::Mutex;

    static INFO: Mutex<Option<FxHashMap<u64, String>>> = Mutex::new(None);

    /// `VECTOR_HOLD_TRACE=1`: every held frame's loads and waits on stderr.
    pub fn on() -> bool {
        static ON: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| std::env::var_os("VECTOR_HOLD_TRACE").is_some_and(|v| v != "0"));
        *ON
    }

    /// Whether loads note what they were: for the census or the trace.
    pub fn wanted() -> bool {
        on() || crate::redraw_census::on()
    }

    /// Load `id` was `what` (format, sizes, its queue, read and decode ms, thread).
    pub fn note(id: u64, what: String) {
        if on() {
            eprintln!("hold-trace load {:08x}: {what}", id as u32);
        }
        let mut info = INFO.lock().unwrap_or_else(|e| e.into_inner());
        let map = info.get_or_insert_with(FxHashMap::default);
        if map.len() > 4096 {
            map.clear();
        }
        map.insert(id, what);
    }

    /// What load `id` was, once it has finished.
    pub fn take(id: u64) -> Option<String> {
        INFO.lock().unwrap_or_else(|e| e.into_inner()).as_mut()?.remove(&id)
    }
}

