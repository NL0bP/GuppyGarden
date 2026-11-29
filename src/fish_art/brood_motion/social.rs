use super::*;

#[derive(Clone)]
pub(super) struct Courtship {
    response: u8,
    close_passes: u8,
    last_pass: u32,
}

impl Courtship {
    pub(super) fn new(seed: u64) -> Self {
        Self {
            response: (seed % 5) as u8,
            close_passes: 0,
            last_pass: 0,
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Refuges {
    backdrop: Backdrop,
    sites: [Option<Vec3>; 2],
}

impl Refuges {
    fn for_scene(scenery: Scenery, water: Rect, scale: f32) -> Self {
        let z = VOLUME.z * 0.89;
        let reachable = Rect::from_two_pos(
            project(water, scale, WALL_MARGIN.with_z(z)),
            project(water, scale, (VOLUME - WALL_MARGIN).with_z(z)),
        );
        Self {
            backdrop: scenery.backdrop,
            sites: scenery
                .shelters(reachable)
                .map(|s| s.map(|p| unproject(water, scale, p, z))),
        }
    }

    pub(super) fn cached(painter: &Painter, scenery: Scenery, water: Rect, scale: f32) -> Self {
        use bevy_egui::egui::Id;
        let key = Id::new("reachable aquarium cover");
        let layout = (scenery, water, scale);
        painter.ctx().data_mut(|data| {
            if let Some((_, refuges)) = data
                .get_temp::<((Scenery, Rect, f32), Self)>(key)
                .filter(|(cached, _)| *cached == layout)
            {
                return refuges;
            }
            let refuges = Self::for_scene(scenery, water, scale);
            data.insert_temp(key, (layout, refuges));
            refuges
        })
    }
}

#[derive(Clone, Copy)]
struct Neighbour {
    sex: Sex,
    position: Vec3,
    heading: f32,
    activity: Activity,
    available: bool,
}

#[cfg(test)]
pub(super) fn interact(sexes: impl Iterator<Item = Sex>, routes: &mut [BroodRoute], spacing: f32) {
    let tank = Rect::from_min_size(Pos2::ZERO, vec2(1000., 500.));
    let refuges = Refuges::for_scene(Scenery::full(tank, Backdrop::FIRST), tank, 46.);
    interact_in(sexes, routes, spacing, Some(refuges), true);
}

pub(super) fn interact_in(
    sexes: impl Iterator<Item = Sex>,
    routes: &mut [BroodRoute],
    spacing: f32,
    refuges: Option<Refuges>,
    adults: bool,
) {
    for fish in routes.iter_mut() {
        if let Activity::Shelter { backdrop, side, .. } = fish.activity {
            if let Some(goal) = refuges
                .filter(|r| r.backdrop == backdrop)
                .and_then(|r| r.sites[side])
            {
                fish.goal = goal;
            } else {
                fish.swim_elsewhere();
            }
        }
        if !adults
            && matches!(
                fish.activity,
                Activity::Follow { .. }
                    | Activity::Display { .. }
                    | Activity::Approach { .. }
                    | Activity::Watch { .. }
                    | Activity::Shelter { .. }
            )
        {
            fish.swim_elsewhere();
        }
    }
    let neighbours: Vec<_> = sexes
        .zip(routes.iter())
        .map(|(sex, route)| Neighbour {
            sex,
            position: route.current.position,
            heading: route.current.yaw,
            activity: route.activity,
            available: route.can_join_display()
                && (sex == Sex::Sire || route.ticks >= route.next_social),
        })
        .collect();
    for (index, route) in routes.iter_mut().enumerate() {
        if matches!(route.activity, Activity::Swim) && route.ticks >= route.notice_at {
            route.notice_at = route.ticks + 9;
            route.neighbour_bias = shoal_steering(index, &neighbours);
        }
        if adults {
            route.notice_neighbours(index, &neighbours, spacing);
        }
    }
    if !adults {
        return;
    }

    // A close follow counts once. Reserve the encounter before the next
    // suitor is examined, including when she simply continues swimming.
    for index in 0..routes.len() {
        let male = &routes[index];
        let Activity::Follow { target, since, .. } = male.activity else {
            continue;
        };
        let female = &routes[target];
        let gap = female.current.position - male.current.position;
        if male.ticks - since < 24
            || !female.can_join_display()
            || female.ticks < female.next_social
            || gap.x.abs() > 0.19_f32.max(1.2 * spacing)
            || gap.y.abs() > 0.070
            || gap.z.abs() > 0.085
        {
            continue;
        }
        let female = &mut routes[target];
        if female.ticks.saturating_sub(female.courtship.last_pass) > 55 * 60 {
            female.courtship.close_passes = 0;
        }
        female.courtship.close_passes += 1;
        female.courtship.last_pass = female.ticks;
        if female.courtship.close_passes >= 3 {
            female.retreat(refuges, neighbours[index].position);
            let male = &mut routes[index];
            // He glides through the last place he saw her, losing her track as
            // she turns away into a different layer of water.
            male.cruise_to(neighbours[target].position);
            male.next_social = male.ticks + male.rng.random_range(8 * 60..15 * 60);
            continue;
        }
        if gap.x.abs() < 0.055_f32.max(spacing - 0.15)
            || !(0.035..0.965).contains(&(female.current.position.x - gap.x.signum() * spacing))
        {
            // He passed too close to turn broadside. She has still noticed this
            // approach; he must leave and make another pass before it can count again.
            female.next_social = female.ticks + 2 * 60;
            let male = &mut routes[index];
            male.swim_elsewhere();
            male.next_social = male.ticks + male.rng.random_range(4 * 60..9 * 60);
            continue;
        }
        let response = female.courtship.response;
        female.courtship.response = female.rng.random_range(0..5);
        let male = &mut routes[index];
        let duration = male.rng.random_range(195..270);
        male.activity = Activity::Display {
            target,
            until: male.ticks + duration,
            heading: male.current.yaw,
        };
        male.update_social_goal(neighbours[target], spacing);
        male.next_social = male.ticks + duration + male.rng.random_range(6 * 60..13 * 60);
        let female = &mut routes[target];
        let until = female.ticks + duration;
        match response {
            0 | 1 => {
                female.activity = Activity::Watch {
                    target: index,
                    until,
                };
                female.goal = neighbours[index].position;
            }
            2 | 3 => {
                female.activity = Activity::Approach {
                    target: index,
                    until,
                };
                female.update_social_goal(neighbours[index], spacing);
            }
            _ => {} // Keep her existing course or let her scheduled feeding begin.
        }
        female.next_social = female.ticks + duration + female.rng.random_range(5 * 60..12 * 60);
    }
}

// A loose shoal: only fish within the same patch of water affect the pass.
// Give the nearest neighbour room first, then weakly match its direction.
fn shoal_steering(index: usize, neighbours: &[Neighbour]) -> Vec3 {
    let me = neighbours[index];
    let mut nearest = 0.14_f32.powi(2);
    let mut bias = Vec3::ZERO;
    for (other, fish) in neighbours.iter().enumerate() {
        if other == index || (fish.position.z - me.position.z).abs() > 0.058 {
            continue;
        }
        let away = me.position - fish.position;
        let gap = away.length_squared();
        if gap >= nearest {
            continue;
        }
        nearest = gap;
        let distance = gap.sqrt();
        let crowding = 1. - smooth(0.025, 0.093, distance);
        let neighbour_heading = Vec3::new(fish.heading.cos(), 0., -fish.heading.sin());
        let ahead = Vec3::new(me.heading.cos(), 0., -me.heading.sin());
        let aligned = ahead.dot(neighbour_heading).max(0.);
        bias = away.normalize_or_zero() * (0.14 * crowding)
            + neighbour_heading * (0.044 * aligned * (1. - crowding));
    }
    bias
}

impl BroodRoute {
    fn retreat(&mut self, refuges: Option<Refuges>, suitor: Vec3) {
        self.courtship.close_passes = 0;
        self.next_social = self.ticks + self.rng.random_range(27 * 60..41 * 60);
        let position = self.current.position;
        if let Some(refuges) = refuges
            && let Some((side, goal)) = refuges
                .sites
                .into_iter()
                .enumerate()
                .filter_map(|(side, site)| site.map(|goal| (side, goal)))
                .min_by(|a, b| {
                    a.1.distance_squared(position)
                        .total_cmp(&b.1.distance_squared(position))
                })
        {
            self.goal = goal;
            self.activity = Activity::Shelter {
                backdrop: refuges.backdrop,
                side,
                deadline: self.ticks + 11 * 60,
                rest_until: None,
            };
        } else {
            // The plain observation tank offers room to break away without foliage.
            let away = (position - suitor).normalize_or_zero();
            self.cruise_to(
                (position + away * 0.29 + Vec3::new(0., 0., 0.10))
                    .clamp(STEERING_MARGIN, VOLUME - STEERING_MARGIN),
            );
        }
    }

    fn can_join_display(&self) -> bool {
        matches!(self.activity, Activity::Swim | Activity::Hover { .. })
            && self.ticks < self.next_food
    }

    fn notice_neighbours(&mut self, index: usize, neighbours: &[Neighbour], spacing: f32) {
        match self.activity {
            Activity::Swim
                if neighbours[index].sex == Sex::Sire
                    && self.ticks >= self.next_social
                    && self.ticks < self.next_food =>
            {
                let pos = self.current.position;
                let radius = 0.25_f32.max(spacing * 1.45);
                let target = neighbours
                    .iter()
                    .enumerate()
                    .filter_map(|(other, fish)| {
                        let distance = fish.position.distance_squared(pos);
                        (other != index
                            && fish.available
                            && (fish.position.z - pos.z).abs() < 0.080
                            && (0.067_f32.powi(2)..radius * radius).contains(&distance))
                        .then_some((other, distance))
                    })
                    .min_by(|a, b| a.1.total_cmp(&b.1));
                if let Some((target, _)) = target {
                    self.next_social = self.ticks + self.rng.random_range(6 * 60..16 * 60);
                    let fish = neighbours[target];
                    let until = self.ticks + self.rng.random_range(87..158);
                    self.activity = if fish.sex == Sex::Dam {
                        Activity::Follow {
                            target,
                            since: self.ticks,
                            until,
                        }
                    } else {
                        Activity::Display {
                            target,
                            until,
                            heading: fish.heading,
                        }
                    };
                    self.update_social_goal(fish, spacing);
                } else {
                    // A fish can enter his local patch between two courtship bouts.
                    self.next_social = self.ticks + self.rng.random_range(32..74);
                }
            }
            Activity::Follow { target, .. }
            | Activity::Display { target, .. }
            | Activity::Approach { target, .. }
            | Activity::Watch { target, .. } => {
                let fish = neighbours[target];
                let partner_available = match self.activity {
                    Activity::Watch { .. } | Activity::Approach { .. } => {
                        matches!(fish.activity, Activity::Display { target, .. } if target == index)
                    }
                    Activity::Display { .. } if fish.sex == Sex::Dam => {
                        matches!(fish.activity, Activity::Watch { target, .. } | Activity::Approach { target, .. } if target == index)
                            || matches!(fish.activity, Activity::Swim | Activity::Hover { .. })
                    }
                    Activity::Follow { .. } => fish.available,
                    _ => !matches!(
                        fish.activity,
                        Activity::FindFood | Activity::AtFood { .. } | Activity::Hunt(_)
                    ),
                };
                let gap = self.current.position.distance(fish.position);
                if !partner_available
                    || gap > 0.37_f32.max(1.9 * spacing)
                    || (gap < 0.048 && !matches!(self.activity, Activity::Follow { .. }))
                {
                    self.swim_elsewhere();
                } else {
                    self.update_social_goal(fish, spacing);
                }
            }
            _ => {}
        }
    }

    fn update_social_goal(&mut self, partner: Neighbour, spacing: f32) {
        if matches!(self.activity, Activity::Watch { .. }) {
            self.goal = partner.position;
            return;
        }
        let direction = Vec3::new(partner.heading.cos(), 0., -partner.heading.sin());
        self.goal = match &mut self.activity {
            Activity::Approach { .. } => {
                let away = self.current.position - partner.position;
                let gap = (0.78 * spacing).max(0.070);
                partner.position + away.normalize_or_zero() * gap
            }
            Activity::Display { heading, .. } if partner.sex == Sex::Dam => {
                // He holds his flank in her field of view and sculls sideways.
                // Leave room between their silhouettes even in a very small brood.
                let radial = self.current.position - partner.position;
                let side = radial.x.signum();
                let depth_side = if radial.z < 0. { -1. } else { 1. };
                let sweep = (self.stroke_offset + self.ticks as f32 * STEP * 2.1).sin();
                let bearing = if side < 0. { 0. } else { PI };
                *heading = bearing + side * depth_side * (0.42 + 0.18 * sweep);
                partner.position
                    + Vec3::new(
                        side * (spacing + 0.009 * sweep),
                        -0.013,
                        depth_side * (0.062 + 0.017 * sweep),
                    )
            }
            Activity::Display { heading, .. } => {
                *heading = partner.heading;
                partner.position - direction * 0.038 + Vec3::new(0., 0.016, 0.052)
            }
            Activity::Follow { .. } => {
                partner.position - direction * 0.073 + Vec3::new(0., 0.012, 0.017)
            }
            _ => partner.position,
        }
        .clamp(STEERING_MARGIN, VOLUME - STEERING_MARGIN);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close_approach(pair: &mut [BroodRoute; 2], tick: u32) {
        let [male, female] = pair;
        for (fish, x) in [(male, 0.34), (female, 0.52)] {
            fish.ticks = tick;
            fish.current.position = Vec3::new(x, 0.26, 0.16);
            fish.current.pitch = 0.;
            fish.current.yaw = PI;
            fish.previous = fish.current;
            fish.activity = Activity::Swim;
            fish.next_social = 0;
            fish.goal = Vec3::new(0.88, 0.24, 0.20);
        }
        pair[0].activity = Activity::Follow {
            target: 1,
            since: tick - 30,
            until: tick + 100,
        };
        interact([Sex::Sire, Sex::Dam].into_iter(), pair, 0.13);
    }

    #[test]
    fn an_uninterested_female_keeps_her_own_destination_during_the_display() {
        let mut pair = [303, 4].map(BroodRoute::cruising);
        close_approach(&mut pair, 60);
        assert!(matches!(pair[0].activity, Activity::Display { .. }));
        assert!(matches!(pair[1].activity, Activity::Swim));
        assert_eq!(pair[1].goal, Vec3::new(0.88, 0.24, 0.20));
    }

    #[test]
    fn an_interested_female_closes_some_distance_with_her_pectoral_fins() {
        let mut pair = [303, 2].map(BroodRoute::cruising);
        close_approach(&mut pair, 60);
        let [male, female] = &mut pair;
        let initial = female.current.position.distance(male.current.position);
        let fins = female.current.fin_phase;
        for _ in 0..75 {
            female.ticks += 1;
            female.step();
        }
        let gap = female.current.position.distance(male.current.position);
        assert!(
            gap < initial - 0.022 && gap > 0.065,
            "gap {initial} -> {gap}"
        );
        assert!(female.current.fin_phase > fins + 20.);
        assert!(female.current.effort < 0.35);
    }

    #[test]
    fn repeated_close_passes_drive_a_female_to_cover_and_release_the_suitor() {
        let mut pair = [303, 71].map(BroodRoute::cruising);
        for tick in [60, 750, 1420] {
            close_approach(&mut pair, tick);
        }
        let [male, female] = &mut pair;
        assert!(matches!(male.activity, Activity::Swim));
        // He continues through her last visible position while she peels off
        // into the bank. Her new position and hiding place do not steer him.
        assert!(male.goal.distance(female.current.position) < 0.02);
        assert!(female.goal.z > 0.30, "shelter depth {}", female.goal.z);
        assert!((female.goal.x - female.current.position.x).abs() > 0.16);
        let entrance = female.goal;
        let mut closest = f32::INFINITY;
        for _ in 0..16 * 60 {
            female.ticks += 1;
            female.step();
            closest = closest.min(female.current.position.distance(entrance));
        }
        assert!(closest < 0.022, "closest approach to shelter {closest}");
        assert!(matches!(female.activity, Activity::Swim));
        assert!(female.next_social > female.ticks);
    }

    #[test]
    fn parents_encounter_each_other_and_use_the_real_bank_during_free_swimming() {
        let tank = Rect::from_min_size(Pos2::ZERO, vec2(990., 240.));
        let scale = 0.47 * tank.height();
        let spacing = 2.7 * scale / (tank.width() - 2.32 * scale);
        let refuges = Refuges::for_scene(Scenery::planted(tank), tank, scale);
        assert!(
            refuges.sites.iter().any(Option::is_some),
            "no reachable bank"
        );
        let mut visitors = 0;
        let mut passes = [0; 4];
        for (trial, ids) in [[1, 2], [7, 8], [13, 14], [25, 26]].into_iter().enumerate() {
            let mut pair = std::array::from_fn::<_, 2, _>(|i| stock::solo_route(i, ids[i], 0.));
            for tick in 1..=240 * 60 {
                if tick % 2 == 0 {
                    let before = pair[0].courtship.last_pass;
                    interact_in(
                        [Sex::Dam, Sex::Sire].into_iter(),
                        &mut pair,
                        spacing,
                        Some(refuges),
                        true,
                    );
                    passes[trial] += usize::from(before != pair[0].courtship.last_pass);
                }
                for route in &mut pair {
                    route.ticks = tick;
                    route.step();
                }
                if let Activity::Shelter {
                    rest_until: Some(_),
                    ..
                } = pair[0].activity
                {
                    visitors += 1;
                    break;
                }
            }
        }
        assert!(
            visitors >= 2,
            "only {visitors} pairs used the bank in four minutes, passes {passes:?}"
        );
    }

    #[test]
    fn juveniles_shoal_without_choosing_a_courtship_partner() {
        let mut pair = [4, 9].map(BroodRoute::cruising);
        for (i, route) in pair.iter_mut().enumerate() {
            route.current.position = Vec3::new(0.35 + i as f32 * 0.089, 0.26, 0.18);
            route.next_social = 0;
            route.notice_at = 0;
        }
        for tick in 1..100 {
            interact_in(
                [Sex::Sire, Sex::Dam].into_iter(),
                &mut pair,
                0.13,
                None,
                false,
            );
            assert!(
                pair.iter()
                    .all(|r| matches!(r.activity, Activity::Swim) && r.display_open == 0.)
            );
            for route in &mut pair {
                route.ticks = tick;
                route.step();
            }
        }
        assert!(pair[0].next_social == 0 && pair[1].next_social == 0);
    }

    #[test]
    fn a_quiet_interval_clears_pressure_and_a_busy_female_keeps_feeding() {
        let mut pair = [303, 71].map(BroodRoute::cruising);
        for tick in [60, 750, 80 * 60] {
            close_approach(&mut pair, tick);
        }
        assert!(matches!(pair[0].activity, Activity::Display { .. }));
        pair[1].seek_food();
        let crumb = pair[1].goal;
        interact([Sex::Sire, Sex::Dam].into_iter(), &mut pair, 0.13);
        assert!(matches!(pair[0].activity, Activity::Swim));
        assert!(matches!(pair[1].activity, Activity::FindFood));
        assert_eq!(pair[1].goal, crumb);
    }
}
