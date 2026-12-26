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
fn a_cover_counts_only_its_whole_pixels() {
    let cover = rect(10.5, 10.5, 300., 300.);
    let scene = finished(|s| {
        s.insert_primitive(quad(cover, OPAQUE, 0.));
        s.insert_primitive(quad(cover, OPAQUE, 0.));
        s.insert_primitive(quad(rect(11., 11., 299., 299.), OPAQUE, 0.));
        s.insert_primitive(quad(cover, OPAQUE, 0.));
    });
    // The first two keep only the half pixels round the cover's whole ones; the third lies inside.
    let whole = rect(11., 11., 299., 299.);
    let below: Vec<_> = scene.quads[..scene.quads.len() - 1].iter().map(|q| q.bounds).collect();
    assert_eq!(below.len(), 8);
    assert!(below.iter().all(|b| !b.intersects(&whole)), "{below:?}");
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
    assert_eq!(scene.quads.len(), 3);
    // Cut at the cover's first whole row, where its own coverage is total.
    assert_eq!(scene.quads[0].bounds, rect(0., 0., 300., 49.));
    // A see-through fill's hidden part shows nothing either.
    assert_eq!(scene.quads[1].bounds, rect(0., 0., 720., 49.));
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
        assert!(left.iter().any(|l| l.bounds == q.bounds && l.corner_radii == q.corner_radii && l.border_widths == q.border_widths));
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
    let bands: Vec<_> = scene.quads.iter().map(|q| q.bounds).collect();
    // The backdrop keeps the strip right of the rail, above the band and below the rail.
    assert!(bands.iter().all(|b| !(b.origin.x.0 < 136. && b.origin.y.0 >= 128. && b.origin.y.0 + b.size.height.0 <= 1300.) || *b == rail));
    assert!(bands.contains(&rail));
}

/// A see-through quad, which nothing culls.
fn glass(bounds: Bounds<ScaledPixels>) -> Quad {
    quad(bounds, hsla(0., 0., 0.2, 0.5), 0.)
}

/// Every primitive draws right after the topmost one under it, however many there are.
#[test]
fn draw_order_is_one_above_what_it_covers() {
    use rand::{Rng, SeedableRng};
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
    for scene in [of(0.99, true), of(1., false)] {
        assert_eq!(scene.polychrome_sprites.len(), 1);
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
    let reach = 460. * 460.;
    let drawn = |s: Shadow, cover: bool| {
        let scene = finished(|scene| {
            scene.insert_primitive(s);
            if cover {
                scene.insert_primitive(quad(card, OPAQUE, 16.));
            }
        });
        scene.shadows.iter().map(|s| shown(&s.bounds.dilate(ScaledPixels(30.)), &s.content_mask)).sum::<f32>()
    };
    let round = reach - 388. * 388.;
    assert_eq!(drawn(shadow(2, 0), false), round);
    assert_eq!(drawn(shadow(0, 0), true), round, "nor under a cover");
    assert_eq!(drawn(shadow(0, 0), false), reach);
    assert_eq!(drawn(shadow(2, 1), false), reach, "a live glow is restyled in place");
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
    assert_eq!(of(outline), 400. * 400. - 382. * 382.);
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
