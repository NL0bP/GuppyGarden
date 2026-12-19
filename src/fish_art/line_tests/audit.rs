//! Opt-in exports from the same portrait, inspection and swimming meshes as the game.

use crate::fish_art::{BroodAge, line_portrait_at_age, line_portrait_limit};
use bevy_egui::egui::{self, ColorImage, Context, Rect, vec2};
use guppy_garden::{
    Sex,
    breeding_room::Origin,
    lineage::{Appearance, Genome, Strain},
};

#[test]
fn the_audit_marks_the_central_caudal_ray_in_side_and_overhead_inspection() {
    use crate::fish_art::{
        InspectionAngle, inspect_line,
        line_skin::{ATLAS_HEIGHT, ATLAS_WIDTH},
        tail_root,
    };
    for sex in [Sex::Dam, Sex::Sire] {
        let look = Genome::founder(Strain::HalfBlackWhite, sex).appearance(sex);
        for elevation in [0., std::f32::consts::FRAC_PI_2] {
            let out = Context::default().run(Default::default(), |ctx| {
                let painter = ctx.layer_painter(egui::LayerId::background());
                inspect_line(
                    &painter,
                    sex,
                    look,
                    egui::pos2(210., 110.),
                    90.,
                    BroodAge::ADULT,
                    InspectionAngle { yaw: 0., elevation },
                    0.,
                );
            });
            let uv = egui::pos2(
                (1. + tail_root(sex) - 0.033) / ATLAS_WIDTH,
                if sex == Sex::Sire { 0.501 } else { 0.539 } / ATLAS_HEIGHT,
            );
            let actual = super::meshes(&out)
                .next()
                .unwrap()
                .vertices
                .iter()
                .find(|v| v.uv.distance(uv) < 0.00001)
                .unwrap()
                .pos;
            let [x, y] = body_landmarks(&out, sex, look, BroodAge::ADULT)[1];
            assert!(
                actual.distance(egui::pos2(x, y)) < 0.10,
                "{sex:?} at {elevation}: {:?}",
                actual - egui::pos2(x, y)
            );
        }
    }
}

// Use the transverse body stations shared by the inspection and swimming meshes.
// The caudal tip varies by stock and is not part of standard body length.
pub(in crate::fish_art) fn body_landmarks(
    out: &egui::FullOutput,
    sex: Sex,
    look: guppy_garden::lineage::Appearance,
    age: BroodAge,
) -> [[f32; 2]; 2] {
    use crate::fish_art::{
        line_motion::projected_caudal_ray,
        line_skin::{ATLAS_HEIGHT, ATLAS_WIDTH},
        motion,
    };
    let mesh = super::meshes(out).next().unwrap();
    let station = |u| {
        let (top, bottom) = motion::body_section(age.source_sex(sex), u);
        let [back, belly] = [top, bottom].map(|v| {
            let uv = egui::pos2(u / ATLAS_WIDTH, v / ATLAS_HEIGHT);
            mesh.vertices
                .iter()
                .find(|p| p.uv.distance(uv) < 0.00005)
                .expect("projected body station")
                .pos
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
        let skin = ColorImage::new(
            [2, 1],
            vec![
                Color32::from_rgb(180, 90, 50),
                Color32::from_rgba_unmultiplied(30, 80, 160, 96),
            ],
        );
        let texture = ctx.load_texture("audit layers", skin, TextureOptions::NEAREST);
        let mut mesh = Mesh::with_texture(texture.id());
        let area = Rect::from_min_size(Pos2::ZERO, vec2(5., 5.));
        for u in [0.25, 0.75] {
            mesh.add_rect_with_uv(
                area,
                Rect::from_center_size(egui::pos2(u, 0.5), egui::Vec2::ZERO),
                Color32::WHITE,
            );
        }
        ctx.layer_painter(egui::LayerId::background()).add(mesh);
    });
    let pixel = super::rasterized(&out, [5, 5])[(3, 2)];
    assert_eq!(
        pixel.a(),
        255,
        "a transparent membrane over an opaque flank"
    );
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
        assert!(
            back.r().saturating_sub(back.g()) > 44,
            "{strain:?} back {back:?}"
        );
        assert!(
            belly.r().saturating_sub(belly.g()) + 15 < back.r().saturating_sub(back.g()),
            "{strain:?} belly {belly:?} back {back:?}"
        );
    }
}

#[test]
fn recessive_copies_in_other_background_loci_fade_red_even_with_ee() {
    let full = marlboro_with_background([[Some(false); 2]; 4]);
    let reduced = marlboro_with_background([
        [Some(true); 2],
        [Some(true); 2],
        [Some(false); 2],
        [Some(true); 2],
    ]);
    let full_view = super::portrait(&Context::default(), Sex::Sire, full, 0.);
    let reduced_view = super::portrait(&Context::default(), Sex::Sire, reduced, 0.);
    let full = super::skin(&full_view);
    let reduced = super::skin(&reduced_view);
    assert!(
        marlboro_back_red(&full) > marlboro_back_red(&reduced) + 10,
        "red chroma on the back: {} vs {}",
        marlboro_back_red(&full),
        marlboro_back_red(&reduced),
    );
    assert!(
        caudal_red(&full) > caudal_red(&reduced) + 10,
        "red chroma on the caudal: {} vs {}",
        caudal_red(&full),
        caudal_red(&reduced),
    );
    assert!(
        full.pixels
            .iter()
            .zip(&reduced.pixels)
            .all(|(a, b)| a.a() == b.a())
    );
    let eye = |atlas| super::sample_atlas(atlas, false, 0.926, 0.477);
    assert!(eye(&full).a() > 100);
    assert_eq!(eye(&full), eye(&reduced));
    if let Some(dir) = std::env::var_os("GUPPY_COAT_AUDIT_DIR") {
        let dir = std::path::PathBuf::from(dir);
        std::fs::create_dir_all(&dir).unwrap();
        for (filename, view) in [
            ("grey-background.png", full_view),
            ("light-background.png", reduced_view),
        ] {
            save(&dir.join(filename), &super::rasterized(&view, [280, 210]));
        }
    }
}

#[test]
fn the_red_locus_heterozygote_renders_between_its_homozygotes() {
    let saturated = [[Some(false); 2]; 4];
    let strengths = [[false, false], [false, true], [true, true]].map(|pair| {
        let mut background = saturated;
        background[2] = pair.map(Some);
        let look = marlboro_with_background(background);
        caudal_red(&super::skin(&super::portrait(
            &Context::default(),
            Sex::Sire,
            look,
            0.,
        )))
    });
    assert!(
        strengths[0] > strengths[1] && strengths[1] > strengths[2],
        "{strengths:?}"
    );
}

#[test]
fn incomplete_background_keeps_the_calibrated_coat() {
    let incomplete = [
        [Some(true); 2],
        [Some(true), None],
        [Some(false); 2],
        [Some(true); 2],
    ];
    let original = marlboro_with_background([[None; 2]; 4]);
    let unconfirmed = marlboro_with_background(incomplete);
    let atlas = |look| super::skin(&super::portrait(&Context::default(), Sex::Sire, look, 0.));
    assert!(atlas(original).pixels == atlas(unconfirmed).pixels);
}

#[test]
fn background_modifiers_follow_the_pigmented_layer_as_fry_grow() {
    let full = marlboro_with_background([[Some(false); 2]; 4]);
    let reduced = marlboro_with_background([
        [Some(true); 2],
        [Some(true); 2],
        [Some(false); 2],
        [Some(true); 2],
    ]);
    let atlas = |look, week| {
        super::skin(&Context::default().run(Default::default(), |ctx| {
            line_portrait_at_age(
                &ctx.layer_painter(egui::LayerId::background()),
                Sex::Sire,
                look,
                egui::pos2(140., 105.),
                100.,
                0.,
                BroodAge::at_week(week),
            );
        }))
    };
    assert!(atlas(full, 0).pixels == atlas(reduced, 0).pixels);
    let mature_difference = caudal_red(&atlas(full, 12)) - caudal_red(&atlas(reduced, 12));
    let young_difference = caudal_red(&atlas(full, 6)) - caudal_red(&atlas(reduced, 6));
    assert!(young_difference > 0 && young_difference < mature_difference);
}

#[test]
fn calibrated_founder_palettes_keep_their_appearance_with_the_reference_background() {
    for sex in [Sex::Dam, Sex::Sire] {
        for strain in [
            Strain::MoscowBlack,
            Strain::HalfBlackWhite,
            Strain::PearlLemon,
            Strain::PearlGold,
        ] {
            let founder = Genome::founder(strain, sex);
            let mut original = founder.genotype();
            original.background = [[None; 2]; 4];
            let atlas = |look| super::skin(&super::portrait(&Context::default(), sex, look, 0.));
            let rendered = atlas(founder.appearance(sex));
            let original = atlas(original.build().unwrap().appearance(sex));
            assert!(rendered.pixels == original.pixels, "{strain:?} {sex:?}");
        }
    }
}

#[test]
fn background_modifiers_reach_the_photographed_scarlet_fin_panels() {
    let sex = Sex::Sire;
    let mut fish = Genome::founder(Strain::ScarletFan, sex).genotype();
    fish.background = [[Some(false); 2]; 4];
    let full = fish.build().unwrap().appearance(sex);
    fish.background[2] = [Some(true); 2];
    let softened = fish.build().unwrap().appearance(sex);
    let atlas = |look| super::skin(&super::portrait(&Context::default(), sex, look, 0.));
    let (full_atlas, softened_atlas) = (atlas(full), atlas(softened));
    for dorsal in [false, true] {
        let mut peaks = [0; 2];
        for ray in [0.2, 0.5, 0.8] {
            for reach in [0.2, 0.5, 0.8] {
                let uv = |look| {
                    crate::fish_art::line_skin::show_sail_uv(
                        look,
                        BroodAge::ADULT,
                        dorsal,
                        ray,
                        reach,
                    )
                    .expect("the photographed panel is used for both backgrounds")
                };
                let pos = uv(full);
                assert_eq!(pos, uv(softened));
                let pixel = |atlas: &ColorImage| {
                    atlas[(
                        (pos.x * atlas.width() as f32) as usize,
                        (pos.y * atlas.height() as f32) as usize,
                    )]
                };
                let (strong, gentle) = (pixel(&full_atlas), pixel(&softened_atlas));
                assert_eq!(strong.a(), gentle.a());
                peaks[0] = peaks[0].max(red_chroma(strong));
                peaks[1] = peaks[1].max(red_chroma(gentle));
            }
        }
        assert!(
            peaks[0] > peaks[1] + 10,
            "red fin chroma, dorsal={dorsal}: {peaks:?}"
        );
    }
}

fn marlboro_with_background(
    background: [[Option<bool>; 2]; 4],
) -> guppy_garden::lineage::Appearance {
    let mut fish = Genome::founder(Strain::Marlboro, Sex::Sire).genotype();
    fish.background = background;
    fish.build().unwrap().appearance(Sex::Sire)
}

fn red_chroma(pixel: egui::Color32) -> u8 {
    let [red, green, blue, _] = pixel.to_srgba_unmultiplied();
    red.saturating_sub(green.max(blue))
}

fn marlboro_back_red(atlas: &ColorImage) -> u8 {
    let root = crate::fish_art::tail_root(Sex::Sire);
    let u = root + 0.46 * (1. - root);
    let (top, bottom) = crate::fish_art::motion::body_section(Sex::Sire, u);
    red_chroma(super::sample_atlas(
        atlas,
        false,
        u,
        top + 0.24 * (bottom - top),
    ))
}

fn caudal_red(atlas: &ColorImage) -> u8 {
    let mut peak = 0;
    for x in 3..46 {
        for y in 18..83 {
            let pixel = super::sample_atlas(atlas, true, x as f32 / 100., y as f32 / 100.);
            if pixel.a() > 100 {
                peak = peak.max(red_chroma(pixel));
            }
        }
    }
    peak
}

#[test]
fn wild_double_sword_male_shows_a_yellow_upper_ray_blue_lower_blade_and_clear_web() {
    let sex = Sex::Sire;
    let look = Genome::founder(Strain::WildDoubleSword, sex).appearance(sex);
    let out = super::portrait(&Context::default(), sex, look, 0.);
    let image = super::rasterized(&out, [280, 210]);
    let [[head_x, _], [joint_x, joint_y]] = body_landmarks(&out, sex, look, BroodAge::ADULT);
    let unit = head_x - joint_x;
    let (mut yellow, mut blue, mut orange) = (0, 0, 0);
    for (y, row) in image.pixels.chunks_exact(image.width()).enumerate() {
        for (x, pixel) in row.iter().enumerate() {
            let [r, g, b, a] = pixel.to_srgba_unmultiplied();
            if a < 100 {
                continue;
            }
            let along = (x as f32 - joint_x) / unit;
            let relative_y = (y as f32 - joint_y) / unit;
            if (0.09..0.71).contains(&along) && r > 154 && r > g.saturating_add(55) {
                orange += 1;
            } else if along < -0.07 {
                if relative_y < -0.05 && r.min(g) > b.saturating_add(32) {
                    yellow += 1;
                }
                if relative_y > 0.06 && b > r.saturating_add(24) {
                    blue += 1;
                }
            }
        }
    }
    assert!(
        yellow >= 6 && blue >= 20 && orange < 6,
        "yellow={yellow}, blue={blue}, orange={orange}"
    );

    let atlas = super::skin(&out);
    let root = crate::fish_art::tail_root(sex);
    let membrane = super::sample_atlas(&atlas, true, root * 0.65, 0.501);
    assert!((10..100).contains(&membrane.a()), "{membrane:?}");
    let u = root + 0.47 * (1. - root);
    let (top, bottom) = crate::fish_art::motion::body_section(sex, u);
    let spot = super::sample_atlas(&atlas, false, u, top + 0.28 * (bottom - top));
    let flank = super::sample_atlas(&atlas, false, u, top + 0.64 * (bottom - top));
    assert!(
        spot.a() > 200 && spot.r().saturating_add(35) < flank.r(),
        "{spot:?} vs {flank:?}"
    );
}

#[test]
fn yellow_pearl_show_dorsal_is_visible_over_the_yellow_caudal() {
    use crate::fish_art::{InspectionAngle, inspect_line};
    use egui::{Pos2, pos2};

    let sex = Sex::Sire;
    let colours = |look| {
        let out = Context::default().run(Default::default(), |ctx| {
            let painter = ctx.layer_painter(egui::LayerId::background());
            inspect_line(
                &painter,
                sex,
                look,
                pos2(210., 110.),
                95.,
                BroodAge::ADULT,
                InspectionAngle::default(),
                0.,
            );
        });
        let image = super::rasterized(&out, [420, 220]);
        let [mouth, joint] =
            body_landmarks(&out, sex, look, BroodAge::ADULT).map(|[x, y]| pos2(x, y));
        let axis = mouth - joint;
        let unit = axis.length_sq();
        let (mut dorsal, mut tail, mut flank) = (0, 0, 0);
        for (index, colour) in image.pixels.iter().enumerate() {
            let [r, g, b, alpha] = colour.to_srgba_unmultiplied();
            if alpha < 110 {
                continue;
            }
            let pixel = Pos2::new((index % 420) as f32 + 0.5, (index / 420) as f32 + 0.5);
            let relative = pixel - joint;
            let along = relative.dot(axis) / unit;
            let across = relative.dot(vec2(-axis.y, axis.x)) / unit;
            let light = r.min(g).min(b) > 110 && r.max(g).max(b) - r.min(g).min(b) < 54;
            if light && (-0.30..-0.13).contains(&along) && (-0.34..-0.035).contains(&across) {
                dorsal += 1;
            }
            if r.min(g) > 138
                && r.min(g).saturating_sub(b) > 55
                && (-0.60..-0.18).contains(&along)
                && (0.02..0.31).contains(&across)
            {
                tail += 1;
            }
            if light && (0.51..0.76).contains(&along) && (-0.064..0.065).contains(&across) {
                flank += 1;
            }
        }
        (dorsal, tail, flank)
    };

    let documented = Genome::founder(Strain::YellowPearl, sex).appearance(sex);
    let shown = Origin::Stock(Strain::YellowPearl).appearance(sex);
    assert_eq!(
        colours(documented).0,
        0,
        "short archival dorsal over the caudal"
    );
    let (dorsal, tail, flank) = colours(shown);
    assert!(
        dorsal > 50 && tail > 120 && flank > 60,
        "dorsal={dorsal}, tail={tail}, flank={flank}"
    );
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
    let show_reference = std::env::var_os("GUPPY_VISUAL_AUDIT_SHOW_REFERENCE").is_some();
    let age = std::env::var("GUPPY_VISUAL_AUDIT_WEEK").map_or(BroodAge::ADULT, |week| {
        BroodAge::at_week(week.parse().expect("game week"))
    });
    let stocks = std::env::var("GUPPY_VISUAL_AUDIT_STRAINS").ok();
    let mut manifest = Vec::new();
    for (index, &strain) in Strain::ALL.iter().enumerate() {
        let key = format!("{strain:?}");
        if stocks
            .as_ref()
            .is_some_and(|list| !list.split(',').any(|s| s == key))
        {
            continue;
        }
        for sex in [Sex::Sire, Sex::Dam] {
            let look = audited_appearance(strain, sex, show_reference);
            let size = (view.x * 0.31)
                .min(view.y * 0.74)
                .min(line_portrait_limit(sex, look, view) * 0.90);
            // A fresh context per portrait keeps every skin in textures_delta.
            let out = Context::default().run(Default::default(), |ctx| {
                let painter = ctx
                    .layer_painter(egui::LayerId::background())
                    .with_clip_rect(rect);
                if overhead || show_reference {
                    use crate::fish_art::{InspectionAngle, inspect_line};
                    let elevation = if overhead {
                        std::f32::consts::FRAC_PI_2
                    } else {
                        0.
                    };
                    let angle = InspectionAngle { yaw: 0., elevation };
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
        InspectionAngle, LineView, brood_motion::brood_pose, brood_routes, draw_line_at_age,
        inspect_line,
    };
    use rand::{SeedableRng, rngs::StdRng};
    let Ok(dir) = std::env::var("GUPPY_MOTION_AUDIT_DIR") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    std::fs::create_dir_all(&dir).unwrap();
    let rect = Rect::from_min_size(egui::Pos2::ZERO, vec2(240., 144.));
    let show_reference = std::env::var_os("GUPPY_VISUAL_AUDIT_SHOW_REFERENCE").is_some();
    let stocks = std::env::var("GUPPY_VISUAL_AUDIT_STRAINS").ok();
    for (index, &strain) in Strain::ALL.iter().enumerate() {
        let key = format!("{strain:?}");
        if stocks
            .as_ref()
            .is_some_and(|list| !list.split(',').any(|s| s == key))
        {
            continue;
        }
        for sex in [Sex::Sire, Sex::Dam] {
            let look = audited_appearance(strain, sex, show_reference);
            let mut rng = StdRng::seed_from_u64(937);
            let mut route = brood_routes(1, 0., &mut rng).pop().unwrap();
            let mut strip = ColorImage::filled([960, 144], egui::Color32::TRANSPARENT);
            for frame in 0..4 {
                let age = if frame == 0 && !show_reference {
                    BroodAge::at_week(5)
                } else {
                    BroodAge::ADULT
                };
                let out = Context::default().run(Default::default(), |ctx| {
                    let p = ctx
                        .layer_painter(egui::LayerId::background())
                        .with_clip_rect(rect);
                    if frame < 2 {
                        let angle = if show_reference && frame == 1 {
                            InspectionAngle {
                                yaw: 0.53,
                                elevation: 0.22,
                            }
                        } else {
                            InspectionAngle::default()
                        };
                        inspect_line(&p, sex, look, rect.center(), 70., age, angle, 0.);
                    } else {
                        let time = if frame == 2 { 0.3 } else { 1.1 };
                        let (mut pose, depth, effort) = brood_pose(rect, 70., &mut route, time);
                        pose.center = rect.center();
                        draw_line_at_age(
                            &p,
                            sex,
                            look,
                            pose,
                            LineView::Brood {
                                depth,
                                dense: false,
                                effort,
                                mouth_target: None,
                                display: 0.,
                            },
                            age,
                        );
                    }
                });
                let image = super::rasterized(&out, [240, 144]);
                assert!(
                    image.pixels.iter().filter(|p| p.a() > 80).count() > 60,
                    "{strain:?} {sex:?} frame {frame}"
                );
                for (y, row) in image.pixels.chunks_exact(240).enumerate() {
                    let start = y * 960 + frame * 240;
                    strip.pixels[start..start + 240].copy_from_slice(row);
                }
            }
            let side = if sex == Sex::Sire { "sire" } else { "dam" };
            save(
                &dir.join(format!("{index:03}-{strain:?}-{side}.png")),
                &strip,
            );
            if show_reference && strain == Strain::YellowPearl && sex == Sex::Sire {
                export_yellow_pearl_fin_states(&dir, look);
            }
        }
    }
}

fn export_yellow_pearl_fin_states(dir: &std::path::Path, look: Appearance) {
    use crate::fish_art::{LineView, Pose, draw_line_at_age};

    const WIDTH: usize = 360;
    const HEIGHT: usize = 200;
    let rect = Rect::from_min_size(egui::Pos2::ZERO, vec2(WIDTH as f32, HEIGHT as f32));
    let flows = [1., 0.42, 0.];
    let strip_width = WIDTH * flows.len();
    let mut strip = ColorImage::filled([strip_width, HEIGHT], egui::Color32::TRANSPARENT);

    // Keep the side view, scale, and stroke phase fixed so only the water flow changes.
    for (column, flow) in flows.into_iter().enumerate() {
        let out = Context::default().run(Default::default(), |ctx| {
            let painter = ctx
                .layer_painter(egui::LayerId::background())
                .with_clip_rect(rect);
            let mut pose = Pose::portrait(rect.center(), 145., 1., 0.);
            pose.water_flow = flow;
            draw_line_at_age(
                &painter,
                Sex::Sire,
                look,
                pose,
                LineView::Inspection(0.),
                BroodAge::ADULT,
            );
        });
        let image = super::rasterized(&out, [WIDTH, HEIGHT]);
        for (y, row) in image.pixels.chunks_exact(WIDTH).enumerate() {
            let start = y * strip_width + column * WIDTH;
            strip.pixels[start..start + WIDTH].copy_from_slice(row);
        }
    }
    save(&dir.join("001-YellowPearl-sire-fin-states.png"), &strip);
}

fn audited_appearance(strain: Strain, sex: Sex, show_reference: bool) -> Appearance {
    if show_reference {
        Origin::Stock(strain).appearance(sex)
    } else {
        Genome::founder(strain, sex).appearance(sex)
    }
}

#[test]
fn blender_surface_is_visible_from_each_inspector_angle() {
    use crate::fish_art::{InspectionAngle, inspect_line};
    let export = std::env::var_os("GUPPY_VOLUME_AUDIT_DIR").map(std::path::PathBuf::from);
    let (w, h) = if export.is_some() { (740, 330) } else { (300, 150) };
    for (sex, strain) in [
        (Sex::Sire, Strain::TuxedoKoi), (Sex::Dam, Strain::HalfBlackWhite),
        (Sex::Sire, Strain::CobaltSail), (Sex::Dam, Strain::CobaltSail),
    ] {
        let look = Genome::founder(strain, sex).appearance(sex);
        for (name, angle) in [
            ("side", InspectionAngle::default()),
            ("front", InspectionAngle::FRONT),
            ("top", InspectionAngle::TOP),
            ("bottom", InspectionAngle::BOTTOM),
            ("turn", InspectionAngle { yaw: 0.99, elevation: 0.21 }),
        ] {
            let out = Context::default().run(Default::default(), |ctx| {
                crate::app::set_line_fish_mode(ctx, true);
                let center = egui::pos2(w as f32 * 0.5, h as f32 * 0.5);
                let painter = ctx.layer_painter(egui::LayerId::background())
                    .with_clip_rect(Rect::from_center_size(center, vec2(w as f32, h as f32)));
                inspect_line(&painter, sex, look, center, h as f32, BroodAge::ADULT, angle, 0.);
            });
            let mesh = super::meshes(&out).next().unwrap();
            assert!(mesh.is_valid() && mesh.vertices.iter().all(|v| v.pos.is_finite()));
            let lips = mesh.vertices.iter().filter(|v| crate::fish_art::line_skin::LIPS.contains(v.uv));
            assert_eq!(lips.count(), 2 * (217 - 184) * 49);
            let image = super::rasterized(&out, [w, h]);
            let coverage = image.pixels.iter().filter(|p| p.a() > 150).count();
            assert!(coverage > w*h/100, "{sex:?} {name} covered only {coverage} pixels");
            if let Some(dir) = &export {
                std::fs::create_dir_all(dir).unwrap();
                save(&dir.join(format!("{strain:?}-{sex:?}-{name}.png")), &image);
            }
        }
    }
}

#[test]
fn female_ventral_fins_meet_the_3d_belly_at_each_body_depth() {
    use crate::fish_art::{InspectionAngle, inspect_line, line_skin, motion, pelvic};
    let sex = Sex::Dam;
    for depth in [20, 32, 52] {
        let look = Appearance {
            body_depth_pct: depth,
            ..Genome::founder(Strain::BackgroundGrey, sex).appearance(sex)
        };
        let out = Context::default().run(Default::default(), |ctx| {
            crate::app::set_line_fish_mode(ctx, true);
            let p = ctx.layer_painter(egui::LayerId::background());
            inspect_line(&p, sex, look, egui::pos2(430., 300.), 360., BroodAge::ADULT,
                InspectionAngle::default(), 0.);
        });
        let mesh = super::meshes(&out).next().unwrap();
        let mut belly = Vec::new();
        let mut joints = Vec::new();
        for vertex in &mesh.vertices {
            let u = vertex.uv.x * line_skin::ATLAS_WIDTH;
            let v = vertex.uv.y * line_skin::ATLAS_HEIGHT;
            if (0.32..0.61).contains(&u) {
                let (top, bottom) = motion::body_section(sex, u);
                if ((v - top) / (bottom - top) - 0.945).abs() < 0.001 {
                    belly.push(vertex.pos);
                }
                if (v - bottom - 0.009).abs() < 0.0001 {
                    joints.push(vertex.pos);
                }
            }
            if vertex.uv.distance(pelvic::uv(pelvic::LINE_UV, 0.5, 0.)) < 0.0001 {
                joints.push(vertex.pos);
            }
        }
        assert_eq!(joints.len(), 11 + 2);
        for p in joints {
            let segment = belly.windows(2).find(|s| s[0].x <= p.x && p.x <= s[1].x).unwrap();
            let t = (p.x - segment[0].x) / (segment[1].x - segment[0].x);
            let edge = segment[0].lerp(segment[1], t);
            assert!(p.y <= edge.y + 0.5, "detached fin at {depth}%: {p:?} vs {edge:?}");
        }
    }
}

#[test]
fn corneas_are_round_in_profile_and_separate_in_front_of_the_tank() {
    use crate::fish_art::{InspectionAngle, inspect_line, line_skin};
    let export = std::env::var_os("GUPPY_VOLUME_AUDIT_DIR").map(std::path::PathBuf::from);
    for (sex, strain) in [
        (Sex::Sire, Strain::RedMosaic), (Sex::Dam, Strain::BackgroundGrey),
        (Sex::Sire, Strain::TuxedoKoi), (Sex::Dam, Strain::RedKoiAlbino),
    ] {
        let standard = Genome::founder(strain, sex).appearance(sex);
        let (cx, cy, radius) = line_skin::iris(sex);
        for (length, depth, width) in [(100, 100, 100), (55, 155, 55), (155, 55, 155)] {
            let look = Appearance {
                head_length_pct: length, head_depth_pct: depth, head_width_pct: width, ..standard
            };
            for (name, angle) in [
                ("profile", InspectionAngle::default()),
                ("face", InspectionAngle::FRONT),
                ("crown", InspectionAngle { yaw: 1.55, elevation: 0.65 }),
                ("approach", InspectionAngle { yaw: 1.29, elevation: 0.06 }),
                ("oblique", InspectionAngle { yaw: 0.81, elevation: 0.16 }),
            ] {
                let save_image = export.is_some() && width == 100;
                let (w, h) = if save_image { (940, 470) } else { (440, 220) };
                let frame = Rect::from_min_size(egui::Pos2::ZERO, vec2(w as f32, h as f32));
                let out = Context::default().run(Default::default(), |ctx| {
                    crate::app::set_line_fish_mode(ctx, true);
                    let p = ctx.layer_painter(egui::LayerId::background()).with_clip_rect(frame);
                    let size = line_portrait_limit(sex, look, frame.size() * 0.96);
                    inspect_line(&p, sex, look, frame.center(), size, BroodAge::ADULT, angle, 0.);
                });
                let mesh = super::meshes(&out).next().unwrap();
                let texture = super::skin(&out);
                let aspect = texture.height() as f32 / texture.width() as f32;
                let iris_uv = |p: egui::Pos2| vec2(
                    (p.x * line_skin::ATLAS_WIDTH - cx) / radius,
                    (p.y * line_skin::ATLAS_HEIGHT - cy) * aspect / radius,
                );
                let pupils: Vec<_> = mesh.vertices.iter().filter(|v| iris_uv(v.uv).length() < 0.001).collect();
                assert_eq!(pupils.len(), 2);
                if name == "profile" {
                    let rim: Vec<_> = mesh.vertices.iter()
                        .filter(|v| (iris_uv(v.uv).length() - 0.98).abs() < 0.001)
                        .map(|v| v.pos.distance(pupils[0].pos)).collect();
                    let min = rim.iter().copied().fold(f32::INFINITY, f32::min);
                    let max = rim.iter().copied().fold(0., f32::max);
                    assert!(min > 0. && max / min < 1.04, "{sex:?} rim {min}..{max}");
                }
                if name == "face" {
                    let mid = pupils[0].pos.lerp(pupils[1].pos, 0.5);
                    let gap = pupils[0].pos.distance(pupils[1].pos);
                    assert!(gap > 1.);
                    // Opposite edges of the mouth meet in a level slit above
                    // the eyes, even when the skull is widened in the editor.
                    let lips: Vec<_> = mesh.vertices.iter()
                        .filter(|v| line_skin::LIPS.contains(v.uv)).collect();
                    // Blender's full mouth starts at ring 184 and the lip
                    // edges meet at 204. Inspect every point on both rolls.
                    const ROWS: usize = 49;
                    const HALF: usize = (217-184)*ROWS;
                    const EDGE: usize = (204-184)*ROWS;
                    assert_eq!(lips.len(), 2 * HALF);
                    let mut line = Vec::new();
                    for side in lips.chunks_exact(HALF) {
                        let rim = &side[EDGE..EDGE+ROWS];
                        for k in 0..=ROWS/2 {
                            line.push(rim[k].pos.lerp(rim[ROWS - 1 - k].pos, 0.5));
                        }
                    }
                    let slit = Rect::from_points(&line);
                    assert!(slit.width() > 0.58 * gap && slit.width() < gap,
                        "{strain:?} head {width}%, mouth/eyes {}", slit.width() / gap);
                    assert!(slit.height() < 0.02 * gap && slit.bottom() < mid.y);
                    for v in &mesh.vertices {
                        if iris_uv(v.uv).length() < 1.01 {
                            assert!((v.pos.x - mid.x).abs() > 0.22 * gap, "{sex:?} iris across forehead");
                        }
                    }
                }
                let eye = pupils[0].pos.lerp(pupils[1].pos, 0.5);
                let r = mesh.vertices.iter().filter(|v| (iris_uv(v.uv).length() - 0.98).abs() < 0.001)
                    .map(|v| (v.pos.y - eye.y).abs()).fold(0., f32::max);
                if name == "face" && width == 100 {
                    // Across the forehead the photographic grain must vary in
                    // both directions. A folded profile produces identical
                    // pixels on the two sides and long horizontal stripes.
                    let face = super::raster_view(&out, [112, 220], Some((eye, 54. / r)));
                    let mut across = 0u32;
                    let mut along = 0u32;
                    let mut mirror = 0u32;
                    for y in 8..52 {
                        for x in 4..108 {
                            let p = face[(x, y)];
                            assert!(p.a() > 100, "{strain:?} gap at {x},{y}");
                            let diff = |a, b| super::rgb_gap(p, face[(a, b)]) as u32;
                            across += diff(x + 3, y);
                            along += diff(x, y + 3);
                            mirror += diff(111 - x, y);
                        }
                    }
                    assert!(mirror > across / 3 && across * 2 > along,
                        "{strain:?} forehead detail {across} across, {along} along, {mirror} mirrored");
                }
                if name == "approach" && width == 100 {
                    // Across the far socket the silhouette must not break into a
                    // second, detached crescent when the cornea turns edge-on.
                    let detail = super::raster_view(&out, [240, 96], Some((eye, 32. / r)));
                    for y in 20..76 {
                        let mut outside = false;
                        for x in 120..240 {
                            let alpha = detail[(x, y)].a();
                            assert!(!outside || alpha < 128, "{strain:?} detached rim at {x},{y}");
                            outside |= alpha == 0;
                        }
                    }
                }
                if save_image {
                    let dir = export.as_ref().unwrap();
                    std::fs::create_dir_all(dir).unwrap();
                    save(&dir.join(format!("{strain:?}-{sex:?}-{name}.png")), &super::rasterized(&out, [w, h]));
                    let detail = super::raster_view(&out, [520, 360], Some((eye, 54. / r)));
                    save(&dir.join(format!("{strain:?}-{sex:?}-{name}-head.png")), &detail);
                }
            }
        }
    }
}

#[test]
fn blender_surface_feeds_with_the_upturned_mouth_at_both_detail_levels() {
    use crate::fish_art::{LineView, Pose, draw_line_at_age, line_skin::LIPS};
    use egui::{LayerId, pos2};
    for sex in [Sex::Sire, Sex::Dam] {
        let look = Genome::founder(Strain::YellowPearl, sex).appearance(sex);
        for (size, yaw) in [(65., 0.), (80., 1.53), (320., 0.), (330., 2.67)] {
            let target = pos2(720., 400.);
            let out = Context::default().run(Default::default(), |ctx| {
                crate::app::set_line_fish_mode(ctx, true);
                let mut pose = Pose::portrait(pos2(500., 380.), size, 1., 0.);
                pose.yaw = yaw;
                let mode = LineView::Brood {
                    depth: 0.3, dense: size < 100., effort: 0.45,
                    mouth_target: Some((target, 1.)), display: 0.,
                };
                let placement = draw_line_at_age(&ctx.layer_painter(LayerId::background()),
                    sex, look, pose, mode, BroodAge::ADULT).unwrap();
                assert!(placement.mouth.distance(target) < 0.001);
            });
            let mesh = super::meshes(&out).next().unwrap();
            let rows = if size < 100. { 5 } else { 17 };
            let mut rim = mesh.vertices.iter().filter(|v| LIPS.contains(v.uv)).skip(rows * 4);
            let upper = rim.next().unwrap().pos;
            let lower = rim.nth(rows - 2).unwrap().pos;
            assert!(upper.lerp(lower, 0.5).distance(target) < 0.01);
            if yaw == 0. {
                let gap = lower - upper;
                assert!(gap.y > 0. && gap.x > 2. * gap.y, "mouth faces forward: {gap:?}");
            }
        }
    }
}

#[test]
fn blender_surface_outline_uses_the_selected_males_pigments() {
    use crate::fish_art::{InspectionAngle, Outline, inspect_outline};
    let export = std::env::var_os("GUPPY_VOLUME_AUDIT_DIR").map(std::path::PathBuf::from);
    let mut previous = None;
    for (form, strain) in [
        (Outline::Fan, Strain::TuxedoKoi),
        (Outline::Fan, Strain::CobaltSail),
        (Outline::Delta, Strain::CobaltSail),
        (Outline::Delta, Strain::TuxedoKoi),
    ] {
        let look = Genome::founder(strain, Sex::Sire).appearance(Sex::Sire);
        let out = Context::default().run(Default::default(), |ctx| {
            let rect = Rect::from_min_size(egui::Pos2::ZERO,vec2(992.,521.));
            let painter = ctx.layer_painter(egui::LayerId::background()).with_clip_rect(rect);
            inspect_outline(&painter, look, rect.center(), InspectionAngle::LEFT, 0., form);
        });
        let mesh = super::meshes(&out).next().unwrap();
        assert!(mesh.is_valid() && mesh.vertices.iter().all(|v| v.pos.is_finite()));
        let image = super::rasterized(&out, [992,521]);
        if let Some(other) = previous {
            assert!(other != image.pixels);
        }
        if let Some(dir) = &export {
            std::fs::create_dir_all(dir).unwrap();
            let prefix = if form == Outline::Delta { "delta" } else { "outline" };
            save(&dir.join(format!("{prefix}-{strain:?}.png")), &image);
        }
        previous = Some(image.pixels);
    }
}

pub(crate) fn studio_portrait(sex: Sex, look: Appearance, anchors: [egui::Pos2;2]) -> ColorImage {
    let size = vec2(760., 400.);
    let center = egui::pos2(size.x/2., size.y/2.);
    let out = Context::default().run(Default::default(), |ctx| {
        crate::app::set_line_fish_mode(ctx, true);
        let painter = ctx.layer_painter(egui::LayerId::background())
            .with_clip_rect(Rect::from_center_size(center, size));
        crate::fish_art::inspect_line(&painter, sex, look, center, line_portrait_limit(sex, look, size * 0.94),
            BroodAge::ADULT, Default::default(), 0.);
    });
    let image = super::rasterized(&out, [760,400]);
    if let Some(dir) = std::env::var_os("GUPPY_VOLUME_AUDIT_DIR") {
        let dir = std::path::PathBuf::from(dir);
        std::fs::create_dir_all(&dir).unwrap();
        // A single, unwarped projection with the same two anchor points
        // and scale as the photograph. Preserve room for open ventral fins.
        let overlay = Context::default().run(Default::default(), |ctx| {
            crate::app::set_line_fish_mode(ctx,true);
            let painter = ctx.layer_painter(egui::LayerId::background());
            crate::fish_art::photo_overlay(&painter,sex,look,anchors[0],anchors[1]);
        });
        let height = if sex==Sex::Dam {320.} else {514.};
        let aligned = super::raster_view(&overlay,[2304,1280],Some((egui::pos2(512.,height/2.),2.)));
        save(&dir.join(format!("overlay-{sex:?}.png")), &aligned);
        crate::fish_art::line_motion::studio_export::write(&dir, sex, look);
        save(&dir.join(format!("studio-skin-{sex:?}.png")), &super::skin(&out));
        use crate::fish_art::InspectionAngle;
        for (view, angle) in [
            ("front", InspectionAngle::FRONT),
            ("top", InspectionAngle::TOP),
            ("bottom", InspectionAngle::BOTTOM),
            ("turn", InspectionAngle { yaw: if sex==Sex::Dam {2.53} else {0.64}, elevation: -0.56 }),
            ("left", InspectionAngle::LEFT),
        ] {
            let frame = Context::default().run(Default::default(), |ctx| {
                crate::app::set_line_fish_mode(ctx, true);
                let painter = ctx.layer_painter(egui::LayerId::background())
                    .with_clip_rect(Rect::from_center_size(center, size));
                crate::fish_art::inspect_line(&painter,sex,look,center,
                    line_portrait_limit(sex, look, size * 0.94),BroodAge::ADULT,angle,0.);
            });
            save(&dir.join(format!("studio-{view}-{sex:?}.png")),
                 &super::raster_view(&frame, [1520,800],Some((center,2.))));
        }
        let detail = super::raster_view(&out, [2280, 1200], Some((center, 3.)));
        let faces: usize = super::meshes(&out).into_iter().map(|m| m.indices.len() / 3).sum();
        eprintln!("{sex:?} studio triangles {faces}");
        save(&dir.join(format!("studio-detail-{sex:?}.png")), &detail);
        save(&dir.join(format!("studio-{sex:?}.png")), &image);
    }
    image
}

// Opt-in screenshot of the reference panel, using the exact egui meshes.
pub(crate) fn studio_guides(ctx: &Context, mut out: egui::FullOutput, strain: Strain) {
    use egui::{Shape, TextureId, epaint::{ClippedShape, Primitive}};
    let Some(dir) = std::env::var_os("GUPPY_VOLUME_AUDIT_DIR") else { return };
    let mut image = ColorImage::filled([760, 400], egui::Color32::TRANSPARENT);
    let shapes = std::mem::take(&mut out.shapes);
    // The test rasterizer expects one non-font texture per batch. The font
    // atlas supplies the white texel used by the untextured guide strokes.
    let solid = TextureId::User(1);
    for (id, _) in &mut out.textures_delta.set {
        if *id == TextureId::default() { *id = solid; }
    }
    for prim in ctx.tessellate(shapes, out.pixels_per_point) {
        let Primitive::Mesh(mut mesh) = prim.primitive else { continue };
        if mesh.texture_id == TextureId::default() {
            mesh.texture_id = solid;
        }
        let rect = prim.clip_rect;
        out.shapes = vec![ClippedShape { clip_rect: rect, shape: Shape::mesh(mesh) }];
        let layer = super::raster_view(&out, image.size, Some((egui::pos2(480., 300.), 1.)));
        for (dst, src) in image.pixels.iter_mut().zip(layer.pixels) {
            *dst = dst.blend(src);
        }
    }
    save(&std::path::PathBuf::from(dir).join(format!("guides-{strain:?}.png")), &image);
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
