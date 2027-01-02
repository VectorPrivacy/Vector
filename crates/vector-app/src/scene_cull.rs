//! The scene drops primitives a later opaque rectangle hides whole, and nothing else.

use gpui::{
    BorderStyle, Bounds, ContentMask, Corners, Edges, Hsla, Quad, Scene, ScaledPixels, Shadow, hsla, point, size,
};

fn rect(x: f32, y: f32, w: f32, h: f32) -> Bounds<ScaledPixels> {
    Bounds { origin: point(ScaledPixels(x), ScaledPixels(y)), size: size(ScaledPixels(w), ScaledPixels(h)) }
}

fn quad(bounds: Bounds<ScaledPixels>, color: Hsla, radius: f32) -> Quad {
    Quad {
        order: 0,
        border_style: BorderStyle::Solid,
        bounds,
        content_mask: ContentMask::new(rect(0., 0., 4000., 4000.)),
        background: color.into(),
        border_color: hsla(0., 0., 0.5, 1.),
        corner_radii: Corners::all(ScaledPixels(radius)),
        border_widths: Edges::all(ScaledPixels(0.)),
    }
}

fn glow(bounds: Bounds<ScaledPixels>, radius: f32) -> Quad {
    let background = gpui::linear_gradient(90., gpui::linear_color_stop(SEE_THROUGH, 0.), gpui::linear_color_stop(OPAQUE, 1.));
    Quad { background, ..quad(bounds, OPAQUE, radius) }
}

fn finished(build: impl FnOnce(&mut Scene)) -> Scene {
    let mut scene = Scene::default();
    build(&mut scene);
    scene.finish();
    scene
}

const OPAQUE: Hsla = Hsla { h: 0., s: 0., l: 0.1, a: 1. };
const SEE_THROUGH: Hsla = Hsla { h: 0., s: 0., l: 0.1, a: 0.99 };

#[test]
fn stacked_backgrounds_leave_only_the_top_one() {
    let screen = rect(0., 0., 720., 1600.);
    let scene = finished(|s| {
        s.insert_primitive(quad(screen, OPAQUE, 0.));
        s.insert_primitive(quad(screen, OPAQUE, 0.));
        s.insert_primitive(quad(rect(10., 10., 100., 40.), SEE_THROUGH, 8.));
        s.insert_primitive(quad(screen, OPAQUE, 0.));
        s.insert_primitive(quad(rect(20., 20., 50., 50.), SEE_THROUGH, 4.));
    });
    assert_eq!(scene.quads.len(), 2);
    assert_eq!(scene.quads[1].bounds, rect(20., 20., 50., 50.));
}

#[test]
fn nothing_goes_missing_under_a_see_through_or_faded_cover() {
    let screen = rect(0., 0., 720., 1600.);
    for top in [quad(screen, SEE_THROUGH, 0.), {
        let mut q = quad(screen, OPAQUE, 0.);
        q.content_mask.fade.top_len = ScaledPixels(8.);
        q
    }, {
        let mut q = quad(screen, OPAQUE, 0.);
        q.content_mask.corner_radii = Corners::all(ScaledPixels(8.));
        q
    }] {
        let scene = finished(|s| {
            s.insert_primitive(glow(screen, 0.));
            s.insert_primitive(top);
        });
        // The strip that stays see-through is still drawn on.
        let edge = rect(0., 0., 720., 3.);
        let under: f32 = scene.quads.iter().filter(|q| q.order == 1).map(|q| shown(&q.bounds.intersect(&edge), &q.content_mask)).sum();
        assert_eq!(under, 720. * 3.);
    }
}

#[test]
fn a_square_cover_counts_the_pixels_it_draws() {
    let cover = rect(10.5, 10.5, 300., 300.);
    let scene = finished(|s| {
        s.insert_primitive(quad(cover, OPAQUE, 0.));
        s.insert_primitive(quad(cover, OPAQUE, 0.));
        s.insert_primitive(quad(rect(11., 11., 299., 299.), OPAQUE, 0.));
        s.insert_primitive(quad(cover, OPAQUE, 0.));
    });
    // A square fill draws whole pixels, those whose centres it holds, so nothing shows round it.
    assert_eq!(scene.quads.iter().map(|q| q.bounds).collect::<Vec<_>>(), [rect(10., 10., 300., 300.)]);
}

#[test]
fn a_shadow_counts_its_blur() {
    let card = rect(100., 100., 400., 400.);
    let shadow = |blur: f32| Shadow {
        order: 0,
        blur_radius: ScaledPixels(blur),
        bounds: card,
        corner_radii: Corners::all(ScaledPixels(0.)),
        content_mask: ContentMask::new(rect(0., 0., 1000., 1000.)),
        color: hsla(0., 0., 0., 0.5),
        element_bounds: card,
        element_corner_radii: Corners::all(ScaledPixels(0.)),
        inset: 0,
        pad: 0,
    };
    let scene = finished(|s| {
        s.insert_primitive(shadow(10.));
        s.insert_primitive(shadow(40.));
        s.insert_primitive(quad(rect(50., 50., 500., 500.), OPAQUE, 0.));
    });
    // Blur 10 reaches 30 past the card, inside the cover; blur 40 reaches 120, out of it.
    assert!(!scene.shadows.is_empty() && scene.shadows.iter().all(|s| s.blur_radius == ScaledPixels(40.)));
}

#[test]
fn what_lies_above_a_cover_stays() {
    let screen = rect(0., 0., 720., 1600.);
    let scene = finished(|s| {
        s.insert_primitive(quad(screen, OPAQUE, 0.));
        s.insert_primitive(quad(rect(0., 0., 100., 100.), OPAQUE, 0.));
        s.insert_primitive(quad(rect(0., 0., 50., 50.), SEE_THROUGH, 0.));
    });
    assert_eq!(scene.quads.len(), 3);
}

#[test]
fn a_backdrop_keeps_only_the_strip_left_showing() {
    let scene = finished(|s| {
        s.insert_primitive(quad(rect(0., 0., 300., 1600.), OPAQUE, 0.));
        s.insert_primitive(quad(rect(0., 0., 720., 1600.), SEE_THROUGH, 0.));
        s.insert_primitive(quad(rect(0., 48.4, 720., 1552.), OPAQUE, 0.));
    });
    // Cut at the first row whose centres the cover holds: the see-through fill in a piece on the
    // first quad, which that hides, and one beside it.
    let left: Vec<_> = scene.quads.iter().filter(|q| q.bounds.size.height.0 < 1000.).map(|q| q.bounds).collect();
    assert_eq!(left, [rect(0., 0., 300., 48.), rect(300., 0., 420., 48.)]);
}

#[test]
fn a_shaped_fill_is_cut_without_changing_its_shape() {
    let below = |radius: f32, border: f32| {
        let mut q = quad(rect(0., 0., 720., 1600.), OPAQUE, radius);
        q.border_widths = Edges::all(ScaledPixels(border));
        q
    };
    for q in [below(4., 0.), below(0., 1.)] {
        let scene = finished(|s| {
            s.insert_primitive(q);
            s.insert_primitive(quad(rect(0., 48., 720., 1552.), OPAQUE, 0.));
        });
        let left: Vec<_> = scene.quads.iter().filter(|q| q.order == 1).collect();
        assert!(!left.is_empty());
        assert!(left.iter().all(|q| q.bounds.intersect(&q.content_mask.bounds).origin.y.0 < 48.));
        // The slivers of its sides aren't worth a cut.
        let sides = 2. * 4. * 1552.;
        assert!(left.iter().map(|q| shown(&q.bounds, &q.content_mask)).sum::<f32>() <= 720. * 48. + sides);
    }
}

#[test]
fn a_cover_across_the_middle_leaves_two_strips() {
    let scene = finished(|s| {
        s.insert_primitive(quad(rect(0., 0., 1080., 1920.), OPAQUE, 0.));
        s.insert_primitive(quad(rect(0., 63., 1080., 1731.), OPAQUE, 0.));
        s.insert_primitive(quad(rect(0., 63., 1080., 1731.), SEE_THROUGH, 0.));
    });
    let bounds: Vec<_> = scene.quads.iter().map(|q| q.bounds).collect();
    assert_eq!(bounds, [rect(0., 0., 1080., 63.), rect(0., 1794., 1080., 126.), rect(0., 63., 1080., 1731.)]);
}

#[test]
fn a_centred_cover_leaves_a_frame() {
    let scene = finished(|s| {
        s.insert_primitive(quad(rect(0., 0., 2400., 1200.), OPAQUE, 0.));
        s.insert_primitive(quad(rect(600., 100., 1200., 1000.), OPAQUE, 0.));
    });
    let bounds: Vec<_> = scene.quads.iter().map(|q| q.bounds).collect();
    assert_eq!(
        bounds,
        [
            rect(0., 0., 2400., 100.),
            rect(0., 1100., 2400., 100.),
            rect(0., 100., 600., 1000.),
            rect(1800., 100., 600., 1000.),
            rect(600., 100., 1200., 1000.),
        ]
    );
}

#[test]
fn an_opaque_gradient_hides_what_is_under_it() {
    let bar = rect(0., 1400., 720., 200.);
    let gradient = |a: f32| {
        let mut q = quad(bar, OPAQUE, 0.);
        q.background = gpui::linear_gradient(
            90.,
            gpui::linear_color_stop(hsla(0.4, 0.9, 0.6, 1.), 0.),
            gpui::linear_color_stop(hsla(0.4, 0.5, 0.4, a), 1.),
        );
        q
    };
    let scene = finished(|s| {
        s.insert_primitive(quad(bar, OPAQUE, 0.));
        s.insert_primitive(gradient(1.));
    });
    assert_eq!(scene.quads.len(), 1);
    let scene = finished(|s| {
        s.insert_primitive(quad(bar, OPAQUE, 0.));
        s.insert_primitive(gradient(0.9));
    });
    assert_eq!(scene.quads.len(), 2);
}

#[test]
fn a_rounded_cover_hides_only_under_the_band_between_its_corners() {
    let rail = rect(0., 100., 136., 1200.);
    let mut top = quad(rail, OPAQUE, 0.);
    top.corner_radii.top_right = ScaledPixels(28.);
    let scene = finished(|s| {
        s.insert_primitive(quad(rect(0., 0., 720., 1600.), OPAQUE, 0.));
        s.insert_primitive(top);
    });
    // The backdrop keeps the strip right of the rail, above the band and below the rail.
    let under = |b: &Bounds<ScaledPixels>| b.origin.x.0 < 136. && b.origin.y.0 >= 128. && b.origin.y.0 + b.size.height.0 <= 1300.;
    assert!(scene.quads.iter().all(|q| q.order > 1 || !under(&q.bounds)));
    assert!(scene.quads.iter().any(|q| q.order == 1) && scene.quads.iter().any(|q| q.order == 2));
}

/// A see-through quad, which nothing culls.
fn glass(bounds: Bounds<ScaledPixels>) -> Quad {
    quad(bounds, hsla(0., 0., 0.2, 0.5), 0.)
}

/// Every primitive draws right after the topmost one under it, however many there are.
#[test]
fn draw_order_is_one_above_what_it_covers() {
    use rand::{Rng, SeedableRng};
    gpui::test_fill_savings(Some(0));
    for seed in 0..200 {
        let mut rng = rand::rngs::StdRng::seed_from_u64(seed);
        let mut seen: Vec<(Bounds<ScaledPixels>, u32)> = Vec::new();
        let n = rng.gen_range(1..=900);
        let scene = finished(|s| {
            for _ in 0..n {
                let b = rect(rng.gen_range(0.0..1000.), rng.gen_range(0.0..1000.), rng.gen_range(1.0..90.), rng.gen_range(1.0..90.));
                let order = seen.iter().filter(|(o, _)| o.intersects(&b)).map(|(_, o)| *o).max().unwrap_or(0) + 1;
                seen.push((b, order));
                s.insert_primitive(glass(b));
            }
        });
        // `finish` sorts by order alone, keeping painting order within one.
        seen.sort_by_key(|(_, o)| *o);
        let got: Vec<_> = scene.quads.iter().map(|q| (q.bounds, q.order)).collect();
        assert_eq!(got, seen, "seed {seed}");
    }
}

/// A cached subtree replayed draws exactly what painting it again would.
#[test]
fn a_replay_draws_what_painting_did() {
    let paint = |s: &mut Scene| {
        for i in 0..50 {
            let y = i as f32 * 20.;
            s.insert_primitive(glass(rect(0., y, 400., 30.)));
            s.push_layer(rect(10., y, 300., 20.));
            for k in 0..20 {
                s.insert_primitive(glass(rect(10. + k as f32 * 12., y, 14., 20.)));
            }
            s.insert_primitive(Shadow {
                order: 0,
                blur_radius: ScaledPixels(4.),
                bounds: rect(10., y, 50., 20.),
                corner_radii: Corners::all(ScaledPixels(0.)),
                content_mask: ContentMask::new(rect(0., 0., 4000., 500.)),
                color: hsla(0., 0., 0., 0.5),
                element_bounds: rect(10., y, 50., 20.),
                element_corner_radii: Corners::all(ScaledPixels(0.)),
                inset: 0,
                pad: 0,
            });
            s.pop_layer();
        }
    };
    let first = finished(paint);
    let again = finished(|s| s.replay(0..first.len(), &first));
    let whole = finished(|s| s.replay(0..again.len(), &again));
    assert_eq!(first.len(), again.len());
    assert_eq!(first.primitives_hash(), again.primitives_hash());
    assert_eq!(first.primitives_hash(), whole.primitives_hash());
    assert_eq!((first.quads.len(), first.shadows.len()), (whole.quads.len(), whole.shadows.len()));
}

const TIMELINE: Hsla = Hsla { h: 0., s: 0., l: 10. / 255., a: 1. };
const SHADE: Hsla = Hsla { h: 0., s: 0., l: 0., a: 0.3 };

fn picture(bounds: Bounds<ScaledPixels>, radius: f32, opacity: f32, opaque: bool) -> gpui::PolychromeSprite {
    let texels = size(gpui::DevicePixels(bounds.size.width.0 as i32), gpui::DevicePixels(bounds.size.height.0 as i32));
    gpui::PolychromeSprite::picture(bounds, ContentMask::new(rect(0., 0., 4000., 4000.)), Corners::all(ScaledPixels(radius)), texels, opacity, opaque)
}

fn shown(b: &Bounds<ScaledPixels>, mask: &ContentMask<ScaledPixels>) -> f32 {
    let b = b.intersect(&mask.bounds);
    b.size.width.0.max(0.) * b.size.height.0.max(0.)
}

#[test]
fn a_see_through_card_on_one_colour_is_an_opaque_middle_in_a_rim() {
    let card = rect(100., 100., 500., 400.);
    let scene = finished(|s| {
        s.insert_primitive(quad(rect(0., 0., 720., 1600.), TIMELINE, 0.));
        s.insert_primitive(quad(card, SHADE, 16.));
    });
    let card: Vec<_> = scene.quads.iter().filter(|q| q.order == 2).collect();
    let middle = card[0];
    // 10 of 255 under 30% black.
    assert_eq!((middle.background.as_solid().unwrap().to_rgb().r * 255.).round(), 7.);
    let at = scene.quads.iter().position(|q| q.order == 2).unwrap();
    assert_eq!(scene.quad_runs(at..scene.quads.len())[0].0, gpui::Shading::Opaque);
    let all: f32 = card.iter().map(|q| shown(&q.bounds, &q.content_mask)).sum();
    assert_eq!(all, 500. * 400.);
    assert!(shown(&middle.bounds, &middle.content_mask) > 0.9 * all);
}

#[test]
fn a_card_over_anything_else_stays_see_through() {
    let card = rect(100., 100., 500., 400.);
    let words = quad(rect(120., 120., 40., 10.), OPAQUE, 0.);
    let scene = finished(|s| {
        s.insert_primitive(quad(rect(0., 0., 720., 1600.), TIMELINE, 0.));
        s.insert_primitive(words);
        s.insert_primitive(quad(card, SHADE, 16.));
    });
    assert_eq!(scene.quads.last().unwrap().bounds, card);
    let scene = finished(|s| {
        s.insert_primitive(quad(rect(0., 0., 720., 1600.), TIMELINE, 0.));
        s.insert_primitive(picture(rect(120., 120., 40., 10.), 0., 1., true));
        s.insert_primitive(quad(card, SHADE, 16.));
    });
    assert_eq!(scene.quads.last().unwrap().bounds, card);
}

/// A layer takes over one sprite: pieces left behind would hold a stale frame around it.
#[test]
fn a_picture_a_layer_may_take_stays_one_sprite() {
    let on = rect(10., 10., 480., 300.);
    for opacity in [1., 0.5] {
        for radius in [0., 24.] {
            let scene = finished(|s| s.insert_primitive(picture(on, radius, opacity, false).for_a_layer()));
            assert_eq!(scene.polychrome_sprites.len(), 1);
            assert_eq!(scene.polychrome_sprites[0].content_mask.bounds, rect(0., 0., 4000., 4000.));
        }
    }
}

#[test]
fn nothing_is_drawn_under_the_middle_of_an_opaque_picture() {
    let (card, on) = (rect(100., 100., 500., 400.), rect(110., 150., 480., 300.));
    let of = |opacity: f32, opaque: bool| {
        finished(|s| {
            s.insert_primitive(quad(rect(0., 0., 720., 1600.), TIMELINE, 0.));
            s.insert_primitive(quad(card, SHADE, 16.));
            s.insert_primitive(picture(on, 12., opacity, opaque));
        })
    };
    let scene = of(1., true);
    let runs = scene.picture_runs(0..scene.polychrome_sprites.len());
    assert_eq!(runs.first().map(|r| r.0), Some(gpui::Shading::Opaque));
    let middle = scene.polychrome_sprites[0].content_mask.bounds;
    assert!(middle.size.width.0 * middle.size.height.0 > 0.9 * 480. * 300.);
    assert!(scene.quads.iter().filter(|q| q.order > 1).all(|q| shown(&q.bounds.intersect(&middle), &q.content_mask) == 0.));
    let pictures: f32 = scene.polychrome_sprites.iter().map(|p| shown(&p.bounds, &p.content_mask)).sum();
    assert_eq!(pictures, 480. * 300.);
    // An animation steps by finding its sprites by where they are and the tile they show.
    assert!(scene.polychrome_sprites.iter().all(|p| p.bounds == on && p.tile.bounds == scene.polychrome_sprites[0].tile.bounds));
    for scene in [of(0.99, true), of(1., false)] {
        assert!(scene.picture_runs(0..scene.polychrome_sprites.len()).iter().all(|r| r.0 != gpui::Shading::Opaque));
        assert!(scene.quads.iter().any(|q| shown(&q.bounds.intersect(&middle), &q.content_mask) == middle.size.width.0 * middle.size.height.0));
    }
}

#[test]
fn a_gradient_is_cut_round_its_cover() {
    let ring = rect(20., 20., 600., 200.);
    let scene = finished(|s| {
        s.insert_primitive(glow(ring, 20.));
        s.insert_primitive(quad(rect(22., 22., 596., 196.), OPAQUE, 18.));
    });
    let left: f32 = scene.quads.iter().filter(|q| q.background.as_solid().is_none()).map(|q| shown(&q.bounds, &q.content_mask)).sum();
    assert!(left < 0.15 * 600. * 200., "{left}");
}

#[test]
fn a_shadow_is_not_shaded_under_the_box_that_casts_it() {
    let card = rect(100., 100., 400., 400.);
    let shadow = |inset: u32, pad: u32| Shadow {
        order: 0,
        blur_radius: ScaledPixels(10.),
        bounds: card,
        corner_radii: Corners::all(ScaledPixels(16.)),
        content_mask: ContentMask::new(rect(0., 0., 4000., 4000.)),
        color: hsla(0., 0., 0., 0.4),
        element_bounds: card,
        element_corner_radii: Corners::all(ScaledPixels(16.)),
        inset,
        pad,
    };
    let drawn = |s: Shadow, cover: bool| {
        let scene = finished(|scene| {
            scene.insert_primitive(s);
            if cover {
                scene.insert_primitive(quad(card, OPAQUE, 16.));
            }
        });
        scene.shadows.iter().map(|s| shown(&s.bounds.dilate(ScaledPixels(30.)), &s.content_mask)).sum::<f32>()
    };
    let whole = drawn(shadow(0, 0), false);
    assert!(whole > 440. * 440. && whole < 460. * 460., "its tail is too faint to show");
    let round = whole - 388. * 388.;
    assert_eq!(drawn(shadow(2, 0), false), round);
    assert_eq!(drawn(shadow(0, 0), true), round, "nor under a cover");
    assert_eq!(drawn(shadow(2, 1), false), 460. * 460., "a live glow is restyled in place");
}

#[test]
fn a_shadow_ends_where_it_changes_no_pixel() {
    // The blurred edge's share this many radii out, summed from the bell curve itself.
    let tail = |x: f64| (0..4000).map(|i| (-0.5 * (x + i as f64 * 0.001).powi(2)).exp()).sum::<f64>() * 0.001 / std::f64::consts::TAU.sqrt();
    let card = rect(100., 100., 400., 400.);
    for blur in [0.5, 4., 10., 37.5] {
        let mut wider = 0.;
        for strength in [0.004, 0.05, 0.1, 0.25, 0.5, 0.8, 1.] {
            let scene = finished(|scene| {
                scene.insert_primitive(Shadow {
                    order: 0,
                    blur_radius: ScaledPixels(blur),
                    bounds: card,
                    corner_radii: Corners::all(ScaledPixels(16.)),
                    content_mask: ContentMask::new(rect(-1000., -1000., 4000., 4000.)),
                    color: hsla(0., 0., 0., strength),
                    element_bounds: card,
                    element_corner_radii: Corners::all(ScaledPixels(16.)),
                    inset: 0,
                    pad: 0,
                })
            });
            let reach = card.origin.x.0 - scene.shadows[0].content_mask.bounds.origin.x.0;
            assert!(reach >= wider, "a stronger one never ends sooner");
            wider = reach;
            let past = strength as f64 * tail((reach / blur) as f64);
            assert!(reach >= 3. * blur || past < 0.5 / 255., "{strength} at {blur}: {past}");
        }
    }
}

#[test]
fn an_outline_draws_its_border_alone() {
    let card = rect(100., 100., 400., 400.);
    let mut outline = quad(card, hsla(0., 0., 1., 0.), 16.);
    let of = |outline: Quad| {
        let scene = finished(|s| s.insert_primitive(outline));
        scene.quads.iter().map(|q| shown(&q.bounds, &q.content_mask)).sum::<f32>()
    };
    assert_eq!(of(outline), 0., "a clear fill without a border draws nothing");
    outline.border_widths = Edges::all(ScaledPixels(2.));
    let border = of(outline);
    assert!(border >= 400. * 400. - 396. * 396. && border <= 400. * 400. - 382. * 382., "{border}");
}

#[test]
fn a_fill_in_a_rounded_clip_keeps_the_clips_corners() {
    let clip = ContentMask { corner_radii: Corners::all(ScaledPixels(22.)), ..ContentMask::new(rect(36., 8., 648., 700.)) };
    let mut body = quad(rect(36., 128., 648., 580.), OPAQUE, 0.);
    body.content_mask = clip.clone();
    let scene = finished(|s| s.insert_primitive(body));
    assert_eq!(scene.quad_runs(0..scene.quads.len())[0].0, gpui::Shading::Opaque);
    assert_eq!(scene.quads.iter().map(|q| shown(&q.bounds, &q.content_mask)).sum::<f32>(), 648. * 580.);
    assert!(scene.quads[1..].iter().all(|q| q.content_mask == clip));
}

#[test]
fn a_rounded_gradient_keeps_its_colours_where_they_were() {
    let panel = rect(100., 100., 500., 400.);
    let background = gpui::linear_gradient(180., gpui::linear_color_stop(TIMELINE, 0.), gpui::linear_color_stop(OPAQUE, 1.));
    let scene = finished(|s| s.insert_primitive(Quad { background, ..quad(panel, OPAQUE, 16.) }));
    let runs: Vec<_> = scene.quad_runs(0..scene.quads.len()).iter().map(|r| r.0).collect();
    assert_eq!(runs, [gpui::Shading::OpaqueGradient, gpui::Shading::Full]);
    assert!(scene.quads.iter().all(|q| q.bounds == panel), "the bounds place the colours");
    assert_eq!(scene.quads.iter().map(|q| shown(&q.bounds, &q.content_mask)).sum::<f32>(), 500. * 400.);
}

#[test]
fn a_gradient_card_that_clips_itself_leaves_its_corners_to_the_full_shader() {
    let panel = rect(100., 100., 500., 400.);
    let clip = ContentMask { corner_radii: Corners::all(ScaledPixels(16.)), ..ContentMask::new(panel) };
    let mut line = quad(panel, Hsla::default(), 16.);
    line.border_widths = Edges::all(ScaledPixels(1.));
    for card in [glow(panel, 16.), line] {
        let scene = finished(|s| s.insert_primitive(Quad { content_mask: clip.clone(), ..card }));
        let runs = scene.quad_runs(0..scene.quads.len());
        let full = runs.iter().filter(|r| r.0 == gpui::Shading::Full).flat_map(|r| r.1.clone());
        let full = full.map(|i| shown(&scene.quads[i].bounds, &scene.quads[i].content_mask)).sum::<f32>();
        // A line is too thin to be worth a pipeline of its own.
        assert!(full <= 4. * 32. * 32. + 2. * (500. + 400.), "{full}");
    }
}

#[test]
fn a_divider_is_a_line_not_a_box() {
    let clip = ContentMask { corner_radii: Corners::all(ScaledPixels(22.)), ..ContentMask::new(rect(0., 0., 600., 600.)) };
    let mut list = quad(rect(0., 0., 600., 600.), hsla(0., 0., 1., 0.), 0.);
    list.content_mask = clip.clone();
    list.border_widths.top = ScaledPixels(2.);
    let scene = finished(|s| s.insert_primitive(list));
    assert_eq!(scene.quads.len(), 1);
    assert_eq!((scene.quads[0].bounds, scene.quads[0].content_mask.clone()), (rect(0., 0., 600., 2.), clip));
    assert_eq!(scene.quads[0].background.as_solid(), Some(hsla(0., 0., 0.5, 1.)));
}

/// What the shaders make of a scene of solid quads and flat pictures: their own arithmetic, one
/// pixel at a time, rounded to 8 bits after each blend.
mod raster {
    use super::*;
    use gpui::{Background, PolychromeSprite, PrimitiveBatch};

    fn sdf(p: [f32; 2], b: &Bounds<ScaledPixels>, r: &Corners<ScaledPixels>) -> f32 {
        let half = [b.size.width.0 / 2., b.size.height.0 / 2.];
        let c = [p[0] - b.origin.x.0 - half[0], p[1] - b.origin.y.0 - half[1]];
        let radius = corner(c, r);
        let q = [c[0].abs() - half[0] + radius, c[1].abs() - half[1] + radius];
        round_sdf(q, radius)
    }

    fn corner(c: [f32; 2], r: &Corners<ScaledPixels>) -> f32 {
        match (c[0] < 0., c[1] < 0.) {
            (true, true) => r.top_left.0,
            (true, false) => r.bottom_left.0,
            (false, true) => r.top_right.0,
            (false, false) => r.bottom_right.0,
        }
    }

    fn round_sdf(q: [f32; 2], radius: f32) -> f32 {
        if radius == 0. {
            return q[0].max(q[1]);
        }
        (q[0].max(0.).powi(2) + q[1].max(0.).powi(2)).sqrt() + q[0].max(q[1]).min(0.) - radius
    }

    pub fn inside(p: [f32; 2], b: &Bounds<ScaledPixels>) -> bool {
        p[0] >= b.origin.x.0 && p[1] >= b.origin.y.0 && p[0] < b.origin.x.0 + b.size.width.0 && p[1] < b.origin.y.0 + b.size.height.0
    }

    pub fn mask(p: [f32; 2], m: &ContentMask<ScaledPixels>) -> f32 {
        if m.corner_radii == Corners::default() { 1. } else { (0.5 - sdf(p, &m.bounds, &m.corner_radii)).clamp(0., 1.) }
    }

    fn solid(b: &Background) -> [f32; 4] {
        b.as_solid().unwrap_or_default().shader_rgba()
    }

    fn over(below: [f32; 4], above: [f32; 4]) -> [f32; 4] {
        let a = above[3] + below[3] * (1. - above[3]);
        if a <= 0. {
            return [0.; 4];
        }
        let c = |i: usize| (above[i] * above[3] + below[i] * below[3] * (1. - above[3])) / a;
        [c(0), c(1), c(2), a]
    }

    fn quad_color(q: &Quad, p: [f32; 2]) -> [f32; 4] {
        let bg = match q.background.as_solid() {
            Some(_) => solid(&q.background),
            // Any gradient stands for one down its bounds: these place its colours.
            None => {
                let t = (p[1] - q.bounds.origin.y.0) / q.bounds.size.height.0;
                [t, 0.3, 1. - t, 0.2 + 0.6 * t]
            }
        };
        let w = &q.border_widths;
        if q.corner_radii == Corners::default() && *w == Edges::default() {
            return bg;
        }
        let half = [q.bounds.size.width.0 / 2., q.bounds.size.height.0 / 2.];
        let c = [p[0] - q.bounds.origin.x.0 - half[0], p[1] - q.bounds.origin.y.0 - half[1]];
        let radius = corner(c, &q.corner_radii);
        let border = [if c[0] < 0. { w.left.0 } else { w.right.0 }, if c[1] < 0. { w.top.0 } else { w.bottom.0 }];
        let border = border.map(|b| if b == 0. { -0.5 } else { b });
        let to_corner = [c[0].abs() - half[0], c[1].abs() - half[1]];
        let to_center = to_corner.map(|v| v + radius);
        let straight = [to_corner[0] + border[0], to_corner[1] + border[1]];
        if straight.iter().all(|v| *v < -0.5) && !to_center.iter().all(|v| *v >= 0.) {
            return bg;
        }
        let outer = round_sdf(to_center, radius);
        let inner = if to_center.iter().any(|v| *v <= 0.) {
            -straight[0].max(straight[1])
        } else if straight.iter().any(|v| *v > 0.) {
            -1.
        } else {
            -(outer + border[0])
        };
        let mut color = bg;
        if inner.max(outer) < 0.5 {
            let (edge, k) = (over(bg, q.border_color.shader_rgba()), (0.5 - inner).clamp(0., 1.));
            for i in 0..4 {
                color[i] += (edge[i] - color[i]) * k;
            }
        }
        color[3] *= (0.5 - outer).clamp(0., 1.);
        color
    }

    fn picture_color(s: &PolychromeSprite) -> [f32; 3] {
        // A colour of its own for each picture, told apart by its tile's size.
        let t = s.tile.bounds.size;
        [(t.width.0 % 97) as f32 / 97., (t.height.0 % 89) as f32 / 89., 0.6]
    }

    pub fn draw(scene: &Scene, w: usize, h: usize) -> Vec<[u8; 3]> {
        let mut out = vec![[40u8, 90, 160]; w * h];
        let mut blend = |b: &Bounds<ScaledPixels>, m: &ContentMask<ScaledPixels>, color: &dyn Fn([f32; 2]) -> [f32; 4]| {
            for y in 0..h {
                for x in 0..w {
                    let p = [x as f32 + 0.5, y as f32 + 0.5];
                    if inside(p, b) && inside(p, &m.bounds) {
                        let c = color(p);
                        let a = c[3] * mask(p, m);
                        for i in 0..3 {
                            let to = &mut out[y * w + x][i];
                            *to = ((c[i] * a + *to as f32 / 255. * (1. - a)) * 255.).round().clamp(0., 255.) as u8;
                        }
                    }
                }
            }
        };
        for batch in scene.batches() {
            match batch {
                PrimitiveBatch::Quads(range) => {
                    scene.quads[range].iter().for_each(|q| blend(&q.bounds, &q.content_mask, &|p| quad_color(q, p)));
                }
                PrimitiveBatch::PolychromeSprites { range, .. } => {
                    for at in range {
                        let s = &scene.polychrome_sprites[at];
                        let [r, g, b] = picture_color(s);
                        let shading = scene.picture_runs(at..at + 1)[0].0;
                        blend(&s.bounds, &s.content_mask, &|p| match shading {
                            gpui::Shading::Opaque => [r * s.opacity, g * s.opacity, b * s.opacity, 1.],
                            gpui::Shading::Plain => [r, g, b, s.opacity],
                            _ => [r, g, b, s.opacity * (0.5 - sdf(p, &s.bounds, &s.corner_radii)).clamp(0., 1.)],
                        });
                    }
                }
                _ => {}
            }
        }
        out
    }
}

#[test]
fn a_see_through_picture_is_drawn_plainly_inside_its_edges() {
    let scene = |on: Bounds<ScaledPixels>, radius: f32| finished(|s| s.insert_primitive(picture(on, radius, 0.5, false)));
    let kinds = |scene: &gpui::Scene| -> Vec<gpui::Shading> {
        (0..scene.polychrome_sprites.len()).map(|at| scene.picture_runs(at..at + 1)[0].0).collect()
    };
    let square = scene(rect(100., 100., 480., 300.), 0.);
    assert_eq!(kinds(&square), [gpui::Shading::Plain]);
    // A sticker's worth of pixels is left alone, and so are edges between two pixels.
    assert_eq!(kinds(&scene(rect(100., 100., 40., 40.), 0.)), [gpui::Shading::Full]);
    let between = scene(rect(100.5, 100., 480., 300.), 0.);
    let rounded = scene(rect(100., 100., 480., 300.), 12.);
    for scene in [between, rounded] {
        let plain: Vec<_> = scene.polychrome_sprites.iter().zip(kinds(&scene)).filter(|(_, kind)| *kind == gpui::Shading::Plain).collect();
        assert_eq!(plain.len(), 1);
        assert!(shown(&plain[0].0.bounds, &plain[0].0.content_mask) > 0.9 * 480. * 300.);
        let all: f32 = scene.polychrome_sprites.iter().map(|p| shown(&p.bounds, &p.content_mask)).sum();
        assert_eq!(all, 480. * 300.);
    }
}

#[test]
fn a_shade_over_a_picture_is_drawn_in_it() {
    let scene = |shade: Hsla| {
        gpui::test_fill_savings(Some(gpui::fill_savings() | gpui::FILL_DIM));
        finished(|s| {
            s.insert_primitive(picture(rect(0., 0., 720., 1600.), 0., 1., true));
            s.insert_primitive(quad(rect(0., 100., 720., 1500.), shade, 0.));
        })
    };
    let black = scene(hsla(0., 0., 0., 0.4));
    let shown: f32 = black.quads.iter().map(|q| shown(&q.bounds, &q.content_mask)).sum();
    assert!(shown < 0.01 * 720. * 1500., "{shown}");
    assert!(black.polychrome_sprites.iter().any(|s| (s.opacity - 0.6).abs() < 1e-6));
    assert_eq!(scene(hsla(0., 0., 0.2, 0.4)).polychrome_sprites.iter().filter(|s| s.opacity < 1.).count(), 0);
}

/// Random piles of cards, clips and pictures look the same however they are taken apart.
#[test]
fn taking_a_scene_apart_changes_no_pixel() {
    let mut state = 0x9e37_79b9_7f4a_7c15u64;
    let mut next = move |below: u32| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state % below as u64) as u32
    };
    let savings = gpui::fill_savings() | gpui::FILL_DIM;
    let mut cut = 0;
    for round in 0..400 {
        let mut made: Vec<Piece> = Vec::new();
        // One in three grows and fades in, as a menu does: nothing lies on whole pixels.
        let zoom = (next(3) == 0).then(|| (0.9 + next(100) as f32 / 1000., next(40) as f32 / 4., [1., 0.6][next(2) as usize]));
        for _ in 0..3 + next(7) {
            let (w, h) = (40 + next(200), 40 + next(200));
            let (x, y) = (next(SIDE as u32 - 30), next(SIDE as u32 - 30));
            let b = rect(x as f32, y as f32, w as f32, h as f32);
            let most = w.min(h) as f32 / 2.;
            let mut radius = || if next(3) == 0 { ScaledPixels(0.) } else { ScaledPixels((next(80) as f32 / 2.).min(most)) };
            let radii = match radius() {
                r if r.0 as u32 % 2 == 0 => Corners::all(r),
                r => Corners { top_left: r, top_right: r, bottom_right: radius(), bottom_left: radius() },
            };
            let color = hsla(next(10) as f32 / 10., 0.5, if next(4) == 0 { 0. } else { next(10) as f32 / 10. }, [0., 0.3, 0.5, 1., 1.][next(5) as usize]);
            let mut q = quad(b, color, 0.);
            q.corner_radii = radii;
            q.border_color = Hsla::default();
            if next(2) == 0 {
                q.border_widths = Edges::all(ScaledPixels(1. + next(4) as f32));
                if next(3) == 0 {
                    let (all, side) = (q.border_widths, next(4));
                    let only = |at: u32, w: ScaledPixels| if at == side { w } else { ScaledPixels(0.) };
                    q.border_widths = Edges { top: only(0, all.top), right: only(1, all.right), bottom: only(2, all.bottom), left: only(3, all.left) };
                    q.background = Hsla::default().into();
                }
                q.border_color = hsla(0.3, 0.5, 0.7, if next(2) == 0 { 1. } else { 0.4 });
            }
            let clip = rect(next(60) as f32, next(60) as f32, 120. + next(60) as f32, 120. + next(60) as f32);
            q.content_mask = ContentMask::new(if next(2) == 0 { clip } else { rect(0., 0., SIDE as f32, SIDE as f32) });
            if next(3) == 0 {
                q.content_mask.corner_radii = Corners::all(ScaledPixels(next(60) as f32));
            }
            let sprite = (next(4) == 0).then(|| {
                let texels = size(gpui::DevicePixels(w as i32), gpui::DevicePixels(h as i32));
                let opacity = [1., 1., 0.4][next(3) as usize];
                gpui::PolychromeSprite::picture(b, q.content_mask, radii, texels, opacity, next(3) > 0)
            });
            if zoom.is_none() && sprite.is_none() && next(4) == 0 {
                q.background = glow(b, 0.).background;
            }
            made.push((q, sprite));
            if sprite.is_some() && next(2) == 0 {
                let mut shade = quad(rect((x + next(40)) as f32, (y + next(40)) as f32, w as f32, h as f32), hsla(0., 0., 0., 0.4), 0.);
                shade.content_mask = q.content_mask;
                made.push((shade, None));
            }
        }
        if let Some((k, shift, fade)) = zoom {
            let fit = |v: &mut ScaledPixels, by: f32| v.0 = v.0 * k + by;
            let place = |b: &mut Bounds<ScaledPixels>| {
                fit(&mut b.origin.x, shift);
                fit(&mut b.origin.y, shift);
                fit(&mut b.size.width, 0.);
                fit(&mut b.size.height, 0.);
            };
            let round = |c: &mut Corners<ScaledPixels>| [&mut c.top_left, &mut c.top_right, &mut c.bottom_right, &mut c.bottom_left].map(|r| fit(r, 0.));
            for (q, sprite) in &mut made {
                place(&mut q.bounds);
                round(&mut q.corner_radii);
                place(&mut q.content_mask.bounds);
                round(&mut q.content_mask.corner_radii);
                let w = &mut q.border_widths;
                [&mut w.top, &mut w.right, &mut w.bottom, &mut w.left].map(|w| fit(w, 0.));
                q.background = q.background.as_solid().unwrap_or_default().opacity(fade).into();
                q.border_color.a *= fade;
                if let Some(s) = sprite {
                    (s.bounds, s.corner_radii, s.content_mask) = (q.bounds, q.corner_radii, q.content_mask);
                    s.opacity *= fade;
                }
            }
        }
        // A layer draws all it holds in one order, whatever lies on what.
        let layer = round % 4 == 0;
        let (mut worst, pieces) = compared(&made, layer, savings);
        cut += (pieces[0] != pieces[1]) as usize;
        if worst.0 <= MOST_OFF {
            continue;
        }
        // Only what it takes to go wrong.
        let mut at = 0;
        while at < made.len() {
            let mut fewer = made.clone();
            fewer.remove(at);
            match compared(&fewer, layer, savings).0 {
                off if off.0 > MOST_OFF => (made, worst) = (fewer, off),
                _ => at += 1,
            }
        }
        panic!("round {round}, layer {layer}: off by {} at {},{} in {made:?}", worst.0, worst.1 % SIDE, worst.1 / SIDE);
    }
    assert!(cut > 250, "only {cut} scenes were taken apart");
}

const SIDE: usize = 240;
/// A blend onto a colour already rounded can land one step away.
const MOST_OFF: u8 = 1;
type Piece = (Quad, Option<gpui::PolychromeSprite>);

/// The furthest a pixel of `made` moves between no savings and `savings`, and where; then how many
/// pieces each draws.
fn compared(made: &[Piece], layer: bool, savings: u32) -> ((u8, usize), [usize; 2]) {
    let [(a, whole), (b, cut)] = [0, savings].map(|bits| {
        gpui::test_fill_savings(Some(bits));
        let scene = finished(|s| {
            if layer {
                s.push_layer(rect(0., 0., SIDE as f32, SIDE as f32));
            }
            for (q, sprite) in made {
                match sprite {
                    Some(sprite) => s.insert_primitive(*sprite),
                    None => s.insert_primitive(*q),
                }
            }
            if layer {
                s.pop_layer();
            }
        });
        (raster::draw(&scene, SIDE, SIDE), scene.quads.len() + scene.polychrome_sprites.len())
    });
    let off = |(a, b): (&[u8; 3], &[u8; 3])| a.iter().zip(b).map(|(a, b)| a.abs_diff(*b)).max().unwrap_or(0);
    let worst = a.iter().zip(&b).map(off).enumerate().map(|(i, off)| (off, i)).max_by_key(|(off, _)| *off).unwrap_or_default();
    (worst, [whole, cut])
}

/// An atlas of one texture per tile, whose texels a test can read back.
#[derive(Default)]
struct Texels(std::sync::Mutex<Vec<(gpui::AtlasTile, Vec<u8>)>>);

impl gpui::PlatformAtlas for Texels {
    fn get_or_insert_with<'a>(
        &self,
        key: gpui::AtlasKey,
        build: &mut dyn FnMut() -> gpui::Result<Option<(gpui::Size<gpui::DevicePixels>, std::borrow::Cow<'a, [u8]>)>>,
    ) -> gpui::Result<Option<gpui::AtlasTile>> {
        let Some((size, bytes)) = build()? else { return Ok(None) };
        let mut tiles = self.0.lock().unwrap();
        let texture_id = gpui::AtlasTextureId { index: tiles.len() as u32, kind: key.texture_kind() };
        let tile = gpui::AtlasTile { texture_id, tile_id: gpui::TileId(0), padding: 0, bounds: Bounds { origin: Default::default(), size } };
        tiles.push((tile, bytes.into_owned()));
        Ok(Some(tile))
    }

    fn get_or_insert_padded_with<'a>(
        &self,
        key: gpui::AtlasKey,
        build: &mut dyn FnMut() -> gpui::Result<Option<(gpui::Size<gpui::DevicePixels>, std::borrow::Cow<'a, [u8]>)>>,
    ) -> gpui::Result<Option<gpui::AtlasTile>> {
        self.get_or_insert_with(key, build)
    }

    fn remove(&self, _: &gpui::AtlasKey) {}
}

impl Texels {
    /// What a linear sampler reads for `sprite` at pixel centre `(x, y)`.
    fn sample(&self, sprite: &gpui::MonochromeSprite, x: f32, y: f32) -> f32 {
        let tiles = self.0.lock().unwrap();
        let (whole, bytes) = &tiles[sprite.tile.texture_id.index as usize];
        let (w, h) = (whole.bounds.size.width.0, whole.bounds.size.height.0);
        let (b, t) = (&sprite.bounds, &sprite.tile.bounds);
        let u = t.origin.x.0 as f32 + (x - b.origin.x.0) / b.size.width.0 * t.size.width.0 as f32 - 0.5;
        let v = t.origin.y.0 as f32 + (y - b.origin.y.0) / b.size.height.0 * t.size.height.0 as f32 - 0.5;
        let at = |i: f32, j: f32| bytes[((j as i32).clamp(0, h - 1) * w + (i as i32).clamp(0, w - 1)) as usize] as f32 / 255.;
        let (i, j) = (u.floor(), v.floor());
        let (fx, fy) = (u - i, v - j);
        (at(i, j) * (1. - fx) + at(i + 1., j) * fx) * (1. - fy) + (at(i, j + 1.) * (1. - fx) + at(i + 1., j + 1.) * fx) * fy
    }
}

/// A shadow drawn from its blur is the shadow the shader draws, everywhere outside its element.
#[test]
fn a_soft_shadow_matches_the_shaders() {
    use rand::{Rng, SeedableRng};
    gpui::test_fill_savings(Some(gpui::fill_savings() | gpui::FILL_SOFT));
    let mut rng = rand::rngs::StdRng::seed_from_u64(7);
    let holds = |b: &Bounds<ScaledPixels>, x: f32, y: f32| {
        x >= b.origin.x.0 && y >= b.origin.y.0 && x < b.origin.x.0 + b.size.width.0 && y < b.origin.y.0 + b.size.height.0
    };
    let mut softened = 0;
    for round in 0..60 {
        let blur = rng.gen_range(4.0..48f32);
        let (w, h) = (rng.gen_range(20.0..700f32), rng.gen_range(20.0..700f32));
        let element = rect(rng.gen_range(80..200) as f32, rng.gen_range(80..200) as f32, w.round(), h.round());
        let shift = if round % 2 == 0 { 0. } else { rng.gen_range(0.0..20.) };
        let bounds = rect(element.origin.x.0, element.origin.y.0 + shift, w.round(), h.round());
        let radii = Corners::all(ScaledPixels(rng.gen_range(0.0..0.5) * w.min(h).round()));
        let inset = if round % 3 == 0 { 0 } else { 2 };
        let shadow = Shadow {
            order: 0,
            blur_radius: ScaledPixels(blur),
            bounds,
            corner_radii: radii,
            content_mask: ContentMask::new(rect(0., 0., 1000., 1000.)),
            color: hsla(0., 0., 0., 0.6),
            element_bounds: element,
            element_corner_radii: radii,
            inset,
            pad: 0,
        };
        let atlas = std::sync::Arc::new(Texels::default());
        let mut scene = Scene::default();
        scene.insert_primitive(shadow);
        scene.finish_softly(atlas.clone());
        if scene.monochrome_sprites.is_empty() {
            continue;
        }
        softened += 1;
        let half = [bounds.size.width.0 / 2., bounds.size.height.0 / 2.];
        for y in (0..1000).step_by(7) {
            for x in (0..1000).step_by(3) {
                let (x, y) = (x as f32 + 0.5, y as f32 + 0.5);
                let from = [x - bounds.origin.x.0 - half[0], y - bounds.origin.y.0 - half[1]];
                let exact = gpui::shadow_coverage(from, half, &radii, blur);
                let drawn: Vec<_> = scene.monochrome_sprites.iter().filter(|s| holds(&s.bounds, x, y) && holds(&s.content_mask.bounds, x, y)).collect();
                let by_shader = scene.shadows.iter().filter(|s| holds(&s.content_mask.bounds, x, y)).count();
                assert!(drawn.len() + by_shader <= 1, "{x},{y} is drawn twice");
                // Under the box that casts it, a box-shadow draws nothing.
                if by_shader == 0 && !(inset == 2 && holds(&element, x, y)) {
                    let alpha = drawn.first().map_or(0., |s| atlas.sample(s, x, y));
                    // The shader's own two ways of blurring meet in a step of about one.
                    let off = (alpha - exact).abs() * 0.6 * 255.;
                    assert!(off < 2., "round {round} at {x},{y}: {alpha} for {exact}, blur {blur}, {bounds:?} {radii:?}");
                }
            }
        }
    }
    assert!(softened > 40, "{softened}");
}

/// Under a rounded mask, a shadow keeps the full shader at the mask's corners alone, and every pixel
/// still draws once, as thin as the mask makes it.
#[test]
fn a_shadow_under_a_rounded_mask_is_softened_clear_of_its_corners() {
    gpui::test_fill_savings(Some(gpui::fill_savings() | gpui::FILL_SOFT));
    let element = rect(130., 130., 130., 130.);
    let mask = ContentMask { corner_radii: Corners::all(ScaledPixels(30.)), ..ContentMask::new(rect(100., 100., 600., 500.)) };
    let shadow = Shadow {
        order: 0,
        blur_radius: ScaledPixels(40.),
        bounds: rect(130., 150., 130., 130.),
        corner_radii: Corners::all(ScaledPixels(29.)),
        content_mask: mask,
        color: hsla(0., 0., 0., 0.6),
        element_bounds: element,
        element_corner_radii: Corners::all(ScaledPixels(29.)),
        inset: 2,
        pad: 0,
    };
    let mut scene = Scene::default();
    scene.insert_primitive(shadow);
    scene.finish_softly(std::sync::Arc::new(Texels::default()));
    assert!(!scene.monochrome_sprites.is_empty(), "nothing was softened");
    let corners: Vec<_> = scene.shadows.iter().filter(|s| s.content_mask.corner_radii != Corners::default()).collect();
    assert_eq!(corners.len(), 1);
    assert_eq!(corners[0].content_mask.bounds, rect(100., 100., 60., 60.));
    for y in 100..370 {
        for x in 100..350 {
            let p = [x as f32 + 0.5, y as f32 + 0.5];
            let by: Vec<_> = scene
                .monochrome_sprites
                .iter()
                .filter(|s| raster::inside(p, &s.bounds))
                .map(|s| s.content_mask)
                .chain(scene.shadows.iter().map(|s| s.content_mask))
                .filter(|m| raster::inside(p, &m.bounds))
                .map(|m| raster::mask(p, &m))
                .collect();
            if raster::inside(p, &element) {
                assert!(by.len() <= 1, "{p:?} is drawn twice");
            } else {
                assert_eq!(by, [raster::mask(p, &mask)], "{p:?}");
            }
        }
    }
}

/// A shadow that grows as it opens draws from one blur all the way.
#[test]
fn a_growing_shadow_keeps_its_blur() {
    gpui::test_fill_savings(Some(gpui::fill_savings() | gpui::FILL_SOFT));
    let of = |scale: f32| {
        let bounds = rect(300. * scale, 300. * scale, 800. * scale, 500. * scale);
        Shadow {
            order: 0,
            blur_radius: ScaledPixels(40. * scale),
            bounds,
            corner_radii: Corners::all(ScaledPixels(20. * scale)),
            content_mask: ContentMask::new(rect(0., 0., 4000., 4000.)),
            color: hsla(0., 0., 0., 0.6),
            element_bounds: bounds,
            element_corner_radii: Corners::all(ScaledPixels(20. * scale)),
            inset: 2,
            pad: 0,
        }
    };
    let atlas = std::sync::Arc::new(Texels::default());
    let mut scene = Scene::default();
    for scale in [0.9, 0.95, 0.99, 1.] {
        scene.insert_primitive(of(scale));
    }
    scene.finish_softly(atlas.clone());
    assert!(scene.monochrome_sprites.len() > 4 * 8);
    let blurs = atlas.0.lock().unwrap().iter().map(|(_, bytes)| bytes.clone()).collect::<std::collections::HashSet<_>>();
    assert_eq!(blurs.len(), 1);
}

/// A layer's shadow stays under the rest of that layer when its blur draws it.
#[test]
fn a_soft_shadow_keeps_its_place_in_a_layer() {
    gpui::test_fill_savings(Some(gpui::fill_savings() | gpui::FILL_SOFT));
    let card = rect(300., 300., 300., 300.);
    let screen = rect(0., 0., 1000., 1000.);
    let mut scene = Scene::default();
    scene.insert_primitive(quad(screen, OPAQUE, 0.));
    scene.push_layer(screen);
    scene.insert_primitive(quad(card, SEE_THROUGH, 16.));
    scene.insert_primitive(Shadow {
        order: 0,
        blur_radius: ScaledPixels(40.),
        bounds: card,
        corner_radii: Corners::all(ScaledPixels(16.)),
        content_mask: ContentMask::new(screen),
        color: hsla(0., 0., 0., 0.6),
        element_bounds: card,
        element_corner_radii: Corners::all(ScaledPixels(16.)),
        inset: 0,
        pad: 0,
    });
    scene.pop_layer();
    scene.finish_softly(std::sync::Arc::new(Texels::default()));
    let (ground, card) = (scene.quads.first().unwrap().order, scene.quads.last().unwrap().order);
    assert!(!scene.monochrome_sprites.is_empty());
    assert!(scene.monochrome_sprites.iter().all(|s| s.order > ground && s.order < card));
}

#[test]
fn soft_shadows_and_glyphs_keep_one_order() {
    gpui::test_fill_savings(Some(gpui::fill_savings() | gpui::FILL_SOFT));
    let screen = rect(0., 0., 1000., 1000.);
    let mut scene = Scene::default();
    let texture_id = gpui::AtlasTextureId { index: 0, kind: gpui::AtlasTextureKind::Monochrome };
    let letters = |scene: &mut Scene, y: f32| {
        for i in 0..12 {
            let bounds = rect(200. + 30. * i as f32, y, 20., 20.);
            let texels = Bounds { origin: Default::default(), size: size(gpui::DevicePixels(20), gpui::DevicePixels(20)) };
            scene.insert_primitive(gpui::MonochromeSprite {
                order: 0,
                pad: 0,
                tile: gpui::AtlasTile { texture_id, tile_id: gpui::TileId(i), padding: 0, bounds: texels },
                bounds,
                content_mask: ContentMask::new(screen),
                color: SEE_THROUGH,
                transformation: gpui::TransformationMatrix::unit(),
            });
        }
    };
    scene.insert_primitive(quad(screen, OPAQUE, 0.));
    // Each card lies on the last one's letters, and its own lie on it.
    for i in 0..6 {
        let card = rect(80. + 10. * i as f32, 80. + 60. * i as f32, 600., 300.);
        scene.insert_primitive(Shadow {
            order: 0,
            blur_radius: ScaledPixels(20.),
            bounds: card,
            corner_radii: Corners::all(ScaledPixels(16.)),
            content_mask: ContentMask::new(screen),
            color: hsla(0., 0., 0., 0.6),
            element_bounds: card,
            element_corner_radii: Corners::all(ScaledPixels(16.)),
            inset: 0,
            pad: 0,
        });
        scene.insert_primitive(quad(card, SEE_THROUGH, 16.));
        letters(&mut scene, 100. + 60. * i as f32);
    }
    scene.finish_softly(std::sync::Arc::new(Texels::default()));
    let (blurs, glyphs): (Vec<&gpui::MonochromeSprite>, Vec<&gpui::MonochromeSprite>) = scene.monochrome_sprites.iter().partition(|s| s.tile.padding == gpui::EXACT);
    assert_eq!(glyphs.len(), 72);
    assert!(glyphs.windows(2).all(|g| g[0].order < g[1].order || g[0].bounds.origin.x < g[1].bounds.origin.x));
    let mut orders: Vec<_> = blurs.iter().map(|b| b.order).collect();
    orders.dedup();
    assert!(orders.len() > 3 && orders.is_sorted());
    assert!(scene.monochrome_sprites.is_sorted_by_key(|s| s.order));
}
