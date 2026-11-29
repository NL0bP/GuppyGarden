use super::{
    Activity, BroodAge, BroodRoute, Rect, Resident, Sex, Swimmer, VOLUME, Vec3, WALL_MARGIN, smooth,
};

#[derive(Clone, Copy)]
struct Body {
    length: f32,
    radius: f32,
}

impl Body {
    fn new(resident: Resident, length: f32, age: BroodAge) -> Self {
        let (length, thickness) = match resident {
            Resident::Line(_, look) => {
                let look = age.appearance(look);
                (
                    length * f32::from(look.body_length_mm) / 28.,
                    f32::from(look.body_depth_pct) / 200.,
                )
            }
            Resident::Stock(fish, _) if fish.sex == Sex::Dam => (length * 0.89, 0.159),
            Resident::Stock(..) => (length, 0.126),
        };
        Self {
            length,
            radius: length * thickness,
        }
    }

    fn at(self, fish: Swimmer, offset: Vec3) -> Capsule {
        let axis = fish.heading() * self.length;
        let origin = fish.position + offset;
        Capsule {
            // The pose is centred on the silhouette, including the tail fin.
            rear: origin - 0.21 * axis,
            front: origin + (0.62 - self.radius / self.length) * axis,
            radius: self.radius,
        }
    }
}

#[derive(Clone, Copy)]
struct Capsule {
    rear: Vec3,
    front: Vec3,
    radius: f32,
}

impl Capsule {
    // Closest points on the two solid body axes, in tank coordinates.
    fn separation(self, other: Self, margin: f32) -> Option<Vec3> {
        let range = self.radius + other.radius + margin;
        let a = self.front - self.rear;
        let b = other.front - other.rear;
        let offset = self.rear - other.rear;
        let bound = 0.5 * (a.length() + b.length()) + range;
        if (offset + 0.5 * (a - b)).length_squared() >= bound * bound {
            return None;
        }
        let aa = a.length_squared();
        let bb = b.length_squared();
        let ab = a.dot(b);
        let ad = a.dot(offset);
        let bd = b.dot(offset);
        let determinant = aa * bb - ab * ab;
        let mut s = if determinant > 1e-5 * aa * bb {
            ((ab * bd - ad * bb) / determinant).clamp(0., 1.)
        } else {
            0.
        };
        let t = (ab * s + bd) / bb;
        let t = if (0. ..=1.).contains(&t) {
            t
        } else {
            let end = t.clamp(0., 1.);
            s = ((ab * end - ad) / aa).clamp(0., 1.);
            end
        };
        let delta = offset + a * s - b * t;
        (delta.length_squared() < range * range).then_some(delta)
    }
}

struct Contact {
    body: Body,
    until: u32,
    passing: Vec3,
}

pub(super) fn advance(
    routes: &mut [BroodRoute],
    residents: &[Resident],
    water: Rect,
    scale: f32,
    age: BroodAge,
    time: f32,
) {
    // Convert the mid-tank scale of a 28 mm body to tank units.
    let length = 0.92 * scale / (water.width() - 1.72 * scale);
    let mut contacts = residents
        .iter()
        .zip(routes.iter())
        .map(|(&resident, route)| Contact {
            body: Body::new(resident, length, age),
            until: route.frame(time) as u32,
            passing: Vec3::ZERO,
        })
        .collect::<Vec<_>>();
    while routes.iter().zip(&contacts).any(|(r, c)| r.ticks < c.until) {
        steer(&mut contacts, routes);
        for (route, contact) in routes.iter_mut().zip(&contacts) {
            if route.ticks < contact.until {
                route.ticks += 1;
                route.step_with_passing(contact.passing.clamp_length_max(0.26));
            }
        }
        // A second pass handles a fish pushed into a different neighbour.
        if resolve(&contacts, routes) {
            resolve(&contacts, routes);
        }
    }
}

fn steer(contacts: &mut [Contact], routes: &[BroodRoute]) {
    for contact in contacts.iter_mut() {
        contact.passing = Vec3::ZERO;
    }
    for (i, a) in routes.iter().enumerate() {
        for (j, b) in routes.iter().enumerate().skip(i + 1) {
            let delta = a.current.position - b.current.position;
            let va = a.glide_direction * a.current.speed;
            let vb = b.glide_direction * b.current.speed;
            let relative = va - vb;
            let closing = -delta.dot(relative);
            if closing <= 0. {
                continue;
            }
            let lead = (closing / relative.length_squared()).min(0.48);
            let reach = contacts[i].body.length + contacts[j].body.length;
            if (delta + relative * lead).length_squared() >= reach * reach {
                continue;
            }
            let body_a = contacts[i].body.at(a.current, va * lead);
            let body_b = contacts[j].body.at(b.current, vb * lead);
            let margin = 0.45 * (body_a.radius + body_b.radius);
            if let Some(gap) = body_a.separation(body_b, margin) {
                // Pass on opposite sides when heading into the same water.
                let side = Vec3::Y.cross(relative).normalize_or_zero();
                let side = if side.dot(delta) < -0.0015 {
                    -side
                } else {
                    side
                };
                let strength =
                    0.20 * (1. - smooth(0., body_a.radius + body_b.radius + margin, gap.length()));
                contacts[i].passing += side * strength;
                contacts[j].passing -= side * strength;
            }
        }
    }
}

fn resolve(contacts: &[Contact], routes: &mut [BroodRoute]) -> bool {
    let mut touched = false;
    for i in 0..routes.len() {
        let (left, right) = routes.split_at_mut(i + 1);
        let a = &mut left[i];
        for (offset, b) in right.iter_mut().enumerate() {
            let a_dimensions = contacts[i].body;
            let b_dimensions = contacts[i + 1 + offset].body;
            let reach = 0.62 * (a_dimensions.length + b_dimensions.length);
            if a.current.position.distance_squared(b.current.position) >= reach * reach {
                continue;
            }
            let a_body = a_dimensions.at(a.current, Vec3::ZERO);
            let b_body = b_dimensions.at(b.current, Vec3::ZERO);
            let Some(gap) = a_body.separation(b_body, 0.) else {
                continue;
            };
            let distance = gap.length();
            let normal = if distance > 0.00001 {
                gap / distance
            } else {
                Vec3::Y.cross(a.current.heading()).normalize_or(Vec3::X)
            };
            let correction = normal * (a_body.radius + b_body.radius - distance);
            // A fish already taking a bite has a visible mouth anchor.
            let available = |route: &BroodRoute| {
                !matches!(route.activity, Activity::Hunt(_) | Activity::AtFood { .. })
            };
            let (free_a, free_b) = (available(a), available(b));
            let shift = |route: &mut BroodRoute, delta: Vec3| {
                let before = route.current.position;
                route.current.position = (before + delta).clamp(WALL_MARGIN, VOLUME - WALL_MARGIN);
                route.current.position - before
            };
            if free_a {
                let moved = shift(a, correction * if free_b { 0.5 } else { 1. });
                if free_b {
                    let returned = shift(b, moved - correction);
                    shift(a, correction + returned - moved);
                }
            } else if free_b {
                shift(b, -correction);
            }
            touched |= free_a || free_b;
        }
    }
    touched
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fish_art::brood_motion::STEP;
    use bevy_egui::egui::{Pos2, vec2};
    use guppy_garden::lineage::{Genome, Strain};

    #[test]
    fn opposite_swimmers_pass_sideways_without_crossing_through_each_other() {
        let water = Rect::from_min_size(Pos2::ZERO, vec2(1100., 600.));
        let scale = 50.;
        let age = BroodAge::ADULT;
        let sex = Sex::Sire;
        let residents = [Resident::Line(
            sex,
            Genome::founder(Strain::YellowPearl, sex).appearance(sex),
        ); 2];
        let body = Body::new(
            residents[0],
            0.92 * scale / (water.width() - 1.72 * scale),
            age,
        );
        let mut routes = [0.09, 0.29].map(|z| {
            let mut route = BroodRoute::cruising(if z < 0.19 { 2 } else { 4 });
            let goal = Vec3::new(0.5, 0.27, 0.38 - z);
            route.current.position = Vec3::new(0.5, 0.27, z);
            route.current.yaw = if z < 0.19 {
                -super::super::PI * 0.5
            } else {
                super::super::PI * 0.5
            };
            route.current.pitch = 0.;
            route.current.speed = 0.091;
            route.pace = 0.105;
            route.glide_direction = route.current.heading();
            route.previous = route.current;
            route.cruise_to(goal);
            route
        });
        let mut independent = routes.clone();
        let mut reproduced = false;
        let mut passed = false;
        for tick in 1..=215 {
            let time = tick as f32 * STEP;
            let [a, b] = independent.each_mut().map(|route| route.sample(time));
            reproduced |= body
                .at(a, Vec3::ZERO)
                .separation(body.at(b, Vec3::ZERO), -0.001)
                .is_some();

            advance(&mut routes, &residents, water, scale, age, time);
            let [a, b] = routes.each_ref().map(|route| route.current);
            assert!(
                body.at(a, Vec3::ZERO)
                    .separation(body.at(b, Vec3::ZERO), -0.0005)
                    .is_none(),
                "body contact at tick {tick}: {:?} and {:?}",
                a.position,
                b.position
            );
            passed |= a.position.z > b.position.z + 0.025;
        }
        assert!(
            reproduced,
            "the independent routes must reproduce the original collision"
        );
        assert!(passed, "the swimmers should complete the pass");
    }

    #[test]
    fn two_fish_can_share_a_screen_position_at_separate_depths() {
        let routes = [0.24, 0.48].map(|depth| {
            let mut route = BroodRoute::cruising(0);
            route.current.position = Vec3::new(0.5, 0.27, depth * VOLUME.z);
            route.current.yaw = 0.;
            route.current.pitch = 0.;
            route
        });
        let body = Body {
            length: 0.09,
            radius: 0.013,
        };
        let [a, b] = routes
            .each_ref()
            .map(|route| body.at(route.current, Vec3::ZERO));
        assert!(a.separation(b, 0.).is_none());
    }
}
