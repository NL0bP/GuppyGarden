//! Fully extended exhibition fins in units of mouth-to-peduncle length.

use super::*;

pub(super) fn tail_point(shape: &Caudal, q: f32) -> Vec2 {
    use TailForm::*;

    let look = &shape.look;
    let length = f32::from(look.dimension(VisualMeasure::TailLength)) / 100.;
    let half = (f32::from(look.dimension(VisualMeasure::TailAngle)) * 0.5).to_radians();
    let s = q.abs();
    let arc = (1. - s * s).sqrt();
    let rounded = 0.42 + 0.58 * arc;
    let point = match look.tail_form {
        Fan => {
            // Round just the tips of the sector. The final ray keeps its
            // specified direction while the last part of the rim turns in.
            let t = ((s - 0.80) / 0.20).max(0.);
            let theta = (s + 0.20 * t * t * (1. - t)) * half;
            let radius = 1. - 0.10 * t * t;
            vec2(theta.cos(), q.signum() * theta.sin()) * radius
        }
        Triangle | AcuteFan | Flag => vec2(1., q * half.sin() / half.cos().max(0.001)),
        Round => vec2(rounded, 0.50 * q),
        Needle => {
            let bulb = 0.20 + 0.20 * arc;
            let tip = 1. - smooth(0., 0.117, s);
            vec2(bulb + 0.60 * tip, 0.20 * q)
        }
        Spade => vec2(0.53 + 0.47 * (1. - s.powi(6)).powf(0.58), 0.40 * q),
        Spear => vec2(1. - 0.64 * s.powf(0.85), 0.30 * q),
        LowerSword | UpperSword | DoubleSword => {
            let has_blade = look.tail_form == DoubleSword
                || look.tail_form == LowerSword && q > 0.
                || look.tail_form == UpperSword && q < 0.;
            let bulb = 0.19 + 0.21 * arc;
            let blade = if has_blade {
                smooth(0.53, 1., s).powi(2)
            } else {
                0.
            };
            let reach = egui::lerp(bulb..=1., blade);
            let rise = egui::lerp(
                0.19 * s..=(if look.tail_form == DoubleSword {
                    half
                } else {
                    15_f32.to_radians()
                })
                .tan(),
                blade,
            );
            vec2(reach, q.signum() * rise)
        }
        Lyre => {
            let blade = smooth(0.38, 1., s).powf(1.7);
            vec2(
                egui::lerp((0.31 + 0.19 * arc)..=1., blade),
                q * egui::lerp(0.24..=half.tan(), blade),
            )
        }
        Skirt => vec2(0.69 + 0.31 * s.powi(2), 0.375 * q),
    };
    vec2(
        egui::lerp(rounded..=point.x, shape.age.fins()),
        egui::lerp((0.45 * q)..=point.y, shape.age.fins()),
    ) * length
}

const DORSAL_RAYS: usize = 41;

// Trace the top and the free end from the leading attachment to the lower
// trailing edge. The final ray closes the web back at the rear attachment.
fn dorsal_rim(form: DorsalForm, tail: TailForm, q: f32) -> Vec2 {
    const ROUNDED: [(f32, f32); 11] = [
        (0., 0.),
        (0.10, 0.22),
        (0.21, 0.48),
        (0.33, 0.68),
        (0.46, 0.86),
        (0.60, 0.97),
        (0.74, 1.),
        (0.89, 0.91),
        (0.98, 0.72),
        (1., 0.47),
        (0.96, 0.25),
    ];
    const BLUNT: [(f32, f32); 11] = [
        (0., 0.),
        (0.12, 0.21),
        (0.25, 0.42),
        (0.38, 0.58),
        (0.51, 0.73),
        (0.65, 0.85),
        (0.80, 0.95),
        (0.98, 1.),
        (1., 0.93),
        (1., 0.40),
        (0.94, 0.26),
    ];
    if form != DorsalForm::Natural {
        let height = form.height_profile(q);
        return vec2(q - form.rearward_sweep() * q * height, height);
    }
    let rim = match tail {
        TailForm::Fan | TailForm::Round | TailForm::Skirt => &ROUNDED,
        TailForm::Triangle => &BLUNT,
                form => {
            let peak = match form {
                TailForm::Spear | TailForm::Lyre => 0.50,
                TailForm::Spade => 0.65,
                _ => 0.63,
            };
            let y = if q <= peak {
                smooth(0., peak, q)
            } else {
                egui::lerp(1.0..=0.36, smooth(peak, 1., q))
            };
            return vec2(q, y);
        }
    };
    let along = q * (rim.len() - 1) as f32;
    let i = (along.floor() as usize).min(rim.len() - 2);
    let (a, b) = (rim[i], rim[i + 1]);
    egui::lerp(vec2(a.0, a.1)..=vec2(b.0, b.1), along - i as f32)
}

fn dorsal_sources(sex: Sex) -> &'static [SourceRay; DORSAL_RAYS] {
    static UVS: [OnceLock<[SourceRay; DORSAL_RAYS]>; 2] = [const { OnceLock::new() }; 2];
    UVS[sex.slot()].get_or_init(|| {
        let photo = skin::reference(sex, false);
        let range = if sex == Sex::Sire {
            0.628..=0.397
        } else {
            0.463..=0.341
        };
        std::array::from_fn(|i| {
            let u = egui::lerp(range.clone(), i as f32 / (DORSAL_RAYS - 1) as f32);
            let x = (u * photo.width() as f32) as u32;
            let base = dorsal_base(sex, u) - 0.003;
            let bottom = (base * photo.height() as f32) as u32;
            let top = (0..bottom)
                .find(|&y| photo.get_pixel(x, y).0[3] >= 175)
                .unwrap_or(bottom);
            let top = ((top + 2) as f32 / photo.height() as f32).min(base);
            SourceRay {
                start: pos2(u, base),
                end: pos2(u, top),
            }
        })
    })
}

pub(super) fn dorsal(
    mesh: &mut Mesh,
    depths: &mut Vec<f32>,
    fish: &FishPose<'_>,
    sex: Sex,
    shape: &Caudal,
) {
    let (joint, axis) = shape.caudal_axis(sex);
    let across = vec2(axis.y, -axis.x);
    let axis_length = axis.length();
    let height = f32::from(shape.look.dimension(VisualMeasure::DorsalHeight)) / 100.;
    let span = f32::from(shape.look.dimension(VisualMeasure::DorsalLength)) / 100.;
    let tip = if shape.look.tail_form == TailForm::Round {
        0.
    } else {
        f32::from(shape.look.dimension(VisualMeasure::TailLength)) * shape.age.fins() / 300.
    };
    let front = span - tip;
    let attached = (front - 0.31).max(front * 0.34);
    let motion = fish.fin_motion(true);
    let slack = fin_rest::slack(fish, &shape.look);
    let pigment = fan::pigment_tile(shape, true);
    let first = mesh.vertices.len() as u32;
    for (i, uv_ray) in dorsal_sources(sex).iter().enumerate() {
        let q = i as f32 / (DORSAL_RAYS - 1) as f32;
        let start = egui::lerp(-front..=-attached, q);
        let u = (joint + axis * start).x;
        let src = tail_root(sex) + (u - shape.base) / shape.body_scale;
        let (top, bottom) = motion::body_section(sex, src);
        let depth = shape.depth_scale(sex, src);
        let back = shape.body_y(
            Caudal::body_anchor(sex, top, bottom),
            shape.shoulder_v(src, top, depth),
            depth,
        );
        // A little overlap hides the attachment seam beneath the flank.
        let on_back = vec2(u, back) + across * 0.004;
        let attached_y = (on_back - joint).dot(across) / axis.length_sq();
        let root = joint + axis * start + across * attached_y;
        let rim = dorsal_rim(shape.look.dorsal_form, shape.look.tail_form, q);
        let end = joint + axis * (span * rim.x - front) + across * (attached_y - height * rim.y);
        for &t in &NODES {
            let (sweep, extension, sway) = fins::dorsal_flex(fish.pose, q, t, fish.effort);
            let mut offset = (end - root) * t;
            offset.x += motion * sweep * axis_length * height;
            offset.y *= 1. + motion * (extension - 1.);
            let p = root + offset;
            let uv_ray = if shape.look.dorsal_form == DorsalForm::Natural {
                *uv_ray
            } else {
                let (start, end, source_height) = if sex == Sex::Sire {
                    (0.285, 0.677, 0.19)
                } else {
                    (0.304, 0.495, 0.115)
                };
                let source = egui::lerp(start..=end, q);
                let insertion = dorsal_base(sex, source) + 0.012;
                let tip = insertion - source_height * shape.look.dorsal_form.height_profile(q);
                SourceRay { start: pos2(source, insertion), end: pos2(source, tip) }
            };
            let uv = uv_ray.start + (uv_ray.end - uv_ray.start) * t;
            let uv = pigment.map_or_else(
                || pos2(uv.x / ATLAS_WIDTH, (1. + uv.y) / ATLAS_HEIGHT),
                |tile| tile.lerp_inside(vec2(1. - q, t)),
            );
            let light = fins::lit(fish.light, 1. + 0.25 * motion * sway);
            let alpha = if t >= 1. { 172 } else { 255 };
            let z = -sway * motion * axis_length * height;
            let point = fin_rest::dorsal_point(shape, sex, root, Vec3::new(p.x, p.y, z), t, slack);
            fish.vertex(
                mesh,
                depths,
                fish.spatial_point(point.x, point.y, point.z, fish.spine.sample(point.x)),
                uv,
                Color32::from_rgba_unmultiplied(light.r(), light.g(), light.b(), alpha),
            );
        }
    }
    let stride = NODES.len() as u32;
    for i in 0..DORSAL_RAYS as u32 - 1 {
        for j in 0..stride - 1 {
            let a = first + i * stride + j;
            mesh.add_triangle(a, a + 1, a + stride);
            mesh.add_triangle(a + 1, a + stride + 1, a + stride);
        }
    }
}
