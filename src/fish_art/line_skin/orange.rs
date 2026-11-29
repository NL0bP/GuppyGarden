use super::{byte, mix, pigment_ramp, pigments, template};
use crate::fish_art::{BroodAge, Pose, fins, line_motion, smooth};
use bevy_egui::egui::{Color32, ColorImage, Painter, Rect, TextureHandle, TextureOptions};
use guppy_garden::{
    Sex,
    lineage::{Appearance, Genome, Strain},
};
use std::{
    collections::VecDeque,
    sync::{LazyLock, OnceLock},
};

// Both windows replay this same male, including his dark dorsal spot.
static MALE: LazyLock<Appearance> =
    LazyLock::new(|| Genome::founder(Strain::Maculatus, Sex::Sire).appearance(Sex::Sire));

// Four separate orange ornaments in the body UVs of the male photograph.
// Their soft, uneven edges stay attached to the same scales at every diet level.
fn coverage(u: f32, v: f32) -> u8 {
    const PATCHES: [(f32, f32, f32, f32, f32); 4] = [
        (0.475, 0.482, 0.034, 0.045, -0.32),
        (0.555, 0.526, 0.041, 0.052, 0.17),
        (0.642, 0.446, 0.048, 0.057, -0.46),
        (0.751, 0.535, 0.061, 0.070, 0.32),
    ];
    if !(0.43..0.83).contains(&u) || !(0.38..0.62).contains(&v) {
        return 0;
    }
    let edge = 0.09 * (u * 107. + v * 64.).sin() + 0.045 * (v * 155. - u * 93.).sin();
    let mut strongest = 0_f32;
    for (cx, cy, rx, ry, tilt) in PATCHES {
        let dy = (v - cy) / ry;
        let dx = (u - cx) / rx + tilt * dy;
        let radius = dx * dx + dy * dy;
        strongest = strongest.max(1. - smooth(0.52 + edge, 1. + edge, radius));
    }
    byte(strongest * 0.95)
}

struct PatchSkin {
    faded: ColorImage,
    vivid: Vec<(usize, Color32)>,
}

impl PatchSkin {
    fn prepare(small: bool) -> Self {
        let sex = Sex::Sire;
        let photo = template(sex, small);
        let mut faded = photo.color(pigments(sex, *MALE, small, BroodAge::ADULT));
        fins::pack_membrane(&mut faded, sex, photo.width, photo.height);
        let weak = pigment_ramp([173, 130, 109], [235, 219, 201]);
        let strong = pigment_ramp([244, 130, 25], [255, 219, 139]);
        let mut vivid = Vec::new();
        for (y, samples) in photo.samples.chunks_exact(photo.width).enumerate() {
            let v = (y as f32 + 0.5) / photo.height as f32;
            for (x, sample) in samples.iter().enumerate() {
                if sample.body_alpha == 0 || sample.dorsal_alpha > 0 {
                    continue;
                }
                let u = (x as f32 + 0.5) / photo.width as f32;
                let mask = coverage(u, v);
                if mask == 0 {
                    continue;
                }
                let index = y * faded.width() + x;
                let [r, g, b, a] = faded.pixels[index].to_srgba_unmultiplied();
                let shade = |dye| {
                    let [red, green, blue] = mix([r, g, b], dye, mask);
                    Color32::from_rgba_unmultiplied(red, green, blue, a)
                };
                faded.pixels[index] = shade(weak[sample.tone as usize]);
                vivid.push((index, shade(strong[sample.tone as usize])));
            }
        }
        Self { faded, vivid }
    }

    fn at_level(&self, amount: u8) -> ColorImage {
        let mut image = self.faded.clone();
        let amount = f32::from(amount) / 255.;
        for &(index, vivid) in &self.vivid {
            image.pixels[index] = image.pixels[index].lerp_to_gamma(vivid, amount);
        }
        image
    }
}

#[derive(Default)]
pub(crate) struct DietPortraits {
    // The two tanks own their current uploads and release them on leaving the trial.
    textures: VecDeque<((u8, bool), TextureHandle)>,
}

impl DietPortraits {
    fn texture(&mut self, painter: &Painter, amount: u8, small: bool) -> TextureHandle {
        let key = (amount, small);
        if let Some(i) = self.textures.iter().position(|entry| entry.0 == key) {
            let entry = self.textures.remove(i).unwrap();
            let texture = entry.1.clone();
            self.textures.push_back(entry);
            return texture;
        }
        static SKINS: [OnceLock<PatchSkin>; 2] = [const { OnceLock::new() }; 2];
        let source = SKINS[usize::from(small)].get_or_init(|| PatchSkin::prepare(small));
        let texture = painter.ctx().load_texture(
            "orange spot trial",
            source.at_level(amount),
            TextureOptions::LINEAR,
        );
        if self.textures.len() == 2 {
            self.textures.pop_front();
        }
        self.textures.push_back((key, texture.clone()));
        texture
    }

    pub(crate) fn paint(&mut self, painter: &Painter, frame: Rect, time: f32, amount: u8) {
        let sex = Sex::Sire;
        let size = line_motion::portrait_limit(sex, *MALE, frame.size() * 0.95);
        let texture = self.texture(
            painter,
            amount,
            size * 2. * painter.ctx().pixels_per_point() <= 300.,
        );
        let pose = Pose::portrait(frame.center(), size, 1., time);
        line_motion::paint(
            painter,
            &texture,
            sex,
            *MALE,
            pose,
            line_motion::Presentation {
                elevation: None,
                reference_tail: None,
                portrait: true,
                age: BroodAge::ADULT,
                birth_vent: None,
                maternal_week: None,
                underbelly: None,
                light: Color32::WHITE,
                effort: None,
                mouth_target: None,
                display: 0.,
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn orange_diet_changes_separate_flank_patches_and_preserves_every_other_atlas_layer() {
        for small in [true, false] {
            let skin = PatchSkin::prepare(small);
            let faded = skin.at_level(0);
            let middle = skin.at_level(127);
            let vivid = skin.at_level(255);
            let width = (vivid.width() * 2).div_ceil(3);
            let height = (vivid.height() * 2).div_ceil(3);
            let mut changed = 0;
            for (i, (a, b)) in faded.pixels.iter().zip(&vivid.pixels).enumerate() {
                assert_eq!(a.a(), b.a());
                if a != b {
                    let u = (i % vivid.width()) as f32 / width as f32;
                    let v = (i / vivid.width()) as f32 / height as f32;
                    assert!(
                        (0.42..0.83).contains(&u) && (0.37..0.63).contains(&v),
                        "pigment escaped the photographed flank at {u}, {v}"
                    );
                    changed += 1;
                }
            }
            assert!(changed > width * height / 100 && changed < width * height / 15);
            let at = |image: &ColorImage, u: f32, v: f32| {
                image[((u * width as f32) as usize, (v * height as f32) as usize)]
            };
            for (u, v) in [(0.47, 0.48), (0.55, 0.52), (0.64, 0.45), (0.75, 0.53)] {
                let chroma = |image| {
                    let p = at(image, u, v);
                    i32::from(p.r()) - i32::from(p.b())
                };
                assert!(
                    chroma(&middle) > chroma(&faded) + 16 && chroma(&vivid) > chroma(&middle) + 16
                );
            }
            // Between the separate spots, even the scales on the flank keep their colour.
            for (u, v) in [(0.52, 0.47), (0.605, 0.545), (0.682, 0.535)] {
                assert_eq!(at(&faded, u, v), at(&vivid, u, v));
            }
        }
    }
}
