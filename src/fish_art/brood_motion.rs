use super::{BroodAge, LineView, Pose, draw_line_at_age, smooth};
use crate::aquarium::{Backdrop, FeedingLevels, Scenery};
use bevy::math::Vec3;
use bevy_egui::egui::{Color32, Painter, Pos2, Rect, vec2};
use guppy_garden::{BodyColor, Fish, Sex, lineage::Appearance};
use rand::{Rng, SeedableRng, rngs::SmallRng, seq::SliceRandom};
use std::f32::consts::{PI, TAU};

mod artemia;
mod contact;
mod feeding;
mod parents;
mod social;
mod stock;
pub use artemia::Artemia;
pub use parents::ParentAquarium;
pub use stock::StockAquarium;

const STEP: f32 = 1. / 60.;
const VOLUME: Vec3 = Vec3::new(1., 0.54, 0.38);
const WALL_MARGIN: Vec3 = Vec3::new(0.009, 0.009, 0.009);
const STEERING_MARGIN: Vec3 = Vec3::new(0.055, 0.028, 0.032);
const BITE_DISTANCE: f32 = 1.6;

#[derive(Clone, Copy)]
struct Swimmer {
    position: Vec3,
    yaw: f32,
    pitch: f32,
    speed: f32,
    water_flow: f32,
    beat: f32,
    fin_phase: f32,
    turn_speed: f32,
    trailing_turn: f32,
    effort: f32,
}

impl Swimmer {
    fn flow_at(self, position: Vec3, pace: f32) -> f32 {
        // Stroke effort can be low while the fish is still coasting. Use its
        // actual travel through the water and let the web relax over several ticks.
        let relative_speed = (position.distance(self.position) / (pace * STEP)).min(1.);
        self.water_flow + (relative_speed - self.water_flow) * (8. * STEP)
    }

    fn trailing_rate(self, new_rate: f32, fin_load: f32) -> f32 {
        self.trailing_turn + (new_rate - self.trailing_turn) * (STEP / (0.16 * fin_load))
    }

    fn heading(self) -> Vec3 {
        let (sin, cos) = self.yaw.sin_cos();
        let (dy, horizontal) = self.pitch.sin_cos();
        Vec3::new(cos * horizontal, dy, -sin * horizontal)
    }
}

#[derive(Clone, Copy)]
enum Activity {
    Swim,
    Hover {
        until: u32,
    },
    Follow {
        target: usize,
        since: u32,
        until: u32,
    },
    Display {
        target: usize,
        until: u32,
        heading: f32,
    },
    Watch {
        target: usize,
        until: u32,
    },
    Approach {
        target: usize,
        until: u32,
    },
    Shelter {
        backdrop: Backdrop,
        side: usize,
        deadline: u32,
        rest_until: Option<u32>,
    },
    Hunt(artemia::Pursuit),
    FindFood,
    AtFood {
        entry: Vec3,
        since: u32,
        eaten_at: Option<u32>,
    },
}

#[derive(Clone, Copy)]
struct FeedingView {
    point: Pos2,
    mouth_target: Option<(Pos2, f32)>,
    visible: bool,
}

#[derive(Clone)]
pub struct BroodRoute {
    rng: SmallRng,
    pace: f32,
    stroke_offset: f32,
    stroke_rate: f32,
    pushing: bool,
    bout_until: u32,
    preferred_height: Option<f32>,
    neighbour_bias: Vec3,
    notice_at: u32,
    glide_direction: Vec3,
    fin_load: f32,
    opened_at: f32,
    ticks: u32,
    previous: Swimmer,
    current: Swimmer,
    goal: Vec3,
    goal_until: u32,
    activity: Activity,
    next_food: u32,
    feed_at_bottom: bool,
    feeding_side: f32,
    next_hover: u32,
    next_social: u32,
    courtship: social::Courtship,
    display_open: f32,
    last_lips: Option<Vec3>,
    next_prey: u32,
    bitten_at: u32,
    bite_position: Vec3,
    bite_velocity: Vec3,
    transit: Option<RouteTransition>,
}

#[derive(Clone, Copy)]
enum RouteTransition {
    FadeOut { started_at: f32, duration: f32 },
    FadeIn { started_at: f32, duration: f32 },
}

fn angle_delta(from: f32, to: f32) -> f32 {
    (to - from + PI).rem_euclid(TAU) - PI
}

fn swimming_goal(position: Vec3, rng: &mut SmallRng) -> Vec3 {
    let left = position.x - 0.026;
    let right = 0.974 - position.x;
    let rightward = left < 0.11 || (right >= 0.11 && rng.random());
    let room = if rightward { right } else { left };
    let length = rng.random_range(0.084..=room);
    Vec3::new(
        position.x + if rightward { length } else { -length },
        rng.random_range(0.040..VOLUME.y - 0.040),
        rng.random_range(0.022..VOLUME.z - 0.022),
    )
}

impl BroodRoute {
    pub(super) fn new(seed: u64, time: f32, depth: f32) -> Self {
        let mut rng = SmallRng::seed_from_u64(seed);
        let pace = rng.random_range(0.043..0.126);
        let position = Vec3::new(
            rng.random_range(0.07..0.93),
            rng.random_range(0.075..VOLUME.y - 0.075),
            depth * VOLUME.z,
        )
        .clamp(WALL_MARGIN, VOLUME - WALL_MARGIN);
        let goal = swimming_goal(position, &mut rng);
        let heading = goal - position;
        let current = Swimmer {
            position,
            yaw: (-heading.z).atan2(heading.x),
            pitch: heading
                .y
                .atan2(heading.x.hypot(heading.z))
                .clamp(-0.32, 0.32),
            speed: pace * 0.8,
            water_flow: 0.8,
            beat: rng.random_range(0.0..TAU),
            fin_phase: (seed % 233) as f32 * (TAU / 233.),
            turn_speed: 0.,
            trailing_turn: 0.,
            effort: 0.5,
        };
        Self {
            pace,
            stroke_offset: rng.random_range(0.0..TAU),
            stroke_rate: rng.random_range(1.7..3.5),
            opened_at: time,
            ticks: 0,
            previous: current,
            current,
            goal,
            goal_until: (2. * (goal - position).length() / (pace * STEP)) as u32 + 120,
            activity: Activity::Swim,
            next_food: rng.random_range(7 * 60..36 * 60),
            feed_at_bottom: rng.random(),
            feeding_side: heading.x.signum(),
            next_hover: (4 + (seed % 13) as u32) * 60,
            next_social: (3 + (seed % 10) as u32) * 60,
            courtship: social::Courtship::new(seed),
            display_open: 0.,
            last_lips: None,
            next_prey: 0,
            bitten_at: 0,
            bite_position: Vec3::ZERO,
            bite_velocity: Vec3::ZERO,
            transit: None,
            pushing: seed & 1 == 0,
            bout_until: 10 + (seed % 35) as u32,
            preferred_height: None,
            neighbour_bias: Vec3::ZERO,
            notice_at: (seed % 9) as u32,
            glide_direction: heading.normalize_or_zero(),
            fin_load: 1.,
            rng,
        }
    }

    #[cfg(test)]
    pub(super) fn cruising(seed: u64) -> Self {
        let mut route = Self::new(seed, 0., 0.5);
        route.next_food = u32::MAX;
        route.next_hover = u32::MAX;
        route.next_social = u32::MAX;
        route
    }

    /// Start an exhibit resident near its preferred level, with an independent heading.
    pub(crate) fn prefer_height(&mut self, fraction: f32) {
        let y = (fraction * VOLUME.y + self.rng.random_range(-0.035..0.035))
            .clamp(STEERING_MARGIN.y, VOLUME.y - STEERING_MARGIN.y);
        self.preferred_height = Some(y);
        self.current.position.y = y;
        self.swim_elsewhere();
        let heading = self.goal - self.current.position;
        self.current.yaw = (-heading.z).atan2(heading.x);
        self.current.pitch = 0.;
        self.glide_direction = self.current.heading();
        self.previous = self.current;
    }

    fn swim_elsewhere(&mut self) {
        let mut goal = swimming_goal(self.current.position, &mut self.rng);
        if let Some(y) = self.preferred_height
            && self.rng.random_ratio(3, 4)
        {
            goal.y = (y + self.rng.random_range(-0.047..0.047))
                .clamp(STEERING_MARGIN.y, VOLUME.y - STEERING_MARGIN.y);
        }
        self.cruise_to(goal);
    }

    fn cruise_to(&mut self, goal: Vec3) {
        self.goal = goal;
        self.goal_until = self.ticks
            + (2. * (self.goal - self.current.position).length() / (self.pace * STEP)) as u32
            + 120;
        self.activity = Activity::Swim;
    }

    fn match_fins(&mut self, look: Appearance) {
        // Relative tail area sets the response to a kick. Long fans load the
        // stroke and trail a turn longer than short, narrow tails.
        let length = f32::from(look.tail_length) / 62.;
        let spread = f32::from(look.tail_angle) / 68.;
        self.fin_load = (0.8 + 0.2 * length * length * spread).clamp(0.84, 1.35);
    }

    #[cfg(test)]
    fn step(&mut self) {
        self.step_with_passing(Vec3::ZERO);
    }

    fn step_with_passing(&mut self, passing: Vec3) {
        if let Activity::Hunt(hunt) = self.activity {
            self.step_hunt(hunt);
            return;
        }
        let old = self.current;
        let showing = matches!(self.activity, Activity::Display { .. });
        let fin_target = if showing { 1. } else { 0. };
        self.display_open += (fin_target - self.display_open) * (4.8 * STEP);

        let delta = self.goal - old.position;
        match self.activity {
            Activity::Swim | Activity::Approach { .. } | Activity::Watch { .. }
                if self.ticks >= self.next_food =>
            {
                self.seek_food()
            }
            Activity::Swim if self.ticks >= self.next_hover => {
                self.next_hover = self.ticks + self.rng.random_range(8 * 60..23 * 60);
                self.activity = Activity::Hover {
                    until: self.ticks + self.rng.random_range(45..106),
                };
            }
            Activity::Swim if delta.x.hypot(delta.z) < 0.028 || self.ticks >= self.goal_until => {
                self.swim_elsewhere();
            }
            Activity::FindFood if self.ready_to_peck() => {
                if delta.x.abs() < 0.033 {
                    self.feeding_side = old.yaw.cos().signum();
                }
                self.activity = Activity::AtFood {
                    entry: old.position,
                    since: self.ticks,
                    eaten_at: None,
                };
            }
            Activity::Hover { until } if self.ticks >= until => self.activity = Activity::Swim,
            Activity::Follow { until, .. }
            | Activity::Display { until, .. }
            | Activity::Approach { until, .. }
            | Activity::Watch { until, .. }
                if self.ticks >= until =>
            {
                self.swim_elsewhere()
            }
            Activity::Shelter {
                deadline,
                rest_until,
                ..
            } if self.ticks >= rest_until.unwrap_or(deadline) => self.swim_elsewhere(),
            Activity::Shelter {
                ref mut rest_until, ..
            } if rest_until.is_none() && delta.length_squared() < 0.018_f32.powi(2) => {
                *rest_until = Some(self.ticks + self.rng.random_range(95..185));
            }
            _ => {}
        }
        if let Activity::AtFood {
            entry,
            since,
            eaten_at,
        } = self.activity
        {
            self.step_at_food(entry, since, eaten_at);
            return;
        }

        let feeding = matches!(self.activity, Activity::FindFood);
        let goal = if feeding {
            self.feeding_approach()
        } else {
            self.goal
        };
        let travel = goal - old.position;
        // Steer away from a wall before the nose reaches it.
        let forward = Vec3::new(old.yaw.cos(), old.pitch.sin(), -old.yaw.sin());
        let ahead = old.position + forward * (0.53 * old.speed);
        let avoid = ahead.clamp(STEERING_MARGIN, VOLUME - STEERING_MARGIN) - ahead;
        let watching = matches!(self.activity, Activity::Watch { .. });
        let approaching = matches!(self.activity, Activity::Approach { .. });
        let sheltering = matches!(self.activity, Activity::Shelter { .. });
        let steer = if watching || approaching || sheltering {
            travel
        } else {
            let shoal = if matches!(self.activity, Activity::Swim) {
                self.neighbour_bias
            } else {
                Vec3::ZERO
            };
            travel + Vec3::new(avoid.x, 0., avoid.z) * 3.6 + shoal + passing
        };
        let hovering = matches!(
            self.activity,
            Activity::Hover { .. } | Activity::Watch { .. }
        );
        let displaying = matches!(self.activity, Activity::Display { .. });
        let vertical_share = if feeding {
            let crumb = self.goal - old.position;
            let horizontal = travel.x.hypot(travel.z).min(crumb.x.hypot(crumb.z));
            1. - smooth(0.030, 0.115, horizontal)
        } else {
            0.
        };
        let yaw_error = match self.activity {
            Activity::Hover { .. } => 0.,
            Activity::Shelter { .. } if travel.length_squared() < 0.013_f32.powi(2) => 0.,
            Activity::Display { heading, .. } => {
                let shimmy = 0.22 * self.display_open * (old.beat * 0.53).sin();
                angle_delta(old.yaw, heading + shimmy)
            }
            Activity::Watch { .. } => angle_delta(old.yaw, (-travel.z).atan2(travel.x)),
            _ => angle_delta(old.yaw, (-steer.z).atan2(steer.x)) * (1. - vertical_share),
        };
        let turn_limit = if feeding { 2.65 } else { 3.35 / self.fin_load };
        let aim_turn = (4.6 * yaw_error).clamp(-turn_limit, turn_limit);
        let turn_speed = old.turn_speed + (aim_turn - old.turn_speed) * (9.5 * STEP);
        let yaw = (old.yaw + turn_speed * STEP).rem_euclid(TAU);
        let limit = if feeding {
            1.02
        } else if sheltering {
            0.70
        } else if watching || approaching {
            0.30
        } else if hovering || displaying {
            0.0
        } else {
            0.35 * smooth(0.18, 0.56, old.position.z / VOLUME.z)
        };
        let aim_pitch = steer.y.atan2(steer.x.hypot(steer.z)).clamp(-limit, limit);
        let pitch = old.pitch + (aim_pitch - old.pitch) * (5.0 * STEP);
        if self.ticks >= self.bout_until {
            self.pushing = !self.pushing;
            self.bout_until = self.ticks
                + if self.pushing {
                    self.rng.random_range(13..38)
                } else {
                    self.rng.random_range(14..63)
                };
        }
        let drive: f32 = if self.pushing { 0.98 } else { 0.07 };
        let steering_load = (turn_speed.abs() / turn_limit).min(1.);
        let target_effort = if displaying {
            0.54 + 0.34 * drive
        } else if approaching {
            0.18 + 0.09 * steering_load
        } else if sheltering {
            0.12 + 0.70 * smooth(0.012, 0.15, travel.length())
        } else if hovering {
            0.10 + 0.10 * steering_load
        } else {
            drive.max(0.48 * steering_load)
        };
        let effort = old.effort + (target_effort - old.effort) * (9. * STEP);
        let braking = 1. - 0.55 * smooth(0.35, 2.6, yaw_error.abs());
        let nearing_goal = 0.56 + 0.44 * smooth(0.03, 0.17, travel.length());
        let cruise = self.pace * (0.46 + 0.77 * effort) * braking * nearing_goal;
        let target_speed = match self.activity {
            Activity::FindFood => cruise.min(1.6 * travel.length()),
            Activity::Hover { .. } | Activity::Watch { .. } => self.pace * 0.07,
            Activity::Display { .. } => {
                (2.2 * travel.length()).min(self.pace * (0.30 + 0.24 * effort))
            }
            Activity::Follow { .. } => cruise * 1.24,
            Activity::Approach { .. } => (1.45 * travel.length()).min(0.038 + 0.32 * self.pace),
            Activity::Shelter { .. } => (2.5 * travel.length()).min(0.16 + 0.65 * self.pace),
            _ => cruise,
        };
        let response = if hovering || approaching || sheltering {
            7.
        } else if self.pushing {
            6.0 / self.fin_load
        } else {
            1.8
        };
        let speed = old.speed + (target_speed - old.speed) * (response * STEP);
        let (dy, horizontal) = pitch.sin_cos();
        let horizontal = horizontal * (1. - 0.94 * vertical_share);
        let mut direction = Vec3::new(yaw.cos() * horizontal, dy, -yaw.sin() * horizontal);
        if displaying {
            direction = direction.lerp(travel.normalize_or_zero(), self.display_open);
        } else if approaching || sheltering {
            // Sculling lets her slip into the bank or brake beside a displaying
            // male while the head and body are still completing the turn.
            direction = direction.lerp(travel.normalize_or_zero(), 0.68);
        }
        if matches!(
            self.activity,
            Activity::Swim
                | Activity::Follow { .. }
                | Activity::Approach { .. }
                | Activity::Shelter { .. }
        ) {
            // The head leads the turn while the fish still carries momentum
            // from the last stroke. A new kick brings travel onto the new bearing.
            let grip = (5.2 + 6. * effort) / self.fin_load;
            direction = self.glide_direction.lerp(direction, grip * STEP);
        }
        self.glide_direction = direction;
        let position =
            (old.position + direction * (speed * STEP)).clamp(WALL_MARGIN, VOLUME - WALL_MARGIN);
        self.previous = old;
        self.current = Swimmer {
            position,
            yaw,
            pitch,
            speed,
            water_flow: old.flow_at(position, self.pace),
            beat: old.beat
                + (3.2
                    + (12. + 1.45 * self.stroke_rate) * effort / self.fin_load
                    + 3.4 * self.display_open)
                    * STEP,
            fin_phase: old.fin_phase
                + (15.
                    + 1.8 * self.stroke_rate
                    + 7. * (1. - effort)
                    + 2. * steering_load
                    + if approaching { 6. } else { 0. })
                    * STEP,
            turn_speed,
            trailing_turn: old.trailing_rate(turn_speed, self.fin_load),
            effort,
        };
    }

    fn sample(&mut self, time: f32) -> Swimmer {
        self.normal_sample(time)
    }

    fn transition_opacity(&self, time: f32) -> f32 {
        let Some(transit) = self.transit else {
            return 1.;
        };
        let (started_at, duration, fade_in) = match transit {
            RouteTransition::FadeOut {
                started_at,
                duration,
            } => (started_at, duration, false),
            RouteTransition::FadeIn {
                started_at,
                duration,
            } => (started_at, duration, true),
        };
        let progress = ((time - started_at) / duration.max(0.001)).clamp(0., 1.);
        let eased = progress * progress * (3. - 2. * progress);
        if fade_in { eased } else { 1. - eased }
    }

    pub(crate) fn begin_fade_out(&mut self, time: f32, duration: f32) {
        self.transit = Some(RouteTransition::FadeOut {
            started_at: time,
            duration,
        });
    }

    pub(crate) fn begin_fade_in(&mut self, time: f32, duration: f32) {
        self.transit = Some(RouteTransition::FadeIn {
            started_at: time,
            duration,
        });
    }

    pub(crate) fn finish_arrival(&mut self) {
        if matches!(self.transit, Some(RouteTransition::FadeIn { .. })) {
            self.transit = None;
        }
    }

    fn normal_sample(&mut self, time: f32) -> Swimmer {
        // Use fixed simulation steps and interpolate for the display refresh rate.
        let frame = self.frame(time);
        let completed = frame as u32;
        while self.ticks < completed {
            self.ticks += 1;
            self.step_with_passing(Vec3::ZERO);
        }
        let t = frame.fract();
        let a = self.previous;
        let b = self.current;
        Swimmer {
            position: a.position.lerp(b.position, t),
            yaw: a.yaw + angle_delta(a.yaw, b.yaw) * t,
            pitch: a.pitch + (b.pitch - a.pitch) * t,
            speed: a.speed + (b.speed - a.speed) * t,
            water_flow: a.water_flow + (b.water_flow - a.water_flow) * t,
            beat: a.beat + (b.beat - a.beat) * t,
            fin_phase: a.fin_phase + (b.fin_phase - a.fin_phase) * t,
            turn_speed: a.turn_speed + (b.turn_speed - a.turn_speed) * t,
            trailing_turn: a.trailing_turn + (b.trailing_turn - a.trailing_turn) * t,
            effort: a.effort + (b.effort - a.effort) * t,
        }
    }

    fn frame(&self, time: f32) -> f32 {
        ((time - self.opened_at) / STEP).max(0.)
    }

    fn resume_visible(&mut self, time: f32) {
        if time - self.opened_at - self.ticks as f32 * STEP > 0.5 {
            self.opened_at = time - (self.ticks + 2) as f32 * STEP;
            self.previous = self.current;
        }
    }
}

pub fn brood_routes(count: usize, time: f32, rng: &mut impl Rng) -> Vec<BroodRoute> {
    let mut depths = (0..count)
        .map(|i| (i as f32 + rng.random_range(0.12..0.88)) / count as f32)
        .collect::<Vec<_>>();
    depths.shuffle(rng);
    depths
        .into_iter()
        .map(|depth| BroodRoute::new(rng.random(), time, depth))
        .collect()
}

#[cfg(test)]
fn brood_swim(
    painter: &Painter,
    tank: Rect,
    feeding_levels: FeedingLevels,
    brood: impl ExactSizeIterator<Item = (Sex, Appearance)>,
    routes: &mut [BroodRoute],
    artemia: &mut Artemia,
    time: f32,
) {
    brood_swim_at_age(
        painter,
        tank,
        feeding_levels,
        brood,
        routes,
        artemia,
        time,
        Scenery::full(tank, Backdrop::FIRST),
        BroodAge::ADULT,
        BroodSkin::Auto,
    );
}

pub enum BroodSkin {
    Auto,
    Compact,
}

pub fn brood_swim_at_age(
    painter: &Painter,
    tank: Rect,
    feeding_levels: FeedingLevels,
    brood: impl ExactSizeIterator<Item = (Sex, Appearance)>,
    routes: &mut [BroodRoute],
    artemia: &mut Artemia,
    time: f32,
    scenery: Scenery,
    age: BroodAge,
    skin: BroodSkin,
) {
    let water = tank.shrink2(tank.size() * vec2(0.014, 0.037));
    swim_school(
        painter,
        tank,
        water,
        Some(feeding_levels),
        Some(scenery),
        age,
        brood.map(|(sex, look)| Resident::Line(sex, look)),
        routes,
        artemia,
        time,
        skin,
    );
}

#[derive(Clone, Copy)]
enum Resident {
    Line(Sex, Appearance),
    Stock(Fish, BodyColor),
}

impl Resident {
    fn sex(self) -> Sex {
        match self {
            Self::Line(sex, _) => sex,
            Self::Stock(fish, _) => fish.sex,
        }
    }

    fn paint(
        self,
        painter: &Painter,
        mut pose: Pose,
        view: LineView,
        age: BroodAge,
    ) -> Option<super::Placement> {
        match self {
            Self::Line(sex, look) => draw_line_at_age(painter, sex, look, pose, view, age),
            Self::Stock(fish, color) => {
                if fish.sex == Sex::Dam {
                    pose.size *= 0.89;
                }
                let small = pose.size * 2. * painter.ctx().pixels_per_point() <= 220.;
                let texture = super::skin::texture(painter.ctx(), &fish, color, small);
                let (anchor, display) = match view {
                    LineView::Brood { mouth_target, display, .. } => (mouth_target, display),
                    _ => (None, 0.),
                };
                Some(super::motion::paint_stock(
                    painter,
                    &texture,
                    fish.sex,
                    super::fan(&fish, color),
                    pose,
                    anchor,
                    display,
                ))
            }
        }
    }
}

fn swim_school(
    painter: &Painter,
    tank: Rect,
    water: Rect,
    feeding_levels: Option<FeedingLevels>,
    scenery: Option<Scenery>,
    age: BroodAge,
    brood: impl ExactSizeIterator<Item = Resident>,
    routes: &mut [BroodRoute],
    artemia: &mut Artemia,
    time: f32,
    skin: BroodSkin,
) {
    let count = brood.len();
    debug_assert_eq!(count, routes.len());
    if count == 0 || !water.is_positive() {
        return;
    }
    let brood = brood.collect::<Vec<_>>();
    let scale = if feeding_levels.is_some() {
        (0.30 * (water.area() / count as f32).sqrt())
            .min(water.width() * 0.066)
            .min(water.height() * 0.17)
    } else if count == 4 {
        (water.width() * 0.13).min(water.height() * 0.36)
    } else if count == 1 || matches!(brood[0], Resident::Stock(..)) {
        (water.width() * 0.18).min(water.height() * 0.47)
    } else {
        (water.width() * 0.17).min(water.height() * 0.64)
    };
    let spacing = (2.7 * scale / (water.width() - 2.32 * scale)).clamp(0.095, 0.45);
    artemia.prepare(routes, time);
    let shelters = scenery.map(|scene| social::Refuges::cached(painter, scene, water, scale));
    social::interact_in(
        brood.iter().map(|fish| fish.sex()),
        routes,
        spacing,
        shelters,
        age.is_adult(),
    );
    for (&resident, route) in brood.iter().zip(routes.iter_mut()) {
        if let Resident::Line(_, look) = resident {
            route.match_fins(look);
        }
        route.resume_visible(time);
    }
    if count > 1 {
        contact::advance(routes, &brood, water, scale, age, time);
    }
    let mut swimmers = brood
        .into_iter()
        .zip(routes.iter_mut())
        .enumerate()
        .map(|(index, (resident, route))| {
            let (pose, depth, effort) = brood_pose(water, scale, route, time);
            let food = feeding_levels
                .and_then(|levels| route.feeding_view(water, scale, levels, pose.center));
            let display = route.display_open;
            (depth, pose, resident, effort, food, index, display)
        })
        .collect::<Vec<_>>();
    swimmers.sort_unstable_by(|a, b| b.0.total_cmp(&a.0));
    let water_painter = painter.with_clip_rect(water);
    let compact_skin = count > 32 || matches!(skin, BroodSkin::Compact);
    let mut next_prey = 0;
    for (depth, pose, resident, effort, food, index, display) in swimmers {
        artemia.paint_behind(painter, tank, depth, &mut next_prey);
        if let Some(food) = food.filter(|food| food.visible) {
            let radius = (0.045 * scale).clamp(1.6, 2.5);
            painter.circle_filled(food.point, radius + 0.5, Color32::from_rgb(114, 71, 37));
            painter.circle_filled(food.point, radius, Color32::from_rgb(230, 151, 62));
            painter.circle_filled(
                food.point - vec2(0.3, 0.35) * radius,
                0.42 * radius,
                Color32::from_rgb(253, 212, 137),
            );
        }
        let route = &mut routes[index];
        let tick = ((time - route.opened_at) / STEP - 1.).max(0.);
        let feeding_outside_swim_area = food.is_some_and(|f| f.mouth_target.is_some())
            || matches!(route.activity, Activity::Hunt(_));
        let mouth_target = match route.activity {
            Activity::Hunt(hunt) => Some((hunt.mouth(tank, tick), 1.)),
            _ => food
                .and_then(|food| food.mouth_target)
                .or_else(|| route.leaving_prey(tank, tick)),
        };
        let fish_size = vec2(4.2, 2.4) * pose.size;
        let mut fish_painter = if feeding_outside_swim_area {
            painter.clone()
        } else {
            water_painter.clone()
        };
        fish_painter.multiply_opacity(route.transition_opacity(time));
        let placement = resident.paint(
            &fish_painter,
            pose,
            LineView::Brood {
                depth,
                dense: compact_skin,
                effort,
                mouth_target,
                display,
            },
            age,
        );
        let Some(placement) = placement else { continue };
        if let Some(scenery) = scenery {
            scenery.occlude(
                &water_painter,
                Rect::from_center_size(placement.center, fish_size),
                depth,
            );
        }
        if let (Some(food), Some((_, blend))) = (food, mouth_target)
            && food.visible
            && blend >= 0.98
        {
            route.bite(food.point, placement.mouth);
        }
        artemia.observe(route, placement, tank, water, scale, depth);
    }
    artemia.paint_behind(painter, tank, 0., &mut next_prey);
}

fn perspective(depth: f32) -> f32 {
    1.38 / (1. + 1.72 * depth)
}

fn project(water: Rect, scale: f32, position: Vec3) -> Pos2 {
    let depth = position.z / VOLUME.z;
    let height = 2. * position.y / VOLUME.y - 1.;
    // Keep perspective in the open water while the surface and bottom remain
    // close to their boundaries in the background photograph.
    let y = height - (0.20 * height + 0.13) * depth * (1. - height.abs());
    let size = scale * perspective(depth);
    let room = (water.size() * 0.5 - vec2(size * 1.16, size * 0.78)).max(vec2(0., 0.));
    water.center() + room * vec2(2. * position.x - 1., y)
}

// At fixed depth the camera is linear across the tank and monotone from
// surface to gravel. Invert it when releasing an explicitly positioned fish.
fn unproject(water: Rect, scale: f32, point: Pos2, z: f32) -> Vec3 {
    let left = project(water, scale, Vec3::new(0., 0., z)).x;
    let right = project(water, scale, Vec3::new(1., 0., z)).x;
    let x = (point.x - left) / (right - left).max(1.);
    let (mut top, mut bottom) = (0., VOLUME.y);
    for _ in 0..12 {
        let mid = (top + bottom) * 0.5;
        if project(water, scale, Vec3::new(x, mid, z)).y < point.y {
            top = mid;
        } else {
            bottom = mid;
        }
    }
    Vec3::new(x, (top + bottom) * 0.5, z).clamp(WALL_MARGIN, VOLUME - WALL_MARGIN)
}

pub(super) fn brood_pose(
    water: Rect,
    scale: f32,
    route: &mut BroodRoute,
    time: f32,
) -> (Pose, f32, f32) {
    let fish = route.sample(time);
    let depth = fish.position.z / VOLUME.z;
    let pose = Pose {
        center: project(water, scale, fish.position),
        size: scale * perspective(depth),
        yaw: fish.yaw,
        pitch: if matches!(
            route.activity,
            Activity::FindFood | Activity::AtFood { .. } | Activity::Hunt(_)
        ) {
            fish.pitch
        } else {
            let cruising_pitch =
                fish.pitch.clamp(-0.49, 0.49) * (0.62 + 0.38 * fish.yaw.cos().abs());
            fish.pitch + (cruising_pitch - fish.pitch) * route.bite_recovery(route.ticks as f32)
        },
        beat: fish.beat,
        fin_phase: fish.fin_phase,
        turn_speed: 0.30 * fish.turn_speed + 0.70 * fish.trailing_turn,
        thrust: fish.effort,
        water_flow: fish.water_flow,
    };
    (pose, depth, fish.effort)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy_egui::egui::{self, Context, RawInput, Shape};
    use guppy_garden::lineage::{Genome, Strain};

    fn aquarium_frame(
        ctx: &Context,
        screen: Rect,
        levels: FeedingLevels,
        brood: &[(Sex, Appearance)],
        routes: &mut [BroodRoute],
        time: f32,
    ) -> egui::FullOutput {
        ctx.run(
            RawInput {
                screen_rect: Some(screen),
                ..Default::default()
            },
            |ctx| {
                brood_swim(
                    &ctx.layer_painter(egui::LayerId::background())
                        .with_clip_rect(screen),
                    screen,
                    levels,
                    brood.iter().copied(),
                    routes,
                    &mut Artemia::default(),
                    time,
                );
            },
        )
    }

    #[test]
    fn a_bottom_bite_puts_the_visible_lips_on_the_crumb_with_the_belly_above_the_gravel() {
        use crate::fish_art::{
            line_skin::{ATLAS_HEIGHT, ATLAS_WIDTH},
            motion::body_section,
        };
        for (sex, yaw, side, width) in [
            (Sex::Dam, 1.54, 1., 1050.),
            (Sex::Dam, 1.62, -1., 545.),
            (Sex::Sire, 0.22, 1., 545.),
            (Sex::Sire, 3.04, -1., 1050.),
        ] {
            let ctx = Context::default();
            let screen = Rect::from_min_size(Pos2::ZERO, vec2(width, 720.));
            let levels = FeedingLevels {
                surface: 18.,
                bottom: 709.,
            };
            let look = Genome::founder(Strain::YellowPearl, sex).appearance(sex);
            let brood = [(sex, look)];
            let mut fish = BroodRoute::cruising(303);
            fish.current.yaw = yaw;
            fish.feed_at_bottom = true;
            fish.seek_food();
            fish.feeding_side = side;
            fish.goal = Vec3::new(0.55, VOLUME.y - 0.016, 0.10);
            fish.current.position = fish.goal - Vec3::new(side * 0.066, 0.115, 0.);
            fish.previous = fish.current;
            let mut bitten = false;
            for frame in 0..300 {
                let out = aquarium_frame(
                    &ctx,
                    screen,
                    levels,
                    &brood,
                    std::slice::from_mut(&mut fish),
                    frame as f32 / 30.,
                );
                if bitten && matches!(fish.activity, Activity::Swim) {
                    break;
                }
                let crumb = out.shapes.iter().find_map(|s| match &s.shape {
                    Shape::Circle(c) if c.radius > 1. => Some(c.center),
                    _ => None,
                });
                let mesh = out
                    .shapes
                    .iter()
                    .find_map(|s| match &s.shape {
                        Shape::Mesh(m) => Some(m),
                        _ => None,
                    })
                    .unwrap();
                let mut belly = f32::NEG_INFINITY;
                let mut lip_distance = f32::INFINITY;
                for vertex in &mesh.vertices {
                    let u = vertex.uv.x * ATLAS_WIDTH;
                    let v = vertex.uv.y * ATLAS_HEIGHT;
                    let (top, bottom) = body_section(sex, u);
                    if (u - 0.993).abs() < 0.0001
                        && (v - (top + bottom) * 0.5).abs() < 0.001
                        && let Some(crumb) = crumb
                    {
                        lip_distance = lip_distance.min(vertex.pos.distance(crumb));
                    }
                    if (0.45..=0.81).contains(&u) && (v - bottom).abs() < 0.0001 {
                        belly = belly.max(vertex.pos.y);
                    }
                }
                assert!(
                    belly < levels.bottom - 2.,
                    "{sex:?} belly grazed the gravel at frame {frame}"
                );
                if matches!(
                    fish.activity,
                    Activity::AtFood {
                        eaten_at: Some(_),
                        ..
                    }
                ) && !bitten
                {
                    assert!(
                        lip_distance < 2.7,
                        "{sex:?} lips missed the crumb by {lip_distance:.2} px"
                    );
                    assert!(
                        levels.bottom - belly > width * 0.010,
                        "{sex:?} belly clearance {:.1} px, yaw {yaw}",
                        levels.bottom - belly
                    );
                    bitten = true;
                } else if bitten {
                    assert!(
                        crumb.is_none(),
                        "the crumb was still visible after the bite"
                    );
                }
            }
            assert!(bitten, "{sex:?} did not reach the bottom");
            assert!(
                matches!(fish.activity, Activity::Swim),
                "{sex:?} did not leave the bottom"
            );
        }
    }

    #[test]
    fn a_female_pauses_and_turns_to_watch_a_male_until_his_display_ends() {
        let screen = Rect::from_min_size(Pos2::ZERO, vec2(1040., 650.));
        let levels = FeedingLevels {
            surface: 20.,
            bottom: 634.,
        };
        let ctx = Context::default();
        let brood = [Sex::Sire, Sex::Dam].map(|sex| {
            (
                sex,
                Genome::founder(Strain::YellowPearl, sex).appearance(sex),
            )
        });
        let mut routes = [BroodRoute::cruising(303), BroodRoute::cruising(71)];
        for (i, fish) in routes.iter_mut().enumerate() {
            fish.next_social = 0;
            fish.current.position =
                Vec3::new(0.39 + i as f32 * 0.12, 0.25, 0.13 + i as f32 * 0.032);
            fish.current.yaw = 0.;
            fish.current.pitch = 0.;
            fish.previous = fish.current;
            fish.goal = Vec3::new(0.9, 0.25, 0.15);
        }
        let mut watched = 0;
        let mut longest = 0;
        let mut left = false;
        for frame in 0..300 {
            aquarium_frame(
                &ctx,
                screen,
                levels,
                &brood,
                &mut routes,
                frame as f32 / 30.,
            );
            let [male, female] = &routes;
            let to_male = male.current.position - female.current.position;
            let facing = angle_delta(female.current.yaw, (-to_male.z).atan2(to_male.x)).abs();
            if matches!(male.activity, Activity::Display { target: 1, .. })
                && facing < 0.50
                && female.current.speed < female.pace * 0.22
            {
                watched += 1;
                longest = longest.max(watched);
            } else {
                watched = 0;
            }
            if longest >= 30
                && matches!(female.activity, Activity::Swim)
                && female.current.speed > female.pace * 0.35
            {
                left = true;
                break;
            }
        }
        assert!(
            longest >= 30,
            "female watched her displaying partner for only {longest} frames"
        );
        assert!(left, "the female did not swim away after the display");
    }

    #[test]
    fn two_suitors_cannot_share_a_watching_female_or_keep_her_after_the_partner_leaves() {
        let brood = [Sex::Dam, Sex::Sire, Sex::Sire].map(|sex| {
            (
                sex,
                Genome::founder(Strain::YellowPearl, sex).appearance(sex),
            )
        });
        let mut routes = [
            BroodRoute::cruising(101),
            BroodRoute::cruising(202),
            BroodRoute::cruising(303),
        ];
        for (i, route) in routes.iter_mut().enumerate() {
            route.current.position = Vec3::new([0.50, 0.37, 0.64][i], 0.25, 0.15);
            route.ticks = 32;
            route.next_social = 0;
            if i != 0 {
                route.activity = Activity::Follow {
                    target: 0,
                    since: 0,
                    until: 140,
                };
            }
        }
        social::interact(brood.iter().map(|f| f.0), &mut routes, 0.16);
        let Activity::Watch { target, .. } = routes[0].activity else {
            panic!("the female was not watching");
        };
        assert!(matches!(
            routes[target].activity,
            Activity::Display { target: 0, .. }
        ));
        assert_eq!(
            routes
                .iter()
                .filter(|r| matches!(r.activity, Activity::Display { target: 0, .. }))
                .count(),
            1
        );
        routes[target].seek_food();
        social::interact(brood.iter().map(|f| f.0), &mut routes, 0.16);
        assert!(matches!(routes[0].activity, Activity::Swim));
        assert!(matches!(routes[target].activity, Activity::FindFood));
    }

    #[test]
    fn a_male_follows_a_nearby_female_or_displays_beside_a_male() {
        let pos = Vec3::new(0.4, 0.25, 0.2);
        for sex in [Sex::Dam, Sex::Sire] {
            let brood = [Sex::Sire, Sex::Dam, sex]
                .map(|s| (s, Genome::founder(Strain::YellowPearl, s).appearance(s)));
            let positions = [
                pos,
                pos + Vec3::new(0.04, 0., 0.12),
                pos + Vec3::new(0.15, 0., 0.02),
            ];
            let mut routes = [303, 304, 305].map(BroodRoute::cruising);
            for (route, position) in routes.iter_mut().zip(positions) {
                route.current.position = position;
                route.current.yaw = 0.;
                route.next_social = 0;
            }
            social::interact(brood.iter().map(|f| f.0), &mut routes, 0.14);
            let fish = &mut routes[0];
            match (sex, fish.activity) {
                (Sex::Dam, Activity::Follow { target: 2, .. }) => {
                    assert!(fish.goal.x < positions[2].x - 0.06);
                }
                (Sex::Sire, Activity::Display { target: 2, .. }) => {
                    assert!(fish.goal.z > positions[2].z + 0.04);
                }
                _ => panic!("the male did not react according to the nearby fish's sex"),
            }
            fish.sample(3.);
            assert!(matches!(fish.activity, Activity::Swim));
        }
    }

    #[test]
    fn a_brief_hover_keeps_the_fins_moving_and_then_ends() {
        let mut fish = BroodRoute::cruising(303);
        fish.next_hover = 0;
        let start = fish.current.beat;
        let paused = fish.sample(0.5);
        assert!(matches!(fish.activity, Activity::Hover { .. }));
        assert!(paused.speed < fish.pace * 0.19);
        assert!(paused.beat > start + 1.);
        let moving = fish.sample(2.);
        assert!(matches!(fish.activity, Activity::Swim));
        assert!(moving.speed > paused.speed * 2.);
    }

    #[test]
    fn a_hover_lowers_the_free_fins_and_cruising_spreads_them_again() {
        use crate::fish_art::{draw_line_at_age, line_motion::projected_caudal_ray,
            line_skin::{ATLAS_HEIGHT, ATLAS_WIDTH}};
        use guppy_garden::breeding_room::Origin;

        let age = BroodAge::ADULT;
        let sex = Sex::Sire;
        let look = Origin::Stock(Strain::YellowPearl).appearance(sex);
        let mut route = BroodRoute::cruising(303);
        route.next_hover = 0;
        let bounds = Rect::from_min_size(Pos2::ZERO, vec2(430., 260.));
        let mut fins = |time| {
            let output = Context::default().run(Default::default(), |ctx| {
                let (mut pose, _, _) = brood_pose(bounds, 100., &mut route, time);
                // Hold the view and stroke fixed to isolate the speed of the fish.
                pose.center = bounds.center();
                pose.size = 106.;
                pose.yaw = 0.;
                pose.pitch = 0.;
                pose.beat = 0.;
                pose.fin_phase = 0.;
                pose.turn_speed = 0.;
                draw_line_at_age(&ctx.layer_painter(egui::LayerId::background()),
                    sex, look, pose, LineView::Inspection(0.), age);
            });
            let mesh = output.shapes.iter().find_map(|s| match &s.shape {
                Shape::Mesh(mesh) => Some(mesh.as_ref()),
                _ => None,
            }).unwrap();
            let ray = |q, tip| projected_caudal_ray(mesh, sex, look, age, q, tip);
            let root = ray(0., false);
            let top = mesh.vertices.iter().filter(|v| {
                v.uv.x < 0.67 / ATLAS_WIDTH && v.uv.y >= 1. / ATLAS_HEIGHT
            }).map(|v| v.pos.y).fold(f32::INFINITY, f32::min);
            (root, root.y - top, ray(1., true).y - ray(-1., true).y, ray(0., true).y - root.y)
        };
        let (joint, raised, spread, raised_tail) = fins(0.);
        let (resting_joint, lowered, folded, dropped_tail) = fins(0.58);
        let (_, lifted, reopened, _) = fins(2.4);
        assert!(joint.distance(resting_joint) < 0.25, "caudal insertion moves during folding");
        assert!(lowered < 0.80 * raised, "resting dorsal {lowered}, raised {raised}");
        assert!(folded < 0.91 * spread, "folded tail {folded}, spread {spread}");
        assert!(dropped_tail > raised_tail + 2., "resting tail {dropped_tail}, raised {raised_tail}");
        assert!(lifted > lowered + 4. && reopened > folded + 3., "dorsal {lifted}, caudal {reopened}");
    }

    #[test]
    fn hidden_aquarium_resumes_at_its_last_position_and_the_fin_clocks_keep_running() {
        let mut route = BroodRoute::cruising(362);
        let before = route.sample(2.);
        let ticks = route.ticks;
        route.resume_visible(3602.);
        let after = route.sample(3602.);
        assert!(route.ticks - ticks <= 3);
        assert!(before.position.distance(after.position) < 0.008);
        assert!(after.fin_phase > before.fin_phase && after.beat > before.beat);
    }

    #[test]
    fn a_fish_keeps_moving_after_taking_a_crumb() {
        let mut fish = BroodRoute::new(303, 0., 0.5);
        fish.seek_food();
        fish.current.position = fish.goal;
        fish.previous = fish.current;
        fish.current.speed = 0.;
        fish.activity = Activity::AtFood {
            entry: fish.feeding_approach(),
            since: 0,
            eaten_at: Some(0),
        };
        let start = fish.current.position;
        let end = fish.sample(0.42);
        assert!(end.speed > fish.pace * 0.28);
        assert!(start.distance(end.position) > 0.005);
    }

    #[test]
    fn a_foreground_cruise_pass_stays_nearly_horizontal() {
        let mut fish = BroodRoute::cruising(303);
        let start = Vec3::new(0.26, 0.20, VOLUME.z * 0.12);
        fish.current.position = start;
        fish.current.yaw = 0.;
        fish.current.pitch = 0.;
        fish.previous = fish.current;
        fish.goal = Vec3::new(0.85, 0.46, start.z);
        fish.goal_until = 1200;
        let end = fish.sample(3.);
        assert!(end.position.x - start.x > 0.07);
        assert!((end.position.y - start.y).abs() < 0.018);
    }

    #[test]
    fn a_steep_approach_changes_height_without_spinning() {
        for bottom in [false, true] {
            let mut fish = BroodRoute::new(71, 0., 0.5);
            fish.activity = Activity::FindFood;
            let start = fish.current.position;
            fish.goal = Vec3::new(
                start.x + 0.002,
                if bottom { VOLUME.y - 0.016 } else { 0.016 },
                start.z,
            );
            fish.current.yaw = 2.4;
            fish.previous = fish.current;
            let mut largest_turn = 0_f32;
            for frame in 1..=54 {
                let pose = fish.sample(frame as f32 / 30.);
                largest_turn = largest_turn.max(angle_delta(2.4, pose.yaw).abs());
            }
            assert!(
                largest_turn < 0.55,
                "steep feeding approach turned {largest_turn:.2} rad"
            );
            assert!((fish.current.position.y - start.y).abs() > 0.032);
        }
    }

    #[test]
    fn approaching_a_food_goal_does_not_eat_it_until_the_mouth_makes_contact() {
        let mut fish = BroodRoute::new(303, 0., 0.5);
        fish.seek_food();
        fish.current.position = fish.feeding_approach();
        fish.step();
        let crumb = Pos2::new(120., 850.);
        fish.bite(crumb, crumb - vec2(0., 18.));
        assert!(
            matches!(fish.activity, Activity::AtFood { eaten_at: None, .. }),
            "reaching the route's centre point must not consume the crumb"
        );
        fish.bite(crumb, crumb + vec2(0.5, 0.5));
        assert!(matches!(
            fish.activity,
            Activity::AtFood {
                eaten_at: Some(_),
                ..
            }
        ));
    }

    #[test]
    fn fish_reach_and_peck_at_both_the_surface_and_the_bottom() {
        for (width, height) in [(1368., 900.), (540., 852.)] {
            let screen = Rect::from_min_size(Pos2::ZERO, vec2(width, height));
            let natural_height = (width / 3_f32).min(height);
            let levels = FeedingLevels {
                surface: natural_height * 0.075,
                bottom: height - natural_height * 0.028,
            };
            let mut visits = [0, 0];
            for (seed, sex) in [(101, Sex::Sire), (404, Sex::Dam)] {
                let mut fish = BroodRoute::new(seed, 0., 0.5);
                let look = Genome::founder(Strain::YellowPearl, sex).appearance(sex);
                let ctx = Context::default();
                for frame in 1..=120 * 12 {
                    let time = frame as f32 / 12.;
                    fish.sample(time);
                    let Activity::AtFood { eaten_at: None, .. } = fish.activity else {
                        continue;
                    };
                    let _ = ctx.run(
                        RawInput {
                            screen_rect: Some(screen),
                            ..Default::default()
                        },
                        |ctx| {
                            let painter = ctx
                                .layer_painter(egui::LayerId::background())
                                .with_clip_rect(screen);
                            brood_swim(
                                &painter,
                                screen,
                                levels,
                                [(sex, look)].into_iter(),
                                std::slice::from_mut(&mut fish),
                                &mut Artemia::default(),
                                time,
                            );
                        },
                    );
                    if matches!(
                        fish.activity,
                        Activity::AtFood {
                            eaten_at: Some(_),
                            ..
                        }
                    ) {
                        let at_bottom = fish.goal.y > VOLUME.y * 0.5;
                        visits[usize::from(at_bottom)] += 1;
                    }
                }
            }
            assert!(
                visits[0] >= 2 && visits[1] >= 2,
                "{width}×{height} feeding visits: {visits:?}"
            );
        }
    }
}
