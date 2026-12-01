use super::{BroodAge, scarlet};
use bevy_egui::egui::{Color32, ColorImage, Pos2, pos2};
use guppy_garden::lineage::{Appearance, BOLD_RAYS, DARK_RIM, FIN_SPOTS, FINE_LACE, TailForm};
use image::{GrayAlphaImage, ImageFormat, imageops};
use std::sync::OnceLock;

pub(super) const DORSAL_U: (f32, f32) = (0.475, 0.650);
pub(super) const CAUDAL_U: (f32, f32) = (0.686, 0.861);
pub(super) const RADIAL_V: (f32, f32) = (0.690, 0.975);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Sail {
    Scarlet,
    Cobalt,
    Turquoise,
    Amber,
}

impl Sail {
    pub(super) fn select(look: Appearance, age: BroodAge) -> Option<Self> {
        if scarlet::enabled(look, age) {
            return Some(Self::Scarlet);
        }
        if !age.is_adult() || look.fin_folds.sail != 2 || look.fin_folds.open_caudal != 2
            || look.fin_folds.draped_sail != 0 || look.tail_form != TailForm::Fan
            || look.grass.is_some() || look.fin_accent.is_some()
        {
            return None;
        }
        let [r, g, b] = look.fin;
        let [dr, dg, db] = look.dorsal.unwrap_or(look.fin);
        if look.ornaments == FINE_LACE | DARK_RIM && b.saturating_sub(r) >= 60
            && db.saturating_sub(dg) >= 35 && db.saturating_sub(dr) >= 60
        {
            Some(Self::Cobalt)
        } else if look.ornaments == FIN_SPOTS | DARK_RIM && g.saturating_sub(r) >= 25
            && g >= b && dr >= dg && dg.saturating_sub(db) >= 20
        {
            Some(Self::Turquoise)
        } else if look.ornaments == BOLD_RAYS && r.max(g).max(b) - r.min(g).min(b) <= 40
            && dr.saturating_sub(dg) >= 36 && dg.saturating_sub(db) >= 45
        {
            Some(Self::Amber)
        } else {
            None
        }
    }

    pub(super) fn uv(self, dorsal: bool, q: f32, t: f32) -> Option<Pos2> {
        if !dorsal && self != Self::Scarlet {
            return None;
        }
        let (u0, u1) = if dorsal { DORSAL_U } else { CAUDAL_U };
        Some(pos2(u0 + (u1 - u0) * q.clamp(0., 1.),
                  RADIAL_V.0 + (RADIAL_V.1 - RADIAL_V.0) * t.clamp(0., 1.)))
    }

    pub(super) fn pack(self, image: &mut ColorImage, fin: [u8; 3], dorsal: [u8; 3]) {
        if self == Self::Scarlet {
            scarlet::pack(image, fin, dorsal);
            return;
        }
        static MAP: OnceLock<GrayAlphaImage> = OnceLock::new();
        let map = MAP.get_or_init(|| {
            image::load_from_memory_with_format(
                include_bytes!("../../../assets/show-sail-pigment.png"), ImageFormat::Png,
            ).expect("valid dorsal sail pigment maps").into_luma_alpha8()
        });
        let panel = match self {
            Self::Cobalt => 0,
            Self::Turquoise => 1,
            Self::Amber => 2,
            Self::Scarlet => unreachable!(),
        };
        pack_panel(image, map, panel, 3, DORSAL_U, |texel| self.colour(dorsal, texel));
    }

    fn colour(self, dye: [u8; 3], [ink, light]: [u8; 2]) -> Color32 {
        let light = f32::from(light) / 255.;
        let [r, g, b] = dye.map(f32::from);
        let (tissue, marks) = match self {
            Self::Cobalt => ([r * (0.78 + 0.45 * light), g * (0.77 + 0.48 * light),
                              b * (0.85 + 0.30 * light)], [18., 31., 83.]),
            Self::Turquoise => ([r * (0.94 + 0.16 * light), g * (0.94 + 0.16 * light),
                                 b * (0.92 + 0.15 * light)], [19., 32., 37.]),
            Self::Amber => ([r * (0.79 + 0.41 * light), g * (0.52 + 0.73 * light),
                             b * (0.48 + 0.73 * light)], [25., 19., 20.]),
            Self::Scarlet => unreachable!(),
        };
        let ink = f32::from(ink) / 255.;
        let [r, g, b] = std::array::from_fn(|i| {
            (tissue[i] + (marks[i] - tissue[i]) * ink).round().clamp(0., 255.) as u8
        });
        Color32::from_rgb(r, g, b)
    }
}

pub(super) fn pack_panel(
    image: &mut ColorImage, map: &GrayAlphaImage, panel: u32, panel_count: u32,
    endpoints: (f32, f32), colour: impl Fn([u8; 2]) -> Color32,
) {
    let panel_height = map.height() / panel_count;
    let pixel = |uv: f32, size: usize| (uv * size as f32 - 0.5).round() as usize;
    let x0 = pixel(endpoints.0, image.width());
    let x1 = pixel(endpoints.1, image.width());
    let y0 = pixel(RADIAL_V.0, image.height());
    let y1 = pixel(RADIAL_V.1, image.height());
    let source = imageops::crop_imm(map, 0, panel * panel_height, map.width(), panel_height);
    let resized = imageops::resize(
        &*source, (x1 - x0 + 1) as u32, (y1 - y0 + 1) as u32, imageops::FilterType::Triangle,
    );
    // Continue the outermost pigment under the GPU's bilinear footprint.
    for y in y0.saturating_sub(1)..=(y1 + 1).min(image.height() - 1) {
        for x in x0.saturating_sub(1)..=(x1 + 1).min(image.width() - 1) {
            let sx = (x.clamp(x0, x1) - x0) as u32;
            let sy = (y.clamp(y0, y1) - y0) as u32;
            image[(x, y)] = colour(resized.get_pixel(sx, sy).0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use guppy_garden::{Sex, lineage::{Genome, MOSAIC, Strain}};

    #[test]
    fn photographed_sails_keep_their_own_pigment_and_leave_the_tail_separate() {
        for (strain, pattern) in [(Strain::CobaltSail, Sail::Cobalt),
                                  (Strain::SpottedTurquoise, Sail::Turquoise),
                                  (Strain::AmberDorsalZebra, Sail::Amber)] {
            let sire = Genome::founder(strain, Sex::Sire).appearance(Sex::Sire);
            let dam = Genome::founder(strain, Sex::Dam).appearance(Sex::Dam);
            assert_eq!(Sail::select(sire, BroodAge::ADULT), Some(pattern));
            let patterned = Appearance { ornaments: sire.ornaments | MOSAIC, ..sire };
            let mut single = sire;
            single.fin_folds.sail = 1;
            for other in [dam, single, patterned] {
                assert_eq!(Sail::select(other, BroodAge::ADULT), None);
            }
            assert_eq!(Sail::select(sire, BroodAge::JUVENILE), None);
            assert!(pattern.uv(true, 0.5, 0.5).is_some());
            assert!(pattern.uv(false, 0.5, 0.5).is_none());
        }
    }

    #[test]
    fn amber_rays_stay_separate_across_the_middle_of_the_small_sail() {
        let mut atlas = ColorImage::filled([384, 192], Color32::TRANSPARENT);
        Sail::Amber.pack(&mut atlas, [211, 224, 212], [211, 149, 80]);
        let x0 = (DORSAL_U.0 * atlas.width() as f32).round() as usize;
        let x1 = (DORSAL_U.1 * atlas.width() as f32).round() as usize;
        for t in [0.35, 0.65, 0.82] {
            let y = ((RADIAL_V.0 + t * (RADIAL_V.1 - RADIAL_V.0)) * atlas.height() as f32) as usize;
            let ink: Vec<_> = (x0..=x1).map(|x| atlas[(x, y)].r() < 116).collect();
            let runs = ink.windows(2).filter(|pair| !pair[0] && pair[1]).count() + usize::from(ink[0]);
            assert!((5..=12).contains(&runs), "{runs} distinguishable rays at {t}");
        }
    }
}
