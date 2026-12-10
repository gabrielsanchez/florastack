#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
// Test scenes and small sizes: f32 and usize hold them as exactly as the checks need.
#![allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
//! Mirroring, turning, straightening and cropping: pixels are copied exactly without an angle, a mask stays on what it
//! selects, previews show what files hold, and maps and points go where the image goes.

use florastack_core::testutil::scene;
use florastack_core::{ColorSpace, Image, Orientation, Rect};
use florastack_edit::{Adjustments, Component, CropHandle, Geometry, Global, Local, Mask, Mirror, Op, Renderer, Request, Shape, Size, Window};
use proptest::prelude::*;

const W: usize = 192;
const H: usize = 128;

fn image() -> Image<f32> {
    scene::textured(W, H, 7).unwrap().0
}

fn with(geometry: Geometry) -> Adjustments {
    Adjustments { geometry, ..Adjustments::default() }
}

fn render(r: &Renderer, a: &Adjustments) -> Image<f32> {
    r.render(a, &Request::FULL).unwrap()
}

fn mean_difference(a: &Image<f32>, b: &Image<f32>) -> f32 {
    assert!(a.same_shape(b), "{}x{} and {}x{}", a.width(), a.height(), b.width(), b.height());
    a.as_raw().iter().zip(b.as_raw()).map(|(x, y)| (x - y).abs()).sum::<f32>() / a.as_raw().len() as f32
}

#[test]
fn turns_and_mirrors_copy_pixels_and_undo_themselves() {
    let image = image();
    let r = Renderer::new(&image).unwrap();
    let start = Geometry::default();
    let quarter = render(&r, &with(start.turn(1)));
    assert_eq!((quarter.width(), quarter.height()), (H, W));
    assert_eq!(quarter, image.oriented(Orientation::Rotate90).unwrap());
    assert_eq!(render(&r, &with(start.turn(-1))), image.oriented(Orientation::Rotate270).unwrap());
    assert_eq!(render(&r, &with(start.flip(Mirror::Horizontal))), image.oriented(Orientation::FlipHorizontal).unwrap());
    assert_eq!(render(&r, &with(start.flip(Mirror::Vertical))), image.oriented(Orientation::FlipVertical).unwrap());
    // Mirrored as it is seen, whatever it was turned by before.
    for turns in 0..4 {
        let turned = start.turn(turns);
        let seen = render(&r, &with(turned));
        assert_eq!(render(&r, &with(turned.flip(Mirror::Horizontal))), seen.oriented(Orientation::FlipHorizontal).unwrap(), "{turns}");
        assert_eq!(render(&r, &with(turned.flip(Mirror::Vertical))), seen.oriented(Orientation::FlipVertical).unwrap(), "{turns}");
    }
    let tilted = Geometry { angle: 3.0, crop: Some([0.25, 0.25, 0.75, 0.5]), ..start };
    for g in [start, tilted] {
        assert_eq!(g.turn(1).turn(1).turn(1).turn(1), g);
        assert_eq!(g.turn(5), g.turn(1));
        for mirror in [Mirror::Horizontal, Mirror::Vertical] {
            assert_eq!(g.flip(mirror).flip(mirror), g);
        }
        assert_eq!(g.flip(Mirror::Horizontal).flip(Mirror::Vertical), g.turn(2));
    }
    assert!(start.turn(4).is_neutral());
}

#[test]
fn a_crop_is_the_same_part_of_the_whole_render() {
    let r = Renderer::new(&image()).unwrap();
    let crop = Geometry { crop: Some([0.25, 0.125, 0.75, 0.625]), ..Geometry::default() };
    let rect = Rect::new(48, 16, 96, 64);
    assert_eq!(render(&r, &with(crop)), image().crop(rect).unwrap());
    // Adjustments that read the whole image don't change with the crop.
    let global = Global { dehaze: 40.0, clarity: 30.0, exposure: 0.3, ..Global::default() };
    let whole = render(&r, &Adjustments { global, ..Adjustments::default() });
    assert_eq!(render(&r, &Adjustments { global, geometry: crop, ..Adjustments::default() }), whole.crop(rect).unwrap());
    // The crop stays on what it frames when the image is turned or mirrored.
    let framed = image().crop(rect).unwrap();
    assert_eq!(render(&r, &with(crop.turn(1))), framed.oriented(Orientation::Rotate90).unwrap());
    assert_eq!(render(&r, &with(crop.turn(1).flip(Mirror::Vertical))), {
        framed.oriented(Orientation::Rotate90).unwrap().oriented(Orientation::FlipVertical).unwrap()
    });
}

#[test]
fn an_angle_turns_about_the_center_without_empty_corners() {
    // A bright band level in the image is tilted, clockwise on screen, by a positive angle: lower on the right.
    let band = Image::from_fn(200, 100, 3, ColorSpace::LINEAR, |_, y, _| if (48..52).contains(&y) { 1.0 } else { 0.25 }).unwrap();
    let r = Renderer::new(&band).unwrap();
    let out = render(&r, &with(Geometry { angle: 10.0, ..Geometry::default() }));
    let brightest = |x: usize| (0..out.height()).max_by(|a, b| out.pixel(x, *a).unwrap()[0].total_cmp(&out.pixel(x, *b).unwrap()[0])).unwrap();
    let (left, right) = (brightest(0) as f64, brightest(out.width() - 1) as f64);
    let angle = ((right - left) / (out.width() - 1) as f64).atan().to_degrees();
    assert!((angle - 10.0).abs() < 1.0, "{angle}");
    // The largest part in the image's proportions, with no empty corner and nothing beyond the image's range.
    assert!((out.width() as f64 / out.height() as f64 - 2.0).abs() < 0.05, "{}x{}", out.width(), out.height());
    assert!(out.as_raw().iter().all(|v| (0.25..=1.0).contains(v)));
    // The view a crop is chosen on holds the whole image, its corners empty.
    let uncropped = r.render(&with(Geometry { angle: 10.0, ..Geometry::default() }), &Request { uncropped: true, ..Request::FULL }).unwrap();
    assert!(uncropped.width() > 200 && uncropped.height() > 100);
    assert_eq!(uncropped.pixel(0, 0).unwrap(), [0.0; 3]);
    let middle = uncropped.pixel(uncropped.width() / 2, uncropped.height() / 2).unwrap()[0];
    assert!((middle - 1.0).abs() < 0.01, "{middle}");
    // Straightening back gives the image back exactly.
    assert_eq!(render(&r, &with(Geometry::default().straightened(10.0, 200, 100).straightened(0.0, 200, 100))), band);
}

/// The center of the pixels that `a` brightens on `r`, in pixels.
fn brightened(r: &Renderer, a: &Adjustments) -> (f64, f64) {
    let plain = render(r, &Adjustments { masks: Vec::new(), ..a.clone() });
    let out = render(r, a);
    let (mut x, mut y, mut n) = (0.0, 0.0, 0.0);
    for (j, (p, q)) in plain.rows().zip(out.rows()).enumerate() {
        for (i, (p, q)) in p.as_chunks::<3>().0.iter().zip(q.as_chunks::<3>().0).enumerate() {
            if q[1] > p[1] * 1.5 {
                (x, y, n) = (x + i as f64, y + j as f64, n + 1.0);
            }
        }
    }
    assert!(n > 0.0);
    (x / n, y / n)
}

#[test]
fn a_mask_stays_on_what_it_selects() {
    let gray = Image::from_fn(W, H, 3, ColorSpace::LINEAR, |_, _, _| 0.2).unwrap();
    let r = Renderer::new(&gray).unwrap();
    let center = [0.3, 0.4];
    let shape = Shape::Radial { center, radius_x: 0.06, radius_y: 0.06, angle: 0.0, feather: 0.0 };
    let mask = Mask {
        id: 1,
        components: vec![Component { op: Op::Add, invert: false, shape }],
        adjust: Local { exposure: 1.0, ..Local::default() },
        ..Mask::default()
    };
    let crop = Geometry { crop: Some([0.1, 0.1, 0.8, 0.9]), ..Geometry::default() };
    let mut all = vec![crop, crop.straightened(8.0, W, H)];
    for turns in 1..4 {
        all.extend([crop.turn(turns), crop.turn(turns).flip(Mirror::Horizontal), crop.flip(Mirror::Vertical).turn(turns).straightened(-5.0, W, H)]);
    }
    for geometry in all {
        let a = Adjustments { masks: vec![mask.clone()], geometry, ..Adjustments::default() };
        let layout = geometry.layout(W, H);
        let [u, v] = layout.to_output(center);
        let expected = (u * layout.width() as f64 - 0.5, v * layout.height() as f64 - 0.5);
        let found = brightened(&r, &a);
        assert!((found.0 - expected.0).hypot(found.1 - expected.1) < 0.75, "{geometry:?}: {found:?}, not {expected:?}");
        let [x, y] = layout.to_source([u, v]);
        assert!((x - center[0]).hypot(y - center[1]) < 1e-9);
    }
}

#[test]
fn previews_show_what_the_file_holds() {
    let r = Renderer::new(&image()).unwrap();
    let global = Global { exposure: 0.4, contrast: 20.0, ..Global::default() };
    let crop = Geometry { crop: Some([0.3, 0.2, 0.8, 0.7]), ..Geometry::default() };
    for geometry in
        [crop, crop.turn(1), crop.turn(3).flip(Mirror::Vertical), crop.straightened(7.0, W, H), Geometry::default().straightened(-12.0, W, H)]
    {
        let a = Adjustments { global, geometry, ..Adjustments::default() };
        let file = render(&r, &a);
        // At the file's size, from the part of the image the crop shows alone: the same pixels.
        let size = Size::Fit { width: 1000, height: 1000 };
        let preview = Request { size, ..Request::FULL };
        assert_eq!(r.render_size(&a, &preview), (file.width(), file.height()));
        let shown = r.render(&a, &preview).unwrap();
        let d = mean_difference(&shown, &file);
        assert!(d < 1e-4, "{geometry:?}: {d}");
        // A zoomed view's window of it.
        let window = Window { x: 10, y: 5, width: 30, height: 20 };
        let part = r.render(&a, &Request { window: Some(window), ..preview }).unwrap();
        let d = mean_difference(&part, &file.crop(Rect::new(10, 5, 30, 20)).unwrap());
        assert!(d < 1e-4, "{geometry:?}: {d}");
        // Reduced: the same picture, as the file reduced by averaging shows it, within half a pixel's shift.
        let half = Request { size: Size::Fit { width: file.width() / 2, height: file.height() / 2 }, ..Request::FULL };
        let small = r.render(&a, &half).unwrap();
        assert_eq!((small.width(), small.height()), r.render_size(&a, &half));
        let averaged = Image::from_fn(small.width(), small.height(), 3, ColorSpace::LINEAR, |x, y, c| {
            let at = |dx: usize, dy: usize| file.pixel((2 * x + dx).min(file.width() - 1), (2 * y + dy).min(file.height() - 1)).unwrap()[c];
            (at(0, 0) + at(1, 0) + at(0, 1) + at(1, 1)) / 4.0
        })
        .unwrap();
        let d = mean_difference(&small, &averaged);
        assert!(d < 0.05, "{geometry:?}: {d}");
    }
}

#[test]
fn coverage_goes_with_the_color_and_keeps_its_edges() {
    // The left third isn't covered: no color there.
    let image = Image::from_fn(90, 60, 4, ColorSpace::LINEAR, |x, _, c| match (x < 30, c) {
        (true, _) => 0.0,
        (false, 3) => 1.0,
        (false, _) => 0.5,
    })
    .unwrap();
    let r = Renderer::new(&image).unwrap();
    let out = render(&r, &with(Geometry { angle: 5.0, ..Geometry::default() }));
    assert_eq!(out.channels(), 4);
    for p in out.as_raw().as_chunks::<4>().0 {
        // The color doesn't darken towards the uncovered part, whatever the coverage.
        assert!((0.0..=1.0).contains(&p[3]));
        assert!(p[3] < 0.01 || (p[0] - 0.5).abs() < 1e-3, "{p:?}");
    }
    assert!(out.as_raw().as_chunks::<4>().0.iter().any(|p| p[3] == 0.0));
    let turned = render(&r, &with(Geometry::default().turn(1)));
    assert_eq!(turned, image.oriented(Orientation::Rotate90).unwrap());
}

#[test]
fn maps_take_the_nearest_value() {
    // Two depths: no pixel of the straightened map is between them.
    let map = Image::from_fn(W, H, 1, ColorSpace::LINEAR, |x, _, _| if x < W / 2 { 1000u16 } else { 60000 }).unwrap();
    let geometry = Geometry { angle: 9.0, ..Geometry::default() }.turn(1);
    let layout = geometry.layout(W, H);
    let out = layout.map(&map).unwrap();
    assert_eq!((out.width(), out.height()), (layout.width(), layout.height()));
    assert!(out.as_raw().iter().all(|v| *v == 1000 || *v == 60000));
    let image = render(&Renderer::new(&image()).unwrap(), &with(geometry));
    assert_eq!((image.width(), image.height()), (out.width(), out.height()));
    // Another image's map is refused.
    assert!(layout.map(&Image::<u16>::new(W, H + 1, 1, ColorSpace::LINEAR).unwrap()).is_err());
}

#[test]
fn crops_are_kept_inside_and_dragged_by_their_handles() {
    let g = Geometry::default();
    // Dragging the left edge a quarter in, then past the image's right edge, which the frame's own edge stops.
    let dragged = g.dragged(CropHandle::Left, ([0.0, 0.5], [0.25, 0.5]), None, (W, H));
    assert_eq!(dragged.crop, Some([0.25, 0.0, 1.0, 1.0]));
    let [left, _, right, _] = g.dragged(CropHandle::Left, ([0.0, 0.5], [9.0, 0.5]), None, (W, H)).crop.unwrap();
    assert!(left < right);
    // A frame moved past the edge stops there, at its size.
    let moved = dragged.dragged(CropHandle::Move, ([0.5, 0.5], [0.1, 0.5]), None, (W, H));
    assert!(moved.crop.unwrap().iter().zip([0.0, 0.0, 0.75, 1.0]).all(|(a, b)| (a - b).abs() < 1e-9), "{moved:?}");
    // A ratio holds while a corner is dragged, and is the largest that fits when chosen.
    let square = g.with_aspect(1.0, W, H);
    assert_eq!((square.layout(W, H).width(), square.layout(W, H).height()), (H, H));
    let smaller = square.dragged(CropHandle::BottomRight, ([1.0, 1.0], [0.7, 0.9]), Some(1.0), (W, H));
    let layout = smaller.layout(W, H);
    assert!(layout.width() < H && layout.width().abs_diff(layout.height()) <= 1, "{}x{}", layout.width(), layout.height());
    // Turned a quarter, a 3:2 crop is 2:3.
    let turned = g.turn(1).with_aspect(1.5, W, H).layout(W, H);
    assert_eq!((turned.width(), turned.height()), (H, 85));
    // A crop that reaches past the image is brought inside it, and straightening shrinks one that no longer fits.
    let past = g.cropped(Some([0.8, 0.8, 1.6, 1.4]), W, H);
    let [left, top, right, bottom] = past.crop.unwrap();
    assert!(left >= 0.0 && top >= 0.0 && right <= 1.0 && bottom <= 1.0, "{past:?}");
    let before = dragged.layout(W, H);
    let after = dragged.straightened(15.0, W, H).layout(W, H);
    assert!(after.width() < before.width() && after.height() < before.height());
}

#[test]
fn a_crop_that_frames_nothing_is_told_from_one_that_reaches_past_the_image() {
    let meets = |crop: [f64; 4], angle: f64| Geometry { crop: Some(crop), angle, ..Geometry::default() }.crop_meets_image(W, H);
    assert!(Geometry::default().crop_meets_image(W, H));
    for crop in [[0.0, 0.0, 1.0, 1.0], [0.9, 0.9, 5.0, 5.0], [-2.0, -2.0, 3.0, 3.0], [-1.0, 0.4, 0.1, 0.6]] {
        assert!(meets(crop, 0.0), "{crop:?}");
    }
    for crop in [[2.0, 2.0, 3.0, 3.0], [-1.0, 0.0, -0.5, 1.0], [0.0, -3.0, 1.0, -2.0], [1.0, 0.0, 2.0, 1.0]] {
        assert!(!meets(crop, 0.0), "{crop:?}");
    }
    // Straightened, the image reaches past its own sides: a little above the top, not two heights.
    assert!(!meets([0.4, -0.3, 0.6, -0.1], 0.0) && meets([0.4, -0.3, 0.6, -0.1], 30.0));
    assert!(!meets([0.4, -3.0, 0.6, -2.0], 30.0));
    // Fractions are the turned image's: upright, the same height is a smaller part of it.
    let upright = Geometry { turns: 1, angle: 30.0, crop: Some([0.4, -0.3, 0.6, -0.1]), ..Geometry::default() };
    assert!(!upright.crop_meets_image(W, H));
}

#[test]
fn hostile_settings_are_refused() {
    let bad = [
        Geometry { turns: 4, ..Geometry::default() },
        Geometry { angle: 46.0, ..Geometry::default() },
        Geometry { angle: f64::NAN, ..Geometry::default() },
        Geometry { crop: Some([0.5, 0.0, 0.5, 1.0]), ..Geometry::default() },
        Geometry { crop: Some([0.6, 0.0, 0.5, 1.0]), ..Geometry::default() },
        Geometry { crop: Some([0.0, 0.0, f64::INFINITY, 1.0]), ..Geometry::default() },
        Geometry { crop: Some([-1e9, 0.0, 1.0, 1.0]), ..Geometry::default() },
    ];
    for geometry in bad {
        assert!(geometry.validate().is_err(), "{geometry:?}");
        assert!(with(geometry).validate().is_err());
    }
    let json = serde_json::json!({ "geometry": { "mirror": true, "flip": 1 } });
    assert!(serde_json::from_value::<Adjustments>(json).is_err());
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(400))]

    /// Any geometry the checks accept gives a result no larger than the image's diagonal allows, made from pixels of
    /// the image, for images of any shape, whole and reduced; and whatever is done to it is accepted again.
    #[test]
    fn accepted_geometry_never_fails(
        mirror: bool, turns in 0u8..4, angle in prop_oneof![Just(0.0), -45.0f64..=45.0],
        crop in proptest::option::of((-99.0f64..99.0, -99.0f64..99.0, 1e-6f64..10.0, 1e-6f64..10.0)),
        w in 1usize..70, h in 1usize..70, fit in (1usize..40, 1usize..40),
        to in (-3.0f64..3.0, -3.0f64..3.0), handle in 0usize..9,
    ) {
        let crop = crop.map(|(x, y, w, h)| [x, y, x + w, y + h]);
        let g = Geometry { mirror, turns, angle, crop };
        prop_assume!(g.validate().is_ok());
        let image = Image::from_fn(w, h, 3, ColorSpace::LINEAR, |x, y, _| ((x * 7 + y * 3) % 11) as f32 / 11.0).unwrap();
        let r = Renderer::new(&image).unwrap();
        for uncropped in [false, true] {
            let layout = if uncropped { g.layout_uncropped(w, h) } else { g.layout(w, h) };
            prop_assert!(layout.width() >= 1 && layout.height() >= 1 && layout.width().max(layout.height()) <= w + h + 1);
            for size in [Size::Full, Size::Fit { width: fit.0, height: fit.1 }] {
                let request = Request { size, uncropped, ..Request::FULL };
                let out = r.render(&with(g), &request).unwrap();
                prop_assert_eq!((out.width(), out.height()), r.render_size(&with(g), &request));
                prop_assert!(out.as_raw().iter().all(|v| (0.0..=1.0).contains(v)));
            }
        }
        let handle = CropHandle::GRIPS.get(handle).map_or(CropHandle::Move, |g| g.0);
        for next in [
            g.turn(3), g.flip(Mirror::Vertical), g.straightened(-angle / 2.0, w, h), g.with_aspect(to.0, w, h), g.cropped(crop, w, h),
            g.dragged(handle, ([0.5, 0.5], [to.0, to.1]), None, (w, h)),
            g.dragged(handle, ([0.5, 0.5], [to.0, to.1]), Some(1.5), (w, h)),
        ] {
            prop_assert!(next.validate().is_ok(), "{:?} from {:?} on {}x{}", next, g, w, h);
            prop_assert!(next.layout(w, h).width() >= 1);
        }
    }
}
