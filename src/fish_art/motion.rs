use super::{Placement, Pose, fins, pelvic, smooth, tail_root};
use bevy_egui::egui::{
    Color32, Mesh, Painter, Pos2, TextureHandle, Vec2, epaint::Vertex, pos2, vec2,
};
use guppy_garden::Sex;
use std::sync::LazyLock;

pub(super) const STATIONS: [f32; 25] = [
    0., 0.05, 0.10, 0.15, 0.20, 0.25, 0.30, 0.35, 0.40, 0.45, 0.50, 0.55, 0.60, 0.65, 0.70, 0.75,
    0.80, 0.84, 0.875, 0.91, 0.94, 0.96, 0.981, 0.993, 1.,
];
const SPANS: usize = STATIONS.len() - 1;
const ROWS: usize = 7;
// The middle row at u = 0.993 follows the visible lips in both photographs.
const LIP_STATION: usize = STATIONS.len() - 2;
// On the source female the vent is on the lower outline, just ahead of the anal fin (u = 0.45).
pub(super) const VENT_STATION: usize = 9;
static DISPLAY_CURVE: LazyLock<[f32; STATIONS.len()]> = LazyLock::new(|| {
    STATIONS.map(|u| smooth(0.12, 0.50, 1. - u) * (std::f32::consts::TAU * (u - 0.27)).sin())
});

// Source UVs at the back and belly. The caudal and dorsal membranes have zero thickness.
// Each photograph keeps its own body volume when turning toward or away from the glass.
pub(super) fn body_section(sex: Sex, u: f32) -> (f32, f32) {
    const MALE: &[(f32, f32, f32)] = &[
        (0., 0.47, 0.52),
        (0.38, 0.425, 0.575),
        (0.50, 0.40, 0.58),
        (0.68, 0.35, 0.65),
        (0.78, 0.367, 0.634),
        (0.875, 0.398, 0.586),
        (0.916, 0.415, 0.571),
        (0.960, 0.436, 0.525),
        (0.981, 0.448, 0.497),
        (0.993, 0.466, 0.474),
        (1., 0.468, 0.468),
    ];
    const FEMALE: &[(f32, f32, f32)] = &[
        (0., 0.50, 0.565),
        (0.20, 0.375, 0.695),
        (0.36, 0.32, 0.68),
        (0.49, 0.164, 0.921),
        (0.64, 0.16, 0.962),
        (0.79, 0.239, 0.812),
        (0.875, 0.303, 0.713),
        (0.916, 0.335, 0.647),
        (0.960, 0.369, 0.550),
        (0.981, 0.401, 0.490),
        (0.993, 0.447, 0.460),
        (1., 0.453, 0.453),
    ];
    let sections = if sex == Sex::Sire { MALE } else { FEMALE };
    for window in sections.windows(2) {
        let [(x0, top0, bottom0), (x1, top1, bottom1)] = [window[0], window[1]];
        if u <= x1 {
            let t = (u - x0) / (x1 - x0);
            return (top0 + (top1 - top0) * t, bottom0 + (bottom1 - bottom0) * t);
        }
    }
    let nose = sections[sections.len() - 1];
    (nose.1, nose.2)
}

pub(super) struct Spine {
    points: [Vec2; SPANS + 1],
    tangents: [Vec2; SPANS + 1],
}

impl Spine {
    pub(super) fn new(pose: &Pose, stroke: f32, lag: f32, display: f32) -> Self {
        let (depth, broadside) = pose.yaw.sin_cos();
        let bend = (lag * pose.turn_speed).clamp(-1.1, 1.1);
        let mut spines = [Vec2::ZERO; SPANS + 1];
        let mut tangents = [Vec2::ZERO; SPANS + 1];

        // Integrate unit tangents along the spine. Tail beats change curvature without stretching
        // the head or scales. The tail trails the head through a U-turn instead of flipping sides.
        spines[SPANS] = vec2(broadside, depth) * 0.5;
        for (col, &u) in STATIONS.iter().enumerate().rev() {
            let rear = 1. - u;
            let turn_lag = bend * rear * (0.40 + 0.60 * rear);
            let beat = rear * rear * stroke * (pose.beat + u * 4.8).sin();
            let bow = display * DISPLAY_CURVE[col];
            let (sin, cos) = (pose.yaw - turn_lag + beat + 0.60 * bow).sin_cos();
            tangents[col] = vec2(cos, sin);
            if col < SPANS {
                let segment = STATIONS[col + 1] - u;
                spines[col] =
                    spines[col + 1] - (tangents[col] + tangents[col + 1]) * (0.5 * segment);
            }
        }
        Self {
            points: spines,
            tangents,
        }
    }

    pub(super) fn sample(&self, u: f32) -> (Vec2, Vec2) {
        let end = STATIONS.partition_point(|&x| x < u).clamp(1, SPANS);
        let start = end - 1;
        let t = ((u - STATIONS[start]) / (STATIONS[end] - STATIONS[start])).clamp(0., 1.);
        (
            self.points[start] + (self.points[end] - self.points[start]) * t,
            self.tangents[start] + (self.tangents[end] - self.tangents[start]) * t,
        )
    }
}

pub(super) fn paint(
    p: &Painter,
    texture: &TextureHandle,
    sex: Sex,
    fan: f32,
    pose: Pose,
    vent: Option<Pos2>,
    stock_fins: bool,
) {
    paint_anchored(
        p,
        texture,
        sex,
        fan,
        pose,
        vent.map(Anchor::Vent),
        stock_fins,
        0.,
    );
}

pub(super) fn paint_stock(
    p: &Painter,
    texture: &TextureHandle,
    sex: Sex,
    fan: f32,
    pose: Pose,
    mouth_target: Option<(Pos2, f32)>,
    display: f32,
) -> Placement {
    let anchor = mouth_target.map(|(target, amount)| Anchor::Mouth(target, amount));
    // The photographed stock shape has no inherited ray stiffness setting.
    let slack = 0.56 * fins::unsupported_web(pose.water_flow, display);
    paint_anchored(p, texture, sex, fan, pose, anchor, true, slack)
}

enum Anchor {
    Vent(Pos2),
    Mouth(Pos2, f32),
}

fn paint_anchored(
    p: &Painter,
    texture: &TextureHandle,
    sex: Sex,
    fan: f32,
    pose: Pose,
    anchor: Option<Anchor>,
    stock_fins: bool,
    slack: f32,
) -> Placement {
    if pose.size <= 0. {
        return Placement {
            mouth: pose.center,
            center: pose.center,
        };
    }
    let length = pose.size * 2.;
    let aspect = 1. / texture.aspect_ratio();
    let (depth, broadside) = pose.yaw.sin_cos();
    let turning = depth * depth;
    let root = tail_root(sex);
    let stroke = if stock_fins {
        0.13 + 0.82 * pose.thrust
    } else {
        0.76
    };
    let spine = Spine::new(&pose, stroke, 0.28, 0.);
    let spines = &spine.points;
    let tangents = &spine.tangents;
    let rotation = bevy_egui::egui::emath::Rot2::from_angle(pose.pitch * broadside);

    // At a full side view the opposite surface is entirely hidden.
    let flanks: &[f32] = if depth.abs() >= 0.12 {
        &[1., -1.]
    } else if broadside > 0. {
        &[1.]
    } else {
        &[-1.]
    };
    let stride = ROWS * flanks.len();
    let has_pelvic_fins = stock_fins && sex == Sex::Dam;
    let mut mesh = Mesh::with_texture(texture.id());
    mesh.vertices.reserve((SPANS + 1) * stride);
    mesh.indices.reserve(SPANS * (ROWS - 1) * 6);
    for (col, &u) in STATIONS.iter().enumerate() {
        let (top, bottom) = body_section(sex, u);
        let middle = (top + bottom) * 0.5;
        let half = (bottom - top) * 0.5;
        let fin = 1. - smooth(root - 0.13, root + 0.015, u);
        let hanging = slack * (1. - smooth(root - 0.18, root, u));
        let tail_wave = (pose.beat + u * 4.8).sin();
        let spread = (1. + fin * (fan * (1. - 0.10 * tail_wave * tail_wave - 0.045 * turning) - 1.))
            * (1. - 0.39 * hanging);
        let girth = 0.69 * half * aspect * smooth(root - 0.06, root + 0.025, u);
        let behind = 1. - u;
        let centerline_y = -spines[col].y * 0.068 + 0.016 * behind * behind * tail_wave + 0.033 * hanging;
        let top_row = if has_pelvic_fins && u >= 0.55 {
            // Skip the pelvic swatch in the clear water above this part of the female photo.
            0.15
        } else if stock_fins {
            fins::top_row(u)
        } else {
            0.
        };
        let rows = [
            top_row,
            top,
            middle - half * 0.56,
            middle,
            middle + half * 0.56,
            bottom,
            1.,
        ];
        let relief = [0., 0., 0.83, 1., 0.83, 0., 0.];
        let (dorsal_rear, dorsal_front) = if sex == Sex::Sire {
            (0.30, 0.68)
        } else {
            (0.30, 0.50)
        };
        let dorsal = smooth(dorsal_rear - 0.02, dorsal_rear + 0.02, u)
            * (1. - smooth(dorsal_front - 0.03, dorsal_front, u));
        let fin_motion = rows.map(|v| {
            let rays = fin * (v - middle).abs() * (pose.beat + u * 5.7 + v * 2.8).sin();
            let dorsal_tip = dorsal * (top - v).max(0.) * aspect;
            let dorsal_rest = slack * dorsal_tip * (1. - v / top).clamp(0., 1.);
            let anal_tip = (v - bottom).max(0.) * aspect;
            let (aft, drop, sway_anal) = if anal_tip > 0. {
                fins::anal_flex(&pose, sex, u)
            } else { (0., 0., 0.) };
            let (sweep, extend, sway) = if dorsal_tip > 0. {
                fins::dorsal_flex(
                    &pose,
                    ((dorsal_front - u) / (dorsal_front - dorsal_rear)).clamp(0., 1.),
                    (1. - v / top).clamp(0., 1.),
                    pose.thrust,
                )
            } else {
                (0., 1., 0.)
            };
            vec2(
                0.018 * rays * broadside + dorsal_tip * (sweep * broadside - sway * depth)
                    + anal_tip * (aft * broadside - sway_anal * depth)
                    - dorsal_rest * (0.82 * broadside + 0.17 * depth),
                0.015 * rays - dorsal_tip * (extend - 1.) + anal_tip * drop + 0.89 * dorsal_rest,
            )
        });
        for &flank in flanks {
            for (row, &v) in rows.iter().enumerate() {
                let z = girth * relief[row] * flank;
                let x = spines[col].x - tangents[col].y * z;
                let y = (middle - 0.5 + (v - middle) * spread) * aspect + centerline_y
                    - 0.068 * tangents[col].x * z;
                mesh.vertices.push(Vertex {
                    pos: pose.center + rotation * (vec2(x, y) + fin_motion[row]) * length,
                    uv: pos2(u, v),
                    color: Color32::WHITE,
                });
            }
        }
    }
    let pectoral = |mesh: &mut Mesh, side| {
        if !stock_fins {
            return;
        }
        let (u, v) = fins::insertion(sex);
        let (mid, tangent) = spine.sample(u);
        let (top, bottom) = body_section(sex, u);
        let z = side * 0.335 * (bottom - top) * aspect;
        let joint = pose.center
            + rotation
                * vec2(
                    mid.x - tangent.y * z,
                    (v - 0.5) * aspect - 0.068 * (mid.y + tangent.x * z),
                )
                * length;
        let unit = length * (1. - root);
        let axis = |projected: Vec2| bevy::math::Vec3::new(projected.x, projected.y, 0.);
        let frame = fins::FinFrame {
            joint: axis(joint.to_vec2()),
            forward: axis(rotation * vec2(tangent.x, -0.068 * tangent.y) * unit),
            outward: axis(rotation * vec2(-tangent.y, -0.068 * tangent.x) * (unit * side)),
            lowering: 0.,
            down: axis(rotation * Vec2::Y * unit),
        };
        fins::pectoral(
            mesh,
            None,
            frame,
            &pose,
            side,
            1. - pose.thrust,
            Vec2::splat(1.),
            Color32::WHITE,
        );
    };
    let near = if broadside >= 0. { 1. } else { -1. };
    let pelvic_fin = |mesh: &mut Mesh, side| {
        if !has_pelvic_fins {
            return;
        }
        let (top, bottom) = body_section(sex, pelvic::INSERTION);
        let height = (bottom - (bottom - top) * 0.065 - 0.5) * aspect;
        let girth = (bottom - top) * aspect * 0.13;
        let colour = fins::lit(Color32::WHITE, if side == near { 1. } else { 0.80 });
        pelvic::paint(mesh, &pose, side, 1., pelvic::STOCK_UV, |mesh, offset, uv| {
            let u = pelvic::INSERTION + offset.x;
            let (mid, tangent) = spine.sample(u);
            let z = side * girth + offset.z;
            let rear = 1. - u;
            let wave = 0.016 * rear * rear * (pose.beat + u * 4.8).sin();
            let x = mid.x - tangent.y * z;
            let y = height + offset.y + wave - 0.068 * (mid.y + tangent.x * z);
            mesh.vertices.push(Vertex {
                pos: pose.center + rotation * vec2(x, y) * length,
                uv,
                color: colour,
            });
        });
    };
    pectoral(&mut mesh, -near);
    pelvic_fin(&mut mesh, -near);
    // Paint the far end first. Only its visible flank contributes at each surface triangle,
    // including at a head-on angle where both sides can be visible around the curved spine.
    for step in 0..SPANS {
        let col = if depth >= 0. { step } else { SPANS - 1 - step };
        for (side, &sign) in flanks.iter().enumerate() {
            for row in 0..ROWS - 1 {
                let a = (col * stride + side * ROWS + row) as u32;
                let b = a + stride as u32;
                if flanks.len() == 1 {
                    mesh.add_triangle(a, b, a + 1);
                    mesh.add_triangle(a + 1, b, b + 1);
                } else {
                    visible_triangle(&mut mesh, a, b, a + 1, sign);
                    visible_triangle(&mut mesh, a + 1, b, b + 1, sign);
                }
            }
        }
    }
    pelvic_fin(&mut mesh, near);
    pectoral(&mut mesh, near);
    let near_flank = usize::from(flanks.len() == 2 && near < 0.);
    let mouth = mesh.vertices[LIP_STATION * stride + near_flank * ROWS + 3].pos;
    let offset = match anchor {
        Some(Anchor::Vent(target)) => target - mesh.vertices[VENT_STATION * stride + 5].pos,
        Some(Anchor::Mouth(target, amount)) => (target - mouth) * amount,
        None => Vec2::ZERO,
    };
    if offset != Vec2::ZERO {
        mesh.translate(offset);
    }
    p.add(mesh);
    Placement {
        mouth: mouth + offset,
        center: pose.center + offset,
    }
}

pub(super) fn visible_triangle(mesh: &mut Mesh, a: u32, b: u32, c: u32, sign: f32) {
    let origin = mesh.vertices[a as usize].pos;
    let ab = mesh.vertices[b as usize].pos - origin;
    let ac = mesh.vertices[c as usize].pos - origin;
    if (ab.x * ac.y - ab.y * ac.x) * sign > 0. {
        mesh.add_triangle(a, b, c);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy_egui::egui::{ColorImage, Context, LayerId, Shape};

    #[test]
    fn stock_feeding_translates_the_visible_lip_and_center_together() {
        let ctx = Context::default();
        let texture = ctx.load_texture(
            "stock",
            ColorImage::filled([12, 5], Color32::WHITE),
            Default::default(),
        );
        let center = pos2(240., 155.);
        let food = pos2(330., 102.);
        for sex in [Sex::Dam, Sex::Sire] {
            let (top, bottom) = body_section(sex, 0.993);
            let lip_uv = pos2(0.993, (top + bottom) * 0.5);
            for direction in [1., 0.08, -0.08, -1.] {
                let mut placements = Vec::new();
                let frame = ctx.run(Default::default(), |ctx| {
                    let painter = ctx.layer_painter(LayerId::background());
                    for target in [None, Some((food, 0.4)), Some((food, 1.))] {
                        let mut pose = Pose::portrait(center, 85., direction, 0.63);
                        pose.pitch = 0.53;
                        placements.push(paint_stock(&painter, &texture, sex, 1., pose, target, 0.));
                    }
                });
                let meshes: Vec<_> = frame
                    .shapes
                    .iter()
                    .filter_map(|s| match &s.shape {
                        Shape::Mesh(m) if m.texture_id == texture.id() => Some(m),
                        _ => None,
                    })
                    .collect();
                assert_eq!(meshes.len(), 3);
                for (i, amount) in [0., 0.4, 1.].into_iter().enumerate() {
                    let offset = (food - placements[0].mouth) * amount;
                    assert!(placements[i].center.distance(center + offset) < 0.01);
                    assert!(placements[i].mouth.distance(placements[0].mouth + offset) < 0.01);
                    assert!(
                        meshes[i]
                            .vertices
                            .iter()
                            .any(|v| v.uv.distance(lip_uv) < 0.0001
                                && v.pos.distance(placements[i].mouth) < 0.01)
                    );
                    for (v, base) in meshes[i].vertices.iter().zip(&meshes[0].vertices) {
                        assert!(v.pos.distance(base.pos + offset) < 0.01);
                    }
                }
            }
        }
    }
}
