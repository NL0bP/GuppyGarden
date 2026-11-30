use crate::{appearance, egui};
use egui::{Area, Id, Order, Rect, ScrollArea, Sense, Ui, UiBuilder, vec2};
use guppy_garden::localization::pick;

const LEFT_WIDTH: f32 = 221.;
const RIGHT_WIDTH: f32 = 267.;
const HANDLE_WIDTH: f32 = 28.;
const PANEL_GAP: f32 = 10.;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Side {
    Left,
    Right,
}

impl Side {
    fn rect(self, bounds: Rect, width: f32) -> Rect {
        let x = match self {
            Self::Left => bounds.left(),
            Self::Right => bounds.right() - width,
        };
        Rect::from_min_size(egui::pos2(x, bounds.top()), vec2(width, bounds.height()))
    }

    fn collapse_arrow(self) -> &'static str {
        match self {
            Self::Left => "‹",
            Self::Right => "›",
        }
    }

    fn width(self) -> f32 {
        match self {
            Self::Left => LEFT_WIDTH,
            Self::Right => RIGHT_WIDTH,
        }
    }

    fn overlay_rect(self, mut bounds: Rect) -> Rect {
        match self {
            Self::Left => bounds.min.x += HANDLE_WIDTH,
            Self::Right => bounds.max.x -= HANDLE_WIDTH,
        }
        self.rect(bounds, self.width().min(bounds.width().max(1.)))
    }

    fn id(self, ui: &Ui) -> Id {
        ui.id().with(self)
    }
}

pub(crate) struct Panels {
    left_open: bool,
    right_open: bool,
    overlay: Option<Side>,
    peek: Option<Side>,
}

impl Default for Panels {
    fn default() -> Self {
        Self {
            left_open: false,
            right_open: false,
            overlay: None,
            peek: None,
        }
    }
}

impl Panels {
    #[cfg(test)]
    pub(crate) fn expanded_for_tests() -> Self {
        Self {
            left_open: true,
            right_open: true,
            ..Self::default()
        }
    }

    pub(crate) fn show<T, R>(
        &mut self,
        ui: &mut Ui,
        titles: [&str; 2],
        data: &mut T,
        choose: impl FnOnce(&mut Ui, &mut T) -> bool,
        render: impl FnOnce(&mut Ui, &mut Ui, &mut T) -> R,
    ) -> R {
        appearance::studio_type(ui);
        let (bounds, _) = ui.allocate_exact_size(ui.available_size(), Sense::hover());
        let wide = bounds.width() >= LEFT_WIDTH + RIGHT_WIDTH + 480.;
        if wide {
            self.overlay = None;
        }
        let mut hovered = None;
        let left_width = self.edge(ui, bounds, Side::Left, titles[0], wide, &mut hovered);
        let right_width = self.edge(ui, bounds, Side::Right, titles[1], wide, &mut hovered);
        let popup_open = egui::Popup::is_any_open(ui.ctx());
        let escape = !popup_open
            && (self.overlay.is_some() || self.peek.is_some())
            && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape));
        if escape {
            self.overlay = None;
            self.peek = None;
        } else {
            let pointer = ui.ctx().pointer_hover_pos();
            self.peek = hovered.or_else(|| {
                self.peek.filter(|&side| {
                    popup_open || pointer.is_some_and(|p| side.overlay_rect(bounds).contains(p))
                })
            });
        }
        let mut body = bounds;
        body.min.x += left_width + PANEL_GAP;
        body.max.x = (body.max.x - right_width - PANEL_GAP).max(body.min.x);

        let changed = self.panel(ui, bounds, Side::Left, titles[0], wide, |ui| {
            choose(ui, data)
        });
        if changed {
            self.dismiss(Side::Left);
        }

        let mut center = ui.new_child(UiBuilder::new().id_salt("panel-content").max_rect(body));
        center.set_clip_rect(center.clip_rect().intersect(body));
        self.panel(ui, bounds, Side::Right, titles[1], wide, |controls| {
            let mut scroll = ScrollArea::vertical()
                .id_salt("panel-content-scroll")
                .auto_shrink([false, false]);
            if changed {
                scroll = scroll.vertical_scroll_offset(0.);
            }
            scroll
                .show(&mut center, |ui| render(ui, controls, data))
                .inner
        })
    }

    fn open(&mut self, side: Side) -> &mut bool {
        match side {
            Side::Left => &mut self.left_open,
            Side::Right => &mut self.right_open,
        }
    }

    fn dismiss(&mut self, side: Side) {
        if self.overlay == Some(side) {
            self.overlay = None;
        }
        if self.peek == Some(side) {
            self.peek = None;
        }
    }

    fn edge(
        &mut self,
        ui: &mut Ui,
        bounds: Rect,
        side: Side,
        title: &str,
        wide: bool,
        hovered: &mut Option<Side>,
    ) -> f32 {
        if wide && *self.open(side) {
            return side.width();
        }
        let track = side.rect(bounds, HANDLE_WIDTH);
        let arrow = if side == Side::Left { "›" } else { "‹" };
        let response = edge_handle(ui, track, side.id(ui).with("handle"), title, arrow);
        response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, title));
        if response.clicked() {
            if wide {
                *self.open(side) = true;
                self.dismiss(side);
                ui.ctx().request_repaint();
                return side.width();
            }
            if self.overlay == Some(side) {
                self.dismiss(side);
            } else {
                self.overlay = Some(side);
            }
            ui.ctx().request_repaint();
        } else if response.hovered() {
            *hovered = Some(side);
        }
        HANDLE_WIDTH
    }

    fn panel<R>(
        &mut self,
        ui: &mut Ui,
        bounds: Rect,
        side: Side,
        title: &str,
        wide: bool,
        render: impl FnOnce(&mut Ui) -> R,
    ) -> R {
        let docked = wide && *self.open(side);
        // Keep selector state available to the content while the panel is closed.
        let panel_id = side.id(ui);
        let rect = if docked {
            side.rect(bounds, side.width())
        } else {
            side.overlay_rect(bounds)
        };
        let opened = self.overlay.or(self.peek) == Some(side);
        let slide = ui
            .ctx()
            .animate_bool_with_time(panel_id.with("slide"), docked || opened, 0.17);
        let builder = UiBuilder::new().id_salt(panel_id).max_rect(rect);
        if !docked && slide <= 0. {
            return render(&mut ui.new_child(builder.invisible()));
        }
        let make_panel = |ui: &mut Ui| {
            appearance::studio_type(ui);
            let mut close = false;
            let result = appearance::card(ui)
                .show(ui, |ui| {
                    ui.take_available_space();
                    ui.horizontal_wrapped(|ui| {
                        close = ui
                            .button(side.collapse_arrow())
                            .on_hover_text(pick("Свернуть панель", "Collapse panel"))
                            .clicked();
                        ui.label(appearance::title(title, 14.));
                    });
                    ui.separator();
                    ScrollArea::vertical()
                        .id_salt(panel_id)
                        .auto_shrink([false, false])
                        .show(ui, render)
                        .inner
                })
                .inner;
            (result, close)
        };
        let (result, close) = if !docked {
            Area::new(panel_id.with("overlay"))
                .order(Order::Foreground)
                .fixed_pos(rect.min)
                .constrain(false)
                .default_size(rect.size())
                .enabled(opened)
                .show(ui.ctx(), |ui| {
                    ui.set_min_size(rect.size());
                    let direction = if side == Side::Left { -1. } else { 1. };
                    let moving = rect.translate(vec2(direction * rect.width() * (1. - slide), 0.));
                    let mut panel = ui.new_child(UiBuilder::new().max_rect(moving));
                    panel.set_clip_rect(rect.intersect(moving));
                    make_panel(&mut panel)
                })
                .inner
        } else {
            let mut panel = ui.new_child(builder);
            panel.set_clip_rect(panel.clip_rect().intersect(rect));
            make_panel(&mut panel)
        };
        if close {
            if docked {
                *self.open(side) = false;
            }
            self.dismiss(side);
            ui.ctx().request_repaint();
        }
        result
    }
}

pub(crate) fn edge_handle(
    ui: &Ui,
    track: Rect,
    id: Id,
    title: &str,
    arrow: &str,
) -> egui::Response {
    let color = ui.visuals().text_color();
    let galley = ui.painter().layout_no_wrap(
        title.to_uppercase(),
        egui::FontId::new(11., egui::FontFamily::Name("studio-bold".into())),
        color,
    );
    let height = track
        .height()
        .min((galley.size().x + 44.).max(143.))
        .max(0.);
    let handle = Rect::from_center_size(track.center(), vec2(track.width(), height));
    let response = ui
        .interact(handle, id, Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    let painter = ui.painter().with_clip_rect(handle);
    let stroke = ui.visuals().window_stroke;
    let fill = if response.hovered() {
        ui.visuals().widgets.hovered.weak_bg_fill
    } else {
        ui.visuals().window_fill()
    };
    painter.rect(handle, 5., fill, stroke, egui::StrokeKind::Inside);
    painter.text(
        handle.center_top() + vec2(0., 14.),
        egui::Align2::CENTER_CENTER,
        arrow,
        egui::FontId::proportional(18.),
        appearance::accent(ui),
    );
    let origin = handle.center() + vec2(0., 9.) - galley.size() * 0.5;
    painter.add(
        egui::epaint::TextShape::new(origin, galley, color)
            .with_angle_and_anchor(-std::f32::consts::FRAC_PI_2, egui::Align2::CENTER_CENTER),
    );
    response
}
