//! A ruled surface between an anatomical insertion and a free edge.
//! Mesh, editable rays and the photo overlay share the same parameterisation.
use super::*;
use guppy_garden::lineage::ColorRegion;

const SOCKET: usize = STEPS / 8;
const WEB_ROWS: usize = 48;
const STANDARD_RAYS: usize = 9;
const RAYS_PER_WEB: usize = 15;
const RAY_POSITIONS: [f32; RAYS_PER_WEB] = [
    0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 0.05, 0.25, 0.35, 0.65, 0.75, 0.95,
];
const RAY_ORDER: [usize; RAYS_PER_WEB] = [9, 0, 1, 10, 2, 11, 3, 4, 5, 12, 6, 13, 7, 8, 14];

#[derive(Clone, Copy, PartialEq)]
enum Form {
    Tail,
    Bundle,
    Fan,
    Paired,
    Notched,
    Crossed,
}

pub(super) struct Surface {
    rim: [Vec2; LAST + 1],
    form: Form,
    split: Split,
    edits: [[Vec2; 2]; RAYS_PER_WEB],
    edited: bool,
    detailed: bool,
}

// The top and bottom margins start on different sides of the last trunk
// section. Include the central landmark inside the seam, under the scales.
pub(super) fn attachment(sex: Sex, frame: [Vec2; 2], look: &Appearance) -> [Vec2; 2] {
    let [axis, up] = frame;
    let u = tail_root(sex);
    let (top, bottom) = motion::body_section(sex, u);
    let source = skin::reference(sex, false);
    let extent = source.height() as f32 / source.width() as f32 / (LIP - u);
    let thickness = f32::from(look.dimension(VisualMeasure::Peduncle)) / 100.;
    let mid = 0.5 * (top + bottom);
    let half = 0.5 * (bottom - top) * thickness;
    [mid - half, mid + half].map(|v| axis * (0.53 * half * extent) + up * ((mid - v) * extent))
}

impl Surface {
    pub(super) fn new(
        points: [Vec2; 4],
        index: usize,
        sex: Sex,
        frame: [Vec2; 2],
        look: &Appearance,
    ) -> Self {
        let split = split(points);
        let form = match split {
            Split::Cross(..) => Form::Crossed,
            _ if index == 0 && sex == Sex::Sire => Form::Bundle,
            Split::Diagonal => Form::Notched,
            _ if index == 4 => Form::Tail,
            _ if matches!(index, 1 | 2) => Form::Paired,
            _ => Form::Fan,
        };
        let joint = if form == Form::Tail {
            attachment(sex, frame, look)
        } else {
            [Vec2::ZERO; 2]
        };
        let rim = outline(points, index, sex, joint);
        let edits = std::array::from_fn(|r| {
            look.fin_ray(index, r)
                .unwrap_or_default()
                .map(|[x, y]| (frame[0] * x as f32 + frame[1] * y as f32) / 1000.)
        });
        let edited = edits.iter().flatten().any(|&v| v != Vec2::ZERO);
        let detailed = edits[STANDARD_RAYS..]
            .iter()
            .flatten()
            .any(|&v| v != Vec2::ZERO);
        Self {
            rim,
            form,
            split,
            edits,
            edited,
            detailed,
        }
    }

    fn columns(&self) -> usize {
        if self.form == Form::Fan {
            3 * STEPS
        } else {
            2 * STEPS
        }
    }

    fn offset(&self, q: f32) -> [Vec2; 2] {
        if !self.edited {
            return [Vec2::ZERO; 2];
        }
        if self.detailed {
            let mut left = (0., [Vec2::ZERO; 2]);
            let mut right = (1., [Vec2::ZERO; 2]);
            for slot in RAY_ORDER {
                let position = RAY_POSITIONS[slot];
                if position <= q {
                    left = (position, self.edits[slot]);
                } else {
                    right = (position, self.edits[slot]);
                    break;
                }
            }
            let t = smooth(0., 1., (q - left.0) / (right.0 - left.0).max(f32::EPSILON));
            return std::array::from_fn(|i| left.1[i] + (right.1[i] - left.1[i]) * t);
        }
        // Compact support keeps untouched neighbours fixed and allows
        // arbitrary overhangs, even with neighbouring rays reversed.
        let s = q * 10.;
        let left = s.floor() as usize;
        let at = |i: usize| {
            if (1..=STANDARD_RAYS).contains(&i) {
                self.edits[i - 1]
            } else {
                [Vec2::ZERO; 2]
            }
        };
        let a = at(left);
        let b = at(left + 1);
        let f = smooth(0., 1., s.fract());
        [a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f]
    }

    fn sample(&self, at: f32) -> Vec2 {
        let i = (at as usize).min(LAST - 1);
        egui::lerp(self.rim[i]..=self.rim[i + 1], at - i as f32)
    }

    fn ray(&self, q: f32) -> [Vec2; 2] {
        let n = STEPS as f32;
        let base = self.rim[0];
        let rear = self.rim[STEPS];
        let front = self.rim[3 * STEPS];
        let [a, b] = match self.form {
            Form::Fan => [self.sample(n * (1. - q)), self.sample(n * (1. + 3. * q))],
            Form::Crossed => match self.split {
                Split::Cross(_, true) => [
                    egui::lerp(base..=front, q),
                    egui::lerp(rear..=self.rim[STEPS * 2], q),
                ],
                _ => [
                    egui::lerp(base..=rear, q),
                    egui::lerp(front..=self.rim[STEPS * 2], q),
                ],
            },
            Form::Notched => {
                let d = front - rear;
                let hub = rear
                    + d * ((base - rear).dot(d) / d.length_sq().max(f32::EPSILON))
                        .clamp(0.08, 0.92);
                [hub, self.sample(4. * n * q)]
            }
            _ => {
                let start = egui::lerp(self.rim[SOCKET]..=self.rim[LAST - SOCKET], q);
                let end = if self.form == Form::Bundle {
                    self.over_section(q, (STEPS * 2 - SOCKET) as f32)
                } else {
                    self.sample(n * (1. + 2. * q))
                };
                [start, end]
            }
        };
        let delta = self.offset(q);
        [a + delta[0], b + delta[1]]
    }

    fn over_section(&self, q: f32, u: f32) -> Vec2 {
        egui::lerp(self.sample(u)..=self.sample(LAST as f32 - u), q)
    }

    // Also cover the socket, so no corner separates when the body turns.
    fn point(&self, q: f32, t: f32, ray: [Vec2; 2]) -> Vec2 {
        let [a, b] = ray;
        match self.form {
            Form::Crossed => {
                let Split::Cross(p, _) = self.split else {
                    unreachable!()
                };
                if t <= 0.5 {
                    egui::lerp(a..=p, 2. * t)
                } else {
                    egui::lerp(p..=b, 2. * t - 1.)
                }
            }
            Form::Fan | Form::Notched => egui::lerp(a..=b, t),
            Form::Bundle => {
                let u = 2. * STEPS as f32 * t;
                let f = SOCKET as f32 / (2. * STEPS as f32);
                let [r, s] = self.offset(q);
                let mix = smooth(f, 1. - f, t);
                self.over_section(q, u) + (r + (s - r) * mix) * (t.min(1. - t) / f).min(1.)
            }
            Form::Paired | Form::Tail => {
                let u = STEPS as f32 * t;
                let root = self.over_section(q, SOCKET as f32);
                let p = self.over_section(q, u);
                if u <= SOCKET as f32 {
                    return p + (a - root) * (u / SOCKET as f32);
                }
                let s = (u - SOCKET as f32) / (STEPS - SOCKET) as f32;
                let chord = self.over_section(q, STEPS as f32);
                p + (a - root) * (1. - s) + (b - chord) * s
            }
        }
    }

    pub(super) fn guide(&self) -> [Vec2; LAST + 1] {
        if !self.edited {
            return self.rim;
        }
        std::array::from_fn(|i| {
            let at = i as f32 / STEPS as f32;
            let (q, side) = match self.form {
                Form::Fan if at < 1. => (1. - at, 0),
                Form::Fan => ((at - 1.) / 3., 1),
                Form::Notched => (at / 4., 1),
                Form::Tail | Form::Paired if (1. ..=3.).contains(&at) => ((at - 1.) / 2., 1),
                Form::Crossed => match self.split {
                    Split::Cross(_, true) if (1. ..=2.).contains(&at) => (at - 1., 1),
                    Split::Cross(_, true) if at >= 3. => (4. - at, 0),
                    Split::Cross(_, false) if at <= 1. => (at, 0),
                    Split::Cross(_, false) if (2. ..=3.).contains(&at) => (3. - at, 1),
                    _ => return self.rim[i],
                },
                _ => return self.rim[i],
            };
            self.rim[i] + self.offset(q)[side]
        })
    }

    pub(super) fn handles(&self) -> [[Vec2; 2]; RAYS_PER_WEB] {
        std::array::from_fn(|i| self.ray(RAY_POSITIONS[i]))
    }
}

// Branching rays run from the insertion towards the rim. Avoid opaque
// pie slices: between the bony rays the membrane transmits light.
fn fine_rays(q: f32, t: f32, bundle: bool) -> (f32, f32) {
    let count = 10.;
    let theta = q * count;
    let id = theta.round();
    let theta = theta + (id * 7.7).sin() * 0.06 * (std::f32::consts::PI * t).sin();
    let d = theta - theta.round();
    let fork = if bundle {
        0.
    } else {
        smooth(0.32 + 0.12 * (id * 2.).cos(), 0.95, t) * (0.16 + 0.06 * (id * 5.2).sin())
    };
    let distance = (d.abs() - fork).abs();
    let width = if bundle { 0.13 } else { 0.083 - 0.034 * t };
    let crest = 1. - smooth(0., width * 1.6, distance);
    let joint = 0.77 + 0.23 * (t * 167. + theta.round() * 2.2).sin();
    let joint = if bundle {
        joint * (0.67 + 0.33 * (id * std::f32::consts::PI).cos())
    } else {
        joint
    };
    (crest * joint, smooth(width, width * 2.7, distance))
}

fn dye(shape: &Caudal, index: usize) -> Option<[u8; 3]> {
    if !shape.age.is_adult() || index > 2 {
        return None;
    }
    let region = [
        ColorRegion::Anal,
        ColorRegion::Pectoral,
        ColorRegion::Pelvic,
    ][index];
    if shape
        .look
        .spots
        .iter()
        .flatten()
        .any(|spot| spot.region == region)
    {
        return None;
    }
    [
        shape.look.anal_color,
        shape.look.pectoral,
        shape.look.pelvic_color,
    ][index]
}

impl Surface {
    pub(super) fn paint(
        &self,
        mesh: &mut Mesh,
        depths: &mut Vec<f32>,
        fish: &FishPose<'_>,
        shape: &Caudal,
        index: usize,
        side: f32,
        girth: f32,
    ) {
        let near = side * fish.pose.yaw.cos() >= 0.;
        let profile =
            fish.elevation.is_some_and(|(sin, _)| sin.abs() < 0.0001) && fish.turning < 0.000001;
        if profile && !near {
            return;
        }
        let hd = fish.elevation.is_some() && !fish.neutral;
        let bundle = self.form == Form::Bundle;
        let rows = if !hd {
            8
        } else {
            match self.form {
                Form::Notched => WEB_ROWS,
                Form::Tail | Form::Paired => STEPS,
                Form::Bundle => 2 * STEPS,
                _ => WEB_ROWS,
            }
        };
        let cols = if hd {
            if self.form == Form::Notched {
                LAST
            } else {
                self.columns()
            }
        } else if index >= 3 {
            100
        } else {
            40
        };
        let light = fins::lit(fish.light, if near { 1. } else { 0.8 });
        let dye = dye(shape, index);
        let clear = shape.look.ornaments & guppy_garden::lineage::SHEER_FINS != 0;
        let base = self.rim[0];
        let stride = rows as u32 + 1;
        let first = mesh.vertices.len() as u32;
        mesh.vertices.reserve((rows + 1) * (cols + 1));
        mesh.indices.reserve(rows * cols * 6);
        for col in 0..=cols {
            let q = col as f32 / cols as f32;
            let ray = self.ray(q);
            let pleat = fan::Pleat::new(q, fish.pose.fin_phase, index == 3, fish.pose.yaw.cos());
            for row in 0..=rows {
                let t = row as f32 / rows as f32;
                let p = self.point(q, t, ray);
                let u = p.x.clamp(0., 1.);
                let (mid, tangent) = fish.spine.sample(u);
                let spine = (mid + tangent * (p.x - u), tangent);
                let (crest, valley) = fine_rays(q, t, bundle);
                let (relief, shade) = pleat.at(t);
                let wave = (fish.pose.fin_phase - 1.2 * t + q).sin() * fish.fin_motion(false);
                let sway = match index {
                    1 => side * (0.56 + 0.16 * wave),
                    2 => side * (0.14 + 0.09 * wave),
                    _ => 0.08 * wave,
                };
                let depth = if bundle {
                    // A folded web with a thicker set of ventral rays. Its
                    // cross section is fluted and tapers at both ends.
                    let section = (std::f32::consts::PI * q).sin();
                    let width = (self.sample(2. * STEPS as f32 * t)
                        - self.sample(LAST as f32 - 2. * STEPS as f32 * t))
                    .length();
                    let (_, _, sway) = fins::anal_flex(fish.pose, Sex::Sire, 0.61 - 0.103 * t);
                    width * (0.28 * section + 0.07 * crest) + 0.13 * (1. - shape.base) * t * sway
                } else {
                    let free = (p - ray[0]).length();
                    let arc = (q * std::f32::consts::PI).sin() * t * (1. - t);
                    side * girth
                        + free * (sway + 0.016 * relief + 0.003 * crest + side * 0.35 * arc)
                };
                let mut point = fish.spatial_point(p.x, p.y, depth, spine);
                if profile && index == 1 {
                    point.z = fish.length * (2. + 0.01 * index as f32);
                }
                let gain = 0.97
                    + if index >= 3 {
                        0.115 * shade
                    } else {
                        0.07 * shade
                    };
                let (uv, tint) = if let Some(rgb) = dye {
                    let glint = (0.5 + 0.5 * (t * 20. + q * 31.).sin()) * crest;
                    let highlight = 35. * crest + 21. * glint;
                    let gain = gain * (0.78 + 0.19 * crest + 0.07 * valley + 0.10 * t);
                    let [r, g, b] = std::array::from_fn(|i| {
                        ((rgb[i] as f32 * gain + highlight + i as f32 * 4.) * light[i] as f32
                            / 255.) as u8
                    });
                    let edge = (1. - smooth(0., 0.035, q.min(1. - q))) * t;
                    let membrane = if bundle {
                        43. + 66. * smooth(0.40, 0.83, q)
                    } else if index == 1 {
                        26.
                    } else {
                        34.
                    };
                    let alpha =
                        (membrane * (1. - 0.31 * t) + 131. * crest + 21. * edge + 7. * shade)
                            * (if clear { 0.64 } else { 1. })
                            * (0.55 + 0.45 * smooth(0., 0.17, t));
                    (
                        INNER_UV,
                        Color32::from_rgba_unmultiplied(r, g, b, alpha as u8),
                    )
                } else {
                    let mut tint = fins::lit(light, gain * (0.96 + 0.11 * crest));
                    if index >= 3 {
                        let blend = if index == 4 {
                            smooth(0.075, 0.28, t)
                        } else {
                            smooth(0., 0.16, t)
                        };
                        tint = tint.gamma_multiply(0.54 + 0.46 * blend);
                    }
                    let (angle, distance) = if matches!(self.form, Form::Notched) {
                        let direction = (self.rim[2 * STEPS] - base).normalized();
                        let sign =
                            cross(self.rim[STEPS] - base, self.rim[3 * STEPS] - base).signum();
                        (
                            (0.5 + sign * angle(direction, p - base) / std::f32::consts::PI)
                                .clamp(0., 1.),
                            t,
                        )
                    } else {
                        (q, t)
                    };
                    (trace_uv::sample(shape, index, angle, distance), tint)
                };
                fish.vertex(mesh, depths, point, uv, tint);
                if col > 0 && row > 0 {
                    let b = first + col as u32 * stride + row as u32;
                    if !(self.form == Form::Fan && col == cols
                        || row == 1
                            && matches!(self.form, Form::Tail | Form::Paired | Form::Bundle))
                    {
                        mesh.add_triangle(b - stride - 1, b - 1, b);
                    }
                    if !(self.form == Form::Fan && col == 1 || bundle && row == rows) {
                        mesh.add_triangle(b - stride - 1, b, b - stride);
                    }
                }
            }
        }
    }
}
