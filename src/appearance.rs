use crate::{ACCENT, BG, INK, MUTED, SURFACE, egui};
use egui::{Align, Color32, FontId, Layout, Stroke, TextStyle, Ui, vec2};
use guppy_garden::localization::pick;
use serde::{Deserialize, Serialize};

pub(crate) const HEADER_BUTTON_HEIGHT: f32 = 26.;
pub(crate) const HEADER_GROUP_HEIGHT: f32 = HEADER_BUTTON_HEIGHT + 6.;
pub(crate) const HEADER_GROUP_GAP: f32 = 9.;
pub(crate) const PRIMARY_BUTTON_HEIGHT: f32 = 38.;
const ZOOM_LEVELS: [u16; 8] = [80, 90, 100, 110, 125, 150, 175, 200];

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct DisplaySettings {
    light: bool,
    zoom: Option<u16>,
    pub(crate) line_fish_3d: bool,
    pub(crate) pinned_colours: [Option<[u8; 3]>; 8],
}

impl Default for DisplaySettings {
    fn default() -> Self {
        Self {
            light: false,
            zoom: None,
            line_fish_3d: true,
            pinned_colours: [None; 8],
        }
    }
}

pub(crate) fn pinned_colours_id() -> egui::Id {
    egui::Id::new("atlas-pinned-colours")
}

impl DisplaySettings {
    pub(crate) fn normalized(mut self) -> Self {
        self.zoom = self.zoom.filter(|value| ZOOM_LEVELS.contains(value));
        self
    }

    pub(crate) fn effective_zoom(self, native_width: f32) -> u16 {
        self.zoom.unwrap_or_else(|| {
            if native_width >= 2400. {
                150
            } else if native_width >= 1680. {
                125
            } else {
                100
            }
        })
    }

    pub(crate) fn apply_theme(self, ctx: &egui::Context) {
        if ctx.style().visuals.dark_mode == self.light {
            ctx.set_visuals(visuals(self.light));
        }
    }

    pub(crate) fn theme_menu(&mut self, ui: &mut Ui) {
        for (light, label) in [
            (true, pick("Светлая тема", "Light theme")),
            (false, pick("Тёмная тема", "Dark theme")),
        ] {
            if ui.selectable_value(&mut self.light, light, label).clicked() {
                ui.close();
            }
        }
    }

    pub(crate) fn zoom_controls(&mut self, ui: &mut Ui, zoom: u16) {
        control_group(ui, |ui| {
            let index = ZOOM_LEVELS
                .iter()
                .position(|&value| value == zoom)
                .expect("supported zoom");
            if ui
                .add_enabled(index > 0, header_button("A−", 32.))
                .on_hover_text(pick("Уменьшить масштаб", "Zoom out"))
                .clicked()
            {
                self.zoom = Some(ZOOM_LEVELS[index - 1]);
            }
            let scale = ui
                .add(header_button(format!("{zoom}%"), 54.))
                .on_hover_text(pick("Выбрать масштаб интерфейса", "Choose interface scale"));
            egui::Popup::menu(&scale).show(|ui| {
                ui.selectable_value(&mut self.zoom, None, pick("Авто", "Auto"));
                for level in ZOOM_LEVELS {
                    ui.selectable_value(&mut self.zoom, Some(level), format!("{level}%"));
                }
            });
            if ui
                .add_enabled(index + 1 < ZOOM_LEVELS.len(), header_button("A+", 32.))
                .on_hover_text(pick("Увеличить масштаб", "Zoom in"))
                .clicked()
            {
                self.zoom = Some(ZOOM_LEVELS[index + 1]);
            }
        });
    }
}

pub(crate) fn header_button(text: impl Into<String>, width: f32) -> egui::Button<'static> {
    egui::Button::new(title(text, 12.))
        .frame(true)
        .frame_when_inactive(false)
        .min_size(vec2(width, HEADER_BUTTON_HEIGHT))
}

pub(crate) fn control_group(ui: &mut Ui, contents: impl FnOnce(&mut Ui)) -> egui::Response {
    egui::Frame::new()
        .fill(ui.visuals().window_fill())
        .stroke(ui.visuals().window_stroke)
        .inner_margin(2)
        .corner_radius(8)
        .show(ui, |ui| {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 2.;
                contents(ui);
            });
        })
        .response
}

pub(crate) fn control_row_height(ui: &Ui) -> f32 {
    let button = ui.text_style_height(&TextStyle::Button) + 2. * ui.spacing().button_padding.y;
    button.max(ui.spacing().interact_size.y)
}

pub(crate) fn control_row<R>(ui: &mut Ui, contents: impl FnOnce(&mut Ui) -> R) -> egui::InnerResponse<R> {
    control_row_with_min_height(ui, 0., contents)
}

pub(crate) fn control_row_with_min_height<R>(
    ui: &mut Ui,
    min_height: f32,
    contents: impl FnOnce(&mut Ui) -> R,
) -> egui::InnerResponse<R> {
    let height = control_row_height(ui).max(min_height);
    let layout = if ui.layout().prefer_right_to_left() {
        Layout::right_to_left(Align::Center)
    } else {
        Layout::left_to_right(Align::Center)
    }.with_main_wrap(true);
    // Reserve the button height before a label or checkbox takes its position.
    ui.allocate_ui_with_layout(vec2(ui.available_size_before_wrap().x, height), layout, |ui| {
        // Combo boxes start their own horizontal row at this height.
        ui.spacing_mut().interact_size.y = height;
        contents(ui)
    })
}

pub(crate) fn studio_type(ui: &mut Ui) {
    for (role, name, size) in [
        (TextStyle::Small, "studio", 11.5),
        (TextStyle::Body, "studio", 14.),
        (TextStyle::Button, "studio", 14.),
        (TextStyle::Heading, "studio-bold", 24.),
    ] {
        ui.style_mut()
            .text_styles
            .insert(role, FontId::new(size, egui::FontFamily::Name(name.into())));
    }
    if ui.visuals().dark_mode {
        let visuals = ui.visuals_mut();
        visuals.window_fill = rgb(16, 39, 45);
        visuals.window_stroke = Stroke::new(1_f32, rgb(43, 72, 77));
        visuals.selection.bg_fill = rgb(24, 64, 68);
        visuals.faint_bg_color = rgb(21, 49, 56);
    }
}

pub(crate) fn title_font(size: f32) -> FontId {
    FontId::new(size, egui::FontFamily::Name("studio-bold".into()))
}

pub(crate) fn title(text: impl Into<String>, size: f32) -> egui::RichText {
    egui::RichText::new(text).font(title_font(size))
}

pub(crate) fn collapsing_wrapped<R>(
    ui: &mut Ui,
    text: impl Into<egui::WidgetText>,
    add_contents: impl FnOnce(&mut Ui) -> R,
) {
    let text = text.into();
    let id_salt = egui::Id::new(text.text());
    collapsing_wrapped_with_id(ui, id_salt, text, add_contents);
}

pub(crate) fn collapsing_wrapped_with_id<R>(
    ui: &mut Ui,
    id_salt: egui::Id,
    text: impl Into<egui::WidgetText>,
    add_contents: impl FnOnce(&mut Ui) -> R,
) {
    let state = egui::collapsing_header::CollapsingState::load_with_default_open(
        ui.ctx(),
        ui.make_persistent_id(id_salt),
        false,
    );
    let text = text.into().text_style(egui::TextStyle::Button);
    let mut clicked = false;
    let mut header = state.show_header(ui, |ui| {
        clicked = ui
            .add(egui::Label::new(text).wrap().sense(egui::Sense::click()))
            .clicked();
    });
    if clicked {
        header.toggle();
    }
    let _ = header.body(add_contents);
}

pub(crate) fn configure(ctx: &egui::Context) {
    ctx.options_mut(|options| options.zoom_with_keyboard = false);
    ctx.style_mut(|style| {
        style.visuals = visuals(false);
        for (role, size) in [
            (TextStyle::Small, 13.),
            (TextStyle::Body, 16.),
            (TextStyle::Button, 16.),
            (TextStyle::Heading, 24.),
        ] {
            style.text_styles.insert(role, FontId::proportional(size));
        }
        style.spacing.item_spacing = vec2(10., 8.);
        style.spacing.button_padding = vec2(12., 7.);
    });
}

fn visuals(light: bool) -> egui::Visuals {
    let mut palette = if light {
        egui::Visuals::light()
    } else {
        egui::Visuals::dark()
    };
    let (ink, muted, background, card, control, hover, selected, line, accent, link, error) =
        if light {
            (
                rgb(28, 54, 56),
                rgb(66, 96, 94),
                rgb(237, 244, 240),
                Color32::WHITE,
                rgb(223, 236, 230),
                rgb(201, 225, 214),
                rgb(201, 236, 224),
                rgb(172, 199, 189),
                rgb(0, 103, 89),
                rgb(0, 92, 133),
                rgb(162, 41, 54),
            )
        } else {
            (
                INK,
                MUTED,
                rgb(10, 27, 32),
                SURFACE,
                rgb(29, 57, 64),
                rgb(39, 76, 78),
                rgb(23, 75, 73),
                rgb(50, 79, 84),
                ACCENT,
                rgb(132, 205, 255),
                Color32::LIGHT_RED,
            )
        };
    palette.override_text_color = Some(ink);
    palette.weak_text_color = Some(muted);
    palette.panel_fill = background;
    palette.window_fill = card;
    palette.window_stroke = Stroke::new(1_f32, line);
    palette.extreme_bg_color = if light {
        Color32::WHITE
    } else {
        rgb(9, 22, 27)
    };
    palette.faint_bg_color = if light {
        rgb(245, 249, 247)
    } else {
        rgb(18, 38, 44)
    };
    palette.hyperlink_color = link;
    palette.error_fg_color = error;
    palette.selection.bg_fill = selected;
    palette.selection.stroke = Stroke::new(1_f32, accent);
    palette.widgets.noninteractive.bg_stroke = Stroke::new(1_f32, line);
    for (widget, fill) in [
        (&mut palette.widgets.inactive, control),
        (&mut palette.widgets.hovered, hover),
        (&mut palette.widgets.active, selected),
        (&mut palette.widgets.open, control),
    ] {
        widget.bg_fill = fill;
        widget.weak_bg_fill = fill;
        widget.bg_stroke = Stroke::new(1_f32, line);
        widget.corner_radius = egui::CornerRadius::same(7);
    }
    palette
}

pub(crate) fn accent(ui: &Ui) -> Color32 {
    if ui.visuals().dark_mode {
        ACCENT
    } else {
        rgb(0, 103, 89)
    }
}

pub(crate) fn primary(ui: &Ui, text: &str) -> egui::Button<'static> {
    let ink = if ui.visuals().dark_mode {
        BG
    } else {
        Color32::WHITE
    };
    egui::Button::new(egui::RichText::new(text.to_owned()).strong().color(ink))
        .fill(accent(ui))
        .min_size(vec2(145., PRIMARY_BUTTON_HEIGHT))
}

pub(crate) fn aquarium_controls(ui: &mut Ui) {
    if !ui.visuals().dark_mode {
        ui.visuals_mut().clone_from(&visuals(false));
    }
}

pub(crate) fn card(ui: &Ui) -> egui::Frame {
    egui::Frame::new()
        .fill(ui.visuals().window_fill())
        .stroke(ui.visuals().window_stroke)
        .corner_radius(12)
        .inner_margin(14)
}

const fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}
