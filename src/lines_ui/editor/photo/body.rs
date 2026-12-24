use super::*;
use crate::fish_art::{body_landmarks, body_profile_curve};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct BodyPoint {
    side: usize,
    station: usize,
}

impl BodyPoint {
    pub(super) fn label(self) -> String {
        let edge = if self.side == 0 {
            pick("Спина", "Back")
        } else {
            pick("Живот", "Belly")
        };
        format!("{edge} · {}", self.station + 1)
    }
}

pub(super) struct Profile {
    knots: [[[i32; 2]; 9]; 2],
    root: Pos2,
    axis: egui::Vec2,
    up: egui::Vec2,
}

impl Profile {
    fn project(&self, p: egui::Vec2) -> Pos2 {
        self.root + self.axis * p.x + self.up * p.y
    }

    pub(super) fn position(&self, point: BodyPoint) -> Pos2 {
        let [x, y] = self.knots[point.side][point.station];
        self.project(vec2(x as f32, y as f32) / 1000.)
    }

    pub(super) fn positions(&self) -> impl Iterator<Item = (BodyPoint, Pos2)> + '_ {
        (0..2).flat_map(move |side| {
            (0..9).map(move |station| {
                let point = BodyPoint { side, station };
                (point, self.position(point))
            })
        })
    }

    pub(super) fn nearest(&self, p: Pos2, scale: f32, visible: Rect) -> Option<BodyPoint> {
        self.positions()
            .filter(|(_, position)| visible.contains(*position))
            .map(|(point, position)| (point, position.distance(p) * scale))
            .filter(|(_, distance)| *distance <= 8.)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(point, _)| point)
    }

    pub(super) fn paint(
        &self,
        painter: &egui::Painter,
        screen: impl Fn(Pos2) -> Pos2,
        active: Option<Handle>,
    ) {
        let colors = [
            Color32::from_rgb(150, 231, 255),
            Color32::from_rgb(255, 190, 146),
        ];
        for (side, color) in colors.into_iter().enumerate() {
            let line: Vec<_> = (0..=96)
                .map(|i| screen(self.project(body_profile_curve(self.knots, side, i as f32 / 96.))))
                .collect();
            painter.add(egui::Shape::line(
                line.clone(),
                (3., Color32::from_black_alpha(170)),
            ));
            painter.add(egui::Shape::line(line, (1.4, color)));
        }
        for (point, at) in self.positions() {
            let center = screen(at);
            let r = if active == Some(Handle::Body(point)) {
                6.
            } else {
                4.
            };
            painter.add(egui::Shape::convex_polygon(
                vec![
                    center - vec2(r, 0.),
                    center + vec2(0., r),
                    center + vec2(r, 0.),
                    center - vec2(0., r),
                ],
                Color32::from_rgb(8, 28, 34),
                (1.5, colors[point.side]),
            ));
        }
    }
}

impl Photo {
    pub(super) fn profile(&self, look: Appearance, sex: Sex) -> Profile {
        let root = self.points[1];
        let (axis, up) = axes(self.points[0], root);
        Profile {
            root,
            axis,
            up,
            knots: body_landmarks(sex, look),
        }
    }

    pub(super) fn move_body(
        &self,
        spec: &mut GenotypeSpec,
        look: Appearance,
        point: BodyPoint,
        delta: egui::Vec2,
        remainder: &mut egui::Vec2,
    ) -> bool {
        let profile = self.profile(look, spec.sex);
        let len = profile.axis.length_sq();
        if len < 1e-6 || delta == egui::Vec2::ZERO {
            return false;
        }
        let local =
            *remainder + vec2(delta.dot(profile.axis), delta.dot(profile.up)) * (1000. / len);
        let step = vec2(local.x.round(), local.y.round());
        *remainder = local - step;
        if step == egui::Vec2::ZERO {
            return false;
        }
        let mut knots = profile.knots;
        let [x, y] = &mut knots[point.side][point.station];
        *x = x.saturating_add(step.x as i32);
        *y = y.saturating_add(step.y as i32);
        spec.set_body_contour(Some(knots));
        true
    }
}

// Proportions still work after the profile is edited. Apply the difference
// between the old and new natural shapes to the authored coordinates.
pub(in crate::lines_ui::editor) fn rescale(spec: &mut GenotypeSpec, before: &Appearance) {
    let Some(mut knots) = before.body_contour else {
        return;
    };
    let Ok(genome) = spec.build() else { return };
    let current = genome.appearance(spec.sex);
    if current.body_contour != before.body_contour {
        return;
    }
    let natural = |look| {
        body_landmarks(
            spec.sex,
            Appearance {
                body_contour: None,
                ..look
            },
        )
    };
    let old = natural(*before);
    let new = natural(current);
    if old == new {
        return;
    }
    for side in 0..2 {
        for station in 0..9 {
            for axis in 0..2 {
                let coord = &mut knots[side][station][axis];
                *coord = (i64::from(*coord) + i64::from(new[side][station][axis])
                    - i64::from(old[side][station][axis]))
                .clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32;
            }
        }
    }
    spec.set_body_contour(Some(knots));
}
