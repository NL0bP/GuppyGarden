use super::selected_models::{self, Selection, Specimen};
use crate::{
    aquarium::{Backdrop, full_water},
    fish_art::{Artemia, BroodRoute, BroodSkin, brood_routes, brood_swim_at_age},
};
use bevy_egui::egui::{self, Sense, Ui, vec2};
use guppy_garden::localization::pick;
use rand::{SeedableRng, rngs::SmallRng};

const FISH_COUNT: usize = 18;
const FADE_SECONDS: f32 = 0.42;

#[derive(Clone, Copy)]
enum Change {
    Idle,
    Out { started_at: f32 },
    In { started_at: f32 },
}

pub(super) struct SelectedAquarium {
    current: Selection,
    desired: Selection,
    school: Vec<Specimen>,
    routes: Vec<BroodRoute>,
    food: Vec<Artemia>,
    change: Change,
    stale: bool,
    has_shown_selection: bool,
    initialized: bool,
    seed: u64,
    elapsed: f32,
    last_frame: Option<f32>,
}

impl Default for SelectedAquarium {
    fn default() -> Self {
        let initial = selected_models::initial();
        Self {
            current: initial.clone(),
            desired: initial,
            school: Vec::new(),
            routes: Vec::new(),
            food: Vec::new(),
            change: Change::Idle,
            stale: true,
            has_shown_selection: false,
            initialized: false,
            seed: 1,
            elapsed: 0.,
            last_frame: None,
        }
    }
}

impl SelectedAquarium {
    pub(super) fn show(&mut self, ui: &mut Ui, selection: Option<Selection>, time: f32) {
        ui.add_space(6.);
        let width = ui.available_width();
        let height = (ui.clip_rect().height() - 12.).max(220.);
        let (rect, response) = ui.allocate_exact_size(
            vec2(width, height),
            Sense::click(),
        );
        let visible = ui.is_rect_visible(rect);
        let clock = self.advance_clock(time, visible);

        if let Some(selected) = selection {
            self.stale = false;
            self.has_shown_selection = true;
            if !self.initialized {
                self.current = selected.clone();
                self.desired = selected;
                self.rebuild(clock, false);
                self.initialized = true;
            } else {
                self.desired = selected;
                if matches!(self.change, Change::Idle) && self.desired != self.current {
                    self.begin_fade_out(clock);
                }
            }
        } else {
            self.stale = true;
            if !self.initialized {
                // The page can be constructed before the atlas catalogue is active.
                self.current = selected_models::initial();
                self.desired = self.current.clone();
                self.rebuild(clock, false);
                self.initialized = true;
            }
        }

        self.advance_change(clock);
        if visible {
            let painter = ui.painter_at(rect).with_clip_rect(rect);
            let (feeding, scenery) = full_water(&painter, rect, clock, Backdrop::FIRST);
            if let Some(point) = crate::tank_click(&response) {
                for food in &mut self.food {
                    food.scatter(rect, point);
                }
            }
            self.paint_school(&painter, rect, feeding, scenery, clock);
        }

        let mut caption = self.current.title.clone();
        if self.stale {
            caption.push_str(if self.has_shown_selection {
                pick(" · последний доступный образец", " · last available sample")
            } else {
                pick(" · начальный образец", " · initial specimen")
            });
        }
        ui.weak(caption);
        ui.add_space(7.);
    }

    fn advance_clock(&mut self, time: f32, visible: bool) -> f32 {
        if let Some(previous) = self.last_frame.replace(time) {
            if visible {
                self.elapsed += (time - previous).clamp(0., 0.1);
            }
        }
        self.elapsed
    }

    fn begin_fade_out(&mut self, time: f32) {
        for route in &mut self.routes {
            route.begin_fade_out(time, FADE_SECONDS);
        }
        self.change = Change::Out { started_at: time };
    }

    fn advance_change(&mut self, time: f32) {
        match self.change {
            Change::Idle => {}
            Change::Out { started_at } if time - started_at >= FADE_SECONDS => {
                self.current = self.desired.clone();
                self.rebuild(time, true);
                self.change = Change::In { started_at: time };
            }
            Change::Out { .. } => {}
            Change::In { started_at } if time - started_at >= FADE_SECONDS => {
                for route in &mut self.routes {
                    route.finish_arrival();
                }
                self.change = Change::Idle;
                if self.desired != self.current {
                    self.begin_fade_out(time);
                }
            }
            Change::In { .. } => {}
        }
    }

    fn rebuild(&mut self, time: f32, fade_in: bool) {
        let mut samples = self.current.specimens.clone();
        samples.sort_by_key(|fish| fish.age.week());
        if samples.is_empty() {
            samples = selected_models::initial().specimens;
        }
        let mut age_groups: Vec<Vec<Specimen>> = Vec::new();
        for sample in samples {
            if let Some(group) = age_groups.last_mut()
                && group[0].age == sample.age
            {
                group.push(sample);
            } else {
                age_groups.push(vec![sample]);
            }
        }
        self.school.clear();
        let per_group = FISH_COUNT / age_groups.len();
        let extra = FISH_COUNT % age_groups.len();
        for (index, group) in age_groups.iter().enumerate() {
            let count = per_group + usize::from(index < extra);
            for fish in 0..count {
                self.school.push(group[fish % group.len()].clone());
            }
        }
        let mut rng = SmallRng::seed_from_u64(self.seed);
        self.routes = brood_routes(self.school.len(), time, &mut rng);
        self.seed = self.seed.wrapping_add(1);
        if fade_in {
            for route in &mut self.routes {
                route.begin_fade_in(time, FADE_SECONDS);
            }
        }
        self.food = Vec::new();
        for _ in &age_groups {
            self.food.push(Artemia::default());
        }
    }

    fn paint_school(
        &mut self,
        painter: &egui::Painter,
        rect: egui::Rect,
        feeding: crate::aquarium::FeedingLevels,
        scenery: crate::aquarium::Scenery,
        time: f32,
    ) {
        let mut first = 0;
        let mut group = 0;
        while first < self.school.len() {
            let age = self.school[first].age;
            let mut end = first + 1;
            while end < self.school.len() && self.school[end].age == age {
                end += 1;
            }
            let specimens = self.school[first..end].iter();
            let brood = specimens.map(|fish| (fish.sex, fish.appearance));
            brood_swim_at_age(
                painter,
                rect,
                feeding,
                brood,
                &mut self.routes[first..end],
                &mut self.food[group],
                time,
                scenery,
                age,
                BroodSkin::Auto,
            );
            first = end;
            group += 1;
        }
    }
}
