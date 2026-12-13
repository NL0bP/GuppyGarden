#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

use guppy_garden::localization::text as tr;
mod appearance;
mod app;
mod atlas_models;
mod aquarium;
mod birth_scene;
mod experiments;
mod field_guide;
mod fish_art;
mod help;
mod lines_ui;
mod navigation;
mod panels;
mod media;
mod storage;
#[cfg(all(test, not(target_arch = "wasm32")))]
mod ui_tests;

use app::{Nursery, render_app};
#[cfg(not(target_arch = "wasm32"))]
use bevy::window::{MonitorSelection, WindowMode};
use bevy::window::PrimaryWindow;
use bevy::{prelude::*, window::WindowResolution};
use bevy_egui::{
    EguiContextSettings, EguiContexts, EguiPlugin, EguiPrimaryContextPass, PrimaryEguiContext,
    egui, update_ui_size_and_scale_system,
};
use egui::{Color32, RichText};
#[cfg(target_arch = "wasm32")]
use guppy_garden::localization::Language;
use guppy_garden::localization::with_language;

const BG: Color32 = Color32::from_rgb(13, 28, 35);
const SURFACE: Color32 = Color32::from_rgb(22, 43, 50);
const INK: Color32 = Color32::from_rgb(229, 243, 232);
const MUTED: Color32 = Color32::from_rgb(164, 192, 190);
const ACCENT: Color32 = Color32::from_rgb(135, 224, 192);

#[cfg(not(target_arch = "wasm32"))]
fn main() -> std::process::ExitCode {
    use std::process::ExitCode;

    if std::env::args_os().skip(1).any(|arg| arg == "--variation-preview") {
        #[cfg(all(feature = "variation-preview", debug_assertions))]
        {
            run(Nursery::open_variation_preview());
            return ExitCode::SUCCESS;
        }
        #[cfg(not(all(feature = "variation-preview", debug_assertions)))]
        {
            eprintln!("The variation preview requires a Debug build with --features variation-preview.");
            return ExitCode::from(2);
        }
    }
    let mut nursery = Nursery::open_in(storage::directory().as_deref());
    if std::env::args_os().skip(1).any(|arg| arg == "--screensaver") {
        nursery.lines.start_atlas_screensaver();
    }
    run(nursery);
    ExitCode::SUCCESS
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
    #[wasm_bindgen(js_namespace = window, js_name = reloadGuppyPage)]
    fn reload_browser_page();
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
pub fn start_browser(writable: bool, code: &str, screensaver: bool) {
    let language = Language::from_code(code);
    let mut nursery = with_language(language, || Nursery::open_browser(writable));
    if screensaver {
        nursery.lines.start_atlas_screensaver();
    }
    run(nursery);
}

fn run(nursery: Nursery) {
    let title = with_language(nursery.language, || tr("Питомник гуппи").into());
    #[cfg(not(target_arch = "wasm32"))]
    let mode = if nursery.lines.fullscreen_aquarium_open() {
        WindowMode::BorderlessFullscreen(MonitorSelection::Current)
    } else {
        WindowMode::Windowed
    };
    App::new()
        .insert_resource(nursery)
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title,
                resolution: WindowResolution::new(1080, 820),
                #[cfg(not(target_arch = "wasm32"))]
                mode,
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
        .add_systems(PreUpdate, interface_scale.before(update_ui_size_and_scale_system))
        .add_systems(EguiPrimaryContextPass, screen)
        .run();
}

fn interface_scale(
    windows: Query<&Window, With<PrimaryWindow>>,
    mut settings: Query<&mut EguiContextSettings, With<PrimaryEguiContext>>,
    mut nursery: ResMut<Nursery>,
) {
    if let (Ok(window), Ok(mut settings)) = (windows.single(), settings.single_mut()) {
        let percent = nursery.display.effective_zoom(window.width());
        let scale = f32::from(percent) / 100.;
        if settings.scale_factor != scale {
            settings.scale_factor = scale;
        }
        if nursery.zoom_percent != percent {
            nursery.zoom_percent = percent;
        }
    }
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
        appearance::configure(ctx);
        *styled = true;
        // egui installs new font families at the beginning of its next pass.
        ctx.request_repaint();
        return Ok(());
    }
    nursery.display.apply_theme(ctx);
    let margin = if nursery.lines.fullscreen_aquarium_open() {
        0
    } else {
        18
    };
    egui::CentralPanel::default()
        .frame(egui::Frame::new().fill(ctx.style().visuals.panel_fill).inner_margin(margin))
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
            let fullscreen_mode = WindowMode::BorderlessFullscreen(MonitorSelection::Current);
            *previous_mode = Some(if window.mode == fullscreen_mode {
                WindowMode::Windowed
            } else {
                window.mode
            });
            window.mode = fullscreen_mode;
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
    for (name, bytes) in [
        ("studio", include_bytes!("../assets/fonts/open-sans-regular.ttf").as_slice()),
        ("studio-bold", include_bytes!("../assets/fonts/open-sans-bold.ttf").as_slice()),
    ] {
        fonts.font_data.insert(name.into(), egui::FontData::from_static(bytes).into());
        let mut fallback = fonts.families[&egui::FontFamily::Proportional].clone();
        fallback.insert(0, name.to_owned());
        fonts.families.insert(egui::FontFamily::Name(name.into()), fallback);
    }
    fonts
}

fn small(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(text).size(13.).weak());
}

fn tank_click(response: &egui::Response) -> Option<egui::Pos2> {
    if response.clicked_by(egui::PointerButton::Primary) {
        response.interact_pointer_pos()
    } else {
        None
    }
}
