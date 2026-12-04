use super::*;
use crate::fish_art::{LineView, draw_line_at_age};
use bevy_egui::egui::{Context, Shape};
use guppy_garden::lineage::{Genome, Strain};

fn inspected(sex: Sex, yaw: f32, elevation: f32) -> Mesh {
    inspected_stock(Strain::HalfBlackWhite, sex, yaw, elevation, 0.)
}

fn inspected_stock(stock: Strain, sex: Sex, yaw: f32, elevation: f32, time: f32) -> Mesh {
    let look = Genome::founder(stock, sex).appearance(sex);
    let output = Context::default().run(Default::default(), |ctx| {
        let painter = ctx.layer_painter(egui::LayerId::background());
        crate::fish_art::inspect_line(
            &painter,
            sex,
            look,
            pos2(230., 150.),
            125.,
            BroodAge::ADULT,
            crate::fish_art::InspectionAngle { yaw, elevation },
            time,
        );
    });
    output
        .shapes
        .into_iter()
        .find_map(|s| match s.shape {
            Shape::Mesh(m) => Some((*m).clone()),
            _ => None,
        })
        .unwrap()
}

#[test]
fn wild_double_sword_male_has_a_short_upper_sword_in_inspection_and_swimming() {
    let sex = Sex::Sire;
    let look = Genome::founder(Strain::WildDoubleSword, sex).appearance(sex);
    let inspect = LineView::Inspection(0.);
    let swim = LineView::Brood {
        depth: 0.,
        dense: false,
        effort: 0.3,
        mouth_target: None,
        display: 0.,
    };
    for (view, time) in [(inspect, 0.), (swim, 1.7)] {
        let out = Context::default().run(Default::default(), |ctx| {
            let painter = ctx.layer_painter(egui::LayerId::background());
            let pose = Pose::portrait(pos2(230., 150.), 125., 1., time);
            draw_line_at_age(&painter, sex, look, pose, view, BroodAge::ADULT);
        });
        let mesh = out
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                Shape::Mesh(mesh) => Some(mesh.as_ref()),
                _ => None,
            })
            .unwrap();
        let ray = |q, tip| projected_caudal_ray(mesh, sex, look, BroodAge::ADULT, q, tip);
        let joint = ray(0., false);
        let body = photographed_point(mesh, 0.982, 0.47).unwrap() - joint;
        let down = vec2(-body.y, body.x);
        let offset = |q| {
            let d = ray(q, true) - joint;
            [
                -d.dot(body) / body.length_sq(),
                d.dot(down) / body.length_sq(),
            ]
        };
        let [upper, centre, lower] = [-1., 0., 1.].map(offset);
        assert!(
            (0.27..0.49).contains(&upper[0]) && (-0.48..-0.25).contains(&upper[1]),
            "{upper:?}"
        );
        assert!(
            (0.52..0.76).contains(&lower[0]) && (0.32..0.64).contains(&lower[1]),
            "{lower:?}"
        );
        assert!(centre[0] < upper[0] * 0.70, "{centre:?}");
    }
}

#[test]
fn wild_double_sword_shape_follows_existing_caudal_copies_in_saved_sons() {
    use rand::{SeedableRng, rngs::StdRng};
    let sex = Sex::Sire;
    let strain = Strain::WildDoubleSword;
    let founder = Genome::founder(strain, sex);
    let restored =
        serde_json::from_slice::<Genome>(&serde_json::to_vec(&founder).unwrap()).unwrap();
    let son = Genome::offspring(
        Genome::founder(Strain::GoldenDoubleSword, Sex::Dam),
        restored,
        sex,
        &mut StdRng::seed_from_u64(42),
    );
    let shape = |genome: Genome| Caudal::new(sex, genome.appearance(sex), 1.);
    let dip = |shape: &Caudal| shape.ray(1., 0.).0 - shape.ray(-1., 0.).0;
    let wild = shape(restored);
    let mixed = shape(son);
    assert_eq!(mixed.look.tail_form, TailForm::DoubleSword);
    assert!(son.possible_child(
        Genome::founder(Strain::GoldenDoubleSword, Sex::Dam),
        restored,
        sex
    ));
    assert!(
        dip(&wild) > 0.30 && dip(&mixed) > 0.13 && dip(&mixed) < dip(&wild),
        "{} {}",
        dip(&wild),
        dip(&mixed)
    );
    let mut young = wild;
    young.age = BroodAge::at_week(3);
    assert!(dip(&young) < dip(&mixed), "{}", dip(&young));
    for other in [
        Strain::WildLowerSword,
        Strain::GoldenDoubleSword,
        Strain::BlueScissortail,
    ] {
        let other = shape(Genome::founder(other, sex));
        assert!(caudal::measured_rim(&other, 1.).is_none());
    }
    let dam = Genome::founder(strain, Sex::Dam).appearance(Sex::Dam);
    assert!(caudal::measured_rim(&Caudal::new(Sex::Dam, dam, 1.), 1.).is_none());
}

#[test]
fn lateral_photos_of_three_sires_have_short_upper_and_long_lower_caudal_lobes() {
    use guppy_garden::lineage::ZekeLine;
    let mut matched = true;
    for (stock, expected) in [
        (Strain::HalfBlackBlue, [0.54, 0.39, 0.57]),
        (Strain::Zeke(ZekeLine::MoscowGreen), [0.78, 0.29, 0.75]),
        (Strain::Zeke(ZekeLine::AlbinoBlueTopaz), [0.72, 0.20, 0.81]),
    ] {
        let look = Genome::founder(stock, Sex::Sire).appearance(Sex::Sire);
        for time in [0., 1.7] {
            let mesh = inspected_stock(stock, Sex::Sire, 0., 0., time);
            let ray =
                |q, tip| projected_caudal_ray(&mesh, Sex::Sire, look, BroodAge::ADULT, q, tip);
            let joint = ray(0., false);
            let body = photographed_point(&mesh, 0.982, 0.47).unwrap() - joint;
            let down = vec2(-body.y, body.x);
            let mut observed = [0.0_f32; 3];
            for i in 0..RAYS {
                let delta = ray(2. * i as f32 / (RAYS - 1) as f32 - 1., true) - joint;
                let reach = -delta.dot(body) / body.length_sq();
                let y = delta.dot(down) / body.length_sq();
                for (value, sample) in observed.iter_mut().zip([reach, -y, y]) {
                    *value = value.max(sample);
                }
            }
            eprintln!(
                "{stock:?} {time}: {:?} (nominal {}% / {}°)",
                observed, look.tail_length, look.tail_angle
            );
            matched &= observed
                .iter()
                .zip(expected)
                .all(|(m, ref_value)| (m - ref_value).abs() < 0.075);
        }
    }
    assert!(
        matched,
        "projected rear reach, upper lobe and lower lobe must match each source"
    );
}

#[test]
fn measured_caudal_copies_mix_in_saved_crosses_without_replacing_dorsal_or_selected_tail_form() {
    use guppy_garden::lineage::{CaudalLobe, ZekeLine};
    use rand::{SeedableRng, rngs::StdRng};
    let blue = Genome::founder(Strain::HalfBlackBlue, Sex::Dam);
    let topaz = Genome::founder(Strain::Zeke(ZekeLine::AlbinoBlueTopaz), Sex::Sire);
    let wild = Genome::founder(Strain::Wild, Sex::Sire);
    let saved_son = |sire| {
        let child = Genome::offspring(blue, sire, Sex::Sire, &mut StdRng::seed_from_u64(104));
        serde_json::from_str::<Genome>(&serde_json::to_string(&child).unwrap()).unwrap()
    };
    let both = saved_son(topaz).appearance(Sex::Sire);
    assert!(
        both.fin_folds
            .caudal_lobes
            .contains(&Some(CaudalLobe::HalfBlackBlue))
    );
    assert!(
        both.fin_folds
            .caudal_lobes
            .contains(&Some(CaudalLobe::AlbinoBlueTopaz))
    );
    let single = saved_son(wild);
    let look = single.appearance(Sex::Sire);
    assert_eq!(
        single.appearance(Sex::Dam).fin_folds.caudal_lobes,
        [None; 2]
    );
    let outline = |mut look: Appearance| {
        // Inspect the same expressed fan form in both crosses.
        look.tail_form = TailForm::Fan;
        caudal::measured_rim(&Caudal::new(Sex::Sire, look, 1.), 0.75).unwrap()
    };
    let (blue_rim, dose) = outline(look);
    assert_eq!(dose, 0.5);
    let (topaz_rim, _) = outline(topaz.appearance(Sex::Sire));
    let (mixed, dose) = outline(both);
    assert_eq!(dose, 1.);
    assert!((mixed - 0.5 * (blue_rim + topaz_rim)).length() < 0.00001);
    let spade = Appearance {
        tail_form: TailForm::Spade,
        ..both
    };
    assert!(caudal::measured_rim(&Caudal::new(Sex::Sire, spade, 1.), 0.75).is_none());
}

#[test]
fn the_rays_and_the_two_flanks_follow_the_rounded_end_of_the_peduncle() {
    for sex in [Sex::Dam, Sex::Sire] {
        for yaw in [0., 0.60, std::f32::consts::PI - 0.60, std::f32::consts::PI] {
            let mesh = inspected(sex, yaw, 0.15);
            let root = tail_root(sex);
            let station = root - 0.009;
            let (top, bottom) = motion::body_section(sex, station);
            let body = |q| photographed_point(&mesh, station, egui::lerp(top..=bottom, q)).unwrap();
            let mouth = photographed_point(&mesh, 0.982, 0.47).unwrap();
            let axis = mouth - body(0.5);
            let root_arc =
                (body(0.04).lerp(body(0.96), 0.5) - body(0.5)).dot(axis) / axis.length_sq();
            assert!(root_arc > 0.024, "{sex:?} yaw {yaw}, body {root_arc}");

            let rays = source_rays(sex, false);
            let base = |i: usize| {
                let uv = rays[i].start;
                let uv = pos2((1. + uv.x) / ATLAS_WIDTH, uv.y / ATLAS_HEIGHT);
                mesh.vertices
                    .iter()
                    .find(|v| v.uv.distance(uv) < 0.00001)
                    .unwrap()
                    .pos
            };
            let mid = base(rays.len() / 2);
            let ray_arc =
                (base(0).lerp(base(rays.len() - 1), 0.5) - mid).dot(axis) / axis.length_sq();
            assert!(ray_arc > 0.028, "{sex:?} yaw {yaw}, rays {ray_arc}");
            let overlap = (mid - body(0.5)).dot(axis) / axis.length_sq();
            assert!(
                (-0.013..0.060).contains(&overlap),
                "{sex:?} yaw {yaw}, overlap {overlap}"
            );
        }
    }
}

#[test]
fn each_white_delta_lobe_turns_in_before_it_meets_the_leading_edge() {
    for sex in [Sex::Dam, Sex::Sire] {
        let mesh = inspected(sex, 0., 0.);
        let rays = source_rays(sex, false);
        let edge = |i: usize, root: bool| {
            let uv = if root { rays[i].start } else { rays[i].end };
            let uv = pos2((1. + uv.x) / ATLAS_WIDTH, uv.y / ATLAS_HEIGHT);
            mesh.vertices
                .iter()
                .find(|v| v.uv.distance(uv) < 0.00001)
                .unwrap()
                .pos
        };
        let mid = rays.len() / 2;
        let reach = (edge(mid, false) - edge(mid, true)).length();
        for side in [-1, 1] {
            let ray = |n: isize| edge((mid as isize + side * n) as usize, false);
            let last = ray(mid as isize);
            let shoulder = ray((mid * 4 / 5) as isize);
            let outside = (mid * 4 / 5..=mid)
                .map(|i| (ray(i as isize).y - last.y) * side as f32)
                .fold(0., f32::max);
            let inset = (last.x - shoulder.x) / reach;
            assert!(inset > 0.10, "{sex:?} side {side}, corner inset {inset}");
            assert!(
                outside > reach * 0.025,
                "{sex:?} side {side}, outer lip {outside}"
            );
        }
    }
}

#[test]
fn white_caudal_reach_and_unequal_lobes_match_each_filmed_sex() {
    for (sex, reach_range, upper_range, lower_range) in [
        (Sex::Sire, 0.50..=0.59, 0.43..=0.56, 0.59..=0.72),
        (Sex::Dam, 0.15..=0.21, 0.09..=0.14, 0.20..=0.26),
    ] {
        let look = Genome::founder(Strain::HalfBlackWhite, sex).appearance(sex);
        let mesh = inspected(sex, 0., 0.);
        let ray = |q, tip| projected_caudal_ray(&mesh, sex, look, BroodAge::ADULT, q, tip);
        let joint = ray(0., false);
        let axis = photographed_point(&mesh, 0.982, 0.47).unwrap() - joint;
        let up = vec2(axis.y, -axis.x);
        let (mut length, mut above, mut below) = (0_f32, 0_f32, 0_f32);
        for i in 0..RAYS {
            let q = 2. * i as f32 / (RAYS - 1) as f32 - 1.;
            let offset = ray(q, true) - joint;
            length = length.max(-offset.dot(axis) / axis.length_sq());
            above = above.max(offset.dot(up) / axis.length_sq());
            below = below.max(-offset.dot(up) / axis.length_sq());
        }
        eprintln!(
            "{sex:?} nominal {}%/{}°, rear {length:.3}, up {above:.3}, down {below:.3}",
            look.tail_length, look.tail_angle
        );
        assert!(
            reach_range.contains(&length)
                && upper_range.contains(&above)
                && lower_range.contains(&below)
        );
    }
}
