use super::{pelvic, smooth, tail_root};
use bevy_egui::egui::{Color32, ColorImage, Context, Id, TextureHandle, TextureOptions};
use guppy_garden::{BodyColor, Fish, Sex};
use image::{Rgba, RgbaImage};
use std::sync::{Arc, OnceLock};

pub(super) fn texture(
    ctx: &Context,
    fish: &Fish,
    color: BodyColor,
    small: bool,
) -> Arc<TextureHandle> {
    let spotted = fish.genes.spotted();
    let key = Id::new(("guppy.skin", fish.sex.slot(), color as u8, spotted, small));
    if let Some(cached) = ctx.data(|data| data.get_temp::<Arc<TextureHandle>>(key)) {
        return cached;
    }
    let raw = reference(fish.sex, small);
    let mut pixels = paint_skin(raw, fish.sex, color);
    if spotted {
        paint_spots(&mut pixels, fish.sex);
    }
    super::fins::pack_membrane(
        &mut pixels,
        fish.sex,
        raw.width() as usize,
        raw.height() as usize,
    );
    if fish.sex == Sex::Dam {
        pelvic::pack(&mut pixels, pelvic::STOCK_UV, [143, 153, 158], false, 1.);
    }
    let texture = Arc::new(ctx.load_texture("guppy", pixels, TextureOptions::LINEAR));
    ctx.data_mut(|data| data.insert_temp(key, texture.clone()));
    texture
}

pub(super) fn reference(sex: Sex, small: bool) -> &'static RgbaImage {
    static FULL: [OnceLock<RgbaImage>; 2] = [const { OnceLock::new() }; 2];
    static SMALL: [OnceLock<RgbaImage>; 2] = [const { OnceLock::new() }; 2];
    let full = FULL[sex.slot()].get_or_init(|| {
        let bytes: &[u8] = match sex {
            Sex::Sire => include_bytes!("../../assets/guppy-male.png"),
            Sex::Dam => include_bytes!("../../assets/guppy-female.png"),
        };
        let mut photo = image::load_from_memory_with_format(bytes, image::ImageFormat::Png)
            .expect("valid bundled guppy photograph")
            .into_rgba8();
        super::fins::uncover_flank(&mut photo, sex);
        if sex == Sex::Dam {
            pelvic::uncover_belly(&mut photo);
        }
        photo
    });
    if !small {
        return full;
    }
    // Filter in premultiplied alpha so transparent pixels cannot add a dark fringe on the cards.
    SMALL[sex.slot()].get_or_init(|| reduced(full, 4))
}

pub(super) fn reduced(full: &RgbaImage, factor: u32) -> RgbaImage {
    RgbaImage::from_fn(
        full.width().div_ceil(factor),
        full.height().div_ceil(factor),
        |x, y| {
            let mut rgb = [0u32; 3];
            let mut alpha = 0;
            let mut count = 0;
            for sy in y * factor..((y + 1) * factor).min(full.height()) {
                for sx in x * factor..((x + 1) * factor).min(full.width()) {
                    let sample = full.get_pixel(sx, sy).0;
                    let a = u32::from(sample[3]);
                    for c in 0..3 {
                        rgb[c] += u32::from(sample[c]) * a;
                    }
                    alpha += a;
                    count += 1;
                }
            }
            let [r, g, b] = rgb.map(|c| (c / alpha.max(1)) as u8);
            Rgba([r, g, b, (alpha / count) as u8])
        },
    )
}

fn paint_skin(source: &RgbaImage, sex: Sex, color: BodyColor) -> ColorImage {
    let (width, height) = source.dimensions();
    let size = [width as usize, height as usize];
    if color == BodyColor::Grey {
        return ColorImage::from_rgba_unmultiplied(size, source.as_raw());
    }
    let stops: [[f32; 3]; 3] = match color {
        BodyColor::Sapphire => [[12., 24., 61.], [49., 107., 204.], [218., 237., 253.]],
        BodyColor::Turquoise => [[5., 40., 45.], [38., 164., 150.], [222., 249., 224.]],
        BodyColor::Coral => [[61., 19., 27.], [223., 85., 59.], [255., 226., 179.]],
        _ => [[0.; 3]; 3],
    };
    let palette: [[f32; 3]; 256] = std::array::from_fn(|index| {
        let (a, b, t) = if index < 128 {
            (0, 1, index as f32 / 128.)
        } else {
            (1, 2, (index - 128) as f32 / 127.)
        };
        std::array::from_fn(|c| stops[a][c] + (stops[b][c] - stops[a][c]) * t)
    });
    let (eye_x, eye_y, pupil, rim) = if sex == Sex::Sire {
        (0.926, 0.477, 0.023, 0.041)
    } else {
        (0.916, 0.453, 0.029, 0.049)
    };
    let root = tail_root(sex);
    let aspect = height as f32 / width as f32;
    let mut pixels = Vec::with_capacity(size[0] * size[1]);
    for (x, y, pixel) in source.enumerate_pixels() {
        let [red, green, blue, alpha] = pixel.0;
        if alpha == 0 {
            pixels.push(Color32::TRANSPARENT);
            continue;
        }
        let (u, v) = (x as f32 / width as f32, y as f32 / height as f32);
        let dx = u - eye_x;
        let dy = (v - eye_y) * aspect;
        let outside_eye = smooth(pupil * pupil, rim * rim, dx * dx + dy * dy);
        let [r, g, b] = [red, green, blue].map(f32::from);
        let light = 0.26 * r + 0.60 * g + 0.14 * b;
        let red_pigment = smooth(0.22, 0.52, (r - g.max(b)) / r.max(1.));
        let fin = 1. - smooth(root - 0.05, root + 0.04, u) * (1. - red_pigment);
        let (tinted, amount) = if color == BodyColor::Blond {
            let blond = [
                r + (255. - r) * 0.55 + (light - r) * 0.16,
                g + (252. - g) * 0.43 + (light - g) * 0.19,
                b + (232. - b) * 0.20 + (light - b) * 0.22,
            ];
            (blond, (1. - fin) * outside_eye)
        } else {
            // The red membranes carry detail in the red channel even where luminance is low.
            let value = light + (r.max(g).max(b) - light) * (0.18 + 0.64 * fin);
            let coverage = 0.80 - 0.55 * smooth(0.76, 1., u);
            (
                palette[value as usize],
                (coverage + (1. - coverage) * fin) * outside_eye,
            )
        };
        let mix = |from: f32, to: f32| (from + (to - from) * amount).round() as u8;
        pixels.push(Color32::from_rgba_unmultiplied(
            mix(r, tinted[0]),
            mix(g, tinted[1]),
            mix(b, tinted[2]),
            alpha,
        ));
    }
    ColorImage::new(size, pixels)
}

fn paint_spots(image: &mut ColorImage, sex: Sex) {
    // Placement follows the flank between the peduncle and the pectoral fin in each photograph.
    let spots = [
        (0.10, -0.19, 0.020),
        (0.25, 0.37, 0.015),
        (0.34, -0.35, 0.023),
        (0.50, 0.15, 0.018),
        (0.65, -0.35, 0.014),
        (0.74, 0.36, 0.020),
        (0.86, -0.09, 0.011),
    ];
    let width = image.width() as f32;
    let height = image.height() as f32;
    let root = tail_root(sex);
    for (position, offset, size) in spots {
        let u = root + (0.83 - root) * position;
        let (top, bottom) = super::motion::body_section(sex, u);
        let cx = u * width;
        let cy = (top + (bottom - top) * (0.5 + offset * 0.5)) * height;
        let rx = width * size;
        let ry = rx * (0.72 + position * 0.19);
        let end_x = (cx + rx).ceil().min(width) as usize;
        let end_y = (cy + ry).ceil().min(height) as usize;
        for y in (cy - ry).max(0.) as usize..end_y {
            for x in (cx - rx).max(0.) as usize..end_x {
                let dx = (x as f32 - cx) / rx;
                let dy = (y as f32 - cy) / ry + 0.23 * dx;
                let pigment = 1. - smooth(0.28, 1.0, dx * dx + dy * dy);
                let pixel = &mut image[(x, y)];
                let darken = 1. - 0.72 * pigment;
                let [r, g, b] =
                    [pixel.r(), pixel.g(), pixel.b()].map(|c| (f32::from(c) * darken) as u8);
                *pixel = Color32::from_rgba_premultiplied(r, g, b, pixel.a());
            }
        }
    }
}
