use super::Pair;
use rand::Rng;
use serde::{Deserialize, Serialize};

const COPY_LIMIT: i8 = 24;
const PATTERN_COUNT: i8 = 4;
const NEUTRAL: Pair<i8> = Pair(0, 0);

fn neutral_pair(pair: &Pair<i8>) -> bool {
    *pair == NEUTRAL
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct TailNotch {
    /// Center of the notch, in percent of the signed fin ray coordinate.
    pub ray: i8,
    pub depth: u8,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct FlankSpot {
    /// Percent of body length from tail root to snout, and percent of the skin's height.
    pub center: [u8; 2],
    pub radii: [u8; 2],
    pub rgb: [u8; 3],
}

/// Decorative locus whose copy changed after a fry inherited its parents' copies.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BirthVariation {
    TailLength,
    DorsalTint,
    TailNotch,
    FlankSpot,
}

impl BirthVariation {
    const ALL: [Self; 4] = [
        Self::TailLength,
        Self::DorsalTint,
        Self::TailNotch,
        Self::FlankSpot,
    ];

    const fn mutation(self) -> Mutation {
        match self {
            Self::TailLength => Mutation::Step(8),
            Self::DorsalTint => Mutation::Step(12),
            Self::TailNotch | Self::FlankSpot => Mutation::Pattern,
        }
    }
}

#[derive(Debug, Copy, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum ParentalCopy {
    Maternal,
    Paternal,
}

impl ParentalCopy {
    fn select(self, pair: &mut Pair<i8>) -> &mut i8 {
        match self {
            Self::Maternal => &mut pair.0,
            Self::Paternal => &mut pair.1,
        }
    }
}

#[derive(Debug, Copy, Clone, Serialize, Deserialize)]
pub(crate) struct FinCopyChange {
    pub(crate) locus: BirthVariation,
    side: ParentalCopy,
    before: i8,
    pub(crate) after: i8,
}

#[derive(Clone, Copy)]
enum Mutation {
    Step(i8),
    Pattern,
}

impl Mutation {
    fn valid(self, n: i8) -> bool {
        match self {
            Self::Step(step) => (-COPY_LIMIT..=COPY_LIMIT).contains(&n) && n % step == 0,
            Self::Pattern => (0..=PATTERN_COUNT).contains(&n),
        }
    }

    fn can_change(self, from: i8, to: i8) -> bool {
        self.valid(to)
            && match self {
                Self::Step(step) => from.abs_diff(to) == step as u8,
                Self::Pattern => from != to,
            }
    }

    fn change(self, value: &mut i8, rng: &mut impl Rng) {
        match self {
            Self::Step(step) => {
                if *value == COPY_LIMIT || (*value > -COPY_LIMIT && rng.random()) {
                    *value -= step;
                } else {
                    *value += step;
                }
            }
            Self::Pattern => {
                let choice = rng.random_range(0..PATTERN_COUNT);
                *value = choice + i8::from(choice >= *value);
            }
        }
    }
}

/// Illustrative quantitative loci for decorative selection.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct FinVariation {
    tail_length: Pair<i8>,
    dorsal_tint: Pair<i8>,
    #[serde(default = "neutral", skip_serializing_if = "neutral_pair")]
    tail_notch: Pair<i8>,
    #[serde(default = "neutral", skip_serializing_if = "neutral_pair")]
    flank_spot: Pair<i8>,
}

fn neutral() -> Pair<i8> {
    NEUTRAL
}

impl Default for FinVariation {
    fn default() -> Self {
        Self {
            tail_length: NEUTRAL,
            dorsal_tint: NEUTRAL,
            tail_notch: NEUTRAL,
            flank_spot: NEUTRAL,
        }
    }
}

impl FinVariation {
    pub(super) fn is_neutral(&self) -> bool {
        *self == Self::default()
    }

    pub(super) fn has_pattern(self) -> bool {
        self.tail_notch != NEUTRAL || self.flank_spot != NEUTRAL
    }

    pub(super) fn cross(self, sire: Self, rng: &mut impl Rng) -> Self {
        let mut sample = |dam: Pair<i8>, sire: Pair<i8>| {
            if dam == NEUTRAL && sire == NEUTRAL {
                NEUTRAL
            } else {
                dam.cross(sire, rng)
            }
        };
        Self {
            tail_length: sample(self.tail_length, sire.tail_length),
            dorsal_tint: sample(self.dorsal_tint, sire.dorsal_tint),
            tail_notch: sample(self.tail_notch, sire.tail_notch),
            flank_spot: sample(self.flank_spot, sire.flank_spot),
        }
    }

    pub(super) fn change(&mut self, rng: &mut impl Rng) -> FinCopyChange {
        let locus = BirthVariation::ALL[rng.random_range(0..BirthVariation::ALL.len())];
        let side = if rng.random() {
            ParentalCopy::Maternal
        } else {
            ParentalCopy::Paternal
        };
        let copy = side.select(self.copies_mut(locus));
        let before = *copy;
        locus.mutation().change(copy, rng);
        FinCopyChange {
            locus,
            side,
            before,
            after: *copy,
        }
    }

    fn copies_mut(&mut self, locus: BirthVariation) -> &mut Pair<i8> {
        match locus {
            BirthVariation::TailLength => &mut self.tail_length,
            BirthVariation::DorsalTint => &mut self.dorsal_tint,
            BirthVariation::TailNotch => &mut self.tail_notch,
            BirthVariation::FlankSpot => &mut self.flank_spot,
        }
    }

    pub(super) fn copies(&self, locus: BirthVariation) -> [i8; 2] {
        let Pair(maternal, paternal) = match locus {
            BirthVariation::TailLength => self.tail_length,
            BirthVariation::DorsalTint => self.dorsal_tint,
            BirthVariation::TailNotch => self.tail_notch,
            BirthVariation::FlankSpot => self.flank_spot,
        };
        [maternal, paternal]
    }

    fn loci(self) -> [Pair<i8>; 4] {
        [
            self.tail_length,
            self.dorsal_tint,
            self.tail_notch,
            self.flank_spot,
        ]
    }

    pub(super) fn valid(self) -> bool {
        self.loci()
            .into_iter()
            .zip(BirthVariation::ALL)
            .all(|(Pair(a, b), locus)| locus.mutation().valid(a) && locus.mutation().valid(b))
    }

    pub(super) fn restore_birth_copy(&mut self, change: FinCopyChange) -> bool {
        let copy = change.side.select(self.copies_mut(change.locus));
        let mutation = change.locus.mutation();
        if *copy != change.after
            || !mutation.valid(change.before)
            || !mutation.can_change(change.before, change.after)
        {
            return false;
        }
        *copy = change.before;
        true
    }

    pub(super) fn possible_child(
        mut self,
        dam: Self,
        sire: Self,
        recorded: Option<FinCopyChange>,
    ) -> bool {
        if let Some(change) = recorded {
            return self.restore_birth_copy(change)
                && self
                    .loci()
                    .into_iter()
                    .zip(dam.loci())
                    .zip(sire.loci())
                    .all(|((child, maternal), paternal)| child.inherited(maternal, paternal));
        }

        let mut changed = false;
        for (((child, maternal), paternal), locus) in self
            .loci()
            .into_iter()
            .zip(dam.loci())
            .zip(sire.loci())
            .zip(BirthVariation::ALL)
        {
            for (allele, parent) in [(child.0, maternal), (child.1, paternal)] {
                if parent.has(allele) {
                    continue;
                }
                if changed
                    || ![parent.0, parent.1]
                        .into_iter()
                        .any(|n| locus.mutation().can_change(n, allele))
                {
                    return false;
                }
                changed = true;
            }
        }
        true
    }

    pub(super) fn tail_length(self, base: u8) -> u8 {
        let shift = i16::from(self.tail_length.0) + i16::from(self.tail_length.1);
        if shift == 0 {
            base
        } else {
            (i16::from(base) + shift).clamp(12, 120) as u8
        }
    }

    pub(super) fn dorsal_tint(self) -> i8 {
        self.dorsal_tint.0.saturating_add(self.dorsal_tint.1)
    }

    pub(super) fn tail_notch(self) -> Option<TailNotch> {
        let (ray, depth) = match self.tail_notch.0.max(self.tail_notch.1) {
            1 => (-38, 17),
            2 => (42, 17),
            3 => (-38, 28),
            4 => (42, 28),
            _ => return None,
        };
        Some(TailNotch { ray, depth })
    }

    pub(super) fn flank_spot_pattern(self) -> i8 {
        self.flank_spot.0.max(self.flank_spot.1)
    }

    pub(super) fn set_flank_spot_pattern(&mut self, pattern: i8) -> bool {
        if !BirthVariation::FlankSpot.mutation().valid(pattern) {
            return false;
        }
        self.flank_spot = Pair::same(pattern);
        true
    }

    pub(super) fn flank_spot(self) -> Option<FlankSpot> {
        let (center, radii, rgb) = match self.flank_spot_pattern() {
            1 => ([65, 47], [7, 9], [34, 24, 51]),
            2 => ([54, 53], [9, 6], [164, 58, 38]),
            3 => ([31, 51], [10, 7], [36, 27, 44]),
            4 => ([42, 46], [6, 11], [162, 64, 42]),
            _ => return None,
        };
        Some(FlankSpot { center, radii, rgb })
    }
}
