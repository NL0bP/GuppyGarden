use super::*;
use bevy_egui::egui::{Context, Shape};
use guppy_garden::lineage::{Genome, Strain};

fn depths(look: Appearance, sex: Sex) -> (f32, f32) {
    let output = Context::default().run(Default::default(), |ctx| {
        let painter = ctx.layer_painter(egui::LayerId::background());
        crate::fish_art::inspect_line(
            &painter,
            sex,
            look,
            pos2(230., 150.),
            125.,
            BroodAge::ADULT,
            Default::default(),
            0.,
        );
    });
    let mesh = output
        .shapes
        .iter()
        .find_map(|s| match &s.shape {
            Shape::Mesh(m) => Some(m.as_ref()),
            _ => None,
        })
        .unwrap();
    let axis = photographed_point(mesh, 0.993, if sex == Sex::Sire { 0.470 } else { 0.453 })
        .unwrap()
        - projected_caudal_ray(mesh, sex, look, BroodAge::ADULT, 0., false);
    let down = vec2(-axis.y, axis.x) / axis.length_sq();
    let depth = |u| {
        let (top, bottom) = motion::body_section(sex, u);
        let point = |v| photographed_point(mesh, u, v).unwrap();
        (point(bottom) - point(top)).dot(down)
    };
    (depth(0.94), depth(0.80))
}

#[test]
fn white_male_shoulder_is_deeper_behind_the_head_but_not_across_the_eye() {
    let sire = Genome::founder(Strain::HalfBlackWhite, Sex::Sire);
    let mut saved = serde_json::to_value(sire).unwrap();
    let mut sections = Vec::new();
    for copies in (0..=2).rev() {
        let fish: Genome = serde_json::from_value(saved.clone()).unwrap();
        sections.push((
            depths(fish.appearance(Sex::Sire), Sex::Sire),
            depths(fish.appearance(Sex::Dam), Sex::Dam),
        ));
        if copies > 0 {
            saved["selection"]["body"][copies - 1] = serde_json::Value::Null;
        }
    }
    let [full, half, plain] = sections[..] else {
        unreachable!()
    };
    assert!(
        (0.26..0.32).contains(&full.0.1),
        "male eye and shoulder {:?}",
        full.0
    );
    assert!(full.0.1 > half.0.1 + 0.018 && half.0.1 > plain.0.1 + 0.018);
    assert!((full.0.0 - plain.0.0).abs() < 0.008);
    assert_eq!(full.1, plain.1);
}
