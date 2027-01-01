use crate::{
    AnyElement, AnyImageCache, App, Asset, AssetLogger, BorderStyle, Bounds, BoxShadow, DefiniteLength, DispatchPhase,
    Hsla, fill, outline,
    Element, ElementId, MotionScopes,
    Entity, GlobalElementId, Hitbox, Image, ImageCache, InspectorElementId, InteractiveElement,
    Interactivity, LayoutId, Length, ObjectFit, Pixels, Position, RenderImage, Resource, SharedString,
    SharedUri, Size, Style, StyleRefinement, Styled, Task, Window, decode_gif_image_with, decode_static_image,
    decode_webp_image_with, px, size,
};
use anyhow::Result;

use futures::Future;
use gpui_util::ResultExt;
use image::{ImageError, ImageFormat};
use scheduler::Instant;
use std::{
    cell::Cell,
    rc::Rc,
    io::{self},
    ops::{Deref, DerefMut},
    path::{Path, PathBuf},
    str::FromStr,
    sync::Arc,
    time::Duration,
};
use thiserror::Error;

use super::{Stateful, StatefulInteractiveElement};

/// The delay before showing the loading state.
pub const LOADING_DELAY: Duration = Duration::from_millis(200);

/// A type alias to the resource loader that the `img()` element uses.
///
/// Note: that this is only for Resources, like URLs or file paths.
/// Custom loaders, or external images will not use this asset loader
pub type ImgResourceLoader = AssetLogger<ImageAssetLoader>;

/// A source of image content.
#[derive(Clone)]
pub enum ImageSource {
    /// The image content will be loaded from some resource location
    Resource(Resource),
    /// Cached image data
    Render(Arc<RenderImage>),
    /// Cached image data
    Image(Arc<Image>),
    /// A custom loading function to use
    Custom(Arc<dyn Fn(&mut Window, &mut App) -> Option<Result<Arc<RenderImage>, ImageCacheError>>>),
}

fn is_uri(uri: &str) -> bool {
    url::Url::from_str(uri).is_ok()
}

impl From<SharedUri> for ImageSource {
    fn from(value: SharedUri) -> Self {
        Self::Resource(Resource::Uri(value))
    }
}

impl<'a> From<&'a str> for ImageSource {
    fn from(s: &'a str) -> Self {
        if is_uri(s) {
            Self::Resource(Resource::Uri(s.to_string().into()))
        } else {
            Self::Resource(Resource::Embedded(s.to_string().into()))
        }
    }
}

impl From<String> for ImageSource {
    fn from(s: String) -> Self {
        if is_uri(&s) {
            Self::Resource(Resource::Uri(s.into()))
        } else {
            Self::Resource(Resource::Embedded(s.into()))
        }
    }
}

impl From<SharedString> for ImageSource {
    fn from(s: SharedString) -> Self {
        s.as_ref().into()
    }
}

impl From<&Path> for ImageSource {
    fn from(value: &Path) -> Self {
        Self::Resource(value.to_path_buf().into())
    }
}

impl From<Arc<Path>> for ImageSource {
    fn from(value: Arc<Path>) -> Self {
        Self::Resource(value.into())
    }
}

impl From<PathBuf> for ImageSource {
    fn from(value: PathBuf) -> Self {
        Self::Resource(value.into())
    }
}

impl From<Arc<RenderImage>> for ImageSource {
    fn from(value: Arc<RenderImage>) -> Self {
        Self::Render(value)
    }
}

impl From<Arc<Image>> for ImageSource {
    fn from(value: Arc<Image>) -> Self {
        Self::Image(value)
    }
}

impl<F> From<F> for ImageSource
where
    F: Fn(&mut Window, &mut App) -> Option<Result<Arc<RenderImage>, ImageCacheError>> + 'static,
{
    fn from(value: F) -> Self {
        Self::Custom(Arc::new(value))
    }
}

/// The style of an image element.
pub struct ImageStyle {
    grayscale: bool,
    object_fit: ObjectFit,
    loading: Option<Box<dyn Fn() -> AnyElement>>,
    fallback: Option<Box<dyn Fn() -> AnyElement>>,
}

impl Default for ImageStyle {
    fn default() -> Self {
        Self {
            grayscale: false,
            object_fit: ObjectFit::Contain,
            loading: None,
            fallback: None,
        }
    }
}

/// What an [`Img`] sits on. It shows while the picture loads and under one that fills its box;
/// a picture with clear corners ([`RenderImage::is_cut_out`]) is drawn without it.
#[derive(Clone, Default)]
pub struct Plate {
    /// The colour behind the picture.
    pub fill: Hsla,
    /// A 1px line over the picture's own edge.
    pub rim: Option<Hsla>,
    /// How far the plate stands out past the picture.
    pub spread: Pixels,
    /// Cast by the plate.
    pub shadows: Vec<BoxShadow>,
}

/// Style an image element.
pub trait StyledImage: Sized {
    /// Get a mutable [ImageStyle] from the element.
    fn image_style(&mut self) -> &mut ImageStyle;

    /// Set the image to be displayed in grayscale.
    fn grayscale(mut self, grayscale: bool) -> Self {
        self.image_style().grayscale = grayscale;
        self
    }

    /// Set the object fit for the image.
    fn object_fit(mut self, object_fit: ObjectFit) -> Self {
        self.image_style().object_fit = object_fit;
        self
    }

    /// Set a fallback function that will be invoked to render an error view should
    /// the image fail to load.
    fn with_fallback(mut self, fallback: impl Fn() -> AnyElement + 'static) -> Self {
        self.image_style().fallback = Some(Box::new(fallback));
        self
    }

    /// Set a fallback function that will be invoked to render a view while the image
    /// is still being loaded.
    fn with_loading(mut self, loading: impl Fn() -> AnyElement + 'static) -> Self {
        self.image_style().loading = Some(Box::new(loading));
        self
    }
}

impl StyledImage for Img {
    fn image_style(&mut self) -> &mut ImageStyle {
        &mut self.style
    }
}

impl Stateful<Img> {
    /// See [`Img::on_data`].
    pub fn on_data(mut self, f: impl Fn(&Arc<RenderImage>) + 'static) -> Self {
        self.element.on_data = Some(Box::new(f));
        self
    }

    /// See [`Plate`].
    pub fn plate(mut self, plate: Plate) -> Self {
        self.element.plate = Some(Box::new(plate));
        self
    }

    /// See [`Img::face`].
    pub fn face(mut self) -> Self {
        self.element.face = true;
        self
    }
}

impl StyledImage for Stateful<Img> {
    fn image_style(&mut self) -> &mut ImageStyle {
        &mut self.element.style
    }
}

/// An image element.
pub struct Img {
    interactivity: Interactivity,
    source: ImageSource,
    style: ImageStyle,
    image_cache: Option<AnyImageCache>,
    face: bool,
    plate: Option<Box<Plate>>,
    on_data: Option<Box<dyn Fn(&Arc<RenderImage>)>>,
    /// The source this frame draws: a face's first frame alone until it may move.
    shown: Option<ImageSource>,
}

/// Create a new image element.
#[track_caller]
pub fn img(source: impl Into<ImageSource>) -> Img {
    Img {
        interactivity: Interactivity::new(),
        source: source.into(),
        style: ImageStyle::default(),
        image_cache: None,
        face: false,
        plate: None,
        on_data: None,
        shown: None,
    }
}

impl Img {
    /// Hold an animation on its first frame unless the nearest motion scope lets it move: a
    /// live one always, a host while hovered. See [`InteractiveElement::motion_host`].
    pub fn face(mut self) -> Self {
        self.face = true;
        self
    }

    /// See [`Plate`].
    pub fn plate(mut self, plate: Plate) -> Self {
        self.plate = Some(Box::new(plate));
        self
    }

    /// Told the decoded picture each time it paints.
    pub fn on_data(mut self, f: impl Fn(&Arc<RenderImage>) + 'static) -> Self {
        self.on_data = Some(Box::new(f));
        self
    }

    /// A list of all format extensions currently supported by this img element
    pub fn extensions() -> &'static [&'static str] {
        // This is the list in [image::ImageFormat::from_extension] + `svg`
        &[
            "avif", "jpg", "jpeg", "png", "gif", "webp", "tif", "tiff", "tga", "dds", "bmp", "ico",
            "hdr", "exr", "pbm", "pam", "ppm", "pgm", "ff", "farbfeld", "qoi", "svg",
        ]
    }

    /// Sets the image cache for the current node.
    ///
    /// If the `image_cache` is not explicitly provided, the function will determine the image cache by:
    ///
    /// 1. Checking if any ancestor node of the current node contains an `ImageCacheElement`, If such a node exists, the image cache specified by that ancestor will be used.
    /// 2. If no ancestor node contains an `ImageCacheElement`, the global image cache will be used as a fallback.
    ///
    /// This mechanism provides a flexible way to manage image caching, allowing precise control when needed,
    /// while ensuring a default behavior when no cache is explicitly specified.
    #[inline]
    pub fn image_cache<I: ImageCache>(self, image_cache: &Entity<I>) -> Self {
        Self {
            image_cache: Some(image_cache.clone().into()),
            ..self
        }
    }
}

impl Deref for Stateful<Img> {
    type Target = Img;

    fn deref(&self) -> &Self::Target {
        &self.element
    }
}

impl DerefMut for Stateful<Img> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.element
    }
}

/// The image state between frames
struct ImgState {
    frame_index: usize,
    last_frame_time: Option<Instant>,
    started_loading: Option<(Instant, Task<()>)>,
    hovered: Rc<Cell<bool>>,
    clock: Rc<Cell<(usize, Option<Instant>)>>,
    /// The box asked for last, since when, and the one drawn.
    asked: Option<(SharedString, Instant)>,
    boxed: Option<SharedString>,
    /// The size it was last drawn at, for one its parent sizes.
    drawn: Rc<Cell<Option<Size<Pixels>>>>,
}

/// The image layout state between frames
pub struct ImgLayoutState {
    frame_index: usize,
    replacement: Option<AnyElement>,
    hover_gate: Option<Rc<Cell<bool>>>,
    clock: Option<Rc<Cell<(usize, Option<Instant>)>>>,
    drawn: Option<Rc<Cell<Option<Size<Pixels>>>>>,
}

/// The source at the device pixels this element shows of it, so it is decoded, held and
/// uploaded at no more. A box that changes while a picture is up keeps that picture until the
/// new size has settled and loaded.
fn boxed(
    asks: &ImageSource,
    object_fit: ObjectFit,
    style: &Style,
    state: Option<&mut ImgState>,
    cache: Option<AnyImageCache>,
    window: &mut Window,
    cx: &mut App,
) -> ImageSource {
    const SETTLES: Duration = Duration::from_millis(120);
    let ImageSource::Resource(Resource::Embedded(name)) = asks else {
        return asks.clone();
    };
    let cut = match object_fit {
        ObjectFit::Cover => true,
        ObjectFit::Contain | ObjectFit::ScaleDown => false,
        _ => return asks.clone(),
    };
    let side = |l: &Length| match l {
        Length::Definite(DefiniteLength::Absolute(l)) => Some(l.to_pixels(window.rem_size())),
        _ => None,
    };
    let drawn = match (side(&style.size.width), side(&style.size.height)) {
        (Some(w), Some(h)) => Some(size(w, h)),
        _ => state.as_ref().and_then(|s| s.drawn.get()),
    };
    let pixels = |l: Pixels| (l.0 * window.scale_factor()).round() as u32;
    let Some((w, h)) = drawn.map(|d| (pixels(d.width), pixels(d.height))).filter(|(w, h)| *w > 0 && *h > 0) else {
        if let Some(state) = state {
            state.boxed = Some(name.clone());
        }
        return asks.clone();
    };
    let want = Fit { w, h, cut }.name(name);
    let source = |name: &SharedString| ImageSource::Resource(Resource::Embedded(name.clone()));
    let Some(state) = state else { return source(&want) };
    let now = Instant::now();
    let up = state.boxed.clone().filter(|up| *up != want && Fit::base(up) == Fit::base(&want));
    let Some(up) = up else {
        state.asked = None;
        state.boxed = Some(want.clone());
        return source(&want);
    };
    let since = match &state.asked {
        Some((asked, since)) if *asked == want => *since,
        _ => {
            state.asked = Some((want.clone(), now));
            now
        }
    };
    if let Some(left) = SETTLES.checked_sub(now.saturating_duration_since(since)).filter(|left| !left.is_zero()) {
        crate::keyed_for(left);
        wake_window_in(window, cx, left);
        return source(&up);
    }
    if window.for_element(|window| source(&want).use_data(cache, window, cx)).is_none() {
        return source(&up);
    }
    state.asked = None;
    state.boxed = Some(want.clone());
    source(&want)
}

impl Element for Img {
    type RequestLayoutState = ImgLayoutState;
    type PrepaintState = Option<Hitbox>;

    fn id(&self) -> Option<ElementId> {
        self.interactivity.element_id.clone()
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        self.interactivity.source_location()
    }

    fn request_layout(
        &mut self,
        global_id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let mut layout_state = ImgLayoutState {
            frame_index: 0,
            replacement: None,
            hover_gate: None,
            clock: None,
            drawn: None,
        };

        window.with_optional_element_state(global_id, |state, window| {
            let mut state = state.map(|state| {
                state.unwrap_or(ImgState {
                    frame_index: 0,
                    last_frame_time: None,
                    started_loading: None,
                    hovered: Rc::default(),
                    clock: Rc::default(),
                    asked: None,
                    boxed: None,
                    drawn: Rc::default(),
                })
            });

            let mut frame_index = state.as_ref().map(|state| state.frame_index).unwrap_or(0);

            let layout_id = self.interactivity.request_layout(
                global_id,
                inspector_id,
                window,
                cx,
                |mut style, window, cx| {
                    let mut replacement_id = None;
                    let mut next_frame_in = None;
                    let cache = self
                        .image_cache
                        .clone()
                        .or_else(|| window.image_cache_stack.last().cloned());
                    self.source = boxed(&self.source, self.style.object_fit, &style, state.as_mut(), cache.clone(), window, cx);
                    layout_state.drawn = state.as_ref().map(|s| s.drawn.clone());
                    // A held face decodes its first frame alone; once it may move, the whole
                    // strip loads behind that frame.
                    let shown = match self.face.then(|| still_of(&self.source)).flatten() {
                        Some(still) if state.as_ref().is_some_and(|s| s.hovered.get()) => {
                            match window.for_element(|window| self.source.use_data(cache.clone(), window, cx)) {
                                Some(Ok(_)) => self.source.clone(),
                                _ => still,
                            }
                        }
                        Some(still) => still,
                        None => self.source.clone(),
                    };
                    self.shown = Some(shown.clone());

                    match window.for_element(|window| shown.use_data(cache, window, cx)) {
                        Some(Ok(data)) => {
                            let frame_count = data.frame_count();
                            let max_frame_index = frame_count.saturating_sub(1);

                            if let Some(state) = &mut state {
                                (state.frame_index, state.last_frame_time) = state.clock.get();
                                state.frame_index = state.frame_index.min(max_frame_index);
                                let still = (frame_count > 1 || data.partial)
                                    && self.face
                                    && {
                                        layout_state.hover_gate = Some(state.hovered.clone());
                                        !state.hovered.get()
                                    };
                                if still {
                                    state.frame_index = 0;
                                }
                                if frame_count > 1 && !cx.reduce_motion() && !still {
                                    if let Some(at) = crate::window::animations_held() {
                                        state.frame_index = ticked_frame(&data, at, anim_tick()).0;
                                    } else if window.animations_run() {
                                        // Every copy of a picture reads one clock, so all show the same frame.
                                        let current_time = Instant::now();
                                        set_anim_tick(common_tick(anim_tick(), frame_grain(&data)));
                                        let (ix, left) = ticked_frame(&data, current_time.saturating_duration_since(anim_epoch()), anim_tick());
                                        state.frame_index = ix;
                                        state.last_frame_time = Some(current_time);
                                        next_frame_in = Some(left);
                                    } else {
                                        state.last_frame_time = None;
                                    }
                                } else {
                                    state.last_frame_time = None;
                                }
                                state.started_loading = None;
                                frame_index = state.frame_index;
                                state.clock.set((state.frame_index, state.last_frame_time));
                                if next_frame_in.is_some() {
                                    layout_state.clock = Some(state.clock.clone());
                                }
                            }

                            let image_size = data.render_size(frame_index);

                            // An absolute axis pinned at both insets is sized by them, like a div's.
                            let pinned = |a: &Length, b: &Length| {
                                style.position == Position::Absolute
                                    && !matches!(a, Length::Auto)
                                    && !matches!(b, Length::Auto)
                            };
                            let stretch_w = matches!(style.size.width, Length::Auto)
                                && pinned(&style.inset.left, &style.inset.right);
                            let stretch_h = matches!(style.size.height, Length::Auto)
                                && pinned(&style.inset.top, &style.inset.bottom);

                            // With both sides given, a ratio would let a min-size of auto outgrow them.
                            if style.aspect_ratio.is_none()
                                && !(stretch_w && stretch_h)
                                && (matches!(style.size.width, Length::Auto)
                                    || matches!(style.size.height, Length::Auto))
                            {
                                style.aspect_ratio = Some(image_size.width / image_size.height);
                            }

                            if !(stretch_w || stretch_h)
                                && let Length::Auto = style.size.width
                            {
                                style.size.width = match style.size.height {
                                    Length::Definite(DefiniteLength::Absolute(abs_length)) => {
                                        let height_px = abs_length.to_pixels(window.rem_size());
                                        Length::Definite(
                                            px(image_size.width.0 * height_px.0
                                                / image_size.height.0)
                                            .into(),
                                        )
                                    }
                                    _ => Length::Definite(image_size.width.into()),
                                };
                            }

                            if !(stretch_w || stretch_h)
                                && let Length::Auto = style.size.height
                            {
                                style.size.height = match style.size.width {
                                    Length::Definite(DefiniteLength::Absolute(abs_length)) => {
                                        let width_px = abs_length.to_pixels(window.rem_size());
                                        Length::Definite(
                                            px(image_size.height.0 * width_px.0
                                                / image_size.width.0)
                                            .into(),
                                        )
                                    }
                                    _ => Length::Definite(image_size.height.into()),
                                };
                            }

                            if global_id.is_some()
                                && let Some(due) = next_frame_in
                            {
                                wake_animations_in(window, cx, due);
                            }
                        }
                        Some(_err) => {
                            if self.image_cache.is_none()
                                && window.image_cache_stack.is_empty()
                                && let ImageSource::Resource(resource) = &shown
                            {
                                match ask_again(resource) {
                                    Some(Duration::ZERO) => {
                                        cx.remove_asset::<ImgResourceLoader>(resource);
                                    }
                                    Some(wait) => wake_window_in(window, cx, wait),
                                    None => {}
                                }
                            }
                            if let Some(fallback) = self.style.fallback.as_ref() {
                                let mut element = fallback();
                                replacement_id = Some(element.request_layout(window, cx));
                                layout_state.replacement = Some(element);
                            }
                            if let Some(state) = &mut state {
                                state.started_loading = None;
                            }
                        }
                        None => {
                            if let Some(state) = &mut state {
                                if let Some((started_loading, _)) = state.started_loading {
                                    if started_loading.elapsed() > LOADING_DELAY
                                        && let Some(loading) = self.style.loading.as_ref()
                                    {
                                        let mut element = loading();
                                        replacement_id = Some(element.request_layout(window, cx));
                                        layout_state.replacement = Some(element);
                                    }
                                } else {
                                    let current_view = window.current_view();
                                    let task = window.spawn(cx, async move |cx| {
                                        cx.background_executor().timer(LOADING_DELAY).await;
                                        cx.update(move |_, cx| {
                                            cx.notify(current_view);
                                        })
                                        .ok();
                                    });
                                    state.started_loading = Some((Instant::now(), task));
                                }
                            }
                        }
                    }

                    window.request_layout(style, replacement_id, cx)
                },
            );

            layout_state.frame_index = frame_index;

            ((layout_id, layout_state), state)
        })
    }

    fn prepaint(
        &mut self,
        global_id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        request_layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        if let Some(drawn) = &request_layout.drawn {
            drawn.set(Some(bounds.size));
        }
        self.interactivity.prepaint(
            global_id,
            inspector_id,
            bounds,
            bounds.size,
            window,
            cx,
            |_, _, hitbox, window, cx| {
                if let Some(replacement) = &mut request_layout.replacement {
                    replacement.prepaint(window, cx);
                }

                hitbox
            },
        )
    }

    fn paint(
        &mut self,
        global_id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        layout_state: &mut Self::RequestLayoutState,
        hitbox: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let source = self.shown.clone().unwrap_or_else(|| self.source.clone());
        if let Some(hovered) = layout_state.hover_gate.take() {
            // Only this picture's view redraws: cached views elsewhere keep their frame.
            let view = window.current_view();
            let host = MotionScopes::current(cx);
            let moving = match host {
                Some(Some(hitbox)) => hitbox.is_hovered(window),
                Some(None) => true,
                None => false,
            };
            // A flip under the pointer: the subtree it is in draws afresh there anyway.
            if moving != hovered.get() {
                hovered.set(moving);
                cx.notify_motion(view);
            }
            if let Some(Some(hitbox)) = host {
                window.on_hover_change(move |_, phase, window, cx| {
                    if phase == DispatchPhase::Capture && hitbox.is_hovered(window) != hovered.get()
                    {
                        hovered.set(!hovered.get());
                        cx.notify_motion(view);
                    }
                });
            }
        }
        self.interactivity.paint(
            global_id,
            inspector_id,
            bounds,
            hitbox.as_ref(),
            window,
            cx,
            |style, window, cx| {
                let cache = self.image_cache.clone().or_else(|| window.image_cache_stack.last().cloned());
                let data = window.for_element(|window| source.use_data(cache, window, cx));
                let radii = style.corner_radii.to_pixels(window.rem_size());
                let plate = self.plate.as_deref().filter(|_| !matches!(&data, Some(Ok(d)) if d.is_cut_out()));
                let under = plate.map(|p| (bounds.dilate(p.spread), radii.map(|r| *r + p.spread)));
                if let (Some(p), Some((at, round))) = (plate, under) {
                    window.paint_box_shadows(at, round, &p.shadows);
                    window.paint_quad(fill(at, p.fill).corner_radii(round));
                }
                if let Some(Ok(data)) = data {
                    if data.frame_count() == 0 {
                        return;
                    }
                    if let Some(told) = &self.on_data {
                        told(&data);
                    }
                    let new_bounds = self
                        .style
                        .object_fit
                        .get_bounds(bounds, data.size(layout_state.frame_index));
                    let corner_radii = style.corner_radii.to_pixels(window.rem_size());
                    if let ObjectFit::CoverPart { whole, at } = self.style.object_fit {
                        window.paint_image_part(bounds, new_bounds, whole, at, data).log_err();
                        return;
                    }
                    match layout_state.clock.take() {
                        Some(clock) => window.paint_animated_image(
                            bounds,
                            new_bounds,
                            corner_radii,
                            data,
                            clock,
                            self.style.grayscale,
                        ),
                        None => window.paint_image(
                            bounds,
                            new_bounds,
                            corner_radii,
                            data,
                            layout_state.frame_index,
                            self.style.grayscale,
                        ),
                    }
                    .log_err();
                    if let Some(rim) = plate.and_then(|p| p.rim) {
                        window.paint_quad(outline(bounds, rim, BorderStyle::Solid).corner_radii(radii));
                    }
                } else if let Some(replacement) = &mut layout_state.replacement {
                    replacement.paint(window, cx);
                }
            },
        )
    }
}

impl Styled for Img {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.interactivity.base_style
    }
}

impl InteractiveElement for Img {
    fn interactivity(&mut self) -> &mut Interactivity {
        &mut self.interactivity
    }
}

impl StatefulInteractiveElement for Img {}

impl ImageSource {
    pub(crate) fn use_data(
        &self,
        cache: Option<AnyImageCache>,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<Result<Arc<RenderImage>, ImageCacheError>> {
        match self {
            ImageSource::Resource(resource) => {
                if let Some(cache) = cache {
                    cache.load(resource, window, cx)
                } else {
                    window.use_asset::<ImgResourceLoader>(resource, cx)
                }
            }
            ImageSource::Custom(loading_fn) => loading_fn(window, cx),
            ImageSource::Render(data) => Some(Ok(data.to_owned())),
            ImageSource::Image(data) => window.use_asset::<AssetLogger<ImageDecoder>>(data, cx),
        }
    }

    pub(crate) fn get_data(
        &self,
        cache: Option<AnyImageCache>,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<Result<Arc<RenderImage>, ImageCacheError>> {
        match self {
            ImageSource::Resource(resource) => {
                if let Some(cache) = cache {
                    cache.load(resource, window, cx)
                } else {
                    window.get_asset::<ImgResourceLoader>(resource, cx)
                }
            }
            ImageSource::Custom(loading_fn) => loading_fn(window, cx),
            ImageSource::Render(data) => Some(Ok(data.to_owned())),
            ImageSource::Image(data) => window.get_asset::<AssetLogger<ImageDecoder>>(data, cx),
        }
    }

    /// Remove this image source from the asset system
    pub fn remove_asset(&self, cx: &mut App) {
        match self {
            ImageSource::Resource(resource) => {
                cx.remove_asset::<ImgResourceLoader>(resource);
            }
            ImageSource::Custom(_) | ImageSource::Render(_) => {}
            ImageSource::Image(data) => cx.remove_asset::<AssetLogger<ImageDecoder>>(data),
        }
    }

    /// Check whether this image source is present in the asset system (loading
    /// or loaded), without fetching it.
    #[cfg(any(test, feature = "test-support"))]
    pub fn is_asset_cached(&self, cx: &App) -> bool {
        match self {
            ImageSource::Resource(resource) => cx.has_asset::<ImgResourceLoader>(resource),
            ImageSource::Custom(_) | ImageSource::Render(_) => false,
            ImageSource::Image(data) => cx.has_asset::<AssetLogger<ImageDecoder>>(data),
        }
    }
}

#[derive(Clone)]
#[doc(hidden)]
pub enum ImageDecoder {}

impl Asset for ImageDecoder {
    type Source = Arc<Image>;
    type Output = Result<Arc<RenderImage>, ImageCacheError>;

    fn load(
        source: Self::Source,
        cx: &mut App,
    ) -> impl Future<Output = Self::Output> + Send + 'static {
        let renderer = cx.svg_renderer();
        async move { source.to_image_data(renderer).map_err(Into::into) }
    }

    fn holds_frame(_: &Self::Source) -> bool {
        true
    }
}

/// An image loader for the GPUI asset system
#[derive(Clone)]
pub enum ImageAssetLoader {}

impl Asset for ImageAssetLoader {
    type Source = Resource;
    type Output = Result<Arc<RenderImage>, ImageCacheError>;

    fn holds_frame(source: &Self::Source) -> bool {
        !matches!(source, Resource::Uri(_))
    }

    fn load(
        source: Self::Source,
        cx: &mut App,
    ) -> impl Future<Output = Self::Output> + Send + 'static {
        let client = cx.http_client();
        // TODO: Can we make SVGs always rescale?
        // let scale_factor = cx.scale_factor();
        let svg_renderer = cx.svg_renderer();
        let asset_source = cx.asset_source().clone();
        let traced = crate::asset_cache::hold_trace::wanted().then(|| (crate::hash(&source), scheduler::Instant::now()));
        let kind = std::sync::Arc::new(std::sync::Mutex::new(("svg", 0usize)));
        async move {
            let started = scheduler::Instant::now();
            let kind_in = kind.clone();
            let result = async {
            let mut fit = None;
            let mut still = false;
            let mut baked_name: Option<SharedString> = None;
            let decode_from = Instant::now();
            let bytes = match source.clone() {
                Resource::Path(uri) => crate::web_files::read(uri.as_ref()).await?,
                Resource::Uri(uri) => {
                    use anyhow::Context as _;
                    use futures::AsyncReadExt as _;

                    let mut response = client
                        .get(uri.as_ref(), ().into(), true)
                        .await
                        .with_context(|| format!("loading image asset from {uri:?}"))?;
                    let mut body = Vec::new();
                    response.body_mut().read_to_end(&mut body).await?;
                    if !response.status().is_success() {
                        let mut body = String::from_utf8_lossy(&body).into_owned();
                        let first_line = body.lines().next().unwrap_or("").trim_end();
                        body.truncate(first_line.len());
                        return Err(ImageCacheError::BadStatus {
                            uri,
                            status: response.status(),
                            body,
                        });
                    }
                    body
                }
                Resource::Embedded(path) => {
                    let path = match path.strip_suffix(STILL) {
                        Some(name) => {
                            still = true;
                            SharedString::from(name.to_string())
                        }
                        None => path,
                    };
                    let path = match Fit::of(&path) {
                        Some((name, asked)) => {
                            fit = Some(asked);
                            SharedString::from(name.to_string())
                        }
                        None => path,
                    };
                    // A still (an animation's first frame) is baked apart from the whole picture.
                    let key: SharedString = if still { format!("{path}{STILL}").into() } else { path.clone() };
                    if let (Some(fit), Some(cache)) = (fit, FIT_CACHE.get())
                        && let Some(baked) = cache.get(&key, fit)
                    {
                        *kind_in.lock().unwrap_or_else(|e| e.into_inner()) = ("baked", 0);
                        let frame = image::Frame::new(baked);
                        return Ok(Arc::new(RenderImage::new(smallvec::smallvec![frame])));
                    }
                    baked_name = Some(key);
                    let data = match crate::web_files::start(&path) {
                        Some(rx) => rx.await.ok().and_then(Result::ok).map(std::borrow::Cow::Owned),
                        None => asset_source.load(&path).ok().flatten(),
                    };
                    if let Some(data) = data {
                        data.into_owned()
                    } else {
                        return Err(ImageCacheError::Asset(
                            format!("Embedded resource not found: {}", path).into(),
                        ));
                    }
                }
            };

            *kind_in.lock().unwrap_or_else(|e| e.into_inner()) = (
                image::guess_format(&bytes).ok().and_then(|f| f.extensions_str().first().copied()).unwrap_or("other"),
                bytes.len(),
            );
            if let Ok(format) = image::guess_format(&bytes) {
                let each = |frame: image::Frame| match fit {
                    Some(fit) => fit_frame(frame, fit),
                    None => frame,
                };
                let limit = still.then_some(1);
                let (data, partial) = match format {
                    ImageFormat::Gif => decode_gif_image_with(&bytes, each, limit)?,
                    ImageFormat::WebP => decode_webp_image_with(&bytes, each, limit)?,
                    ImageFormat::Jpeg if let Some(frame) = fit.and_then(|fit| jpeg_fitted(&bytes, fit)) => {
                        (std::iter::once(frame).collect(), false)
                    }
                    _ => (decode_static_image(&bytes, format)?.into_iter().map(each).collect(), false),
                };
                if let (Some(name), Some(fit), false, Some(cache), [frame]) =
                    (&baked_name, fit, partial, FIT_CACHE.get(), data.as_slice())
                {
                    cache.put(name, fit, bytes.len(), decode_from.elapsed(), frame.buffer());
                }
                let mut image = if data.len() > 1 {
                    RenderImage::animation(data.into_iter().map(crate::ImageFrame::compact).collect())
                } else {
                    RenderImage::from_frames(data.into_iter().map(|f| crate::pack_still(crate::ImageFrame::compact(f))).collect())
                };
                image.partial = partial;
                Ok(Arc::new(image))
            } else if let Some(decoder) = image::ImageReader::new(std::io::Cursor::new(&bytes))
                .with_guessed_format()
                .ok()
                .filter(|r| r.format().is_none())
                .and_then(|r| r.into_decoder().ok())
            {
                // A format the app registered with `image::hooks` (JPEG XL).
                let data = crate::decode_static_image_from_decoder(decoder)?.into_iter().map(|f| match fit {
                    Some(fit) => fit_frame(f, fit),
                    None => f,
                });
                Ok(Arc::new(RenderImage::new(data.collect::<smallvec::SmallVec<[_; 1]>>())))
            } else {
                let svg = svg_renderer.parse_svg(&bytes)?;
                // A fit hint is the drawn size in device pixels: rasterised there, it stays sharp.
                let scale = match fit {
                    Some(fit) => {
                        let size = svg.0.size();
                        let (w, h) = (fit.w as f32 / size.width().max(1.), fit.h as f32 / size.height().max(1.));
                        (if fit.cut { w.max(h) } else { w.min(h) }) / crate::SMOOTH_SVG_SCALE_FACTOR
                    }
                    None => 1.0,
                };
                svg_renderer.render_parsed(&svg, scale).map_err(Into::into)
            }
            }
            .await;
            if let Some((id, asked)) = traced {
                let what = match &result {
                    Ok(image) => {
                        let size = image.size(0);
                        let (format, bytes) = *kind.lock().unwrap_or_else(|e| e.into_inner());
                        format!(
                            "{format} {} KB to {}x{} {}f, queued {:.1} ms, loaded {:.1} ms",
                            bytes / 1024,
                            size.width.0,
                            size.height.0,
                            image.frame_count(),
                            started.duration_since(asked).as_secs_f64() * 1e3,
                            started.elapsed().as_secs_f64() * 1e3,
                        )
                    }
                    Err(_) => format!("failed after {:.1} ms", started.elapsed().as_secs_f64() * 1e3),
                };
                crate::asset_cache::hold_trace::note(id, what);
            }
            result
        }
    }
}

/// Suffix on an embedded asset's name, `#box=WxH`: decoded pictures are shrunk to fit that box of
/// device pixels.
const BOX: &str = "#box=";
/// Like [`BOX`], but first cut to the box's shape round the centre, as `ObjectFit::Cover` shows it.
const CUT: &str = "#cut=";

/// The device pixels a picture is decoded to fill, never enlarged.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Fit {
    /// The box's width.
    pub w: u32,
    /// The box's height.
    pub h: u32,
    /// Cut to the box's shape round the centre, else whole inside it.
    pub cut: bool,
}

impl Fit {
    /// A picture whole within `n` by `n`, or its centred square.
    pub fn side(n: u32, cut: bool) -> Fit {
        Fit { w: n, h: n, cut }
    }

    /// The box a name asks for, and the name without it.
    fn of(name: &str) -> Option<(&str, Fit)> {
        let (base, ask) = name.split_at(name.rfind('#')?);
        let both = |n: &str, cut| {
            let (w, h) = n.split_once('x')?;
            Some(Fit { w: w.parse().ok()?, h: h.parse().ok()?, cut })
        };
        let fit = if let Some(n) = ask.strip_prefix(BOX) {
            both(n, false)
        } else {
            both(ask.strip_prefix(CUT)?, true)
        }?;
        Some((base, fit))
    }

    /// `name`, less any box it asks for.
    pub fn base(name: &str) -> &str {
        Fit::of(name).map_or(name, |(base, _)| base)
    }

    /// `name`, less any box it asks for, asking for this one.
    pub fn name(self, name: &str) -> SharedString {
        let base = Fit::base(name);
        format!("{base}{}{}x{}", if self.cut { CUT } else { BOX }, self.w, self.h).into()
    }

    /// The part of a `w` by `h` picture kept, and the size it ends at.
    fn sizes(self, w: u32, h: u32) -> ((u32, u32), (u32, u32)) {
        let (bw, bh) = (self.w as f64, self.h as f64);
        let (cw, ch) = if self.cut {
            // The largest part of the box's shape the picture holds.
            let s = (w as f64 / bw).min(h as f64 / bh);
            (((bw * s).round() as u32).clamp(1, w), ((bh * s).round() as u32).clamp(1, h))
        } else {
            (w, h)
        };
        let s = (bw / cw as f64).min(bh / ch as f64);
        if s >= 1. {
            return ((cw, ch), (cw, ch));
        }
        if self.cut {
            return ((cw, ch), (self.w, self.h));
        }
        let to = |n: u32| ((n as f64 * s).round() as u32).max(1);
        ((cw, ch), (to(cw), to(ch)))
    }
}

/// Still pictures kept at the size they're fitted to, so a later load reads a small bake rather
/// than decoding the source whole. The app owns where and how they're kept.
pub trait FitCache: Send + Sync {
    /// `name`'s bake at `fit`, if it has a current one.
    fn get(&self, name: &str, fit: Fit) -> Option<image::RgbaImage>;
    /// A fitted still of `name` just decoded from `source_bytes` of source.
    fn put(&self, name: &str, fit: Fit, source_bytes: usize, decode: Duration, image: &image::RgbaImage);
}

static FIT_CACHE: std::sync::OnceLock<Box<dyn FitCache>> = std::sync::OnceLock::new();

/// Installs the app's [`FitCache`] (once).
pub fn set_fit_cache(cache: Box<dyn FitCache>) {
    let _ = FIT_CACHE.set(cache);
}

/// How long a picture that failed to load waits before asking for its file again.
const RETRY_AFTER: Duration = Duration::from_secs(1);

/// A file that failed to load is asked for again twice a session, a while after each failure,
/// then left as it is: one written a moment late or let go of recovers, one truly gone doesn't
/// loop. `Some(ZERO)` means ask now, `Some(wait)` to look again after it.
fn ask_again(resource: &Resource) -> Option<Duration> {
    thread_local!(static ASKED: std::cell::RefCell<collections::FxHashMap<u64, (u8, Instant)>> = Default::default());
    let key = crate::hash(resource);
    ASKED.with(|a| {
        let mut a = a.borrow_mut();
        let (tries, since) = a.entry(key).or_insert((0, Instant::now()));
        if *tries >= 2 {
            return None;
        }
        let waited = since.elapsed();
        if waited < RETRY_AFTER {
            return Some(RETRY_AFTER - waited);
        }
        *tries += 1;
        *since = Instant::now();
        Some(Duration::ZERO)
    })
}

/// Suffix on an embedded asset's name, after any fit: decode the first frame alone, noting
/// whether the source has more ([`RenderImage`]'s `partial`).
pub const STILL: &str = "#still";

/// The first-frame form of `source`, where its name can carry the hint.
fn still_of(source: &ImageSource) -> Option<ImageSource> {
    match source {
        ImageSource::Resource(Resource::Embedded(name)) => {
            Some(ImageSource::Resource(Resource::Embedded(format!("{name}{STILL}").into())))
        }
        _ => None,
    }
}

/// Scaled with premultiplied alpha, so the colour hidden under transparent pixels never
/// bleeds into the edges it borders. Channel order doesn't matter.
pub fn resize_premultiplied(buf: image::RgbaImage, w: u32, h: u32) -> image::RgbaImage {
    // Premultiplied in place: the caller's buffer is consumed, never copied first.
    let mut pre = buf;
    resize_premultiplied_from(&mut pre, w, h)
}

/// [`resize_premultiplied`] from a scratch buffer the caller reuses: `buf` is left premultiplied.
pub fn resize_premultiplied_from(pre: &mut image::RgbaImage, w: u32, h: u32) -> image::RgbaImage {
    premultiply(pre);
    let mut out = super::resample(pre, w, h, image::imageops::FilterType::Triangle);
    unpremultiply(&mut out);
    out
}

/// A JPEG decoded at the smallest DCT scale (1/8, 1/4, 1/2 or whole) that still covers what
/// `need` asks of its upright size, with its orientation applied: a picture shown small never
/// builds its full-size buffer. Comes back with the picture's full upright size. None for a
/// JPEG that isn't 8-bit RGB or grey.
pub fn decode_jpeg_scaled(
    bytes: &[u8],
    need: impl FnOnce(u32, u32) -> (u32, u32),
) -> Option<(image::RgbaImage, u32, u32)> {
    jpeg_scaled(bytes, need, |_, _, w, h| (0, 0, w, h), false)
}

/// [`decode_jpeg_scaled`] cut to the part `crop` picks of the scaled upright picture (given the
/// full upright size, then the scaled one), in BGRA where `bgra`: each decoded row is written
/// straight to its upright place, so no RGB, rotated or cropped copy is made.
pub fn jpeg_scaled(
    bytes: &[u8],
    need: impl FnOnce(u32, u32) -> (u32, u32),
    crop: impl FnOnce(u32, u32, u32, u32) -> (u32, u32, u32, u32),
    bgra: bool,
) -> Option<(image::RgbaImage, u32, u32)> {
    jpeg_into(bytes, |w, h| Some((need(w, h), None)), crop, image::imageops::FilterType::Triangle, bgra)
}

/// [`jpeg_scaled`] where `need` also names the size the cut ends at, reached with `filter` as
/// the rows decode (as [`resample`](super::resample) would, after the upright cut): no
/// scaled picture is held at all. `need` saying None leaves the file to the image crate.
pub fn jpeg_into(
    bytes: &[u8],
    need: impl FnOnce(u32, u32) -> Option<((u32, u32), Option<(u32, u32)>)>,
    crop: impl FnOnce(u32, u32, u32, u32) -> (u32, u32, u32, u32),
    filter: image::imageops::FilterType,
    bgra: bool,
) -> Option<(image::RgbaImage, u32, u32)> {
    use image::metadata::Orientation;
    let mut dec = jpeg_decoder::Decoder::new(bytes);
    dec.read_info().ok()?;
    let info = dec.info()?;
    let (w, h) = (info.width as u32, info.height as u32);
    // The image crate's allocation limit, which this decoder lacks: a progressive file keeps
    // coefficients for every pixel the header claims.
    if u64::from(w) * u64::from(h) * 4 > 512 << 20 {
        return None;
    }
    let channels = match info.pixel_format {
        jpeg_decoder::PixelFormat::RGB24 => 3,
        jpeg_decoder::PixelFormat::L8 => 1,
        _ => return None,
    };
    let orientation = dec
        .exif_data()
        .and_then(Orientation::from_exif_chunk)
        .unwrap_or(Orientation::NoTransforms);
    let turned = matches!(
        orientation,
        Orientation::Rotate90 | Orientation::Rotate270 | Orientation::Rotate90FlipH | Orientation::Rotate270FlipH
    );
    let (uw, uh) = if turned { (h, w) } else { (w, h) };
    let ((nw, nh), size) = need(uw, uh)?;
    let (rw, rh) = if turned { (nh, nw) } else { (nw, nh) };
    let scaled = |len: u32, s: u32| (len * s - 1) / 8 + 1;
    let s = [1u32, 2, 4, 8].into_iter().find(|&s| scaled(w, s) >= rw && scaled(h, s) >= rh)?;
    let (sw, sh) = dec.scale(scaled(w, s) as u16, scaled(h, s) as u16).ok()?;
    let (sw, sh) = (sw as u32, sh as u32);
    if sw < rw || sh < rh {
        return None;
    }
    let (ow, oh) = if turned { (sh, sw) } else { (sw, sh) };
    let (x0, y0, cw, ch) = crop(uw, uh, ow, oh);
    if cw == 0 || ch == 0 || x0 + cw > ow || y0 + ch > oh {
        return None;
    }
    let (fw, fh) = size.unwrap_or((cw, ch));
    if fw == 0 || fh == 0 {
        return None;
    }
    let mut out = vec![0u8; fw as usize * fh as usize * 4];
    let (dw, dh) = (i64::from(sw), i64::from(sh));
    let (x0, y0, cw, ch) = (i64::from(x0), i64::from(y0), i64::from(cw), i64::from(ch));
    // The decoded columns whose upright coordinate `c0 + x * d` falls in `lo..lo + len`.
    let span = |c0: i64, d: i64, lo: i64, len: i64| match d {
        0 if (lo..lo + len).contains(&c0) => (0, dw),
        0 => (0, 0),
        1 => (lo - c0, lo + len - c0),
        _ => (c0 - lo - len + 1, c0 - lo + 1),
    };
    // The part of decoded row `y` inside the cut, as decoded columns.
    let cut = |y: i64| {
        let (ux, uy, dx, dy) = upright(orientation, dw, dh, y);
        let (ax, bx) = span(ux, dx, x0, cw);
        let (ay, by) = span(uy, dy, y0, ch);
        (ax.max(ay).max(0), bx.min(by).min(dw))
    };
    let (r, b) = if bgra { (2, 0) } else { (0, 2) };
    if (fw, fh) == (cw as u32, ch as u32) {
        dec.decode_rows(|y, row| {
            let (from, to) = cut(y as i64);
            if from >= to {
                return;
            }
            let (ux, uy, dx, dy) = upright(orientation, dw, dh, y as i64);
            let at = (((uy + from * dy - y0) * cw + (ux + from * dx - x0)) * 4) as isize;
            put(&row[from as usize * channels..to as usize * channels], channels, &mut out, at, (dy * cw + dx) * 4, r, b);
        })
        .ok()?;
    } else {
        // Scaled in decoded order, then each finished row is written upright.
        let first = (0..dh).find(|&y| { let (a, b) = cut(y); a < b })?;
        let (from, to) = cut(first);
        let rows = (first..dh).take_while(|&y| { let (a, b) = cut(y); a < b }).count() as u32;
        let (tw, th) = if turned { (fh, fw) } else { (fw, fh) };
        let (tdw, tdh) = (i64::from(tw), i64::from(th));
        let fw = i64::from(fw);
        let mut emit = |y: usize, row: &[u8], c: usize| {
            let (ux, uy, dx, dy) = upright(orientation, tdw, tdh, y as i64);
            put(row, c, &mut out, ((uy * fw + ux) * 4) as isize, (dy * fw + dx) * 4, r, b);
        };
        let (cols, first, to_u) = ((to - from) as u32, first as usize, to as usize);
        let fed = if channels == 3 {
            let mut z = super::Rows::<3>::new(cols, rows, tw, th, filter)?;
            dec.decode_rows(|y, row| {
                if y >= first && y < first + rows as usize {
                    z.push(y - first, &row[from as usize * 3..to_u * 3], |i, o| emit(i, o, 3));
                }
            })
        } else {
            let mut z = super::Rows::<1>::new(cols, rows, tw, th, filter)?;
            dec.decode_rows(|y, row| {
                if y >= first && y < first + rows as usize {
                    z.push(y - first, &row[from as usize..to_u], |i, o| emit(i, o, 1));
                }
            })
        };
        fed.ok()?;
    }
    Some((image::RgbaImage::from_raw(fw, fh, out)?, uw, uh))
}

/// Where row `y` of a `dw` x `dh` picture decoded in `orientation` lands upright: its first
/// pixel, then the step from one pixel to the next.
fn upright(orientation: image::metadata::Orientation, dw: i64, dh: i64, y: i64) -> (i64, i64, i64, i64) {
    use image::metadata::Orientation;
    match orientation {
        Orientation::NoTransforms => (0, y, 1, 0),
        Orientation::FlipHorizontal => (dw - 1, y, -1, 0),
        Orientation::Rotate180 => (dw - 1, dh - 1 - y, -1, 0),
        Orientation::FlipVertical => (0, dh - 1 - y, 1, 0),
        Orientation::Rotate90 => (dh - 1 - y, 0, 0, 1),
        Orientation::Rotate270 => (y, dw - 1, 0, -1),
        Orientation::Rotate90FlipH => (y, 0, 0, 1),
        Orientation::Rotate270FlipH => (dh - 1 - y, dw - 1, 0, -1),
    }
}

/// Grey or RGB pixels written as opaque RGBA (or BGRA by `r`/`b`) from byte `at`, `step` apart.
fn put(src: &[u8], channels: usize, out: &mut [u8], mut at: isize, step: i64, r: usize, b: usize) {
    for p in src.chunks_exact(channels) {
        let px = &mut out[at as usize..at as usize + 4];
        if channels == 3 {
            px[r] = p[0];
            px[1] = p[1];
            px[b] = p[2];
        } else {
            px[..3].fill(p[0]);
        }
        px[3] = 255;
        at += step as isize;
    }
}

/// `(c * a + 127) / 255` per channel. Branchless and divide-free so it vectorises; opaque pixels
/// come out unchanged.
fn premultiply(buf: &mut [u8]) {
    let div255 = |t: u32| (t + 1 + (t >> 8)) >> 8;
    for px in buf.chunks_exact_mut(4) {
        let a = px[3] as u32;
        px[0] = div255(px[0] as u32 * a + 127) as u8;
        px[1] = div255(px[1] as u32 * a + 127) as u8;
        px[2] = div255(px[2] as u32 * a + 127) as u8;
    }
}

/// `ceil(2^32 / a)`: multiplying by it and shifting divides exactly for every numerator here.
static RECIPROCAL: [u64; 256] = {
    let mut t = [0u64; 256];
    let mut a = 1;
    while a < 256 {
        t[a] = ((1u64 << 32) + a as u64 - 1) / a as u64;
        a += 1;
    }
    t
};

/// `(c * 255 + a / 2) / a` per channel, clear where `a` is 0; opaque pixels come out unchanged.
/// Matches the division for all 65,536 (channel, alpha) pairs.
fn unpremultiply(out: &mut [u8]) {
    for px in out.chunks_exact_mut(4) {
        let a = px[3] as u32;
        let (m, half) = (RECIPROCAL[a as usize], (a / 2) as u64);
        for c in &mut px[..3] {
            *c = (((*c as u64 * 255 + half) * m) >> 32).min(255) as u8;
        }
    }
}

/// [`fit_frame`] for a JPEG, decoded no larger than the fit needs: the same size comes out.
pub fn jpeg_fitted(bytes: &[u8], fit: Fit) -> Option<image::Frame> {
    if fit.w == 0 || fit.h == 0 {
        return None;
    }
    let (buffer, _, _) = jpeg_into(
        bytes,
        |w, h| {
            let ((cw, ch), (nw, nh)) = fit.sizes(w, h);
            if (cw, ch) == (w, h) && (nw, nh) == (w, h) {
                return Some(((w, h), None));
            }
            let least = (
                (w as f64 * nw as f64 / cw as f64).ceil() as u32,
                (h as f64 * nh as f64 / ch as f64).ceil() as u32,
            );
            Some((least, Some((nw, nh))))
        },
        |w, h, sw, sh| {
            let k = sw as f64 / w as f64;
            let ((cw, ch), _) = fit.sizes(w, h);
            let (cw, ch) = (((cw as f64 * k).round() as u32).clamp(1, sw), ((ch as f64 * k).round() as u32).clamp(1, sh));
            ((sw - cw) / 2, (sh - ch) / 2, cw, ch)
        },
        image::imageops::FilterType::Triangle,
        true,
    )?;
    Some(image::Frame::new(buffer))
}

/// Shrinks a frame past `fit`; a picture shown small never holds its full size.
fn fit_frame(frame: image::Frame, fit: Fit) -> image::Frame {
    let (w, h) = frame.buffer().dimensions();
    if fit.w == 0 || fit.h == 0 || w == 0 || h == 0 {
        return frame;
    }
    let ((cw, ch), (nw, nh)) = fit.sizes(w, h);
    if (cw, ch) == (w, h) && (nw, nh) == (w, h) {
        return frame;
    }
    let (cx, cy) = ((w - cw) / 2, (h - ch) / 2);
    let scale = nw as f64 / cw as f64;
    let delay = frame.delay();
    let (left, top) = (frame.left(), frame.top());
    let cut = if (cw, ch) == (w, h) {
        frame.into_buffer()
    } else {
        image::imageops::crop_imm(frame.buffer(), cx, cy, cw, ch).to_image()
    };
    let buffer = if (nw, nh) == (cw, ch) {
        cut
    } else {
        resize_premultiplied(cut, nw, nh)
    };
    image::Frame::from_parts(
        buffer,
        (left.saturating_sub(cx) as f64 * scale) as u32,
        (top.saturating_sub(cy) as f64 * scale) as u32,
        delay,
    )
}

/// An error that can occur when interacting with the image cache.
#[derive(Debug, Error, Clone)]
pub enum ImageCacheError {
    /// Some other kind of error occurred
    #[error("error: {0}")]
    Other(#[from] Arc<anyhow::Error>),
    /// An error that occurred while reading the image from disk.
    #[error("IO error: {0}")]
    Io(Arc<std::io::Error>),
    /// An error that occurred while processing an image.
    #[error("unexpected http status for {uri}: {status}, body: {body}")]
    BadStatus {
        /// The URI of the image.
        uri: SharedUri,
        /// The HTTP status code.
        status: http_client::StatusCode,
        /// The HTTP response body.
        body: String,
    },
    /// An error that occurred while processing an asset.
    #[error("asset error: {0}")]
    Asset(SharedString),
    /// An error that occurred while processing an image.
    #[error("image error: {0}")]
    Image(Arc<ImageError>),
    /// An error that occurred while processing an SVG.
    #[error("svg error: {0}")]
    Usvg(Arc<usvg::Error>),
}

impl From<anyhow::Error> for ImageCacheError {
    fn from(value: anyhow::Error) -> Self {
        Self::Other(Arc::new(value))
    }
}

impl From<io::Error> for ImageCacheError {
    fn from(value: io::Error) -> Self {
        Self::Io(Arc::new(value))
    }
}

impl From<usvg::Error> for ImageCacheError {
    fn from(value: usvg::Error) -> Self {
        Self::Usvg(Arc::new(value))
    }
}

impl From<image::ImageError> for ImageCacheError {
    fn from(value: image::ImageError) -> Self {
        Self::Image(Arc::new(value))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{IntoElement, ParentElement as _, TestAppContext, canvas, div, point, px, size};
    use image::{Frame, ImageBuffer, Rgba};
    use smallvec::SmallVec;

    const TEST_IMG_ID: &str = "test-img";

    fn test_image(frame_count: usize) -> Arc<RenderImage> {
        let frame = Frame::new(ImageBuffer::from_pixel(1, 1, Rgba([0, 0, 0, 0])));
        Arc::new(RenderImage::new(SmallVec::from_iter(
            (0..frame_count).map(|_| frame.clone()),
        )))
    }

    fn test_image_with_size(width: u32, height: u32) -> Arc<RenderImage> {
        let frame = Frame::new(ImageBuffer::from_pixel(width, height, Rgba([0, 0, 0, 0])));
        Arc::new(RenderImage::new(SmallVec::from_elem(frame, 1)))
    }

    /// Overwrites the cached `frame_index` of the sibling `img` during paint.
    fn seed_frame_index(frame_index: usize) -> impl IntoElement {
        canvas(
            |_, _, _| (),
            move |_, _, window, _| {
                window.with_global_id(TEST_IMG_ID.into(), |id, window| {
                    window.with_element_state::<ImgState, _>(id, |state, _| {
                        let mut state = state.expect("img state should be initialized");
                        state.frame_index = frame_index;
                        ((), state)
                    });
                });
            },
        )
    }

    #[gpui::test]
    fn zero_frame_image_does_not_panic_on_paint(cx: &mut TestAppContext) {
        cx.add_empty_window()
            .draw(point(px(0.), px(0.)), size(px(100.), px(100.)), |_, _| {
                img(ImageSource::Render(test_image(0))).into_any_element()
            });
    }

    #[gpui::test]
    fn image_object_fit_cover_crops_to_element_bounds(cx: &mut TestAppContext) {
        let window = cx.add_empty_window();
        let image = test_image_with_size(200, 100);
        window.draw(point(px(0.), px(0.)), size(px(100.), px(100.)), |_, _| {
            img(ImageSource::Render(image.clone()))
                .size_full()
                .object_fit(ObjectFit::Fill)
                .into_any_element()
        });
        let full_tile_bounds = window.update(|window, _| {
            window
                .rendered_frame
                .scene
                .polychrome_sprites
                .last()
                .expect("fill image should paint a sprite")
                .tile
                .bounds
        });

        window.draw(point(px(10.), px(20.)), size(px(100.), px(100.)), |_, _| {
            img(ImageSource::Render(image))
                .size_full()
                .object_fit(ObjectFit::Cover)
                .into_any_element()
        });

        let (rendered_bounds, rendered_tile_bounds, scale_factor) = window.update(|window, _| {
            let sprite = window
                .rendered_frame
                .scene
                .polychrome_sprites
                .last()
                .expect("cover image should paint a sprite");
            (sprite.bounds, sprite.tile.bounds, window.scale_factor())
        });
        assert_eq!(
            rendered_bounds,
            Bounds {
                origin: point(px(10.).scale(scale_factor), px(20.).scale(scale_factor)),
                size: size(px(100.).scale(scale_factor), px(100.).scale(scale_factor)),
            }
        );
        assert_eq!(
            (
                rendered_tile_bounds.origin.x.0 - full_tile_bounds.origin.x.0,
                rendered_tile_bounds.origin.y.0 - full_tile_bounds.origin.y.0,
                rendered_tile_bounds.size.width.0,
                rendered_tile_bounds.size.height.0,
            ),
            (50, 0, 100, 100),
        );
    }

    #[gpui::test]
    fn explicit_aspect_ratio_is_not_overridden_by_intrinsic_ratio(cx: &mut TestAppContext) {
        let window = cx.add_empty_window();

        // A portrait image in a square container
        window.draw(point(px(0.), px(0.)), size(px(100.), px(100.)), |_, _| {
            div()
                .size(px(100.))
                .overflow_hidden()
                .child(
                    img(ImageSource::Render(test_image_with_size(100, 200)))
                        .size_full()
                        .aspect_square()
                        .object_fit(ObjectFit::Contain),
                )
                .into_any_element()
        });

        let (rendered_bounds, scale_factor) = window.update(|window, _| {
            let sprite = window
                .rendered_frame
                .scene
                .polychrome_sprites
                .last()
                .expect("contained image should paint a sprite");
            (sprite.bounds, window.scale_factor())
        });

        // The element stays 100x100, so the image is letterboxed horizontally
        assert_eq!(
            rendered_bounds,
            Bounds {
                origin: point(px(25.).scale(scale_factor), px(0.).scale(scale_factor)),
                size: size(px(50.).scale(scale_factor), px(100.).scale(scale_factor)),
            }
        );
    }

    #[gpui::test]
    fn image_object_fit_cover_clamps_corner_radii_to_visible_bounds(cx: &mut TestAppContext) {
        let window = cx.add_empty_window();
        window.draw(point(px(0.), px(0.)), size(px(100.), px(100.)), |_, _| {
            img(ImageSource::Render(test_image_with_size(200, 100)))
                .size_full()
                .rounded(px(100.))
                .object_fit(ObjectFit::Cover)
                .into_any_element()
        });

        let (corner_radius, expected_corner_radius) = window.update(|window, _| {
            (
                window
                    .rendered_frame
                    .scene
                    .polychrome_sprites
                    .last()
                    .map(|sprite| sprite.corner_radii.top_left),
                px(50.).scale(window.scale_factor()),
            )
        });
        assert_eq!(corner_radius, Some(expected_corner_radius));
    }

    #[gpui::test]
    fn stale_frame_index_is_clamped_when_image_changes(cx: &mut TestAppContext) {
        let window = cx.add_empty_window();

        // Assert that a cached frame_index from a previous multi-frame image
        // does not cause an out-of-bounds panic when the image is replaced
        // with one that has fewer frames.
        window.draw(point(px(0.), px(0.)), size(px(100.), px(100.)), |_, _| {
            div()
                .child(img(ImageSource::Render(test_image(5))).id(TEST_IMG_ID))
                .child(seed_frame_index(4))
                .into_any_element()
        });
        window.draw(point(px(0.), px(0.)), size(px(100.), px(100.)), |_, _| {
            img(ImageSource::Render(test_image(1)))
                .id(TEST_IMG_ID)
                .into_any_element()
        });
    }
}

/// A frame's delay as browsers play it: 10ms or less means 100ms, so a GIF saved with no
/// delay doesn't spin at the display's refresh rate.
pub(crate) fn frame_delay(data: &RenderImage, index: usize) -> Duration {
    let delay = Duration::from(data.delay(index));
    if delay <= Duration::from_millis(10) {
        Duration::from_millis(100)
    } else {
        delay
    }
}

thread_local! {
    /// Each window's earliest pending wake of each sort, keyed by whether it redraws.
    /// Kept apart so a slow redraw never promotes the frequent animation steps into redraws.
    static WAKES: std::cell::RefCell<collections::FxHashMap<(crate::WindowId, bool), Instant>> =
        Default::default();
    /// The views each window's pending redraw serves: only they re-render, so cached views
    /// elsewhere keep their frame. `true` once a wake for the view was asked outside a keyed
    /// subtree: its data changed, so every keyed subtree in it draws again.
    static WAKE_VIEWS: std::cell::RefCell<collections::FxHashMap<crate::WindowId, collections::FxHashMap<crate::EntityId, (Instant, bool)>>> =
        Default::default();
}

/// Redraw `window` once `due` has passed, instead of on every vsync until then.
pub fn wake_window_in(window: &mut Window, cx: &mut App, due: Duration) {
    wake(window, cx, Instant::now(), due, true, true);
}

thread_local! {
    static LAST_INPUT: std::cell::Cell<Option<Instant>> = const { std::cell::Cell::new(None) };
    static IDLE_AFTER: std::cell::Cell<Duration> = const { std::cell::Cell::new(Duration::from_secs(300)) };
}

/// Someone is at the window (a mouse move, key, scroll or focus): animations run.
pub fn note_input() {
    LAST_INPUT.with(|t| t.set(Some(Instant::now())));
}

/// When someone last touched a window, if anyone has since launch.
pub fn last_input() -> Option<Instant> {
    LAST_INPUT.with(|t| t.get())
}

/// How long without input before animated pictures hold their frame.
pub fn set_animation_idle(after: Duration) {
    IDLE_AFTER.with(|i| i.set(after));
}

/// Nobody has touched the window for a while: animated pictures hold the frame they're on, and
/// nothing is presented for them, which lets the GPU driver release its working memory.
pub fn animations_asleep() -> bool {
    let last = LAST_INPUT.with(|t| t.get()).unwrap_or_else(|| {
        let now = Instant::now();
        LAST_INPUT.with(|t| t.set(Some(now)));
        now
    });
    last.elapsed() >= IDLE_AFTER.with(|i| i.get())
}

/// The instant every animation's clock and wake grid count from.
pub(crate) fn anim_epoch() -> Instant {
    thread_local!(static EPOCH: Instant = Instant::now());
    EPOCH.with(|e| *e)
}

/// The frame a picture shows `at` into the shared clock, and how long until the next one.
pub(crate) fn shared_frame(data: &RenderImage, at: Duration) -> (usize, Duration) {
    let count = data.frame_count();
    let total: u128 = (0..count).map(|i| frame_delay(data, i).as_nanos()).sum();
    if count < 2 || total == 0 {
        return (0, Duration::ZERO);
    }
    let mut t = at.as_nanos() % total;
    for i in 0..count {
        let d = frame_delay(data, i).as_nanos();
        if t < d {
            return (i, Duration::from_nanos((d - t) as u64));
        }
        t -= d;
    }
    (count - 1, Duration::ZERO)
}

/// The fastest any animation steps: source frames quicker than this are sampled at it.
const MAX_RATE: Duration = if cfg!(any(target_os = "android", target_os = "ios")) {
    Duration::from_nanos(33_333_334)
} else {
    Duration::from_nanos(16_666_667)
};

thread_local! {
    /// The tick every animation steps on: one all their frame changes land on, at most MAX_RATE often.
    static ANIM_TICK: std::cell::Cell<Duration> = const { std::cell::Cell::new(MAX_RATE) };
    static GRAIN: std::cell::RefCell<collections::FxHashMap<crate::ImageId, Duration>> = Default::default();
}

/// The longest tick every frame change of a picture lands on: its delays' common divisor.
pub(crate) fn frame_grain(data: &RenderImage) -> Duration {
    GRAIN.with(|g| {
        let mut g = g.borrow_mut();
        if let Some(d) = g.get(&data.id) {
            return *d;
        }
        if g.len() > 4096 {
            g.clear();
        }
        let d = (0..data.frame_count()).map(|i| frame_delay(data, i)).fold(Duration::ZERO, common_tick);
        g.insert(data.id, d);
        d
    })
}

/// The longest tick both `a` and `b` are whole multiples of; zero is a multiple of any.
pub(crate) fn common_tick(a: Duration, b: Duration) -> Duration {
    let (mut a, mut b) = (a.as_nanos() as u64, b.as_nanos() as u64);
    while b != 0 {
        (a, b) = (b, a % b);
    }
    Duration::from_nanos(a)
}

pub(crate) fn anim_tick() -> Duration {
    ANIM_TICK.with(|t| t.get())
}

pub(crate) fn set_anim_tick(tick: Duration) {
    ANIM_TICK.with(|t| t.set(tick.max(MAX_RATE)));
}

/// The frame shown `since` the epoch when every animation steps on one `tick`, and how long
/// until it changes, landing on a tick.
pub(crate) fn ticked_frame(data: &RenderImage, since: Duration, tick: Duration) -> (usize, Duration) {
    let t = tick.as_nanos().max(1);
    let at = Duration::from_nanos((since.as_nanos() - since.as_nanos() % t) as u64);
    let (ix, left) = shared_frame(data, at);
    if left.is_zero() {
        return (ix, Duration::ZERO);
    }
    let next = (at + left).as_nanos().div_ceil(t) * t;
    (ix, Duration::from_nanos(next as u64).saturating_sub(since))
}

/// Step the window's animated pictures once `due` has passed, redrawing nothing else.
pub(crate) fn wake_animations_in(window: &mut Window, cx: &mut App, due: Duration) {
    wake_animations_after(window, cx, Instant::now(), due);
}

/// [`wake_animations_in`], `due` counted from when it was measured: showing the frames in between
/// can take a slow phone longer than the slack of a tick.
pub(crate) fn wake_animations_after(window: &mut Window, cx: &mut App, from: Instant, due: Duration) {
    wake(window, cx, from, due, false, false);
}

/// The tick, counted from the epoch, for what was due `due` after `from`: the first at or after
/// it, or after `now` once that has passed.
fn tick_for(from: Duration, due: Duration, now: Duration, tick: Duration) -> u32 {
    // A due that lands on a tick keeps it: the moments since it was measured would otherwise push
    // it a whole tick on, skipping every other frame.
    let slack = (tick / 4).min(Duration::from_millis(2));
    (from + due).max(now).saturating_sub(slack).as_nanos().div_ceil(tick.as_nanos()).max(1) as u32
}

/// [`wake_window_in`] for an animation's own step: nothing the view reads has changed, so its
/// keyed subtrees replay.
pub(crate) fn wake_motion_in(window: &mut Window, cx: &mut App, due: Duration) {
    wake(window, cx, Instant::now(), due, true, false);
}

fn wake(window: &mut Window, cx: &mut App, from: Instant, due: Duration, redraw: bool, data: bool) {
    // Wakes land on one shared grid, so many animations out of phase cost one wake per
    // tick rather than one each; animation-only steps share the animation tick.
    let tick = if redraw { Duration::from_millis(33) } else { anim_tick() };
    let epoch = anim_epoch();
    let since = |t: Instant| t.saturating_duration_since(epoch);
    let at = epoch + tick * tick_for(since(from), due, since(Instant::now()), tick);
    let key = (window.window_handle().window_id(), redraw);
    if redraw {
        let view = window.current_view();
        // Asked from inside a keyed subtree, as an animation frame is: that subtree draws again
        // and the rest of the view replays.
        let keyed = window.keyed_depth > 0;
        if keyed {
            window.keyed_asks.set(window.keyed_asks.get() + 1);
        }
        WAKE_VIEWS.with(|v| {
            let mut v = v.borrow_mut();
            let due = v.entry(key.0).or_default().entry(view).or_insert((at, false));
            due.0 = due.0.min(at);
            due.1 |= data && !keyed;
        });
    }
    arm(window, cx, key, at);
}

#[cfg(test)]
#[test]
fn a_slow_step_keeps_the_next_tick() {
    let ms = Duration::from_millis;
    let tick = ms(50);
    // Woken 1 ms into a tick, the next frame due at its end, however long the step took.
    for took in [0, 1, 5, 20, 45, 50] {
        assert_eq!(tick_for(ms(501), ms(49), ms(501 + took), tick), 11, "{took} ms");
    }
    // Past the tick it was due on, it waits for the next rather than run back to back.
    assert_eq!(tick_for(ms(501), ms(49), ms(570), tick), 12);
}

/// Past this, a wake still pending is taken for one whose task was dropped.
const STALE_WAKE: Duration = Duration::from_millis(250);

fn arm(window: &mut Window, cx: &mut App, key: (crate::WindowId, bool), at: Instant) {
    let sooner = WAKES.with(|w| {
        let mut w = w.borrow_mut();
        match w.get(&key) {
            // A wake at or before this one stands, even one already due whose task has yet to
            // run: replaced, its task would find itself stale and the step would slip a frame.
            // One long overdue is taken for a task that was dropped.
            Some(pending) if *pending <= at && Instant::now().saturating_duration_since(*pending) < STALE_WAKE => false,
            _ => {
                w.insert(key, at);
                true
            }
        }
    });
    if !sooner {
        return;
    }
    window
        .spawn(cx, async move |cx| {
            cx.background_executor().timer(at - Instant::now()).await;
            let current = WAKES.with(|w| w.borrow().get(&key).copied());
            if current == Some(at) {
                crate::draw_stats::probe(if key.1 { "wake_redraw" } else { "wake_step" }, Duration::ZERO);
                WAKES.with(|w| w.borrow_mut().remove(&key));
                cx.update(|window, cx| {
                    if !key.1 {
                        return window.step_animations(cx);
                    }
                    // Only the views due now: one asking for a later tick keeps its frame.
                    let (due, next) = WAKE_VIEWS.with(|v| {
                        let mut v = v.borrow_mut();
                        let Some(views) = v.get_mut(&key.0) else {
                            return (Vec::new(), None);
                        };
                        let due: Vec<_> = views.iter().filter(|(_, t)| t.0 <= at).map(|(id, t)| (*id, t.1)).collect();
                        for (id, _) in &due {
                            views.remove(id);
                        }
                        (due, views.values().map(|t| t.0).min())
                    });
                    for (view, data) in due {
                        if data {
                            cx.notify(view);
                        } else {
                            cx.notify_motion(view);
                        }
                    }
                    if let Some(next) = next {
                        arm(window, cx, key, next);
                    }
                })
                .ok();
            }
        })
        .detach();
}
