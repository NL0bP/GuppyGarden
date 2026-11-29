#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

use guppy_garden::localization::text as tr;
mod app;
mod aquarium;
mod birth_scene;
mod experiments;
mod field_guide;
mod fish_art;
mod help;
mod lines_ui;
mod navigation;
mod media;
mod storage;
#[cfg(all(test, not(target_arch = "wasm32")))]
mod ui_tests;

use app::{Nursery, render_app};
#[cfg(not(target_arch = "wasm32"))]
use bevy::window::{MonitorSelection, PrimaryWindow, WindowMode};
use bevy::{prelude::*, window::WindowResolution};
use bevy_egui::{EguiContexts, EguiPlugin, EguiPrimaryContextPass, egui};
use egui::{Color32, RichText, vec2};
#[cfg(target_arch = "wasm32")]
use guppy_garden::localization::Language;
use guppy_garden::localization::with_language;

const BG: Color32 = Color32::from_rgb(13, 28, 35);
const SURFACE: Color32 = Color32::from_rgb(22, 43, 50);
const INK: Color32 = Color32::from_rgb(229, 243, 232);
const MUTED: Color32 = Color32::from_rgb(164, 192, 190);
const ACCENT: Color32 = Color32::from_rgb(135, 224, 192);

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    run(Nursery::open_in(storage::directory().as_deref()));
}

#[cfg(target_arch = "wasm32")]
fn main() {}

#[cfg(target_arch = "wasm32")]
thread_local! {
    static HELP_REQUEST:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};
    static CLOSE_BROOD_AQUARIUM:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = window, js_name = setGuppyFullscreen)]
    fn set_browser_fullscreen(active: bool);
    #[wasm_bindgen(js_namespace = window, js_name = setGuppyLanguage)]
    fn set_browser_language(language: &str);
    #[wasm_bindgen(js_namespace = window, js_name = showGuppyPresentation)]
    fn show_browser_presentation(language: &str);
    #[wasm_bindgen(js_namespace = window, js_name = setGuppyAquariumSound)]
    fn set_browser_aquarium_sound(active: bool);
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn close_brood_aquarium() {
    CLOSE_BROOD_AQUARIUM.set(true);
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn open_help() {
    HELP_REQUEST.set(true);
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn start_browser(writable: bool, code: &str) {
    let language = Language::from_code(code);
    let nursery = with_language(language, || Nursery::open_browser(writable));
    run(nursery);
}

fn run(nursery: Nursery) {
    let title = with_language(nursery.language, || tr("Питомник гуппи").into());
    App::new()
        .insert_resource(nursery)
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title,
                resolution: WindowResolution::new(1080, 820),
                #[cfg(target_arch = "wasm32")]
                canvas: Some("#aquarium".into()),
                #[cfg(target_arch = "wasm32")]
                fit_canvas_to_parent: true,
                ..default()
            }),
            ..default()
        }))
        .add_plugins(EguiPlugin::default())
        .add_systems(Startup, |mut commands: Commands| {
            commands.spawn(Camera2d);
        })
        .add_systems(EguiPrimaryContextPass, screen)
        .run();
}

fn screen(
    mut contexts: EguiContexts,
    mut nursery: ResMut<Nursery>,
    time: Res<Time>,
    mut styled: Local<bool>,
    #[cfg(target_arch = "wasm32")] mut browser_fullscreen: Local<bool>,
    #[cfg(target_arch = "wasm32")] mut compressor_sound: Local<bool>,
    #[cfg(not(target_arch = "wasm32"))] mut window: Single<&mut Window, With<PrimaryWindow>>,
    #[cfg(not(target_arch = "wasm32"))] mut previous_mode: Local<Option<WindowMode>>,
) -> Result {
    let ctx = contexts.ctx_mut()?;
    if !*styled {
        ctx.set_fonts(game_fonts());
        ctx.style_mut(|s| {
            s.visuals = egui::Visuals::dark();
            s.visuals.override_text_color = Some(INK);
            s.visuals.panel_fill = BG;
            s.visuals.widgets.inactive.bg_fill = SURFACE;
            s.visuals.widgets.hovered.bg_fill = Color32::from_rgb(39, 76, 78);
            s.spacing.item_spacing = vec2(10., 7.);
            s.spacing.button_padding = vec2(12., 7.);
        });
        *styled = true;
    }
    let margin = if nursery.lines.fullscreen_aquarium_open() {
        0
    } else {
        18
    };
    egui::CentralPanel::default()
        .frame(egui::Frame::new().fill(BG).inner_margin(margin))
        .show(ctx, |ui| render_app(ui, &mut nursery, time.elapsed_secs()));
    let fullscreen = nursery.lines.fullscreen_aquarium_open();
    #[cfg(target_arch = "wasm32")]
    if fullscreen != *browser_fullscreen {
        *browser_fullscreen = fullscreen;
        set_browser_fullscreen(fullscreen);
    }
    #[cfg(target_arch = "wasm32")]
    {
        let playing = nursery.lines.compressor_playing();
        if playing != *compressor_sound {
            *compressor_sound = playing;
            set_browser_aquarium_sound(playing);
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    match (fullscreen, *previous_mode) {
        (true, None) => {
            *previous_mode = Some(window.mode);
            window.mode = WindowMode::BorderlessFullscreen(MonitorSelection::Current);
        }
        (false, Some(mode)) => {
            window.mode = mode;
            *previous_mode = None;
        }
        _ => {}
    }
    Ok(())
}

fn game_fonts() -> egui::FontDefinitions {
    let mut fonts = egui::FontDefinitions::default();
    // Reuse the bundled monospace font for scientific symbols absent from
    // the primary UI font. Keep regular Cyrillic in the existing typeface.
    fonts
        .families
        .entry(egui::FontFamily::Proportional)
        .or_default()
        .push("Hack".into());
    fonts
}

fn small(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(text).size(13.).color(MUTED));
}

fn tank_click(response: &egui::Response) -> Option<egui::Pos2> {
    if response.clicked_by(egui::PointerButton::Primary) {
        response.interact_pointer_pos()
    } else {
        None
    }
}
