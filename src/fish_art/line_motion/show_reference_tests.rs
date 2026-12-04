use super::*;
use crate::fish_art::{
    InspectionAngle, inspect_line, inspection_measurements,
    line_tests::{audit::body_landmarks, rasterized},
};
use bevy_egui::egui::{Context, FullOutput, Shape};
use guppy_garden::{
    breeding_room::Origin,
    lineage::{Genome, Strain},
};

fn inspection(look: Appearance, yaw: f32, time: f32) -> FullOutput {
    Context::default().run(Default::default(), |ctx| {
        inspect_line(
            &ctx.layer_painter(egui::LayerId::background()),
            Sex::Sire,
            look,
            pos2(230., 140.),
            122.,
            BroodAge::ADULT,
            InspectionAngle { yaw, elevation: 0. },
            time,
        );
    })
}

#[test]
fn show_fan_has_a_rounded_sector_with_the_actual_standard_reach_and_opening() {
    let sex = Sex::Sire;
    let age = BroodAge::ADULT;
    let look = Origin::Form(TailForm::Fan).appearance(sex);
    let output = inspection(look, 0., 0.);
    let mesh = output
        .shapes
        .iter()
        .find_map(|s| match &s.shape {
            Shape::Mesh(mesh) => Some(mesh.as_ref()),
            _ => None,
        })
        .unwrap();
    let [mouth, joint] = body_landmarks(&output, sex, look, age).map(|[x, y]| pos2(x, y));
    let body_axis = mouth - joint;
    let ray = |q| projected_caudal_ray(mesh, sex, look, age, q, true) - joint;
    let reach = |q| -ray(q).dot(body_axis) / body_axis.length_sq();
    assert!(
        (0.79..=0.81).contains(&reach(0.)),
        "central reach {}",
        reach(0.)
    );
    let [upper, lower] = [-1., 1.].map(ray);
    let opening = (upper.dot(lower) / (upper.length() * lower.length()))
        .clamp(-1., 1.)
        .acos()
        .to_degrees();
    assert!((89. ..=91.).contains(&opening), "opening {opening}");
    assert!(
        (0.44..0.69).contains(&reach(-1.)),
        "rounded upper corner {}",
        reach(-1.)
    );
    assert!(reach(0.5) > reach(1.) + 0.08 && reach(-0.5) > reach(-1.) + 0.08);
}

#[test]
fn exhibition_measurements_follow_the_extended_tail_length_and_dorsal_tip() {
    let cases = [
        (TailForm::Round, 50, 56, 0),
        (TailForm::Needle, 100, 89, 33),
        (TailForm::Spade, 50, 73, 17),
        (TailForm::Spear, 80, 83, 27),
        (TailForm::LowerSword, 100, 89, 33),
        (TailForm::UpperSword, 100, 89, 33),
        (TailForm::DoubleSword, 100, 89, 33),
        (TailForm::Lyre, 80, 83, 27),
        (TailForm::Flag, 70, 79, 23),
        (TailForm::Skirt, 80, 83, 27),
        (TailForm::AcuteFan, 100, 89, 33),
        (TailForm::Triangle, 80, 83, 27),
        (TailForm::Fan, 80, 83, 27),
    ];
    for (form, length, dorsal, tip) in cases {
        for sex in [Sex::Sire, Sex::Dam] {
            let look = Origin::Form(form).appearance(sex);
            let observed = inspection_measurements(sex, look, BroodAge::ADULT);
            assert_eq!(observed.look.tail_length, length, "{form:?} {sex:?} caudal");
            assert_eq!(
                observed.look.dorsal_length_pct, dorsal,
                "{form:?} {sex:?} dorsal"
            );
            assert_eq!(observed.dorsal_tip_pct, tip, "{form:?} {sex:?} dorsal tip");
            assert!(
                observed
                    .look
                    .dorsal_height_pct
                    .abs_diff(look.dorsal_height_pct)
                    <= 1,
                "{form:?} {sex:?} dorsal height {}",
                observed.look.dorsal_height_pct
            );
        }
    }
    for (form, expected) in [
        (TailForm::Fan, 90),
        (TailForm::Triangle, 70),
        (TailForm::AcuteFan, 45),
    ] {
        let look = Origin::Form(form).appearance(Sex::Sire);
        assert_eq!(
            inspection_measurements(Sex::Sire, look, BroodAge::ADULT)
                .look
                .tail_angle,
            expected,
            "{form:?}"
        );
    }
}

#[test]
fn photographed_adult_and_young_fins_report_their_rendered_proportions() {
    let sex = Sex::Sire;
    let look = Genome::founder(Strain::HalfBlackBlue, sex).appearance(sex);
    let adult = inspection_measurements(sex, look, BroodAge::ADULT);
    let young = inspection_measurements(sex, look, BroodAge::at_week(5));
    assert!(
        (52..=57).contains(&adult.look.tail_length),
        "adult tail {}",
        adult.look.tail_length
    );
    assert!(
        adult.look.tail_length < look.tail_length,
        "photographic rim retains the measured length"
    );
    assert!(young.look.body_length_mm < adult.look.body_length_mm);
    assert!(young.look.tail_length < adult.look.tail_length);
    assert!(young.look.dorsal_height_pct < adult.look.dorsal_height_pct);

    // The historical YellowPearl photo stops well ahead of the tail joint.
    let pearl = Genome::founder(Strain::YellowPearl, sex).appearance(sex);
    let photographed = inspection_measurements(sex, pearl, BroodAge::ADULT);
    assert!(
        (-36..=-15).contains(&photographed.dorsal_tip_pct),
        "photographed dorsal tip {}",
        photographed.dorsal_tip_pct
    );
    assert!(photographed.look.dorsal_length_pct > 16);
}

#[test]
fn painted_yellow_pearl_dorsal_reaches_the_first_third_of_the_tail_on_both_sides() {
    let look = Origin::Stock(Strain::YellowPearl).appearance(Sex::Sire);
    for (yaw, time) in [(0., 0.), (std::f32::consts::PI, 1.7)] {
        let mut output = inspection(look, yaw, time);
        let [mouth, joint] =
            body_landmarks(&output, Sex::Sire, look, BroodAge::ADULT).map(|[x, y]| pos2(x, y));
        let aft = joint - mouth;
        for item in &mut output.shapes {
            if let Shape::Mesh(mesh) = &mut item.shape {
                let mesh = std::sync::Arc::make_mut(mesh);
                mesh.indices = mesh
                    .triangles()
                    .filter(|tri| {
                        tri.iter().all(|i| {
                            let uv = mesh.vertices[*i as usize].uv;
                            uv.x < 0.67 / ATLAS_WIDTH && uv.y >= 1. / ATLAS_HEIGHT
                        })
                    })
                    .flatten()
                    .collect();
            }
        }
        let layer = rasterized(&output, [460, 280]);
        let (mut front, mut back) = (f32::INFINITY, f32::NEG_INFINITY);
        for (i, pixel) in layer.pixels.iter().enumerate() {
            if pixel.a() >= 90 {
                let p = pos2((i % 460) as f32 + 0.5, (i / 460) as f32 + 0.5);
                let along = (p - joint).dot(aft) / aft.length_sq();
                front = front.min(along);
                back = back.max(along);
            }
        }
        assert!(
            (-0.57..=-0.49).contains(&front),
            "{yaw}: front edge {front}"
        );
        assert!((0.23..=0.29).contains(&back), "{yaw}: free tip {back}");
    }
}
