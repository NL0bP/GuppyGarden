use crate::{egui, help, storage, tr};
use egui::Ui;
use guppy_garden::{
    ColorModel, Garden, Sex,
    breeding_room::{BreedingRoom, Study},
    localization::pick,
};

const STUDY_PAIR_PORTRAIT_HEIGHT: f32 = 180.;

mod orange_diet;
pub(super) mod stock;

#[derive(Clone, Copy, Eq, PartialEq, Hash)]
pub(super) enum Practice {
    Blond,
    OrangeDiet,
    Classic,
}

impl Practice {
    const ALL: [Self; 3] = [Self::Blond, Self::OrangeDiet, Self::Classic];

    fn title(self) -> &'static str {
        match self {
            Self::Blond => tr("Опыт blond"),
            Self::OrangeDiet => orange_diet::title(),
            Self::Classic => tr("Старый аквариум"),
        }
    }

    fn description(self) -> &'static str {
        match self {
            Self::Blond => tr(
                "Скрестите светлую самку с серыми самцами и определите по потомству, кто несёт аллель blond.",
            ),
            Self::OrangeDiet => orange_diet::description(),
            Self::Classic => tr(
                "Откройте сохранение первого аквариума с исходными правилами окраски и формы хвоста.",
            ),
        }
    }

    pub(super) fn help_topic(self) -> help::Topic {
        match self {
            Self::Blond => help::Topic::Blond,
            Self::OrangeDiet => help::Topic::Start,
            Self::Classic => help::Topic::Saving,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Entry {
    Practice(Practice),
    Study(Study),
}

impl Entry {
    fn description(self) -> (&'static str, &'static str) {
        match self {
            Self::Practice(practice) => (practice.title(), practice.description()),
            Self::Study(study) => (tr(study.label()), tr(study.task())),
        }
    }
}

pub(super) enum Action {
    Selection(Option<Practice>),
    Study(Study),
    Journal { family: usize, brood: usize },
    ImportBlond,
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum Location {
    Study(Study),
    Blond(stock::Location),
    OrangeDiet,
    Classic(stock::Location),
}

pub(super) struct Sessions {
    pub(super) blond: stock::Session,
    classic: Option<stock::Session>,
    classic_slot: Option<storage::Slot>,
    writable: bool,
    notice: String,
    diet: orange_diet::Trial,
    selected: Entry,
    search: String,
    panels: crate::panels::Panels,
}

impl Sessions {
    pub(super) fn load(
        blond: Option<storage::Slot>,
        classic_slot: Option<storage::Slot>,
        writable: bool,
    ) -> Self {
        let blond = match blond {
            Some(slot) => stock::Session::open_blond(slot, writable),
            None => stock::Session::new(Garden::new(), None),
        };
        Self {
            blond,
            classic: None,
            classic_slot,
            writable,
            notice: String::new(),
            diet: Default::default(),
            selected: Entry::Practice(Practice::Blond),
            search: String::new(),
            panels: Default::default(),
        }
    }

    pub(super) fn has_classic(&self) -> bool {
        self.classic_slot.is_some()
    }

    fn open(&mut self, practice: Practice) -> bool {
        self.notice.clear();
        match practice {
            Practice::Classic if self.classic.is_none() => {
                let Some(slot) = &self.classic_slot else {
                    return false;
                };
                match storage::load(slot, ColorModel::Classic) {
                    Ok(garden) => {
                        let file = self
                            .classic_slot
                            .as_ref()
                            .filter(|_| self.writable)
                            .cloned();
                        self.classic = Some(stock::Session::new(garden, file));
                    }
                    Err(e) => {
                        self.notice = guppy_garden::localized_format!(
                            "Ошибка чтения {}: {e}",
                            "Could not read {}: {e}",
                            storage::label(slot)
                        );
                        return false;
                    }
                }
            }
            _ => {}
        }
        true
    }

    pub(super) fn preferred_practice(&self) -> Option<Practice> {
        match self.selected {
            Entry::Practice(practice) => Some(practice),
            Entry::Study(_) => None,
        }
    }

    pub(super) fn location(&self, practice: Option<Practice>) -> Location {
        match practice.map(Entry::Practice).unwrap_or(self.selected) {
            Entry::Study(study) => Location::Study(study),
            Entry::Practice(Practice::Blond) => Location::Blond(self.blond.location),
            Entry::Practice(Practice::OrangeDiet) => Location::OrangeDiet,
            Entry::Practice(Practice::Classic) => Location::Classic(
                self.classic
                    .as_ref()
                    .expect("opened classic aquarium")
                    .location,
            ),
        }
    }

    pub(super) fn restore(&mut self, location: Location) -> Option<Practice> {
        self.selected = match location {
            Location::Study(study) => Entry::Study(study),
            Location::Blond(location) => {
                self.blond.location = location;
                Entry::Practice(Practice::Blond)
            }
            Location::OrangeDiet => Entry::Practice(Practice::OrangeDiet),
            Location::Classic(location) => {
                self.classic
                    .as_mut()
                    .expect("visited classic aquarium")
                    .location = location;
                Entry::Practice(Practice::Classic)
            }
        };
        self.preferred_practice()
    }

    pub(super) fn show(
        &mut self,
        ui: &mut Ui,
        practice: Option<Practice>,
        book: &BreedingRoom,
        time: f32,
    ) -> Option<Action> {
        if let Some(practice) = practice {
            self.selected = Entry::Practice(practice);
        }
        let previous_entry = self.selected;
        let mut panels = std::mem::take(&mut self.panels);
        let action = ui
            .push_id("experiment-panels", |ui| {
                panels.show(
                    ui,
                    [
                        pick("Опыты", "Experiments"),
                        pick("Материалы опыта", "Experiment resources"),
                    ],
                    self,
                    Self::choose,
                    |ui, details, session| session.content(ui, details, book, time),
                )
            })
            .inner;
        self.panels = panels;
        action.or_else(|| {
            (self.selected != previous_entry).then(|| Action::Selection(self.preferred_practice()))
        })
    }

    fn choose(ui: &mut Ui, session: &mut Self) -> bool {
        ui.add(
            egui::TextEdit::singleline(&mut session.search)
                .desired_width(ui.available_width())
                .hint_text(pick("Найти опыт", "Find an experiment")),
        );
        let query = session.search.trim().to_lowercase();
        let entries = Practice::ALL
            .into_iter()
            .filter(|&practice| practice != Practice::Classic || session.has_classic())
            .map(Entry::Practice)
            .chain(Study::ALL.iter().copied().map(Entry::Study));
        let mut matches = false;
        let mut selection = None;
        for entry in entries.filter(|entry| entry.description().0.to_lowercase().contains(&query)) {
            matches = true;
            let button = egui::Button::selectable(session.selected == entry, entry.description().0)
                .wrap()
                .min_size(egui::vec2(ui.available_width(), 31.));
            if ui.add(button).clicked() && session.selected != entry {
                selection = Some(entry);
            }
        }
        if !matches {
            ui.weak(pick("Совпадений нет", "No matches"));
        }
        let Some(entry) = selection else {
            return false;
        };
        if let Entry::Practice(practice) = entry
            && !session.open(practice)
        {
            return false;
        }
        session.notice.clear();
        session.selected = entry;
        true
    }

    fn content(
        &mut self,
        ui: &mut Ui,
        details: &mut Ui,
        book: &BreedingRoom,
        time: f32,
    ) -> Option<Action> {
        let (title, description) = self.selected.description();
        ui.label(crate::appearance::title(title, 25.));
        ui.weak(description);
        if !self.notice.is_empty() {
            ui.colored_label(ui.visuals().error_fg_color, &self.notice);
        }
        help::Tip::Trials.show(details);
        match self.selected {
            Entry::Study(study) => Self::show_study(ui, details, book, study, time),
            Entry::Practice(Practice::Blond) => {
                help::Tip::Parents.show(details);
                self.blond.show(ui, time).then_some(Action::ImportBlond)
            }
            Entry::Practice(Practice::OrangeDiet) => {
                self.diet.show(ui, time);
                None
            }
            Entry::Practice(Practice::Classic) => {
                if let Some(classic) = &mut self.classic {
                    classic.show(ui, time);
                }
                None
            }
        }
    }

    fn show_study(
        ui: &mut Ui,
        details: &mut Ui,
        book: &BreedingRoom,
        study: Study,
        time: f32,
    ) -> Option<Action> {
        let saved = if book.family().study == study {
            Some(book.active)
        } else {
            book.families
                .iter()
                .position(|family| family.study == study)
        };
        if let Some(index) = saved {
            let family = &book.families[index];
            ui.heading(pick("Текущая пара", "Current pair"));
            let names = family.pair.map(|id| book.name(id));
            if let [Some(dam), Some(sire)] = family.pair.map(|id| book.fish(id)) {
                crate::fish_art::pair_cards(
                    ui,
                    [(&names[0], dam.look()), (&names[1], sire.look())],
                    STUDY_PAIR_PORTRAIT_HEIGHT,
                    time,
                );
            }
        } else if let Some([dam, sire]) = study.starting_pair() {
            ui.heading(pick("Исходная пара", "Starting pair"));
            crate::fish_art::pair_cards(
                ui,
                [
                    (dam.label(), dam.appearance(Sex::Dam)),
                    (sire.label(), sire.appearance(Sex::Sire)),
                ],
                STUDY_PAIR_PORTRAIT_HEIGHT,
                time,
            );
        }
        let action = if saved.is_some() {
            pick("Продолжить опыт", "Continue experiment")
        } else {
            pick("Начать опыт", "Start experiment")
        };
        if ui.add(crate::appearance::primary(ui, action)).clicked() {
            return Some(Action::Study(study));
        }
        details.heading(pick("Источник", "Source"));
        details.label(tr(study.evidence()));
        if let Some(family) = saved {
            details.separator();
            details.strong(pick("Последние выводки", "Recent broods"));
            let mut broods = book.family_broods(family).rev().take(3).peekable();
            if broods.peek().is_none() {
                details.weak(pick("Выводков пока нет", "No broods yet"));
            }
            for (brood, record) in broods {
                let title = guppy_garden::localized_format!(
                    "Выводок №{} · {} мальков",
                    "Brood #{} · {} fry",
                    brood + 1,
                    record.count
                );
                if details.link(title).clicked() {
                    return Some(Action::Journal { family, brood });
                }
            }
        }
        None
    }

    #[cfg(test)]
    pub(super) fn classic(&self) -> &stock::Session {
        self.classic.as_ref().expect("opened classic aquarium")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Context, RawInput, Rect, Shape, TextureId, pos2, vec2};

    #[test]
    fn gulfstream_pair_models_are_large_in_the_experiment_cards() {
        let screen = Rect::from_min_size(pos2(0., 0.), vec2(1900., 900.));
        let ctx = Context::default();
        ctx.set_fonts(crate::game_fonts());
        let book = BreedingRoom::default();
        let output = ctx.run(
            RawInput {
                screen_rect: Some(screen),
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let details_rect = Rect::from_min_size(pos2(0., 0.), vec2(300., 500.));
                    let mut details =
                        ui.new_child(egui::UiBuilder::new().max_rect(details_rect));
                    Sessions::show_study(ui, &mut details, &book, Study::Gulfstream, 0.);
                });
            },
        );

        let mut female = Rect::NOTHING;
        let mut male = Rect::NOTHING;
        for shape in &output.shapes {
            let Shape::Mesh(mesh) = &shape.shape else {
                continue;
            };
            if mesh.texture_id == TextureId::default() || mesh.vertices.len() <= 100 {
                continue;
            }
            let bounds = mesh.calc_bounds();
            if bounds.center().x < screen.center().x {
                female = female.union(bounds);
            } else {
                male = male.union(bounds);
            }
        }

        assert!(female.width() > 280., "female model width: {}", female.width());
        assert!(male.width() > 150., "male model width: {}", male.width());
    }
}
