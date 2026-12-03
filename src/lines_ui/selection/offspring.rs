use super::filters::Formula;
use guppy_garden::{
    Locus,
    lineage::{GenotypeSpec, probability_percent},
    localization::pick,
};
use std::ops::RangeInclusive;

const OUTCOMES: u32 = 4_u32.pow(4);

pub(super) struct OffspringTarget([RangeInclusive<usize>; 4]);

#[derive(Clone, Copy)]
pub(super) struct OffspringChance {
    pub(super) exact_weight: Option<u16>,
    estimated: bool,
}

impl OffspringTarget {
    pub(super) fn from_query(query: &Formula) -> Option<Self> {
        let Formula::Pattern(alleles) = query else {
            return None;
        };
        Some(Self(std::array::from_fn(|locus| {
            let pair = &alleles[2 * locus..2 * locus + 2];
            let recessive = pair.iter().filter(|copy| copy.is_ascii_lowercase()).count();
            let wildcard = pair.iter().filter(|&&copy| copy == b'?').count();
            recessive..=recessive + wildcard
        })))
    }

    pub(super) fn chance(&self, first: &GenotypeSpec, second: &GenotypeSpec) -> OffspringChance {
        let (mut minimum, mut maximum) = (1, 1);
        let mut estimated = false;
        for (locus, target) in self.0.iter().enumerate() {
            if target == &(0..=2) {
                minimum *= 4;
                maximum *= 4;
                continue;
            }
            estimated |= first.has_estimated_background_at(locus)
                || second.has_estimated_background_at(locus);
            let (low, high) =
                locus_bounds(target, first.background[locus], second.background[locus]);
            minimum *= low;
            maximum *= high;
        }
        OffspringChance {
            exact_weight: (minimum == maximum).then_some(minimum),
            estimated,
        }
    }
}

impl OffspringChance {
    pub(super) fn label(self) -> String {
        let chance = match self.exact_weight {
            Some(weight) => probability_percent(u32::from(weight), OUTCOMES),
            None => pick(
                "Неизвестен · нет сведений об аллелях",
                "Unknown · unrecorded alleles",
            )
            .into(),
        };
        if self.estimated {
            guppy_garden::localized_format!(
                "{chance} · используются оценочные аллели",
                "{chance} · uses estimated alleles"
            )
        } else {
            chance
        }
    }
}

fn possible_doses(copies: [Option<bool>; 2]) -> RangeInclusive<usize> {
    let recessive = copies.iter().filter(|&&copy| copy == Some(true)).count();
    let unknown = copies.iter().filter(|copy| copy.is_none()).count();
    recessive..=recessive + unknown
}

fn locus_bounds(
    target: &RangeInclusive<usize>,
    first: [Option<bool>; 2],
    second: [Option<bool>; 2],
) -> (u16, u16) {
    // Test both possible alleles for every unrecorded copy.
    let (mut low, mut high) = (4, 0);
    for first in possible_doses(first) {
        let first = Locus::from_copies([first == 2, first != 0]);
        for second in possible_doses(second) {
            let second = Locus::from_copies([second == 2, second != 0]);
            let odds = first.odds(second);
            let weight = u16::from(odds[target.clone()].iter().sum::<u8>());
            low = low.min(weight);
            high = high.max(weight);
        }
    }
    (low, high)
}
