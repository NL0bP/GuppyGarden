use super::*;
use guppy_garden::localization::text as tr;

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TailForm {
    Round,
    Needle,
    Spade,
    Spear,
    LowerSword,
    UpperSword,
    DoubleSword,
    Lyre,
    Flag,
    Skirt,
    AcuteFan,
    Triangle,
    Fan,
}

impl TailForm {
    pub const ALL: &'static [Self] = &[
        Self::Round,
        Self::Needle,
        Self::Spade,
        Self::Spear,
        Self::LowerSword,
        Self::UpperSword,
        Self::DoubleSword,
        Self::Lyre,
        Self::Flag,
        Self::Skirt,
        Self::AcuteFan,
        Self::Triangle,
        Self::Fan,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Round => tr("Круглохвостая"),
            Self::Needle => tr("Иглохвостая"),
            Self::Spade => tr("Лопатохвостая"),
            Self::Spear => tr("Копьехвостая"),
            Self::LowerSword => tr("Нижний меч"),
            Self::UpperSword => tr("Верхний меч"),
            Self::DoubleSword => tr("Двойной меч"),
            Self::Lyre => tr("Лирохвостая"),
            Self::Flag => tr("Флагохвостая"),
            Self::Skirt => tr("Юбочная"),
            Self::AcuteFan => tr("Веерохвостая остроугольная"),
            Self::Triangle => tr("Триангель"),
            Self::Fan => tr("Веерохвостая"),
        }
    }

    /// Body length printed beside the adult exhibit in the 2007 standard.
    pub const fn show_body_mm(self) -> u8 {
        match self {
            Self::Round | Self::Needle | Self::Spade | Self::Spear => 24,
            Self::LowerSword | Self::UpperSword | Self::DoubleSword | Self::Lyre => 25,
            Self::Flag | Self::Skirt | Self::AcuteFan | Self::Triangle | Self::Fan => 28,
        }
    }

    /// Length (% of body), opening (degrees) and rear edge for the model specimen.
    /// Where the 2007 standard gives no opening, the angle describes the artwork.
    pub(super) fn reference(self) -> (u8, u8, i8) {
        match self {
            Self::Round => (50, 60, 1),
            Self::Needle => (100, 38, 1),
            Self::Spade => (50, 46, 1),
            Self::Spear => (80, 48, 1),
            Self::LowerSword | Self::UpperSword => (100, 38, -1),
            Self::DoubleSword => (100, 30, -1),
            Self::Lyre => (80, 58, -1),
            Self::Flag => (70, 45, 0),
            Self::Skirt => (80, 62, -1),
            Self::AcuteFan => (100, 45, 0),
            Self::Triangle => (80, 70, 0),
            Self::Fan => (80, 90, 1),
        }
    }

    /// Relative upper/central/lower ray extents, spread and rear curvature.
    /// These are geometry coordinates for selecting a drawable intermediate.
    fn outline(self) -> [i16; 5] {
        match self {
            Self::Round => [47, 65, 47, 62, 83],
            Self::Needle => [30, 100, 30, 35, 80],
            Self::Spade => [55, 68, 55, 46, 65],
            Self::Spear => [38, 80, 38, 46, 60],
            Self::LowerSword => [32, 40, 100, 38, 28],
            Self::UpperSword => [100, 40, 32, 38, 28],
            Self::DoubleSword => [100, 36, 100, 31, 10],
            Self::Lyre => [91, 50, 91, 64, 26],
            Self::Flag => [75, 75, 75, 44, 48],
            Self::Skirt => [85, 60, 85, 62, 31],
            Self::AcuteFan => [100, 100, 100, 45, 50],
            Self::Triangle => [78, 78, 78, 70, 50],
            Self::Fan => [74, 86, 74, 92, 76],
        }
    }

    pub(super) fn intermediate(first: Self, second: Self) -> Self {
        if first == second {
            return first;
        }
        let a = first.outline();
        let b = second.outline();
        // Compare at double scale to keep ties independent of sex and rounding.
        *Self::ALL
            .iter()
            .min_by_key(|form| {
                form.outline()
                    .into_iter()
                    .enumerate()
                    .map(|(i, value)| {
                        let difference = i32::from(value * 2 - a[i] - b[i]);
                        difference * difference
                    })
                    .sum::<i32>()
            })
            .expect("the collection contains reference forms")
    }
}

/// A separately inherited outline for the dorsal fin. `Natural` means the
/// photographed, strain-specific contour used by older saves.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DorsalForm {
    Natural,
    CompactRound,
    TallFan,
    PhoenixRibbon,
    BlueGrassFan,
    HalfBlackSail,
    SilverLow,
    Pointed,
    BroadBlunt,
    LongRounded,
    Halfmoon,
    CurvedPointed,
    ShortRounded,
    /// Attachment from the tail joint (thousandths of body length), then
    /// rear, peak and leading edge in thousandths of the two fin measures.
    Free { attachment: i16, rim: [[i16; 2]; 3] },
}

impl DorsalForm {
    /// Shapes based on the photo references supplied for Guppy Garden.
    pub const PHOTO_TEMPLATES: &'static [Self; 7] = &[
        Self::Natural,
        Self::CompactRound,
        Self::TallFan,
        Self::PhoenixRibbon,
        Self::BlueGrassFan,
        Self::HalfBlackSail,
        Self::SilverLow,
    ];

    /// Simplified editor silhouettes. These are useful presets, not official
    /// standalone IKGH categories.
    pub const EDITOR_SILHOUETTES: &'static [Self; 6] = &[
        Self::Pointed,
        Self::BroadBlunt,
        Self::LongRounded,
        Self::Halfmoon,
        Self::CurvedPointed,
        Self::ShortRounded,
    ];

    pub const ALL: &'static [Self] = &[
        Self::Natural,
        Self::CompactRound,
        Self::TallFan,
        Self::PhoenixRibbon,
        Self::BlueGrassFan,
        Self::HalfBlackSail,
        Self::SilverLow,
        Self::Pointed,
        Self::BroadBlunt,
        Self::LongRounded,
        Self::Halfmoon,
        Self::CurvedPointed,
        Self::ShortRounded,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Natural => tr("Как в исходной линии"),
            Self::CompactRound => tr("Компактный округлый"),
            Self::TallFan => tr("Высокий пятнистый веер"),
            Self::PhoenixRibbon => tr("Ленточный назад · Phoenix"),
            Self::BlueGrassFan => tr("Веер · Blue Grass"),
            Self::HalfBlackSail => tr("Высокий парус · HB Blue Grass"),
            Self::SilverLow => tr("Длинный низкий"),
            Self::Pointed => tr("Заострённый"),
            Self::BroadBlunt => tr("Широкий с тупым концом"),
            Self::LongRounded => tr("Удлинённый округлый"),
            Self::Halfmoon => tr("Парусообразный"),
            Self::CurvedPointed => tr("Изогнутое остриё"),
            Self::Free { .. } => guppy_garden::localization::pick("По точкам", "Custom outline"),
            Self::ShortRounded => tr("Короткий округлый"),
        }
    }

    /// Relative edge height along the fin, from the tail-side insertion (0)
    /// to the head-side insertion (1). Height and length are scaled elsewhere.
    pub fn height_profile(self, q: f32) -> f32 {
        let q = q.clamp(0., 1.);
        let x = (2. * q - 1.).abs();
        let ellipse = (1. - x * x).max(0.).sqrt();
        let broad = (1. - x * x * x * x).max(0.).sqrt();
        let sail = (1. - x * x * x * x * x * x).max(0.).sqrt();
        let pointed = |apex: f32, q: f32| {
            if q <= apex {
                q / apex
            } else {
                (1. - q) / (1. - apex)
            }
            .clamp(0., 1.)
        };
        match self {
            Self::Natural | Self::Free { .. } => 1.,
            Self::CompactRound => 0.03 + 0.88 * ellipse,
            Self::TallFan => 0.06 + 0.94 * broad,
            Self::PhoenixRibbon => {
                let peak = 0.29;
                let side = if q < peak {
                    q / peak
                } else {
                    (q - peak) / (1. - peak)
                };
                0.025 + 0.95 * (1. - side * side).max(0.).sqrt()
            }
            Self::BlueGrassFan => 0.08 + 0.78 * broad,
            Self::HalfBlackSail => 0.06 + 0.98 * sail,
            Self::SilverLow => 0.20 + 0.34 * ellipse,
            Self::Pointed => 0.025 + 0.975 * pointed(0.28, q),
            Self::BroadBlunt => {
                let rise = (q / 0.20).min(1.);
                let fall = ((1. - q) / 0.26).min(1.);
                0.04 + 0.96 * rise.min(fall)
            }
            Self::LongRounded => 0.13 + 0.48 * broad,
            Self::Halfmoon => 0.025 + 0.975 * sail,
            Self::CurvedPointed => 0.025 + 0.975 * pointed(0.20, q).powf(0.72),
            Self::ShortRounded => 0.025 + 0.78 * ellipse,
        }
    }

    /// Horizontal displacement of the free edge toward the tail, in fin spans.
    pub fn rearward_sweep(self) -> f32 {
        match self {
            Self::PhoenixRibbon => 0.24,
            Self::HalfBlackSail => 0.08,
            Self::SilverLow => 0.10,
            Self::CurvedPointed => 0.22,
            _ => 0.,
        }
    }

    fn outline(self) -> [i16; 5] {
        match self {
            Self::Natural | Self::Free { .. } => [45, 70, 40, 0, 40],
            Self::CompactRound => [25, 82, 22, 0, 88],
            Self::TallFan => [62, 100, 57, 0, 82],
            Self::PhoenixRibbon => [68, 87, 15, 24, 45],
            Self::BlueGrassFan => [55, 88, 52, 0, 75],
            Self::HalfBlackSail => [78, 100, 40, 8, 63],
            Self::SilverLow => [55, 54, 45, 10, 25],
            Self::Pointed => [28, 100, 25, 0, 20],
            Self::BroadBlunt => [72, 100, 70, 0, 65],
            Self::LongRounded => [55, 60, 50, 0, 88],
            Self::Halfmoon => [82, 100, 72, 0, 90],
            Self::CurvedPointed => [68, 96, 20, 22, 38],
            Self::ShortRounded => [24, 78, 22, 0, 85],
        }
    }

    pub(crate) fn intermediate(first: Self, second: Self) -> Self {
        if first == second {
            return first;
        }
        // A traced contour is expressed over a preset. Blend two traced
        // contours point by point without changing the inherited alleles.
        match (first, second) {
            (Self::Free { attachment: a, rim: r }, Self::Free { attachment: b, rim: s }) => {
                let mean = |x: i16, y: i16| ((i32::from(x) + i32::from(y)) / 2) as i16;
                return Self::Free {
                    attachment: mean(a, b),
                    rim: std::array::from_fn(|i| std::array::from_fn(|j| mean(r[i][j], s[i][j]))),
                };
            }
            (free @ Self::Free { .. }, _) | (_, free @ Self::Free { .. }) => return free,
            _ => {}
        }
        let a = first.outline();
        let b = second.outline();
        *Self::ALL
            .iter()
            .min_by_key(|form| {
                form.outline()
                    .into_iter()
                    .enumerate()
                    .map(|(i, value)| {
                        let difference = i32::from(value * 2 - a[i] - b[i]);
                        difference * difference
                    })
                    .sum::<i32>()
            })
            .expect("the collection contains dorsal reference forms")
    }
}
