use super::{image_crop, take_line};
use bevy_egui::egui::{self, Color32, TextureHandle, vec2};
use guppy_garden::{
    Sex,
    lineage::Strain,
    localization::{pick, text as tr},
};
use serde::Deserialize;
use std::sync::LazyLock;

type Point = [u16; 2];

/// Pixels from the upper left of the crop. Each fin starts at its insertion,
/// then follows the rear edge, peak and leading edge. The tail shares the joint.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
pub(crate) struct Landmarks {
    pub mouth: Point,
    pub joint: Point,
    pub body: [Point; 2],
    pub head: [Point; 3],
    pub peduncle: [Point; 2],
    pub tail: [Point; 3],
    // Four intermediate ray tips above and below the middle landmark.
    pub tail_rim: Option<[Point; 8]>,
    pub dorsal: [Point; 4],
    pub anal: [Point; 4],
    pub pectoral: [Point; 4],
    pub pelvic: [Point; 4],
}

#[derive(Deserialize)]
struct Photo {
    title: String,
    caption: String,
    source: String,
    origin: Option<String>,
    rect: [u16; 4],
    strain: Option<Strain>,
    landmarks: Option<Landmarks>,
}

#[derive(Deserialize)]
struct Album {
    id: String,
    nav: String,
    title: String,
    intro: String,
    #[serde(default)]
    compare_sire: bool,
    photos: Vec<Photo>,
}

static ALBUMS: LazyLock<Vec<Album>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../assets/field_guide/gallery.json"))
        .expect("bundled guppy photo catalogue")
});

impl Album {
    fn plate(&self) -> &'static [u8] {
        macro_rules! plates {
            ($($name:literal),+) => { match self.id.as_str() {
                $($name => include_bytes!(concat!("../../assets/field_guide/", $name, ".png")),)+
                "arowana-fins" => include_bytes!("../../assets/field_guide/arowana-fins.jpg"),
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
}

#[derive(Default)]
pub(super) struct Gallery {
    album: usize,
    photo: usize,
    enlarged: bool,
    // Keep only the current album's texture on WebGL.
    texture: Option<(usize, TextureHandle)>,
}

pub(super) fn model_photo(target: super::BreederChoice) -> Option<super::EditorPhoto> {
    for (album, group) in ALBUMS.iter().enumerate() {
        for photo in 0..group.photos.len() {
            let item = Gallery { album, photo, ..Default::default() };
            if item.editor_target() == Some(target) {
                return item.editor_photo();
            }
        }
    }
    None
}

impl Gallery {
    pub(super) fn open(&mut self, id: &str, photo: usize) {
        if let Some(album) = ALBUMS.iter().position(|group| group.id == id) {
            self.album = album;
            self.photo = photo.min(ALBUMS[album].photos.len() - 1);
        }
    }

    pub(super) fn aquarium_stock(&self) -> Option<Strain> {
        ALBUMS[self.album].photos[self.photo].strain
    }

    pub(super) fn editor_target(&self) -> Option<super::BreederChoice> {
        let stock = self.aquarium_stock()?;
        // Plate 1 of Gulfstream explicitly identifies the lower fish as the founder dam.
        let dam = ALBUMS[self.album].id == "gulfstream" && stock == Strain::MoscowBlue;
        Some((stock, if dam { Sex::Dam } else { Sex::Sire }))
    }

    pub(super) fn editor_photo(&self) -> Option<super::EditorPhoto> {
        let album = &ALBUMS[self.album];
        let photo = &album.photos[self.photo];
        let [x, y, w, h] = photo.rect.map(u32::from);
        let plate = image::load_from_memory(album.plate()).ok()?;
        Some(super::EditorPhoto {
            image: plate.crop_imm(x, y, w, h).into_rgb8(),
            landmarks: photo.landmarks,
        })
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
        let plate = image::load_from_memory(album.plate())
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
                .height(440.)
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
        let title = |ui: &mut egui::Ui| {
            ui.weak(guppy_garden::localized_format!(
                "Снимок {} из {}",
                "Photo {} of {}",
                self.photo + 1,
                album.photos.len()
            ));
            ui.strong(tr(&photo.title));
        };
        let caption = |ui: &mut egui::Ui| {
            title(ui);
            ui.label(tr(&photo.caption));
            match &photo.origin {
                Some(file) => ui.weak(format!("{} · {file}", tr(&photo.source))),
                None => ui.weak(tr(&photo.source)),
            };
            photo.strain.and_then(|strain| take_line(ui, strain))
        };
        let result = if let Some(strain) = photo.strain.filter(|_| album.compare_sire) {
            title(ui);
            fin_comparison(ui, photo, &plate, strain, self.enlarged)
        } else if ui.available_width() >= 670. && !self.enlarged {
            ui.columns(2, |cols| {
                let width = cols[0].available_width();
                cols[0].add(image_crop(&plate, photo.rect, vec2(width, 275.)));
                caption(&mut cols[1])
            })
        } else {
            let height = if self.enlarged { 560. } else { 245. };
            ui.add(image_crop(
                &plate,
                photo.rect,
                vec2(ui.available_width(), height),
            ));
            caption(ui)
        };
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

fn fin_comparison(
    ui: &mut egui::Ui,
    photo: &Photo,
    plate: &TextureHandle,
    strain: Strain,
    enlarged: bool,
) -> Option<super::BreederChoice> {
    let height = if enlarged { 560. } else { 275. };
    let photograph = |ui: &mut egui::Ui| {
        let credit = ui.strong(tr(&photo.source));
        if let Some(file) = &photo.origin {
            credit.on_hover_text(file);
        }
        ui.add(image_crop(plate, photo.rect, vec2(ui.available_width(), height)));
    };
    let portrait = |ui: &mut egui::Ui, sex, limit| {
        let look = crate::atlas_models::stock(strain, sex);
        super::video_strains::portrait(ui, sex, look, limit);
    };
    let sire = |ui: &mut egui::Ui| {
        ui.strong(pick("Игровой самец", "In-game male"));
        portrait(ui, Sex::Sire, height);
    };
    if ui.available_width() >= 360. && !enlarged {
        ui.columns(2, |columns| {
            photograph(&mut columns[0]);
            sire(&mut columns[1]);
        });
    } else {
        photograph(ui);
        sire(ui);
    }
    ui.label(tr(&photo.caption));
    let choice = take_line(ui, strain);
    crate::appearance::collapsing_wrapped(ui, pick("Игровая самка", "In-game female"), |ui| {
        portrait(ui, Sex::Dam, 170.);
    });
    choice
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
        assert_eq!(visited.len(), 69);
        for position in visited.into_iter().rev() {
            assert_eq!((gallery.album, gallery.photo), position);
            gallery.step(false);
        }
    }
}
