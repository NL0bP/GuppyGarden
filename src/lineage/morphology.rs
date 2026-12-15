use super::{Pair, Sex, Strain};
use guppy_garden::localization::{pick, text as tr};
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
    HeadLength,
    HeadDepth,
    HeadWidth,
    BodyWidth,
    Peduncle,
    AnalSpread,
    PectoralSpread,
    PelvicSpread,
}

impl VisualMeasure {
    pub const ALL: [Self; 17] = [
        Self::BodyLength,
        Self::BodyDepth,
        Self::TailLength,
        Self::TailAngle,
        Self::DorsalHeight,
        Self::DorsalLength,
        Self::AnalScale,
        Self::PectoralScale,
        Self::PelvicScale,
        Self::HeadLength,
        Self::HeadDepth,
        Self::HeadWidth,
        Self::BodyWidth,
        Self::Peduncle,
        Self::AnalSpread,
        Self::PectoralSpread,
        Self::PelvicSpread,
    ];

    // Serialized order of the eight shape loci in GGFSH 8 / GGROE 7.
    const SHAPE: [Self; 8] = [
        Self::HeadLength,
        Self::HeadDepth,
        Self::HeadWidth,
        Self::BodyWidth,
        Self::Peduncle,
        Self::AnalSpread,
        Self::PectoralSpread,
        Self::PelvicSpread,
    ];

    fn shape_index(self) -> usize {
        Self::SHAPE
            .iter()
            .position(|&m| m == self)
            .expect("shape measure")
    }

    pub fn range(self) -> RangeInclusive<u8> {
        match self {
            Self::BodyLength => BodyMeasure::Length.range(),
            Self::BodyDepth => BodyMeasure::Depth.range(),
            Self::DorsalHeight => BodyMeasure::DorsalHeight.range(),
            Self::DorsalLength => BodyMeasure::DorsalLength.range(),
            Self::TailLength => 12..=120,
            Self::TailAngle => 12..=122,
            Self::AnalScale | Self::PectoralScale | Self::PelvicScale => 20..=250,
            Self::HeadLength | Self::HeadDepth | Self::HeadWidth => 55..=155,
            Self::BodyWidth | Self::Peduncle => 45..=180,
            Self::AnalSpread | Self::PectoralSpread | Self::PelvicSpread => 25..=220,
        }
    }

    fn legacy_range(self) -> RangeInclusive<u8> {
        match self {
            Self::BodyLength => 20..=38,
            Self::BodyDepth => 17..=29,
            Self::DorsalHeight => 4..=70,
            Self::DorsalLength => 8..=96,
            Self::TailLength => 20..=110,
            Self::TailAngle => 20..=120,
            Self::AnalScale | Self::PectoralScale | Self::PelvicScale => 50..=200,
            _ => 100..=100,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::BodyLength => BodyMeasure::Length.label(),
            Self::BodyDepth => BodyMeasure::Depth.label(),
            Self::DorsalHeight => BodyMeasure::DorsalHeight.label(),
            Self::DorsalLength => BodyMeasure::DorsalLength.label(),
            Self::TailLength => tr("Длина хвоста, % корпуса"),
            Self::TailAngle => tr("Угол хвоста, °"),
            Self::AnalScale => tr("Анальный плавник, %"),
            Self::PectoralScale => tr("Грудные плавники, %"),
            Self::PelvicScale => tr("Брюшные плавники, %"),
            Self::HeadLength => pick("Длина головы, %", "Head length, %"),
            Self::HeadDepth => pick("Высота головы, %", "Head depth, %"),
            Self::HeadWidth => pick("Ширина головы, %", "Head width, %"),
            Self::BodyWidth => pick("Ширина корпуса, %", "Body width, %"),
            Self::Peduncle => pick("Толщина хвостового стебля, %", "Peduncle thickness, %"),
            Self::AnalSpread => pick("Раскрытие анального, %", "Anal spread, %"),
            Self::PectoralSpread => pick("Раскрытие грудных, %", "Pectoral spread, %"),
            Self::PelvicSpread => pick("Раскрытие брюшных, %", "Pelvic spread, %"),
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
            Self::Length => 12..=65,
            Self::Depth => 12..=44,
            Self::DorsalHeight => 2..=90,
            Self::DorsalLength => 4..=120,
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

// Save explicit adult dimensions in VisualMeasure::ALL order. Unedited
// copies follow the normal sex, strain and developmental calculations.
type Targets = [Pair<Option<u16>>; VisualMeasure::ALL.len()];
fn no_targets() -> Targets {
    [Pair::same(None); VisualMeasure::ALL.len()]
}
fn is_default_targets(values: &Targets) -> bool {
    *values == no_targets()
}

impl super::Appearance {
    pub fn dimension(&self, measure: VisualMeasure) -> u16 {
        let extra = self.extended_dimensions[measure as usize];
        if extra != 0 { return extra; }
        u16::from(match measure {
            VisualMeasure::BodyLength => self.body_length_mm,
            VisualMeasure::BodyDepth => self.body_depth_pct,
            VisualMeasure::TailLength => self.tail_length,
            VisualMeasure::TailAngle => self.tail_angle,
            VisualMeasure::DorsalHeight => self.dorsal_height_pct,
            VisualMeasure::DorsalLength => self.dorsal_length_pct,
            VisualMeasure::AnalScale => self.anal_scale_pct,
            VisualMeasure::PectoralScale => self.pectoral_scale_pct,
            VisualMeasure::PelvicScale => self.pelvic_scale_pct,
            VisualMeasure::HeadLength => self.head_length_pct,
            VisualMeasure::HeadDepth => self.head_depth_pct,
            VisualMeasure::HeadWidth => self.head_width_pct,
            VisualMeasure::BodyWidth => self.body_width_pct,
            VisualMeasure::Peduncle => self.peduncle_pct,
            VisualMeasure::AnalSpread => self.anal_spread_pct,
            VisualMeasure::PectoralSpread => self.pectoral_spread_pct,
            VisualMeasure::PelvicSpread => self.pelvic_spread_pct,
        })
    }

    pub fn set_dimension(&mut self, measure: VisualMeasure, value: u16) {
        self.extended_dimensions[measure as usize] = if value > 255 { value } else { 0 };
        let field = match measure {
            VisualMeasure::BodyLength => &mut self.body_length_mm,
            VisualMeasure::BodyDepth => &mut self.body_depth_pct,
            VisualMeasure::TailLength => &mut self.tail_length,
            VisualMeasure::TailAngle => &mut self.tail_angle,
            VisualMeasure::DorsalHeight => &mut self.dorsal_height_pct,
            VisualMeasure::DorsalLength => &mut self.dorsal_length_pct,
            VisualMeasure::AnalScale => &mut self.anal_scale_pct,
            VisualMeasure::PectoralScale => &mut self.pectoral_scale_pct,
            VisualMeasure::PelvicScale => &mut self.pelvic_scale_pct,
            VisualMeasure::HeadLength => &mut self.head_length_pct,
            VisualMeasure::HeadDepth => &mut self.head_depth_pct,
            VisualMeasure::HeadWidth => &mut self.head_width_pct,
            VisualMeasure::BodyWidth => &mut self.body_width_pct,
            VisualMeasure::Peduncle => &mut self.peduncle_pct,
            VisualMeasure::AnalSpread => &mut self.anal_spread_pct,
            VisualMeasure::PectoralSpread => &mut self.pectoral_spread_pct,
            VisualMeasure::PelvicSpread => &mut self.pelvic_spread_pct,
        };
        *field = value.min(255) as u8;
    }
}

impl super::GenotypeSpec {
    pub fn set_adult_measure(&mut self, measure: VisualMeasure, value: u16) {
        let value = match measure {
            VisualMeasure::BodyLength => value.max(1),
            VisualMeasure::TailAngle => value.min(180),
            _ => value,
        };
        self.morphology.targets[measure as usize] = Pair::same(Some(value));
    }

    pub(super) fn requires_extended_shape(&self) -> bool {
        VisualMeasure::ALL.into_iter().any(|measure| {
            let range = measure.legacy_range();
            self.visual_measure(measure)
                .into_iter()
                .any(|copy| !range.contains(&copy))
        })
    }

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
            shape => pair_values(self.morphology.shape[shape.shape_index()]),
        }
    }
    pub fn set_visual_measure(
        &mut self,
        measure: VisualMeasure,
        value: u8,
    ) -> Result<(), &'static str> {
        let range = measure.range();
        if !range.contains(&value) {
            return Err(tr("Промер за границами модели"));
        }
        self.morphology.targets[measure as usize] = Pair::same(None);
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
            shape => self.morphology.shape[shape.shape_index()] = Pair::same(value),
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
        let visual = match measure {
            BodyMeasure::Length => VisualMeasure::BodyLength,
            BodyMeasure::Depth => VisualMeasure::BodyDepth,
            BodyMeasure::DorsalHeight => VisualMeasure::DorsalHeight,
            BodyMeasure::DorsalLength => VisualMeasure::DorsalLength,
        };
        self.morphology.targets[visual as usize] = Pair::same(None);
        *measure.locus_mut(&mut self.morphology) = Pair(values[0], values[1]);
        Ok(())
    }
}

/// Additive, independently sampled values for adult conformation. Founder
/// ranges are game parameters, not estimates of particular mapped guppy genes.
#[derive(Debug, Copy, Clone, Eq, PartialEq, Serialize, Deserialize)]
pub(super) struct Morphology {
    #[serde(default = "no_targets", skip_serializing_if = "is_default_targets")]
    targets: Targets,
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
    #[serde(default = "neutral_shape", skip_serializing_if = "is_neutral_shape")]
    shape: [Pair<u8>; VisualMeasure::SHAPE.len()],
}

fn neutral_shape() -> [Pair<u8>; VisualMeasure::SHAPE.len()] {
    [neutral_scale(); VisualMeasure::SHAPE.len()]
}
fn is_neutral_shape(shape: &[Pair<u8>; VisualMeasure::SHAPE.len()]) -> bool {
    *shape == neutral_shape()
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
            targets: no_targets(),
            shape: neutral_shape(),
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
            targets: no_targets(),
            shape: neutral_shape(),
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
            shape: std::array::from_fn(|i| Self::cross_scale(self.shape[i], sire.shape[i], rng)),
            targets: std::array::from_fn(|i| {
                let (a, b) = (self.targets[i], sire.targets[i]);
                if a == b && a.0 == a.1 { a } else { a.cross(b, rng) }
            }),
        }
    }
    pub(super) fn inherited(self, dam: Self, sire: Self) -> bool {
        self.targets.iter().enumerate().all(|(i, pair)| pair.inherited(dam.targets[i], sire.targets[i]))
            && self.length.inherited(dam.length, sire.length)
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
            && self
                .shape
                .iter()
                .enumerate()
                .all(|(i, pair)| pair.inherited(dam.shape[i], sire.shape[i]))
    }
    pub(super) fn valid(self) -> bool {
        let Pair(a, b) = self.targets[VisualMeasure::TailAngle as usize];
        if self.targets[VisualMeasure::BodyLength as usize].has(Some(0))
            || a.unwrap_or(0) > 180 || b.unwrap_or(0) > 180
        {
            return false;
        }
        BodyMeasure::ALL.into_iter().all(|m| {
            let p = m.value(self);
            let range = m.range();
            range.contains(&p.0) && range.contains(&p.1)
        }) && [self.anal_scale, self.pectoral_scale, self.pelvic_scale]
            .into_iter()
            .all(|p| {
                let range = VisualMeasure::AnalScale.range();
                range.contains(&p.0) && range.contains(&p.1)
            })
            && VisualMeasure::SHAPE
                .into_iter()
                .zip(self.shape)
                .all(|(measure, pair)| {
                    let range = measure.range();
                    range.contains(&pair.0) && range.contains(&pair.1)
                })
    }

    pub(super) fn has_targets(&self) -> bool {
        !is_default_targets(&self.targets)
    }

    pub(super) fn express_targets(&self, look: &mut super::Appearance) {
        for measure in VisualMeasure::ALL {
            let Pair(a, b) = self.targets[measure as usize];
            if a.is_none() && b.is_none() { continue; }
            let stock = look.dimension(measure);
            let sum = u32::from(a.unwrap_or(stock)) + u32::from(b.unwrap_or(stock));
            look.set_dimension(measure, sum.div_ceil(2) as u16);
            if measure == VisualMeasure::TailLength {
                look.tail_length_delta = 0;
            }
        }
    }

    pub(super) fn express_shape(self, look: &mut super::Appearance) {
        [
            look.head_length_pct,
            look.head_depth_pct,
            look.head_width_pct,
            look.body_width_pct,
            look.peduncle_pct,
            look.anal_spread_pct,
            look.pectoral_spread_pct,
            look.pelvic_spread_pct,
        ] = self.shape.map(|pair| self.mean_scale(pair));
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

#[cfg(test)]
mod tests {
    use super::*;
    use rand::{RngCore, SeedableRng, rngs::StdRng};

    #[test]
    fn extended_shape_neutral_cross_keeps_the_legacy_rng_stream() {
        let dam = Morphology::founder(Strain::Wild);
        let sire = Morphology::founder(Strain::YellowPearl);
        let mut current = StdRng::seed_from_u64(42);
        let mut legacy = current.clone();
        let child = dam.cross(sire, &mut current);
        for measure in BodyMeasure::ALL {
            let pair = measure.value(dam).cross(measure.value(sire), &mut legacy);
            assert_eq!(measure.value(child), pair);
        }
        assert_eq!(child.shape, neutral_shape());
        assert_eq!(current.next_u64(), legacy.next_u64());
    }
}
