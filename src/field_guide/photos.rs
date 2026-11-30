use super::{image_crop, take_line};
use bevy_egui::egui::{self, Color32, TextureHandle, vec2};
use guppy_garden::lineage::Strain;
use guppy_garden::localization::text as tr;
use serde::Deserialize;
use std::sync::LazyLock;

#[derive(Deserialize)]
struct Photo {
    title: String,
    caption: String,
    source: String,
    origin: Option<String>,
    rect: [u16; 4],
}

#[derive(Deserialize)]
struct Album {
    id: String,
    nav: String,
    title: String,
    intro: String,
    photos: Vec<Photo>,
}

static ALBUMS: LazyLock<Vec<Album>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../assets/field_guide/gallery.json"))
        .expect("bundled guppy photo catalogue")
});

impl Album {
    fn png(&self) -> &'static [u8] {
        macro_rules! plates {
            ($($name:literal),+) => { match self.id.as_str() {
                $($name => include_bytes!(concat!("../../assets/field_guide/", $name, ".png")),)+
                _ => unreachable!("missing plate for {}", self.id),
            } }
        }
        plates!(
            "gulfstream",
            "flamenco",
            "branches",
            "background",
            "fins",
            "species",
            "drawings",
            "colortables",
            "breeding",
            "palette",
            "equipment",
            "aquascapes"
        )
    }

    fn strain(&self, photo: usize) -> Option<Strain> {
        use Strain::*;
        Some(match (self.id.as_str(), photo) {
            ("gulfstream", 0) => MoscowBlue,
            ("gulfstream", 1) => YellowPearl,
            ("gulfstream", 3) => Marlboro,
            ("flamenco", 0) => Flamenco,
            ("flamenco", 1) => GreenDelta,
            ("background", 0) => PearlLemon,
            ("background", 1) => PearlGold,
            ("background", 2) => PearlGrey,
            ("fins", 1) => Carnation,
            _ => return None,
        })
    }
}

#[derive(Default)]
pub(super) struct Gallery {
    album: usize,
    photo: usize,
    enlarged: bool,
    // Dropping the previous texture keeps browsing all 64 pictures bounded on WebGL.
    texture: Option<(usize, TextureHandle)>,
}

impl Gallery {
    pub(super) fn open(&mut self, id: &str, photo: usize) {
        if let Some(album) = ALBUMS.iter().position(|group| group.id == id) {
            self.album = album;
            self.photo = photo.min(ALBUMS[album].photos.len() - 1);
        }
    }

    fn step(&mut self, forward: bool) {
        if forward {
            if self.photo + 1 < ALBUMS[self.album].photos.len() {
                self.photo += 1;
            } else if self.album + 1 < ALBUMS.len() {
                self.album += 1;
                self.photo = 0;
            }
        } else if self.photo > 0 {
            self.photo -= 1;
        } else if self.album > 0 {
            self.album -= 1;
            self.photo = ALBUMS[self.album].photos.len() - 1;
        }
    }

    fn texture(&mut self, ctx: &egui::Context) -> TextureHandle {
        if let Some((album, texture)) = &self.texture
            && *album == self.album
        {
            return texture.clone();
        }
        let album = &ALBUMS[self.album];
        let plate = image::load_from_memory_with_format(album.png(), image::ImageFormat::Png)
            .expect("bundled photo plate")
            .into_rgb8();
        let image = egui::ColorImage::from_rgb(
            [plate.width() as usize, plate.height() as usize],
            plate.as_raw(),
        );
        let texture = ctx.load_texture(
            format!("guppy-photo-{}", album.id),
            image,
            egui::TextureOptions::LINEAR,
        );
        self.texture = Some((self.album, texture.clone()));
        texture
    }

    pub(super) fn show(&mut self, ui: &mut egui::Ui, controls: &mut egui::Ui) -> Option<super::BreederChoice> {
        let old_album = self.album;
        controls.vertical(|ui| {
            ui.label(tr("Раздел"));
            egui::ComboBox::from_id_salt("photo-album")
                .width(ui.available_width())
                .truncate()
                .selected_text(tr(&ALBUMS[self.album].nav))
                .show_ui(ui, |ui| {
                    for (i, album) in ALBUMS.iter().enumerate() {
                        ui.selectable_value(&mut self.album, i, tr(&album.nav));
                    }
                });
        });
        if self.album != old_album {
            self.photo = 0;
        }
        let offset: usize = ALBUMS[..self.album].iter().map(|album| album.photos.len()).sum();
        let total = ALBUMS.iter().map(|album| album.photos.len()).sum();
        let current = offset + self.photo;
        let mut position = current;
        super::panels::pager(controls, &mut position, total, |_, _| {});
        if position != current { self.step(position > current); }
        controls.toggle_value(&mut self.enlarged, tr("Увеличить"));
        let album = &ALBUMS[self.album];
        let photo = &album.photos[self.photo];
        ui.add_space(6.);
        ui.heading(tr(&album.title));
        ui.label(tr(&album.intro));
        ui.add_space(5.);
        let plate = self.texture(ui.ctx());
        let mut result = None;
        let mut caption = |ui: &mut egui::Ui| {
            ui.weak(guppy_garden::localized_format!(
                "Снимок {} из {}",
                "Photo {} of {}",
                self.photo + 1,
                album.photos.len()
            ));
            ui.strong(tr(&photo.title));
            ui.label(tr(&photo.caption));
            match &photo.origin {
                Some(file) => ui.weak(format!("{} · {file}", tr(&photo.source))),
                None => ui.weak(tr(&photo.source)),
            };
            if let Some(strain) = album.strain(self.photo) {
                result = take_line(ui, strain);
            }
        };
        if ui.available_width() >= 670. && !self.enlarged {
            ui.columns(2, |cols| {
                let width = cols[0].available_width();
                cols[0].add(image_crop(&plate, photo.rect, vec2(width, 275.)));
                caption(&mut cols[1]);
            });
        } else {
            let height = if self.enlarged { 560. } else { 245. };
            ui.add(image_crop(
                &plate,
                photo.rect,
                vec2(ui.available_width(), height),
            ));
            caption(ui);
        }
        ui.add_space(6.);
        egui::ScrollArea::horizontal()
            .id_salt(("photo-filmstrip", self.album))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    for (i, item) in album.photos.iter().enumerate() {
                        let thumbnail = image_crop(&plate, item.rect, vec2(70., 47.));
                        let button = egui::Button::image(thumbnail)
                            .selected(i == self.photo)
                            .fill(if i == self.photo {
                                ui.visuals().selection.bg_fill
                            } else {
                                Color32::TRANSPARENT
                            });
                        if ui.add(button).on_hover_text(tr(&item.title)).clicked() {
                            self.photo = i;
                        }
                    }
                });
            });
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn next_and_previous_reach_every_labelled_crop_across_album_boundaries() {
        let ctx = egui::Context::default();
        let mut gallery = Gallery::default();
        let mut visited = Vec::new();
        loop {
            let plate = gallery.texture(&ctx);
            let [x, y, w, h] = ALBUMS[gallery.album].photos[gallery.photo]
                .rect
                .map(usize::from);
            assert!(x + w <= plate.size()[0] && y + h <= plate.size()[1]);
            visited.push((gallery.album, gallery.photo));
            gallery.step(true);
            if visited.last() == Some(&(gallery.album, gallery.photo)) {
                break;
            }
        }
        assert_eq!(visited.len(), 64);
        for position in visited.into_iter().rev() {
            assert_eq!((gallery.album, gallery.photo), position);
            gallery.step(false);
        }
    }
}
