use super::{BreedingRoom, FishId, LineSession, Ui, egui, small};
use guppy_garden::{
    breeding_room::{FishFile, FishImage},
    localization::pick,
};

mod files;

pub(super) struct RoeUi {
    owner: String,
    preview: Option<FishFile>,
    preview_image: Option<egui::TextureHandle>,
    #[cfg(target_arch = "wasm32")]
    read: Option<files::PendingRead>,
}

impl RoeUi {
    pub(super) fn new(owner: Option<&str>) -> Self {
        Self {
            owner: owner.unwrap_or_default().into(),
            preview: None,
            preview_image: None,
            #[cfg(target_arch = "wasm32")]
            read: None,
        }
    }
}

impl LineSession {
    pub(super) fn roe_controls(&mut self, ui: &mut Ui) {
        self.roe_file_picker(ui);
        self.fish_file_preview(ui);
        let mut received = self.book.fsh_imports().rev().peekable();
        if received.peek().is_some() {
            ui.collapsing(
                pick("Полученные гуппи", "Received guppies"),
                |ui| {
                    for id in received {
                        if ui.link(self.book.name(id)).clicked() {
                            self.focus = Some(id);
                        }
                    }
                },
            );
        }
        if !self.book.roe_imports().is_empty() {
            ui.strong(pick("Полученная икра", "Received roe"));
        }
        for source in self.book.roe_imports().iter().rev() {
            let ids = source.ids();
            let title = guppy_garden::localized_format!(
                "{} · {} · мальков: {}",
                "{} · {} · {} fry",
                source.owner(),
                source.family(),
                ids.len()
            );
            egui::CollapsingHeader::new(title)
                .id_salt(("roe-import", ids.start))
                .show(ui, |ui| {
                    for id in ids {
                        if ui.link(self.book.name(id)).clicked() {
                            self.focus = Some(id);
                        }
                    }
                });
        }
    }

    fn fish_file_preview(&mut self, ui: &mut Ui) {
        let Some(packet) = &self.roe.preview else {
            return;
        };
        let can_import = match packet {
            FishFile::Roe(packet) => {
                ui.label(guppy_garden::localized_format!(
                    "{} · семья «{}» · мальков: {}",
                    "{} · family “{}” · {} fry",
                    packet.owner(),
                    packet.family(),
                    packet.count()
                ));
                true
            }
            FishFile::Fsh(packet) => {
                ui.label(guppy_garden::localized_format!(
                    "Рыба Guppy Garden · {}",
                    "Guppy Garden fish · {}",
                    packet.name()
                ));
                if self.roe.preview_image.is_none()
                    && let Ok(Some(image)) = packet.image()
                {
                    self.roe.preview_image = Some(load_image(ui, &image));
                }
                true
            }
            FishFile::LegacyFsh(packet) => {
                let [width, height] = packet.image().size();
                ui.label(guppy_garden::localized_format!(
                    "Рыба El-Fish · {} · {width} × {height}",
                    "El-Fish fish · {} · {width} × {height}",
                    packet.name()
                ));
                if self.roe.preview_image.is_none() {
                    self.roe.preview_image = Some(load_image(ui, packet.image()));
                }
                false
            }
            FishFile::LegacyRoe(packet) => {
                let author = if packet.author().is_empty() {
                    "—"
                } else {
                    packet.author()
                };
                ui.label(guppy_garden::localized_format!(
                    "Икра El-Fish · автор: {author} · масштаб: {}",
                    "El-Fish roe · author: {author} · scale: {}",
                    packet.scale()
                ));
                if packet.sterile() {
                    ui.label(pick("Стерильная рыба", "Sterile fish"));
                }
                false
            }
        };
        if let Some(texture) = &self.roe.preview_image {
            ui.add(egui::Image::from_texture(texture).max_width(ui.available_width().min(384.)));
        }
        if !can_import {
            small(
                ui,
                pick(
                    "Просмотр оригинала El-Fish",
                    "Preview of the original El-Fish file",
                ),
            );
        }
        ui.horizontal_wrapped(|ui| {
            if can_import
                && ui
                    .button(pick("Добавить в питомник", "Add to nursery"))
                    .clicked()
            {
                self.confirm_roe();
            }
            if ui.button(pick("Закрыть", "Close")).clicked() {
                self.clear_file_preview();
            }
        });
    }

    fn roe_owner(&mut self, ui: &mut Ui) {
        crate::appearance::control_row(ui, |ui| {
            let label = ui.label(pick("Имя отправителя", "Sender name"));
            let field = ui
                .add(
                    egui::TextEdit::singleline(&mut self.roe.owner)
                        .hint_text(pick("Имя или псевдоним", "Name or nickname"))
                        .char_limit(BreedingRoom::OWNER_NAME_LIMIT)
                        .desired_width(185.),
                )
                .labelled_by(label.id);
            let changed = self.roe.owner != self.book.nursery_owner().unwrap_or_default();
            let enter = field.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter));
            if ui
                .add_enabled(
                    changed,
                    egui::Button::new(pick("Сохранить имя", "Save name")),
                )
                .clicked()
                || (changed && enter)
            {
                let result = self
                    .book
                    .set_nursery_owner(&self.roe.owner)
                    .map_err(|error| error.message());
                if self.update(result) {
                    self.roe.owner = self.book.nursery_owner().unwrap_or_default().into();
                }
            }
        });
    }

    pub(super) fn preview_roe(&mut self, bytes: &[u8]) {
        self.clear_file_preview();
        match FishFile::decode(bytes) {
            Ok(file) => {
                self.roe.preview = Some(file);
                self.feedback.clear();
            }
            Err(error) => self.feedback = error.message().into(),
        }
    }

    pub(super) fn confirm_roe(&mut self) {
        let slot = self.file.as_ref();
        let screensaver = self.screensaver;
        let save = |book: &BreedingRoom| match slot {
            Some(slot) => crate::storage::save_lines(slot, book, screensaver),
            None => Ok(()),
        };
        if let Some(FishFile::Fsh(file)) = &self.roe.preview {
            match self.book.import_fsh_and_save(file, save) {
                Ok(id) => {
                    self.clear_file_preview();
                    self.focus = Some(id);
                    let name = self.book.name(id);
                    self.feedback = guppy_garden::localized_format!(
                        "Добавлена рыба · {name}",
                        "Fish added · {name}"
                    );
                }
                Err(error) => self.roe_file_error(error),
            }
            return;
        }
        let Some(FishFile::Roe(file)) = &self.roe.preview else {
            return;
        };
        match self.book.import_roe_and_save(file, save) {
            Ok(ids) => {
                self.clear_file_preview();
                if self.file.is_some() {
                    self.notice.clear();
                }
                self.feedback = guppy_garden::localized_format!(
                    "Добавлено мальков: {}.",
                    "Fry added: {}.",
                    ids.len()
                );
            }
            Err(error) => self.roe_file_error(error),
        }
    }

    fn clear_file_preview(&mut self) {
        self.roe.preview = None;
        self.roe.preview_image = None;
    }

    pub(super) fn fsh_export(&mut self, ui: &mut Ui, id: FishId) {
        if self.is_variation_preview() || !self.book.can_export_fsh(id) {
            return;
        }
        if ui
            .button(pick("Экспорт рыбы (.fsh)", "Export fish (.fsh)"))
            .clicked()
        {
            match self.book.export_fsh(id).and_then(|packet| packet.encode()) {
                Ok(bytes) => self.save_fish_file(&format!("guppy-garden-fish-{id}.fsh"), &bytes),
                Err(error) => self.feedback = error.message().into(),
            }
        }
    }

    pub(super) fn fsh_picture(&self, ui: &mut Ui, id: FishId) {
        let key = ui.id().with("fish-file-picture");
        let cached = ui
            .ctx()
            .data(|data| data.get_temp::<(FishId, Option<egui::TextureHandle>)>(key));
        let picture = match cached {
            Some((last, picture)) if last == id => picture,
            _ => {
                let picture = self
                    .book
                    .fsh_snapshot(id)
                    .map(|image| load_image(ui, &image));
                ui.ctx()
                    .data_mut(|data| data.insert_temp(key, (id, picture.clone())));
                picture
            }
        };
        if let Some(texture) = picture {
            ui.collapsing(
                pick("Снимок из файла", "Snapshot from file"),
                |ui| {
                    ui.add(
                        egui::Image::from_texture(&texture)
                            .max_width(ui.available_width().min(384.)),
                    );
                },
            );
        }
    }

    pub(super) fn roe_export(&mut self, ui: &mut Ui, index: usize, marked: usize) {
        if self.is_variation_preview() {
            return;
        }
        let button = ui.button(pick("Экспорт икры (.roe)", "Export roe (.roe)"));
        egui::Popup::menu(&button)
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
            .show(|ui| {
                self.roe_owner(ui);
                let Some(owner) = self.book.nursery_owner() else {
                    return;
                };
                let saved_name = owner == self.roe.owner;
                let marked_only = if ui
                    .add_enabled(
                        saved_name,
                        egui::Button::new(pick("Весь выводок", "Entire brood")),
                    )
                    .clicked()
                {
                    false
                } else if marked != 0
                    && ui
                        .add_enabled(
                            saved_name,
                            egui::Button::new(pick("Только отмеченные", "Marked fry only")),
                        )
                        .clicked()
                {
                    true
                } else {
                    return;
                };
                ui.close();
                let suffix = if marked_only { "-marked" } else { "" };
                let name = format!("guppy-garden-brood-{}{suffix}.roe", index + 1);
                match self
                    .book
                    .export_roe(index, marked_only)
                    .and_then(|packet| packet.encode())
                {
                    Ok(bytes) => self.save_fish_file(&name, &bytes),
                    Err(error) => self.feedback = error.message().into(),
                }
            });
    }

    fn save_fish_file(&mut self, name: &str, bytes: &[u8]) {
        if self.is_variation_preview() {
            return;
        }
        match files::save(name, bytes) {
            Ok(Some(label)) => {
                self.feedback =
                    guppy_garden::localized_format!("Экспорт · {label}", "Export · {label}");
            }
            Ok(None) => {}
            Err(error) => self.roe_file_error(error),
        }
    }

    fn roe_file_error(&mut self, error: impl std::fmt::Display) {
        self.feedback = guppy_garden::localized_format!(
            "Ошибка загрузки или записи файла · {error}",
            "Load or save error · {error}"
        );
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn roe_file_picker(&mut self, ui: &mut Ui) {
        #[cfg(windows)]
        if ui
            .button(pick("Открыть файл (.fsh, .roe)", "Open file (.fsh, .roe)"))
            .clicked()
        {
            match files::choose() {
                Ok(Some(path)) => self.read_roe_file(&path),
                Ok(None) => {}
                Err(error) => self.roe_file_error(error),
            }
        }
        #[cfg(not(windows))]
        small(
            ui,
            pick(
                "Перетащите файл .fsh или .roe сюда.",
                "Drop a .fsh or .roe file here.",
            ),
        );
        if let Some(path) = ui.input(|input| {
            input
                .raw
                .dropped_files
                .iter()
                .filter_map(|file| file.path.as_ref())
                .find(|path| {
                    path.extension()
                        .and_then(|ext| ext.to_str())
                        .is_some_and(FishFile::accepts_extension)
                })
                .cloned()
        }) {
            self.read_roe_file(&path);
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn read_roe_file(&mut self, path: &std::path::Path) {
        self.clear_file_preview();
        match files::read(path) {
            Ok(bytes) => self.preview_roe(&bytes),
            Err(error) => self.roe_file_error(error),
        }
    }

    #[cfg(target_arch = "wasm32")]
    fn roe_file_picker(&mut self, ui: &mut Ui) {
        if let Some(result) = self.roe.read.as_ref().and_then(files::take_result) {
            self.roe.read = None;
            match result {
                Ok(Some(bytes)) => self.preview_roe(&bytes),
                Ok(None) => {}
                Err(error) => self.roe_file_error(error),
            }
        }
        if ui
            .add_enabled(
                self.roe.read.is_none(),
                egui::Button::new(pick("Открыть файл (.fsh, .roe)", "Open file (.fsh, .roe)")),
            )
            .clicked()
        {
            self.clear_file_preview();
            self.roe.read = Some(files::choose(ui.ctx()));
        }
    }
}

fn load_image(ui: &Ui, image: &FishImage) -> egui::TextureHandle {
    ui.ctx().load_texture(
        "fish-file-preview",
        egui::ColorImage::from_rgba_unmultiplied(image.size(), image.rgba()),
        egui::TextureOptions::NEAREST,
    )
}
