use crate::{egui, help, small, storage, tr};
use egui::{Color32, RichText, Ui};
use guppy_garden::{ColorModel, Garden, breeding_room::Study};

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

#[derive(Clone, Copy)]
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
    Catalogue,
    Practice(Practice),
    Study(Study),
    ImportBlond,
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum Location {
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
        }
    }

    pub(super) fn has_classic(&self) -> bool {
        self.classic_slot.is_some()
    }

    fn open(&mut self, practice: Practice) -> bool {
        self.notice.clear();
        match practice {
            Practice::OrangeDiet => self.diet = Default::default(),
            Practice::Classic if self.classic.is_none() => {
                let Some(slot) = &self.classic_slot else {
                    return false;
                };
                match storage::load(slot, ColorModel::Classic) {
                    Ok(garden) => {
                        let file = self.classic_slot.as_ref().filter(|_| self.writable).cloned();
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

    pub(super) fn location(&self, practice: Practice) -> Location {
        match practice {
            Practice::Blond => Location::Blond(self.blond.location),
            Practice::OrangeDiet => Location::OrangeDiet,
            Practice::Classic => Location::Classic(
                self.classic
                    .as_ref()
                    .expect("opened classic aquarium")
                    .location,
            ),
        }
    }

    pub(super) fn restore(&mut self, location: Location) -> Practice {
        match location {
            Location::Blond(location) => {
                self.blond.location = location;
                Practice::Blond
            }
            Location::OrangeDiet => Practice::OrangeDiet,
            Location::Classic(location) => {
                self.classic
                    .as_mut()
                    .expect("visited classic aquarium")
                    .location = location;
                Practice::Classic
            }
        }
    }

    pub(super) fn show(
        &mut self,
        ui: &mut Ui,
        practice: Option<Practice>,
        time: f32,
    ) -> Option<Action> {
        egui::ScrollArea::vertical()
            .id_salt(("experiments", practice))
            .auto_shrink([false, false])
            .show(ui, |ui| {
                if let Some(practice) = practice {
                    return self.show_practice(ui, practice, time);
                }
                match self.show_catalogue(ui)? {
                    Entry::Practice(practice) => {
                        self.open(practice).then_some(Action::Practice(practice))
                    }
                    Entry::Study(study) => Some(Action::Study(study)),
                }
            })
            .inner
    }

    fn show_catalogue(&self, ui: &mut Ui) -> Option<Entry> {
        ui.heading(tr("Опыты с гуппи"));
        if !self.notice.is_empty() {
            ui.colored_label(Color32::LIGHT_RED, &self.notice);
        }
        help::Tip::Trials.show(ui);
        let entries = Practice::ALL
            .into_iter()
            .filter(|&practice| practice != Practice::Classic || self.has_classic())
            .map(Entry::Practice)
            .chain(Study::ALL.iter().copied().map(Entry::Study));
        let mut selected = None;
        for entry in entries {
            let (title, description) = entry.description();
            let clicked = ui
                .group(|ui| {
                    let clicked = ui.button(RichText::new(title).strong()).clicked();
                    small(ui, description);
                    clicked
                })
                .inner;
            if clicked {
                selected = Some(entry);
            }
        }
        selected
    }

    fn show_practice(&mut self, ui: &mut Ui, practice: Practice, time: f32) -> Option<Action> {
        let catalogue = ui
            .horizontal_wrapped(|ui| {
                let clicked = ui.button(tr("Все опыты")).clicked();
                ui.heading(practice.title());
                clicked
            })
            .inner;
        if catalogue {
            return Some(Action::Catalogue);
        }
        match practice {
            Practice::Blond => return self.blond.show(ui, time).then_some(Action::ImportBlond),
            Practice::OrangeDiet => self.diet.show(ui, time),
            Practice::Classic => {
                self.classic
                    .as_mut()
                    .expect("opened classic aquarium")
                    .show(ui, time);
            }
        }
        None
    }

    #[cfg(test)]
    pub(super) fn classic(&self) -> &stock::Session {
        self.classic.as_ref().expect("opened classic aquarium")
    }
}
