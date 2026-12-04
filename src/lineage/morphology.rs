use super::{Pair, Sex, Strain};
use guppy_garden::localization::text as tr;
use rand::Rng;
use serde::{Deserialize, Serialize};
use std::ops::RangeInclusive;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BodyMeasure {
    Length,
    Depth,
    DorsalHeight,
    DorsalLength,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VisualMeasure {
    BodyLength,
    BodyDepth,
    TailLength,
    TailAngle,
    DorsalHeight,
    DorsalLength,
    AnalScale,
    PectoralScale,
    PelvicScale,
}

impl VisualMeasure {
    pub const ALL: [Self; 9] = [Self::BodyLength, Self::BodyDepth, Self::TailLength, Self::TailAngle, Self::DorsalHeight, Self::DorsalLength, Self::AnalScale, Self::PectoralScale, Self::PelvicScale];
    pub fn range(self) -> RangeInclusive<u8> {
        match self {
            Self::BodyLength => BodyMeasure::Length.range(), Self::BodyDepth => BodyMeasure::Depth.range(),
            Self::DorsalHeight => BodyMeasure::DorsalHeight.range(), Self::DorsalLength => BodyMeasure::DorsalLength.range(),
            Self::TailLength => 20..=110, Self::TailAngle => 20..=120, _ => 50..=200,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::BodyLength => BodyMeasure::Length.label(), Self::BodyDepth => BodyMeasure::Depth.label(),
            Self::DorsalHeight => BodyMeasure::DorsalHeight.label(), Self::DorsalLength => BodyMeasure::DorsalLength.label(),
            Self::TailLength => tr("Длина хвоста, % корпуса"), Self::TailAngle => tr("Угол хвоста, °"),
            Self::AnalScale => tr("Анальный плавник, %"), Self::PectoralScale => tr("Грудные плавники, %"), Self::PelvicScale => tr("Брюшные плавники, %"),
        }
    }
}

impl BodyMeasure {
    pub const ALL: [Self; 4] = [
        Self::Length,
        Self::Depth,
        Self::DorsalHeight,
        Self::DorsalLength,
    ];
    pub fn range(self) -> RangeInclusive<u8> {
        match self {
            Self::Length => 20..=38,
            Self::Depth => 17..=29,
            Self::DorsalHeight => 8..=58,
            Self::DorsalLength => 16..=64,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Length => tr("Длина корпуса, мм"),
            Self::Depth => tr("Высота корпуса, %"),
            Self::DorsalHeight => tr("Высота спинного, %"),
            Self::DorsalLength => tr("Длина спинного, %"),
        }
    }
    fn value(self, body: Morphology) -> Pair<u8> {
        match self {
            Self::Length => body.length,
            Self::Depth => body.depth,
            Self::DorsalHeight => body.dorsal_height,
            Self::DorsalLength => body.dorsal_length,
        }
    }
    fn locus_mut(self, body: &mut Morphology) -> &mut Pair<u8> {
        match self {
            Self::Length => &mut body.length,
            Self::Depth => &mut body.depth,
            Self::DorsalHeight => &mut body.dorsal_height,
            Self::DorsalLength => &mut body.dorsal_length,
        }
    }
}

impl super::GenotypeSpec {
    pub fn visual_measure(&self, measure: VisualMeasure) -> [u8; 2] {
        match measure {
            VisualMeasure::BodyLength => pair_values(self.morphology.length),
            VisualMeasure::BodyDepth => pair_values(self.morphology.depth),
            VisualMeasure::DorsalHeight => pair_values(self.morphology.dorsal_height),
            VisualMeasure::DorsalLength => pair_values(self.morphology.dorsal_length),
            VisualMeasure::AnalScale => pair_values(self.morphology.anal_scale),
            VisualMeasure::PectoralScale => pair_values(self.morphology.pectoral_scale),
            VisualMeasure::PelvicScale => pair_values(self.morphology.pelvic_scale),
            VisualMeasure::TailLength => self.selection.tail_measure(false),
            VisualMeasure::TailAngle => self.selection.tail_measure(true),
        }
    }
    pub fn set_visual_measure(
        &mut self,
        measure: VisualMeasure,
        value: u8,
    ) -> Result<(), &'static str> {
        let range = match measure {
            VisualMeasure::BodyLength => BodyMeasure::Length.range(),
            VisualMeasure::BodyDepth => BodyMeasure::Depth.range(),
            VisualMeasure::DorsalHeight => BodyMeasure::DorsalHeight.range(),
            VisualMeasure::DorsalLength => BodyMeasure::DorsalLength.range(),
            VisualMeasure::TailLength => 20..=110,
            VisualMeasure::TailAngle => 20..=120,
            _ => 50..=200,
        };
        if !range.contains(&value) {
            return Err(tr("Промер за границами модели"));
        }
        match measure {
            VisualMeasure::BodyLength => self.morphology.length = Pair::same(value),
            VisualMeasure::BodyDepth => self.morphology.depth = Pair::same(value),
            VisualMeasure::DorsalHeight => self.morphology.dorsal_height = Pair::same(value),
            VisualMeasure::DorsalLength => self.morphology.dorsal_length = Pair::same(value),
            VisualMeasure::AnalScale => self.morphology.anal_scale = Pair::same(value),
            VisualMeasure::PectoralScale => self.morphology.pectoral_scale = Pair::same(value),
            VisualMeasure::PelvicScale => self.morphology.pelvic_scale = Pair::same(value),
            VisualMeasure::TailLength => self.selection.set_tail_measure(false, value),
            VisualMeasure::TailAngle => self.selection.set_tail_measure(true, value),
        }
        Ok(())
    }
    pub fn body_alleles(&self, measure: BodyMeasure) -> [u8; 2] {
        let Pair(a, b) = measure.value(self.morphology);
        [a, b]
    }
    pub fn set_body_alleles(
        &mut self,
        measure: BodyMeasure,
        values: [u8; 2],
    ) -> Result<(), &'static str> {
        if values.into_iter().any(|n| !measure.range().contains(&n)) {
            return Err(tr("Промер за границами модели"));
        }
        *measure.locus_mut(&mut self.morphology) = Pair(values[0], values[1]);
        Ok(())
    }
}

/// Additive, independently sampled values for adult conformation. Founder
/// ranges are game parameters, not estimates of particular mapped guppy genes.
#[derive(Debug, Copy, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct Morphology {
    length: Pair<u8>,
    depth: Pair<u8>,
    dorsal_height: Pair<u8>,
    dorsal_length: Pair<u8>,
    #[serde(default = "neutral_scale")]
    pub(super) anal_scale: Pair<u8>,
    #[serde(default = "neutral_scale")]
    pub(super) pectoral_scale: Pair<u8>,
    #[serde(default = "neutral_scale")]
    pub(super) pelvic_scale: Pair<u8>,
}

fn neutral_scale() -> Pair<u8> {
    Pair::same(100)
}
fn pair_values(pair: Pair<u8>) -> [u8; 2] {
    [pair.0, pair.1]
}

impl Default for Morphology {
    fn default() -> Self {
        // Families recorded before measurements existed have neutral dimensions.
        Self {
            length: Pair::same(28),
            depth: Pair::same(22),
            dorsal_height: Pair::same(13),
            dorsal_length: Pair::same(28),
            anal_scale: neutral_scale(),
            pectoral_scale: neutral_scale(),
            pelvic_scale: neutral_scale(),
        }
    }
}

impl Morphology {
    fn cross_scale(dam: Pair<u8>, sire: Pair<u8>, rng: &mut impl Rng) -> Pair<u8> {
        if dam == neutral_scale() && sire == neutral_scale() {
            neutral_scale()
        } else {
            dam.cross(sire, rng)
        }
    }
    pub(super) fn mean_scale(&self, pair: Pair<u8>) -> u8 {
        ((u16::from(pair.0) + u16::from(pair.1)).div_ceil(2)) as u8
    }
    pub(super) fn founder(strain: Strain) -> Self {
        use Strain::*;
        let [length, depth, height, base] = super::regional::profile(strain).map_or_else(
            || match strain {
                Wild | Blond | Maculatus => [25, 21, 11, 23],
                MoscowBlue | MoscowBlack | MoscowVeil => [30, 24, 15, 32],
                YellowPearl | PearlLemon | PearlGold | PearlGrey => [26, 21, 12, 25],
                BroadFan | GreenDelta | BluePlatinum => [31, 24, 17, 34],
                Marlboro | Flamenco | Malinka => [29, 22, 16, 31],
                Carpet | CarpetFixed => [27, 23, 14, 28],
                CobaltSail => [31, 21, 53, 55],
                ShortfinTangerine => [23, 20, 10, 21],
                GoldenLace => [28, 27, 18, 39],
                OrangeSnakeskin => [26, 25, 19, 40],
                IridescentBlue => [28, 26, 19, 43],
                ScarletFan => [30, 26, 40, 50],
                SpottedTurquoise => [28, 22, 42, 51],
                AmberDorsalZebra => [26, 20, 33, 49],
                RedBlond => [27, 21, 18, 31],
                GreenCobra => [27, 21, 20, 29],
                BlueSapphire => [28, 22, 18, 31],
                BlueScissortail => [25, 19, 11, 24],
                SnowWhite => [27, 23, 17, 30],
                Black => [30, 25, 21, 34],
                WhiteGhost => [26, 21, 10, 22],
                RedCoral => [26, 21, 15, 28],
                Endler => [23, 19, 10, 21],
                TuxedoKoi => [27, 23, 15, 28],
                BlueCobra => [28, 22, 20, 32],
                Carnation => [29, 24, 24, 37],
                RedCobra => [28, 22, 18, 30],
                GoldenCobra => [26, 21, 17, 29],
                Albino => [27, 22, 13, 26],
                BlueGrass | RedGrass | SmoothBlue => [31, 23, 23, 36],
                _ => [28, 22, 13, 28],
            },
            |profile| profile.body,
        );
        Self {
            length: Pair(length - 3, length + 3),
            depth: Pair(depth - 2, depth + 2),
            dorsal_height: Pair(height - 2, height + 3),
            dorsal_length: Pair(base - 5, base + 5),
            anal_scale: neutral_scale(),
            pectoral_scale: neutral_scale(),
            pelvic_scale: neutral_scale(),
        }
    }
    pub(super) fn cross(self, sire: Self, rng: &mut impl Rng) -> Self {
        Self {
            length: self.length.cross(sire.length, rng),
            depth: self.depth.cross(sire.depth, rng),
            dorsal_height: self.dorsal_height.cross(sire.dorsal_height, rng),
            dorsal_length: self.dorsal_length.cross(sire.dorsal_length, rng),
            anal_scale: Self::cross_scale(self.anal_scale, sire.anal_scale, rng),
            pectoral_scale: Self::cross_scale(self.pectoral_scale, sire.pectoral_scale, rng),
            pelvic_scale: Self::cross_scale(self.pelvic_scale, sire.pelvic_scale, rng),
        }
    }
    pub(super) fn inherited(self, dam: Self, sire: Self) -> bool {
        self.length.inherited(dam.length, sire.length)
            && self.depth.inherited(dam.depth, sire.depth)
            && self
                .dorsal_height
                .inherited(dam.dorsal_height, sire.dorsal_height)
            && self
                .dorsal_length
                .inherited(dam.dorsal_length, sire.dorsal_length)
            && self.anal_scale.inherited(dam.anal_scale, sire.anal_scale)
            && self
                .pectoral_scale
                .inherited(dam.pectoral_scale, sire.pectoral_scale)
            && self
                .pelvic_scale
                .inherited(dam.pelvic_scale, sire.pelvic_scale)
    }
    pub(super) fn valid(self) -> bool {
        BodyMeasure::ALL.into_iter().all(|m| {
            let p = m.value(self);
            let range = m.range();
            range.contains(&p.0) && range.contains(&p.1)
        }) && [self.anal_scale, self.pectoral_scale, self.pelvic_scale]
            .into_iter()
            .all(|p| (50..=200).contains(&p.0) && (50..=200).contains(&p.1))
    }
    pub(super) fn measures(self, sex: Sex) -> [u8; 4] {
        let mean = |pair: Pair<u8>| ((u16::from(pair.0) + u16::from(pair.1)).div_ceil(2)) as u8;
        let [l, d, h, b] = [
            self.length,
            self.depth,
            self.dorsal_height,
            self.dorsal_length,
        ]
        .map(mean);
        let female_fin = |size: u8| ((u16::from(size) * 7 + 5) / 10) as u8;
        if sex == Sex::Dam {
            [l + 6, d + 8, female_fin(h), female_fin(b)]
        } else {
            [l, d, h, b]
        }
    }
}
