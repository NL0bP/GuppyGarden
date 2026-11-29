use super::{byte, mix, mix_channel, smooth, spots};
use guppy_garden::lineage::{
    BOLD_RAYS, DARK_RIM, FIN_SPOTS, FINE_LACE, HALF_BLACK, KOI_CAP, METAL_HEAD, MOSAIC,
};

/// Finishes are selected from the expressed dyes and markings, so descendants
/// can retain a patterned fin independently of body colour or family name.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Finish {
    Golden,
    Snakeskin,
    BlueLace,
    Cobalt,
    Turquoise,
    Scarlet,
    Zebra,
    Plain,
}

impl Finish {
    pub fn select(marks: u32, [r, g, b]: [u8; 3]) -> Self {
        let has = |bits| marks & bits == bits;
        if has(super::PEARL | BOLD_RAYS) && r > b && g > b {
            Self::Golden
        } else if has(super::COBRA | FIN_SPOTS) && r > g && g > b {
            Self::Snakeskin
        } else if has(FINE_LACE | BOLD_RAYS) && !has(DARK_RIM) && b > r {
            Self::BlueLace
        } else if has(FINE_LACE | DARK_RIM) && !has(METAL_HEAD) && b > r {
            Self::Cobalt
        } else if has(FIN_SPOTS | DARK_RIM) && g > r && g > b {
            Self::Turquoise
        } else if has(BOLD_RAYS) && marks & (DARK_RIM | FIN_SPOTS) == 0 && r.abs_diff(b) < 38 && g >= r {
            Self::Zebra
        } else if has(HALF_BLACK)
            && marks & (MOSAIC | KOI_CAP | guppy_garden::lineage::SPARSE_TAIL_SPOTS) == 0
            && r.saturating_sub(g) > 60
            && g < 120
        {
            Self::Scarlet
        } else {
            Self::Plain
        }
    }

    pub fn remaining_marks(self, marks: u32) -> u32 {
        let painted = match self {
            Self::Golden => BOLD_RAYS,
            Self::Snakeskin => super::COBRA | FIN_SPOTS,
            Self::BlueLace => FINE_LACE | BOLD_RAYS,
            Self::Cobalt => FINE_LACE | DARK_RIM,
            Self::Turquoise => FIN_SPOTS | DARK_RIM,
            Self::Zebra => BOLD_RAYS,
            _ => 0,
        };
        marks & !painted
    }
}

#[derive(Clone, Copy, Default)]
pub(super) struct Veins {
    fine: u8,
    dashes: u8,
    border: u8,
    fold: u8,
}

impl Veins {
    pub fn sample(angle: f32, reach: f32, edge: f32) -> Self {
        let bend = (reach * 8. + angle * 5.).sin() + 0.46 * (angle * 19. - reach * 11.).sin();
        let phase = angle * 91. + bend * 1.4;
        let break_up = (reach * 31. + angle * 7. + 2. * bend).cos();
        let ray = smooth(0.15, 0.94, phase.cos());
        let fork = smooth(0.45, 0.92, (phase * 1.86 - 3.5 * reach).cos());
        let fine = ray * (0.64 + 0.32 * break_up) + fork * 0.40 * smooth(0.3, 0.85, reach);
        let dashes = spots(reach * 5.9 + 0.34 * bend, angle * 14. + 0.28 * bend, 0.34);
        Self {
            fine: byte(fine * smooth(0.035, 0.18, reach)),
            dashes: byte(dashes * smooth(0.035, 0.18, reach)),
            border: byte(smooth(0.63, 0.92, edge + 0.035 * (phase * 0.37).sin())),
            fold: byte(0.5 + 0.5 * (angle * 34. + 0.64 * bend).cos()),
        }
    }

    pub fn paint(
        self,
        finish: Finish,
        base: [u8; 3],
        tone: u8,
        warm_dorsal: bool,
        female: bool,
    ) -> [u8; 3] {
        let shaded = |shadow, light| mix(shadow, light, tone);
        let ink = |rgb, dye, mask| {
            mix(
                rgb,
                dye,
                mix_channel(0, mask, if female { 185 } else { 244 }),
            )
        };
        match finish {
            Finish::Golden => {
                let web = mix(base, shaded([173, 146, 71], [252, 235, 158]), 165);
                let web = mix(web, [228, 225, 184], self.border / 2);
                ink(web, [139, 110, 41], self.fine)
            }
            Finish::Snakeskin | Finish::BlueLace => {
                let (web, dark) = if finish == Finish::Snakeskin {
                    (shaded([178, 84, 41], [253, 168, 89]), [48, 31, 35])
                } else {
                    (shaded([76, 105, 165], [178, 208, 242]), [25, 41, 86])
                };
                let bars = self.fine.saturating_add(self.fine / 2).max(self.dashes);
                ink(mix(base, web, 174), dark, bars)
            }
            Finish::Cobalt => {
                let web = mix(
                    base,
                    shaded([66, 135, 173], [185, 234, 241]),
                    if female { 153 } else { 202 },
                );
                let rim = shaded([20, 23, 72], [64, 70, 141]);
                let rgb = mix(web, rim, self.border);
                ink(rgb, [29, 51, 99], self.fine.max(self.dashes / 2))
            }
            Finish::Turquoise => {
                let web = if warm_dorsal {
                    shaded([171, 161, 117], [246, 241, 208])
                } else {
                    shaded([70, 154, 160], [191, 246, 222])
                };
                let rgb = mix(base, web, 175);
                let rgb = ink(rgb, [23, 45, 47], self.dashes);
                ink(rgb, [25, 51, 55], mix_channel(0, self.border, 148))
            }
            Finish::Zebra => {
                let web = if warm_dorsal {
                    shaded([169, 96, 42], [243, 198, 116])
                } else {
                    shaded([149, 166, 148], [242, 246, 218])
                };
                let rgb = mix(base, web, 135);
                ink(
                    rgb,
                    [13, 22, 23],
                    self.fine
                        .saturating_add(self.fine / 2)
                        .saturating_add(self.dashes / 2),
                )
            }
            Finish::Scarlet => {
                let red = shaded([96, 21, 20], [213, 64, 33]);
                let ridge = shaded([164, 55, 26], [250, 134, 53]);
                mix(
                    base,
                    mix(red, ridge, self.fold),
                    if female { 113 } else { 194 },
                )
            }
            Finish::Plain => base,
        }
    }
}
