use super::{
    Birth, FishId, LineSession, Parentage, Sex, Tab, Ui, egui, fish_art, records::background_sources,
    tr,
};
use crate::appearance;
use egui::{Button, Frame, Rect, ScrollArea, SidePanel, pos2, vec2};
use guppy_garden::localization::pick;

const NAV_WIDTH: f32 = 198.;
const FISH_WIDTH: f32 = 292.;
const DOCK_MIN_WIDTH: f32 = 1040.;
const HANDLE_WIDTH: f32 = 25.;

#[derive(Clone, Copy, Eq, PartialEq)]
enum Side {
    Stages,
    Fish,
}

impl Side {
    fn title(self) -> &'static str {
        match self {
            Self::Stages => pick("Этапы селекции", "Breeding stages"),
            Self::Fish => pick("Карточка рыбы", "Fish card"),
        }
    }

    fn width(self) -> f32 {
        match self {
            Self::Stages => NAV_WIDTH,
            Self::Fish => FISH_WIDTH,
        }
    }

    fn id(self) -> egui::Id {
        egui::Id::new(match self {
            Self::Stages => "workbench-stages",
            Self::Fish => "workbench-fish",
        })
    }

    fn panel(self, name: &'static str) -> SidePanel {
        match self {
            Self::Stages => SidePanel::left(self.id().with(name)),
            Self::Fish => SidePanel::right(self.id().with(name)),
        }
        .resizable(false)
        .show_separator_line(false)
        .frame(Frame::NONE)
    }

    fn overlay(self, bounds: Rect) -> Rect {
        let width = self.width().min((bounds.width() - HANDLE_WIDTH).max(1.));
        let x = match self {
            Self::Stages => bounds.left() + HANDLE_WIDTH,
            Self::Fish => bounds.right() - HANDLE_WIDTH - width,
        };
        Rect::from_min_size(pos2(x, bounds.top()), vec2(width, bounds.height()))
    }
}

pub(super) struct Workbench {
    pinned: [bool; 2],
    peek: Option<Side>,
    clicked_overlay: Option<Side>,
    pub(super) inspected: Sex,
    pub(super) swimming: bool,
    pub(super) both_hidden: bool,
}

impl Default for Workbench {
    fn default() -> Self {
        Self {
            pinned: [false; 2],
            swimming: false,
            both_hidden: true,
            peek: None,
            clicked_overlay: None,
            inspected: Sex::Sire,
        }
    }
}

impl LineSession {
    pub(crate) fn on_workbench(&self) -> bool {
        matches!(
            self.tab,
            Tab::Tank | Tab::Mendel | Tab::Selection | Tab::Brood | Tab::PairBrood
        )
    }

    pub(super) fn show_workbench(&mut self, ui: &mut Ui, t: f32) {
        appearance::studio_type(ui);
        let bounds = ui.available_rect_before_wrap();
        let wide = bounds.width() >= DOCK_MIN_WIDTH;
        let fish_visible = self.tab == Tab::Tank && self.focus.is_none();
        let mut hovered = None;
        let mut hidden = [false; 2];

        if fish_visible {
            hidden[Side::Fish as usize] = self.place_sidebar(ui, Side::Fish, wide, t, &mut hovered);
        }
        hidden[Side::Stages as usize] = self.place_sidebar(ui, Side::Stages, wide, t, &mut hovered);

        if !self.on_workbench() {
            ui.ctx().request_repaint();
            return;
        }

        self.workbench.both_hidden = hidden.iter().all(|hidden| *hidden);
        let available = ui.available_rect_before_wrap();
        let inset = if hidden.iter().all(|hidden| *hidden) {
            0.
        } else {
            12.
        };
        let center = available.shrink2(vec2(inset, 0.));
        ui.scope_builder(egui::UiBuilder::new().max_rect(center), |ui| {
            ui.set_clip_rect(ui.clip_rect().intersect(center));
            self.show_page(ui, t);
        });
        self.show_sidebar_overlay(ui, bounds, hidden, hovered, t);
    }

    fn place_sidebar(
        &mut self,
        ui: &mut Ui,
        side: Side,
        wide: bool,
        t: f32,
        hovered: &mut Option<Side>,
    ) -> bool {
        if wide && self.workbench.pinned[side as usize] {
            side.panel("dock")
                .exact_width(side.width())
                .show_inside(ui, |ui| {
                    self.sidebar(ui, side, t, false);
                });
            return false;
        }
        side.panel("handle")
            .exact_width(HANDLE_WIDTH)
            .show_inside(ui, |ui| {
                let mut track = ui.max_rect();
                track.max.x -= 1.;
                let (label, arrow) = match side {
                    Side::Stages => (pick("Навигация", "Navigation"), "›"),
                    Side::Fish => (pick("Признаки", "Traits"), "‹"),
                };
                let handle = crate::panels::edge_handle(
                    ui,
                    track,
                    side.id().with("edge-button"),
                    label,
                    arrow,
                )
                .on_hover_text(side.title());
                handle.widget_info(|| {
                    egui::WidgetInfo::labeled(
                        egui::WidgetType::Button,
                        ui.is_enabled(),
                        side.title(),
                    )
                });
                if handle.hovered() {
                    *hovered = Some(side);
                }
                if handle.clicked() {
                    if wide {
                        self.workbench.pinned[side as usize] = true;
                        self.workbench.peek = None;
                    } else if self.workbench.clicked_overlay == Some(side) {
                        self.workbench.clicked_overlay = None;
                        self.workbench.peek = None;
                    } else {
                        self.workbench.clicked_overlay = Some(side);
                    }
                    ui.ctx().request_repaint();
                }
            });
        true
    }

    fn show_sidebar_overlay(
        &mut self,
        ui: &mut Ui,
        bounds: Rect,
        hidden: [bool; 2],
        hovered: Option<Side>,
        t: f32,
    ) {
        let ctx = ui.ctx();
        let escape = (self.workbench.clicked_overlay.is_some() || self.workbench.peek.is_some())
            && ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape));
        if escape {
            self.workbench.clicked_overlay = None;
            self.workbench.peek = None;
        }
        let cursor_inside = |side: Side| {
            let rect = side.overlay(bounds);
            let bridge = match side {
                Side::Stages => pos2(bounds.left(), rect.center().y),
                Side::Fish => pos2(bounds.right(), rect.center().y),
            };
            ctx.pointer_hover_pos()
                .is_some_and(|pos| rect.union(Rect::from_pos(bridge)).contains(pos))
        };
        let target = (!escape)
            .then(|| {
                self.workbench
                    .clicked_overlay
                    .or(hovered)
                    .or(self.workbench.peek.filter(|&side| cursor_inside(side)))
                    .filter(|&side| hidden[side as usize])
            })
            .flatten();
        self.workbench.peek = target;
        for side in [Side::Stages, Side::Fish] {
            let opened = target == Some(side);
            let docked = !hidden[side as usize]
                && (side == Side::Stages || (self.tab == Tab::Tank && self.focus.is_none()));
            let progress =
                ctx.animate_bool_with_time(side.id().with("slide"), opened || docked, 0.20);
            if progress <= 0. || !hidden[side as usize] {
                continue;
            }
            let rect = side.overlay(bounds);
            let translation = (rect.width() + HANDLE_WIDTH) * (1. - progress);
            let x = rect.left()
                + match side {
                    Side::Stages => -translation,
                    Side::Fish => translation,
                };
            egui::Area::new(side.id().with("overlay"))
                .order(egui::Order::Foreground)
                .fixed_pos(rect.min)
                .constrain(false)
                .default_size(rect.size())
                .enabled(opened)
                .show(ctx, |ui| {
                    ui.set_min_size(rect.size());
                    let moving = Rect::from_min_size(pos2(x, rect.top()), rect.size());
                    let mut content = ui.new_child(egui::UiBuilder::new().max_rect(moving));
                    content.set_clip_rect(rect.intersect(moving));
                    self.sidebar(&mut content, side, t, true);
                });
        }
    }

    fn sidebar(&mut self, ui: &mut Ui, side: Side, t: f32, overlay: bool) {
        let frame = appearance::card(ui);
        frame.show(ui, |ui| {
            ui.take_available_space();
            ui.horizontal(|ui| {
                let arrow = match side {
                    Side::Stages => "‹",
                    Side::Fish => "›",
                };
                if ui
                    .button(arrow)
                    .on_hover_text(pick("Убрать панель", "Hide panel"))
                    .clicked()
                {
                    if overlay {
                        self.workbench.clicked_overlay = None;
                        self.workbench.peek = None;
                    } else {
                        self.workbench.pinned[side as usize] = false;
                    }
                    ui.ctx().request_repaint();
                }
                ui.label(appearance::title(side.title().to_uppercase(), 11.));
            });
            ui.separator();
            ScrollArea::vertical()
                .id_salt((side.id(), "sidebar", overlay))
                .auto_shrink([false, false])
                .show(ui, |ui| match side {
                    Side::Stages => self.breeding_stages(ui),
                    Side::Fish => self.fish_card(ui, t),
                });
        });
    }

    fn breeding_stages(&mut self, ui: &mut Ui) {
        let width = ui.available_width();
        for (index, (tab, label, enabled)) in [
            (Tab::Tank, pick("Родительская пара", "Breeding pair"), true),
            (Tab::Mendel, tr("Таблица Менделя"), true),
            (
                Tab::PairBrood,
                pick("Выводок", "Brood"),
                self.current_brood().is_some(),
            ),
            (Tab::Selection, tr("Отбор"), true),
        ]
        .into_iter()
        .enumerate()
        {
            let label = format!("{:02}   {label}", index + 1);
            let button = Button::selectable(self.tab == tab && self.focus.is_none(), label)
                .frame_when_inactive(false)
                .min_size(vec2(width, 46.));
            if ui
                .add_enabled(enabled, button)
                .on_disabled_hover_text(pick(
                    "Сначала получите выводок от этой пары",
                    "Produce a brood from this pair first",
                ))
                .clicked()
            {
                self.open_tab(tab);
                self.workbench.peek = None;
                self.workbench.clicked_overlay = None;
                ui.ctx().request_repaint();
            }
        }
        ui.separator();
        ui.weak(appearance::title(
            pick("СОХРАНЁННЫЕ СЕМЬИ", "SAVED FAMILIES"),
            11.,
        ));
        for index in 0..self.book.families.len() {
            if ui
                .selectable_label(
                    index == self.book.active,
                    self.book.families[index].display_name(),
                )
                .clicked()
                && index != self.book.active
                && self.book.activate(index).is_ok()
            {
                self.change_family();
            }
        }
        if ui
            .link(pick("Семьи и ветви", "Families and branches"))
            .clicked()
        {
            self.open_tab(Tab::Families);
        }
    }

    fn fish_card(&mut self, ui: &mut Ui, t: f32) {
        let family = self.book.family();
        let mother = family.pair[0];
        let fathers = match self.book.planned_father() {
            Some(Parentage::Known(id)) => [Some(id), None],
            Some(Parentage::Candidates(ids)) => ids.map(Some),
            _ => [None, None],
        };
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut self.workbench.inspected, Sex::Dam, Sex::Dam.label());
            ui.selectable_value(&mut self.workbench.inspected, Sex::Sire, Sex::Sire.label());
        });
        let id = if self.workbench.inspected == Sex::Dam {
            Some(mother)
        } else if let [Some(first), Some(second)] = fathers {
            let key = ui.id().with(("selected-sire", first, second));
            let mut selected = ui
                .data(|data| data.get_temp::<FishId>(key))
                .unwrap_or(first);
            egui::ComboBox::from_id_salt(key)
                .width(ui.available_width() - 14.)
                .truncate()
                .selected_text(self.book.name(selected))
                .show_ui(ui, |ui| {
                    for candidate in [first, second] {
                        ui.selectable_value(&mut selected, candidate, self.book.name(candidate));
                    }
                });
            ui.data_mut(|data| data.insert_temp(key, selected));
            Some(selected)
        } else {
            fathers[0]
        };
        let Some((id, fish)) = id.and_then(|id| self.book.fish(id).map(|fish| (id, fish))) else {
            ui.weak(tr("Отец неизвестен"));
            return;
        };
        ui.add(egui::Label::new(appearance::title(self.book.name(id), 19.)).wrap());
        ui.weak(match fish.generation {
            Some(0) => tr("Основатель").to_owned(),
            Some(g) => guppy_garden::localized_format!("Поколение {g}", "Generation {g}"),
            None => tr("Поколение неизвестно").to_owned(),
        });
        let look = fish.look();
        let (rect, _) =
            ui.allocate_exact_size(vec2(ui.available_width(), 135.), egui::Sense::hover());
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 10., ui.visuals().faint_bg_color);
        let size = fish_art::line_portrait_limit(fish.sex, look, rect.size() * 0.85);
        fish_art::line_portrait(&painter, fish.sex, look, rect.center(), size, t);
        ui.add_space(5.);
        ui.strong(pick("Признаки рыбы", "Fish traits"));
        let measurements = [
            (
                pick("Цвет корпуса", "Body colour"),
                look.body_colour_label().to_owned(),
            ),
            (
                pick("Цвет хвоста", "Tail colour"),
                look.tail_colour_label().to_owned(),
            ),
            (
                pick("Форма хвоста", "Tail shape"),
                look.tail_form.label().to_owned(),
            ),
            (
                pick("Раскрытие хвоста", "Tail spread"),
                format!("{}°", look.tail_angle),
            ),
            (
                pick("Длина корпуса", "Body length"),
                guppy_garden::localized_format!("{} мм", "{} mm", look.body_length_mm),
            ),
            (
                pick("Высота корпуса", "Body depth"),
                format!("{}%", look.body_depth_pct),
            ),
        ];
        for (label, value) in measurements {
            ui.separator();
            ui.horizontal(|ui| {
                ui.weak(label);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(appearance::title(value, 13.));
                });
            });
        }
        crate::appearance::collapsing_wrapped(ui, pick("Окрас и рисунок", "Colour and markings"), |ui| {
                ui.label(look.description());
            });
        crate::appearance::collapsing_wrapped(ui, pick("Генотип", "Genotype"), |ui| {
            ui.label(fish.genome.genotype_description(fish.sex));
            background_sources::show(ui, fish);
        });
        if let Birth::Litter(_) = fish.birth
            && let Some(litter) = self.book.birth(id)
        {
            ui.weak(guppy_garden::localized_format!(
                "Мать · {}",
                "Mother · {}",
                self.book.name(litter.dam)
            ));
        }
        if ui
            .button(pick("Подробный осмотр", "Full inspection"))
            .clicked()
        {
            self.focus = Some(id);
            self.workbench.peek = None;
            self.workbench.clicked_overlay = None;
            ui.ctx().request_repaint();
        }
    }
}
