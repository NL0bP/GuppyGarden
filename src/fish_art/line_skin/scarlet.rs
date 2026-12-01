use super::show_sails::{CAUDAL_U, DORSAL_U, pack_panel};
use crate::fish_art::BroodAge;
use bevy_egui::egui::{Color32, ColorImage};
use guppy_garden::lineage::{Appearance, HALF_BLACK, TailForm};
use image::{GrayAlphaImage, ImageFormat};
use std::sync::OnceLock;

pub(super) fn enabled(look: Appearance, age: BroodAge) -> bool {
    let red = |[r, g, b]: [u8; 3]| r.saturating_sub(g) >= 90 && r.saturating_sub(b) >= 80;
    age.is_adult()
        && look.fin_folds.draped_sail == 2
        && look.fin_folds.open_caudal == 2
        && look.tail_form == TailForm::Fan
        && look.ornaments == HALF_BLACK
        && look.grass.is_none()
        && look.fin_accent.is_none()
        && red(look.fin)
        && look.dorsal.is_none_or(red)
}

fn pigment_map() -> &'static GrayAlphaImage {
    static MAP: OnceLock<GrayAlphaImage> = OnceLock::new();
    MAP.get_or_init(|| {
        image::load_from_memory_with_format(
            include_bytes!("../../../assets/scarlet-fin-pigment.png"),
            ImageFormat::Png,
        )
        .expect("valid Scarlet Fan pigment map")
        .into_luma_alpha8()
    })
}

// The measured red density sets the depth of each fold. Amber on the film is
// concentrated on lifted rays and parts of the rim, independently of density.
fn colour([r, g, b]: [u8; 3], [density, amber]: [u8; 2]) -> Color32 {
    let density = f32::from(density) / 255.;
    let amber = f32::from(amber) / 255.;
    let channel = |value: f32| value.round().clamp(0., 255.) as u8;
    Color32::from_rgb(
        channel(f32::from(r) * (0.24 + 0.94 * density) + 13. * amber),
        channel(8. + f32::from(g) * 0.35 * density + 139. * amber),
        channel(4. + f32::from(b) * (0.32 + 0.54 * density) - 14. * amber),
    )
}

pub(super) fn pack(image: &mut ColorImage, fin: [u8; 3], dorsal: [u8; 3]) {
    let map = pigment_map();
    pack_panel(image, map, 0, 2, DORSAL_U, |texel| colour(dorsal, texel));
    pack_panel(image, map, 1, 2, CAUDAL_U, |texel| colour(fin, texel));
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::{show_sail_uv as uv, show_sails::RADIAL_V};
    use guppy_garden::{Sex, lineage::{Genome, MOSAIC, Strain}};

    #[test]
    fn scarlet_material_follows_the_unpatterned_adult_fan() {
        let sire = Genome::founder(Strain::ScarletFan, Sex::Sire).appearance(Sex::Sire);
        let dam = Genome::founder(Strain::ScarletFan, Sex::Dam).appearance(Sex::Dam);
        let patterned = Appearance { ornaments: sire.ornaments | MOSAIC, ..sire };
        let blue = Appearance { fin: [90, 130, 205], ..sire };
        for dorsal in [false, true] {
            assert!(uv(sire, BroodAge::ADULT, dorsal, 0., 0.).is_some());
            for other in [dam, patterned, blue] {
                assert!(uv(other, BroodAge::ADULT, dorsal, 0., 0.).is_none());
            }
            assert!(uv(sire, BroodAge::JUVENILE, dorsal, 1., 1.).is_none());
        }
    }

    #[test]
    fn both_membranes_keep_their_own_rays_and_lighter_rims_at_thumbnail_size() {
        let mut atlas = ColorImage::filled([384, 192], Color32::TRANSPARENT);
        pack(&mut atlas, [208, 69, 46], [208, 69, 46]);
        let texel = |u: f32, v: f32| atlas[((u * 384.) as usize, (v * 192.) as usize)];
        let v = |t: f32| RADIAL_V.0 + t * (RADIAL_V.1 - RADIAL_V.0);
        for (u0, u1) in [DORSAL_U, CAUDAL_U] {
            let points = (0..60).map(|i| u0 + (i as f32 + 0.5) / 60. * (u1 - u0));
            let mut rim_green = 0i32;
            let mut inner_green = 0i32;
            let mut red_range = (255, 0);
            for u in points {
                let inner = texel(u, v(0.61));
                red_range = (red_range.0.min(inner.r()), red_range.1.max(inner.r()));
                inner_green += i32::from(inner.g());
                rim_green += i32::from(texel(u, v(0.98)).g());
                assert_eq!(inner.a(), 255);
            }
            assert!(red_range.1 - red_range.0 > 70, "{red_range:?}");
            assert!(rim_green > inner_green + 15 * 60, "{rim_green}, {inner_green}");
        }
        for (u, v) in [(0.665, 0.80), (0.90, 0.90), (0.82, 0.08)] {
            assert_eq!(texel(u, v), Color32::TRANSPARENT);
        }
    }
}
