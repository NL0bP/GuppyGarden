use super::*;
use bevy_egui::egui::lerp;

impl BroodRoute {
    fn bottom_direction(&self) -> f32 {
        if self.goal.y > VOLUME.y * 0.5 {
            1.
        } else {
            -1.
        }
    }

    pub(super) fn seek_food(&mut self) {
        let x = self.current.position.x;
        self.feeding_side = if x < 0.32 {
            1.
        } else if x > 0.68 {
            -1.
        } else {
            self.current.yaw.cos().signum()
        };
        self.goal = Vec3::new(
            (x + self.feeding_side * self.rng.random_range(0.10..0.23)).clamp(0.15, 0.85),
            if self.feed_at_bottom {
                VOLUME.y - 0.016
            } else {
                0.016
            },
            self.rng.random_range(0.048..0.18),
        );
        self.activity = Activity::FindFood;
    }

    pub(super) fn feeding_approach(&self) -> Vec3 {
        self.goal
            - Vec3::new(
                self.feeding_side * 0.076,
                self.bottom_direction() * 0.080,
                0.,
            )
    }

    pub(super) fn ready_to_peck(&self) -> bool {
        let entry = self.feeding_approach() - self.current.position;
        let crumb = self.goal - self.current.position;
        entry.length() < 0.048 || (crumb.x.hypot(crumb.z) < 0.045 && entry.y.abs() < 0.022)
    }

    fn pass_seconds(&self) -> f32 {
        1.32 - 2.5 * self.pace
    }

    pub(super) fn step_at_food(&mut self, entry: Vec3, since: u32, eaten_at: Option<u32>) {
        let old = self.current;
        let side = self.feeding_side;
        let down = self.bottom_direction();
        let t =
            ((self.ticks - eaten_at.unwrap_or(since)) as f32 * STEP / self.pass_seconds()).min(1.);
        // On this short pass the route describes the lips. The entry and exit
        // tangents keep the snout moving forward on both sides of the bite.
        let (start, control, end, tilt) = if eaten_at.is_some() {
            (
                self.goal,
                self.goal + Vec3::new(side * 0.035, -down * 0.045, 0.),
                self.goal + Vec3::new(side * 0.093, -down * 0.084, 0.),
                lerp(0.84..=-0.40, smooth(0., 0.64, t)),
            )
        } else {
            (
                entry,
                Vec3::new(
                    (self.goal.x - side * 0.020)
                        .clamp(entry.x.min(self.goal.x), entry.x.max(self.goal.x)),
                    self.goal.y - down * 0.046,
                    self.goal.z,
                ),
                self.goal,
                if down > 0. { 1.08 } else { 0.81 },
            )
        };
        let position = start.lerp(control, t).lerp(control.lerp(end, t), t);
        let side_yaw = if side > 0. { 0. } else { PI };
        let yaw = old.yaw + (5.6 * angle_delta(old.yaw, side_yaw)).clamp(-3.25, 3.25) * STEP;
        let pitch = old.pitch + (down * tilt - old.pitch) * (4.9 * STEP);
        let effort = if eaten_at.is_some() { 0.54 } else { 0.31 };
        self.glide_direction = (position - old.position).normalize_or_zero();
        self.previous = old;
        self.current = Swimmer {
            position,
            yaw,
            pitch,
            speed: old.position.distance(position) / STEP,
            water_flow: old.flow_at(position, self.pace),
            beat: old.beat + (4.6 + 6.2 * effort) * STEP,
            fin_phase: old.fin_phase + (21. + 2. * self.stroke_rate) * STEP,
            turn_speed: angle_delta(old.yaw, yaw) / STEP,
            trailing_turn: old.trailing_rate(angle_delta(old.yaw, yaw) / STEP, self.fin_load),
            effort,
        };
        if eaten_at.is_some() && t >= 1. {
            self.swim_elsewhere();
        }
    }

    pub(super) fn feeding_view(
        &self,
        water: Rect,
        scale: f32,
        levels: FeedingLevels,
        center: Pos2,
    ) -> Option<FeedingView> {
        let (blend, visible) = match self.activity {
            Activity::FindFood => (0., true),
            Activity::AtFood {
                since, eaten_at, ..
            } => {
                let t =
                    (self.ticks - eaten_at.unwrap_or(since)) as f32 * STEP / self.pass_seconds();
                if eaten_at.is_some() {
                    (1. - smooth(0., 1., t), false)
                } else {
                    (smooth(0., 0.82, t), true)
                }
            }
            _ => return None,
        };
        let projected_crumb = project(water, scale, self.goal);
        let level = if self.bottom_direction() > 0. {
            levels.bottom
        } else {
            levels.surface
        };
        let point = Pos2::new(projected_crumb.x, level);
        Some(FeedingView {
            point,
            // Bring the route to the actual gravel/water line of this backdrop.
            // The animated lips travel along it rather than staying pinned to the crumb.
            mouth_target: (blend > 0.).then_some((center + (point - projected_crumb), blend)),
            visible,
        })
    }

    pub(super) fn bite(&mut self, crumb: Pos2, mouth: Pos2) {
        if let Activity::AtFood {
            eaten_at: eaten @ None,
            ..
        } = &mut self.activity
            && mouth.distance(crumb) <= BITE_DISTANCE
        {
            *eaten = Some(self.ticks);
            self.feed_at_bottom = !self.feed_at_bottom;
            self.next_food = self.ticks + self.rng.random_range(25 * 60..51 * 60);
        }
    }
}
