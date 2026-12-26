use crate::{appearance::{self, DisplaySettings}, egui, experiments, help, lines_ui, navigation, storage, tr};
use bevy::prelude::Resource;
use egui::{Color32, RichText, Ui};
use experiments::Practice;
use guppy_garden::localization::{Language, pick, with_language};
use lines_ui::Tab;
#[cfg(not(target_arch = "wasm32"))]
use std::{io, path::Path};

const STUDIO_BRAND_SIZE: f32 = 19.;
const STUDIO_CAPTION_SIZE: f32 = 12.;

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum Page {
    Lines,
    Experiments(Option<Practice>),
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum Destination {
    Lines(lines_ui::Location),
    Experiments(experiments::Location),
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
    pub(super) display: DisplaySettings,
    pub(super) zoom_percent: u16,
    pub(super) help: help::Manual,
    history: navigation::History,
    pub(super) lines: lines_ui::LineSession,
    pub(super) experiments: experiments::Sessions,
    pub(super) page: Page,
    saves: Option<storage::SaveSlots>,
    writer: Option<storage::Writer>,
    storage_notice: String,
    display_notice: Option<String>,
    toolbar_pinned: bool,
    toolbar_hover_open: bool,
    toolbar_edge_hovered: bool,
    toolbar_height: f32,
    reset_confirmation: bool,
    reset_status: Option<ResetStatus>,
}

impl Nursery {
    #[cfg(all(feature = "variation-preview", debug_assertions, not(target_arch = "wasm32")))]
    pub(super) fn open_variation_preview() -> Self {
        let mut nursery = Self::open(None, None, String::new());
        nursery.lines.enable_variation_preview();
        nursery
    }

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
            display: saves.as_ref().map_or_else(DisplaySettings::default, storage::SaveSlots::load_display),
            zoom_percent: 100,
            help: Default::default(),
            history: Default::default(),
            lines,
            experiments,
            page: Page::Lines,
            saves,
            writer,
            storage_notice,
            display_notice: None,
            toolbar_pinned: true,
            toolbar_hover_open: false,
            toolbar_edge_hovered: false,
            toolbar_height: 240.,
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
        fresh.display = self.display;
        fresh.zoom_percent = self.zoom_percent;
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
            Page::Experiments(practice) => Destination::Experiments(self.experiments.location(practice)),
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
        self.toolbar_hover_open = false;
        match location.destination {
            Destination::Lines(location) => {
                self.open_page(Page::Lines);
                self.lines.restore_location(location, time);
            }
            Destination::Experiments(location) => {
                let practice = self.experiments.restore(location);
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
            self.toolbar_hover_open = false;
            appearance::aquarium_controls(ui);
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
            self.toolbar_hover_open = false;
            self.help.show(ui, &mut self.history);
            return;
        }
        self.sliding_toolbar(ui);
        if let Some(error) = &self.display_notice {
            ui.colored_label(ui.visuals().error_fg_color, guppy_garden::localized_format!(
                "Настройку вида не удалось сохранить. {error}",
                "Could not save the display setting. {error}"
            ));
        }
        if !self.storage_notice.is_empty() {
            ui.colored_label(ui.visuals().error_fg_color, tr(&self.storage_notice));
        }
        match &self.reset_status {
            Some(ResetStatus::Complete) => {
                ui.colored_label(appearance::accent(ui), tr("Открыт новый питомник."));
            }
            Some(ResetStatus::Pending(error)) => {
                ui.colored_label(ui.visuals().error_fg_color, guppy_garden::localized_format!(
                    "Не удалось проверить или завершить сброс. Новые изменения доступны на один сеанс. {error}",
                    "Could not check or finish the reset. New changes last for this session. {error}",
                ));
            }
            Some(ResetStatus::Failed(error)) => {
                ui.colored_label(
                    ui.visuals().error_fg_color,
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

    fn hide_toolbar(&mut self) {
        self.toolbar_pinned = false;
        self.toolbar_hover_open = false;
    }

    fn toolbar_toggle_clicked(response: egui::Response, expanded: bool) -> bool {
        let hint = if expanded {
            pick("Свернуть меню", "Hide menu")
        } else {
            pick("Открыть меню", "Open menu")
        };
        response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, hint));
        response.clicked()
    }

    fn sliding_toolbar(&mut self, ui: &mut Ui) {
        use egui::{Area, Button, Id, Modifiers, Order, ScrollArea, vec2};
        let ctx = ui.ctx().clone();
        let screen = ctx.content_rect();
        let pointer = ctx.input(|input| input.pointer.hover_pos());
        let edge_hovered = screen.width() >= 760.
            && screen.height() >= 480.
            && pointer.is_some_and(|point| screen.contains(point) && point.y <= screen.top() + 12.);
        if edge_hovered && !self.toolbar_edge_hovered && !self.toolbar_pinned {
            self.toolbar_hover_open = true;
        }
        self.toolbar_edge_hovered = edge_hovered;

        let popup_open = egui::Popup::is_any_open(&ctx);
        if (self.toolbar_pinned || self.toolbar_hover_open) && !popup_open
            && ctx.input_mut(|input| input.consume_key(Modifiers::NONE, egui::Key::Escape))
        {
            self.hide_toolbar();
        }
        let wide = ui.available_width() >= 1360.;
        let viewport = ui.available_rect_before_wrap();
        if !popup_open && !pointer.is_some_and(|point| {
            screen.contains(point) && point.y <= viewport.top() + self.toolbar_height
        }) {
            self.toolbar_hover_open = false;
        }
        let open = self.toolbar_pinned || self.toolbar_hover_open;
        let progress = ctx.animate_bool_with_time(Id::new("toolbar-slide"), open, 0.18);
        if viewport.height() < 1. {
            return;
        }
        if !open && progress <= 0. {
            let toggle = Area::new(Id::new("show-toolbar"))
                .order(Order::Foreground)
                .fixed_pos(viewport.center_top() + vec2(-22., 20.))
                .default_size(vec2(44., 32.))
                .show(&ctx, |ui| ui.add_sized(vec2(44., 32.), Button::new("∨")))
                .inner;
            if Self::toolbar_toggle_clicked(toggle, false) {
                self.toolbar_pinned = true;
                ctx.request_repaint();
            }
            return;
        }

        let panel = Area::new(Id::new("sliding-toolbar"))
            .order(Order::Foreground)
            .fixed_pos(viewport.min - vec2(0., self.toolbar_height * (1. - progress)))
            .constrain(false)
            .interactable(open)
            .enabled(open)
            .show(&ctx, |ui| {
                ui.set_width(viewport.width());
                ui.set_max_height(viewport.height());
                ui.set_clip_rect(ui.clip_rect().intersect(viewport));
                appearance::card(ui).show(ui, |ui| {
                    let collapse_rect = egui::Rect::from_center_size(
                        ui.available_rect_before_wrap().center_top() + vec2(0., 7.),
                        vec2(44., 32.),
                    );
                    ScrollArea::vertical()
                        .max_height((viewport.height() - 50.).max(1.))
                        .auto_shrink([false, true])
                        .show(ui, |ui| self.toolbar(ui, !wide));
                    Self::toolbar_build_line(ui);
                    if wide && Self::toolbar_toggle_clicked(ui.place(collapse_rect, Button::new("^")), true) {
                        self.hide_toolbar();
                    }
                });
            });
        self.toolbar_height = panel.response.rect.height();
        ui.add_space((self.toolbar_height + ui.spacing().item_spacing.y) * progress);
    }

    fn toolbar(&mut self, ui: &mut Ui, collapse_by_brand: bool) {
        use appearance::{HEADER_GROUP_GAP, HEADER_GROUP_HEIGHT};
        use egui::{Align, Layout, vec2};

        const DISPLAY_WIDTH: f32 = 34. + 128. + HEADER_GROUP_GAP;
        const HISTORY_WIDTH: f32 = 96. + 120. + HEADER_GROUP_GAP;
        const SETTINGS_WIDTH: f32 = DISPLAY_WIDTH + HEADER_GROUP_GAP + HISTORY_WIDTH;
        let width = ui.available_width();
        ui.scope(|ui| {
            appearance::studio_type(ui);
            ui.spacing_mut().item_spacing = vec2(HEADER_GROUP_GAP, 4.);
            ui.spacing_mut().button_padding = vec2(9., 4.);
            let brand_font = appearance::title_font(STUDIO_BRAND_SIZE);
            let mut caption_font = egui::TextStyle::Body.resolve(ui.style());
            caption_font.size = STUDIO_CAPTION_SIZE;
            let navigation_height = ui.fonts_mut(|fonts| {
                fonts.row_height(&brand_font) + fonts.row_height(&caption_font)
            }).max(HEADER_GROUP_HEIGHT);
            if width >= 1080. {
                ui.allocate_ui_with_layout(vec2(width, navigation_height), Layout::left_to_right(Align::Center), |ui| {
                    let main_width = width - SETTINGS_WIDTH - HEADER_GROUP_GAP;
                    ui.allocate_ui_with_layout(
                        vec2(main_width, navigation_height),
                        Layout::left_to_right(Align::Center),
                        |ui| {
                            ui.set_min_size(vec2(main_width, navigation_height));
                            self.studio_navigation(ui, collapse_by_brand);
                        },
                    );
                    self.studio_settings(ui);
                    self.history.compact_languages(ui);
                    self.history.compact_arrows(ui);
                });
            } else {
                ui.allocate_ui_with_layout(
                    vec2(width, navigation_height),
                    Layout::left_to_right(Align::Center).with_main_wrap(true),
                    |ui| self.studio_navigation(ui, collapse_by_brand),
                );
                ui.add_space(2.);
                if width >= SETTINGS_WIDTH {
                    Self::settings_row(ui, SETTINGS_WIDTH, |ui| {
                        self.studio_settings(ui);
                        self.history.compact_languages(ui);
                        self.history.compact_arrows(ui);
                    });
                } else {
                    Self::settings_row(ui, DISPLAY_WIDTH, |ui| self.studio_settings(ui));
                    Self::settings_row(ui, HISTORY_WIDTH, |ui| {
                        self.history.compact_languages(ui);
                        self.history.compact_arrows(ui);
                    });
                }
            }
        });
    }

    fn save_display_changes(&mut self, ui: &Ui, previous: DisplaySettings) {
        if self.display != previous {
            self.display_notice = self.saves.as_ref().and_then(|slots| {
                // Native writes use the nursery's directory lock. Browser preferences
                // have a separate key and are safe to change even in a read-only game tab.
                if cfg!(target_arch = "wasm32") || self.writer.is_some() {
                    slots.save_display(self.display).err().map(|error| error.to_string())
                } else {
                    None
                }
            });
            ui.ctx().request_repaint();
        }
    }

    fn toolbar_build_line(ui: &mut Ui) {
        let caption = ui.painter().layout_no_wrap(
            navigation::build_label(),
            egui::TextStyle::Small.resolve(ui.style()),
            ui.visuals().weak_text_color(),
        );
        let width = ui.available_width();
        let (divider, _) = ui.allocate_exact_size(egui::vec2(width, caption.size().y), egui::Sense::hover());
        let caption_left = divider.right() - caption.size().x;
        let line_end = caption_left - appearance::HEADER_GROUP_GAP;
        if line_end > divider.left() {
            ui.painter().line_segment(
                [divider.left_center(), egui::pos2(line_end, divider.center().y)],
                ui.visuals().window_stroke,
            );
        }
        ui.painter().galley(
            egui::pos2(caption_left, divider.top()),
            caption,
            ui.visuals().weak_text_color(),
        );
    }

    fn studio_navigation(&mut self, ui: &mut Ui, collapse_by_brand: bool) {
        let (rect, _) = ui.allocate_exact_size(egui::vec2(32., 32.), egui::Sense::hover());
        let turquoise = egui::Color32::from_rgb(56, 190, 169);
        ui.painter().circle_filled(rect.center(), 16., turquoise);
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            "G",
            egui::FontId::proportional(22.),
            egui::Color32::from_rgb(8, 48, 49),
        );
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 0.;
            let brand = egui::Label::new(appearance::title("Guppy Garden", STUDIO_BRAND_SIZE));
            #[cfg(not(target_arch = "wasm32"))]
            ui.add(brand);
            #[cfg(target_arch = "wasm32")]
            {
                let hint = pick("Перезагрузить страничку", "Reload page");
                let reload = ui
                    .add(brand.sense(egui::Sense::click()))
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .on_hover_text(hint);
                reload.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, hint));
                if reload.clicked() {
                    crate::reload_browser_page();
                }
            }
            ui.weak(RichText::new(pick("Селекционная студия", "Breeding studio")).size(STUDIO_CAPTION_SIZE));
        });
        if collapse_by_brand {
            let collapse = ui.add_sized(egui::vec2(44., 32.), egui::Button::new("^"));
            if Self::toolbar_toggle_clicked(collapse, true) {
                self.hide_toolbar();
            }
        }
        ui.add_space(if ui.available_width() > 650. { 65. } else { 8. });
        for (tab, label) in [
            (Some(Tab::Tank), pick("Селекция", "Breeding")),
            (Some(Tab::Guide), tr("Атлас")), (None, tr("Опыты")),
            (Some(Tab::Families), tr("Семьи")), (Some(Tab::Journal), tr("Журнал")),
        ] {
            let selected = match tab {
                None => self.page != Page::Lines,
                Some(Tab::Tank) => self.page == Page::Lines && self.lines.on_workbench(),
                Some(tab) => self.page == Page::Lines && self.lines.tab_selected(tab),
            };
            if ui.selectable_label(selected, label).clicked() {
                self.toolbar_hover_open = false;
                if let Some(tab) = tab {
                    self.open_page(Page::Lines);
                    self.lines.open_tab(tab);
                } else {
                    self.open_page(Page::Experiments(self.experiments.preferred_practice()));
                }
            }
        }
    }

    fn settings_row(ui: &mut Ui, width: f32, controls: impl FnOnce(&mut Ui)) {
        use appearance::HEADER_GROUP_HEIGHT;
        use egui::{Align, Layout, vec2};
        if ui.available_width() < width {
            ui.horizontal_wrapped(controls);
        } else {
            ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                ui.allocate_ui_with_layout(
                    vec2(width, HEADER_GROUP_HEIGHT),
                    Layout::left_to_right(Align::Min),
                    controls,
                );
            });
        }
    }

    fn studio_settings(&mut self, ui: &mut Ui) {
        appearance::control_group(ui, |ui| {
            let menu = ui
                .add(appearance::header_button("···", 28.))
                .on_hover_text(pick("Меню питомника", "Nursery menu"));
            egui::Popup::menu(&menu).show(|ui| {
                self.display.theme_menu(ui);
                ui.separator();
                if ui.checkbox(
                    &mut self.display.line_fish_3d,
                    pick("3D-модели рыб в линиях", "3D fish in breeding lines"),
                ).changed() {
                    set_line_fish_mode(ui.ctx(), self.display.line_fish_3d);
                    ui.close();
                }
                ui.separator();
                if ui.button(tr("Помощь")).clicked() {
                    self.toolbar_hover_open = false;
                    self.open_help();
                    ui.close();
                }
                if ui
                    .add_enabled(self.writer.is_some(), egui::Button::new(tr("Начать заново")))
                    .on_disabled_hover_text(tr("Сброс доступен в окне или вкладке с правом записи."))
                    .clicked()
                {
                    self.toolbar_hover_open = false;
                    self.reset_confirmation = true;
                    ui.close();
                }
            });
        });
        self.display.zoom_controls(ui, self.zoom_percent);
    }

    fn show_experiments(&mut self, ui: &mut Ui, practice: Option<Practice>, time: f32) {
        use experiments::Action;
        match self.experiments.show(ui, practice, &self.lines.book, time) {
            Some(Action::Selection(practice)) => self.open_page(Page::Experiments(practice)),
            Some(Action::Journal { family, brood }) => {
                self.lines.open_family_journal(family, brood);
                self.open_page(Page::Lines);
            }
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

pub(crate) fn set_line_fish_mode(ctx: &egui::Context, enabled: bool) {
    ctx.data_mut(|data| data.insert_temp(egui::Id::new("guppy.line.3d"), enabled));
}

pub(super) fn render_app(ui: &mut Ui, nursery: &mut Nursery, time: f32) {
    let previous = nursery.display;
    let palette_id = appearance::pinned_colours_id();
    ui.data_mut(|data| data.insert_temp(palette_id, previous.pinned_colours));
    set_line_fish_mode(ui.ctx(), nursery.display.line_fish_3d);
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
    nursery.display.pinned_colours = ui.data(|data| data.get_temp(palette_id))
        .unwrap_or(previous.pinned_colours);
    nursery.save_display_changes(ui, previous);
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
