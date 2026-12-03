//! Opt-in exports from the same portrait, inspection and swimming meshes as the game.

use crate::fish_art::{BroodAge, line_portrait_at_age, line_portrait_limit};
use bevy_egui::egui::{self, ColorImage, Context, Rect, vec2};
use guppy_garden::{
    Sex,
    lineage::{Genome, Strain},
};

#[test]
fn the_audit_marks_the_central_caudal_ray_in_side_and_overhead_inspection() {
    use crate::fish_art::{InspectionAngle, inspect_line, line_skin::{ATLAS_HEIGHT, ATLAS_WIDTH}, tail_root};
    for sex in [Sex::Dam, Sex::Sire] {
        let look = Genome::founder(Strain::HalfBlackWhite, sex).appearance(sex);
        for elevation in [0., std::f32::consts::FRAC_PI_2] {
            let out = Context::default().run(Default::default(), |ctx| {
                let painter = ctx.layer_painter(egui::LayerId::background());
                inspect_line(&painter, sex, look, egui::pos2(210.,110.), 90., BroodAge::ADULT,
                    InspectionAngle { yaw: 0., elevation }, 0.);
            });
            let uv = egui::pos2((1. + tail_root(sex) - 0.033) / ATLAS_WIDTH,
                if sex == Sex::Sire { 0.501 } else { 0.539 } / ATLAS_HEIGHT);
            let actual = super::meshes(&out).next().unwrap().vertices.iter()
                .find(|v| v.uv.distance(uv) < 0.00001).unwrap().pos;
            let [x, y] = body_landmarks(&out, sex, look, BroodAge::ADULT)[1];
            assert!(actual.distance(egui::pos2(x,y)) < 0.10, "{sex:?} at {elevation}: {:?}", actual - egui::pos2(x,y));
        }
    }
}

// Use the transverse body stations shared by the inspection and swimming meshes.
// The caudal tip varies by stock and is not part of standard body length.
pub(in crate::fish_art) fn body_landmarks(out: &egui::FullOutput, sex: Sex, look: guppy_garden::lineage::Appearance, age: BroodAge) -> [[f32; 2]; 2] {
    use crate::fish_art::{line_skin::{ATLAS_HEIGHT, ATLAS_WIDTH}, line_motion::projected_caudal_ray, motion};
    let mesh = super::meshes(out).next().unwrap();
    let station = |u| {
        let (top, bottom) = motion::body_section(age.source_sex(sex), u);
        let [back, belly] = [top, bottom].map(|v| {
            let uv = egui::pos2(u / ATLAS_WIDTH, v / ATLAS_HEIGHT);
            mesh.vertices.iter().find(|p| p.uv.distance(uv) < 0.00005)
                .expect("projected body station").pos
        });
        back.lerp(belly, 0.5)
    };
    let joint = projected_caudal_ray(mesh, sex, look, age, 0., false);
    [station(0.993), joint].map(|p| [p.x, p.y])
}

#[test]
fn translucent_pectoral_web_keeps_the_opaque_flank_visible_in_audit_images() {
    use egui::{Color32, Mesh, Pos2, TextureOptions};
    let out = Context::default().run(Default::default(), |ctx| {
        let skin = ColorImage::new([2, 1], vec![
            Color32::from_rgb(180, 90, 50),
            Color32::from_rgba_unmultiplied(30, 80, 160, 96),
        ]);
        let texture = ctx.load_texture("audit layers", skin, TextureOptions::NEAREST);
        let mut mesh = Mesh::with_texture(texture.id());
        let area = Rect::from_min_size(Pos2::ZERO, vec2(5., 5.));
        for u in [0.25, 0.75] {
            mesh.add_rect_with_uv(area, Rect::from_center_size(egui::pos2(u, 0.5), egui::Vec2::ZERO), Color32::WHITE);
        }
        ctx.layer_painter(egui::LayerId::background()).add(mesh);
    });
    let pixel = super::rasterized(&out, [5, 5])[(3, 2)];
    assert_eq!(pixel.a(), 255, "a transparent membrane over an opaque flank");
    assert!(pixel.r() > pixel.b() && pixel.b() > 60, "{pixel:?}");
}

#[test]
fn marlboro_and_red_grass_males_carry_red_above_the_lateral_midline() {
    let sex = Sex::Sire;
    for strain in [Strain::Marlboro, Strain::RedGrass] {
        let look = Genome::founder(strain, sex).appearance(sex);
        let atlas = super::skin(&super::portrait(&Context::default(), sex, look, 0.));
        let root = crate::fish_art::tail_root(sex);
        let u = root + 0.46 * (1. - root);
        let (top, bottom) = crate::fish_art::motion::body_section(sex, u);
        let back = super::sample_atlas(&atlas, false, u, top + 0.24 * (bottom - top));
        let belly = super::sample_atlas(&atlas, false, u, top + 0.76 * (bottom - top));
        assert!(back.r().saturating_sub(back.g()) > 44, "{strain:?} back {back:?}");
        assert!(belly.r().saturating_sub(belly.g()) + 15 < back.r().saturating_sub(back.g()),
                "{strain:?} belly {belly:?} back {back:?}");
    }
}

#[test]
fn visual_audit_exports_every_catalogue_portrait() {
    let Ok(dir) = std::env::var("GUPPY_VISUAL_AUDIT_DIR") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    std::fs::create_dir_all(&dir).unwrap();
    let view = vec2(420., 220.);
    let rect = Rect::from_min_size(egui::Pos2::ZERO, view);
    let overhead = std::env::var("GUPPY_VISUAL_AUDIT_PROJECTION").as_deref() == Ok("top");
    let age = std::env::var("GUPPY_VISUAL_AUDIT_WEEK").map_or(BroodAge::ADULT, |week| {
        BroodAge::at_week(week.parse().expect("game week"))
    });
    let stocks = std::env::var("GUPPY_VISUAL_AUDIT_STRAINS").ok();
    let mut manifest = Vec::new();
    for (index, &strain) in Strain::ALL.iter().enumerate() {
        let key = format!("{strain:?}");
        if stocks.as_ref().is_some_and(|list| !list.split(',').any(|s| s == key)) { continue; }
        for sex in [Sex::Sire, Sex::Dam] {
            let look = Genome::founder(strain, sex).appearance(sex);
            let size = (view.x * 0.31)
                .min(view.y * 0.74)
                .min(line_portrait_limit(sex, look, view) * 0.90);
            // A fresh context per portrait keeps every skin in textures_delta.
            let out = Context::default().run(Default::default(), |ctx| {
                let painter = ctx
                    .layer_painter(egui::LayerId::background())
                    .with_clip_rect(rect);
                if overhead {
                    use crate::fish_art::{InspectionAngle, inspect_line};
                    let angle = InspectionAngle { yaw: 0., elevation: std::f32::consts::FRAC_PI_2 };
                    inspect_line(&painter, sex, look, rect.center(), size, age, angle, 0.);
                } else {
                    line_portrait_at_age(&painter, sex, look, rect.center(), size, 0., age);
                }
            });
            let image = super::rasterized(&out, [420, 220]);
            let sex_name = if sex == Sex::Sire { "sire" } else { "dam" };
            let file = format!("{index:03}-{key}-{sex_name}.png");
            save(&dir.join(&file), &image);
            manifest.push(serde_json::json!({
                "index": index,
                "key": key,
                "label": strain.label(),
                "sex": sex_name,
                "file": file,
                "body": body_landmarks(&out, sex, look, age),
            }));
        }
    }
    std::fs::write(
        dir.join("manifest.json"),
        serde_json::to_vec_pretty(&manifest).unwrap(),
    )
    .unwrap();
}

#[test]
fn catalogue_inspection_and_swimming_use_the_expressed_fish_at_each_age() {
    use crate::fish_art::{
        InspectionAngle, LineView, brood_motion::brood_pose, brood_routes,
        draw_line_at_age, inspect_line,
    };
    use rand::{SeedableRng, rngs::StdRng};
    let Ok(dir) = std::env::var("GUPPY_MOTION_AUDIT_DIR") else { return };
    let dir = std::path::PathBuf::from(dir);
    std::fs::create_dir_all(&dir).unwrap();
    let rect = Rect::from_min_size(egui::Pos2::ZERO, vec2(240., 144.));
    for (index, &strain) in Strain::ALL.iter().enumerate() {
        for sex in [Sex::Sire, Sex::Dam] {
            let look = Genome::founder(strain, sex).appearance(sex);
            let mut rng = StdRng::seed_from_u64(937);
            let mut route = brood_routes(1, 0., &mut rng).pop().unwrap();
            let mut strip = ColorImage::filled([960, 144], egui::Color32::TRANSPARENT);
            for frame in 0..4 {
                let age = if frame == 0 { BroodAge::at_week(5) } else { BroodAge::ADULT };
                let out = Context::default().run(Default::default(), |ctx| {
                    let p = ctx.layer_painter(egui::LayerId::background()).with_clip_rect(rect);
                    if frame < 2 {
                        inspect_line(&p, sex, look, rect.center(), 70., age, InspectionAngle::default(), 0.);
                    } else {
                        let time = if frame == 2 { 0.3 } else { 1.1 };
                        let (mut pose, depth, effort) = brood_pose(rect, 70., &mut route, time);
                        pose.center = rect.center();
                        draw_line_at_age(&p, sex, look, pose, LineView::Brood {
                            depth, dense: false, effort, mouth_target: None, display: 0.,
                        }, age);
                    }
                });
                let image = super::rasterized(&out, [240, 144]);
                assert!(image.pixels.iter().filter(|p| p.a() > 80).count() > 60,
                        "{strain:?} {sex:?} frame {frame}");
                for (y, row) in image.pixels.chunks_exact(240).enumerate() {
                    let start = y * 960 + frame * 240;
                    strip.pixels[start..start + 240].copy_from_slice(row);
                }
            }
            let side = if sex == Sex::Sire { "sire" } else { "dam" };
            save(&dir.join(format!("{index:03}-{strain:?}-{side}.png")), &strip);
        }
    }
}

fn save(path: &std::path::Path, image: &ColorImage) {
    let rgba: Vec<u8> = image
        .pixels
        .iter()
        .flat_map(|pixel| pixel.to_srgba_unmultiplied())
        .collect();
    image::save_buffer(
        path,
        &rgba,
        image.width() as u32,
        image.height() as u32,
        image::ColorType::Rgba8,
    )
    .expect("save audit portrait");
}
