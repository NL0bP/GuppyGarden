use super::{byte, mix, mix_channel, smooth, spots};
use guppy_garden::lineage::GrassColour;

#[derive(Default, Clone, Copy)]
pub(super) struct Flank {
    band: u8,
    bronze: u8,
    blotch: u8,
    gleam: u8,
    belly: u8,
}

impl Flank {
    // Along runs from peduncle to snout, depth from back to belly.
    pub fn sample(along: f32, depth: f32, tone: u8) -> Self {
        let scales = (f32::from(tone) - 135.) / 2100.;
        let centre = 0.47 + 0.09 * (along * 9.).cos() + scales;
        let width = 0.15 + 0.10 * (along * 8. + 0.7).sin().abs();
        let band = (1. - smooth(width * 0.43, width, (depth - centre).abs()))
            * (1. - smooth(0.48, 0.69, along));
        let bronze = (1. - smooth(0.28, 0.72, along))
            * smooth(-0.07, 0.10, depth)
            * (1. - smooth(0.66, 0.96, depth));
        let gleam = (1. - smooth(0.015, 0.09, (depth - centre + width + scales).abs()))
            * smooth(0.15, 0.56, along)
            * (1. - smooth(0.66, 0.80, along));
        let belly = smooth(0.59, 0.86, depth)
            * smooth(0.15, 0.40, along)
            * (1. - smooth(0.95, 1.07, depth));
        let blotch = ((along - 0.48) / 0.14).powi(2)
            + ((depth - centre - 0.07 * (along * 27.).sin()) / 0.17).powi(2);
        Self {
            band: byte(band),
            bronze: byte(bronze),
            blotch: byte(1. - smooth(0.16, 1., blotch)),
            gleam: byte(gleam),
            belly: byte(belly),
        }
    }

    pub fn paint(
        self,
        rgb: [u8; 3],
        tone: u8,
        form: GrassColour,
        female: bool,
        albino: bool,
    ) -> [u8; 3] {
        let (back, stripe) = match form {
            GrassColour::Blue => ([163, 145, 94], [70, 48, 23]),
            GrassColour::Red => ([175, 143, 109], [127, 78, 47]),
            GrassColour::SmoothBlue => ([148, 152, 151], [72, 80, 84]),
        };
        let lit = |colour| mix(colour, rgb, 70);
        let rgb = mix(rgb, lit(back), if female { 80 } else { 139 });
        let bronze = mix(stripe, back, tone);
        let rgb = mix(
            rgb,
            bronze,
            mix_channel(0, self.bronze, if female || albino { 45 } else { 209 }),
        );
        let stripe = if albino { lit(back) } else { lit(stripe) };
        let rgb = mix(
            rgb,
            stripe,
            mix_channel(0, self.band, if female { 78 } else { 249 }),
        );
        let rgb = if !female && !albino && form != GrassColour::SmoothBlue {
            mix(
                rgb,
                [49 + tone / 12, 32 + tone / 13, 19 + tone / 14],
                self.blotch,
            )
        } else {
            rgb
        };
        let pearl = mix([164, 160, 145], [255, 251, 240], tone);
        let rgb = mix(rgb, pearl, self.belly);
        mix(rgb, pearl, self.gleam)
    }
}

pub(super) fn flecks(angle: f32, reach: f32, dorsal: bool) -> u8 {
    // Rows split toward the margin. Vary the phase so adjacent rays do not
    // acquire matching rows of dots. Angular spacing gives the marks a radial axis.
    let drift = 0.36 * (angle * 17. + reach * 6.).sin();
    let rows = angle * if dorsal { 17. } else { 35. } + drift;
    let radial = reach * if dorsal { 6. } else { 13. } + 0.38 * (rows * 1.9).sin();
    let inner = spots(radial, rows, 0.39);
    let outer = spots(radial * 1.24 + 0.37, rows * 1.57 + 0.8, 0.32);
    byte(smooth(0.045, 0.22, reach) * inner.max(0.78 * outer * smooth(0.38, 0.86, reach)))
}
