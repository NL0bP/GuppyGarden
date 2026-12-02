use crate::{app::Location, appearance, egui, tr};
use egui::{Align, Align2, Button, Layout, Rect, TextStyle, Ui, pos2, vec2};
use guppy_garden::localization::{Language, language, pick};
use std::collections::VecDeque;

/// Browse an ordered list. The middle control can jump directly to an item.
pub(crate) fn pager(
    ui: &mut Ui,
    index: &mut usize,
    count: usize,
    middle: impl FnOnce(&mut Ui, &mut usize),
) {
    if count == 0 { return; }
    appearance::control_row(ui, |ui| pager_controls(ui, index, count, middle));
}

pub(crate) fn pager_controls(
    ui: &mut Ui,
    index: &mut usize,
    count: usize,
    middle: impl FnOnce(&mut Ui, &mut usize),
) {
    if count == 0 { return; }
    *index = (*index).min(count - 1);
    if page_arrow(ui, "←", pick("Назад", "Previous"), *index > 0) {
        *index -= 1;
    }
    middle(ui, index);
    if page_arrow(ui, "→", pick("Далее", "Next"), *index + 1 < count) {
        *index += 1;
    }
    ui.weak(format!("{} / {count}", *index + 1));
}

fn page_arrow(ui: &mut Ui, arrow: &str, label: &str, enabled: bool) -> bool {
    let button = Button::new(arrow).min_size(vec2(38., 0.));
    let response = ui
        .add_enabled(enabled, button)
        .on_hover_text(label)
        .on_disabled_hover_text(label);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, label));
    response.clicked()
}

pub(crate) fn picker<T: Into<egui::WidgetText>>(
    ui: &mut Ui,
    id: &str,
    index: &mut usize,
    count: usize,
    label: impl Fn(usize) -> T,
) {
    pager(ui, index, count, |ui, index| {
        egui::ComboBox::from_id_salt(id)
            .width((ui.available_width() - 120.).clamp(80., 318.))
            .height(360.)
            .truncate()
            .selected_text(label(*index))
            .show_ui(ui, |ui| {
                for i in 0..count {
                    ui.selectable_value(index, i, label(i));
                }
            });
    });
}

#[derive(Default)]
pub(super) struct History {
    screens: VecDeque<Location>,
    index: usize,
    requested: Option<usize>,
    pub(super) requested_language: Option<Language>,
}

pub(super) fn build_label() -> String {
    match option_env!("GUPPY_GARDEN_BUILD") {
        Some(number) => format!("{} {number}", pick("Сборка", "Build")),
        None => format!("{} {}", pick("Версия", "Version"), env!("CARGO_PKG_VERSION")),
    }
}

impl History {
    pub(super) fn record(&mut self, screen: Location) {
        const LIMIT: usize = 128;
        if self.screens.get(self.index) == Some(&screen) {
            return;
        }
        self.screens.truncate(self.index + 1);
        if self.screens.len() == LIMIT {
            self.screens.pop_front();
        }
        self.screens.push_back(screen);
        self.index = self.screens.len() - 1;
    }

    pub(super) fn take_requested(&mut self) -> Option<Location> {
        let index = self.requested.take()?;
        let screen = *self.screens.get(index)?;
        self.index = index;
        Some(screen)
    }

    pub(super) fn header<R>(&mut self, ui: &mut Ui, content: impl FnOnce(&mut Ui) -> R) -> R {
        let gap = ui.spacing().item_spacing.x;
        let controls_width = 2. * 68. + 2. * 42. + 68. + 4. * gap;
        let width = ui.available_width() - controls_width - gap;
        let height = appearance::control_row_height(ui).max(30.);
        if width < 240. {
            ui.allocate_ui_with_layout(
                vec2(ui.available_width(), height),
                Layout::left_to_right(Align::Min).with_main_wrap(true),
                |ui| {
                    ui.add_space((ui.available_width() - controls_width - gap).max(0.));
                    self.controls(ui);
                },
            );
            return appearance::control_row(ui, content).inner;
        }
        ui.horizontal_top(|ui| {
            let body = ui.allocate_ui_with_layout(
                vec2(width, height),
                Layout::left_to_right(Align::Center).with_main_wrap(true),
                |ui| {
                    ui.set_min_width(width);
                    content(ui)
                },
            );
            self.controls(ui);
            body.inner
        })
        .inner
    }

    pub(super) fn compact_languages(&mut self, ui: &mut Ui) {
        use crate::appearance::{control_group, header_button};
        control_group(ui, |ui| {
            for (choice, label) in [(Language::Russian, "RU"), (Language::English, "EN")] {
                let active = language() == choice;
                let button = header_button(label, 44.)
                    .selected(active)
                    .frame_when_inactive(active);
                if ui.add(button).clicked() && !active {
                    self.requested_language = Some(choice);
                    ui.ctx().request_repaint();
                }
            }
        });
    }

    pub(super) fn compact_arrows(&mut self, ui: &mut Ui) {
        use crate::appearance::{HEADER_BUTTON_HEIGHT, control_group};
        control_group(ui, |ui| {
            let back = self.index.checked_sub(1);
            let forward = (self.index + 1 < self.screens.len()).then_some(self.index + 1);
            for (direction, target, hint) in [
                (-1., back, "Назад к предыдущему открытому экрану"),
                (1., forward, "Вперёд к следующему экрану в истории"),
            ] {
                let button = Button::new(())
                    .frame_when_inactive(false)
                    .min_size(vec2(56., HEADER_BUTTON_HEIGHT));
                let response = ui
                    .add_enabled(target.is_some(), button)
                    .on_hover_text(tr(hint));
                response.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::WidgetType::Button, response.enabled(), tr(hint))
                });
                let color = if response.enabled() {
                    ui.style().interact(&response).text_color()
                } else {
                    ui.visuals().weak_text_color().gamma_multiply(0.65)
                };
                let shaft = vec2(direction * 28., 0.);
                ui.painter().arrow(
                    response.rect.center() - shaft * 0.5,
                    shaft,
                    egui::Stroke::new(1.75_f32, color),
                );
                if response.clicked() {
                    self.requested = target;
                }
            }
        });
    }

    fn controls(&mut self, ui: &mut Ui) {
        let current = language();
        let height = appearance::control_row_height(ui).max(30.);
        for (choice, label) in [
            (Language::Russian, "Русский"),
            (Language::English, "English"),
        ] {
            if ui
                .add(Button::selectable(current == choice, label).min_size(vec2(68., height)))
                .clicked()
                && current != choice
            {
                self.requested_language = Some(choice);
                ui.ctx().request_repaint();
            }
        }
        let arrows_width = 2. * 42. + ui.spacing().item_spacing.x;
        ui.allocate_ui_with_layout(vec2(arrows_width, 0.), Layout::top_down(Align::Center), |ui| {
            ui.set_width(arrows_width);
            let arrows = ui.horizontal(|ui| {
                let back = self.index.checked_sub(1);
                let forward = (self.index + 1 < self.screens.len()).then_some(self.index + 1);
                let mut bounds = Rect::NOTHING;
                for (arrow, hint, target) in [
                    ("←", "Назад к предыдущему открытому экрану", back),
                    ("→", "Вперёд к следующему экрану в истории", forward),
                ] {
                    let response = ui
                        .add_enabled(
                            target.is_some(),
                            Button::new(arrow).min_size(vec2(42., height)),
                        )
                        .on_hover_text(tr(hint));
                    bounds = bounds.union(response.rect);
                    if response.clicked() {
                        self.requested = target;
                    }
                }
                bounds
            }).inner;
            let (caption, _) = ui.allocate_exact_size(
                vec2(arrows_width, ui.text_style_height(&TextStyle::Small)),
                egui::Sense::hover(),
            );
            ui.painter().text(
                pos2(arrows.center().x, caption.top()),
                Align2::CENTER_TOP,
                build_label(),
                TextStyle::Small.resolve(ui.style()),
                ui.visuals().weak_text_color(),
            );
        });
        if !self.screens.is_empty() {
            ui.allocate_ui_with_layout(vec2(68., height), Layout::left_to_right(Align::Center), |ui| {
                ui.weak(format!("{} / {}", self.index + 1, self.screens.len()))
                    .on_hover_text(pick("История экранов", "Screen history"));
            });
        }
    }
}
