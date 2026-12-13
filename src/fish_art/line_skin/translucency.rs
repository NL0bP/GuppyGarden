use super::{byte, mix, mix_channel, smooth};
use image::{RgbaImage, imageops};
use std::sync::LazyLock;

pub(super) struct ReferenceDye(RgbaImage);

impl ReferenceDye {
    pub(super) fn for_body(material: Option<Material>, female: bool) -> Option<&'static Self> {
        let pair = match material? {
            Material::RedEndler => 0,
            Material::AlbinoKoi => 2,
            _ => return None,
        };
        static FIELDS: LazyLock<[ReferenceDye; 4]> = LazyLock::new(|| {
            let atlas = image::load_from_memory(include_bytes!("../../../assets/dat-guppy-pigment.png"))
                .expect("bundled body pigment maps").into_rgba8();
            std::array::from_fn(|row| {
                let map = imageops::crop_imm(&atlas, 0, row as u32 * 24, 64, 24);
                ReferenceDye(imageops::resize(&*map, 256, 256, imageops::FilterType::Triangle))
            })
        });
        Some(&FIELDS[pair + usize::from(!female)])
    }

    fn sample(&self, uv: [u8; 2]) -> ([u8; 3], u8) {
        let [r, g, b, coverage] = self.0.get_pixel(uv[0].into(), uv[1].into()).0;
        ([r, g, b], coverage)
    }
}

/// Optical masks in the body photograph. Longitudinal coordinates start at
/// the caudal insertion; transverse coordinates follow the local silhouette.
#[derive(Clone, Copy, Default)]
pub(super) struct Tissue {
    path: u8,
    peduncle: u8,
    back: u8,
    peritoneum: u8,
    abdomen: u8,
    gill: u8,
    scale: u8,
    uv: [u8; 2],
    flank: u8,
}

impl Tissue {
    pub(super) fn sample(along: f32, across: f32, depth: f32, female: bool, relief: f32) -> Self {
        let ellipse = |x: f32, y: f32, w: f32, h: f32| {
            let d = ((along - x) / w).powi(2) + ((across - y) / h).powi(2);
            1. - smooth(0., 1., d)
        };
        let radius = (2. * across - 1.).clamp(-1., 1.);
        let chord = (1. - radius * radius).sqrt();
        let stem = 1. - smooth(0.10, 0.53, along);
        let dorsal = (1. - smooth(0.11, 0.60, across)) * smooth(-0.08, 0.05, across);
        let mirror = ellipse(0.56, 0.53, 0.37, 0.50);
        let viscera = ellipse(0.39 + 0.10 * (across - 0.75), 0.76, 0.100, 0.36)
            * (1. - 0.55 * ellipse(0.44, 0.61, 0.10, 0.22));
        let stripe = ellipse(0.59, 0.433 - 0.10 * along + 0.04 * (along * 12.).cos(), 0.34, 0.46)
            .max(0.83 * ellipse(0.85, 0.34, 0.09, 0.25));
        Self {
            path: byte(chord * (depth / if female { 0.70 } else { 0.30 }).clamp(0., 1.)),
            peduncle: byte(stem),
            back: byte(dorsal * (0.48 + 0.52 * chord)),
            peritoneum: byte(mirror),
            abdomen: byte(viscera),
            gill: byte(ellipse(0.81 + 0.08 * (0.50 - across), 0.64, 0.092, 0.31)),
            scale: (128. + relief * 1.45).clamp(0., 255.) as u8,
            uv: [byte(along), byte(across)],
            flank: byte(smooth(0.03, 0.67, stripe)),
        }
    }

    pub(super) fn relief(self) -> f32 {
        f32::from(self.scale) - 128.
    }

    pub(super) fn white_body(self, female: bool) -> ([u8; 3], u8) {
        // Keep the calibrated blue/white pigment, but preserve the fine
        // relief around each scale even when both copies express fully.
        let light = 255 - self.uv[1].abs_diff(75);
        let detail = i16::from(self.scale) - 128;
        if female {
            let flank = mix([103, 156, 217], [173, 214, 249], light);
            let sheen = self.back.max(self.gill) / 2;
            let blue = mix(flank, [113, 185, 251], sheen);
            let silver = mix(blue, [205, 230, 251], self.peritoneum / 2);
            let shade = (detail * 3 / 5).clamp(-48, 34) - i16::from(self.back) / 9;
            let surface = silver.map(|c| (i16::from(c) + shade).clamp(0, 255) as u8);
            (surface, 58 + self.path / 2)
        } else {
            let flank = mix([225, 228, 223], [253, 253, 247], light);
            let white = mix(flank, [222, 224, 214], self.gill / 2);
            (white.map(|c| (i16::from(c) + detail / 2).clamp(210, 255) as u8), 255)
        }
    }

    /// The black field reaches the curved insertion of the free caudal.
    /// ZK-009 places its forward edge just past half the male trunk; in
    /// DM-03 it slopes from 43% dorsally to 37% ventrally in the female.
    pub(super) fn white_stock_half(self, female: bool) -> ([u8; 3], u8) {
        let [along, depth] = self.uv;
        let edge = if female {
            109 - depth / 16
        } else {
            131 + depth / 30
        };
        let coverage = byte(1. - smooth(f32::from(edge) - 8., f32::from(edge) + 8., f32::from(along)));
        let highlight = 255 - depth.abs_diff(60).saturating_mul(2);
        let ink = if female {
            mix([12, 16, 36], [40, 48, 91], highlight)
        } else {
            mix([7, 8, 8], [23, 24, 27], highlight)
        };
        let relief = ((i16::from(self.scale) - 128) / 3).clamp(-10, 9);
        let ink = ink.map(|c| (i16::from(c) + relief).clamp(0, 255) as u8);
        (ink, coverage)
    }

    pub(super) fn red_flank(self) -> u8 {
        self.flank
    }

    /// Some silver and albino fish have a lightly transmitting peduncle even
    /// without the glass-body trait. Keep the silvery trunk and dense ink.
    pub(super) fn local_opacity(self, transmission: u8, protected: u8) -> u8 {
        let thin = mix_channel(0, self.peduncle, 255 - self.path / 2);
        255 - mix_channel(0, mix_channel(0, transmission, thin), 255 - protected)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Material {
    AlbinoKoi,
    GlassKoi,
    RedEndler,
    PaleLace,
    Pigmented,
}

impl Material {
    pub(super) fn clear_dorsal(self, female: bool) -> bool {
        match self {
            Self::RedEndler | Self::PaleLace | Self::GlassKoi => true,
            Self::AlbinoKoi => female,
            Self::Pigmented => false,
        }
    }

    pub(super) fn body(
        self, t: Tissue, pigment: [u8; 3], protected: u8, body_depth_pct: u8,
        tone: u8, female: bool, reference: Option<&ReferenceDye>,
    ) -> ([u8; 3], u8) {
        // Skin and muscle transmit the background; the reflective lining of
        // the abdominal cavity and the gill cover are separate, denser layers.
        let (muscle, back, pearl, cheek) = match self {
            Self::RedEndler if female => ([194, 215, 211], [252, 246, 202], [205, 217, 240], [205, 101, 146]),
            Self::RedEndler => ([220, 186, 218], [235, 222, 243], [202, 183, 231], [237, 129, 157]),
            Self::AlbinoKoi => ([236, 187, 201], [255, 227, 219], [229, 210, 233], [231, 153, 165]),
            Self::GlassKoi => ([218, 198, 185], [250, 229, 201], [222, 210, 220], [212, 145, 147]),
            Self::PaleLace => ([198, 191, 173], [238, 219, 171], [213, 209, 203], [197, 149, 143]),
            Self::Pigmented => (
                mix(pigment, [213, 201, 202], 44), mix(pigment, [245, 224, 193], 65),
                mix(pigment, [218, 217, 222], 75), mix(pigment, [206, 153, 160], 57),
            ),
        };
        let depth = f32::from(t.path) * f32::from(body_depth_pct) / (255. * 23.);
        let density = if self == Self::Pigmented { 2.15 } else { 1.30 };
        let path = depth * (1. - 0.66 * f32::from(t.peduncle) / 255.);
        let mut alpha = byte(1. - (-0.09 - density * path).exp());
        let mut colour = mix(muscle, back, t.back);
        alpha = mix_channel(alpha, 232, t.back / 2);
        let mirror = mix_channel(0, t.peritoneum, if female { 243 } else { 186 });
        colour = mix(colour, pearl, mirror);
        alpha = mix_channel(alpha, 252, mirror);
        let gut = mix_channel(0, t.abdomen, if female { 151 } else { 49 });
        colour = mix(colour, [207, 151, 110], gut);
        alpha = mix_channel(alpha, 239, gut);
        colour = mix(colour, cheek, t.gill);
        alpha = mix_channel(alpha, 242, t.gill);

        // Fine photographic scale relief has no global grey tint. The denser
        // mirror under the scales can still reflect light on a dark tank.
        let detail = i16::from(t.scale) - 128;
        let shade = (i16::from(tone) - 131) / 8 + detail * 7 / 20;
        colour = colour.map(|c| (i16::from(c) + shade).clamp(0, 255) as u8);
        let glint = mix_channel(0, detail.max(0) as u8, 255 - t.peduncle / 2);
        alpha = mix_channel(alpha, 255, glint);
        if let Some(map) = reference {
            let (ink, mut coverage) = map.sample(t.uv);
            if self == Self::RedEndler && female { coverage /= 2; }
            let ink = ink.map(|c| (i16::from(c) + shade / 2).clamp(0,255) as u8);
            colour = mix(colour, ink, coverage);
            alpha = mix_channel(alpha, 250, coverage);
        }
        (mix(colour, pigment, protected), mix_channel(alpha, 255, protected))
    }
}

/// Branches share the proximal ray and diverge in the outer membrane.
/// Averaging the ray when the arc is subpixel avoids flashing in the tank.
pub(super) fn fin_ray(angle: f32, reach: f32, edge: f32, dorsal: bool, footprint: f32) -> u8 {
    let turns = if dorsal { 46. } else { 52. };
    let bend = 0.26 * reach * (2.2 * angle + 1.5 * reach).sin();
    let phase = angle * turns + bend;
    let split = 0.64 * smooth(0.48, 0.95, reach);
    let radius = reach.max(0.13);
    let half_width = (0.21 / radius).clamp(0.20, 0.54);
    let filter = (0.55 * footprint * turns / radius).clamp(0.08, 0.74);
    let ray = |offset: f32| {
        use std::f32::consts::{PI, TAU};
        let distance = ((phase + offset + PI).rem_euclid(TAU) - PI).abs();
        1. - smooth((half_width - filter).max(0.), half_width + filter, distance)
    };
    let ridge = ray(split).max(ray(-split) * (1. - 0.26 * split));
    let resolved = smooth(0.25, 1.9, reach / (footprint * turns));
    byte((0.13 + (ridge - 0.13) * resolved) * (0.86 + 0.14 * edge.clamp(0., 1.)))
}
