use super::*;
use crate::fish_art::{BroodAge, line_portrait_at_age, pelvic, underbelly};
use egui::Pos2;

fn frame(sex: Sex, look: Appearance, age: BroodAge, detail: bool) -> FullOutput {
    let rect = Rect::from_min_size(Pos2::ZERO, vec2(300., 122.));
    Context::default().run(Default::default(), |ctx| {
        let p = ctx
            .layer_painter(egui::LayerId::background())
            .with_clip_rect(rect);
        if detail {
            underbelly(&p, sex, look, rect, 0., age);
        } else {
            line_portrait_at_age(&p, sex, look, rect.center(), 75., 0., age);
        }
    })
}

#[test]
fn workshop_juvenile_caudals_show_orange_before_the_rest_of_the_body_colours_up() {
    let fan = |sex, strain, age| {
        let look = Genome::founder(strain, sex).appearance(sex);
        let image = skin(&frame(sex, look, age, false));
        sample_atlas(&image, true, crate::fish_art::tail_root(sex) * 0.39, 0.51)
            .to_srgba_unmultiplied()
    };
    for (stock, sex, week) in [
        (Strain::WorkshopAlbinoRedRose, Sex::Sire, 5),
        (Strain::WorkshopAlbinoRedRose, Sex::Dam, 5),
        (Strain::WorkshopPurpleDragon, Sex::Sire, 8),
    ] {
        let [red, green, blue, alpha] = fan(sex, stock, BroodAge::at_week(week));
        assert!(
            red.saturating_sub(blue) > 85 && green > blue && alpha > 105,
            "{stock:?} {sex:?} at week {week}: {red} {green} {blue} {alpha}"
        );
        let [r, _, b, _] = fan(sex, stock, BroodAge::NEWBORN);
        assert!(r.abs_diff(b) < 35);
    }
}

#[test]
fn the_female_pelvic_pair_is_present_at_every_growth_stage() {
    let sex = Sex::Dam;
    let look = Genome::founder(Strain::MoscowBlue, sex).appearance(sex);
    for week in 0..=12 {
        let out = frame(sex, look, BroodAge::at_week(week), false);
        let uv = pelvic::uv(pelvic::LINE_UV, 0.5, 0.69);
        let tips = meshes(&out)
            .flat_map(|mesh| &mesh.vertices)
            .filter(|vertex| vertex.uv.distance(uv) < 0.0001)
            .count();
        let texture = skin(&out);
        let alpha = texture[(
            (uv.x * texture.width() as f32) as usize,
            (uv.y * texture.height() as f32) as usize,
        )]
            .a();
        assert_eq!(tips, 2, "week {week}");
        assert!(alpha > 28, "week {week}, alpha {alpha}");
    }
}

#[test]
fn brood_growth_changes_body_fins_eye_and_raspberry_spots_on_the_recorded_look() {
    let plain = stock();
    let spotted = Appearance {
        ornaments: MALINKA,
        ..plain
    };
    let a = frame(Sex::Dam, plain, BroodAge::NEWBORN, false);
    let b = frame(Sex::Sire, spotted, BroodAge::NEWBORN, false);
    assert_eq!(
        meshes(&a).next().unwrap().vertices,
        meshes(&b).next().unwrap().vertices
    );
    assert_eq!(skin(&a), skin(&b));
    let newborn = skin(&a);
    let stem = sample_atlas(&newborn, false, 0.215, 0.535).a();
    let proximal = sample_atlas(&newborn, true, 0.17, 0.535).a();
    let membrane = sample_atlas(&newborn, true, 0.05, 0.535).a();
    assert!(stem.abs_diff(proximal) < 28 && membrane < proximal && proximal < 150);
    let stem_ratio = |out: &FullOutput| {
        let m = meshes(out).next().unwrap();
        let depth = |u| {
            let (top, bottom) = crate::fish_art::motion::body_section(Sex::Dam, u);
            on_photo(m, u, egui::lerp(top..=bottom, 0.12)).distance(on_photo(
                m,
                u,
                egui::lerp(top..=bottom, 0.88),
            ))
        };
        depth(0.22) / depth(0.62)
    };
    assert!(stem_ratio(&a) < 0.68 * stem_ratio(&frame(Sex::Dam, plain, BroodAge::ADULT, false)));
    let lengths = [20, 30, 40].map(|body_length_mm| {
        BroodAge::NEWBORN
            .appearance(Appearance {
                body_length_mm,
                ..plain
            })
            .body_length_mm
    });
    assert_eq!(lengths, [6, 7, 8]);
    let pupil_width = |age| {
        let color = skin(&frame(Sex::Dam, plain, age, false));
        (0..100)
            .filter(|x| {
                let u = 0.86 + *x as f32 * 0.001;
                let pixel = sample_atlas(&color, false, u, 0.453);
                pixel.r() < 52 && pixel.g() < 52 && pixel.a() > 140
            })
            .count()
    };
    assert!(pupil_width(BroodAge::NEWBORN) * 3 > pupil_width(BroodAge::ADULT) * 4);

    let mut previous_length = 0.;
    let mut previous_red = 0;
    for week in [0, 4, 6, 9, 12] {
        let age = BroodAge::at_week(week);
        let observed = frame(Sex::Sire, spotted, age, false);
        let image = skin(&observed);
        let control = skin(&frame(Sex::Sire, plain, age, false));
        let mesh = meshes(&observed).next().unwrap();
        let body_width = mesh.calc_bounds().width();
        assert!(body_width > previous_length);
        previous_length = body_width;
        let mut red = 0;
        for y in 0..image.height() * 2 / 3 {
            for x in image.width() * 2 / 3..image.width() {
                red += rgb_gap(image[(x, y)], control[(x, y)]);
            }
        }
        if week <= 4 {
            assert_eq!(red, 0);
        } else {
            assert!(red > previous_red, "week {week}, pigment difference {red}");
        }
        previous_red = red;
    }
    let young = BroodAge::NEWBORN.appearance(spotted);
    let middle = BroodAge::JUVENILE.appearance(spotted);
    assert!(young.tail_length < middle.tail_length && middle.tail_length < spotted.tail_length);
    assert!(
        young.dorsal_height_pct < middle.dorsal_height_pct
            && middle.dorsal_height_pct < spotted.dorsal_height_pct
    );
    assert!(BroodAge::NEWBORN.eye_scale() > BroodAge::JUVENILE.eye_scale());
    assert_eq!(BroodAge::ADULT.appearance(spotted), spotted);
}

fn on_photo(mesh: &Mesh, u: f32, v: f32) -> Pos2 {
    let point = pos2(
        u / super::super::line_skin::ATLAS_WIDTH,
        v / super::super::line_skin::ATLAS_HEIGHT,
    );
    for tri in mesh.triangles() {
        let [a, b, c] = tri.map(|i| mesh.vertices[i as usize]);
        let cross = |a: egui::Vec2, b: egui::Vec2| a.x * b.y - a.y * b.x;
        let area = cross(b.uv - a.uv, c.uv - a.uv);
        if area.abs() < 1e-8 {
            continue;
        }
        let s = cross(b.uv - point, c.uv - point) / area;
        let t = cross(c.uv - point, a.uv - point) / area;
        let q = 1. - s - t;
        if s.min(t).min(q) >= 0. {
            return (a.pos.to_vec2() * s + b.pos.to_vec2() * t + c.pos.to_vec2() * q).to_pos2();
        }
    }
    panic!("missing photo coordinates {u} {v}");
}

#[test]
fn brood_growth_underbelly_magnifies_the_same_photographed_male_and_female_fin() {
    for (sex, depth, root, tip) in [
        (Sex::Sire, 22, (0.642, 0.638), (0.510, 0.645)),
        (Sex::Dam, 32, (0.429, 0.715), (0.360, 0.939)),
        (Sex::Dam, 22, (0.429, 0.715), (0.360, 0.939)),
    ] {
        let look = Appearance { body_depth_pct: depth, ..stock() };
        let side = frame(sex, look, BroodAge::ADULT, false);
        let detail = frame(sex, look, BroodAge::ADULT, true);
        let points = |out: &FullOutput| {
            let mesh = meshes(out).next().unwrap();
            [on_photo(mesh, root.0, root.1), on_photo(mesh, tip.0, tip.1)]
        };
        let [a, b] = points(&side);
        let [start, end] = points(&detail);
        let crop = Rect::from_min_size(Pos2::ZERO, vec2(300., 122.));
        assert!(crop.contains(start) && crop.contains(end));
        assert!(start.distance(end) > 2. * a.distance(b));
        let pixels = rasterized(&detail, [300, 122]);
        assert!(pixels[(end.x as usize, end.y as usize)].a() > 140);
        assert!(sample_atlas(&skin(&detail), false, tip.0, tip.1).a() > 160);
        let marked = if sex == Sex::Sire {
            (0.53, 0.657)
        } else {
            (0.37, 0.958)
        };
        let point = on_photo(meshes(&detail).next().unwrap(), marked.0, marked.1) + vec2(0., 4.);
        let marker_strokes = detail
            .shapes
            .iter()
            .filter(|s| {
                matches!(&s.shape,
            Shape::LineSegment { points, .. } if points[1].distance(point) < 0.05)
            })
            .count();
        assert_eq!(marker_strokes, 6);
        let extent = end - start;
        if sex == Sex::Sire {
            assert!(extent.x < -40. && extent.y.abs() < -extent.x * 0.30);
        } else {
            // Compare at the female source photo's depth. The underbelly
            // view scales the fin vertically with the edited body depth.
            let source_height = extent.y * 31.7 / f32::from(depth);
            assert!(extent.x < -20. && source_height > -extent.x * 0.60,
                "female anal ray {start:?} to {end:?}, depth {depth}%");
        }
    }
}
