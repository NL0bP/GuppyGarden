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
