//! Traced fins share a mouth-to-peduncle frame in the model and on the photo.
mod web;
use super::*;

fn angle(a: Vec2, b: Vec2) -> f32 {
    cross(a, b).atan2(a.dot(b))
}

fn decode(points: [[i32; 2]; 4]) -> [Vec2; 4] {
    points.map(|[x, y]| vec2(x as f32, y as f32) / 1000.)
}

pub(crate) fn contour_dimensions(index: usize, points: [[i32; 2]; 4]) -> [u16; 2] {
    let [base, a, b, c] = decode(points);
    let pct = |n: f32| (100. * n.abs()).round() as u16;
    match index {
        3 => {
            let lo = base.min(a).min(b).min(c);
            let hi = base.max(a).max(b).max(c);
            [pct(hi.x - lo.x), pct(hi.y - lo.y)]
        }
        4 => [
            pct(b.x - base.x),
            angle(a - base, c - base).abs().to_degrees().round() as u16,
        ],
        _ => [100, 100],
    }
}

// Read the original coordinates without re-fitting to integer percentages.
// The sliders are relative to the measurements at the time of tracing.
pub(crate) fn fin_landmarks(look: &Appearance, index: usize) -> Option<[Vec2; 4]> {
    use VisualMeasure::*;
    let points = look.fin_contours[index]?;
    let [base, rear, peak, front] = decode(points);
    let [size, width] = [
        [AnalScale, AnalSpread],
        [PectoralScale, PectoralSpread],
        [PelvicScale, PelvicSpread],
        [DorsalLength, DorsalHeight],
        [TailLength, TailAngle],
    ][index]
        .map(|m| look.dimension(m));
    let [initial, opening] = contour_dimensions(index, points);
    if [size, width] == [initial, opening] {
        return Some([base, rear, peak, front]);
    }
    let factor = |value: u16, from: u16| {
        if value == from {
            1.
        } else {
            f32::from(value) / f32::from(from.max(1))
        }
    };
    let scale = factor(size, initial);
    let spread = factor(width, opening);
    let [a, b, c] = [rear - base, peak - base, front - base];
    let rim = match index {
        3 => [a, b, c].map(|p| vec2(p.x * scale, p.y * spread)),
        4 => {
            // Rotate the two marginal rays equally in opposite directions.
            // Neither their lengths nor the middle ray are symmetrised.
            let old = angle(a, c);
            let shift = if width == opening {
                0.
            } else {
                (f32::from(width).to_radians().copysign(old) - old) * 0.5
            };
            let rotate = egui::emath::Rot2::from_angle(shift);
            [rotate.inverse() * a, b, rotate * c].map(|p| p * scale)
        }
        _ => {
            let normal = if b == Vec2::ZERO {
                vec2(1., 0.)
            } else {
                b.normalized().rot90()
            };
            [a, b, c].map(|p| (p + normal * (p.dot(normal) * (spread - 1.))) * scale)
        }
    };
    Some([base, base + rim[0], base + rim[1], base + rim[2]])
}

pub(super) fn body_frame(shape: &Caudal) -> (Vec2, Vec2) {
    if shape.volume {
        // The female peduncle sits below the middle row of the source.
        // Match the visible insertion rather than the centre of the bitmap.
        let (top, bottom) = motion::body_section(shape.sex, tail_root(shape.sex));
        let mid = 0.5 * (top + bottom);
        let root = vec2(shape.base, shape.body_y(mid, mid, 1.));
        (root, volume::mouth_station(shape) - root)
    } else {
        let (root, aft) = shape.caudal_axis(shape.sex);
        (root, -aft)
    }
}

// Use the same anatomical stations and body profile as the unedited
// adult. Convert the attachment back to the editor's mouth–joint frame.
pub(crate) fn fin_sockets(ctx: &egui::Context, sex: Sex, look: Appearance) -> [Vec2; 4] {
    let source = skin::reference(sex, false);
    let mut shape = Caudal::new(sex, look, source.height() as f32 / source.width() as f32);
    shape.volume = super::super::line_skin::volume_enabled(ctx);
    let (root, axis) = body_frame(&shape);
    let (chest, insertion) = fins::insertion(sex);
    let stations = match sex {
        Sex::Dam => [
            0.45,
            chest,
            if shape.volume {
                0.590
            } else {
                pelvic::INSERTION
            },
            0.495,
        ],
        Sex::Sire => [0.636, chest, 0.708, 0.677],
    };
    std::array::from_fn(|i| {
        let src = stations[i];
        let (top, mut bottom) = motion::body_section(sex, src);
        if shape.volume && sex == Sex::Dam {
            bottom = volume::female_belly(src, bottom);
        }
        let depth = shape.depth_scale(sex, src);
        let v = match i {
            0 => bottom - (bottom - top) * 0.035,
            1 => insertion,
            2 => bottom - (bottom - top) * if shape.volume { 0.038 } else { 0.065 },
            _ => top + (bottom - top) * 0.055,
        };
        let y = shape.body_y(
            Caudal::body_anchor(sex, top, bottom),
            shape.shoulder_v(src, v, depth),
            depth,
        );
        let offset = vec2(shape.body_station(sex, src), y) - root;
        vec2(offset.dot(axis), offset.dot(axis.rot90())) / axis.length_sq().max(1e-12)
    })
}

// A single fan from the socket fills a notch if a side corner is concave.
// Route the rays through the interior diagonal instead. If edges cross,
// both lobes meet at the intersection, with no overlapping triangles.
enum Split {
    Fan,
    Diagonal,
    Cross(Vec2, bool),
}

fn cross(a: Vec2, b: Vec2) -> f32 {
    a.x * b.y - a.y * b.x
}

fn split([a, b, c, d]: [Vec2; 4]) -> Split {
    if cross(c - a, b - a) * cross(c - a, d - a) <= 0. && a != c {
        return Split::Fan;
    }
    if cross(d - b, a - b) * cross(d - b, c - b) <= 0. {
        return Split::Diagonal;
    }
    for (p, q, r, s, first) in [(a, b, c, d, true), (b, c, d, a, false)] {
        let denom = cross(q - p, s - r);
        if denom != 0. {
            let t = cross(r - p, s - r) / denom;
            let u = cross(r - p, q - p) / denom;
            if (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u) {
                return Split::Cross(p + (q - p) * t, first);
            }
        }
    }
    Split::Fan
}

// The four clicks are interpolated knots, not Bezier handles. Use the same
// rim for the guide and the membrane, including the small pleats at the hem.
const STEPS: usize = 80;
const LAST: usize = STEPS * 4;

pub(crate) fn fan_outline(
    points: [Vec2; 4],
    index: usize,
    sex: Sex,
    frame: [Vec2; 2],
    look: &Appearance,
) -> [Vec2; LAST + 1] {
    web::Surface::new(points, index, sex, frame, look).guide()
}

pub(crate) fn ray_handles(
    points: [Vec2; 4],
    index: usize,
    sex: Sex,
    frame: [Vec2; 2],
    look: &Appearance,
) -> [[Vec2; 2]; 15] {
    web::Surface::new(points, index, sex, frame, look).handles()
}

fn outline(points: [Vec2; 4], index: usize, sex: Sex, joint: [Vec2; 2]) -> [Vec2; LAST + 1] {
    let edge = std::array::from_fn::<_, 4, _>(|i| points[(i + 1) % 4] - points[i]);
    let tangent = std::array::from_fn::<_, 4, _>(|i| {
        let incoming = edge[(i + 3) % 4];
        let outgoing = edge[i];
        let len = incoming.length().min(outgoing.length());
        (incoming.normalized() + outgoing.normalized()).normalized() * (len * 0.41)
    });
    let straight = matches!(split(points), Split::Cross(..));
    std::array::from_fn(|i| {
        if i % STEPS == 0 {
            return points[(i / STEPS) % 4];
        }
        let k = i / STEPS;
        let next = (k + 1) % 4;
        let t = (i % STEPS) as f32 / STEPS as f32;
        let u = 1. - t;
        let a = points[k];
        let b = points[next];
        if straight {
            return a + edge[k] * t;
        }
        let cubic = |a: Vec2, b: Vec2, start: Vec2, end: Vec2, t: f32| {
            let u = 1. - t;
            a + (b - a) * t * t * (3. - 2. * t) + 3. * t * u * (start * u - end * t)
        };
        if index == 4 && joint[0] != Vec2::ZERO && (k == 0 || k == 3) {
            let lower = k == 3;
            let turn = if lower { LAST - i } else { i };
            let socket = joint[usize::from(lower)];
            let root = points[0] + socket;
            if turn <= STEPS / 8 {
                return points[0] + socket * (turn as f32 / (STEPS / 8) as f32);
            }
            let at = (turn - STEPS / 8) as f32 / (STEPS - STEPS / 8) as f32;
            let tip = if lower { points[3] } else { points[1] };
            let reach = tip - root;
            let normal = (joint[1] - joint[0]).normalized();
            let lead = reach - normal * reach.dot(normal) * 0.46;
            let aft = points[2] - points[0];
            let end = (aft - normal * aft.dot(normal)).normalized() * 0.18 * reach.length();
            return cubic(root, tip, lead * 0.25, end, at);
        }
        if index == 0 && sex == Sex::Sire {
            // The broad membrane folds into a slender bundle. Keep both
            // width handles and the free tip exactly at their landmarks.
            let axis = points[2] - points[0];
            let side = if k < 2 { points[1] } else { points[3] };
            let offset = side - points[0];
            let transverse = offset - axis * (offset.dot(axis) / axis.length_sq().max(1e-12));
            let out = k == 1 || k == 2;
            let f = if k == 0 || k == 2 { t } else { u };
            let end = if out { points[2] } else { points[0] };
            let width = if out {
                (0.32 + 0.68 * smooth(0.39, 0.84, f)) * (1. - (1. - f).powi(19)).sqrt()
            } else {
                (1. - (1. - f).powi(7)).sqrt() * (1. + 0.19 * (std::f32::consts::PI * f).sin())
            };
            return end + (side - end) * f + transverse * (width - f);
        }
        if index == 3 || index == 0 {
            let normal = edge[0].normalized().rot90();
            let outward = normal * (points[2] - a).dot(normal);
            if k == 0 {
                // A short, curved insertion follows the belly or back.
                // Long, swept dorsals reach the peduncle before rising.
                let f = if index == 3 {
                    t * t
                } else {
                    t * (0.50 + 0.50 * t)
                };
                let bow = if index == 3 { 0.19 } else { 0.11 };
                return a + edge[0] * f - outward * bow * 4. * f * (1. - f);
            }
            if k == 1 {
                let lead = edge[k] + edge[0] * if index == 3 { 0.41 } else { 0.49 };
                let start = lead.normalized() * edge[k].length() * 0.43;
                let apex = if index == 3 {
                    (points[3] - points[1]).normalized() * 0.22 + tangent[next].normalized() * 0.78
                } else {
                    tangent[next].normalized()
                };
                return cubic(a, b, start, apex * edge[k].length() * 0.36, t);
            }
            let end = if next == 0 {
                edge[k] * 0.30
            } else {
                tangent[next]
            };
            return cubic(a, b, tangent[k], end, t);
        }
        if index == 4 && (k == 1 || k == 2) {
            // The profile is broad between the two marginal rays.
            // Keep the high and low landmarks tangent to the body axis.
            let across = points[3] - points[1];
            let axial = points[2] - points[0];
            let axial = axial - across * (axial.dot(across) / across.length_sq().max(1e-12));
            let handle = axial.normalized() * 0.53 * edge[k].length();
            let middle = across * 0.155;
            let p = if k == 1 {
                cubic(a, b, handle, middle, t)
            } else {
                cubic(a, b, middle, -handle, t)
            };
            let q = (i - STEPS) as f32 / (2 * STEPS) as f32;
            let (wave, _) = fan::Pleat::new(q, 0., false, 1.).at(1.);
            let ripple = (0.010 * wave + 0.003 * (q * 121.).sin() + 0.002 * (q * 259.).sin())
                * (8. * t.min(u)).min(1.);
            return p + (p - points[0]) * ripple;
        }
        let h0 = if k == 0 {
            (edge[k] - tangent[next]) * 0.5
        } else {
            tangent[k]
        };
        let h1 = if next == 0 {
            (edge[k] - tangent[k]) * 0.5
        } else {
            tangent[next]
        };
        let p = a + (b - a) * (t * t * (3. - 2. * t)) + 3. * t * u * (u * h0 - t * h1);
        p
    })
}

pub(super) fn paint(
    mesh: &mut Mesh,
    depths: &mut Vec<f32>,
    fish: &FishPose<'_>,
    shape: &Caudal,
    index: usize,
    side: f32,
    girth: f32,
) -> bool {
    let Some(points) = fin_landmarks(&shape.look, index) else {
        return false;
    };
    let (root, axis) = body_frame(shape);
    let boundary = points.map(|p| root + axis * p.x + axis.rot90() * p.y);
    let web = web::Surface::new(
        boundary,
        index,
        shape.sex,
        [axis, axis.rot90()],
        &shape.look,
    );
    web.paint(mesh, depths, fish, shape, index, side, girth);
    true
}

#[test]
fn broadside_vertices_match_the_guide() {
    use crate::fish_art::{LineView, draw_line_at_age};
    use guppy_garden::lineage::{GenotypeSpec, Strain};
    let contours = [
        [[400, -115], [180, -140], [-41, -854], [340, -180]],
        [[730, -20], [570, 34], [530, -165], [670, -122]],
        [[540, -120], [430, -160], [440, -305], [512, -206]],
        [[461, 112], [-120, 210], [90, 836], [310, 264]],
        [[0, 0], [-511, 440], [-655, -26], [-488, -416]],
    ];
    for sex in [Sex::Dam, Sex::Sire] {
        let mut spec = GenotypeSpec::from_strain(Strain::ScarletFan, sex);
        use VisualMeasure::*;
        for (i, measures) in [
            [AnalScale, AnalSpread],
            [PectoralScale, PectoralSpread],
            [PelvicScale, PelvicSpread],
            [DorsalLength, DorsalHeight],
            [TailLength, TailAngle],
        ]
        .into_iter()
        .enumerate()
        {
            spec.set_fin_contour(i, Some(contours[i]));
            for (m, v) in measures.into_iter().zip(contour_dimensions(i, contours[i])) {
                spec.set_adult_measure(m, v);
            }
        }
        for i in 0..5 {
            spec.set_fin_ray(i, 2, Some([[7, 11], [-38, 40]]));
            spec.set_fin_ray(i, 6, Some([[-3, 5], [21, -47]]));
        }
        let look = spec.build().unwrap().appearance(sex);
        for volume in [true, false] {
            for yaw in [0., std::f32::consts::PI] {
                let mut mouth = Pos2::ZERO;
                let out = egui::Context::default().run(Default::default(), |ctx| {
                    crate::app::set_line_fish_mode(ctx, volume);
                    let center = pos2(380., 200.);
                    let p = ctx
                        .layer_painter(egui::LayerId::background())
                        .with_clip_rect(egui::Rect::from_center_size(center, vec2(760., 400.)));
                    let mut pose = Pose::portrait(center, 270., 1., 0.);
                    pose.yaw = yaw;
                    mouth = draw_line_at_age(
                        &p,
                        sex,
                        look,
                        pose,
                        LineView::Inspection(0.),
                        BroodAge::ADULT,
                    )
                    .unwrap()
                    .mouth;
                });
                let mesh = out
                    .shapes
                    .iter()
                    .find_map(|s| {
                        if let egui::Shape::Mesh(m) = &s.shape {
                            Some(m)
                        } else {
                            None
                        }
                    })
                    .unwrap();
                let uv = trace_uv::sample(&Caudal::new(sex, look, 0.5), 4, 0., 0.);
                let joint = mesh
                    .vertices
                    .iter()
                    .find(|v| v.uv.distance(uv) < 0.000001)
                    .unwrap()
                    .pos;
                let axis = mouth - joint;
                assert!(axis.length() > 30.);
                for (i, raw) in contours.into_iter().enumerate() {
                    let points = decode(raw);
                    let guide = fan_outline(points, i, sex, [vec2(1., 0.), vec2(0., 1.)], &look);
                    let handles = ray_handles(points, i, sex, [vec2(1., 0.), vec2(0., 1.)], &look);
                    for p in guide
                        .into_iter()
                        .step_by(if matches!(split(points), Split::Cross(..)) {
                            STEPS
                        } else if i < 3 {
                            4
                        } else {
                            1
                        })
                        .chain(handles.into_iter().flatten())
                    {
                        let expected = joint + axis * p.x + axis.rot90() * p.y * yaw.cos().signum();
                        let error = mesh
                            .vertices
                            .iter()
                            .map(|v| v.pos.distance(expected))
                            .fold(f32::INFINITY, f32::min);
                        assert!(
                            error < 0.003,
                            "{sex:?} {volume} {yaw} fin {i} {p:?} error {error} joint {joint:?} mouth {mouth:?}"
                        );
                    }
                }
            }
        }
    }
}
