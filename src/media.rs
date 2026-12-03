use crate::egui;

pub(crate) mod fish_keeping_tips;

pub(crate) fn clip(ui: &mut egui::Ui, series: &str, second: u16, label: &str, subject: &str) {
    if ui.link(label).clicked() {
        open(
            ui,
            &format!("media/{series}/{second}.mp4"),
            &format!("{subject} · {}:{:02}", second / 60, second % 60),
        );
    }
}

pub(crate) fn publication(ui: &mut egui::Ui, file: &str, label: &str, subject: &str) {
    if ui.link(label).clicked() {
        open(ui, &format!("media/readings/{file}"), subject);
    }
}

pub(crate) fn reference(ui: &mut egui::Ui, path: &str, label: &str) {
    if ui.link(label).clicked() {
        open_reference(ui, path, label);
    }
}

#[cfg(any(test, not(target_arch = "wasm32")))]
fn published_reference(path: &str) -> std::borrow::Cow<'_, str> {
    if path.starts_with("https://") {
        path.into()
    } else {
        format!("https://nl0bp.github.io/GuppyGarden/{path}").into()
    }
}

#[cfg(test)]
fn open_reference(ui: &egui::Ui, path: &str, _: &str) {
    ui.ctx()
        .open_url(egui::OpenUrl::new_tab(published_reference(path)));
}

#[cfg(all(not(test), target_arch = "wasm32"))]
fn open_reference(ui: &egui::Ui, path: &str, title: &str) {
    if path.starts_with("https://") {
        if let Some(window) = web_sys::window() {
            let _ = window.open_with_url_and_target_and_features(path, "_blank", "noopener");
        }
    } else {
        open(ui, path, title);
    }
}

#[cfg(all(not(test), not(target_arch = "wasm32")))]
fn open_reference(_: &egui::Ui, path: &str, _: &str) {
    open_native_reference(&published_reference(path));
}

#[cfg(all(not(test), target_os = "windows"))]
fn open_native_reference(url: &str) {
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL};

    let target: Vec<_> = url.encode_utf16().chain([0]).collect();
    // The UTF-16 URL is null terminated and lives through the call.
    let status = unsafe {
        ShellExecuteW(
            null_mut(),
            null(),
            target.as_ptr(),
            null(),
            null(),
            SW_SHOWNORMAL,
        )
    } as isize;
    if status <= 32 {
        eprintln!("Could not open reference link (ShellExecuteW status {status})");
    }
}

#[cfg(all(not(test), not(any(target_os = "windows", target_arch = "wasm32"))))]
fn open_native_reference(url: &str) {
    let opener = if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    match std::process::Command::new(opener).arg(url).spawn() {
        Ok(mut child) => {
            std::thread::spawn(move || {
                if let Err(error) = child.wait() {
                    eprintln!("Could not wait for reference link opener: {error}");
                }
            });
        }
        Err(error) => eprintln!("Could not open reference link: {error}"),
    }
}

#[cfg(target_arch = "wasm32")]
fn open(_: &egui::Ui, path: &str, title: &str) {
    use wasm_bindgen::prelude::*;
    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_namespace = window, js_name = showGuppyResource)]
        fn show_resource(path: &str, title: &str);
    }
    show_resource(path, title);
}

#[cfg(not(target_arch = "wasm32"))]
fn open(ui: &egui::Ui, path: &str, _: &str) {
    let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("web")
        .join(path);
    let path = file.to_string_lossy().replace('\\', "/");
    ui.ctx().open_url(egui::OpenUrl::new_tab(format!(
        "file:///{}",
        path.trim_start_matches('/')
    )));
}
