use super::*;
use crate::fish_art::{LineView, draw_line_at_age, line_tests::rasterized};
use bevy_egui::egui::{ColorImage, Context, FullOutput, Shape};
use guppy_garden::lineage::{Genome, Strain};

// Keep the real skin alpha, vertex light and sorted triangles in both layers.
fn layer(out: &FullOutput, keep_dorsal: bool) -> ColorImage {
    let mut output = out.clone();
    for item in &mut output.shapes {
        if let Shape::Mesh(mesh) = &mut item.shape {
            let mesh = std::sync::Arc::make_mut(mesh);
            mesh.indices = mesh
                .triangles()
                .filter(|tri| {
                    let dorsal = tri.iter().all(|i| {
                        let uv = mesh.vertices[*i as usize].uv;
                        uv.y >= 1. / ATLAS_HEIGHT && uv.x < 0.67 / ATLAS_WIDTH
                    });
                    dorsal == keep_dorsal
                })
                .flatten()
                .collect();
        }
    }
    rasterized(&output, [420, 220])
}

fn white_tuxedo_pose(inspection: bool, yaw: f32, time: f32) -> FullOutput {
    let sex = Sex::Sire;
    let look = Genome::founder(Strain::HalfBlackWhite, sex).appearance(sex);
    Context::default().run(Default::default(), |ctx| {
        let painter = ctx.layer_painter(egui::LayerId::background());
        let mut pose = Pose::portrait(pos2(210., 110.), 90., 1., time);
        pose.yaw = yaw;
        let view = if inspection {
            LineView::Inspection(0.10)
        } else {
            LineView::Brood {
                depth: 0.,
                dense: false,
                effort: 0.4,
                mouth_target: None,
                display: 0.,
            }
        };
        draw_line_at_age(&painter, sex, look, pose, view, BroodAge::ADULT);
    })
}

#[test]
fn white_tuxedo_leaves_the_dark_peduncle_exposed_in_inspection_and_swimming() {
    let sex = Sex::Sire;
    let adult = Genome::founder(Strain::HalfBlackWhite, sex).appearance(sex);
    for inspection in [true, false] {
        for (yaw, time) in [(0., 0.), (0.25, 1.2), (-0.3, 3.2), (2.9, 1.2), (3.4, 2.6)] {
            let out = white_tuxedo_pose(inspection, yaw, time);
            let [head, joint] = crate::fish_art::line_tests::audit::body_landmarks(
                &out,
                sex,
                adult,
                BroodAge::ADULT,
            )
            .map(|[x, y]| pos2(x, y));
            let axis = head - joint;
            let full = rasterized(&out, [420, 220]);
            if yaw == 0. {
                // A free ray crossing an opaque cap would turn an already black row
                // pale again. The rounded end has a different start in each row.
                for dy in -2..=2 {
                    let y = (joint.y.round() as i32 + dy) as usize;
                    let first = (joint.x - 0.055 * axis.x).round() as usize;
                    let last = (joint.x + 0.085 * axis.x).round() as usize;
                    let mut dark = false;
                    for x in first..=last {
                        let c = full[(x, y)];
                        let intensity = c.r().max(c.g()).max(c.b());
                        if dark {
                            assert!(
                                intensity < 90,
                                "broken cap at ({x},{y}), intensity {intensity}, inspection {inspection}"
                            );
                        }
                        dark |= c.a() > 200 && intensity < 55;
                    }
                    assert!(dark, "cap does not reach row {y}");
                }
            }
            for along in [0.05, 0.10, 0.20] {
                let at = joint + axis * along;
                let channels: [u8; 9] = std::array::from_fn(|i| {
                    let c = full[(
                        (at.x.round() as usize + i % 3) - 1,
                        (at.y.round() as usize + i / 3) - 1,
                    )];
                    c.r().max(c.g()).max(c.b())
                });
                let mut sorted = channels;
                sorted.sort_unstable();
                assert!(
                    sorted[4] < 65,
                    "inspection {inspection}, yaw {yaw}, time {time}, x={along} SL: {channels:?}"
                );
            }
        }
    }
}

#[test]
fn white_tuxedo_dorsal_remains_visible_over_the_near_caudal_through_the_swim_beat() {
    let sex = Sex::Sire;
    let adult = Genome::founder(Strain::HalfBlackWhite, sex).appearance(sex);
    for inspection in [true, false] {
        for (yaw, time) in [(0., 0.), (0.25, 1.2), (-0.3, 3.2), (2.9, 1.2)] {
            let out = white_tuxedo_pose(inspection, yaw, time);
            let [head, joint] = crate::fish_art::line_tests::audit::body_landmarks(
                &out,
                sex,
                adult,
                BroodAge::ADULT,
            )
            .map(|[x, y]| pos2(x, y));
            let axis = head - joint;
            let dorsal = layer(&out, true);
            let rest = layer(&out, false);
            let complete = rasterized(&out, [420, 220]);
            let mut rear = 1.0_f32;
            let (mut overlap, mut visible, mut translucent) = (0, 0, 0);
            let (mut dorsal_in_front, mut caudal_in_front) = (0, 0);
            for (i, fin) in dorsal.pixels.iter().enumerate() {
                let p = pos2((i % 420) as f32 + 0.5, (i / 420) as f32 + 0.5);
                let along = (p - joint).dot(axis) / axis.length_sq();
                if fin.a() > 110 {
                    rear = rear.min(along);
                }
                if along < -0.07 && fin.a() > 55 && rest.pixels[i].a() > 100 {
                    overlap += 1;
                    let rendered = complete.pixels[i];
                    let covered = rest.pixels[i];
                    if (0..3).any(|c| rendered[c].abs_diff(covered[c]) > 5) {
                        visible += 1;
                    }
                    if fin.a() < 245 {
                        translucent += 1;
                    }
                    let error = |sample: Color32| {
                        (0..3)
                            .map(|c| u16::from(sample[c].abs_diff(rendered[c])))
                            .sum::<u16>()
                    };
                    let dorsal_error = error(covered.blend(*fin));
                    let caudal_error = error(fin.blend(covered));
                    if !(-0.15..-0.07).contains(&along) {
                        continue;
                    }
                    if dorsal_error + 4 < caudal_error {
                        dorsal_in_front += 1;
                    }
                    if caudal_error + 4 < dorsal_error {
                        caudal_in_front += 1;
                    }
                }
            }
            assert!(
                (-0.30..-0.09).contains(&rear),
                "yaw {yaw}, time {time}, rear {rear}"
            );
            assert!(
                overlap > 40 && translucent > 0,
                "yaw {yaw}, overlap {overlap}, translucent {translucent}"
            );
            if yaw.cos() > 0. {
                assert!(
                    visible * 2 > overlap,
                    "near dorsal visible on {visible}/{overlap} texels"
                );
            }
            eprintln!(
                "inspection={inspection}, yaw={yaw:.2}, phase={time:.2}, posterior={rear:.3}, overlap={overlap}, visible={visible}, translucent={translucent}, dorsal-in-front={dorsal_in_front}, caudal-in-front={caudal_in_front}"
            );
            if yaw.cos() > 0. {
                assert!(dorsal_in_front > caudal_in_front * 2);
            } else {
                assert!(caudal_in_front > dorsal_in_front * 2);
            }
        }
    }
}
