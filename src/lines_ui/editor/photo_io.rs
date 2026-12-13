use crate::egui;
use guppy_garden::localization::pick;
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader, Limits, RgbImage};
use std::{io::Cursor, path::Path};

const MAX_FILE: usize = 16 * 1024 * 1024;
const MAX_EDGE: u32 = 8192;
const MAX_PIXELS: u32 = 24_000_000;
const MAX_DECODED: u64 = 96 * 1024 * 1024;
const PREVIEW_EDGE: u32 = 1600;
type Photo = Result<RgbImage, &'static str>;

fn too_large() -> &'static str {
    pick(
        "Уменьшите фото до 16 МБ, 24 Мп и 8192 пикселей по длинной стороне.",
        "Reduce the photo to 16 MB, 24 MP and 8192 pixels on the longest side.",
    )
}

fn read_error() -> &'static str {
    pick("Не удалось открыть фото.", "Could not open the photo.")
}

fn decode_error(error: image::ImageError) -> &'static str {
    if matches!(error, image::ImageError::Limits(_)) {
        too_large()
    } else {
        pick(
            "Не удалось прочитать фото. Выберите PNG или JPEG.",
            "Could not read the photo. Choose a PNG or JPEG file.",
        )
    }
}

fn decode(bytes: &[u8]) -> Photo {
    if bytes.len() > MAX_FILE {
        return Err(too_large());
    }
    let format = image::guess_format(bytes).map_err(decode_error)?;
    if !matches!(format, ImageFormat::Jpeg | ImageFormat::Png) {
        return Err(pick("Выберите PNG или JPEG.", "Choose a PNG or JPEG file."));
    }
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_EDGE);
    limits.max_image_height = Some(MAX_EDGE);
    limits.max_alloc = Some(MAX_DECODED);
    let mut reader = ImageReader::with_format(Cursor::new(bytes), format);
    reader.limits(limits);
    let mut decoder = reader.into_decoder().map_err(decode_error)?;
    let (width, height) = decoder.dimensions();
    // Check the output size explicitly before allocating, including 16-bit PNGs.
    if width.saturating_mul(height) > MAX_PIXELS || decoder.total_bytes() > MAX_DECODED {
        return Err(too_large());
    }
    let orientation = decoder.orientation().ok();
    let mut image = DynamicImage::from_decoder(decoder).map_err(decode_error)?;
    if width.max(height) > PREVIEW_EDGE {
        image = image.thumbnail(PREVIEW_EDGE, PREVIEW_EDGE);
    }
    if let Some(orientation) = orientation {
        image.apply_orientation(orientation);
    }
    Ok(image.into_rgb8())
}

#[cfg(not(target_arch = "wasm32"))]
fn read(path: &Path) -> Photo {
    use std::io::Read;
    let mut bytes = Vec::new();
    std::fs::File::open(path)
        .and_then(|file| file.take(MAX_FILE as u64 + 1).read_to_end(&mut bytes))
        .map_err(|_| read_error())?;
    decode(&bytes)
}

#[cfg(windows)]
fn dialog(ui: &mut egui::Ui) -> Option<Photo> {
    if ui
        .button(pick("Открыть фото", "Open photo"))
        .on_hover_text(pick(
            "PNG или JPEG до 16 МБ. Можно перетащить в окно.",
            "PNG or JPEG up to 16 MB. You can also drop it here.",
        ))
        .clicked()
    {
        return match crate::lines_ui::roe::files::choose_photo() {
            Ok(path) => path.map(|path| read(&path)),
            Err(_) => Some(Err(read_error())),
        };
    }
    None
}

#[cfg(target_arch = "wasm32")]
fn dialog(ui: &mut egui::Ui) -> Option<Photo> {
    use crate::lines_ui::roe::files;
    let key = ui.make_persistent_id("photo-picker");
    let pending = ui.data(|d| d.get_temp::<files::PendingRead>(key));
    if ui
        .add_enabled(
            pending.is_none(),
            egui::Button::new(pick("Открыть фото", "Open photo")),
        )
        .clicked()
    {
        let task = files::choose_photo(ui.ctx(), MAX_FILE);
        ui.data_mut(|d| d.insert_temp(key, task));
    }
    let result = files::take_result(&pending?)?;
    ui.data_mut(|d| d.remove::<files::PendingRead>(key));
    match result {
        Ok(bytes) => bytes.map(|bytes| decode(&bytes)),
        Err(e) if e.kind() == std::io::ErrorKind::InvalidData => Some(Err(too_large())),
        Err(_) => Some(Err(read_error())),
    }
}

#[cfg(not(any(windows, target_arch = "wasm32")))]
fn dialog(ui: &mut egui::Ui) -> Option<Photo> {
    ui.label(pick(
        "Перетащите фото PNG или JPEG",
        "Drop a PNG or JPEG photo",
    ));
    None
}

fn is_photo(file: &egui::DroppedFile) -> bool {
    let path = file
        .path
        .as_deref()
        .unwrap_or_else(|| Path::new(&file.name));
    matches!(
        ImageFormat::from_path(path),
        Ok(ImageFormat::Png | ImageFormat::Jpeg)
    ) || (path.extension().is_none() && matches!(file.mime.as_str(), "image/png" | "image/jpeg"))
}

pub(super) fn pick_photo(ui: &mut egui::Ui) -> Option<Photo> {
    if let Some(result) = dialog(ui) {
        return Some(result);
    }
    let file = ui.input(|input| {
        input
            .raw
            .dropped_files
            .iter()
            .find(|f| is_photo(f))
            .cloned()
    })?;
    if let Some(bytes) = file.bytes {
        return Some(decode(&bytes));
    }
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(path) = file.path {
        return Some(read(&path));
    }
    Some(Err(read_error()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn encoded(width: u32, height: u32, format: ImageFormat) -> Vec<u8> {
        let mut bytes = Cursor::new(Vec::new());
        RgbImage::from_pixel(width, height, image::Rgb([14, 110, 211]))
            .write_to(&mut bytes, format)
            .unwrap();
        bytes.into_inner()
    }

    #[test]
    fn photo_io_decodes_png_and_jpeg_without_upscaling() {
        let png = decode(&encoded(3200, 40, ImageFormat::Png)).unwrap();
        assert_eq!(png.dimensions(), (1600, 20));
        assert_eq!(png.get_pixel(1, 1).0, [14, 110, 211]);
        let jpg = decode(&encoded(40, 30, ImageFormat::Jpeg)).unwrap();
        assert_eq!(jpg.dimensions(), (40, 30));
    }

    #[test]
    fn photo_io_bounds_input_and_rejects_bad_files() {
        assert_eq!(
            decode(&encoded(MAX_EDGE + 1, 2, ImageFormat::Png)).unwrap_err(),
            too_large()
        );
        assert_eq!(decode(&vec![0; MAX_FILE + 1]).unwrap_err(), too_large());
        assert!(decode(b"GGROE 1\n{}").is_err());
    }

    #[test]
    fn photo_io_drops_only_images_in_the_editor() {
        let files =
            ["guppy.fsh", "eggs.roe", "sample.fish", "fish.JPG"].map(|name| egui::DroppedFile {
                path: Some(name.into()),
                ..Default::default()
            });
        assert_eq!(files.each_ref().map(is_photo), [false, false, false, true]);
        let ctx = egui::Context::default();
        let mut result = None;
        let input = egui::RawInput {
            dropped_files: vec![
                files[0].clone(),
                egui::DroppedFile {
                    name: "guppy.png".into(),
                    bytes: Some(encoded(50, 25, ImageFormat::Png).into()),
                    ..Default::default()
                },
            ],
            ..Default::default()
        };
        let _ = ctx.run(input, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                if let Some(photo) = pick_photo(ui) {
                    result = Some(photo);
                }
            });
        });
        assert_eq!(result.unwrap().unwrap().dimensions(), (50, 25));
    }
}
