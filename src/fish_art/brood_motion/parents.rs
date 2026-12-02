use super::*;
use guppy_garden::breeding_room::FishId;

#[derive(Default)]
pub struct ParentAquarium {
    ids: Vec<FishId>,
    routes: Vec<BroodRoute>,
    pub artemia: Artemia,
    elapsed: f32,
    last_frame: f32,
}

impl ParentAquarium {
    pub fn swim(
        &mut self,
        painter: &Painter,
        water: Rect,
        ids: &[FishId],
        parents: impl ExactSizeIterator<Item = (Sex, Appearance)>,
        time: f32,
    ) {
        if self.ids != ids {
            self.ids = ids.to_vec();
            self.elapsed = 0.;
            self.artemia = Artemia::default();
            self.routes = ids
                .iter()
                .enumerate()
                .map(|(lane, &id)| {
                    if ids.len() == 1 {
                        return stock::solo_route(lane, u64::from(id), 0.);
                    }
                    // Separate the two rows of the four-fish atlas display.
                    let display = ids.len() == 4;
                    let start = if display {
                        Vec3::new(
                            [0.24, 0.70, 0.27, 0.73][lane],
                            if lane < 2 { 0.10 } else { 0.44 },
                            0.10 + 0.035 * lane as f32,
                        )
                    } else {
                        match lane {
                            0 => Vec3::new(0.37, 0.23, 0.13),
                            1 => Vec3::new(0.76, 0.26, 0.16),
                            _ => Vec3::new(0.18, 0.38, 0.26),
                        }
                    };
                    let mut route = BroodRoute::new(u64::from(id), 0., start.z / VOLUME.z);
                    route.current.position = start;
                    route.current.pitch = 0.;
                    route.current.yaw = if display || lane == 2 { 0. } else { PI };
                    route.glide_direction = Vec3::new(route.current.yaw.cos(), 0., 0.);
                    route.previous = route.current;
                    let turn_at = if display {
                        (start.x + 0.20).min(0.93)
                    } else if lane == 0 {
                        0.10
                    } else {
                        1. - start.x
                    };
                    route.cruise_to(Vec3::new(turn_at, start.y, start.z));
                    route.next_food = u32::MAX;
                    route.next_social = if lane == 0 { 0 } else { 32 + 35 * lane as u32 };
                    route
                })
                .collect();
        } else {
            // The parents rest while another screen is open.
            self.elapsed += (time - self.last_frame).clamp(0., 0.25);
        }
        self.last_frame = time;
        swim_school(
            painter,
            water,
            water,
            None,
            Some(Scenery::planted(water)),
            BroodAge::ADULT,
            parents.map(|(sex, look)| Resident::Line(sex, look)),
            &mut self.routes,
            &mut self.artemia,
            self.elapsed,
            BroodSkin::Auto,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy_egui::egui::{self, Context, RawInput};
    use guppy_garden::lineage::{Genome, Strain};

    #[test]
    fn group_mating_gives_the_third_fish_its_own_route_throughout_a_swim_cycle() {
        for (width, height) in [(320., 160.), (1120., 270.)] {
            let tank = Rect::from_min_size(Pos2::ZERO, vec2(width, height));
            let scale = (width * 0.17).min(height * 0.64);
            let ctx = Context::default();
            let mut aquarium = ParentAquarium::default();
            let parents = [Sex::Dam, Sex::Sire, Sex::Sire]
                .map(|s| (s, Genome::founder(Strain::YellowPearl, s).appearance(s)));
            let mut apart = [0; 2];
            for step in 0..80 {
                let t = step as f32 / 4.;
                let _ = ctx.run(Default::default(), |ctx| {
                    aquarium.swim(
                        &ctx.layer_painter(egui::LayerId::background()),
                        tank,
                        &[1, 2, 3],
                        parents.into_iter(),
                        t,
                    );
                });
                let [first, second, third] =
                    [0, 1, 2].map(|i| project(tank, scale, aquarium.routes[i].current.position));
                for (i, other) in [first, second].into_iter().enumerate() {
                    assert!(
                        third.distance(other) > 2.,
                        "fish {i} and the second sire coincide at {t}s"
                    );
                    apart[i] += usize::from((third.x - other.x).abs() > width * 0.1);
                }
            }
            assert!(
                apart.into_iter().all(|samples| samples > 30),
                "only {apart:?} samples well apart"
            );
        }
    }

    #[test]
    fn selected_parents_court_in_the_breeding_tank_and_replacing_the_sire_resets_the_pair() {
        let rect = Rect::from_min_size(Pos2::ZERO, vec2(990., 240.));
        let ctx = Context::default();
        let brood = [Sex::Dam, Sex::Sire].map(|sex| {
            (
                sex,
                Genome::founder(Strain::YellowPearl, sex).appearance(sex),
            )
        });
        let mut aquarium = ParentAquarium::default();
        let mut watched = 0;
        for frame in 0..600 {
            let _ = ctx.run(
                RawInput {
                    screen_rect: Some(rect),
                    ..Default::default()
                },
                |ctx| {
                    aquarium.swim(
                        &ctx.layer_painter(egui::LayerId::background()),
                        rect,
                        &[1, 2],
                        brood.into_iter(),
                        frame as f32 / 30.,
                    );
                },
            );
            if matches!(
                aquarium.routes[0].activity,
                Activity::Watch { target: 1, .. }
            ) && aquarium.routes[1].display_open > 0.85
            {
                let separation = (aquarium.routes[0].current.position.x
                    - aquarium.routes[1].current.position.x)
                    .abs();
                assert!(
                    separation > 0.26,
                    "displaying parents overlapped in the close view"
                );
                watched += 1;
                if watched >= 30 {
                    break;
                }
            }
        }
        assert!(watched >= 30);
        let _ = ctx.run(
            RawInput {
                screen_rect: Some(rect),
                ..Default::default()
            },
            |ctx| {
                aquarium.swim(
                    &ctx.layer_painter(egui::LayerId::background()),
                    rect,
                    &[1, 44],
                    brood.into_iter(),
                    3600.,
                );
            },
        );
        assert_eq!(aquarium.ids, [1, 44]);
        assert!(
            aquarium
                .routes
                .iter()
                .all(|route| matches!(route.activity, Activity::Swim) && route.ticks == 0)
        );
    }
}
