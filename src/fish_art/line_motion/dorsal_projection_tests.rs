use super::*;
use crate::fish_art::{InspectionAngle, inspect_line, line_tests::rasterized};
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

#[test]
fn white_tuxedo_dorsal_remains_visible_over_the_near_caudal_through_the_swim_beat() {
    let sex = Sex::Sire;
    let adult = Genome::founder(Strain::HalfBlackWhite, sex).appearance(sex);
    for (yaw, time) in [(0., 0.), (0.25, 1.2), (-0.3, 3.2), (2.9, 1.2)] {
        let out = Context::default().run(Default::default(), |ctx| {
            let p = ctx.layer_painter(egui::LayerId::background());
            inspect_line(
                &p,
                sex,
                adult,
                pos2(210., 110.),
                90.,
                BroodAge::ADULT,
                InspectionAngle {
                    yaw,
                    elevation: 0.10,
                },
                time,
            );
        });
        let [head, joint] = crate::fish_art::line_tests::audit::body_landmarks(&out, sex, adult, BroodAge::ADULT)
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
            "yaw={yaw:.2}, phase={time:.2}, posterior={rear:.3}, overlap={overlap}, visible={visible}, translucent={translucent}, dorsal-in-front={dorsal_in_front}, caudal-in-front={caudal_in_front}"
        );
        if yaw.cos() > 0. {
            assert!(dorsal_in_front > caudal_in_front * 2);
        } else {
            assert!(caudal_in_front > dorsal_in_front * 2);
        }
    }
}
