use bevy_egui::egui::{
    self, Color32, ColorImage, Id, Rect, TextureHandle, TextureOptions, pos2, vec2,
};
use guppy_garden::{Sex, lineage::Strain, localization::pick};
use std::{collections::BTreeMap, sync::OnceLock};

type Index = BTreeMap<String, BTreeMap<u16, [usize; 2]>>;
const FRAMES: &[u8] = include_bytes!("../../assets/field_guide/reference-frames.bin");

fn index() -> &'static Index {
    static INDEX: OnceLock<Index> = OnceLock::new();
    INDEX.get_or_init(|| {
        serde_json::from_str(include_str!(
            "../../assets/field_guide/reference-frames.json"
        ))
        .expect("bundled video still index")
    })
}

pub(super) struct Reference<'a> {
    source: &'a str,
    second: u16,
    label: &'a str,
    crop: Option<[u16; 4]>,
}

impl<'a> Reference<'a> {
    pub(super) fn shot(source: &'a str, second: u16) -> Self {
        Self {
            source,
            second,
            label: pick("Кадр из видео", "Video still"),
            crop: None,
        }
    }

    pub(super) fn chart(source: &'a str, second: u16, crop: Option<[u16; 4]>) -> Self {
        Self {
            source,
            second,
            crop,
            label: if crop.is_some() {
                pick("Рыбка на таблице из видео", "Fish on the video chart")
            } else {
                pick("Таблица из видео", "Chart from the video")
            },
        }
    }

    fn frame(&self) -> Option<(usize, &'static [u8])> {
        let &[start, end] = index().get(self.source)?.get(&self.second)?;
        Some((start, FRAMES.get(start..end)?))
    }

    fn uv(&self) -> Rect {
        self.crop.map_or(
            Rect::from_min_max(pos2(0., 0.), pos2(1., 1.)),
            |[x0, y0, x1, y1]| {
                Rect::from_min_max(
                    pos2(f32::from(x0) / 400., f32::from(y0) / 225.),
                    pos2(f32::from(x1) / 400., f32::from(y1) / 225.),
                )
            },
        )
    }

    pub(super) fn editor_photo(&self) -> Option<image::RgbImage> {
        let (_, bytes) = self.frame()?;
        let frame = image::load_from_memory_with_format(bytes, image::ImageFormat::Jpeg).ok()?;
        if self.crop.is_none() {
            return Some(frame.into_rgb8());
        }
        let uv = self.uv();
        let x = |v: f32| (v * frame.width() as f32).round() as u32;
        let y = |v: f32| (v * frame.height() as f32).round() as u32;
        let (left, top) = (x(uv.left()), y(uv.top()));
        Some(frame.crop_imm(left, top, x(uv.right()) - left, y(uv.bottom()) - top).into_rgb8())
    }

    pub(super) fn paint(&self, ui: &mut egui::Ui, height: f32) {
        let Some((start, bytes)) = self.frame() else {
            return;
        };
        ui.strong(self.label);
        let size = vec2(ui.available_width(), height);
        let (panel, painter) = ui.allocate_painter(size, egui::Sense::hover());
        if !ui.is_rect_visible(panel.rect) {
            return;
        }
        // Only keep the active reference on the GPU as the player flips through the atlas.
        let ctx = ui.ctx();
        let key = Id::new("atlas-video-reference");
        let texture = ctx
            .data(|d| d.get_temp::<(usize, TextureHandle)>(key))
            .filter(|(offset, _)| *offset == start)
            .map(|(_, texture)| texture)
            .unwrap_or_else(|| {
                let image = image::load_from_memory_with_format(
                    bytes,
                    image::ImageFormat::Jpeg,
                )
                .expect("bundled video still")
                .into_rgb8();
                let pixels = ColorImage::from_rgb(
                    [image.width() as usize, image.height() as usize],
                    image.as_raw(),
                );
                let texture = ctx.load_texture("video still", pixels, TextureOptions::LINEAR);
                ctx.data_mut(|d| d.insert_temp(key, (start, texture.clone())));
                texture
            });
        let uv = self.uv();
        let image = texture.size_vec2() * uv.size();
        let space = (size - vec2(12., 12.)).max(vec2(1., 1.));
        let scale = (space.x / image.x).min(space.y / image.y);
        painter.rect_filled(panel.rect, 3., Color32::from_rgb(13, 23, 29));
        painter.image(
            texture.id(),
            Rect::from_center_size(panel.rect.center(), image * scale),
            uv,
            Color32::WHITE,
        );
    }
}

pub(super) fn compare(
    ui: &mut egui::Ui,
    reference: Reference<'_>,
    model: impl FnOnce(&mut egui::Ui, f32),
) {
    let width = ui.available_width();
    let wide = width >= 685.;
    let height = (width * if wide { 0.27 } else { 0.52 }).clamp(130., 310.);
    let draw_model = |ui: &mut egui::Ui| {
        ui.strong(pick("Игровая модель", "Game model"));
        model(ui, height);
    };
    if wide {
        ui.columns(2, |columns| {
            reference.paint(&mut columns[0], height);
            draw_model(&mut columns[1]);
        });
    } else {
        reference.paint(ui, height);
        ui.add_space(6.);
        draw_model(ui);
    }
}

pub(super) fn pair(ui: &mut egui::Ui, reference: Reference<'_>, strain: Strain) {
    compare(ui, reference, |ui, height| {
        ui.columns(2, |columns| {
            for (column, sex) in columns.iter_mut().zip([Sex::Dam, Sex::Sire]) {
                super::video_strains::preview_fish(column, strain, sex, height);
            }
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_atlas_clip_has_a_bundled_still() {
        let clips: BTreeMap<String, Vec<u16>> =
            serde_json::from_str(include_str!("../../web/media/clips.json")).unwrap();
        for (source, seconds) in clips {
            if matches!(source.as_str(), "BcnC5Hkjads" | "WHAE2P4s5Yo" | "aSx37uRPa7M") {
                continue;
            }
            let frames = &index()[&source];
            for second in seconds {
                let [from, to] = frames[&second];
                let jpeg = &FRAMES[from..to];
                assert!(jpeg.starts_with(&[0xff, 0xd8]) && jpeg.ends_with(&[0xff, 0xd9]));
            }
        }
    }
}
