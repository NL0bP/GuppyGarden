use super::*;
use bevy_egui::egui::{Stroke, Vec2};

const PORTION: usize = 16;
const CAPACITY: usize = PORTION * 6;
const LIFETIME: f32 = 38.;
const HUNTERS_PER_PORTION: usize = 6;

// Coordinates follow the visible column of water, including its edges. Depth is
// in the same units as the swimmers. This also keeps a dropped portion in place
// when the browser resizes or the tank scrolls.
fn in_water(tank: Rect, point: Pos2, z: f32) -> Vec3 {
    let uv = (point - tank.min) / tank.size();
    Vec3::new(uv.x, uv.y * VOLUME.y, z)
}

fn on_screen(tank: Rect, position: Vec3) -> Pos2 {
    tank.min + tank.size() * vec2(position.x, position.y / VOLUME.y)
}

#[derive(Clone)]
struct Nauplius {
    id: u64,
    origin: Vec3,
    position: Vec3,
    born: f32,
    phase: f32,
    rate: f32,
    drift: f32,
    hunter: Option<usize>,
    eaten: bool,
}

impl Nauplius {
    fn portion(&self) -> u64 {
        (self.id - 1) / PORTION as u64
    }

    fn advance(&mut self, clock: f32) {
        let age = clock - self.born;
        let a = self.phase;
        let t = age * self.rate;
        // Uneven antennal strokes carry each nauplius a little way, followed by a drift.
        let pulse = (t + a).sin() - a.sin();
        let sway = (t * 0.29 + a).cos() - a.cos();
        self.position = (self.origin
            + Vec3::new(
                age * self.drift + 0.004 * sway + 0.0013 * pulse,
                0.0020 * age + 0.0029 * ((t * 0.47 + a).sin() - a.sin()) - 0.0018 * pulse,
                0.0045 * sway,
            ))
        .clamp(Vec3::splat(0.002), VOLUME - Vec3::splat(0.002));
    }

    fn paint(&self, painter: &Painter, tank: Rect, clock: f32) {
        if self.eaten {
            return;
        }
        let at = on_screen(tank, self.position);
        let age = clock - self.born;
        let alpha = if self.hunter.is_some() {
            1.
        } else {
            1. - smooth(LIFETIME - 3., LIFETIME, age)
        };
        let pulse = (self.phase + age * self.rate).sin();
        let angle = self.phase + 0.63 * (age * 1.6 + self.phase).sin();
        let axis = Vec2::angled(angle);
        let side = vec2(-axis.y, axis.x);
        let radius = (tank.width().min(tank.height()) * 0.0027).clamp(1.05, 1.95)
            * (1.12 - 0.31 * self.position.z / VOLUME.z);
        let head = at + axis * (0.57 * radius);
        let amber = Color32::from_rgb(255, 161 + (self.id % 33) as u8, 91).gamma_multiply(alpha);
        let light = Color32::from_rgb(255, 218, 161).gamma_multiply(0.85 * alpha);
        painter.line_segment(
            [at - axis * radius, head],
            Stroke::new(radius * 1.12, amber),
        );
        for sign in [-1., 1.] {
            let tip = head + (axis * (0.24 + 0.37 * pulse) + side * sign) * radius;
            painter.line_segment([head, tip], Stroke::new(0.68 * radius, light));
        }
    }
}

#[derive(Clone, Default)]
pub struct Artemia {
    prey: Vec<Nauplius>,
    last_id: u64,
    last_frame: Option<f32>,
    clock: f32,
    next_notice: f32,
}

impl Artemia {
    pub fn scatter(&mut self, tank: Rect, point: Pos2) {
        if tank.is_positive() && tank.contains(point) {
            self.scatter_with(tank, point, &mut rand::rng());
        }
    }

    fn scatter_with(&mut self, tank: Rect, point: Pos2, rng: &mut impl Rng) {
        self.prey.retain(|p| !p.eaten);
        if self.prey.len() + PORTION > CAPACITY {
            self.prey.sort_unstable_by_key(|p| p.id);
            let mut excess = self.prey.len() + PORTION - CAPACITY;
            self.prey.retain(|p| {
                if excess > 0 && p.hunter.is_none() {
                    excess -= 1;
                    false
                } else {
                    true
                }
            });
        }
        let spread = (0.052 * tank.width().min(tank.height())).clamp(12., 34.);
        let layer = rng.random_range(0.08..0.25);
        for _ in 0..PORTION {
            let offset =
                Vec2::angled(rng.random_range(0.0..TAU)) * (rng.random::<f32>().sqrt() * spread);
            let origin = in_water(
                tank,
                point + offset * vec2(1., 0.78),
                layer + rng.random_range(-0.032..0.032),
            )
            .clamp(Vec3::splat(0.003), VOLUME - Vec3::splat(0.003));
            self.last_id += 1;
            self.prey.push(Nauplius {
                id: self.last_id,
                origin,
                position: origin,
                born: self.clock,
                phase: rng.random_range(0.0..TAU),
                rate: rng.random_range(4.0..8.0),
                drift: rng.random_range(-0.0026..0.0026),
                hunter: None,
                eaten: false,
            });
        }
        self.next_notice = self.clock;
    }

    pub(super) fn prepare(&mut self, routes: &mut [BroodRoute], time: f32) {
        if let Some(previous) = self.last_frame.replace(time) {
            self.clock += (time - previous).clamp(0., 0.25);
        }
        self.prey
            .retain(|p| !p.eaten && (p.hunter.is_some() || self.clock - p.born < LIFETIME));
        let mut hunting_portions = [0; HUNTERS_PER_PORTION * 2];
        let mut pursuing = 0;
        for p in &mut self.prey {
            p.advance(self.clock);
            if let Some(i) = p.hunter {
                if let Some(BroodRoute {
                    activity: Activity::Hunt(h),
                    ..
                }) = routes.get_mut(i)
                    && h.id == p.id
                {
                    h.target = p.position;
                    hunting_portions[pursuing] = p.portion();
                    pursuing += 1;
                } else {
                    p.hunter = None;
                }
            }
        }
        // Recruit by distance in water, one fish at a time. Each hunter follows
        // its own moving prey even when several fish reach the same cloud.
        if !self.prey.is_empty()
            && self.clock >= self.next_notice
            && pursuing < hunting_portions.len()
        {
            self.next_notice = self.clock + 0.10;
            let mut best = None;
            let mut nearest = f32::INFINITY;
            let mut available = [false; CAPACITY];
            for (open, prey) in available.iter_mut().zip(&self.prey) {
                *open = prey.hunter.is_none()
                    && hunting_portions[..pursuing]
                        .iter()
                        .filter(|&&id| id == prey.portion())
                        .count()
                        < HUNTERS_PER_PORTION;
            }
            for (i, fish) in routes.iter().enumerate() {
                let Some(mouth) = fish.last_lips else {
                    continue;
                };
                if fish.ticks < fish.next_prey || matches!(fish.activity, Activity::Hunt(_)) {
                    continue;
                }
                let forward = fish.current.heading();
                for (j, prey) in self.prey.iter().enumerate() {
                    if !available[j] {
                        continue;
                    }
                    let delta = prey.position - mouth;
                    let length = delta.length();
                    let distance = length + 0.045 * (1. - forward.dot(delta) / length.max(0.0001));
                    if distance < nearest {
                        nearest = distance;
                        best = Some((i, j, mouth));
                    }
                }
            }
            if let Some((i, j, mouth)) = best {
                let prey = &mut self.prey[j];
                routes[i].pursue(mouth, prey);
                prey.hunter = Some(i);
            }
        }
        self.prey
            .sort_unstable_by(|a, b| b.position.z.total_cmp(&a.position.z));
    }

    pub(super) fn paint_behind(&self, painter: &Painter, tank: Rect, depth: f32, next: &mut usize) {
        while let Some(p) = self.prey.get(*next) {
            if p.position.z < depth * VOLUME.z {
                break;
            }
            p.paint(painter, tank, self.clock);
            *next += 1;
        }
    }

    pub(super) fn observe(
        &mut self,
        route: &mut BroodRoute,
        placement: super::super::Placement,
        tank: Rect,
        water: Rect,
        scale: f32,
        depth: f32,
    ) {
        let mouth = in_water(tank, placement.mouth, depth * VOLUME.z);
        route.last_lips = Some(mouth);
        let Activity::Hunt(h) = route.activity else {
            return;
        };
        if (route.ticks - h.since) as f32 * STEP < 0.84 * h.duration
            || route.current.heading().dot(route.glide_direction) < 0.60
            || (mouth.z - h.target.z).abs() > 0.009
            || placement.mouth.distance(on_screen(tank, h.target)) > BITE_DISTANCE
        {
            return;
        }
        if let Some(p) = self.prey.iter_mut().find(|p| p.id == h.id) {
            p.eaten = true;
        }
        // Hand the actual painted centre back to the cruising camera. A large
        // parent and a distant fry have very different lip-to-centre offsets.
        let position = unproject(water, scale, placement.center, mouth.z);
        route.current.position = position;
        route.previous = route.current;
        route.bite_position = mouth;
        route.bite_velocity = route.glide_direction * route.current.speed.clamp(0.08, 0.38);
        route.bitten_at = route.ticks;
        route.next_prey = route.ticks + route.rng.random_range(19..46);
        route.next_social = route.next_social.max(route.ticks + 70);
        route.next_food = route.next_food.max(route.ticks + 110);
        let next = position + route.glide_direction * 0.17;
        route.cruise_to(next.clamp(STEERING_MARGIN, VOLUME - STEERING_MARGIN));
    }
}

#[derive(Clone, Copy)]
pub(super) struct Pursuit {
    id: u64,
    start: Vec3,
    first: Vec3,
    bend: Vec3,
    target: Vec3,
    since: u32,
    duration: f32,
}

impl Pursuit {
    fn path(self, ticks: f32) -> (Vec3, Vec3) {
        let t = ((ticks - self.since as f32) * STEP / self.duration).clamp(0., 1.);
        // Accelerate into the capture. The two intermediate points turn the
        // snout onto its new bearing before the tail follows.
        let u = t * (0.74 + 0.26 * t);
        let second = self.start.lerp(self.target, 0.68) + self.bend;
        let a = self
            .start
            .lerp(self.first, u)
            .lerp(self.first.lerp(second, u), u);
        let b = self
            .first
            .lerp(second, u)
            .lerp(second.lerp(self.target, u), u);
        (a.lerp(b, u), b - a)
    }

    pub(super) fn mouth(self, tank: Rect, simulation_tick: f32) -> Pos2 {
        on_screen(tank, self.path(simulation_tick).0)
    }
}

impl BroodRoute {
    pub(super) fn bite_recovery(&self, tick: f32) -> f32 {
        if self.bitten_at == 0 {
            return 1.;
        }
        smooth(0., 0.58, (tick - self.bitten_at as f32) * STEP)
    }

    pub(super) fn leaving_prey(&self, tank: Rect, tick: f32) -> Option<(Pos2, f32)> {
        let release = self.bite_recovery(tick);
        if release >= 1. {
            return None;
        }
        // Let the mouth carry its momentum through contact while the large
        // adult's centre eases back into the bounds of the normal camera.
        let elapsed = ((tick - self.bitten_at as f32) * STEP).max(0.);
        let travel = self.bite_velocity * (elapsed / (1. + 4. * elapsed));
        let next = (self.bite_position + travel).clamp(Vec3::ZERO, VOLUME);
        Some((on_screen(tank, next), 1. - release))
    }

    fn pursue(&mut self, mouth: Vec3, prey: &Nauplius) {
        let (sin, cos) = self.current.yaw.sin_cos();
        let forward = self.current.heading();
        let delta = prey.position - mouth;
        let length = delta.length();
        let bearing = forward.dot(delta.normalize_or_zero()).clamp(-1., 1.);
        let reversal = (-bearing).max(0.);
        let lateral = Vec3::new(sin, 0., cos) * if self.rng.random() { 1. } else { -1. };
        let lead = (0.42 * length).clamp(0.008, 0.095);
        let dash_speed = (0.20 + self.pace * 1.65) / self.fin_load.sqrt();
        self.activity = Activity::Hunt(Pursuit {
            id: prey.id,
            start: mouth,
            first: mouth + forward * lead,
            bend: lateral * (lead * reversal * 1.25),
            target: prey.position,
            since: self.ticks,
            duration: (length / dash_speed + bearing.acos() * self.fin_load / 3.8).max(0.24),
        });
    }

    pub(super) fn step_hunt(&mut self, hunt: Pursuit) {
        let old = self.current;
        let (point, velocity) = hunt.path(self.ticks as f32);
        let (_, direction) = hunt.path(self.ticks as f32 + 7.);
        let delta = point - hunt.path(self.ticks.saturating_sub(1) as f32).0;
        let horizontal = direction.x.hypot(direction.z);
        let aim_yaw = if horizontal < 0.14 * direction.length() {
            old.yaw
        } else {
            (-direction.z).atan2(direction.x)
        };
        let turn_limit = 5.5 / self.fin_load;
        let rate = (8.5 * angle_delta(old.yaw, aim_yaw)).clamp(-turn_limit, turn_limit);
        let turn_speed = old.turn_speed + (rate - old.turn_speed) * (13. * STEP);
        let pitch = direction.y.atan2(horizontal).clamp(-0.84, 0.84);
        let speed = delta.length() / STEP;
        let kick = (11. * (self.ticks - hunt.since) as f32 * STEP + self.stroke_offset).cos();
        let effort = old.effort + ((0.77 + 0.22 * kick) - old.effort) * (13. * STEP);
        let mut position = (old.position + delta).clamp(WALL_MARGIN, VOLUME - WALL_MARGIN);
        position.z = point.z;
        self.glide_direction = velocity.normalize_or_zero();
        self.display_open *= 1. - 6. * STEP;
        self.previous = old;
        self.current = Swimmer {
            position,
            yaw: (old.yaw + turn_speed * STEP).rem_euclid(TAU),
            pitch: old.pitch + (pitch - old.pitch) * (8. * STEP),
            speed,
            water_flow: old.flow_at(position, self.pace),
            beat: old.beat + (9. + 15. * effort / self.fin_load) * STEP,
            fin_phase: old.fin_phase + (22. + 2. * self.stroke_rate) * STEP,
            effort,
            turn_speed,
            trailing_turn: old.trailing_rate(turn_speed, self.fin_load),
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy_egui::egui::{Context, LayerId, RawInput, pos2};
    use guppy_garden::lineage::{Genome, Strain};

    #[test]
    fn portions_follow_the_click_and_fast_repeated_feeding_keeps_active_targets() {
        let tank = Rect::from_min_size(pos2(20., 60.), vec2(850., 400.));
        let mut shrimp = Artemia::default();
        let mut rng = SmallRng::seed_from_u64(91);
        let click = pos2(600., 200.);
        shrimp.scatter_with(tank, click, &mut rng);
        assert_eq!(shrimp.prey.len(), PORTION);
        assert!(
            shrimp
                .prey
                .iter()
                .all(|p| on_screen(tank, p.position).distance(click) < 22.)
        );
        let active = shrimp.prey[0].id;
        shrimp.prey[0].hunter = Some(0);
        for _ in 0..10 {
            shrimp.scatter_with(tank, tank.left_bottom(), &mut rng);
        }
        assert_eq!(shrimp.prey.len(), CAPACITY);
        assert!(
            shrimp
                .prey
                .iter()
                .any(|p| p.id == active && p.hunter == Some(0))
        );
        let last = shrimp.prey.last().unwrap();
        assert!(tank.contains(on_screen(tank, last.position)));
        assert!(on_screen(tank, last.position).distance(tank.left_bottom()) < 24.);
        assert_eq!(shrimp.last_id, (11 * PORTION) as u64);
    }

    #[test]
    fn projected_overlap_at_the_wrong_depth_or_contact_with_the_belly_cannot_eat_prey() {
        let tank = Rect::from_min_size(Pos2::ZERO, vec2(900., 640.));
        let mut rng = SmallRng::seed_from_u64(91);
        let mut shrimp = Artemia::default();
        shrimp.scatter_with(tank, tank.center(), &mut rng);
        let mut route = BroodRoute::cruising(7);
        let target = shrimp.prey[0].position;
        route.pursue(target - Vec3::X * 0.1, &shrimp.prey[0]);
        route.ticks = 240;
        route.glide_direction = route.current.heading();
        let point = on_screen(tank, target);
        let depth = target.z / VOLUME.z;
        for (distance, layer, consumed) in [
            (0., depth + 0.2, false),
            (13., depth, false),
            (0.6, depth, true),
        ] {
            shrimp.observe(
                &mut route,
                super::super::super::Placement {
                    center: point,
                    mouth: point + vec2(distance, 0.),
                },
                tank,
                tank,
                30.,
                layer,
            );
            assert_eq!(shrimp.prey[0].eaten, consumed);
        }
        assert!(matches!(route.activity, Activity::Swim));
    }

    #[test]
    fn a_second_portion_attracts_its_local_fish_while_the_first_group_is_hunting() {
        let tank = Rect::from_min_size(Pos2::ZERO, vec2(960., 540.));
        let mut shrimp = Artemia::default();
        let mut rng = SmallRng::seed_from_u64(118);
        let mut routes = brood_routes(12, 0., &mut rng);
        for (i, route) in routes.iter_mut().enumerate() {
            route.last_lips = Some(Vec3::new(if i < 6 { 0.22 } else { 0.82 }, 0.26, 0.17));
        }
        for frame in 0..30 {
            if frame == 0 || frame == 13 {
                let x = if frame == 0 { 0.25 } else { 0.78 };
                shrimp.scatter_with(tank, tank.min + tank.size() * vec2(x, 0.5), &mut rng);
            }
            shrimp.prepare(&mut routes, frame as f32 / 10.);
        }
        for portion in [0, 1] {
            let hunters: Vec<_> = shrimp
                .prey
                .iter()
                .filter(|p| p.portion() == portion)
                .filter_map(|p| p.hunter)
                .collect();
            assert_eq!(hunters.len(), HUNTERS_PER_PORTION);
            assert!(hunters.into_iter().all(|i| (i < 6) == (portion == 0)));
        }
    }

    #[test]
    fn several_fish_reach_individual_shrimp_in_both_tanks_and_resume_swimming() {
        for (size, parents, location, rate) in [
            (vec2(1030., 265.), true, vec2(0.72, 0.35), 24.),
            (vec2(1320., 740.), false, vec2(0.015, 0.12), 15.),
            (vec2(375., 740.), false, vec2(0.96, 0.91), 30.),
        ] {
            let tank = Rect::from_min_size(pos2(9., 14.), size);
            let mut rng = SmallRng::seed_from_u64(79);
            let mut routes = brood_routes(if parents { 2 } else { 9 }, 0., &mut rng);
            let school: Vec<_> = (0..routes.len())
                .map(|i| {
                    let sex = if i % 2 == 0 { Sex::Dam } else { Sex::Sire };
                    Resident::Line(sex, Genome::founder(Strain::BroadFan, sex).appearance(sex))
                })
                .collect();
            let levels = (!parents).then_some(FeedingLevels {
                surface: tank.top(),
                bottom: tank.bottom(),
            });
            let mut shrimp = Artemia::default();
            let ctx = Context::default();
            let mut captures = 0;
            let mut taking_part = vec![false; routes.len()];
            let mut last_bite = vec![None; routes.len()];
            let mut concurrent = 0;
            let mut mobile_after = false;
            for frame in 0..(26. * rate) as u32 {
                if frame == 1 {
                    shrimp.scatter_with(tank, tank.min + size * location, &mut rng);
                }
                let _ = ctx.run(
                    RawInput {
                        screen_rect: Some(tank),
                        ..Default::default()
                    },
                    |ctx| {
                        swim_school(
                            &ctx.layer_painter(LayerId::background())
                                .with_clip_rect(tank),
                            tank,
                            tank,
                            levels,
                            None,
                            BroodAge::ADULT,
                            school.iter().copied(),
                            &mut routes,
                            &mut shrimp,
                            frame as f32 / rate,
                            BroodSkin::Auto,
                        );
                    },
                );
                concurrent = concurrent.max(
                    shrimp
                        .prey
                        .iter()
                        .filter(|p| p.hunter.is_some() && !p.eaten)
                        .count(),
                );
                for (route, previous) in routes.iter().zip(&mut last_bite) {
                    if let Some(lips) = previous.take() {
                        let jump = route.last_lips.unwrap().distance(lips);
                        assert!(
                            jump < 1.2 / rate,
                            "lip jumped {jump} after capture in {size:?}"
                        );
                    }
                }
                for prey in shrimp.prey.iter().filter(|p| p.eaten) {
                    let index = prey.hunter.unwrap();
                    let lips = routes[index].last_lips.unwrap();
                    assert!(
                        on_screen(tank, lips).distance(on_screen(tank, prey.position))
                            <= BITE_DISTANCE + 0.001
                    );
                    assert!((lips.z - prey.position.z).abs() <= 0.009);
                    let route = &routes[index];
                    let (sin, cos) = route.current.yaw.sin_cos();
                    let (dy, horizontal) = route.current.pitch.sin_cos();
                    let heading = Vec3::new(cos * horizontal, dy, -sin * horizontal);
                    let alignment = heading.dot(route.glide_direction);
                    assert!(
                        alignment > 0.42,
                        "fish reached the prey sideways: {alignment}, tank {size:?}"
                    );
                    taking_part[index] = true;
                    last_bite[index] = Some(lips);
                    captures += 1;
                }
                if captures == PORTION
                    && routes.iter().any(|r| {
                        matches!(r.activity, Activity::Swim) && r.current.speed > r.pace * 0.6
                    })
                {
                    mobile_after = true;
                    break;
                }
            }
            assert_eq!(captures, PORTION, "{size:?}, parents={parents}");
            assert!(concurrent >= 2 && taking_part.iter().filter(|&&ate| ate).count() >= 2);
            assert!(mobile_after);
        }
    }
}
