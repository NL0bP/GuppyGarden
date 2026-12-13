use super::*;
use guppy_garden::localization::{pick, text as tr};
use storage::ScreensaverSettings;

#[cfg(all(test, not(target_arch = "wasm32")))]
mod backdrop_tests;

pub(super) struct BroodAquarium {
    opened_index: usize,
    index: usize,
    backdrop: aquarium::BackdropTransition,
    fish: Vec<FishId>,
    routes: Vec<fish_art::BroodRoute>,
    fish_transition: Option<FishTransition>,
    queued_litter: Option<usize>,
    artemia: fish_art::Artemia,
    settings_open: bool,
    playback: Option<Playback>,
    panel: aquarium::ToolbarSlide,
}

#[derive(Clone, Copy)]
enum FishTransition {
    FadingOut { started_at: f32, target: usize },
    FadingIn { started_at: f32 },
}

struct Playback {
    settings: ScreensaverSettings,
    next_background: f32,
    next_brood: f32,
}

impl Playback {
    fn new(settings: ScreensaverSettings, time: f32) -> Self {
        Self {
            settings,
            next_background: time + settings.background_seconds as f32,
            next_brood: time + settings.brood_seconds as f32,
        }
    }
}

impl BroodAquarium {
    fn start(&mut self, book: &BreedingRoom, settings: ScreensaverSettings, time: f32) {
        if self.playback.is_none() {
            self.backdrop.request(aquarium::Backdrop::FIRST);
            if let Some(first) = book.broods.iter().position(|brood| brood.remaining_count() != 0) {
                self.request_litter(book, first, time);
            }
        }
        self.settings_open = false;
        self.playback = Some(Playback::new(settings, time));
    }

    fn advance(&mut self, book: &BreedingRoom, time: f32) {
        self.advance_fish_transition(book, time);
        let next_brood = self.playback.as_ref().filter(|playback| time >= playback.next_brood)
            .map(|playback| playback.settings.brood_seconds as f32);
        if let Some(seconds) = next_brood {
            if let Some(playback) = &mut self.playback {
                playback.next_brood = time + seconds;
            }
            let count = book.broods.len();
            if let Some(index) = (1..count).map(|offset| (self.index + offset) % count)
                .find(|&index| book.broods[index].remaining_count() != 0)
            {
                self.request_litter(book, index, time);
            }
        }
    }

    fn advance_background(&mut self, time: f32, prepare: impl FnOnce(aquarium::Backdrop) -> bool) {
        let automatic_at = self.playback.as_ref().map(|playback| playback.next_background);
        if self.backdrop.advance(time, automatic_at, prepare)
            && let Some(playback) = &mut self.playback
        {
            playback.next_background = time + playback.settings.background_seconds as f32;
        }
    }

    fn set_litter(&mut self, book: &BreedingRoom, index: usize, time: f32) {
        self.index = index;
        self.artemia = Default::default();
        self.fish.clear();
        self.fish.extend(book.broods[index].remaining_ids());
        self.routes = fish_art::brood_routes(
            self.fish.len(),
            time,
            &mut rand::rng(),
        );
    }

    fn requested_litter(&self) -> usize {
        match self.fish_transition {
            Some(FishTransition::FadingOut { target, .. }) => target,
            Some(FishTransition::FadingIn { .. }) => self.queued_litter.unwrap_or(self.index),
            None => self.index,
        }
    }

    fn request_litter(&mut self, book: &BreedingRoom, target: usize, time: f32) {
        match self.fish_transition {
            Some(FishTransition::FadingOut { started_at, .. }) => {
                self.fish_transition = Some(FishTransition::FadingOut { started_at, target });
                return;
            }
            Some(FishTransition::FadingIn { .. }) => {
                self.queued_litter = (target != self.index).then_some(target);
                return;
            }
            None => {}
        }
        if target == self.index {
            return;
        }
        if self.routes.is_empty() {
            self.set_litter(book, target, time);
            self.begin_arrival(time);
            return;
        }
        for route in &mut self.routes {
            route.begin_fade_out(time, fish_art::AQUARIUM_GROUP_TRANSITION_SECONDS);
        }
        self.fish_transition = Some(FishTransition::FadingOut { started_at: time, target });
    }

    fn begin_arrival(&mut self, time: f32) {
        if self.routes.is_empty() {
            self.fish_transition = None;
            return;
        }
        for route in &mut self.routes {
            route.begin_fade_in(time, fish_art::AQUARIUM_GROUP_TRANSITION_SECONDS);
        }
        self.fish_transition = Some(FishTransition::FadingIn { started_at: time });
    }

    fn advance_fish_transition(&mut self, book: &BreedingRoom, time: f32) {
        let Some(transition) = self.fish_transition else {
            return;
        };
        let duration = fish_art::AQUARIUM_GROUP_TRANSITION_SECONDS;
        match transition {
            FishTransition::FadingOut { started_at, target } if time >= started_at + duration => {
                self.set_litter(book, target, time);
                self.queued_litter = None;
                self.begin_arrival(time);
            }
            FishTransition::FadingIn { started_at } if time >= started_at + duration => {
                for route in &mut self.routes {
                    route.finish_arrival();
                }
                self.fish_transition = None;
                if let Some(target) = self.queued_litter.take() {
                    self.request_litter(book, target, time);
                }
            }
            _ => {}
        }
    }

    fn toolbar(
        &mut self,
        ui: &mut Ui,
        book: &BreedingRoom,
        age: fish_art::BroodAge,
        settings: &mut ScreensaverSettings,
        time: f32,
        history: &mut crate::navigation::History,
    ) -> (bool, bool) {
        let brood = &book.broods[self.index];
        let close = history.header(ui, |ui| {
            let close = ui.button(tr("Вернуться к выводку")).clicked();
            ui.strong(guppy_garden::localized_format!(
                "Выводок №{} · {} рыб",
                "Brood #{} · {} fish",
                self.index + 1,
                self.fish.len()
            ));
            small(ui, &growth::age_caption(age));
            if self.playback.is_some() {
                small(
                    ui,
                    &guppy_garden::localized_format!(
                        "Фон {} из {}",
                        "Background {} of {}",
                        self.backdrop.current().number(),
                        aquarium::Backdrop::COUNT
                    ),
                );
                small(ui, book.families[brood.family].display_name());
                if ui.button(tr("Остановить заставку")).clicked() {
                    self.playback = None;
                    self.settings_open = false;
                    self.backdrop.cancel();
                }
            }
            if ui.button(tr("Заставка")).clicked() {
                self.settings_open = !self.settings_open;
            }
            small(ui, tr("Щелчок по воде — артемия"));
            close
        });
        if self.backdrop.picker(ui) && let Some(playback) = &mut self.playback {
            playback.next_background = time + playback.settings.background_seconds as f32;
        }
        if book.broods.len() > 1 {
            let mut index = self.requested_litter();
            let previous = index;
            crate::navigation::picker(ui, "aquarium-brood", &mut index, book.broods.len(), |i| {
                guppy_garden::localized_format!("Выводок №{}", "Brood #{}", i + 1)
            });
            if index != previous {
                self.request_litter(book, index, time);
                if let Some(playback) = &mut self.playback {
                    playback.next_brood = time + playback.settings.brood_seconds as f32;
                }
            }
        }
        let mut save = false;
        if self.settings_open {
            crate::appearance::control_row(ui, |ui| {
                ui.label(tr("Менять фон каждые"));
                ui.add(
                    egui::DragValue::new(&mut settings.background_seconds)
                        .range(ScreensaverSettings::SECONDS)
                        .suffix(pick(" с", " s")),
                );
                ui.label(tr("Менять выводок каждые"));
                ui.add(
                    egui::DragValue::new(&mut settings.brood_seconds)
                        .range(ScreensaverSettings::SECONDS)
                        .suffix(pick(" с", " s")),
                );
                #[cfg(target_arch = "wasm32")]
                ui.checkbox(&mut settings.compressor_sound, pick("Звук воды", "Water sound"));
                let action = if self.playback.is_some() {
                    tr("Применить настройки")
                } else {
                    tr("Запустить заставку")
                };
                if ui.button(action).clicked() {
                    *settings = settings.normalized();
                    self.start(book, *settings, time);
                    save = true;
                }
            });
        }
        (close, save)
    }
}

impl LineSession {
    #[cfg(test)]
    pub(crate) fn brood_aquarium_open(&self) -> bool {
        self.fullscreen_aquarium_open()
    }

    pub(crate) fn fullscreen_aquarium_open(&self) -> bool {
        self.brood_aquarium.is_some() || self.guide.moscow_aquarium_open()
    }

    pub(crate) fn close_brood_aquarium(&mut self) {
        self.close_fullscreen_aquarium();
    }

    pub(crate) fn close_fullscreen_aquarium(&mut self) {
        self.brood_aquarium = None;
        self.guide.close_moscow_aquarium();
    }

    pub(super) fn opened_aquarium_brood(&self) -> Option<usize> {
        self.brood_aquarium.as_ref().map(|view| view.opened_index)
    }

    #[cfg(target_arch = "wasm32")]
    pub(crate) fn compressor_playing(&self) -> bool {
        self.brood_aquarium
            .as_ref()
            .and_then(|view| view.playback.as_ref())
            .is_some_and(|playback| playback.settings.compressor_sound)
            || self.guide.moscow_compressor_playing()
    }

    pub(super) fn brood_aquarium_button(&mut self, ui: &mut Ui, index: usize, time: f32) {
        if ui.add_enabled(
            self.book.broods[index].remaining_count() != 0,
            egui::Button::new(tr("Аквариум на весь экран")),
        ).clicked() {
            self.open_brood_aquarium(index, time);
        }
    }

    pub(super) fn open_brood_aquarium(&mut self, index: usize, time: f32) {
        let Some(brood) = self.book.broods.get(index).filter(|brood| brood.remaining_count() != 0) else {
            return;
        };
        self.guide.close_moscow_aquarium();
        let fish: Vec<_> = brood.remaining_ids().collect();
        let mut rng = rand::rng();
        let backdrop = aquarium::Backdrop::choose(self.previous_backdrop, &mut rng);
        let routes = fish_art::brood_routes(fish.len(), time, &mut rng);
        self.previous_backdrop = Some(backdrop);
        self.brood_aquarium = Some(BroodAquarium {
            opened_index: index,
            index,
            backdrop: aquarium::BackdropTransition::new(backdrop),
            fish,
            routes,
            fish_transition: None,
            queued_litter: None,
            artemia: Default::default(),
            settings_open: false,
            playback: None,
            panel: aquarium::ToolbarSlide::new(time),
        });
    }

    pub(crate) fn show_brood_aquarium(
        &mut self,
        ui: &mut Ui,
        t: f32,
        history: &mut crate::navigation::History,
    ) {
        if self.guide.moscow_aquarium_open() {
            let (close, save) = self.catalogue.enter(|| self.guide
                .show_moscow_aquarium(ui, &self.book, &mut self.screensaver, t, history));
            if close {
                self.guide.close_moscow_aquarium();
            }
            if save {
                self.store();
            }
            return;
        }
        if ui.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            self.close_brood_aquarium();
            return;
        }
        let Some(view) = &mut self.brood_aquarium else {
            return;
        };
        view.advance(&self.book, t);
        let index = view.index;
        let age = self.growth_views.age(index);
        let (available, response) =
            ui.allocate_exact_size(ui.available_size(), egui::Sense::click());
        if !available.is_positive() {
            return;
        }
        let painter = ui.painter_at(available);
        view.advance_background(t, |backdrop| aquarium::prepare_background(&painter, available, backdrop));
        let backdrop = view.backdrop.visible();
        self.previous_backdrop = Some(backdrop);
        let (feeding_levels, scenery) = aquarium::full_water(&painter, available, t, backdrop);
        let dim = view.backdrop.dim(t);
        if dim > 0. {
            painter.rect_filled(
                available,
                0.,
                bevy_egui::egui::Color32::from_black_alpha((dim * 255.).round() as u8),
            );
        }
        let fish = view.fish.iter().map(|&id| {
            let fish = self.book.fish(id).unwrap();
            (fish.sex, fish.look())
        });
        fish_art::brood_swim_at_age(
            &painter,
            available,
            feeding_levels,
            fish,
            &mut view.routes,
            &mut view.artemia,
            t,
            scenery,
            age,
            fish_art::BroodSkin::Auto,
        );
        let pointer = ui.input(|input| {
            input.pointer.hover_pos().or_else(|| {
                if input.pointer.any_pressed() {
                    input.pointer.interact_pos()
                } else {
                    None
                }
            })
        });
        let click = crate::tank_click(&response);
        let editing = view.settings_open || egui::Popup::is_any_open(ui.ctx());
        let Some(offset) = view.panel.offset(available, pointer, editing, t) else {
            if let Some(point) = click {
                view.artemia.scatter(available, point);
            }
            return;
        };
        let ((close, save), panel_rect) = ui
            .scope_builder(
                egui::UiBuilder::new().max_rect(available.shrink(10.).translate(vec2(0., offset))),
                |ui| {
                    let panel = egui::Frame::new()
                        .fill(BG.gamma_multiply(0.88))
                        .corner_radius(6)
                        .inner_margin(egui::Margin::symmetric(8, 6))
                        .show(ui, |ui| {
                            view.toolbar(ui, &self.book, age, &mut self.screensaver, t, history)
                        });
                    (panel.inner, panel.response.rect)
                },
            )
            .inner;
        view.panel.height = panel_rect.height();
        if let Some(point) = click
            && !panel_rect.contains(point)
        {
            view.artemia.scatter(available, point);
        }
        if close {
            self.close_brood_aquarium();
        }
        if save {
            self.store();
        }
    }

    pub(crate) fn show_fullscreen_aquarium(
        &mut self,
        ui: &mut Ui,
        t: f32,
        history: &mut crate::navigation::History,
    ) {
        self.show_brood_aquarium(ui, t, history);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::{SeedableRng, rngs::StdRng};

    #[test]
    fn toolbar_slides_offscreen_and_only_wakes_at_the_top_or_when_editing() {
        let mut panel = aquarium::ToolbarSlide::new(0.);
        let viewport = egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(1080., 820.));
        for item in 0..=210 {
            panel.offset(
                viewport,
                Some(egui::pos2(400., 400.)),
                false,
                item as f32 / 60.,
            );
        }
        assert!(
            panel
                .offset(viewport, Some(egui::pos2(400., 42.)), false, 3.52)
                .is_none()
        );
        let entering = panel
            .offset(viewport, Some(egui::pos2(400., 1.)), false, 3.55)
            .unwrap();
        assert!(entering < -10.);
        for item in 0..30 {
            panel.offset(viewport, None, true, 3.56 + item as f32 / 60.);
        }
        assert_eq!(panel.offset(viewport, None, true, 4.1), Some(0.));
    }

    #[test]
    fn aquarium_uses_remaining_fry_and_skips_empty_broods_in_autoplay() {
        let mut session = LineSession::load(None, false);
        let mut rng = StdRng::seed_from_u64(108);
        let first = session.book.cross_with_count(1, &mut rng).unwrap();
        let second = session.book.cross_with_count(3, &mut rng).unwrap();
        for index in [first, second] {
            let id = session.book.broods[index].first;
            session.book.set_marked(id, true);
            assert_eq!(session.book.cull_marked_fry(index), 1);
        }

        session.open_brood_aquarium(first, 0.);
        assert!(session.brood_aquarium.is_none());
        session.open_brood_aquarium(second, 0.);
        let aquarium = session.brood_aquarium.as_mut().unwrap();
        assert_eq!(aquarium.fish, session.book.broods[second].remaining_ids().collect::<Vec<_>>());
        assert_eq!(aquarium.routes.len(), 2);
        aquarium.start(&session.book, ScreensaverSettings::default(), 0.);
        aquarium.advance(&session.book, 61.);
        assert_eq!(aquarium.index, second);
    }

    #[test]
    fn autoplay_cycles_all_backdrops_and_broods_on_separate_intervals() {
        let mut book = BreedingRoom::default();
        let mut rng = StdRng::seed_from_u64(108);
        book.cross_with_count(6, &mut rng).unwrap();
        book.branch("Вторая семья").unwrap();
        book.cross_with_count(12, &mut rng).unwrap();
        book.cross_with_count(24, &mut rng).unwrap();
        let initial_family = book.active;
        let mut aquarium = BroodAquarium {
            opened_index: 2,
            index: 2,
            backdrop: aquarium::BackdropTransition::new(aquarium::Backdrop::choose(None, &mut rng)),
            fish: book.broods[2].remaining_ids().collect(),
            routes: fish_art::brood_routes(24, 100., &mut rng),
            fish_transition: None,
            queued_litter: None,
            artemia: Default::default(),
            settings_open: true,
            playback: None,
            panel: aquarium::ToolbarSlide::new(100.),
        };
        aquarium.start(
            &book,
            ScreensaverSettings {
                background_seconds: 2,
                brood_seconds: 7,
                ..Default::default()
            },
            100.,
        );
        for seconds in 0..=3 * 7 * aquarium::Backdrop::COUNT {
            let time = 100. + seconds as f32;
            aquarium.advance(&book, time);
            aquarium.advance_background(time, |_| true);
            assert_eq!(
                aquarium.backdrop.current().number(),
                seconds / 2 % aquarium::Backdrop::COUNT + 1
            );
            let target = seconds / 7 % 3;
            assert_eq!(aquarium.requested_litter(), target);
            assert_eq!(aquarium.routes.len(), aquarium.fish.len());
            if !matches!(aquarium.fish_transition, Some(FishTransition::FadingOut { .. })) {
                assert_eq!(aquarium.routes.len(), usize::from(book.broods[target].count));
            }
        }
        assert_eq!(book.active, initial_family);
    }
}
