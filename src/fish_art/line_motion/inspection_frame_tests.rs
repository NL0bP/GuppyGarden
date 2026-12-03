use super::*;
use crate::fish_art::{InspectionAngle, inspect_line};
use bevy_egui::egui::{Context, Rect, Shape};
use guppy_garden::lineage::{Genome, Strain};

fn bounds(strain: Strain, sex: Sex, age: BroodAge, yaw: f32, elevation: f32, phase: f32) -> Rect {
    let look = Genome::founder(strain, sex).appearance(sex);
    let rect = Rect::from_min_size(Pos2::ZERO, vec2(1354., 340.));
    let out = Context::default().run(Default::default(), |ctx| {
        let p = ctx
            .layer_painter(egui::LayerId::background())
            .with_clip_rect(rect);
        inspect_line(
            &p,
            sex,
            look,
            rect.center(),
            306.,
            age,
            InspectionAngle { yaw, elevation },
            phase,
        );
    });
    out.shapes
        .iter()
        .find_map(|s| match &s.shape {
            Shape::Mesh(m) => Some(m.calc_bounds()),
            _ => None,
        })
        .unwrap()
}

#[test]
fn inspection_preserves_clear_water_below_the_full_lower_caudal_lobe() {
    for (yaw, elevation) in [(0., 0.), (0.60, -0.36), (2.6, 0.40), (1.10, -0.75)] {
        for phase in [0., 1.8] {
            let b = bounds(
                Strain::HalfBlackWhite,
                Sex::Sire,
                BroodAge::ADULT,
                yaw,
                elevation,
                phase,
            );
            assert!(
                b.bottom() <= 334. && b.top() >= 6.,
                "yaw {yaw}, elevation {elevation}, time {phase}, top {}, bottom {}",
                b.top(),
                b.bottom()
            );
            eprintln!(
                "yaw={yaw:.2}, elevation={elevation:.2}, time={phase:.1}, upper={:.1}, lower={:.1}",
                b.top(),
                340. - b.bottom()
            );
        }
    }
}

#[test]
fn ordinary_fans_and_undeveloped_white_fins_keep_their_normal_frame() {
    for (stock, sex, age) in [
        (Strain::Wild, Sex::Sire, BroodAge::ADULT),
        (Strain::HalfBlackBlue, Sex::Sire, BroodAge::ADULT),
        (Strain::HalfBlackWhite, Sex::Sire, BroodAge::NEWBORN),
        (Strain::HalfBlackWhite, Sex::Dam, BroodAge::at_week(3)),
    ] {
        let look = Genome::founder(stock, sex).appearance(sex);
        let reference = skin::reference(sex, false);
        let mut shape = Caudal::new(
            sex,
            age.appearance(look),
            reference.height() as f32 / reference.width() as f32,
        );
        shape.age = age;
        // These controls have no developed lower lobe or lower ribbons. Their
        // envelope is set by the ordinary fin height, dorsal or body depth.
        let dorsal = (1. - shape.base)
            * 0.01
            * (f32::from(shape.look.body_depth_pct) * 0.5
                + f32::from(shape.look.dorsal_height_pct));
        let ordinary = shape
            .height
            .max(dorsal)
            .max(shape.aspect * shape.body_scale * 0.5)
            + 0.025;
        assert_eq!(shape.envelope(), ordinary, "{stock:?} {sex:?}");
    }
}

#[test]
fn all_three_long_lower_lobes_fit_the_inspector_at_each_stage() {
    use guppy_garden::lineage::ZekeLine;
    for stock in [
        Strain::HalfBlackBlue,
        Strain::Zeke(ZekeLine::MoscowGreen),
        Strain::Zeke(ZekeLine::AlbinoBlueTopaz),
    ] {
        for age in [BroodAge::at_week(5), BroodAge::ADULT] {
            for (yaw, elevation) in [(0., 0.), (0.65, -0.35), (2.65, 0.40)] {
                let b = bounds(stock, Sex::Sire, age, yaw, elevation, 1.8);
                assert!(b.bottom() <= 334. && b.top() >= 6., "{stock:?}, {b:?}");
            }
        }
    }
}
