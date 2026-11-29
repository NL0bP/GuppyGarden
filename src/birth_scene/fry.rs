use super::{BirthSpace, Newborn};
use crate::egui::{Color32, Mesh, Painter, Pos2, Vec2, vec2};
use std::f32::consts::{FRAC_PI_2, PI};

pub(super) struct FryPose {
    pub(super) head: Pos2,
    angle: f32,
    pub(super) curl: f32,
    length: f32,
    beat: f32,
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

impl Newborn {
    pub(super) fn pose(&self, space: &BirthSpace, age: f32) -> FryPose {
        let length = space.dam_size * (0.245 + 0.055 * self.lane);
        let emerge = ease(age / self.emergence);
        // A newborn follows the dam only until it detaches.
        let vent = space.vent_at(self.at + age.min(self.emergence));
        let release = vent + vec2(self.drift * 0.07, 0.22) * length;
        let fall_time = if self.sinks_to_floor { 1.13 } else { 0.68 } / self.pace;
        let fall = ease((age - self.emergence) / fall_time);
        let depth = if self.sinks_to_floor {
            1.
        } else {
            0.28 + 0.50 * self.lane
        };
        let landing = vec2(
            self.drift * space.rect.width().min(space.rect.height() * 2.) * 0.105,
            (space.bed - length * 0.20 - release.y) * depth,
        );
        let rest = if self.sinks_to_floor {
            0.30 + 0.35 * self.lane
        } else {
            0.04
        };
        let swim_time = (age - self.emergence - fall_time - rest).max(0.) * self.pace;
        let unfold = ease(swim_time / 0.52);
        let rhythm = swim_time + 0.20 * ((swim_time * 2.8 + self.phase).sin() - self.phase.sin());
        let escape = 1. - (-rhythm * 0.88).exp();
        let landing_point = release + landing;
        let shelter = space.rect.min
            + space.rect.size()
                * vec2(
                    0.50 + self.side * (0.17 + 0.26 * self.lane),
                    0.46 + 0.39 * (self.phase * 0.5).sin().powi(2),
                );
        let mut head =
            vent + (release - vent) * emerge + landing * fall + (shelter - landing_point) * escape;
        head.y += length * 0.12 * (2.7 * swim_time + self.phase).sin() * escape;
        let down = FRAC_PI_2 - self.drift * 0.26;
        let along = if self.side > 0. { -0.08 } else { PI + 0.08 };
        FryPose {
            head,
            angle: down + (along - down) * unfold,
            curl: (1. - unfold)
                * if self.sinks_to_floor {
                    1.
                } else {
                    0.94 - 0.58 * fall
                },
            length,
            beat: swim_time * 14. + self.phase,
        }
    }

    pub(super) fn paint(&self, painter: &Painter, space: &BirthSpace, age: f32) {
        let pose = self.pose(space, age);
        // From snout to tail: rounded head, yolk belly, a slender peduncle and clear finfold.
        let radii = [
            0.025, 0.108, 0.142, 0.133, 0.092, 0.058, 0.042, 0.030, 0.025, 0.053, 0.073, 0.047,
        ];
        let mut body = Mesh::default();
        let mut point = pose.head;
        let mut eye = point;
        let mut yolk = point;
        for (i, radius) in radii.into_iter().enumerate() {
            let u = i as f32 / (radii.len() - 1) as f32;
            let bend = self.side * pose.curl * 5.6 * u.powf(1.12);
            let flick = (1. - pose.curl) * u * u * 0.55 * (pose.beat - u * 5.).sin();
            let axis = Vec2::angled(pose.angle + bend + flick);
            let normal = vec2(-axis.y, axis.x);
            if i > 0 {
                point -= axis * (pose.length / (radii.len() - 1) as f32);
            }
            let fin = i >= 8;
            let back = if fin {
                [214, 224, 196, 108]
            } else if self.pale {
                [228, 213, 161, 227]
            } else {
                [161, 163, 134, 239]
            };
            let core = if fin {
                [179, 194, 153, 119]
            } else if self.pale {
                [240, 209, 148, 241]
            } else {
                [214, 193, 154, 246]
            };
            let belly = if fin {
                [216, 230, 207, 70]
            } else {
                [233, 220, 191, 169]
            };
            let dorsal = normal * -self.side;
            let width = pose.length * radius;
            // The transparent median finfold follows the spine while the body is curled.
            let fold = (1. - ((u - 0.58) / 0.32).powi(2)).max(0.) * pose.length * 0.075;
            for (offset, [r, g, b, a]) in [
                (width + fold, [202, 217, 198, 52]),
                (width, back),
                (0., core),
                (-width, belly),
                (-width - 0.48 * fold, [198, 214, 200, 42]),
            ] {
                body.colored_vertex(
                    point + dorsal * offset,
                    Color32::from_rgba_unmultiplied(r, g, b, a),
                );
            }
            if i == 1 {
                eye = point + dorsal * (0.025 * pose.length);
            }
            if i == 3 {
                yolk = point - dorsal * (0.039 * pose.length);
            }
            if i > 0 {
                let a = (i as u32 - 1) * 5;
                for n in a..a + 4 {
                    body.add_triangle(n, n + 1, n + 5);
                    body.add_triangle(n + 1, n + 6, n + 5);
                }
            }
        }
        painter.add(body);
        painter.circle_filled(
            yolk,
            pose.length * 0.055,
            Color32::from_rgba_unmultiplied(231, 187, 120, 175),
        );
        painter.circle_filled(eye, pose.length * 0.083, Color32::from_rgb(199, 187, 141));
        painter.circle_filled(eye, pose.length * 0.059, Color32::from_rgb(30, 34, 32));
        painter.circle_filled(
            eye - vec2(0.018, 0.021) * pose.length,
            pose.length * 0.017,
            Color32::from_white_alpha(210),
        );
    }
}
