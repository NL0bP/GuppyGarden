//! All traced fins use the same local frame and the same three edge rays.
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

fn body_frame(shape: &Caudal) -> (Vec2, Vec2) {
    if shape.volume {
        let root = vec2(shape.base, 0.);
        (root, volume::mouth_station(shape) - root)
    } else {
        let (root, aft) = shape.caudal_axis(shape.sex);
        (root, -aft)
    }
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
const STEPS: usize = 32;
const LAST: usize = STEPS * 4;

// Reserve most of the photographic rays for the free edge.
fn fan_fraction(i: usize) -> f32 {
    let q = i as f32 / LAST as f32;
    if q < 0.25 {
        q * 0.4
    } else if q > 0.75 {
        1. - (1. - q) * 0.4
    } else {
        0.1 + (q - 0.25) * 1.6
    }
}

pub(crate) fn fan_outline(points: [Vec2; 4], dorsal: bool) -> [Vec2; LAST + 1] {
    let edge = std::array::from_fn::<_, 4, _>(|i| points[(i + 1) % 4] - points[i]);
    let tangent = std::array::from_fn::<_, 4, _>(|i| {
        let incoming = edge[(i + 3) % 4];
        let outgoing = edge[i];
        let len = incoming.length().min(outgoing.length());
        (incoming.normalized() + outgoing.normalized()).normalized() * (len * 0.41)
    });
    let crossed = matches!(split(points), Split::Cross(..));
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
        if crossed {
            return a + edge[k] * t;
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
        let q = fan_fraction(i);
        let (wave, _) = fan::Pleat::new(q, 0., dorsal, 1.).at(1.);
        let ripple = 0.033 * wave * (7. * t.min(u)).min(1.);
        p + (p - points[0]) * ripple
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
    let [base, rear, peak, front] = points.map(|p| root + axis * p.x + axis.rot90() * p.y);
    let rim = [rear, peak, front];
    let boundary = [base, rear, peak, front];
    let split = split(boundary);
    let fan = index >= 3 && !matches!(split, Split::Cross(..));
    let outline = fan.then(|| fan_outline(boundary, index == 3));
    let hub = match split {
        Split::Diagonal => {
            let d = front - rear;
            rear + d * ((base - rear).dot(d) / d.length_sq().max(f32::EPSILON)).clamp(0.08, 0.92)
        }
        _ => base,
    };
    // A deeply indented edge needs an internal triangulation hub. Keep
    // pigment rays anchored at the socket even when that hub moves.
    let polar = outline
        .as_ref()
        .filter(|_| {
            matches!(split, Split::Diagonal) || angle(rear - base, front - base).abs() > 2.5
        })
        .map(|rim| {
            let center = (peak - base).normalized();
            let direction = cross(rear - base, front - base).signum();
            let mut lo = 0_f32;
            let mut hi = 0_f32;
            let mut radius = 0_f32;
            for &p in &rim[1..LAST] {
                let a = direction * angle(center, p - base);
                lo = lo.min(a);
                hi = hi.max(a);
                radius = radius.max((p - base).length());
            }
            (
                center,
                direction,
                lo,
                (hi - lo).max(0.001),
                radius.max(0.001),
            )
        });
    let near = side * fish.pose.yaw.cos() >= 0.;
    let side_view =
        fish.elevation.is_some_and(|(sin, _)| sin.abs() < 0.0001) && fish.turning < 0.000001;
    if side_view && !near {
        return true;
    }
    let light = fins::lit(fish.light, if near { 1. } else { 0.8 });
    let first = mesh.vertices.len() as u32;
    let rows = NODES.len() as u32;
    let cols = if fan { LAST } else { 20 };
    for col in 0..=cols {
        let q = if fan {
            fan_fraction(col)
        } else {
            col as f32 / cols as f32
        };
        let segment = usize::from(q >= 0.5);
        let tip = egui::lerp(rim[segment]..=rim[segment + 1], 2. * q - segment as f32);
        let seam = NODES[3];
        let fold =
            fan.then(|| fan::Pleat::new(q, fish.pose.fin_phase, index == 3, fish.pose.yaw.cos()));
        let (start, via, end) = if let Some(ref outline) = outline {
            (hub, hub + (outline[col] - hub) * seam, outline[col])
        } else {
            match split {
                Split::Fan => (base, base + (tip - base) * seam, tip),
                Split::Diagonal => (base, egui::lerp(rear..=front, q), tip),
                Split::Cross(x, true) => {
                    (egui::lerp(base..=front, q), x, egui::lerp(rear..=peak, q))
                }
                Split::Cross(x, false) => {
                    (egui::lerp(base..=rear, q), x, egui::lerp(front..=peak, q))
                }
            }
        };
        for (row, &t) in NODES.iter().enumerate() {
            let p = if t <= seam {
                egui::lerp(start..=via, t / seam)
            } else {
                egui::lerp(via..=end, (t - seam) / (1. - seam))
            };
            let (q, radial) = if let Some((center, dir, lo, span, radius)) = polar {
                let ray = p - base;
                let fraction = (dir * angle(center, ray) - lo) / span;
                (fraction.clamp(0., 1.), ray.length() / radius)
            } else {
                (q, t)
            };
            let u = p.x.clamp(0., 1.);
            let (mid, tangent) = fish.spine.sample(u);
            let spine = (mid + tangent * (p.x - u), tangent);
            let wave = (fish.pose.fin_phase - 1.2 * t + q).sin() * fish.fin_motion(false);
            let sway = match index {
                1 => side * (0.34 + 0.23 * wave),
                2 => side * (0.14 + 0.09 * wave),
                _ => 0.08 * wave,
            };
            let (relief, shade) = if polar.is_some() {
                fan::Pleat::new(q, fish.pose.fin_phase, index == 3, fish.pose.yaw.cos()).at(radial)
            } else {
                fold.as_ref().map_or((0., 0.), |f| f.at(t))
            };
            let depth = side * girth + (p - base).length() * (sway + 0.065 * relief);
            let light = if fan {
                fins::lit(light, 0.98 + 0.23 * shade)
            } else {
                light
            };
            let mut point = fish.spatial_point(p.x, p.y, depth, spine);
            // Show the entire traced membrane over the flank in profile.
            // In rotated views preserve physical occlusion and paired fins.
            if side_view {
                point.z = fish.length * (2. + 0.01 * index as f32);
            }
            fish.vertex(
                mesh,
                depths,
                point,
                trace_uv::sample(shape, index, q, radial),
                light,
            );
            if col > 0 && row > 0 {
                let b = first + col as u32 * rows + row as u32;
                mesh.add_triangle(b - rows - 1, b - 1, b);
                mesh.add_triangle(b - rows - 1, b, b - rows);
            }
        }
    }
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
                let uv = trace_uv::sample(&Caudal::new(sex, look, 0.5), 4, 0., 1.);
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
                    let guide = if i >= 3 {
                        fan_outline(points, i == 3).to_vec()
                    } else {
                        points.to_vec()
                    };
                    for p in guide {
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
