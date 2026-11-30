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
