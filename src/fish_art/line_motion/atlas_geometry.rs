use super::*;
use bevy_egui::egui::{Context, Shape};
use guppy_garden::lineage::{Genome, Strain};

#[test]
fn photographed_blue_scissors_have_two_rounded_short_lobes() {
    let sex = Sex::Sire;
    let look = Genome::founder(Strain::BlueScissortail, sex).appearance(sex);
    let contour = Caudal::new(sex, look, 1.);
    for side in [-1., 1.] {
        let lobe = contour.ray(side * 0.75, 0.).0;
        assert!(lobe > contour.ray(side, 0.).0 * 1.10);
        assert!(lobe > contour.ray(0., 0.).0 * 1.8);
    }
    let generic = Caudal::new(
        sex,
        Appearance {
            fin_folds: Default::default(),
            ..look
        },
        1.,
    );
    assert!(generic.ray(0.75, 0.).0 < generic.ray(1., 0.).0);
}

fn free_lower_rays(sex: Sex, look: Appearance, week: u8, phase: f32) -> Vec<Pos2> {
    let out = Context::default().run(Default::default(), |ctx| {
        let painter = ctx.layer_painter(egui::LayerId::background());
        crate::fish_art::line_portrait_at_age(
            &painter,
            sex,
            look,
            pos2(200., 100.),
            90.,
            phase,
            BroodAge::at_week(week),
        );
    });
    let mesh = out
        .shapes
        .iter()
        .find_map(|s| match &s.shape {
            Shape::Mesh(mesh) => Some(mesh.as_ref()),
            _ => None,
        })
        .unwrap();
    let source_sex = BroodAge::at_week(week).source_sex(sex);
    let (_, bottom) = motion::body_section(source_sex, 0.67);
    let belly = photographed_point(mesh, 0.67, bottom).unwrap();
    let lip = photographed_point(mesh, 0.982, 0.47).unwrap();
    let stem = photographed_point(mesh, tail_root(source_sex) + 0.025, 0.51).unwrap();
    let body = lip.distance(stem);
    mesh.vertices
        .iter()
        .filter(|v| v.uv == INNER_UV && v.color.a() > 40 && v.pos.y > belly.y + body * 0.11)
        .map(|v| pos2((v.pos.x - belly.x) / body, (v.pos.y - belly.y) / body))
        .collect()
}

#[test]
fn ms43_female_ribbon_can_drop_a_third_of_the_body_length() {
    let sex = Sex::Dam;
    let look = Genome::founder(Strain::DarkBlueRibbon, sex).appearance(sex);
    let drop = free_lower_rays(sex, look, 12, 0.)
        .into_iter()
        .map(|p| p.y)
        .fold(0., f32::max);
    assert!(drop > 0.30, "{drop}");
}

#[test]
fn inspection_keeps_the_long_lower_rays_inside_the_view_during_the_stroke() {
    let sex = Sex::Dam;
    let look = Genome::founder(Strain::DarkBlueRibbon, sex).appearance(sex);
    let rect = egui::Rect::from_min_size(Pos2::ZERO, vec2(1352., 340.));
    let ctx = Context::default();
    for phase in 0..16 {
        let out = ctx.run(Default::default(), |ctx| {
            let painter = ctx
                .layer_painter(egui::LayerId::background())
                .with_clip_rect(rect);
            crate::fish_art::inspect_line(
                &painter,
                sex,
                look,
                rect.center(),
                rect.height() * 0.90,
                BroodAge::ADULT,
                Default::default(),
                phase as f32 * 0.55,
            );
        });
        let max_y = out
            .shapes
            .iter()
            .filter_map(|s| match &s.shape {
                Shape::Mesh(mesh) => Some(
                    mesh.vertices
                        .iter()
                        .filter(|v| v.uv == INNER_UV && v.color.a() > 40)
                        .map(|v| v.pos.y)
                        .fold(0., f32::max),
                ),
                _ => None,
            })
            .fold(0., f32::max);
        assert!(
            max_y > rect.center().y && max_y < rect.bottom() - 1.,
            "phase {phase}, y={max_y}"
        );
    }
}

#[test]
fn flamenco_018_trailing_dorsal_reaches_past_the_caudal_joint() {
    let sex = Sex::Sire;
    let look = Genome::founder(Strain::GreenDelta, sex).appearance(sex);
    let out = Context::default().run(Default::default(), |ctx| {
        let p = ctx.layer_painter(egui::LayerId::background());
        crate::fish_art::line_portrait_at_age(
            &p,
            sex,
            look,
            pos2(200., 100.),
            90.,
            0.,
            BroodAge::ADULT,
        );
    });
    let mesh = out
        .shapes
        .iter()
        .find_map(|s| match &s.shape {
            Shape::Mesh(mesh) => Some(mesh.as_ref()),
            _ => None,
        })
        .unwrap();
    let head = photographed_point(mesh, 0.982, 0.47).unwrap();
    let joint = photographed_point(mesh, tail_root(sex), 0.51).unwrap();
    let source = skin::reference(sex, false);
    let mut rear = joint.x;
    for col in (30..65).step_by(2) {
        let u = col as f32 * 0.01;
        for row in (3..35).step_by(2) {
            let v = row as f32 * 0.01;
            if v > dorsal_base(sex, u) - 0.012 {
                continue;
            }
            let pixel = source.get_pixel(
                (u * source.width() as f32) as u32,
                (v * source.height() as f32) as u32,
            );
            if pixel.0[3] > 170
                && let Some(p) = photographed_point(mesh, u, 1. + v)
            {
                rear = rear.min(p.x);
            }
        }
    }
    let reach = (joint.x - rear) / head.distance(joint);
    assert!(reach > 0.16, "{reach}");
}

#[test]
fn ribbon_rays_extend_below_the_belly_in_two_swimming_phases() {
    for (stock, sex) in [
        (Strain::DarkBlueRibbon, Sex::Dam),
        (Strain::PandaDumboRibbon, Sex::Sire),
        (Strain::RibbonMosaic, Sex::Sire),
    ] {
        let look = Genome::founder(stock, sex).appearance(sex);
        let still = free_lower_rays(sex, look, 12, 0.);
        let moving = free_lower_rays(sex, look, 12, 1.7);
        assert!(still.len() >= 4 && moving.len() >= 4, "{stock:?} {sex:?}");
        assert_ne!(still, moving);
        assert!(free_lower_rays(sex, look, 0, 0.).is_empty());
        let ordinary = Genome::founder(Strain::Wild, sex).appearance(sex);
        assert!(free_lower_rays(sex, ordinary, 12, 0.).is_empty());
    }
}
