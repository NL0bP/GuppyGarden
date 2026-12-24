use super::{BroodRoute, ParentAquarium, brood_motion::brood_pose, brood_routes, line_portrait};
use bevy_egui::egui::{
    self, Color32, ColorImage, Context, FullOutput, Mesh, Rect, Shape, TextureId, pos2, vec2,
};
use guppy_garden::{
    Sex,
    lineage::{
        Appearance, CARPET, DorsalForm, GOLD_PEDUNCLE, Genome, HALF_BLACK, MACULATUS, MALINKA, PEARL, STREAKS,
        Strain, TailForm, VAR,
    },
};
use std::sync::Arc;
pub(super) mod audit;
mod growth;
mod translucency;
mod variation;

#[test]
fn cobalt_has_an_indigo_margin_around_a_lighter_blue_caudal_membrane() {
    for sex in [Sex::Dam, Sex::Sire] {
        let look = Genome::founder(Strain::CobaltSail, sex).appearance(sex);
        let atlas = skin(&portrait(&Context::default(), sex, look, 0.));
        let root = super::tail_root(sex);
        let mut margin = [0i32; 3];
        let mut centre = [0i32; 3];
        let mut samples = 0;
        for y in 43..58 {
            let v = y as f32 / 100.;
            let sample = |u| sample_atlas(&atlas, true, u, v).to_srgba_unmultiplied();
            let edge = (0..100).map(|n| root * n as f32 / 100.)
                .find(|&u| sample(u)[3] > 120).unwrap();
            let outer = sample(edge + (root - edge) * 0.07);
            let inner = sample(edge + (root - edge) * 0.47);
            for c in 0..3 {
                margin[c] += i32::from(outer[c]);
                centre[c] += i32::from(inner[c]);
            }
            samples += 1;
        }
        let [r, g, b] = margin.map(|s| s / samples);
        assert!(b > r + 30 && b > g + 24 && centre[1] / samples > g + 38,
            "{sex:?}: rim {r},{g},{b}, centre {:?}", centre.map(|s| s / samples));
    }
}

#[test]
fn tangerine_has_orange_scales_across_the_flank_in_both_sexes() {
    for sex in [Sex::Dam, Sex::Sire] {
        let look = Genome::founder(Strain::ShortfinTangerine, sex).appearance(sex);
        let atlas = skin(&portrait(&Context::default(), sex, look, 0.));
        for along in [0.19, 0.40, 0.63] {
            let root = super::tail_root(sex);
            let u = root + along * (1. - root);
            let (top, bottom) = super::motion::body_section(sex, u);
            let [r,g,b,a] = sample_atlas(&atlas, false, u, top + (bottom - top) * 0.42)
                .to_srgba_unmultiplied();
            assert!(a > 180 && r.saturating_sub(g) > 38 && g.saturating_sub(b) > 32,
                "{sex:?} at {along}: {r},{g},{b},{a}");
        }
    }
}

#[test]
fn blue_grass_portrait_has_a_warm_flank_and_a_translucent_silver_blue_tail() {
    let sex = Sex::Sire;
    let look = Genome::founder(Strain::BlueGrass, sex).appearance(sex);
    let atlas = skin(&portrait(&Context::default(), sex, look, 0.));
    let root = super::tail_root(sex);
    let u = root + 0.46 * (1. - root);
    let (top, bottom) = super::motion::body_section(sex, u);
    let side = |depth| sample_atlas(&atlas, false, u, top + depth * (bottom - top));
    let band = side(0.49);
    let belly = side(0.81);
    assert!(band.r() > band.b().saturating_add(15), "flank {band:?}");
    assert!(belly.r() > band.r().saturating_add(40), "belly {belly:?}, flank {band:?}");
    let mut samples = 0;
    let mut translucent = 0;
    let mut saturated = 0;
    for y in 30..71 {
        for x in 10..25 {
            let [r, _, b, a] = sample_atlas(&atlas, true, x as f32 / 100., y as f32 / 100.)
                .to_srgba_unmultiplied();
            if a > 80 {
                samples += 1;
                translucent += usize::from(a < 220);
                saturated += usize::from(b.saturating_sub(r) > 90);
            }
        }
    }
    assert!(samples > 200 && translucent > samples / 3 && saturated < samples / 20,
        "{samples} samples, {translucent} translucent, {saturated} saturated");
}

#[test]
fn all_grass_forms_and_metal_head_render_at_inspection_size_for_both_sexes() {
    use super::line_skin::{ATLAS_HEIGHT, ATLAS_WIDTH};
    for sex in [Sex::Dam, Sex::Sire] {
        let ctx = Context::default();
        let mut colours = Vec::new();
        for strain in [Strain::BlueGrass, Strain::RedGrass, Strain::SmoothBlue, Strain::MoscowFiligree] {
            let look = Genome::founder(strain, sex).appearance(sex);
            let out = ctx.run(Default::default(), |ctx| {
                line_portrait(&ctx.layer_painter(egui::LayerId::background()), sex, look,
                    pos2(350., 200.), 250., 0.);
            });
            let atlas = skin(&out);
            let w = (atlas.width() as f32 / ATLAS_WIDTH).round() as usize;
            let h = (atlas.height() as f32 / ATLAS_HEIGHT).round() as usize;
            let mut tint = 0i64;
            let mut count = 0;
            for y in h / 3..2 * h / 3 {
                for x in w + w / 16..w + w / 7 {
                    let [r, _, b, a] = atlas[(x, y)].to_srgba_unmultiplied();
                    if a > 70 {
                        tint += i64::from(r) - i64::from(b);
                        count += 1;
                    }
                }
            }
            assert!(count > 100, "{strain:?} {sex:?}");
            colours.push(tint / count);
        }
        assert!(colours[0] < 0 && colours[1] > 0 && colours[2] < 0, "{sex:?} {colours:?}");
    }
}

#[test]
fn a_newborn_meets_the_photographed_vent_for_either_female_renderer() {
    use super::{
        BirthMother,
        line_skin::{ATLAS_HEIGHT, ATLAS_WIDTH},
        motion::body_section,
    };
    let ctx = Context::default();
    let rect = Rect::from_min_size(pos2(0., 0.), vec2(530., 220.));
    let dam = guppy_garden::Garden::new().parent(Sex::Dam);
    let deep = Appearance {
        body_depth_pct: 42,
        tail_length: 90,
        ..stock()
    };
    for (mother, atlas) in [
        (
            BirthMother::Stock(dam, guppy_garden::BodyColor::Blond),
            vec2(1., 1.),
        ),
        (BirthMother::Line(deep), vec2(ATLAS_WIDTH, ATLAS_HEIGHT)),
    ] {
        let source = pos2(0.45 / atlas.x, body_section(Sex::Dam, 0.45).1 / atlas.y);
        for (size, time, target, remaining) in [(50., 0.5, pos2(152., 65.), 1.), (120., 3.4, pos2(295., 120.), 0.3)] {
            let out = ctx.run(Default::default(), |ctx| {
                let painter = ctx
                    .layer_painter(egui::LayerId::background())
                    .with_clip_rect(rect);
                mother.paint(&painter, target, size, time, remaining);
            });
            let vertex = meshes(&out)
                .flat_map(|m| &m.vertices)
                .find(|v| v.uv.distance(source) < 0.0001)
                .expect("lower edge ahead of the anal fin");
            assert!(vertex.pos.distance(target) < 0.05);
        }
    }
}

fn stock() -> Appearance {
    Appearance {
        body_contour: None,
        fin_ray_bends: Default::default(),
        show_reference: false,
        fin_folds: Default::default(),
        grass: None,
        body: [122, 131, 139],
        head_color: None,
        body_accent: None,
        half_black_strength: 255,
        cover_pigments: Default::default(),
        line_pigments: Default::default(),
        caudal_cobra_strength: 255,
        albino_caudal_print: None,
        silverado_red: false,
        fin: [76, 160, 150],
        tail_color: None,
        fin_accent: None,
        dorsal: None,
        anal_color: None,
        pelvic_color: None,
        dorsal_tint: 0,
        flank_spot: None,
        extended_dimensions: Default::default(),
        fin_contours: [None; 5],
        fin_rays: Default::default(),
        spots: [None; 6],
        pectoral: None,
        lower_ribbon_pct: [0, 0],
        narrow_dumbo_copies: 0,
        ornaments: 0,
        tail_form: TailForm::Triangle,
        dorsal_form: DorsalForm::Natural,
        tail_length: 62,
        tail_length_delta: 0,
        tail_angle: 68,
        tail_edge: 0,
        tail_quality: 90,
        tail_notch: None,
        blond: false,
        body_length_mm: 28,
        body_depth_pct: 22,
        head_length_pct: 100,
        head_depth_pct: 100,
        head_width_pct: 100,
        body_width_pct: 100,
        peduncle_pct: 100,
        anal_spread_pct: 100,
        pectoral_spread_pct: 100,
        pelvic_spread_pct: 100,
        dorsal_height_pct: 13,
        dorsal_length_pct: 28,
        anal_scale_pct: 100,
        pectoral_scale_pct: 100,
        pelvic_scale_pct: 100,
    }
}

#[test]
fn edited_pectoral_and_pelvic_scales_change_only_the_free_fin_geometry() {
    let base = stock();
    for (sex, field, edited) in [
        (Sex::Dam, "pectoral dam", Appearance { pectoral_scale_pct: 180, ..base }),
        (Sex::Sire, "pectoral sire", Appearance { pectoral_scale_pct: 180, ..base }),
        (Sex::Dam, "pelvic dam", Appearance { pelvic_scale_pct: 180, ..base }),
        (Sex::Sire, "pelvic sire", Appearance { pelvic_scale_pct: 180, ..base }),
    ] {
        let standard = portrait(&Context::default(), sex, base, 0.);
        let changed = portrait(&Context::default(), sex, edited, 0.);
        let positions = |out: &FullOutput| meshes(out).flat_map(|m| &m.vertices).map(|v| v.pos).collect::<Vec<_>>();
        let a = positions(&standard);
        let b = positions(&changed);
        let differences = a.iter().zip(&b).filter(|(a, b)| a.distance(**b) > 0.0001).count();
        assert!(differences > 10, "{field} fin did not respond to its scale ({differences} changed vertices)");
    }
}

#[test]
fn edited_anal_scale_changes_the_free_edge_without_changing_the_body() {
    let base = stock();
    for sex in [Sex::Dam, Sex::Sire] {
        let normal = portrait(&Context::default(), sex, base, 0.);
        let large = portrait(&Context::default(), sex, Appearance { anal_scale_pct: 180, ..base }, 0.);
        let positions = |out: &FullOutput| meshes(out).flat_map(|m| &m.vertices).map(|v| v.pos).collect::<Vec<_>>();
        let a = positions(&normal);
        let b = positions(&large);
        let differences = a.iter().zip(&b).filter(|(a, b)| a.distance(**b) > 0.0001).count();
        assert!(differences >= 10 && differences < 24, "{sex:?} anal scale changed {differences} vertices; expected only the sampled free edge");
    }
}

#[test]
fn maternal_comparison_changes_the_lower_flank_and_keeps_the_same_head_and_tail() {
    use super::{line_skin::{ATLAS_HEIGHT, ATLAS_WIDTH}, motion::body_section};
    let ctx = Context::default();
    let rect = Rect::from_min_size(pos2(0., 0.), vec2(600., 250.));
    let frames = [0., 2., 4.].map(|week| {
        ctx.run(Default::default(), |ctx| {
            let p = ctx.layer_painter(egui::LayerId::background()).with_clip_rect(rect);
            super::maternal_portrait(&p, stock(), rect.center(), 200., 1.2, week);
        })
    });
    let vertex = |frame: &FullOutput, u, v| {
        let at = pos2(u / ATLAS_WIDTH, v / ATLAS_HEIGHT);
        meshes(frame).flat_map(|m| &m.vertices)
            .find(|vert| vert.uv.distance(at) < 0.0001).unwrap().pos
    };
    let belly = frames.each_ref().map(|f| vertex(f, 0.55, body_section(Sex::Dam, 0.55).1));
    assert!(belly[1].y - belly[0].y > 2. && belly[2].y - belly[1].y > 2.);
    for u in [0.25, 0.55, 0.94] {
        let back = body_section(Sex::Dam, u).0;
        assert!(vertex(&frames[0], u, back).distance(vertex(&frames[2], u, back)) < 0.01);
    }
}

#[test]
fn pitching_a_brood_fish_rotates_the_mesh_without_stretching_it() {
    use super::{LineView, Pose, draw_line};

    let rect = Rect::from_min_size(pos2(0., 0.), vec2(620., 360.));
    let ctx = Context::default();
    for yaw in [0.25, std::f32::consts::PI - 0.25] {
        let [flat, pitched] = [0., 0.44].map(|pitch| {
            let out = ctx.run(Default::default(), |ctx| {
                let painter = ctx
                    .layer_painter(egui::LayerId::background())
                    .with_clip_rect(rect);
                let mut pose = Pose::portrait(rect.center(), 75., 1., 0.7);
                pose.pitch = pitch;
                pose.yaw = yaw;
                draw_line(
                    &painter,
                    Sex::Sire,
                    stock(),
                    pose,
                    LineView::Brood {
                        depth: 0.25,
                        dense: false,
                        effort: 0.5,
                        mouth_target: None,
                        display: 0.,
                    },
                );
            });
            meshes(&out)
                .next()
                .unwrap()
                .vertices
                .iter()
                .map(|v| v.pos)
                .collect::<Vec<_>>()
        });
        assert_eq!(flat.len(), pitched.len());
        let angle = 0.44 * yaw.cos();
        let rotate = egui::emath::Rot2::from_angle(angle);
        for (level, inclined) in flat.iter().zip(&pitched) {
            let expected = rect.center() + rotate * (*level - rect.center());
            assert!(expected.distance(*inclined) < 0.001);
        }
    }
}

#[test]
fn a_displaying_male_spreads_the_tail_and_lifts_the_dorsal_membrane() {
    let rect = Rect::from_min_size(pos2(0., 0.), vec2(500., 260.));
    let ctx = Context::default();
    let [rest, display] = [0., 1.].map(|display| {
        let out = ctx.run(Default::default(), |ctx| {
            super::draw_line(
                &ctx.layer_painter(egui::LayerId::background())
                    .with_clip_rect(rect),
                Sex::Sire,
                stock(),
                super::Pose::portrait(rect.center(), 90., 1., 0.7),
                super::LineView::Brood {
                    depth: 0.34,
                    dense: false,
                    effort: 0.6,
                    mouth_target: None,
                    display,
                },
            );
        });
        let mesh = meshes(&out).next().unwrap();
        let mut tail = Rect::NOTHING;
        let mut dorsal = Rect::NOTHING;
        for v in &mesh.vertices {
            if v.uv.x > 1. / super::line_skin::ATLAS_WIDTH {
                tail.extend_with(v.pos);
            }
            if v.uv.y > 1. / super::line_skin::ATLAS_HEIGHT {
                dorsal.extend_with(v.pos);
            }
        }
        [tail.height(), dorsal.height()]
    });
    for (opened, folded) in display.into_iter().zip(rest) {
        assert!(
            opened > 1.10 * folded,
            "fin grew only from {folded:.1} to {opened:.1} px"
        );
    }
}

#[test]
fn hovering_animates_attached_pectoral_rays_and_the_free_dorsal_edge_at_a_fixed_tail_phase() {
    use super::{
        LineView, Pose, draw_line,
        line_skin::{ATLAS_HEIGHT, ATLAS_WIDTH, dorsal_base},
    };
    let ctx = Context::default();
    let rect = Rect::from_min_size(pos2(0., 0.), vec2(660., 390.));
    for sex in [Sex::Dam, Sex::Sire] {
        for yaw in [0.18, 1.48, 2.96] {
            let frames = [0., 1.6, 3.2, 4.8].map(|phase| {
                let out = ctx.run(Default::default(), |ctx| {
                    let p = ctx
                        .layer_painter(egui::LayerId::background())
                        .with_clip_rect(rect);
                    let mut pose = Pose::portrait(rect.center(), 125., 1., 0.4);
                    pose.yaw = yaw;
                    pose.fin_phase = phase;
                    draw_line(
                        &p,
                        sex,
                        stock(),
                        pose,
                        LineView::Brood {
                            depth: 0.25,
                            dense: false,
                            effort: 0.12,
                            mouth_target: None,
                            display: 0.,
                        },
                    );
                });
                meshes(&out).next().unwrap().vertices.clone()
            });
            let mut moving_tips = 0;
            let mut fixed_roots = 0;
            let mut dorsal_travel = 0_f32;
            let mut anal_travel = 0_f32;
            for (i, v) in frames[0].iter().enumerate() {
                let u = v.uv.x * ATLAS_WIDTH;
                let y = v.uv.y * ATLAS_HEIGHT;
                let displacement = frames
                    .iter()
                    .map(|f| f[i].pos.distance(v.pos))
                    .fold(0., f32::max);
                if (0.011..0.135).contains(&y) {
                    if (u - 0.795).abs() < 0.0001 {
                        assert!(displacement < 0.001);
                        fixed_roots += 1;
                    } else if (u - 0.955).abs() < 0.0001 && displacement > 1.8 {
                        moving_tips += 1;
                    }
                }
                if y > 1. {
                    let free = 1. - (y - 1.) / (dorsal_base(sex, u) + 0.012);
                    if free.abs() < 0.0001 {
                        assert!(displacement < 0.001);
                    }
                    if (0.33..0.70).contains(&free) {
                        dorsal_travel = dorsal_travel.max(displacement);
                    }
                }
                if u > 0.91 && (0.38..0.58).contains(&y) {
                    assert!(displacement < 0.001);
                }
                let anal_u = if sex == Sex::Sire { 0.55 } else { 0.35 };
                if (u - anal_u).abs() < 0.001 {
                    let bottom = super::motion::body_section(sex, u).1;
                    if (y - bottom).abs() < 0.001 { assert!(displacement < 0.001); }
                    // Female fan rows follow the rounded edge. Track the first
                    // free vertex rather than assuming a constant row height.
                    if y > bottom + 0.05 && y < 1. - 0.001 {
                        anal_travel = anal_travel.max(displacement);
                    }
                }
            }
            assert_eq!(fixed_roots, 20, "both pectoral insertions");
            assert!(anal_travel > 0.1, "{sex:?} yaw {yaw}: stationary anal fin");
            assert!(
                moving_tips >= 14,
                "{sex:?} yaw {yaw}: {moving_tips} moving rays"
            );
            assert!(
                dorsal_travel > 0.2,
                "{sex:?} yaw {yaw}: dorsal travel {dorsal_travel}"
            );
        }
    }
}

#[test]
fn the_tail_lags_the_head_on_both_left_and_right_turns() {
    let center = pos2(200., 120.);
    let trails = [-2.5, 0., 2.5].map(|turn| {
        let mut pose = super::Pose::portrait(center, 100., 1., 0.);
        pose.turn_speed = turn;
        let spine = super::motion::Spine::new(&pose, 0., 0.28, 0.);
        assert_eq!(spine.sample(1.).0, vec2(0.5, 0.));
        spine.sample(0.).0.y
    });
    assert!(trails[0] < -0.15 && trails[2] > 0.15);
    assert!(trails[1].abs() < 0.001 && (trails[0] + trails[2]).abs() < 0.001);
}

#[test]
fn brood_swimming_alternates_tail_strokes_and_glides_and_turns_along_depth() {
    let water = Rect::from_min_size(pos2(0., 0.), vec2(1180., 680.));
    let mut route = BroodRoute::cruising(372);
    let (mut previous, mut previous_depth, _) = brood_pose(water, 43., &mut route, 0.);
    let (mut slowest, mut fastest) = (f32::INFINITY, 0_f32);
    let (mut aligned, mut angled) = (0, 0);
    for frame in 1..=1800 {
        let (pose, depth, _) = brood_pose(water, 43., &mut route, frame as f32 / 30.);
        let cadence = 30. * (pose.beat - previous.beat);
        slowest = slowest.min(cadence);
        fastest = fastest.max(cadence);
        if pose.yaw.sin().abs() > 0.75 && (depth - previous_depth).abs() > 0.002 {
            angled += 1;
            aligned += u32::from((depth - previous_depth) * pose.yaw.sin() < 0.);
        }
        previous = pose;
        previous_depth = depth;
    }
    assert!(
        fastest > slowest * 1.4,
        "tail stroke rates {slowest:.2} to {fastest:.2}"
    );
    assert!(
        angled > 24 && aligned * 10 > angled * 8,
        "{aligned}/{angled} turns followed the direction of travel"
    );
}

#[test]
fn each_brood_fish_turns_inside_the_tank_and_swims_legs_of_different_lengths() {
    let water = Rect::from_min_size(pos2(0., 0.), vec2(1180., 680.));
    for id in [4, 37, 84, 129] {
        let mut route = BroodRoute::cruising(id);
        let mut last_heading = true;
        let mut last_turn = None;
        let mut shortest = 1.;
        let mut longest = 0.;
        let mut interior_turns = 0;
        for frame in 0..=3600 {
            let (pose, _, _) = brood_pose(water, 43., &mut route, frame as f32 / 20.);
            let direction = pose.yaw.cos();
            let heading = if direction.abs() > 0.001 {
                direction.is_sign_positive()
            } else {
                last_heading
            };
            if frame != 0 && heading != last_heading {
                let x = (pose.center.x - water.left()) / water.width();
                interior_turns += u32::from((0.2..0.8).contains(&x));
                if let Some(previous) = last_turn {
                    let length = f32::abs(x - previous);
                    shortest = f32::min(shortest, length);
                    longest = f32::max(longest, length);
                }
                last_turn = Some(x);
            }
            last_heading = heading;
        }
        assert!(
            interior_turns >= 3,
            "fish {id} turned inside the tank {interior_turns} times"
        );
        assert!(
            shortest < 0.25 && longest > 0.38,
            "fish {id}: {shortest:.2} to {longest:.2}"
        );
    }
}

#[test]
fn brood_has_visible_foreground_and_background_fish_at_the_same_time() {
    use rand::{SeedableRng, rngs::StdRng};
    let water = Rect::from_min_size(pos2(0., 0.), vec2(1180., 680.));
    let mut closest = 0_f32;
    let mut farthest = f32::INFINITY;
    let mut routes = brood_routes(24, 3., &mut StdRng::seed_from_u64(531));
    for route in &mut routes {
        let (pose, depth, _) = brood_pose(water, 43., route, 3.);
        assert!((0.0..=1.0).contains(&depth));
        closest = closest.max(pose.size);
        farthest = farthest.min(pose.size);
    }
    assert!(
        closest / farthest > 2.2,
        "foreground {closest:.1}, background {farthest:.1}"
    );
}

#[test]
fn brood_fish_swim_across_the_aquarium_and_change_depth() {
    let water = Rect::from_min_size(pos2(0., 0.), vec2(1180., 680.));
    let mut whole_brood = Rect::NOTHING;
    for id in [4, 37, 84, 129] {
        let mut route = BroodRoute::cruising(id);
        let mut extent = Rect::NOTHING;
        let mut sizes = (f32::INFINITY, 0_f32);
        for frame in 0..=2160 {
            let (pose, _, _) = brood_pose(water, 43., &mut route, frame as f32 / 6.);
            assert!(water.contains(pose.center));
            extent.extend_with(pose.center);
            sizes.0 = sizes.0.min(pose.size);
            sizes.1 = sizes.1.max(pose.size);
        }
        assert!(extent.width() > 0.48 * water.width(), "{id}: {extent:?}");
        assert!(extent.height() > 0.48 * water.height(), "{id}: {extent:?}");
        assert!(sizes.1 - sizes.0 > 8., "{id}: {sizes:?}");
        whole_brood = whole_brood.union(extent);
    }
    assert!(
        whole_brood.width() > 0.83 * water.width() && whole_brood.height() > 0.63 * water.height(),
        "{whole_brood:?}"
    );
}

#[test]
fn brood_fish_cruise_at_individual_speeds_and_do_not_jump_on_turns() {
    let water = Rect::from_min_size(pos2(0., 0.), vec2(1180., 680.));
    let mut slowest = f32::INFINITY;
    let mut fastest = 0_f32;
    for id in [4, 9, 20, 37, 84, 129] {
        let mut route = BroodRoute::cruising(id);
        let mut previous = brood_pose(water, 43., &mut route, 0.).0.center.x;
        let mut cruising = 0_f32;
        for frame in 1..=1200 {
            let (pose, _, _) = brood_pose(water, 43., &mut route, frame as f32 / 20.);
            let speed = 20. * (pose.center.x - previous).abs() / water.width();
            assert!(speed <= 0.156, "fish {id} jumped at frame {frame}");
            cruising = cruising.max(speed);
            previous = pose.center.x;
        }
        slowest = slowest.min(cruising);
        fastest = fastest.max(cruising);
    }
    assert!(
        fastest > slowest * 1.35,
        "cruise speed {slowest:.3} to {fastest:.3}"
    );
}

fn portrait(ctx: &Context, sex: Sex, look: Appearance, time: f32) -> FullOutput {
    ctx.run(Default::default(), |ctx| {
        line_portrait(
            &ctx.layer_painter(egui::LayerId::background()),
            sex,
            look,
            pos2(140., 105.),
            100.,
            time,
        );
    })
}

fn meshes(out: &FullOutput) -> impl Iterator<Item = &Mesh> {
    out.shapes.iter().filter_map(|s| match &s.shape {
        Shape::Mesh(m) if m.texture_id != TextureId::default() => Some(m.as_ref()),
        _ => None,
    })
}

fn skin(out: &FullOutput) -> Arc<ColorImage> {
    let id = meshes(out).next().unwrap().texture_id;
    let delta = &out
        .textures_delta
        .set
        .iter()
        .find(|(texture, _)| *texture == id)
        .unwrap()
        .1;
    let egui::ImageData::Color(image) = &delta.image;
    image.clone()
}

// UVs here are measured on the male and female source photographs. The separate strip to
// the right holds the caudal membrane, which gets its own ray silhouette in the mesh.
fn sample_atlas(image: &ColorImage, tail: bool, u: f32, v: f32) -> Color32 {
    let base = if tail { 1. } else { 0. };
    let x = ((u + base) * image.width() as f32 / 1.5) as usize;
    let photo_height = (image.height() * 2).div_ceil(3);
    let y = (v * photo_height as f32) as usize;
    let body = image[(x, y)];
    if !tail && y + photo_height < image.height() {
        let dorsal = image[(x, y + photo_height)];
        if dorsal.a() > body.a() {
            return dorsal;
        }
    }
    body
}

fn rgb_gap(a: Color32, b: Color32) -> i32 {
    (i32::from(a.r()) - i32::from(b.r())).abs()
        + (i32::from(a.g()) - i32::from(b.g())).abs()
        + (i32::from(a.b()) - i32::from(b.b())).abs()
}

#[test]
fn video_patterns_colour_both_fins_and_the_separate_dorsal_dye_stays_on_its_membrane() {
    use guppy_garden::lineage::{BOLD_RAYS, DARK_RIM, FIN_SPOTS, FINE_LACE};

    let differences = |a: &ColorImage, b: &ColorImage| {
        let mut counts = [0; 3];
        let photo_width = (a.width() * 2).div_ceil(3);
        let photo_height = (a.height() * 2).div_ceil(3);
        for (i, (&original, &painted)) in a.pixels.iter().zip(&b.pixels).enumerate() {
            if original.a() > 65 && rgb_gap(original, painted) > 24 {
                let area = if i / a.width() >= photo_height {
                    2
                } else if i % a.width() >= photo_width {
                    1
                } else {
                    0
                };
                counts[area] += 1;
            }
        }
        counts
    };
    for sex in [Sex::Sire, Sex::Dam] {
        for strain in [
            Strain::CobaltSail,
            Strain::SpottedTurquoise,
            Strain::AmberDorsalZebra,
        ] {
            let look = Genome::founder(strain, sex).appearance(sex);
            let bare = Appearance {
                ornaments: look.ornaments & !(FINE_LACE | FIN_SPOTS | BOLD_RAYS | DARK_RIM),
                ..look
            };
            let ctx = Context::default();
            let actual = skin(&portrait(&ctx, sex, look, 0.));
            let unmarked = skin(&portrait(&ctx, sex, bare, 0.));
            let [flank, tail, dorsal] = differences(&actual, &unmarked);
            assert!(
                flank > 15 && tail > 80 && dorsal > 20,
                "{strain:?} {sex:?}: {flank} {tail} {dorsal}"
            );
            if look.dorsal.is_some() {
                let shared = skin(&portrait(
                    &ctx,
                    sex,
                    Appearance {
                        dorsal: None,
                        ..look
                    },
                    0.,
                ));
                let [flank, tail, dorsal] = differences(&actual, &shared);
                assert_eq!([flank, tail], [0, 0]);
                assert!(dorsal > 45);
            }
        }
    }
}

#[test]
fn line_marks_follow_the_caudal_membrane_dorsal_fin_and_rear_flank_of_each_sex() {
    for sex in [Sex::Sire, Sex::Dam] {
        let root = if sex == Sex::Sire { 0.405 } else { 0.203 };
        let bare = skin(&portrait(&Context::default(), sex, stock(), 0.));
        for mark in [
            PEARL,
            CARPET,
            VAR,
            MACULATUS,
            MALINKA,
            HALF_BLACK,
            GOLD_PEDUNCLE,
            STREAKS,
        ] {
            let marked = skin(&portrait(
                &Context::default(),
                sex,
                Appearance {
                    ornaments: mark,
                    ..stock()
                },
                0.,
            ));
            let mut changed = 0;
            for v in 0..100 {
                let v = (v as f32 + 0.5) / 100.;
                for u in 0..100 {
                    let u = (u as f32 + 0.5) / 100.;
                    for tail in [false, true] {
                        if tail && u >= 0.48 {
                            continue;
                        }
                        let base = sample_atlas(&bare, tail, u, v);
                        if base.a() < 55 || rgb_gap(base, sample_atlas(&marked, tail, u, v)) <= 18 {
                            continue;
                        }
                        let allowed = match mark {
                            CARPET | VAR | MALINKA | STREAKS => tail && u <= root + 0.02,
                            MACULATUS if sex == Sex::Sire => {
                                !tail && (0.31..0.69).contains(&u) && v < 0.41
                            }
                            MACULATUS => !tail && (0.30..0.51).contains(&u) && v < 0.35,
                            HALF_BLACK => {
                                !tail && (root - 0.06..root + (1. - root) * 0.61).contains(&u)
                            }
                            GOLD_PEDUNCLE => {
                                !tail && (root - 0.06..root + (1. - root) * 0.30).contains(&u)
                            }
                            _ => !tail && u >= root - 0.06 && u < 0.88,
                        };
                        assert!(
                            allowed,
                            "{sex:?} mark {mark} escaped onto another region at {u:.2}, {v:.2}, tail={tail}"
                        );
                        changed += 1;
                    }
                }
            }
            assert!(
                changed >= 10,
                "{sex:?} mark {mark} changed only {changed} samples"
            );
        }
    }
}

#[test]
fn the_gulfstream_sons_show_both_blue_and_gold_in_the_caudal_over_water() {
    use rand::{SeedableRng, rngs::StdRng};
    let mut rng = StdRng::seed_from_u64(2005);
    let mother = Genome::founder(Strain::MoscowBlue, Sex::Dam);
    let father = Genome::founder(Strain::YellowPearl, Sex::Sire);
    let son = Genome::offspring(mother, father, Sex::Sire, &mut rng);
    let image = skin(&portrait(
        &Context::default(),
        Sex::Sire,
        son.appearance(Sex::Sire),
        0.,
    ));
    let (mut blue, mut gold, mut opaque) = (0, 0, 0);
    for y in 15..86 {
        for x in 3..37 {
            let pixel = sample_atlas(&image, true, x as f32 / 100., y as f32 / 100.);
            if pixel.a() < 135 {
                continue;
            }
            opaque += 1;
            let water = [23, 73, 80];
            let [r, g, b] = std::array::from_fn(|i| {
                i32::from([pixel.r(), pixel.g(), pixel.b()][i])
                    + water[i] * i32::from(255 - pixel.a()) / 255
            });
            blue += usize::from(b - r > 30 && b - g > 18);
            gold += usize::from(r - b > 50 && g - b > 32 && r > 112);
        }
    }
    assert!(
        opaque > 500 && blue > opaque / 12 && gold > opaque / 12,
        "blue {blue}, gold {gold}, visible membrane {opaque}"
    );
}

#[test]
fn a_gulfstream_son_keeps_a_bright_blue_flank_and_gold_at_the_tail_base() {
    use rand::{SeedableRng, rngs::StdRng};
    let mut rng = StdRng::seed_from_u64(2005);
    let mother = Genome::founder(Strain::MoscowBlue, Sex::Dam);
    let father = Genome::founder(Strain::YellowPearl, Sex::Sire);
    let son = Genome::offspring(mother, father, Sex::Sire, &mut rng);
    let img = skin(&portrait(
        &Context::default(),
        Sex::Sire,
        son.appearance(Sex::Sire),
        0.,
    ));
    let mut blue = 0;
    let mut gold = 0;
    for y in 42..58 {
        for x in 43..81 {
            let color = sample_atlas(&img, false, x as f32 / 100., y as f32 / 100.);
            if color.a() < 220 {
                continue;
            }
            blue += usize::from(color.b().saturating_sub(color.r()) > 55 && color.b() > 150);
            gold += usize::from(color.r().saturating_sub(color.b()) > 75 && color.g() > 130);
        }
    }
    assert!(blue > 25 && gold > 10, "blue {blue}, gold {gold}");
}

#[test]
fn same_pearl_pattern_shows_three_backgrounds_and_keeps_the_photographic_eye_and_tail_rays() {
    for (sex, u, v) in [(Sex::Sire, 0.926, 0.477), (Sex::Dam, 0.916, 0.453)] {
        let plates = [[119, 129, 139], [228, 215, 113], [213, 151, 66]].map(|body| {
            skin(&portrait(
                &Context::default(),
                sex,
                Appearance {
                    body,
                    ornaments: PEARL,
                    ..stock()
                },
                0.,
            ))
        });
        let eye = sample_atlas(&plates[0], false, u, v);
        assert!(
            eye.r() < 55 && eye.g() < 55 && eye.a() > 240,
            "{sex:?} pupil {eye:?}"
        );
        for (a, b) in [(0, 1), (1, 2), (0, 2)] {
            assert_eq!(eye, sample_atlas(&plates[b], false, u, v));
            let mut distance = 0;
            for x in 54..77 {
                for y in 44..56 {
                    distance += rgb_gap(
                        sample_atlas(&plates[a], false, x as f32 / 100., y as f32 / 100.),
                        sample_atlas(&plates[b], false, x as f32 / 100., y as f32 / 100.),
                    );
                }
            }
            assert!(
                distance / (23 * 12) > 35,
                "{sex:?} two backgrounds look identical"
            );
            assert_eq!(
                sample_atlas(&plates[a], true, 0.12, 0.50),
                sample_atlas(&plates[b], true, 0.12, 0.50)
            );
        }
        let rays: Vec<_> = (24..76)
            .map(|y| sample_atlas(&plates[0], true, 0.09, y as f32 / 100.).g())
            .collect();
        assert!(
            rays.iter().max().unwrap() - rays.iter().min().unwrap() > 18,
            "{sex:?} tail rays: {rays:?}"
        );
    }
}

#[test]
fn khoo_fans_have_separate_spots_with_a_clearer_female_base() {
    for sex in [Sex::Sire, Sex::Dam] {
        let look = Genome::founder(Strain::Variegated, sex).appearance(sex);
        let clear = Appearance { ornaments: look.ornaments & !VAR, ..look };
        let marked = skin(&portrait(&Context::default(), sex, look, 0.));
        let plain = skin(&portrait(&Context::default(), sex, clear, 0.));
        let root = super::tail_root(sex);
        let (mut dots, mut web, mut near_base) = (0, 0, 0);
        for x in 1..81 {
            let reach = x as f32 / 82.;
            for y in 8..92 {
                let at = |img| sample_atlas(img, true, root * (1. - reach), y as f32 / 100.);
                let before = at(&plain);
                if before.a() < 88 { continue; }
                web += 1;
                if before.g().saturating_sub(at(&marked).g()) > 17 {
                    dots += 1;
                    if reach < 0.20 { near_base += 1; }
                }
            }
        }
        assert!(dots > web / 90 && dots < web / 3, "{sex:?}: {dots} marked pixels across {web} web pixels");
        if sex == Sex::Dam { assert_eq!(near_base, 0); }
    }
}

#[test]
fn caudal_carpet_and_var_have_different_dark_fields_and_malinka_has_red_specks() {
    let images = [0, CARPET, VAR, MALINKA].map(|ornaments| {
        skin(&portrait(
            &Context::default(),
            Sex::Sire,
            Appearance {
                ornaments,
                ..stock()
            },
            0.,
        ))
    });
    let (mut only_carpet, mut only_var, mut red, mut membrane) = (0, 0, 0, 0);
    for y in 15..85 {
        for x in 2..36 {
            let (u, v) = (x as f32 / 100., y as f32 / 100.);
            let [base, carpet, var, raspberry] =
                images.each_ref().map(|im| sample_atlas(im, true, u, v));
            if base.a() < 125 {
                continue;
            }
            membrane += 1;
            let carpet = base.g().saturating_sub(carpet.g()) > 24;
            let var = base.g().saturating_sub(var.g()) > 24;
            only_carpet += usize::from(carpet && !var);
            only_var += usize::from(var && !carpet);
            red += usize::from(
                raspberry.r().saturating_sub(raspberry.g()) > 43
                    && raspberry.r().saturating_sub(raspberry.b()) > 25,
            );
        }
    }
    assert!(
        only_carpet > membrane / 12 && only_var > membrane / 12,
        "carpet/var exclusive patches: {only_carpet}/{only_var} in {membrane}"
    );
    assert!(
        (membrane / 40..membrane / 3).contains(&red),
        "{red} red specks in {membrane} samples"
    );
}

// Exercises the textured triangles actually sent to egui, including transparent areas of the photographs.
fn raster(sex: Sex, look: Appearance) -> ColorImage {
    let out = portrait(&Context::default(), sex, look, 0.);
    rasterized(&out, [280, 210])
}

pub(super) fn rasterized(out: &FullOutput, size: [usize; 2]) -> ColorImage {
    raster_view(out, size, None)
}

// Inspect the original triangles at larger scale using the skin's linear
// filtering. Keep the existing point samples for pixel-level regression tests.
fn raster_view(out: &FullOutput, size: [usize; 2], zoom: Option<(egui::Pos2, f32)>) -> ColorImage {
    let source = skin(out);
    let mut img = ColorImage::filled(size, Color32::TRANSPARENT);
    for mesh in meshes(out) {
        for tri in mesh.triangles() {
            let [a, b, c] = tri.map(|idx| {
                let mut vertex = mesh.vertices[idx as usize];
                if let Some((centre, scale)) = zoom {
                    vertex.pos = pos2(size[0] as f32 * 0.5, size[1] as f32 * 0.5)
                        + (vertex.pos - centre) * scale;
                }
                vertex
            });
            let bounds = Rect::from_points(&[a.pos, b.pos, c.pos]);
            let cross = |a: egui::Vec2, b: egui::Vec2| a.x * b.y - a.y * b.x;
            let den = cross(b.pos - a.pos, c.pos - a.pos);
            if den.abs() < 0.0001 {
                continue;
            }
            for y in bounds.min.y.max(0.).floor() as usize
                ..(bounds.max.y.ceil() as usize).min(img.height())
            {
                for x in bounds.min.x.max(0.).floor() as usize
                    ..(bounds.max.x.ceil() as usize).min(img.width())
                {
                    let p = pos2(x as f32 + 0.5, y as f32 + 0.5);
                    let s = cross(b.pos - p, c.pos - p) / den;
                    let t = cross(c.pos - p, a.pos - p) / den;
                    if s.min(t).min(1. - s - t) < 0. {
                        continue;
                    }
                    let uv =
                        a.uv.to_vec2() * s + b.uv.to_vec2() * t + c.uv.to_vec2() * (1. - s - t);
                    let texel = if zoom.is_some() {
                        let x = (uv.x * source.width() as f32 - 0.5).clamp(0., (source.width() - 1) as f32);
                        let y = (uv.y * source.height() as f32 - 0.5).clamp(0., (source.height() - 1) as f32);
                        let row = |j| source[(x as usize, j)]
                            .lerp_to_gamma(source[(x.ceil() as usize, j)], x.fract());
                        row(y as usize).lerp_to_gamma(row(y.ceil() as usize), y.fract())
                    } else {
                        source[(
                            ((uv.x * source.width() as f32) as usize).min(source.width() - 1),
                            ((uv.y * source.height() as f32) as usize).min(source.height() - 1),
                        )]
                    };
                    let q = 1. - s - t;
                    let tint = [0, 1, 2, 3].map(|i| {
                        (f32::from(a.color[i]) * s + f32::from(b.color[i]) * t
                            + f32::from(c.color[i]) * q).round() as u8
                    });
                    let [r, g, b, alpha] = tint;
                    let lit = texel * Color32::from_rgba_premultiplied(r, g, b, alpha);
                    img[(x, y)] = img[(x, y)].blend(lit);
                }
            }
        }
    }
    img
}

pub(super) fn pixels_below_belly(image: &ColorImage, mut belly: [egui::Pos2; 3]) -> Vec<(usize, usize)> {
    if belly[0].x > belly[2].x {
        belly.reverse();
    }
    let mut visible = Vec::new();
    for pair in belly.windows(2) {
        let [a, b] = [pair[0], pair[1]];
        for x in a.x.ceil() as usize..b.x.ceil() as usize {
            let t = (x as f32 + 0.5 - a.x) / (b.x - a.x);
            let y = egui::lerp(a.y..=b.y, t).ceil() as usize;
            for y in y + 3..y + 23 {
                if image[(x, y)].a() >= 65 {
                    visible.push((x, y));
                }
            }
        }
    }
    visible
}

fn shape_distance(a: &ColorImage, b: &ColorImage) -> usize {
    a.pixels
        .iter()
        .zip(&b.pixels)
        .filter(|(a, b)| (a.a() >= 70) != (b.a() >= 70))
        .count()
}

#[test]
fn all_thirteen_show_forms_have_distinct_side_view_silhouettes() {
    assert_eq!(TailForm::ALL.len(), 13);
    let silhouettes: Vec<_> = TailForm::ALL
        .iter()
        .map(|&form| {
            raster(
                Sex::Sire,
                Appearance {
                    tail_form: form,
                    ..stock()
                },
            )
        })
        .collect();
    for (idx, shape) in silhouettes.iter().enumerate() {
        for (other, prev) in silhouettes[..idx].iter().enumerate() {
            let changed = shape_distance(shape, prev);
            assert!(
                changed > 65,
                "{:?} and {:?} differ in only {changed} silhouette pixels",
                TailForm::ALL[idx],
                TailForm::ALL[other]
            );
        }
    }
}

#[test]
fn selection_changes_length_spread_edge_and_ray_quality_on_the_same_skin() {
    let base = raster(Sex::Sire, stock());
    for (trait_name, variant) in [
        (
            "length",
            Appearance {
                tail_length: 30,
                ..stock()
            },
        ),
        (
            "angle",
            Appearance {
                tail_angle: 36,
                ..stock()
            },
        ),
        (
            "edge",
            Appearance {
                tail_edge: 1,
                ..stock()
            },
        ),
        (
            "quality",
            Appearance {
                tail_quality: 5,
                ..stock()
            },
        ),
    ] {
        let changed = shape_distance(&base, &raster(Sex::Sire, variant));
        assert!(
            changed > 50,
            "{trait_name} changed only {changed} silhouette pixels"
        );
    }
    let dam = raster(Sex::Dam, stock());
    assert!(shape_distance(&base, &dam) > 400);
}

#[test]
fn head_on_turn_closes_and_foreshortens_the_caudal_membrane() {
    let ctx = Context::default();
    for yaw in [std::f32::consts::FRAC_PI_2, -std::f32::consts::FRAC_PI_2] {
        let bounds = |angle| {
            let out = ctx.run(Default::default(), |ctx| {
                let mut pose = super::Pose::portrait(pos2(150., 110.), 100., 1., 0.);
                pose.yaw = angle;
                super::draw_line(
                    &ctx.layer_painter(egui::LayerId::background()),
                    Sex::Sire,
                    Appearance {
                        tail_form: TailForm::Fan,
                        tail_angle: 90,
                        ..stock()
                    },
                    pose,
                    super::LineView::Brood {
                        depth: 0.,
                        dense: false,
                        effort: 0.32,
                        mouth_target: None,
                        display: 0.,
                    },
                );
            });
            let points: Vec<_> = meshes(&out)
                .flat_map(|m| &m.vertices)
                .filter(|v| v.uv.x > 0.67)
                .map(|v| v.pos)
                .collect();
            Rect::from_points(&points)
        };
        let side = bounds(0.);
        let end = bounds(yaw);
        assert!(
            end.height() < side.height() * 0.70 && end.width() < side.width() * 0.75,
            "side caudal {side:?}, head-on {end:?}"
        );
    }
}

#[test]
fn sword_founders_have_a_continuous_visible_blade_between_the_bulb_and_the_tip() {
    use guppy_garden::lineage::Genome;
    for form in [TailForm::UpperSword, TailForm::LowerSword] {
        let image = raster(
            Sex::Sire,
            Genome::form_founder(form, Sex::Sire).appearance(Sex::Sire),
        );
        let side = if form == TailForm::UpperSword {
            35..104
        } else {
            106..176
        };
        let mut blade = 0;
        for x in 67..87 {
            blade += side.clone().filter(|&y| image[(x, y)].a() >= 100).count();
        }
        assert!(
            blade >= 57,
            "{form:?} has only {blade} fin pixels across twenty columns of the distal blade"
        );
    }
}

#[test]
fn broadside_triangle_matches_the_displayed_length_ratio_and_opening_in_both_sexes() {
    let mut measurements = Vec::new();
    for sex in [Sex::Sire, Sex::Dam] {
        for (length, opening) in [(35, 38), (80, 76), (105, 105)] {
            let look = Appearance {
                tail_length: length,
                tail_angle: opening,
                tail_quality: 100,
                ..stock()
            };
            let out = Context::default().run(Default::default(), |ctx| {
                super::inspect_line(&ctx.layer_painter(egui::LayerId::background()), sex, look,
                    pos2(140., 105.), 100., super::BroodAge::ADULT, Default::default(), 0.);
            });
            let mesh = meshes(&out).next().unwrap();
            let ray = |q, tip| super::line_motion::projected_caudal_ray(
                mesh, sex, look, super::BroodAge::ADULT, q, tip,
            );
            let root = ray(0., false);
            let nose = mesh.vertices
                .iter()
                .filter(|v| v.uv.x < 0.67)
                .map(|v| v.pos.x)
                .fold(f32::MIN, f32::max);
            // Rounded shoulders and a rounded peduncle do not coincide with
            // the corners of the membrane's bounding rectangle.
            let percent = 100. * (root.x - ray(0., true).x) / (nose - root.x);
            let upper = (ray(-1., true) - root).normalized();
            let lower = (ray(1., true) - root).normalized();
            let angle = upper.dot(lower).clamp(-1., 1.).acos().to_degrees();
            measurements.push((sex, length, opening, percent, angle));
        }
    }
    assert!(measurements.iter().all(|&(_, l, o, p, a)|
        (p - f32::from(l)).abs() < 7. && (a - f32::from(o)).abs() < 5.), "{measurements:?}");
}

#[test]
fn inspection_and_brood_cards_show_the_entire_wide_tail() {
    let ctx = Context::default();
    for (height, size) in [(64., 63.), (288., 259.)] {
        let rect = Rect::from_min_size(pos2(21., 33.), vec2(size * 3., height));
        let out = ctx.run(Default::default(), |ctx| {
            let p = ctx
                .layer_painter(egui::LayerId::background())
                .with_clip_rect(rect);
            line_portrait(
                &p,
                Sex::Sire,
                Appearance {
                    tail_angle: 116,
                    tail_length: 108,
                    ..stock()
                },
                rect.center(),
                size,
                0.,
            );
        });
        for v in meshes(&out)
            .flat_map(|m| &m.vertices)
            .filter(|v| v.uv.x > 0.67)
        {
            assert!(
                rect.contains(v.pos),
                "tail clipped at {:?} inside {rect:?}",
                v.pos
            );
        }
    }
}

#[test]
fn card_and_aquarium_animate_shared_pigment_and_release_old_skins() {
    let ctx = Context::default();
    let first = portrait(&ctx, Sex::Sire, stock(), 0.);
    let skin_id = meshes(&first).next().unwrap().texture_id;
    let tank = Rect::from_min_size(pos2(3., 14.), vec2(320., 160.));
    let mut aquarium = ParentAquarium::default();
    let swam = ctx.run(Default::default(), |ctx| {
        let p = ctx.layer_painter(egui::LayerId::background());
        for t in [0.1, 2.2, 5.6] {
            aquarium.swim(
                &p,
                tank,
                &[1],
                [(
                    Sex::Sire,
                    Appearance {
                        tail_length: 90,
                        tail_form: TailForm::UpperSword,
                        ..stock()
                    },
                )]
                .into_iter(),
                t,
            );
        }
    });
    let poses: Vec<_> = meshes(&swam).collect();
    assert_eq!(poses.len(), 3);
    assert_ne!(poses[0].vertices, poses[1].vertices);
    assert_ne!(poses[1].vertices, poses[2].vertices);
    assert!(
        poses.iter().all(|m| m.texture_id == skin_id
            && m.is_valid()
            && tank.contains_rect(m.calc_bounds()))
    );
    assert!(swam.textures_delta.set.iter().all(|(id, _)| *id != skin_id));
    let mut freed = 0;
    for value in 1..=150 {
        let out = portrait(
            &ctx,
            Sex::Sire,
            Appearance {
                body: [value, 135, 190],
                ..stock()
            },
            0.,
        );
        freed += out.textures_delta.free.len();
    }
    assert!(
        freed > 12,
        "old fish textures were never released, freed {freed}"
    );
}

#[test]
fn body_length_uses_the_same_image_scale_for_adults_with_different_measurements() {
    for sex in [Sex::Dam, Sex::Sire] {
        let width = |mm| {
            let image = raster(
                sex,
                Appearance {
                    body_length_mm: mm,
                    tail_length: 40,
                    tail_angle: 45,
                    ..stock()
                },
            );
            let xs: Vec<_> = (0..image.width())
                .filter(|&x| (0..image.height()).any(|y| image[(x, y)].a() > 90))
                .collect();
            (xs.last().unwrap() - xs[0]) as f32
        };
        let ratio = width(35) / width(24);
        assert!(
            (ratio - 35. / 24.).abs() < 0.09,
            "{sex:?} apparent length ratio {ratio}"
        );
    }
}

#[test]
fn slim_and_deep_males_keep_rounded_back_and_belly_toward_the_head() {
    use super::{line_skin::{ATLAS_HEIGHT, ATLAS_WIDTH}, motion::body_section};
    for body_depth_pct in [19, 22, 29] {
        let ctx = Context::default();
        let image = portrait(&ctx, Sex::Sire, Appearance { body_depth_pct, ..stock() }, 0.);
        let mesh = meshes(&image).next().unwrap();
        let [back, belly] = [false, true].map(|lower| {
            [0.70, 0.75, 0.80, 0.84, 0.875, 0.91].map(|u| {
                let (top, bottom) = body_section(Sex::Sire, u);
                let v = if lower { bottom } else { top };
                let uv = pos2(u / ATLAS_WIDTH, v / ATLAS_HEIGHT);
                mesh.vertices.iter().find(|vertex| vertex.uv.distance(uv) < 0.0001).unwrap().pos.y
            })
        });
        assert!(back.windows(2).all(|pair| pair[0] <= pair[1]), "{body_depth_pct}% back: {back:?}");
        assert!(belly.windows(2).all(|pair| pair[0] >= pair[1]), "{body_depth_pct}% belly: {belly:?}");
    }
}

#[test]
fn two_comparison_portraits_keep_a_shared_mm_scale_even_for_a_very_wide_fan() {
    let pair = [
        Appearance {
            body_length_mm: 24,
            tail_length: 32,
            tail_angle: 38,
            ..stock()
        },
        Appearance {
            body_length_mm: 36,
            tail_length: 105,
            tail_angle: 112,
            ..stock()
        },
    ];
    let rect = Rect::from_min_size(pos2(48., 30.), vec2(232., 108.));
    let common = pair.iter().fold(103_f32, |size, &look| {
        size.min(super::line_portrait_limit(Sex::Sire, look, rect.size()))
    });
    let body_px = pair.map(|look| {
        let ctx = Context::default();
        let out = ctx.run(Default::default(), |ctx| {
            line_portrait(
                &ctx.layer_painter(egui::LayerId::background())
                    .with_clip_rect(rect),
                Sex::Sire,
                look,
                rect.center(),
                common,
                0.,
            );
        });
        let mesh = meshes(&out).next().unwrap();
        let right = |tail| {
            mesh.vertices
                .iter()
                .filter(|v| (v.uv.x > 0.67) == tail)
                .map(|v| v.pos.x)
                .fold(f32::MIN, f32::max)
        };
        right(false) - right(true)
    });
    let ratio = body_px[1] / body_px[0];
    assert!(
        (ratio - 1.5).abs() < 0.08,
        "comparison gave an apparent body length ratio of {ratio}"
    );
}

#[test]
fn moscow_blue_female_pelvic_fin_is_visible_and_moves_below_the_belly() {
    use super::{
        LineView, Pose, draw_line,
        line_skin::{ATLAS_HEIGHT, ATLAS_WIDTH},
        motion::body_section,
    };

    let sex = Sex::Dam;
    let look = Genome::founder(Strain::MoscowBlue, sex).appearance(sex);
    let rect = Rect::from_min_size(pos2(0., 0.), vec2(520., 220.));
    let fins = [0., 1.5, 3., 4.5].map(|phase| {
        let out = Context::default().run(Default::default(), |ctx| {
            let painter = ctx.layer_painter(egui::LayerId::background()).with_clip_rect(rect);
            let mut pose = Pose::portrait(rect.center(), 205., 1., 0.);
            pose.fin_phase = phase;
            draw_line(&painter, sex, look, pose, LineView::Portrait);
        });
        let belly = [0.50, 0.55, 0.60].map(|u| {
            let uv = pos2(u / ATLAS_WIDTH, body_section(sex, u).1 / ATLAS_HEIGHT);
            meshes(&out).flat_map(|m| &m.vertices)
                .find(|vertex| vertex.uv.distance(uv) < 0.0001).unwrap().pos
        });
        pixels_below_belly(&rasterized(&out, [520, 220]), belly)
    });
    let coverage = fins.each_ref().map(Vec::len);
    assert!(coverage.iter().all(|&n| n >= 18), "visible pelvic pixels per frame: {coverage:?}");
    let moved = fins[0].iter().filter(|pixel| !fins[2].contains(pixel)).count()
        + fins[2].iter().filter(|pixel| !fins[0].contains(pixel)).count();
    assert!(moved >= 18, "only {moved} pixels moved between pelvic strokes");
}

#[test]
fn female_inspection_keeps_both_pelvic_joints_attached_during_independent_strokes() {
    use super::{LineView, Pose, draw_line, pelvic};

    let sex = Sex::Dam;
    let look = Genome::founder(Strain::MoscowBlue, sex).appearance(sex);
    let rect = Rect::from_min_size(pos2(0., 0.), vec2(520., 220.));
    let ctx = Context::default();
    for direction in [-1., 1.] {
        let [first, second] = [0., 3.].map(|phase| {
            let out = ctx.run(Default::default(), |ctx| {
                let painter = ctx.layer_painter(egui::LayerId::background()).with_clip_rect(rect);
                let mut pose = Pose::portrait(rect.center(), 205., direction, 0.);
                pose.fin_phase = phase;
                draw_line(&painter, sex, look, pose, LineView::Inspection(-0.49));
            });
            [0., 0.69].map(|reach| {
                let uv = pelvic::uv(pelvic::LINE_UV, 0.5, reach);
                let points: Vec<_> = meshes(&out).flat_map(|m| &m.vertices)
                    .filter(|vertex| vertex.uv.distance(uv) < 0.0001)
                    .map(|vertex| vertex.pos).collect();
                let pair: [egui::Pos2; 2] = points.try_into().expect("one vertex per pelvic fin");
                pair
            })
        });
        let [joints, tips] = first;
        assert!(joints[0].distance(joints[1]) > 4.);
        assert_eq!(joints, second[0]);
        let motion = std::array::from_fn::<_, 2, _>(|side| second[1][side] - tips[side]);
        assert!(motion.iter().all(|stroke| stroke.length() > 0.8), "strokes {motion:?}");
        assert!((motion[0] - motion[1]).length() > 0.8, "strokes {motion:?}");
    }
}

#[test]
fn pale_female_dorsal_rays_move_with_the_fin_without_leaving_a_second_outline() {
    let photo = skin(&portrait(&Context::default(), Sex::Dam, stock(), 0.));
    let h = (photo.height() * 2).div_ceil(3);
    for (u, v) in [(0.35, 0.09), (0.34, 0.20), (0.33, 0.17)] {
        let x = (u * photo.width() as f32 / 1.5) as usize;
        let y = (v * h as f32) as usize;
        assert!(
            photo[(x, y)].a() < 12 && photo[(x, h + y)].a() > 120,
            "dorsal ray {u}, {v} has fixed alpha {} and moving alpha {}",
            photo[(x, y)].a(),
            photo[(x, h + y)].a()
        );
    }
}

#[test]
fn deeper_body_keeps_eye_and_tail_stationary_and_dorsal_measurements_act_independently() {
    for sex in [Sex::Sire, Sex::Dam] {
        let base = Appearance {
            body: [85, 170, 179],
            fin: [239, 60, 61],
            tail_length: 40,
            tail_angle: 45,
            ..stock()
        };
        let body = |depth| {
            raster(
                sex,
                Appearance {
                    body_depth_pct: depth,
                    ..base
                },
            )
        };
        let thin = body(18);
        let deep = body(33);
        let changes_in = |a: &ColorImage, b: &ColorImage, start, end| {
            (start..end)
                .flat_map(|x| (0..a.height()).map(move |y| (x, y)))
                .filter(|&(x, y)| rgb_gap(a[(x, y)], b[(x, y)]) > 12)
                .count()
        };
        assert!(
            changes_in(&thin, &deep, 117, 183) > 110,
            "{sex:?} trunk failed to change"
        );
        assert_eq!(
            changes_in(&thin, &deep, 205, 270),
            0,
            "{sex:?} eye or mouth distorted"
        );
        assert_eq!(
            changes_in(&thin, &deep, 8, 80),
            0,
            "{sex:?} detached caudal root"
        );
        let dorsal = |height, length| {
            let frame = raster(
                sex,
                Appearance {
                    dorsal_height_pct: height,
                    dorsal_length_pct: length,
                    ..base
                },
            );
            let mut bounds = Rect::NOTHING;
            for y in 0..99 {
                // The red caudal membrane ends at x=104 in this fixed side view.
                for x in 109..207 {
                    let px = frame[(x, y)];
                    if px.a() > 80 && px.r().saturating_sub(px.g()) > 45 {
                        bounds.extend_with(pos2(x as f32, y as f32));
                    }
                }
            }
            bounds
        };
        let reference = dorsal(8, 20);
        let tall = dorsal(19, 20);
        let long = dorsal(8, 39);
        assert!(
            tall.top() + 5. < reference.top(),
            "{sex:?} height: {tall:?} and {reference:?}"
        );
        assert!(
            long.width() > reference.width() * 1.30,
            "{sex:?} length: {long:?} and {reference:?}"
        );
    }
}
