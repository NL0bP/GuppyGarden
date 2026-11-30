use super::{byte, mix, mix_channel, smooth};

#[derive(Clone, Copy, Default)]
pub(super) struct Tissue {
    thickness: u8,
    back: u8,
    belly: u8,
    gill: u8,
    spine: u8,
    tail_base: u8,
}

impl Tissue {
    pub(super) fn sample(along: f32, across: f32, v: f32, depth: f32, female: bool) -> Self {
        // The optical path through an elliptical section shortens at the edge.
        let off_axis = across * 2. - 1.;
        let path = (1. - off_axis * off_axis).max(0.).sqrt();
        let thickness = path * (depth / if female { 0.64 } else { 0.29 }).min(1.);
        let volume = smooth(-0.03, 0.17, across) * (1. - smooth(0.84, 1.04, across));
        let region = |x: f32, y: f32, width: f32, height: f32| {
            let distance = ((along - x) / width).powi(2) + ((across - y) / height).powi(2);
            (1. - smooth(0., 1., distance)) * volume
        };
        let spine = if female && (0.0..0.61).contains(&along) {
            let axis = 0.532 - 0.082 * smooth(0., 0.59, along);
            let distance = (v - axis).abs();
            let core = 1. - smooth(0.005, 0.025, distance);
            let glow = 1. - smooth(0.014, 0.045, distance);
            let end = smooth(0., 0.056, along) * (1. - smooth(0.36, 0.61, along));
            (0.63 * core + 0.37 * glow) * end
        } else {
            0.
        };
        Self {
            thickness: byte(thickness),
            back: byte(region(0.51, 0.30, 0.60, 0.45)),
            belly: byte(region(0.50, 0.70, 0.40, 0.44)),
            gill: byte(region(0.79, 0.57, 0.15, 0.34)),
            spine: byte(spine),
            tail_base: byte(region(0.022, 0.49, 0.16, 0.46)),
        }
    }
}

#[derive(Clone, Copy)]
pub(super) enum Material {
    AlbinoKoi,
    GlassKoi,
    RedEndler,
    PaleLace,
    Pigmented,
}

impl Material {
    pub(super) fn clear_dorsal(self) -> bool {
        matches!(self, Self::AlbinoKoi | Self::GlassKoi | Self::PaleLace)
    }

    pub(super) fn body(
        self,
        sample: Tissue,
        pigment: [u8; 3],
        coverage: u8,
        protected: u8,
        body_depth_pct: u8,
    ) -> ([u8; 3], u8) {
        let (base, back, belly, gill, spine) = match self {
            Self::AlbinoKoi => (
                [230, 207, 237],
                [252, 233, 239],
                [188, 183, 229],
                [239, 170, 198],
                [255, 218, 178],
            ),
            Self::GlassKoi => (
                [213, 217, 241],
                [235, 238, 255],
                [182, 176, 229],
                [212, 125, 164],
                [254, 213, 167],
            ),
            Self::RedEndler => (
                [218, 228, 233],
                [252, 245, 202],
                [169, 178, 230],
                [214, 141, 178],
                [255, 229, 155],
            ),
            Self::PaleLace => (
                [191, 192, 223],
                [223, 216, 224],
                [164, 167, 204],
                [198, 148, 177],
                [245, 218, 175],
            ),
            Self::Pigmented => (
                mix(pigment, [225, 220, 229], 55),
                mix(pigment, [244, 235, 209], 80),
                mix(pigment, [198, 205, 226], 62),
                mix(pigment, [205, 148, 177], 68),
                mix(pigment, [246, 217, 168], 72),
            ),
        };
        // Broad colour fields approximate scattering in tissue. Keep the
        // photographic scales as fine detail over those fields.
        let scattered = mix(base, back, sample.back);
        let scattered = mix(scattered, belly, sample.belly);
        let scattered = mix(scattered, gill, sample.gill / 2);
        let scattered = mix(scattered, spine, mix_channel(0, sample.spine, 153));
        let scattered = if matches!(self, Self::AlbinoKoi | Self::GlassKoi) {
            mix(
                scattered,
                [246, 172, 116],
                mix_channel(0, sample.tail_base, 170),
            )
        } else {
            scattered
        };
        let surface = if matches!(self, Self::GlassKoi | Self::PaleLace) {
            40
        } else {
            63
        };
        let colour = mix(mix(scattered, pigment, surface), pigment, protected);

        // Beer–Lambert transmission, using the sampled body section as the
        // optical path. Pigmented areas and the eye block more light.
        let path = f32::from(sample.thickness) / 255. * f32::from(body_depth_pct) / 22.;
        let density = match self {
            Self::GlassKoi | Self::PaleLace => 1.02,
            Self::Pigmented => 1.23,
            Self::AlbinoKoi | Self::RedEndler => 1.48,
        };
        let depth = 0.24 + density * path + 0.36 * f32::from(sample.spine) / 255.;
        let opacity = mix_channel(byte(1. - (-depth).exp()), 255, protected);
        (colour, mix_channel(0, coverage, opacity))
    }
}

pub(super) fn fin_ray(angle: f32, reach: f32, edge: f32) -> u8 {
    // Continuous rays fan from the insertion. They get finer as they split
    // towards the edge, where they fade into the membrane.
    let phase = angle * 64. + 0.15 * (angle * 9.).sin();
    let primary = smooth(0.33, 0.97, phase.cos());
    let branches = smooth(0.82, 0.99, (phase * 2. + 0.45 * reach).cos());
    byte(
        (0.80 * primary + 0.20 * branches * smooth(0.37, 0.93, reach))
            * smooth(0.01, 0.17, reach)
            * (1. - 0.43 * smooth(0.83, 1.02, edge)),
    )
}
