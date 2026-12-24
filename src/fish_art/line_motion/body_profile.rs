//! Local contour displacement retains the detailed surface between editable stations.
use super::*;

pub(crate) const BODY_STATIONS: [f32; 9] = [0., 0.12, 0.24, 0.38, 0.52, 0.66, 0.80, 0.92, 1.];
type Points = [[[i32; 2]; 9]; 2];

// A shape-preserving Hermite curve. Shared harmonic slopes avoid overshoots
// beside a narrow peduncle or chin, while all authored knots remain exact.
fn curve(points: &[Vec2; 9], t: f32) -> Vec2 {
    let t = t.clamp(0., 1.);
    let i = BODY_STATIONS
        .partition_point(|&x| x <= t)
        .saturating_sub(1)
        .min(7);
    let x = BODY_STATIONS[i];
    let span = BODY_STATIONS[i + 1] - x;
    let slope = |j: usize, axis: usize| {
        let secant = |k: usize| {
            (points[k + 1][axis] - points[k][axis]) / (BODY_STATIONS[k + 1] - BODY_STATIONS[k])
        };
        if j == 0 {
            return secant(0);
        }
        if j == 8 {
            return secant(7);
        }
        let a = secant(j - 1);
        let b = secant(j);
        if a * b <= 0. {
            0.
        } else {
            2. * a * b / (a + b)
        }
    };
    let f = (t - x) / span;
    let u = 1. - f;
    let start = vec2(slope(i, 0), slope(i, 1));
    let end = vec2(slope(i + 1, 0), slope(i + 1, 1));
    points[i] * (u * u * (1. + 2. * f))
        + points[i + 1] * (f * f * (3. - 2. * f))
        + span * f * u * (start * u - end * f)
}

fn decode(points: Points) -> [[Vec2; 9]; 2] {
    points.map(|side| side.map(|[x, y]| vec2(x as f32, y as f32) / 1000.))
}

fn reference(shape: &Caudal) -> Points {
    let (root, axis) = traced::body_frame(shape);
    let up = axis.rot90();
    std::array::from_fn(|side| {
        std::array::from_fn(|i| {
            let p = if shape.volume {
                volume::profile_edge(shape, BODY_STATIONS[i], side)
            } else {
                let src = tail_root(shape.sex) + BODY_STATIONS[i] * (LIP - tail_root(shape.sex));
                let (top, bottom) = motion::body_section(shape.sex, src);
                let depth = shape.depth_scale(shape.sex, src);
                let v = shape.shoulder_v(src, if side == 0 { top } else { bottom }, depth);
                vec2(
                    shape.body_station(shape.sex, src),
                    shape.body_y(Caudal::body_anchor(shape.sex, top, bottom), v, depth),
                )
            } - root;
            [axis, up].map(|v| (1000. * p.dot(v) / axis.length_sq().max(1e-12)).round() as i32)
        })
    })
}

pub(crate) fn body_landmarks(sex: Sex, look: Appearance) -> Points {
    if let Some(points) = look.body_contour {
        return points;
    }
    let source = skin::reference(sex, false);
    let mut shape = Caudal::new(sex, look, source.height() as f32 / source.width() as f32);
    shape.volume = true;
    reference(&shape)
}

// Traced tail sockets use the same normalized frame as the body editor.
pub(super) fn tail_socket_offsets(sex: Sex, look: &Appearance) -> [Vec2; 2] {
    let Some(points) = look.body_contour else {
        return [Vec2::ZERO; 2];
    };
    let natural = body_landmarks(
        sex,
        Appearance {
            body_contour: None,
            ..*look
        },
    );
    let position = |[x, y]: [i32; 2]| vec2(x as f32, y as f32) / 1000.;
    std::array::from_fn(|side| position(points[side][0]) - position(natural[side][0]))
}

pub(crate) fn body_profile_curve(points: Points, side: usize, t: f32) -> Vec2 {
    curve(&decode(points)[side], t)
}

pub(super) struct Deformation {
    delta: [[Vec2; 9]; 2],
    axis: Vec2,
}

impl Deformation {
    pub(super) fn new(shape: &Caudal) -> Option<Self> {
        let points = decode(shape.look.body_contour?);
        let natural = decode(reference(shape));
        Some(Self {
            delta: std::array::from_fn(|side| {
                std::array::from_fn(|i| points[side][i] - natural[side][i])
            }),
            axis: traced::body_frame(shape).1,
        })
    }

    pub(super) fn offset(&self, shape: &Caudal, src: f32, across: f32) -> Vec2 {
        let t = (src - tail_root(shape.sex)) / (LIP - tail_root(shape.sex));
        // Free membranes translate with their insertion rather than stretching
        // as an extrapolation of the body thickness.
        let a = curve(&self.delta[0], t);
        let b = curve(&self.delta[1], t);
        let p = egui::lerp(a..=b, across.clamp(0., 1.));
        self.axis * p.x + self.axis.rot90() * p.y
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use guppy_garden::lineage::{Genome, Strain};

    #[test]
    fn traced_default_body_is_an_exact_noop_for_both_sexes() {
        for sex in [Sex::Dam, Sex::Sire] {
            let mut look = Genome::founder(Strain::ScarletFan, sex).appearance(sex);
            look.body_contour = Some(body_landmarks(sex, look));
            let source = skin::reference(sex, false);
            let mut shape = Caudal::new(sex, look, source.height() as f32 / source.width() as f32);
            shape.volume = true;
            for i in 0..=200 {
                let src = tail_root(sex) + (LIP - tail_root(sex)) * i as f32 / 200.;
                assert_eq!(shape.body_offset(src, 0.2), Vec2::ZERO);
                assert_eq!(shape.body_offset(src, 0.8), Vec2::ZERO);
            }
        }
    }

    #[test]
    fn a_local_edit_hits_its_knot_without_moving_remote_body_sections() {
        let mut points = [Vec2::ZERO; 9];
        points[4] = vec2(0.02, 0.08);
        assert_eq!(curve(&points, BODY_STATIONS[4]), points[4]);
        assert_eq!(curve(&points, BODY_STATIONS[2]), Vec2::ZERO);
        assert_eq!(curve(&points, BODY_STATIONS[6]), Vec2::ZERO);
        for i in 0..=1000 {
            let p = curve(&points, i as f32 / 1000.);
            assert!(p.x >= 0. && p.x <= 0.020001 && p.y >= 0. && p.y <= 0.080001);
        }
    }
    #[test]
    fn editing_the_lip_does_not_rotate_the_tail_in_the_photo_overlay() {
        for sex in [Sex::Dam, Sex::Sire] {
            let original = Genome::founder(Strain::ScarletFan, sex).appearance(sex);
            let mut profile = body_landmarks(sex, original);
            for side in &mut profile {
                side[8][0] += 30;
                side[8][1] += 60;
            }
            let edited = Appearance {
                body_contour: Some(profile),
                ..original
            };
            let tail_vertices = |look| {
                let output = egui::Context::default().run(Default::default(), |ctx| {
                    crate::app::set_line_fish_mode(ctx, true);
                    let painter = ctx.layer_painter(egui::LayerId::background());
                    crate::fish_art::photo_overlay(
                        &painter,
                        sex,
                        look,
                        pos2(640., 240.),
                        pos2(360., 240.),
                    );
                });
                output
                    .shapes
                    .into_iter()
                    .flat_map(|shape| match shape.shape {
                        egui::Shape::Mesh(mesh) => mesh
                            .vertices
                            .iter()
                            .filter(|v| v.pos.x < 330.)
                            .map(|v| v.pos)
                            .collect::<Vec<_>>(),
                        _ => Vec::new(),
                    })
                    .collect::<Vec<_>>()
            };
            let before = tail_vertices(original);
            let after = tail_vertices(edited);
            assert!(!before.is_empty());
            assert_eq!(before.len(), after.len());
            assert!(
                before
                    .into_iter()
                    .zip(after)
                    .all(|(a, b)| a.distance(b) < 0.001)
            );
        }
    }
}
