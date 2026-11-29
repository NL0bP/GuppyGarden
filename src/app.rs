use crate::{ACCENT, egui, experiments, help, lines_ui, navigation, storage, tr};
use bevy::prelude::Resource;
use egui::{Color32, RichText, Ui};
use experiments::Practice;
use guppy_garden::localization::{Language, with_language};
use lines_ui::Tab;
#[cfg(not(target_arch = "wasm32"))]
use std::{io, path::Path};

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum Page {
    Lines,
    Experiments(Option<Practice>),
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum Destination {
    Lines(lines_ui::Location),
    Experiments(Option<experiments::Location>),
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) struct Location {
    destination: Destination,
    help: Option<help::Location>,
}

enum ResetStatus {
    Complete,
    Pending(String),
    Failed(String),
}

#[derive(Resource)]
pub(super) struct Nursery {
    pub(super) language: Language,
    pub(super) help: help::Manual,
    history: navigation::History,
    pub(super) lines: lines_ui::LineSession,
    pub(super) experiments: experiments::Sessions,
    pub(super) page: Page,
    saves: Option<storage::SaveSlots>,
    writer: Option<storage::Writer>,
    storage_notice: String,
    reset_confirmation: bool,
    reset_status: Option<ResetStatus>,
}

impl Nursery {
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn open_in(dir: Option<&Path>) -> Self {
        let (writer, notice) = match dir.map(storage::lock_directory) {
            Some(Ok(lock)) => (Some(lock), String::new()),
            Some(Err(e)) if e.kind() == io::ErrorKind::WouldBlock => (
                None,
                tr("Питомник открыт в другом окне. Здесь можно играть без сохранения.").into(),
            ),
            Some(Err(e)) => (
                None,
                guppy_garden::localized_format!(
                    "Папка сохранений недоступна для записи. Игра на один сеанс. {e}",
                    "The save folder is read-only. Changes last for this session. {e}"
                ),
            ),
            None => (
                None,
                tr("Папка сохранений недоступна. Игра на один сеанс.").into(),
            ),
        };
        Self::open(dir.map(storage::SaveSlots::in_directory), writer, notice)
    }

    #[cfg(target_arch = "wasm32")]
    pub(super) fn open_browser(writable: bool) -> Self {
        let notice = if writable {
            String::new()
        } else {
            tr("Запись в хранилище недоступна в этой вкладке. Игра на один сеанс.").into()
        };
        Self::open(
            Some(storage::SaveSlots::for_browser()),
            writable.then_some(()),
            notice,
        )
    }

    fn open(
        saves: Option<storage::SaveSlots>,
        writer: Option<storage::Writer>,
        storage_notice: String,
    ) -> Self {
        let writable = writer.is_some();
        let reset = saves
            .as_ref()
            .map_or(Ok(false), |saves| saves.finish_pending_reset(writable));
        let usable = saves.as_ref().filter(|_| reset.is_ok());
        let lines = usable.map(|saves| &saves.lines).cloned();
        let blond = usable.map(|saves| &saves.blond).cloned();
        let classic = usable.and_then(storage::SaveSlots::existing_classic);
        let experiments = experiments::Sessions::load(blond, classic, writable);
        let mut lines = lines_ui::LineSession::load(lines, writable);
        lines.open_start_page();
        Self {
            language: guppy_garden::localization::language(),
            help: Default::default(),
            history: Default::default(),
            lines,
            experiments,
            page: Page::Lines,
            saves,
            writer,
            storage_notice,
            reset_confirmation: false,
            reset_status: match reset {
                Ok(true) => Some(ResetStatus::Complete),
                Ok(false) => None,
                Err(error) => Some(ResetStatus::Pending(error.to_string())),
            },
        }
    }

    fn reset_progress(&mut self, ctx: &egui::Context) {
        let Some(saves) = self.saves.as_ref().filter(|_| self.writer.is_some()) else {
            return;
        };
        if let Err(error) = saves.begin_reset() {
            self.reset_status = Some(ResetStatus::Failed(error.to_string()));
            return;
        }
        let mut fresh = Self::open(
            self.saves.take(),
            self.writer.take(),
            std::mem::take(&mut self.storage_notice),
        );
        fresh.language = self.language;
        *self = fresh;
        ctx.data_mut(|data| data.clear());
        ctx.request_repaint();
    }

    fn show_reset_confirmation(&mut self, ctx: &egui::Context) {
        if !self.reset_confirmation {
            return;
        }
        let dialog = egui::Modal::new(egui::Id::new("reset-nursery")).show(ctx, |ui| {
            ui.set_width((ctx.content_rect().width() - 40.).clamp(1., 420.));
            ui.heading(tr("Начать новый питомник?"));
            ui.label(tr("Сброс удалит сохранённых рыб, выводки, семьи и прогресс опытов, включая старый аквариум. Настройки заставки и история экранов сбросятся."));
            ui.strong(tr("Удалённый прогресс восстановить нельзя."));
            ui.horizontal_wrapped(|ui| {
                let cancel = ui.button(tr("Отмена")).clicked();
                let confirm = ui.add(egui::Button::new(tr("Очистить и начать заново"))
                    .fill(Color32::from_rgb(133, 46, 53))).clicked();
                (cancel, confirm)
            }).inner
        });
        let (cancel, confirm) = dialog.inner;
        if confirm {
            self.reset_confirmation = false;
            self.reset_progress(ctx);
        } else if cancel || dialog.should_close() {
            self.reset_confirmation = false;
        }
    }

    fn open_page(&mut self, page: Page) {
        if self.page == Page::Lines && page != Page::Lines {
            self.lines.leave();
        }
        self.page = page;
    }

    fn location(&self) -> Location {
        let destination = match self.page {
            Page::Lines => Destination::Lines(self.lines.location()),
            Page::Experiments(practice) => Destination::Experiments(
                practice.map(|practice| self.experiments.location(practice)),
            ),
        };
        Location {
            destination,
            help: if self.lines.fullscreen_aquarium_open() {
                None
            } else {
                self.help.location()
            },
        }
    }

    fn restore(&mut self, location: Location, time: f32) {
        match location.destination {
            Destination::Lines(location) => {
                self.open_page(Page::Lines);
                self.lines.restore_location(location, time);
            }
            Destination::Experiments(location) => {
                let practice = location.map(|p| self.experiments.restore(p));
                self.open_page(Page::Experiments(practice));
            }
        }
        match location.help {
            Some(location) => self.help.open_location(location),
            None => self.help.close(),
        }
    }

    fn open_help(&mut self) {
        let topic = match self.page {
            Page::Lines => self.lines.help_topic(),
            Page::Experiments(Some(practice)) => practice.help_topic(),
            Page::Experiments(None) => help::Topic::Start,
        };
        self.help.open(topic);
    }

    fn show(&mut self, ui: &mut Ui, time: f32) {
        self.help.follow_tip(ui);
        #[cfg(target_arch = "wasm32")]
        if crate::CLOSE_BROOD_AQUARIUM.replace(false) {
            self.lines.close_fullscreen_aquarium();
        }
        #[cfg(target_arch = "wasm32")]
        if crate::HELP_REQUEST.replace(false) {
            self.help.open(help::Topic::Start);
        }
        if self.lines.fullscreen_aquarium_open() {
            self.lines.show_fullscreen_aquarium(ui, time, &mut self.history);
            return;
        }
        let f1 = !self.reset_confirmation
            && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::F1));
        if self.help.is_open() {
            if f1 || ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
                self.help.close();
            }
        } else if f1 {
            self.open_help();
        }
        if self.help.is_open() {
            self.help.show(ui, &mut self.history);
            return;
        }
        self.toolbar(ui);
        if !self.storage_notice.is_empty() {
            ui.colored_label(Color32::LIGHT_RED, tr(&self.storage_notice));
        }
        match &self.reset_status {
            Some(ResetStatus::Complete) => {
                ui.colored_label(ACCENT, tr("Открыт новый питомник."));
            }
            Some(ResetStatus::Pending(error)) => {
                ui.colored_label(Color32::LIGHT_RED, guppy_garden::localized_format!(
                    "Не удалось проверить или завершить сброс. Новые изменения доступны на один сеанс. {error}",
                    "Could not check or finish the reset. New changes last for this session. {error}",
                ));
            }
            Some(ResetStatus::Failed(error)) => {
                ui.colored_label(
                    Color32::LIGHT_RED,
                    guppy_garden::localized_format!(
                        "Не удалось начать сброс сохранений. {error}",
                        "Could not start clearing the saved progress. {error}",
                    ),
                );
            }
            None => {}
        }
        match self.page {
            Page::Lines => self.lines.show(ui, time),
            Page::Experiments(practice) => self.show_experiments(ui, practice, time),
        }
    }

    fn toolbar(&mut self, ui: &mut Ui) {
        use ToolbarAction::*;
        enum ToolbarAction {
            ShowTab(Tab),
            ShowExperiments,
            ShowHelp,
        }

        let lines = self.page == Page::Lines;
        self.history.header(ui, |ui| {
            ui.label(RichText::new(tr("Питомник гуппи")).size(30.).strong());
            if lines {
                ui.label(RichText::new(tr("Селекция линий")).size(19.).color(ACCENT));
            }
        });
        ui.horizontal_wrapped(|ui| {
            const GROUP_GAP: f32 = 20.;
            let groups: [&[_]; 3] = [
                &[
                    (ShowTab(Tab::Tank), "Скрещивание", "Подберите самку и самца и получите их потомство."),
                    (ShowTab(Tab::Selection), "Отбор", "Найдите рыбу по внешности или скрытому гену и сравните двух производителей."),
                    (ShowTab(Tab::Mendel), "Таблица Менделя", "Узнайте шансы до скрещивания или сравните прогноз с записанным выводком."),
                    (ShowExperiments, "Опыты", "Выберите учебный опыт или начните работу с одной из готовых семей."),
                ],
                &[
                    (ShowTab(Tab::Families), "Семьи", "Создайте ветвь, чтобы испытать другую пару и продолжить обе линии."),
                    (ShowTab(Tab::Journal), "Журнал", "Вернитесь к конкретному выводку, его родителям и результатам."),
                ],
                &[
                    (ShowTab(Tab::Guide), "Атлас", "Сравните внешний вид и названия гуппи, найдите стандарт хвоста или возьмите рыбу в пару."),
                    (ShowHelp, "Помощь", "Справка по открытому разделу (F1)"),
                ],
            ];
            let font = egui::TextStyle::Button.resolve(ui.style());
            let button_padding = 2. * ui.spacing().button_padding.x;
            let item_gap = ui.spacing().item_spacing.x;
            for (index, group) in groups.into_iter().enumerate() {
                if index != 0 {
                    let group_width = group.iter().map(|&(_, title, _)| {
                        let text = ui.painter().layout_no_wrap(tr(title).into(), font.clone(), Color32::WHITE);
                        text.size().x.ceil() + button_padding
                    }).sum::<f32>() + item_gap * (group.len() - 1) as f32;
                    if ui.available_size_before_wrap().x < group_width + GROUP_GAP {
                        ui.end_row();
                    } else {
                        ui.add_space(GROUP_GAP);
                    }
                }
                for (action, title, hint) in group {
                    let title = tr(title);
                    let hint = tr(hint);
                    let button = match *action {
                        ShowTab(tab) => ui
                            .add(
                                egui::Button::selectable(
                                    lines && self.lines.tab_selected(tab),
                                    title,
                                )
                                .frame(true)
                                .frame_when_inactive(true),
                            )
                            .on_hover_text(hint),
                        ShowExperiments => ui
                            .add(
                                egui::Button::selectable(!lines, title)
                                    .frame(true)
                                    .frame_when_inactive(true),
                            )
                            .on_hover_text(hint),
                        ShowHelp => ui.button(title).on_hover_text(hint),
                    };
                    if !button.clicked() {
                        continue;
                    }
                    match *action {
                        ShowTab(tab) => {
                            self.open_page(Page::Lines);
                            self.lines.open_tab(tab);
                        }
                        ShowExperiments => self.open_page(Page::Experiments(None)),
                        ShowHelp => self.open_help(),
                    }
                }
            }
            let reset_width = ui
                .painter()
                .layout_no_wrap(
                    tr("Начать заново").into(),
                    font,
                    Color32::WHITE,
                )
                .size()
                .x
                .ceil()
                + button_padding;
            let available = ui.available_size_before_wrap().x;
            if available < reset_width + GROUP_GAP + item_gap {
                ui.end_row();
                ui.add_space(
                    (ui.available_size_before_wrap().x - reset_width - item_gap).max(0.),
                );
            } else {
                ui.add_space(available - reset_width - item_gap);
            }
            if ui.add_enabled(self.writer.is_some(), egui::Button::new(tr("Начать заново")))
                .on_disabled_hover_text(tr("Сброс доступен в окне или вкладке с правом записи."))
                .clicked()
            {
                self.reset_confirmation = true;
            }
        });
        ui.separator();
    }

    fn show_experiments(&mut self, ui: &mut Ui, practice: Option<Practice>, time: f32) {
        use experiments::Action;
        match self.experiments.show(ui, practice, time) {
            Some(Action::Catalogue) => self.open_page(Page::Experiments(None)),
            Some(Action::Practice(practice)) => self.open_page(Page::Experiments(Some(practice))),
            Some(Action::Study(study)) => {
                self.lines.open_study(study);
                self.page = Page::Lines;
            }
            Some(Action::ImportBlond) => {
                let blond = &mut self.experiments.blond;
                match self.lines.import(&blond.garden) {
                    Ok(()) => self.page = Page::Lines,
                    Err(message) => blond.message = message.into(),
                }
            }
            None => {}
        }
    }
}

pub(super) fn render_app(ui: &mut Ui, nursery: &mut Nursery, time: f32) {
    with_language(nursery.language, || {
        nursery.history.record(nursery.location());
        nursery.show(ui, time);
        nursery.show_reset_confirmation(ui.ctx());
        if let Some(location) = nursery.history.take_requested() {
            nursery.restore(location, time);
            ui.ctx().request_repaint();
        } else {
            nursery.history.record(nursery.location());
        }
    });
    if let Some(language) = nursery.history.requested_language.take() {
        nursery.language = language;
        if let Some(location) = nursery.help.location() {
            with_language(language, || nursery.help.open_location(location));
        }
        #[cfg(target_arch = "wasm32")]
        crate::set_browser_language(language.code());
    }
    #[cfg(target_arch = "wasm32")]
    if std::mem::take(&mut nursery.help.requested_presentation) {
        crate::show_browser_presentation(nursery.language.code());
    }
}
