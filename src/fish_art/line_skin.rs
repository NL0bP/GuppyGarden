use super::{BroodAge, motion::body_section, pelvic, skin, smooth, tail_root};
use bevy_egui::egui::{Color32, ColorImage, Context, Id, TextureHandle, TextureOptions};
use guppy_garden::{
    Sex,
    lineage::{
        ALBINO, Appearance, BLUE_CAP, BOLD_RAYS, CARPET, COBRA, CoverPigments, DARK_RIM, DUMBO, ENDLER_PATCHES,
        FIN_SPOTS, FINE_LACE, GOLD_PEDUNCLE, GRASS_STIPPLE, HALF_BLACK, KOI_CAP, LUTINO, MACULATUS,
        DorsalForm, FlankSpot, GrassColour, MALINKA, METAL_HEAD, MOSAIC, PEARL, RED_FLANK, SADDLEBACK_BAND, SHEER_BODY, SHEER_FINS, STREAKS, TIGER_BANDS, TailForm, VAR, WILD_PATCHES,
    },
};
use image::RgbaImage;
use std::{
    collections::VecDeque,
    sync::{Arc, OnceLock},
};

pub(super) mod orange;
mod scarlet;
mod grass;
mod show_fins;
mod show_sails;
mod decoration;
mod translucency;
mod volume;
pub(super) use volume::{JOINT, JOINT_LENGTH, LIPS, cheek_uv};
use show_fins::{Finish, Veins};
use translucency::{Material, ReferenceDye, Tissue};

// Body UVs occupy the first two thirds. The additional strip carries the original
// caudal photograph, so a ray can move without dragging the dorsal fin or peduncle.
pub(super) const ATLAS_WIDTH: f32 = 1.5;
// The dorsal membrane has its own strip below the body, so changing its base
// length does not stretch the scales, eye or caudal attachment underneath.
pub(super) const ATLAS_HEIGHT: f32 = 1.5;
// Room for 120 distinct compact skins at the larger male texture dimensions.
const MAX_SKINS: usize = 128;
const MAX_TEXELS: usize = 9 * 1024 * 1024;

#[derive(Clone, Copy, PartialEq, Eq)]
struct Pigment {
    volume: bool,
    portrait: bool,
    grass: Option<GrassColour>,
    sex: usize,
    body: [u8; 3],
    head: Option<[u8; 3]>,
    body_accent: Option<[u8; 3]>,
    flank_spot: Option<FlankSpot>,
    half_black_strength: u8,
    cover_pigments: CoverPigments,
    line_pigments: guppy_garden::lineage::LinePigments,
    silverado_red: bool,
    show_sail: Option<show_sails::Sail>,
    fin: [u8; 3],
    fin_accent: Option<[u8; 3]>,
    dorsal: Option<[u8; 3]>,
    anal: Option<[u8; 3]>,
    pectoral: Option<[u8; 3]>,
    pelvic: Option<[u8; 3]>,
    dorsal_form: DorsalForm,
    marks: u32,
    tissue_depth_pct: u8,
    caudal_cobra_strength: u8,
    albino_caudal_print: Option<(u32, [u8; 3], u8)>,
    wild_double_sword_blades: u8,
    blond: bool,
    small: bool,
    age: BroodAge,
    spots: [Option<guppy_garden::lineage::DecorativeSpot>; 6],
    dorsal_map: decoration::DorsalMap,
}

impl Pigment {
    fn eye(&self, natural: [u8; 3]) -> [u8; 3] {
        let light = natural.into_iter().max().unwrap();
        if self.marks & ALBINO != 0 {
            mix([163, 25, 58], [255, 233, 224], light)
        } else if self.marks & LUTINO != 0 {
            mix([86, 15, 28], [231, 179, 164], light)
        } else {
            natural
        }
    }

    fn unlit_body(self) -> [u8; 3] {
        if self.blond && self.marks & ALBINO == 0 { mix(self.body, [251, 232, 166], 32) } else { self.body }
    }

    fn material(self) -> Option<Material> {
        if self.marks & SHEER_BODY == 0 { return None; }
        let [r, g, b] = self.unlit_body();
        let pale = r.min(g).min(b) >= 180 && b > g;
        let female = self.sex == Sex::Dam.slot();
        Some(if self.marks & KOI_CAP != 0 {
            if pale && self.marks & ALBINO != 0 { Material::AlbinoKoi } else { Material::GlassKoi }
        } else if pale && self.marks & SHEER_FINS != 0 && (female || self.marks & RED_FLANK != 0) {
            Material::RedEndler
        } else if female && Finish::select(self.marks, self.fin) == Finish::Golden {
            Material::PaleLace
        } else {
            Material::Pigmented
        })
    }
}

// Only these filmed females resolve an axial structure through the peduncle.
pub(super) fn spine_colour(sex: Sex, look: Appearance, age: BroodAge) -> Option<[u8; 3]> {
    if sex != Sex::Dam || look.ornaments & SHEER_BODY == 0 || !age.is_adult() { return None; }
    match pigments(sex, look, false, age).material()? {
        Material::AlbinoKoi => Some([252, 206, 170]),
        Material::RedEndler => Some([252, 228, 166]),
        _ => None,
    }
}

pub(super) const INNER_UV: bevy_egui::egui::Pos2 = bevy_egui::egui::pos2(0.97, 0.97);

pub(super) fn iris(sex: Sex) -> (f32, f32, f32) {
    if sex == Sex::Sire { (0.926, 0.477, 0.024) } else { (0.916, 0.453, 0.030) }
}

pub(super) fn show_sail_uv(
    look: Appearance, age: BroodAge, dorsal: bool, q: f32, t: f32,
) -> Option<bevy_egui::egui::Pos2> {
    show_sails::Sail::select(look, age)?.uv(dorsal, q, t)
}

#[derive(Default, Clone)]
struct Cache {
    lru: VecDeque<(Pigment, Arc<TextureHandle>, usize)>,
    texels: usize,
}

impl Cache {
    fn get(&mut self, key: Pigment) -> Option<Arc<TextureHandle>> {
        let index = self.lru.iter().position(|(k, _, _)| *k == key)?;
        let entry = self.lru.remove(index)?;
        let texture = entry.1.clone();
        self.lru.push_back(entry);
        Some(texture)
    }

    fn insert(&mut self, key: Pigment, texture: Arc<TextureHandle>, pixels: usize) {
        self.texels += pixels;
        self.lru.push_back((key, texture, pixels));
        // An editor can cycle through many colours while dragging. Retain
        // just the last pair of large portraits, separate from the tank.
        let limit = if key.portrait { 2 } else { MAX_SKINS };
        while self.lru.len() > limit || self.texels > MAX_TEXELS {
            let (_, _, removed) = self.lru.pop_front().unwrap();
            self.texels -= removed;
        }
    }
}

pub(super) fn white_web(female: bool, ray: u8) -> ([u8; 3], u8) {
    if female {
        (mix([64, 148, 226], [117, 207, 255], ray), 62 + ray / 2)
    } else {
        (mix([237, 239, 232], [254, 254, 248], ray), 235 + ray / 13)
    }
}

fn white_sail(female: bool, ray: u8, tone: u8) -> [u8; 3] {
    let dye = white_web(female, ray).0;
    let light = i16::from(tone) - 128;
    if female {
        dye.map(|c| (i16::from(c) + light / 2).clamp(0, 255) as u8)
    } else {
        dye.map(|c| (i16::from(c) + light / 4).clamp(210, 255) as u8)
    }
}

fn pigments(sex: Sex, look: Appearance, small: bool, age: BroodAge) -> Pigment {
    let uncoloured = age.pigment() == 0.;
    Pigment {
        volume: age.is_adult(),
        portrait: false,
        grass: look.grass.filter(|_| !uncoloured),
        sex: sex.slot(),
        body: if uncoloured { [165, 166, 151] } else { look.body },
        head: look.head_color.filter(|_| !uncoloured),
        body_accent: look.body_accent.filter(|_| !uncoloured),
        flank_spot: look.flank_spot.filter(|_| !uncoloured),
        half_black_strength: look.half_black_strength,
        cover_pigments: if uncoloured { CoverPigments::default() } else { look.cover_pigments },
        line_pigments: look.line_pigments,
        silverado_red: look.silverado_red && !uncoloured,
        show_sail: if sex == Sex::Sire { show_sails::Sail::select(look, age) } else { None },
        fin: if uncoloured { [205, 212, 192] } else { look.fin },
        fin_accent: look.fin_accent.filter(|_| !uncoloured),
        dorsal: look.dorsal_pigment().filter(|_| !uncoloured),
        anal: look.anal_color.filter(|_| !uncoloured),
        pectoral: look.pectoral.filter(|_| !uncoloured),
        pelvic: look.pelvic_color.filter(|_| !uncoloured),
        // Traced contours share one rectangular membrane. Only the mesh changes.
        dorsal_form: match look.dorsal_form {
            DorsalForm::Free { .. } => DorsalForm::Free { attachment: 0, rim: [[0; 2]; 3] },
            form => form,
        },
        marks: if uncoloured { look.ornaments & (ALBINO | LUTINO) } else { look.ornaments },
        caudal_cobra_strength: look.caudal_cobra_strength,
        albino_caudal_print: look.albino_caudal_print.filter(|_| !uncoloured),
        wild_double_sword_blades: if !uncoloured && look.tail_form == TailForm::DoubleSword {
            [0, 128, 255][usize::from(look.fin_folds.wild_double_sword_copies())]
        } else { 0 },
        tissue_depth_pct: if !uncoloured && look.ornaments & SHEER_BODY != 0 {
            // Adjacent measurements share the same cached texture.
            look.body_depth_pct.div_ceil(2).saturating_mul(2)
        } else {
            0
        },
        blond: look.blond,
        small,
        age,
        spots: if uncoloured { [None; 6] } else { look.spots },
        dorsal_map: decoration::DorsalMap::select(&look, uncoloured),
    }
}

pub(super) fn volume_enabled(ctx: &Context) -> bool {
    ctx.data(|d| d.get_temp::<bool>(Id::new("guppy.line.3d")).unwrap_or(false))
}

pub(super) fn texture_at_age(
    ctx: &Context,
    sex: Sex,
    look: Appearance,
    small: bool,
    age: BroodAge,
) -> Arc<TextureHandle> {
    let mut key = pigments(sex, look, small, age);
    key.volume = age.is_adult() && volume_enabled(ctx);
    texture(ctx, sex, key)
}

pub(super) fn portrait_texture(ctx: &Context, sex: Sex, look: Appearance) -> Arc<TextureHandle> {
    let mut key = pigments(sex, look, false, BroodAge::ADULT);
    key.volume = volume_enabled(ctx);
    key.portrait = true;
    texture(ctx, sex, key)
}

// The outline inspector always uses a volume, including in a 2D game.
pub(super) fn outline_texture(ctx: &Context, sex: Sex, look: Appearance) -> Arc<TextureHandle> {
    texture(ctx, sex, pigments(sex, look, false, BroodAge::ADULT))
}

fn texture(ctx: &Context, sex: Sex, key: Pigment) -> Arc<TextureHandle> {
    let store = Id::new(if key.portrait { "guppy.line.portraits" } else { "guppy.line.skins" });
    if let Some(existing) = ctx.data_mut(|d| d.get_temp_mut_or_default::<Cache>(store).get(key)) {
        return existing;
    }
    let image = atlas(sex, key);
    let pixels = image.pixels.len();
    let texture = Arc::new(ctx.load_texture("guppy lineage", image, TextureOptions::LINEAR));
    ctx.data_mut(|d| {
        let cache = d.get_temp_mut_or_default::<Cache>(store);
        if let Some(existing) = cache.get(key) {
            return existing;
        }
        cache.insert(key, texture.clone(), pixels);
        texture
    })
}

fn atlas(sex: Sex, key: Pigment) -> ColorImage {
    let age = key.age;
    let source = template(sex, key.small);
    let mut image = source.color(key);
    if let Some(sail) = key.show_sail {
        sail.pack(&mut image, key.fin, key.dorsal.unwrap_or(key.fin), key.cover_pigments);
    }
    let growth = byte(age.pigment());
    let tint = |rgb| mix(rgb, key.cover_pigments.shade(rgb), growth);
    let white_caudal = mix_channel(0, key.line_pigments.white_caudal, growth);
    let pectoral = key.pectoral.or_else(|| {
        if key.marks & DUMBO == 0 {
            None
        } else if key.marks & HALF_BLACK != 0 {
            Some([22, 29, 44])
        } else {
            Some(key.body.map(|c| c / 2))
        }
    });
    super::fins::pack_pectoral(&mut image, sex, source.width, source.height, pectoral.map(tint), white_caudal);
    if sex == Sex::Dam || age.is_adult() {
        let base = mix(mix([143, 157, 167], key.fin, 36), [103, 191, 245], white_caudal);
        pelvic::pack(
            &mut image,
            pelvic::LINE_UV,
            key.pelvic.map(tint).unwrap_or_else(|| tint(base)),
            key.marks & SHEER_FINS != 0 || key.material().is_some() || (key.line_pigments.white_caudal == 255 && age.pigment() > 0.),
            0.48 + 0.52 * age.fins(),
        );
    }
    for spot in key.spots.into_iter().flatten() {
        decoration::paint(&mut image, source, sex, &key, spot);
    }
    age.enlarge_eye(&mut image, sex, source.width, source.height);
    if key.portrait {
        image = source.portrait(&image, sex, &key);
    }
    if key.volume {
        // Unwrap the cheek and lips from the restored scales at the final resolution.
        let scale = if key.portrait { 2 } else { 1 };
        volume::pack_joint(&mut image, source, sex, key.show_sail, scale);
        volume::pack_cheek(&mut image, [source.width * scale, source.height * scale], sex);
    }
    // Solid swatch below the snout for internal anatomy and ribbon rays.
    let ix = (image.width() as f32 * INNER_UV.x) as usize;
    let iy = (image.height() as f32 * INNER_UV.y) as usize;
    for y in iy-1..=iy+1 {
        for x in ix-1..=ix+1 { image[(x,y)] = Color32::WHITE; }
    }
    image
}

// These masks are independent of a fish's genes. Preparing them once per photograph
// and resolution keeps trigonometry and anatomical measurements out of colour changes.
#[derive(Default, Clone, Copy)]
struct Texel {
    grass_flank: grass::Flank,
    source: [u8; 4],
    body_alpha: u8,
    tail_alpha: u8,
    tone: u8,
    body_accent: u8,
    silver: u8,
    tissue: Tissue,
    operculum: i8,
    lower_fin: u8,
    anal: bool,
    lower_ray: u8,
    head: u8,
    shoulder: u8,
    upper_flank: u8,
    fin_tone: u8,
    fin_accent: u8,
    eye: u8,
    dorsal_alpha: u8,
    flank: u8,
    pearl: u8,
    half: u8,
    saddleback: u8,
    saddle_ray: u8,
    saddle_spot: u8,
    gold: u8,
    maculatus: u8,
    carpet: u8,
    var: u8,
    malinka: u8,
    streaks: u8,
    flank_freckles: u8,
    koi_cap: u8,
    endler_black: u8,
    endler_orange: u8,
    wild_sword_spot: u8,
    wild_sword_blade: u8,
    wild_sword_stripe: u8,
    metal_head: u8,
    tiger_bands: u8,
    dorsal_print: FinPrint,
    tail_print: FinPrint,
}

#[derive(Default, Clone, Copy)]
struct FinPrint {
    veins: Veins,
    lace: u8,
    reticulation: u8,
    spots: u8,
    stipple: u8,
    rays: u8,
    rim: u8,
    outer_rays: u8,
    mosaic: u8,
    radial_spots: u8,
    accent_lobes: u8,
    basal_patch: u8,
    lower_lobe: u8,
    sparse_tail_spots: u8,
    bands: u8,
    copper_bands: u8,
    clear_ray: u8,
}

impl FinPrint {
    // The angle is measured from the fin's insertion. Spots elongate in
    // the direction of the rays and the rim follows the photographed edge.
    fn new(angle: f32, reach: f32, edge: f32, dorsal: bool, footprint: f32) -> Self {
        let bend = (reach * 8.5 + angle * 6.).sin() * 0.60;
        let rays = (angle * 48. + bend + 0.44 * (reach * 18. - angle * 3.).sin()).cos();
        let interruptions = smooth(-0.90, -0.26, (reach * 23. + angle * 6. + bend).cos());
        let fork = smooth(0.55, 0.81, (angle * 81. - reach * 7. + bend).cos())
            * smooth(0.12, 0.72, (angle * 18. + reach * 13.).sin());
        let fine = 0.48 * smooth(0.08, 0.93, (angle * 96. + bend).cos());
        let stipple = spots(reach * 14. + bend * 0.3, angle * 17.5, 0.32);
        // Cells follow the rays and break into smaller islands toward the rim.
        let lanes = angle * 9.6 + 0.39 * (reach * 10. + angle * 2.1).sin();
        let mosaic = spots(reach * 5.3 + bend * 0.57, lanes, 0.53)
            .max(0.72 * smooth(0.48, 0.89, reach) * spots(reach * 12.3, lanes * 1.7, 0.36));
        let loops = pearl_seam(reach * 10.8 + 0.7 * bend, angle * 17.6 + 0.4 * (reach * 17.).sin());
        // Leopard/dragon webs carry dashes stretched along the rays, not round
        // islands: a low reach frequency elongates each cell radially.
        let radial_spots = spots(reach * 2.0 + 0.22 * bend, angle * 10.8 + 0.19 * bend, 0.34);
        let lobe = angle.abs() + 0.11 * (reach * 8. + angle).sin();
        let accent_lobes = smooth(0.19, 0.43, lobe)
            * (1. - smooth(0.83, 1.16, lobe))
            * smooth(0.22, 0.54, reach) * (1. - smooth(0.86, 1.04, edge));
        let sparse_tail_spots = if dorsal { 0. } else {
            spots(reach * 3.45 + 0.28 * (angle * 4.3).sin(),
                angle * 5.8 + 0.32 * (reach * 6.7).sin(), 0.26)
        };
        let spots = spots(reach * 5.2 + bend * 0.32, angle * 10.4 + reach * 0.7, 0.34);
        let opened = smooth(0.025, 0.21, reach);
        Self {
            veins: Veins::sample(angle, reach, edge),
            lace: byte(opened * fine.max(0.66 * stipple)),
            reticulation: byte(opened * loops),
            spots: byte(opened * spots),
            stipple: grass::flecks(angle, reach, dorsal),
            rays: byte(
                opened
                    * (smooth(0.16, 0.63, rays) * (0.22 + 0.78 * interruptions)).max(fork * 0.93),
            ),
            rim: byte(smooth(0.76, 0.97, edge)),
            lower_lobe: byte(smooth(0.08, 0.40, angle) * smooth(0.18, 0.55, reach)),
            outer_rays: byte(smooth(0.16, 0.58, angle.abs()) * smooth(0.19, 0.63, reach)),
            mosaic: byte(opened * mosaic),
            radial_spots: byte(opened * radial_spots),
            accent_lobes: byte(accent_lobes),
            sparse_tail_spots: byte(sparse_tail_spots * opened),
            basal_patch: byte(1. - smooth(0.75, 1.02,
                ((reach - 0.35) / 0.24).powi(2) + ((angle + 0.12) / 0.43).powi(2))),
            bands: byte(opened * smooth(0.05, 0.48, (reach * 22. + 2.7 * bend + (angle * 10.1).sin()).sin())),
            // Five narrow, curved copper bands across the pale caudal of
            // the filmed albino Yellow King Cobra (Zeke, 7:10).
            copper_bands: byte(opened * smooth(0.46, 0.85,
                (reach * 33. + 1.8 * bend + (angle * 8.6).sin()).sin())),
            clear_ray: translucency::fin_ray(angle, reach, edge, dorsal, footprint),
        }
    }

    fn apply(self, rgb: [u8; 3], ink: [u8; 3], marks: u32, strength: u8, cobra: u8) -> [u8; 3] {
        let mut rgb = rgb;
        if marks & MOSAIC != 0 {
            // Light catches the exposed ray between adjacent pigment islands.
            let exposed = mix_channel(0, self.rays, 255 - self.mosaic);
            rgb = mix(rgb, [234, 227, 215], mix_channel(0, exposed, 115));
        }
        if marks & FINE_LACE != 0 {
            // A near-black web keeps its dark base; only pale webs get the light wash.
            let dark_web = rgb.into_iter().max().unwrap() < 107;
            if marks & METAL_HEAD == 0 && !dark_web {
                rgb = mix(rgb, [220, 233, 244], mix_channel(0, 255 - self.rim, 84));
            }
            let lace = if marks & METAL_HEAD != 0 { self.lace.saturating_mul(2) } else { self.lace };
            rgb = mix(rgb, ink, mix_channel(0, lace, strength));
        }
        // On spotted rays the dark pigment occurs in short radial dashes.
        // Preserve the clear web between them even where the two traits coincide.
        let spotted_rays = marks & (BOLD_RAYS | FIN_SPOTS) == (BOLD_RAYS | FIN_SPOTS);
        let (spots, rays) = if spotted_rays {
            (self.radial_spots, 0)
        } else {
            (self.spots, self.rays)
        };
        let mut weight = 0;
        for (motif, coverage) in [
            (FIN_SPOTS, spots),
            (GRASS_STIPPLE, self.stipple),
            (BOLD_RAYS, rays),
            (DARK_RIM, self.rim),
            (COBRA, mix_channel(0, self.reticulation.max(self.stipple / 2), cobra)),
            (MOSAIC, self.mosaic),
            (TIGER_BANDS, self.bands),
        ] {
            if marks & motif != 0 {
                weight = weight.max(coverage);
            }
        }
        mix(rgb, ink, mix_channel(0, weight, strength))
    }

    fn markings(self, marks: u32, cobra: u8) -> u8 {
        let mut density = 0;
        for (flag, mask) in [
            (DARK_RIM, self.rim), (GRASS_STIPPLE, self.stipple),
            (FIN_SPOTS, if marks & (BOLD_RAYS | FIN_SPOTS) == (BOLD_RAYS | FIN_SPOTS) {
                self.radial_spots
            } else {
                self.spots
            }), (BOLD_RAYS, self.rays),
            (MOSAIC, self.mosaic), (FINE_LACE, self.lace),
            (COBRA, mix_channel(0, self.reticulation, cobra)), (TIGER_BANDS, self.bands),
        ] {
            if marks & flag != 0 { density = density.max(mask); }
        }
        density
    }

    fn opacity(self, web: u8, marks: u32, cobra: u8) -> u8 {
        mix_channel(web, 236, self.clear_ray).max(self.markings(marks, cobra))
    }
}

// Region medians measured by the editor's colour picker on the two bundled
// photographs. Preserve the difference from the chosen dye even when it is
// close to the source. A saturated or unrelated dye uses the normal ramp.
#[derive(Clone, Copy)]
struct PhotoTint {
    shift: [i16; 3],
    weight: u8,
}

impl PhotoTint {
    fn new(source: [u8; 3], chosen: [u8; 3]) -> Self {
        let shift = std::array::from_fn(|i| i16::from(chosen[i]) - i16::from(source[i]));
        let distance = shift.map(|v| f32::from(v).powi(2)).into_iter().sum::<f32>().sqrt();
        Self { shift, weight: byte(0.96 * (1. - smooth(0., 95., distance))) }
    }

    fn apply(self, ramp: [u8; 3], source: [u8; 4]) -> [u8; 3] {
        let natural = std::array::from_fn(|i| (i16::from(source[i]) + self.shift[i]).clamp(0, 255) as u8);
        mix(ramp, natural, self.weight)
    }
}

struct PortraitPalette {
    body: PhotoTint,
    head: PhotoTint,
    tail: PhotoTint,
    dorsal: PhotoTint,
}

impl PortraitPalette {
    fn new(dye: &Pigment) -> Self {
        let [body, head, tail, dorsal] = if dye.sex == Sex::Sire.slot() {
            [[118, 111, 103], [118, 112, 81], [177, 4, 3], [166, 7, 2]]
        } else {
            [[137, 122, 97], [125, 114, 95], [192, 72, 17], [179, 98, 55]]
        };
        Self {
            body: PhotoTint::new(body, dye.unlit_body()),
            head: PhotoTint::new(head, dye.head.unwrap_or(dye.unlit_body())),
            tail: PhotoTint::new(tail, dye.fin),
            dorsal: PhotoTint::new(dorsal, dye.dorsal.unwrap_or(dye.fin)),
        }
    }
}

struct Template {
    width: usize,
    height: usize,
    samples: Vec<Texel>,
}

fn template(sex: Sex, small: bool) -> &'static Template {
    static SMALL: [OnceLock<Template>; 2] = [const { OnceLock::new() }; 2];
    static LARGE: [OnceLock<Template>; 2] = [const { OnceLock::new() }; 2];
    if small {
        SMALL[sex.slot()].get_or_init(|| Template::new(skin::reference(sex, true), sex))
    } else {
        LARGE[sex.slot()]
            .get_or_init(|| Template::new(&skin::reduced(skin::reference(sex, false), 2), sex))
    }
}

fn byte(unit: f32) -> u8 {
    (unit.clamp(0., 1.) * 255.).round() as u8
}

fn edited_dorsal(sex: Sex, form: DorsalForm, u: f32, v: f32) -> (u8, u8, u8) {
    let male = sex == Sex::Sire;
    let (start, end, source_height) = if male {
        (0.285, 0.677, 0.19)
    } else {
        (0.304, 0.495, 0.115)
    };
    let q = (u - start) / (end - start);
    if !(0.0..=1.0).contains(&q) {
        return (0, 0, 0);
    }
    let profile = form.height_profile(q);
    let h = (dorsal_base(sex, u) + 0.012 - v) / source_height;
    let edge = smooth(-0.035, 0.015, h)
        * (1. - smooth(profile - 0.025, profile + 0.018, h))
        * smooth(-0.015, 0.045, q)
        * (1. - smooth(0.955, 1.015, q));
    let ray = (0.5 + 0.5 * (q * 28. * std::f32::consts::TAU).cos()).clamp(0., 1.);
    let edge_light = (1. - (h / profile.max(0.02)).clamp(0., 1.)) * 0.36;
    let tone = (120. + 92. * ray + 28. * edge_light).clamp(0., 255.) as u8;
    (byte(edge * 0.94), tone, byte(ray))
}

// The leading and trailing edges in the two source photographs are translucent.
// Their membership follows the photographed insertion, including its pale rays.
pub(super) fn dorsal_base(sex: Sex, u: f32) -> f32 {
    let anchors: &[(f32, f32)] = if sex == Sex::Sire {
        &[
            (0.29, 0.225),
            (0.316, 0.263),
            (0.345, 0.322),
            (0.374, 0.373),
            (0.405, 0.407),
            (0.437, 0.407),
            (0.50, 0.395),
            (0.58, 0.367),
            (0.67, 0.343),
        ]
    } else {
        &[
            (0.305, 0.333),
            (0.33, 0.325),
            (0.36, 0.307),
            (0.39, 0.281),
            (0.419, 0.249),
            (0.453, 0.211),
            (0.477, 0.178),
            (0.495, 0.165),
        ]
    };
    for w in anchors.windows(2) {
        let [(x, y), (end, last)] = [w[0], w[1]];
        if u <= end {
            return y + (last - y) * ((u - x) / (end - x)).clamp(0., 1.);
        }
    }
    anchors[anchors.len() - 1].1
}

pub(super) fn mix_channel(a: u8, b: u8, amount: u8) -> u8 {
    ((u32::from(a) * u32::from(255 - amount) + u32::from(b) * u32::from(amount) + 127) / 255) as u8
}

fn mix(a: [u8; 3], b: [u8; 3], amount: u8) -> [u8; 3] {
    std::array::from_fn(|i| mix_channel(a[i], b[i], amount))
}

fn pigment_range([r, g, b]: [u8; 3]) -> (f32, f32) {
    (f32::from(r.min(g).min(b)), f32::from(r.max(g).max(b)))
}

fn pigment_strength(rgb: [u8; 3]) -> f32 {
    let (low, high) = pigment_range(rgb);
    smooth(27., 82., high - low)
}

fn lit_pigment(rgb: [u8; 3], amount: f32) -> [u8; 3] {
    let strength = pigment_strength(rgb) * amount;
    if strength == 0. {
        return rgb;
    }
    let (low, high) = pigment_range(rgb);
    let floor = low * (1. - 0.76 * strength);
    let peak = high + (255. - high) * 0.68 * strength;
    rgb.map(|c| (floor + (f32::from(c) - low) / (high - low) * (peak - floor)).round() as u8)
}

fn pigment_ramp(base: [u8; 3], highlight: [u8; 3]) -> [[u8; 3]; 256] {
    let shadow = base.map(|c| (u16::from(c) * 21 / 100 + 3) as u8);
    std::array::from_fn(|i| {
        if i < 143 {
            mix(shadow, base, (i * 255 / 143) as u8)
        } else {
            let t = (i - 143) as f32 / 112.;
            let light = t * (0.32 + 0.68 * t);
            mix(base, highlight, byte(light * 0.93))
        }
    })
}

const WHITE_HIGHLIGHT: [u8; 3] = [248, 248, 240];

fn lit_ramp(rgb: [u8; 3], amount: f32) -> [[u8; 3]; 256] {
    let base = lit_pigment(rgb, amount);
    let pigment = pigment_strength(rgb);
    let highlight = mix(base, WHITE_HIGHLIGHT, byte(1. - 0.46 * pigment));
    let ramp = pigment_ramp(base, highlight);
    std::array::from_fn(|i| ramp[i + ((255 - i) as f32 * 0.13 * pigment).round() as usize])
}

fn jitter(x: i32, y: i32) -> f32 {
    let n = (x as u32).wrapping_mul(0x9e3779b9) ^ (y as u32).wrapping_mul(0x85ebca6b);
    let m = (n ^ (n >> 16)).wrapping_mul(0x7feb352d);
    ((m ^ (m >> 15)) & 0xffff) as f32 / 65535.
}

fn spots(x: f32, y: f32, radius: f32) -> f32 {
    let row = y.floor() as i32;
    let x = x + if row & 1 == 0 { 0. } else { 0.5 };
    let col = x.floor() as i32;
    let dx = x.rem_euclid(1.) - (0.31 + 0.38 * jitter(col, row));
    let dy = y.rem_euclid(1.) - (0.31 + 0.38 * jitter(col + 41, row));
    let radius = radius * (0.73 + 0.50 * jitter(col, row + 21));
    1. - smooth(radius * 0.64, radius, (dx * dx + dy * dy).sqrt())
}

fn pearl_seam(x: f32, y: f32) -> f32 {
    let (col, row) = (x.floor() as i32, y.floor() as i32);
    let (mut closest, mut second) = (8_f32, 8_f32);
    for cy in row - 1..=row + 1 {
        for cx in col - 1..=col + 1 {
            let dx = cx as f32 + 0.16 + 0.68 * jitter(cx, cy) - x;
            let dy = cy as f32 + 0.16 + 0.68 * jitter(cx + 71, cy) - y;
            let d = dx * dx + dy * dy;
            if d < closest {
                second = closest;
                closest = d
            } else {
                second = second.min(d)
            }
        }
    }
    1. - smooth(0.035, 0.32, second.sqrt() - closest.sqrt())
}

impl Template {
    fn new(photo: &RgbaImage, sex: Sex) -> Self {
        let width = photo.width() as usize;
        let height = photo.height() as usize;
        let root = tail_root(sex);
        let male = sex == Sex::Sire;
        let (eye_u, eye_v, iris) = iris(sex);
        let aspect = height as f32 / width as f32;
        let left_edge: Vec<_> = (0..photo.height())
            .map(|y| {
                let left = (0..(root * width as f32) as u32)
                    .find(|&x| photo.get_pixel(x, y).0[3] >= 150)
                    .unwrap_or(0);
                left as f32 / width as f32
            })
            .collect();
        let vertical_edges: Vec<_> = (0..photo.width())
            .map(|x| {
                let top = (0..photo.height())
                    .find(|&y| photo.get_pixel(x, y).0[3] >= 150)
                    .unwrap_or(0);
                let bottom = (0..photo.height())
                    .rfind(|&y| photo.get_pixel(x, y).0[3] >= 150)
                    .unwrap_or(photo.height());
                (top as f32 / height as f32, bottom as f32 / height as f32)
            })
            .collect();
        let mut samples = Vec::with_capacity(width * height);
        for (x, y, pixel) in photo.enumerate_pixels() {
            let [r, g, b, a] = pixel.0;
            let u = (x as f32 + 0.5) / width as f32;
            let v = (y as f32 + 0.5) / height as f32;
            let (top, bottom) = body_section(sex, u);
            let round_anal = if !male {
                let q = (u - 0.389) / 0.058;
                let h = (v - bottom) / 0.055;
                1. - smooth(0.74, 1.04, q * q + h * h)
            } else {
                0.
            };
            if a == 0 && round_anal <= 0. {
                samples.push(Texel::default());
                continue;
            }
            let source_alpha = a.max(byte(round_anal));
            let along = (u - root) / (1. - root);
            let across = (v - top) / (bottom - top).max(0.01);
            let dye = ((r as f32 - g.max(b) as f32) / (r as f32).max(1.)).max(0.);
            // The diagonal in the male's photograph is where the caudal overlaps the dorsal.
            let dorsal_seam = if male {
                0.287 + (v - 0.20).max(0.) * 0.49
            } else {
                0.304
            };
            let dorsal = smooth(dorsal_seam, dorsal_seam + 0.013, u)
                * (1.
                    - smooth(
                        if male { 0.66 } else { 0.475 },
                        if male { 0.69 } else { 0.50 },
                        u,
                    ))
                * (1. - smooth(top - 0.008, top + 0.012, v))
                * smooth(0.15, 0.40, dye);
            let body_alpha = smooth(root - 0.017, root - 0.005, u);
            let (start, end) = if male { (0.307, 0.674) } else { (0.307, 0.497) };
            let insertion = dorsal_base(sex, u);
            let in_dorsal = smooth(start - 0.003, start, u)
                * (1. - smooth(end, end + 0.006, u))
                * (1. - smooth(insertion - 0.001, insertion + 0.009, v));
            let flank = smooth(-0.005, 0.035, along)
                * (1. - smooth(0.68, 0.77, along))
                * smooth(0.01, 0.105, across)
                * (1. - smooth(0.86, 0.98, across));
            let half = (1. - smooth(0.43 + 0.05 * across, 0.52 + 0.05 * across, along))
                * (1. - dorsal)
                * smooth(-0.035, 0.04, across)
                * (1. - smooth(0.94, 1.04, across));
            let stem = ((along - 0.055) / 0.18).powi(2) + ((across - 0.47) / 0.57).powi(2);
            let gold =
                (1. - smooth(0.10, 1.18, stem)) * smooth(-0.026, 0.045, along) * (1. - dorsal);
            let dx = u - eye_u;
            let dy = (v - eye_v) * aspect;
            let eye = 1. - smooth(iris, iris * 1.62, (dx * dx + dy * dy).sqrt());
            let patch = |cx: f32, cy: f32, rx: f32, ry: f32| {
                let distance = ((along - cx) / rx).powi(2) + ((across - cy) / ry).powi(2);
                1. - smooth(0.52, 1., distance)
            };
            let luma = |[r, g, b, _]: [u8; 4]| 0.26 * f32::from(r) + 0.56 * f32::from(g) + 0.18 * f32::from(b);
            let tone = luma(pixel.0);
            let step = (photo.width() / 120).max(1);
            let local_light = [(x.saturating_sub(step), y), ((x + step).min(photo.width()-1), y),
                (x, y.saturating_sub(step)), (x, (y + step).min(photo.height()-1))]
                .map(|(x, y)| {
                    let p = photo.get_pixel(x, y).0;
                    if p[3] < 128 { tone } else { luma(p) }
                }).into_iter().sum::<f32>() * 0.25;
            let (anal_joint, pelvic_joint) = if male { (0.636, 0.708) } else { (0.446, 0.536) };
            let joint = if u < anal_joint { anal_joint } else { pelvic_joint };
            let free = (v - bottom).max(0.);
            let lower = if !male && u < anal_joint {
                // The old elliptical fill closes the root only. The entire
                // photographed fan below it belongs to the anal membrane.
                smooth(0.33, 0.35, u) * smooth(-0.006, 0.003, v - bottom)
            } else {
                smooth(0.004, 0.045, free) * (1. - smooth(pelvic_joint, pelvic_joint + 0.025, u))
                    * smooth(if male { 0.47 } else { 0.33 }, if male { 0.49 } else { 0.36 }, u)
            };
            let lower_angle = (free * aspect).atan2((joint - u).max(0.001));
            // Trace the posterior edge of the operculum in the two photographs.
            // Use texels here: a narrow fold falls between the coarse mesh rings.
            let mut operculum = 0;
            if (0.78..0.91).contains(&u) {
                let (x0, y0, dx, dy) = if male {
                    (0.841, 0.467, 0.057, 0.141)
                } else {
                    (0.809, 0.425, 0.071, 0.319)
                };
                let along = (v - y0) / dy;
                let edge = ((u - x0 - dx) / dx).hypot(along);
                let mask = smooth(-0.02, 0.30, along) * (1. - smooth(0.76, 1., (u - x0) / dx))
                    * (1. - smooth(0.79, 0.95, across));
                let crease = 1. - smooth(0., 0.074, (edge - 1.).abs());
                let glint = 1. - smooth(0., 0.105, (edge - 0.89).abs());
                operculum = (mask * (33. * glint - 54. * crease)) as i8;
            }
            let mut t = Texel {
                operculum,
                grass_flank: grass::Flank::sample(along, across, (0.5 * (r as f32 + g as f32)) as u8),
                source: [r, g, b, source_alpha],
                body_alpha: byte(body_alpha * (1. - in_dorsal) * source_alpha as f32 / 255.)
                    .max(byte(round_anal)),
                dorsal_alpha: byte(in_dorsal * a as f32 / 255.),
                tone: tone as u8,
                // Red source membranes are brightest along their photographic rays.
                // Centre this narrower tonal range on the sloping part of the dye ramp.
                fin_tone: ((0.72 * r as f32 + 0.19 * g as f32 + 0.09 * b as f32
                    - if male { 135. } else { 153. })
                    * 1.66
                    + 126.)
                    .clamp(0., 255.) as u8,
                eye: byte(eye),
                shoulder: byte(patch(0.62, 0.34, 0.21, 0.36)),
                upper_flank: byte(smooth(0.01, 0.18, across) * (1. - smooth(0.32, 0.62, across))
                    * smooth(-0.02, 0.09, along) * (1. - smooth(0.87, 0.96, along))),
                silver: byte(smooth(0.48, 0.86, across) * smooth(0.14, 0.55, along)
                    * (1. - smooth(0.96, 1.10, across))),
                tissue: Tissue::sample(along, across, bottom - top, !male, tone - local_light),
                lower_fin: byte(lower),
                head: byte(
                    smooth(0.77, 0.83, u)
                        * (1. - smooth(0.98, 1.02, u))
                        * smooth(-0.04, 0.08, across)
                        * (1. - smooth(0.86, 0.98, across))
                        * source_alpha as f32 / 255.,
                ),
                anal: u < anal_joint,
                lower_ray: if lower > 0. {
                    byte(0.65 * smooth(0.52, 0.99, (lower_angle * if male { 22. } else { 32. }).cos())
                        + 0.35 * smooth(-12., 25., tone - local_light))
                } else { 0 },
                flank: byte(flank),
                body_accent: byte(
                    smooth(0.09, 0.26, along)
                        * (1. - smooth(0.60, 0.81, along))
                        * smooth(0.03, 0.19, across)
                        * (1. - smooth(0.58, 0.93, across)),
                ),
                half: byte(half),
                saddleback: byte((1. - smooth(0.23, 0.61, across))
                    * (1. - smooth(0.31, 0.54, along + 0.16 * across))),
                saddle_spot: byte(patch(0.62, 0.52, 0.10, 0.15)),
                gold: byte(gold),
                koi_cap: byte(patch(0.91, 0.18, 0.21, 0.56) * (1. - dorsal)),
                endler_black: if male {
                    byte(patch(0.60, 0.50, 0.16, 0.27).max(patch(0.15, 0.50, 0.11, 0.23)) * flank)
                } else { 0 },
                endler_orange: if male {
                    byte(patch(0.76, 0.45, 0.15, 0.24).max(patch(0.40, 0.58, 0.19, 0.26)) * flank)
                } else { 0 },
                wild_sword_spot: byte(patch(0.457, 0.30, 0.053, 0.15)
                    .max(0.80 * patch(0.493, 0.27, 0.036, 0.13)) * flank),
                metal_head: byte(smooth(0.37, 0.54, along) * patch(0.83, 0.36, 0.38, 0.54)),
                tiger_bands: byte(flank * smooth(0.18, 0.57, (along * 40. + (across * 5.).sin()).cos())
                    * (1. - smooth(0.40, 0.68, along))),
                ..Default::default()
            };
            if flank > 0. {
                let nx = along * 23. + 0.38 * (across * 8.2 + along * 6.4).sin();
                let ny = (v - 0.5) * aspect * 55. + 0.39 * (along * 17. - across * 2.).sin();
                let light = smooth(0.01, 0.40, across)
                    * (1. - smooth(0.59, 0.96, across))
                    * (0.77 + 0.23 * (along * 16. + 2.7 * across).sin());
                t.flank = byte(flank * light * if male { 1. } else { 0.70 });
                t.pearl = byte(f32::from(t.flank) / 255. * pearl_seam(nx, ny));
                t.flank_freckles = byte(
                    flank
                        * (1. - smooth(0.34, 0.56, along))
                        * spots(nx * 1.15 + 0.38 * (across * 17.).sin(), ny * 1.2, 0.38),
                );
            }
            if t.dorsal_alpha > 0 {
                let span = end - start;
                let back = (end - u).max(0.001);
                let rise = (insertion - v).max(0.) * aspect;
                let reach = back.hypot(rise) / span;
                let edge = (insertion - v) / (insertion - vertical_edges[x as usize].0).max(0.012);
                t.dorsal_print = FinPrint::new(rise.atan2(back), reach, edge, true, 1. / (width as f32 * span));
            }
            if dorsal > 0. {
                let (cx, cy, rx, ry) = if male {
                    (0.489, 0.282, 0.044, 0.055)
                } else {
                    (0.382, 0.162, 0.034, 0.069)
                };
                let d = ((u - cx) / rx).powi(2) + ((v - cy) / ry + 0.19 * (u - cx) / rx).powi(2);
                t.maculatus = byte(dorsal * (1. - smooth(0.48, 1., d)));
            }
            if u < root + 0.014 {
                let reach = (root - u) / root;
                let ray = (v - if male { 0.50 } else { 0.535 }) / (0.14 + 0.42 * reach.max(0.));
                let membrane = if male { 0.72 } else { 0.48 }
                    + f32::from(t.fin_tone) / 255. * 0.25
                    + 0.12 * (1. - smooth(0.02, 0.78, reach));
                t.tail_alpha = byte(a as f32 / 255. * membrane.min(1.));
                let back = (root - u).max(0.001);
                let center = if male { 0.501 } else { 0.539 };
                let offset = (v - center) * aspect;
                let centre_band = 0.10 + 0.19 * reach.max(0.);
                t.saddle_ray = byte(1. - smooth(centre_band * 0.65, centre_band, offset.abs()));
                let (top, bottom) = vertical_edges[x as usize];
                let side = if v < center {
                    center - top
                } else {
                    bottom - center
                };
                let across_web = (v - center) / side.max(0.025);
                let edge = (back / (root - left_edge[y as usize]).max(0.025)).max(across_web.abs());
                t.tail_print = FinPrint::new(offset.atan2(back), back.hypot(offset) / root, edge, false, 1. / (width as f32 * root));
                t.wild_sword_blade = byte(smooth(0.39, 0.66, across_web.abs()));
                // Yellow cells occupy the inside of the shorter upper blade.
                let upper = -across_web;
                t.wild_sword_stripe = byte(smooth(0.43, 0.60, upper)
                    * (1. - smooth(0.71, 0.86, upper))
                    * smooth(0.12, 0.29, reach) * (1. - smooth(0.69, 0.95, reach)));
                let boundary = 0.50 + 0.11 * (ray * 7.8).sin() + 0.04 * (ray * 16.3).sin();
                t.fin_accent = byte(smooth(boundary - 0.06, boundary + 0.07, reach));
                let carpet = spots(
                    reach * 11. + 0.3 * (ray * 8.).sin(),
                    ray * 5.2 + 0.4 * (reach * 12.).sin(),
                    0.43,
                );
                t.carpet = byte(carpet);
                // Khoo fig. 1A–B: separate dark marks follow the male's rays.
                // The female shows fewer spots beyond a light caudal base.
                t.var = if male {
                    t.tail_print.radial_spots
                } else {
                    mix_channel(0, t.tail_print.sparse_tail_spots, byte(smooth(0.19, 0.42, reach)))
                };
                t.malinka = byte(spots(reach * 6.4 + 0.4 * (ray * 4.).sin(), ray * 3.8, 0.24));
                t.streaks = byte(spots(
                    reach * 3.6 + 0.7 * (ray * 3.1).sin(),
                    ray * 8.2 + reach * 2.,
                    0.38,
                ));
            }
            samples.push(t);
        }
        Self {
            width,
            height,
            samples,
        }
    }

    // Keep the expensive inheritance masks at their normal resolution.
    // Restore only the photographic frequencies lost in the 2x reduction,
    // leaving inherited colour, markings, opacity and atlas UVs intact.
    fn portrait(&self, image: &ColorImage, sex: Sex, dye: &Pigment) -> ColorImage {
        let mut out = ColorImage::filled([image.width() * 2, image.height() * 2], Color32::TRANSPARENT);
        // Pixel centres are one quarter of a source texel from the nearest
        // sample. Interpolate premultiplied colours, including at the silhouette.
        let neighbour = |x: usize, n: usize| {
            if x % 2 == 0 { (x / 2).saturating_sub(1) } else { (x / 2 + 1).min(n - 1) }
        };
        let blend = |a: u8, b: u8, c: u8, d: u8| {
            ((9 * u16::from(a) + 3 * (u16::from(b) + u16::from(c)) + u16::from(d) + 8) / 16) as u8
        };
        for y in 0..out.height() {
            let other_y = neighbour(y, image.height());
            for x in 0..out.width() {
                let other_x = neighbour(x, image.width());
                let a = image[(x / 2, y / 2)];
                let b = image[(other_x, y / 2)];
                let c = image[(x / 2, other_y)];
                let d = image[(other_x, other_y)];
                if a.a() | b.a() | c.a() | d.a() == 0 { continue; }
                let [r, g, b, alpha] = std::array::from_fn(|i| blend(a[i], b[i], c[i], d[i]));
                out[(x, y)] = Color32::from_rgba_premultiplied(r, g, b, alpha);
            }
        }

        let photo = skin::reference(sex, false);
        let palette = PortraitPalette::new(dye);
        for (x, y, pixel) in photo.enumerate_pixels() {
            let [r, g, b, alpha] = pixel.0;
            if alpha < 192 { continue; }
            let (x, y) = (x as usize, y as usize);
            let sample = |x: usize, y: usize| &self.samples[y * self.width + x];
            let t = sample(x / 2, y / 2);
            if t.source[3] < 192 { continue; }
            let (nx, ny) = (neighbour(x, self.width), neighbour(y, self.height));
            let (right, below, corner) = (sample(nx, y / 2), sample(x / 2, ny), sample(nx, ny));
            if right.source[3].min(below.source[3]).min(corner.source[3]) < 128 { continue; }

            let restore = |colour: &mut Color32, light: f32, base: u8, strength: f32, natural: u8| {
                let delta = ((light - f32::from(base)) * strength).clamp(-50., 65.);
                let rgba = colour.to_srgba_unmultiplied();
                let [r, g, b] = std::array::from_fn(|i| {
                    let detail = if natural == 0 {
                        delta
                    } else {
                        // The original glints are not neutral: neighbouring scales
                        // reflect blue, bronze and silver even on an unmarked flank.
                        let low = blend(t.source[i], right.source[i], below.source[i], corner.source[i]);
                        let high = f32::from(pixel[i]) - f32::from(low);
                        delta + (high - delta) * f32::from(natural) / 255.
                    };
                    (f32::from(rgba[i]) + detail).round() as u8
                });
                *colour = Color32::from_rgba_unmultiplied(r, g, b, rgba[3]);
            };
            if t.body_alpha > 128 {
                let colour = &mut out[(x, y)];
                if t.eye == 255 {
                    let [r, g, b] = dye.eye([r, g, b]);
                    *colour = Color32::from_rgba_unmultiplied(r, g, b, colour.a());
                } else {
                    let light = 0.26 * f32::from(r) + 0.56 * f32::from(g) + 0.18 * f32::from(b);
                    let base = blend(t.tone, right.tone, below.tone, corner.tone);
                    let head = if dye.head.is_some() { t.head } else { 0 };
                    let natural = mix_channel(palette.body.weight, palette.head.weight, head);
                    restore(colour, light, base, 0.72, mix_channel(natural, 0, t.lower_fin));
                }
            }
            if t.tail_alpha > 0 || t.dorsal_alpha > 0 {
                let light = 0.72 * f32::from(r) + 0.19 * f32::from(g) + 0.09 * f32::from(b);
                let centre = if sex == Sex::Sire { 135. } else { 153. };
                let light = ((light - centre) * 1.66 + 126.).clamp(0., 255.);
                let base = blend(t.fin_tone, right.fin_tone, below.fin_tone, corner.fin_tone);
                let tail_x = self.width * 2 + x;
                let dorsal_y = self.height * 2 + y;
                if t.tail_alpha > 0 && tail_x < out.width() {
                    restore(&mut out[(tail_x, y)], light, base, 0.38, palette.tail.weight);
                }
                if t.dorsal_alpha > 0 && dorsal_y < out.height() {
                    restore(&mut out[(x, dorsal_y)], light, base, 0.38, palette.dorsal.weight);
                }
            }
        }
        out
    }

    fn color(&self, dye: Pigment) -> ColorImage {
        let width = self.width + self.width / 2;
        let mut image =
            ColorImage::filled([width, self.height + self.height / 2], Color32::TRANSPARENT);
        let (main, dorsal) = image.pixels.split_at_mut(width * self.height);
        let female = dye.sex == Sex::Dam.slot();
        let portrait = dye.portrait.then(|| PortraitPalette::new(&dye));
        let albino = dye.marks & ALBINO != 0;
        let finish = if albino || dye.grass.is_some() {
            Finish::Plain
        } else {
            Finish::select(dye.marks, dye.fin)
        };
        let dorsal_finish = match (finish, dye.dorsal) {
            (Finish::Scarlet, Some([r, _, b])) if b > r => Finish::Plain,
            (Finish::Cobalt, Some([r, _, b])) if r > b => Finish::Plain,
            _ => finish,
        };
        let warm_dorsal = dye.dorsal.is_some_and(|[r, _, b]| r > b);
        let koi = dye.marks & KOI_CAP != 0;
        let cobra = dye.marks & COBRA != 0;
        let cobra_flank = 255 - dye.line_pigments.plain_cobra_flank;
        let endler = dye.marks & ENDLER_PATCHES != 0 && !female;
        let wild = dye.marks & WILD_PATCHES != 0 && !female;
        let wild_sword_flank = if wild { dye.line_pigments.wild_double_sword_flank } else { 0 };
        let red_flank = dye.marks & RED_FLANK != 0;
        let unlit_body = dye.unlit_body();
        let sheer_body = dye.marks & SHEER_BODY != 0;
        let [red, green, blue] = unlit_body;
        let pale_sheer_body = sheer_body && red.min(green).min(blue) >= 180 && blue > green;
        let tissue = dye.material();
        let reference = ReferenceDye::for_body(tissue, female);
        let clear_female_fins = female && matches!(tissue, Some(Material::RedEndler | Material::PaleLace));
        let tissue_markings = [
            (HALF_BLACK, dye.half_black_strength),
            (COBRA, mix_channel(0, 176, cobra_flank)),
            (TIGER_BANDS, 188),
            (METAL_HEAD, 173),
            (PEARL, 130),
            (SADDLEBACK_BAND, 195),
        ].map(|(mark, opacity)| if dye.marks & mark != 0 { opacity } else { 0 });
        let body = if pale_sheer_body {
            // Light through pale tissue lifts the shadows while the scales retain
            // their texture. The cool highlights blend into the flank colour.
            let ramp = pigment_ramp(unlit_body, [253, 242, 255]);
            std::array::from_fn(|tone| ramp[tone + (255 - tone) / 3])
        } else {
            lit_ramp(unlit_body, if female { 0.50 } else { 0.70 })
        };
        let amber = byte(smooth(20., 75., f32::from(unlit_body[0].saturating_sub(unlit_body[1])))
            * smooth(20., 70., f32::from(unlit_body[1].saturating_sub(unlit_body[2]))));
        let silver_flank = pigment_ramp([168, 168, 153], WHITE_HIGHLIGHT);
        let body_accent = dye
            .body_accent
            .map(|rgb| lit_ramp(rgb, if female { 0.81 } else { 0.99 }));
        let head_ramp = dye.head.map(|rgb| lit_ramp(rgb, if female { 0.50 } else { 0.70 }));
        let fin_strength = if female { 0.84 } else { 1. };
        let fin_ramp = |rgb: [u8; 3]| {
            let low = *rgb.iter().min().unwrap();
            if dye.grass.is_some() {
                let ramp = pigment_ramp(rgb, [228, 229, 237]);
                // Light passes through the web between rays. Reserve the dark
                // values for pigment cells rather than shading the whole fin.
                std::array::from_fn(|i| ramp[52 + i * 203 / 255])
            } else if albino && sheer_body && rgb[2] > rgb[0] {
                // The tissues of the sky-blue and pink albinos show through their rays.
                pigment_ramp(mix(rgb, [197, 193, 202], 72), [238, 235, 241])
            } else if low > 183 {
                // A milk-white membrane scatters light even between the fin rays.
                let ramp = lit_ramp(rgb, fin_strength);
                let lift = smooth(183., 240., f32::from(low));
                std::array::from_fn(|i| ramp[i + ((255 - i) as f32 * 0.35 * lift) as usize])
            } else {
                lit_ramp(rgb, fin_strength)
            }
        };
        let fin = fin_ramp(dye.fin);
        let anal_ramp = dye.anal.map(fin_ramp);
        let pelvic_ramp = dye.pelvic.map(fin_ramp);
        let dorsal_dye = dye.dorsal.map(fin_ramp);
        let dorsal_ramp = dorsal_dye.as_ref().unwrap_or(&fin);
        let patterned = dye.marks
            & (FINE_LACE | FIN_SPOTS | GRASS_STIPPLE | BOLD_RAYS | DARK_RIM | COBRA | MOSAIC | TIGER_BANDS)
            != 0;
        let print_strength = if female { 169 } else { 233 };
        let flank_print_strength = if dye.marks & (BOLD_RAYS | FINE_LACE | FIN_SPOTS) == BOLD_RAYS {
            mix_channel(print_strength, 0, dye.line_pigments.plain_ray_flank)
        } else {
            print_strength
        };
        let eagle_rays = dye.marks & (BOLD_RAYS | DARK_RIM) == (BOLD_RAYS | DARK_RIM);
        let membrane = |pigment: [u8; 3], dorsal: bool| {
            let (low, high) = pigment_range(pigment);
            let ink = pigment_strength(pigment).max(1. - smooth(48., 143., high));
            if dye.marks & SHEER_FINS != 0 {
                byte(0.13 + 0.39 * ink + if dorsal { 0.03 } else { 0. })
            } else if dye.grass.is_some() {
                if female { 152 } else { 189 }
            } else {
                // Milk-white web scatters light, too. Markings and rays are denser.
                byte(0.63 + 0.30 * ink.max(smooth(174., 230., low)))
            }
        };
        let tail_web = membrane(dye.fin, false);
        let dorsal_web = membrane(dye.dorsal.unwrap_or(dye.fin), true);
        let sparse_body = if sheer_body || dye.age.pigment() == 0. { 0 } else {
            let (low, high) = pigment_range(unlit_body);
            byte(smooth(140., 218., low) * (1. - smooth(48., 110., high-low))
                * if albino || dye.marks & SHEER_FINS != 0 { 0.63 } else { 0.32 })
        };
        let ink = |[r, g, b]: [u8; 3]| {
            if dye.marks & FIN_SPOTS != 0 && r.max(g).max(b) < 107 {
                return [194, 197, 223];
            }
            // Black lace carries light pigment lines on a near-black web.
            if dye.marks & FINE_LACE != 0 && r.max(g).max(b) < 107 {
                return [194, 197, 223];
            }
            if albino && dye.marks & MOSAIC != 0 { [217, 76, 45] } else if albino { [156, 103, 71] } else { [r / 10 + 5, g / 10 + 7, b / 7 + 11] }
        };
        let spotted_rays = dye.marks & (BOLD_RAYS | FIN_SPOTS) == (BOLD_RAYS | FIN_SPOTS);
        let tail_ink = ink(dye.fin);
        let ray_ink = dye.line_pigments.caudal_rays.map(|(rgb, dose)| mix(tail_ink, rgb, dose));
        let lace_ink = dye.line_pigments.caudal_lace.map(|(rgb, dose)| mix(tail_ink, rgb, dose));
        let grass_ink = dye.line_pigments.caudal_grass.map(|(rgb, dose)| mix(tail_ink, rgb, dose));
        let red_back = if !female && dye.grass == Some(GrassColour::Red) {
            185
        } else { dye.line_pigments.red_back };
        let dorsal_cobra = 255 - dye.line_pigments.plain_dorsal;
        let dorsal_ink = ink(dye.dorsal.unwrap_or(dye.fin));
        let mut dorsal_marks = dorsal_finish.remaining_marks(dye.marks);
        let dorsal_ray_ink = dye.line_pigments.dorsal_rays
            .filter(|_| dorsal_marks & (BOLD_RAYS | FIN_SPOTS) == BOLD_RAYS)
            .map(|(rgb, dose)| mix(dorsal_ink, rgb, dose));
        if dorsal_ray_ink.is_some() {
            dorsal_marks &= !BOLD_RAYS;
        }
        let accent = dye.fin_accent.map(|rgb| lit_ramp(rgb, fin_strength));
        let pale_patch = dye.marks & HALF_BLACK != 0
            && dye.fin.into_iter().max().unwrap() < 100
            && dye.fin_accent.is_some_and(|color| color.into_iter().all(|c| c > 170));
        let strength = pigment_strength(dye.fin).max(dye.fin_accent.map_or(0., pigment_strength));
        let membrane_colour = byte(strength * if female { 0.49 } else { 0.78 });
        let warm = dye.body[0].saturating_sub(dye.body[2]);
        let luster = pigment_ramp(
            mix([205, 198, 154], [243, 226, 166], warm.saturating_mul(3)),
            WHITE_HIGHLIGHT,
        );
        let gold = pigment_ramp([238, 174, 48], WHITE_HIGHLIGHT);
        let pale_pearl = dye.marks & GOLD_PEDUNCLE != 0;
        let photographic_tint = byte(0.10 * (1. - 0.56 * pigment_strength(unlit_body)));
        let growth = byte(dye.age.pigment());
        let young_caudal = dye.line_pigments.juvenile_caudal.and_then(|(rgb, dose)| {
            let week = f32::from(dye.age.week());
            let visibility = smooth(2., 5., week) * (1. - smooth(8., 12., week));
            let amount = mix_channel(0, dose, byte(visibility));
            (amount > 0).then(|| (
                lit_ramp(rgb, fin_strength).map(|rgb| dye.cover_pigments.shade(rgb)),
                amount,
            ))
        });
        let fry_flank = if albino {
            [190, 166, 156]
        } else if dye.blond {
            [179, 167, 129]
        } else {
            [125, 135, 127]
        };
        let fry_body = |tone| mix(fry_flank, [228, 231, 212], tone);
        let fry_fin = |tone| mix([138, 156, 148], [218, 227, 211], tone);
        // Both atlas pieces approach the same tissue opacity at the peduncle.
        // The free caudal membrane transmits more light than the head and trunk.
        let young_columns: Vec<_> = if growth == 255 {
            Vec::new()
        } else {
            let root = tail_root(if female { Sex::Dam } else { Sex::Sire });
            (0..self.width).map(|x| {
                let u = (x as f32 + 0.5) / self.width as f32;
                let along = (u - root) / (1. - root);
                let stem = smooth(0.34, 0.87, u / root);
                let tissue = 0.41 + 0.19 * smooth(0., 0.43, along) + 0.16 * smooth(0.65, 0.85, along);
                (byte(tissue), byte(0.19 + 0.24 * stem), byte(stem))
            }).collect()
        };
        let flank_spot = dye.flank_spot.map(|spot| {
            let root = tail_root(if female { Sex::Dam } else { Sex::Sire });
            let trunk = self.width as f32 * (1. - root);
            let height = self.height as f32;
            let center = [
                root * self.width as f32 + trunk * f32::from(spot.center[0]) / 100.,
                height * f32::from(spot.center[1]) / 100.,
            ];
            let radius = [
                trunk * f32::from(spot.radii[0]) / 100.,
                height * f32::from(spot.radii[1]) / 100.,
            ];
            (spot.rgb, center, radius)
        });
        for (y, row) in self.samples.chunks_exact(self.width).enumerate() {
            let target = &mut main[y * width..(y + 1) * width];
            for (x, t) in row.iter().enumerate() {
                let edited = dye.dorsal_form != DorsalForm::Natural;
                let (edited_alpha, edited_tone, edited_ray) = if edited {
                    edited_dorsal(
                        if female { Sex::Dam } else { Sex::Sire },
                        dye.dorsal_form,
                        (x as f32 + 0.5) / self.width as f32,
                        (y as f32 + 0.5) / self.height as f32,
                    )
                } else {
                    (0, t.fin_tone, 0)
                };
                let dorsal_alpha = if edited { edited_alpha } else { t.dorsal_alpha };
                let synthetic_dorsal = edited && t.dorsal_alpha == 0 && dorsal_alpha > 0;
                let fin_tone = if synthetic_dorsal { edited_tone } else { t.fin_tone };
                if t.body_alpha > 0 {
                    let natural = [t.source[0], t.source[1], t.source[2]];
                    let tone = t.tone as usize;
                    let mut rgb = mix(body[tone], natural, photographic_tint);
                    if cobra && finish != Finish::Snakeskin {
                        // Structural colour catches the light on the flank. The cheek,
                        // belly and scales between the markings remain pale.
                        rgb = mix(silver_flank[tone], rgb, 55 + t.flank / 2);
                    }
                    if let Some(accent) = &body_accent {
                        rgb = mix(rgb, accent[tone], t.body_accent);
                    }
                    let silver = mix([t.tone; 3], [229, 231, 223], 95);
                    let silver = mix(silver, mix([195, 112, 54], [255, 210, 140], t.tone), amber);
                    let silver_weight = mix_channel(0, t.silver, red.max(blue));
                    // A fully red albino keeps its erythrophores: scale silver must
                    // not wash the red body out to pink/white.
                    let red_albino = albino && red > green.saturating_add(40) && red > blue.saturating_add(40);
                    let weight = if pale_sheer_body || red_albino { silver_weight / 3 } else { silver_weight };
                    rgb = mix(rgb, silver, weight);
                    if let Some(palette) = &portrait {
                        // Retain the accent between silver scales, then paint the
                        // inherited markings over this photographic base.
                        let accent = if body_accent.is_some() { t.body_accent } else { 0 };
                        rgb = mix(palette.body.apply(rgb, t.source), rgb, accent);
                    }
                    let white_body = dye.line_pigments.white_body;
                    if white_body != 0 {
                        rgb = mix(rgb, t.tissue.white_body(female).0, white_body);
                    }
                    if amber > 0 {
                        let highlight = mix([213, 125, 31], [255, 201, 69], t.tone);
                        rgb = mix(rgb, highlight, mix_channel(0, t.upper_flank.max(t.shoulder), amber));
                    }
                    if let Some(form) = dye.grass {
                        rgb = t.grass_flank.paint(rgb, t.tone, form, female, albino);
                    }
                    if red_back > 0 {
                        let vermilion = mix([162, 46, 36], [241, 97, 68], t.tone);
                        rgb = mix(rgb, vermilion, mix_channel(0, t.upper_flank, red_back));
                    }
                    let mut white_ink_coverage = 0;
                    if dye.marks & HALF_BLACK != 0 {
                        let ordinary_ink = [11 + t.tone / 9, 15 + t.tone / 7, 22 + t.tone / 5];
                        let ordinary = mix(rgb, ordinary_ink, mix_channel(0, t.half, dye.half_black_strength));
                        if white_body != 0 {
                            let (ink, coverage) = t.tissue.white_stock_half(female);
                            white_ink_coverage = mix_channel(0, coverage, dye.half_black_strength);
                            rgb = mix(ordinary, mix(rgb, ink, white_ink_coverage), white_body);
                        } else {
                            rgb = ordinary;
                        }
                    }
                    if dye.marks & PEARL != 0 {
                        let shadow = if pale_pearl || finish == Finish::Golden {
                            25
                        } else {
                            153 - u16::from(warm.min(120))
                        };
                        rgb = mix(rgb, [29, 33, 28], (u16::from(t.flank) * shadow / 255) as u8);
                        let gleam = if pale_pearl { 85 } else { 164 };
                        rgb = mix(
                            rgb,
                            luster[t.tone as usize],
                            (u16::from(t.pearl) * gleam / 255) as u8,
                        );
                    }
                    if finish == Finish::Scarlet {
                        let wine = mix([64, 36, 49], [160, 93, 73], t.tone);
                        rgb = mix(rgb, wine, mix_channel(0, t.upper_flank, print_strength / 2));
                    } else if finish == Finish::Turquoise || finish == Finish::Zebra {
                        let blue = mix([20, 29, 51], [59, 97, 144], t.tone);
                        rgb = mix(rgb, blue, mix_channel(0, t.shoulder, print_strength));
                    }
                    if dye.marks & GOLD_PEDUNCLE != 0 {
                        rgb = mix(rgb, gold[t.tone as usize], t.gold);
                    }
                    if dye.marks & COBRA != 0 {
                        let cobra_ink = if albino { [177, 121, 79] } else { [20, 54, 40] };
                        let colour = mix(cobra_ink, fin[tone], if albino { 127 } else { 52 });
                        let strength = mix_channel(0, print_strength, cobra_flank);
                        rgb = mix(rgb, colour, mix_channel(0, t.pearl, strength));
                    }
                    if finish == Finish::Snakeskin {
                        rgb = mix(rgb, [66, 42, 37], mix_channel(0, t.tiger_bands, print_strength));
                    }
                    if dye.marks & (FINE_LACE | BOLD_RAYS | FIN_SPOTS) != 0 {
                        let scale_light = match finish {
                            Finish::Cobalt => Some(([57, 77, 122], [166, 194, 216])),
                            Finish::Turquoise => Some(([29, 54, 74], [75, 208, 181])),
                            Finish::Zebra => Some(([41, 63, 76], [100, 188, 181])),
                            Finish::BlueLace => Some(([30, 49, 91], [138, 183, 224])),
                            _ => None,
                        };
                        if let Some((shadow, light)) = scale_light {
                            let reflection = mix(shadow, light, t.tone);
                            rgb = mix(rgb, reflection, mix_channel(0, t.flank, print_strength));
                            rgb = mix(rgb, light, mix_channel(0, t.pearl, print_strength));
                        }
                        if finish != Finish::Golden {
                            let (scales, coverage) = if spotted_rays {
                                // Most scales stay dark; only bright facets catch the light.
                                (mix(rgb, [174, 220, 204], t.tone), print_strength / 2)
                            } else {
                                (tail_ink, flank_print_strength)
                            };
                            rgb = mix(rgb, scales, mix_channel(0, t.flank_freckles, coverage));
                        }
                    }
                    if koi {
                        let strength = mix_channel(0, t.koi_cap, if female { 207 } else { 246 });
                        rgb = mix(rgb, [249, 76 + t.tone / 3, 23 + t.tone / 6], strength);
                    }
                    if dye.marks & SADDLEBACK_BAND != 0 {
                        let shade = [18 + t.tone / 10, 24 + t.tone / 8, 32 + t.tone / 7];
                        rgb = mix(rgb, shade, t.saddleback);
                    }
                    if dye.marks & BLUE_CAP != 0 {
                        let sheen = mix([42, 86, 148], [136, 213, 255], t.tone);
                        let blue_mask = mix_channel(0, t.upper_flank, 185)
                            .max(mix_channel(0, t.koi_cap, 112));
                        rgb = mix(rgb, sheen, blue_mask);
                        rgb = mix(rgb, [236, 107 + t.tone / 5, 34], t.saddle_spot);
                    }
                    if dye.silverado_red {
                        let shine = t.tone / 3;
                        rgb = mix(rgb, [156 + shine, 158 + shine, 153 + shine], t.metal_head);
                    } else if dye.marks & METAL_HEAD != 0 {
                        let shine = t.tone / 2;
                        let strength = t.metal_head;
                        let neutral = [87 + shine, 105 + shine, 137u8.saturating_add(shine)];
                        let metal = dye.line_pigments.metal_head.map_or(neutral, |(tint, dose)| {
                            mix(neutral, tint.map(|c| c.saturating_add(t.tone / 5)), dose)
                        });
                        rgb = mix(rgb, metal, if spotted_rays { strength / 3 } else { strength });
                    }
                    if dye.marks & TIGER_BANDS != 0 {
                        rgb = mix(rgb, [21, 55, 91], mix_channel(0, t.tiger_bands, print_strength));
                    }
                    if endler || wild {
                        let spot = if albino { [169, 91, 89] } else { mix([15, 28, 25], [22, 30, 48], wild_sword_flank) };
                        rgb = mix(rgb, spot, mix_channel(t.endler_black, t.wild_sword_spot, wild_sword_flank));
                        let orange = mix_channel(t.endler_orange, 0, wild_sword_flank);
                        rgb = mix(rgb, [255, 76 + t.tone / 4, 19], orange);
                    }
                    let mut alpha = t.body_alpha;
                    let red_stripe = if red_flank { t.tissue.red_flank() } else { 0 };
                    if red_stripe > 0 {
                        let vermilion = mix([238, 52, 75], [255, 119, 36], t.upper_flank.max(t.tone / 2));
                        rgb = mix(rgb, vermilion, red_stripe);
                    }
                    if let Some(material) = tissue {
                        let cap = if koi && reference.is_none() { t.koi_cap } else { 0 };
                        let marks = [t.half, t.pearl, t.tiger_bands, t.metal_head, t.pearl, t.saddleback]
                            .into_iter().zip(tissue_markings)
                            .map(|(mask, opacity)| mix_channel(0, mask, opacity))
                            .max().unwrap_or(0);
                        let stripe = if reference.is_none() { red_stripe } else { 0 };
                        let protected = t.eye.max(cap).max(stripe).max(marks);
                        let (surface, opacity) = material.body(t.tissue, rgb, protected, dye.tissue_depth_pct, t.tone, female, reference);
                        rgb = surface;
                        alpha = mix_channel(0, alpha, opacity);
                    } else if sparse_body > 0 {
                        let dark = if dye.marks & HALF_BLACK != 0 { t.half } else { 0 };
                        let protected = t.eye.max(dark).max(if koi { t.koi_cap } else { 0 });
                        alpha = mix_channel(0, alpha, t.tissue.local_opacity(sparse_body, protected));
                    }
                    if white_body != 0 && growth != 0 {
                        let density = mix_channel(t.tissue.white_body(female).1, 255, t.eye.max(white_ink_coverage));
                        alpha = mix_channel(alpha, mix_channel(0, t.body_alpha, density), mix_channel(0, white_body, growth));
                    }
                    if t.lower_fin > 0 && growth != 0 {
                        let ray = t.lower_ray;
                        let clear = tissue.is_some() || dye.marks & SHEER_FINS != 0;
                        // The folded gonopodium has a denser core than the
                        // female anal fan; paired pelvic membranes are finer.
                        let core = if t.anal && !female { 91 } else if t.anal { 32 } else { 22 };
                        let density = if clear {
                            core + ray / 2
                        } else if t.anal {
                            // Preserve the photographed opaque anal core used
                            // to identify sex in the magnified brood view.
                            246 + ray / 29
                        } else {
                            164 + ray / 3
                        };
                        let edge = match tissue {
                            Some(Material::AlbinoKoi | Material::GlassKoi) => [228, 198, 185],
                            Some(Material::RedEndler) if !t.anal => [185, 183, 219],
                            _ => [203, 210, 216],
                        };
                        let fin = mix([115, 135, 151], edge, ray);
                        let region_ramp = if t.anal {
                            anal_ramp.as_ref()
                        } else {
                            pelvic_ramp.as_ref()
                        };
                        let mut colour = region_ramp.map_or_else(
                            || if clear { fin } else { mix(fin, rgb, 113) },
                            |ramp| ramp[ray as usize],
                        );
                        let mut density = density;
                        if dye.line_pigments.white_caudal != 0 {
                            let (web, opacity) = white_web(female, ray);
                            colour = mix(colour, web, dye.line_pigments.white_caudal);
                            density = mix_channel(density, opacity, dye.line_pigments.white_caudal);
                        }
                        let free = mix_channel(0, t.lower_fin, growth);
                        rgb = mix(rgb, colour, free);
                        alpha = mix_channel(alpha, mix_channel(0, t.body_alpha, density), free);
                    }
                    if let Some((colour, [cx, cy], [rx, ry])) = flank_spot {
                        let dx = (x as f32 + 0.5 - cx) / rx;
                        let dy = (y as f32 + 0.5 - cy) / ry;
                        let coverage = byte(0.78 * (1. - smooth(0.45, 1., dx * dx + dy * dy)));
                        if coverage > 0 {
                            let shade = mix(colour, [207, 183, 166], t.tone / 3);
                            rgb = mix(rgb, shade, mix_channel(0, coverage, 255 - t.lower_fin));
                        }
                    }
                    rgb = dye.cover_pigments.shade(rgb);
                    if let Some(head) = &head_ramp {
                        let colour = head[t.tone as usize];
                        let colour = portrait.as_ref().map_or(colour, |p| p.head.apply(colour, t.source));
                        rgb = mix(rgb, colour, t.head);
                    }
                    if let Some(&(tissue, _, _)) = young_columns.get(x) {
                        rgb = mix(fry_body(t.tone), rgb, growth);
                        let opacity = mix_channel(tissue, 255, t.eye.max(growth));
                        alpha = mix_channel(0, alpha, opacity);
                    }
                    if t.operculum != 0 && growth != 0 {
                        let relief = i16::from(t.operculum) * i16::from(growth) / 255;
                        rgb = rgb.map(|c| (i16::from(c) + relief).clamp(0, 255) as u8);
                    }
                    let [r, g, b] = mix(rgb, dye.eye(natural), t.eye);
                    target[x] = Color32::from_rgba_unmultiplied(r, g, b, alpha);
                }
                if dorsal_alpha > 0 {
                    let mut rgb = dorsal_ramp[fin_tone as usize];
                    if let Some(palette) = &portrait && !synthetic_dorsal {
                        rgb = palette.dorsal.apply(rgb, t.source);
                    }
                    rgb = t.dorsal_print.veins.paint(dorsal_finish, rgb, fin_tone, warm_dorsal, female);
                    if synthetic_dorsal {
                        rgb = mix(rgb, [234, 239, 244], 18 + edited_ray / 6);
                    }
                    if dye.grass == Some(GrassColour::Red) {
                        rgb = mix(rgb, [148, 152, 165], t.dorsal_print.rim / 2);
                    }
                    if dye.line_pigments.white_dorsal != 0 {
                        rgb = mix(rgb, white_sail(female, t.dorsal_print.clear_ray, fin_tone), dye.line_pigments.white_dorsal);
                    }
                    if patterned {
                        if let Some(ink) = dorsal_ray_ink {
                            rgb = mix(rgb, ink, mix_channel(0, t.dorsal_print.rays, print_strength));
                        }
                        rgb = t.dorsal_print.apply(rgb, dorsal_ink, dorsal_marks, print_strength, dorsal_cobra);
                    }
                    if dye.marks & MACULATUS != 0 {
                        rgb = mix(rgb, [8, 13, 20], t.maculatus);
                    }
                    let mut density = if synthetic_dorsal {
                        208 + edited_ray / 5
                    } else {
                        t.dorsal_print.opacity(dorsal_web, dye.marks, dorsal_cobra)
                    };
                    if tissue.is_some_and(|m| m.clear_dorsal(female)) || clear_female_fins {
                        let ray = t.dorsal_print.clear_ray;
                        let warm = matches!(tissue, Some(Material::AlbinoKoi | Material::GlassKoi));
                        let base = if warm { [165, 146, 136] } else { [117, 150, 179] };
                        let light = if warm { [247, 215, 187] } else { [207, 220, 232] };
                        let ink = t.dorsal_print.markings(dye.marks, 255);
                        rgb = mix(mix(base, light, ray), rgb, ink);
                        let web = if red_flank { 80 + ray / 2 } else { 22 + ray / 2 };
                        density = mix_channel(web, density, ink);
                    } else if tissue == Some(Material::AlbinoKoi) {
                        rgb = mix([225, 62, 16], [254, 146, 46], fin_tone);
                        density = 222 + t.dorsal_print.clear_ray / 8;
                    }
                    if dye.line_pigments.white_dorsal != 0 {
                        density = mix_channel(density, white_web(female, t.dorsal_print.clear_ray).1, dye.line_pigments.white_dorsal);
                    }
                    let alpha = mix_channel(0, dorsal_alpha, density);
                    let rgb = dye.cover_pigments.shade(rgb);
                    let [r, g, b] = if growth == 255 { rgb } else { mix(fry_fin(fin_tone), rgb, growth) };
                    dorsal[y * width + x] =
                        Color32::from_rgba_unmultiplied(r, g, b, mix_channel(dorsal_alpha / 2, alpha, growth));
                }
                if t.tail_alpha > 0 {
                    let mut rgb = fin[t.fin_tone as usize];
                    if let Some(palette) = &portrait {
                        rgb = palette.tail.apply(rgb, t.source);
                    }
                    if dye.line_pigments.white_caudal != 0 {
                        rgb = mix(rgb, white_sail(female, t.tail_print.clear_ray, t.fin_tone), dye.line_pigments.white_caudal);
                    }
                    if eagle_rays {
                        rgb = mix(rgb, [175, 178, 187], 75 + t.tail_print.rim / 4);
                    }
                    if dye.grass == Some(GrassColour::Red) {
                        rgb = mix(rgb, [148, 152, 165], t.tail_print.rim / 2);
                    }
                    if let Some(accent) = &accent {
                        let coverage = if pale_patch {
                            t.tail_print.basal_patch
                        } else if spotted_rays {
                            // The colour sits either side of the fan, leaving a cool tip.
                            t.tail_print.accent_lobes
                        } else {
                            mix_channel(t.fin_accent, t.tail_print.rim, dye.line_pigments.narrow_caudal_margin)
                        };
                        rgb = mix(rgb, accent[t.fin_tone as usize], coverage);
                    }
                    rgb = t.tail_print.veins.paint(finish, rgb, t.fin_tone, false, female);
                    let scale = |weight: u8, max: u16| (u16::from(weight) * max / 255) as u8;
                    let dark = if albino {
                        [170 + t.fin_tone / 8, 100 + t.fin_tone / 6, 95 + t.fin_tone / 7]
                    } else {
                        [9 + t.fin_tone / 12, 17 + t.fin_tone / 13, 23 + t.fin_tone / 10]
                    };
                    if dye.marks & CARPET != 0 {
                        let red = mix_channel(0, t.tail_print.lower_lobe, dye.line_pigments.lower_caudal_red);
                        rgb = mix(rgb, [220, 65 + t.fin_tone / 6, 48], red);
                        rgb = mix(rgb, dark, scale(t.carpet, if female { 180 } else { 235 }));
                    }
                    if dye.marks & VAR != 0 {
                        rgb = mix(rgb, dark, scale(t.var, if female { 153 } else { 208 }));
                    }
                    if dye.marks & STREAKS != 0 {
                        let streak = if dye.marks & METAL_HEAD != 0 && dye.fin[2] > dye.fin[0] {
                            [24 + t.fin_tone / 5, 62 + t.fin_tone / 4, 109 + t.fin_tone / 3]
                        } else {
                            [106 + t.fin_tone / 4, 23 + t.fin_tone / 9, 38 + t.fin_tone / 12]
                        };
                        let strength = 255 - mix_channel(0, 205, dye.line_pigments.fine_streaks);
                        rgb = mix(rgb, streak, mix_channel(0, t.streaks, strength));
                    }
                    if dye.marks & MALINKA != 0 {
                        rgb = mix(
                            rgb,
                            [
                                201 + t.fin_tone / 5,
                                25 + t.fin_tone / 9,
                                76 + t.fin_tone / 8,
                            ],
                            t.malinka,
                        );
                    }
                    if patterned {
                        let mut marks = finish.remaining_marks(dye.marks);
                        if let Some(ink) = lace_ink.filter(|_| marks & FINE_LACE != 0) {
                            rgb = t.tail_print.apply(rgb, ink, FINE_LACE | (marks & METAL_HEAD), print_strength, 0);
                            marks &= !FINE_LACE;
                        }
                        if let Some(ink) = grass_ink.filter(|_| marks & GRASS_STIPPLE != 0) {
                            rgb = mix(rgb, ink, mix_channel(0, t.tail_print.stipple, print_strength));
                            marks &= !GRASS_STIPPLE;
                        }
                        if let Some(ink) = ray_ink {
                            if marks & BOLD_RAYS != 0 && marks & FIN_SPOTS == 0 {
                                rgb = mix(rgb, ink, mix_channel(0, t.tail_print.rays, print_strength));
                                marks &= !BOLD_RAYS;
                            }
                        }
                        rgb = t.tail_print.apply(rgb, tail_ink, marks, print_strength, dye.caudal_cobra_strength);
                    }
                    if dye.marks & PEARL != 0 {
                        if let Some((ink, dose)) = dye.line_pigments.pearl_stipple {
                            rgb = mix(rgb, ink, mix_channel(0, t.tail_print.stipple, dose));
                        }
                    }
                    if dye.marks & guppy_garden::lineage::SPARSE_TAIL_SPOTS != 0 {
                        rgb = mix(rgb, [41, 31, 37], mix_channel(0, t.tail_print.sparse_tail_spots, print_strength));
                    }
                    if endler {
                        rgb = mix(rgb, [247, 94 + t.fin_tone / 5, 29], t.tail_print.outer_rays);
                    }
                    if dye.marks & SADDLEBACK_BAND != 0 && dye.marks & (BOLD_RAYS | BLUE_CAP) != 0 {
                        let stripe = if dye.marks & BLUE_CAP != 0 {
                            rgb = mix(rgb, [209, 174 + t.fin_tone / 5, 64], t.tail_print.outer_rays / 2);
                            mix([16, 38, 70], [52, 105, 152], t.fin_tone)
                        } else {
                            [22 + t.fin_tone / 12, 27 + t.fin_tone / 10, 27 + t.fin_tone / 8]
                        };
                        rgb = mix(rgb, stripe, mix_channel(0, t.saddle_ray, 209));
                    }
                    if wild {
                        rgb = mix(rgb, [229, 163 + t.fin_tone / 7, 39], t.tail_print.outer_rays / 2);
                    }
                    let opacity = mix_channel(t.tail_alpha, t.source[3], membrane_colour);
                    let mut alpha = mix_channel(0, opacity, t.tail_print.opacity(tail_web, dye.marks, dye.caudal_cobra_strength));
                    if clear_female_fins {
                        let ray = t.tail_print.clear_ray;
                        let base = if tissue == Some(Material::RedEndler) { [130, 166, 173] } else { [157, 151, 129] };
                        rgb = mix(base, [206, 217, 222], ray);
                        let root = 255 - t.fin_accent;
                        rgb = mix(rgb, [184, 201, 145], root / 3);
                        alpha = mix_channel(0, t.source[3], 18 + ray / 2 + root / 15);
                    }
                    if red_flank {
                        let ray = t.tail_print.outer_rays;
                        rgb = mix(mix([111, 143, 169], [190, 196, 214], t.tail_print.clear_ray),
                                  [250, 96 + t.fin_tone / 4, 28], ray);
                        alpha = mix_channel(0, t.source[3], mix_channel(31 + t.tail_print.clear_ray / 3, 244, ray));
                    } else if tissue == Some(Material::AlbinoKoi) {
                        let folds = mix_channel(t.fin_tone, t.tail_print.clear_ray, 28);
                        rgb = mix([217, 51, 13], [255, 137, 34], folds);
                        rgb = mix(rgb, [248, 162, 50], mix_channel(0, t.tail_print.rim, 43 + t.fin_tone / 3));
                        alpha = mix_channel(0, t.source[3], 221 + folds / 8);
                    }
                    if dye.line_pigments.white_caudal != 0 {
                        let web = mix_channel(0, t.source[3], white_web(female, t.tail_print.clear_ray).1);
                        alpha = mix_channel(alpha, web, dye.line_pigments.white_caudal);
                    }
                    if dye.marks & GRASS_STIPPLE != 0 {
                        alpha = mix_channel(alpha, t.source[3], t.tail_print.stipple);
                    }
                    if eagle_rays {
                        alpha = mix_channel(alpha / 2, alpha, t.tail_print.rays.max(t.tail_print.rim));
                    }
                    // Some red-eyed males retain copper bands, spots or lace.
                    // This local coloured ink is independent of dark melanin.
                    if let Some((motifs, colour, dose)) = dye.albino_caudal_print {
                        let bars = if motifs & TIGER_BANDS != 0 { t.tail_print.copper_bands } else { 0 };
                        let coverage = mix_channel(0, t.tail_print.markings(motifs & !TIGER_BANDS, 255).max(bars), dose);
                        rgb = mix(rgb, colour, coverage);
                        alpha = mix_channel(alpha, t.source[3], coverage);
                    }
                    if dye.wild_double_sword_blades != 0 {
                        let ray = t.tail_print.clear_ray;
                        let web = mix([112, 137, 153], [178, 191, 197], ray);
                        let blade = mix([99, 145, 210], [191, 209, 229], t.fin_tone);
                        let marked = mix(mix(web, blade, t.wild_sword_blade), [217, 207, 63], t.wild_sword_stripe);
                        let density = mix_channel(32 + ray / 6, 243, t.wild_sword_blade.max(t.wild_sword_stripe));
                        rgb = mix(rgb, marked, dye.wild_double_sword_blades);
                        alpha = mix_channel(alpha, mix_channel(0, t.source[3], density), dye.wild_double_sword_blades);
                    }
                    rgb = dye.cover_pigments.shade(rgb);
                    if let Some(&(_, membrane, stem)) = young_columns.get(x) {
                        let quiet = mix(fry_fin(t.fin_tone), fry_body(t.fin_tone), stem);
                        rgb = mix(quiet, rgb, growth);
                        alpha = mix_channel(mix_channel(0, t.source[3], membrane), alpha, growth);
                        if let Some((ramp, dose)) = &young_caudal {
                            let amount = mix_channel(0, *dose, 255 - stem);
                            rgb = mix(rgb, ramp[t.fin_tone as usize], amount);
                            alpha = mix_channel(alpha, t.source[3], amount / 2);
                        }
                    }
                    let [r, g, b] = rgb;
                    target[self.width + x] = Color32::from_rgba_unmultiplied(r, g, b, alpha);
                }
            }
        }
        image
    }
}

#[cfg(test)]
#[test]
fn editor_portrait_recovers_native_eye_and_scale_detail_without_moving_uvs() {
    use guppy_garden::lineage::{Genome, Strain};
    for (sex, body) in [(Sex::Sire, [118, 111, 103]), (Sex::Dam, [137, 122, 97])] {
        let fish = Genome::founder(Strain::BackgroundGrey, sex).appearance(sex);
        let key = Pigment {
            body, marks: 0, blond: false, body_accent: None, line_pigments: Default::default(),
            cover_pigments: Default::default(), ..pigments(sex, fish, false, BroodAge::ADULT)
        };
        let regular = atlas(sex, key);
        let portrait = atlas(sex, Pigment { portrait: true, ..key });
        assert_eq!(portrait.size, regular.size.map(|n| 2 * n));

        let source = skin::reference(sex, false);
        let (cx, cy, _) = iris(sex);
        let x = (cx * source.width() as f32) as u32;
        let y = (cy * source.height() as f32) as u32;
        for dx in 0..8 {
            let rgba = portrait[((x + dx) as usize, y as usize)].to_srgba_unmultiplied();
            assert_eq!(rgba[..3], source.get_pixel(x + dx, y).0[..3]);
        }
        let mut errors = [0u32; 2];
        for y in source.height() * 45 / 100..source.height() * 51 / 100 {
            for x in 540..620 {
                let rgb = source.get_pixel(x, y).0;
                let (x, y) = (x as usize, y as usize);
                for (i, colour) in [regular[(x / 2, y / 2)], portrait[(x, y)]].into_iter().enumerate() {
                    let actual = colour.to_srgba_unmultiplied();
                    for c in 0..3 {
                        errors[i] += u32::from(actual[c].abs_diff(rgb[c]));
                    }
                }
            }
        }
        assert!(errors[1] * 2 < errors[0], "{sex:?} scale errors: {errors:?}");
    }
}

#[cfg(test)]
mod phoenix_tests {
    use super::*;
    use guppy_garden::lineage::{Genome, Strain, ZekeLine};

    #[test]
    fn photographed_phoenix_rays_do_not_print_black_freckles_on_the_two_plain_flanks() {
        let skin = template(Sex::Sire, false);
        for (line, plain_flank, blue_dorsal) in [
            (ZekeLine::GoldPhoenix, false, false),
            (ZekeLine::RedPhoenix, true, false),
            (ZekeLine::BluePhoenix, true, true),
        ] {
            let fish = Genome::founder(Strain::Zeke(line), Sex::Sire).appearance(Sex::Sire);
            let dye = pigments(Sex::Sire, fish, false, BroodAge::ADULT);
            let image = skin.color(dye);
            let ordinary = skin.color(Pigment { line_pigments: Default::default(), ..dye });
            let mut flank = (0u32, 0u32);
            let mut dorsal = (0u32, 0u32);
            for (index, t) in skin.samples.iter().enumerate() {
                let x = index % skin.width;
                let y = index / skin.width;
                let compare = |row, sums: &mut (u32, u32)| {
                    sums.0 += u32::from(image[(x, row)].g());
                    sums.1 += u32::from(ordinary[(x, row)].g());
                };
                if t.flank_freckles > 150 && t.body_alpha > 210 {
                    compare(y, &mut flank);
                }
                if t.dorsal_print.rays > 120 && t.dorsal_alpha > 150 {
                    compare(y + skin.height, &mut dorsal);
                }
            }
            assert!(flank.1 > 0 && dorsal.1 > 0);
            assert_eq!(flank.0 > flank.1, plain_flank, "{line:?} flank {flank:?}");
            assert_eq!(dorsal.0 > dorsal.1, blue_dorsal, "{line:?} dorsal {dorsal:?}");
        }
    }
}

#[cfg(test)]
mod half_black_white_tests;
