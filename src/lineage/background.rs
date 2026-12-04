use super::*;

pub(super) const BACKGROUND_LOCI: [char; 4] = ['M', 'G', 'E', 'X'];

// Storozhev, table 1, in binary order of the recessive M/G/E/X states.
// Colours are illustrative swatches; the source supplies names, not RGB measurements.
const HOMOZYGOUS: [(&str, [u8; 3]); 16] = [
    ("Серый", [130, 143, 137]),
    ("Серебряный", [183, 197, 200]),
    ("Серебряный", [183, 197, 200]),
    ("Синий", [74, 128, 177]),
    ("Оранжевый", [212, 140, 69]),
    ("Красный", [198, 94, 74]),
    ("Жёлтый", [221, 192, 88]),
    ("Дымчатый", [143, 133, 155]),
    ("Светлый", [205, 197, 164]),
    ("Светлый", [205, 197, 164]),
    ("Светлый", [205, 197, 164]),
    ("Супер светлый", [225, 230, 218]),
    ("Светлый", [205, 197, 164]),
    ("Супер светлый", [240, 215, 182]),
    ("Супер светлый", [235, 230, 171]),
    ("Прозрачный", [206, 221, 218]),
];

const UNESTIMATED: [Pair<bool>; 4] = [Pair(false, false); 4];

fn unestimated() -> [Pair<bool>; 4] {
    UNESTIMATED
}

fn no_estimates(copies: &[Pair<bool>; 4]) -> bool {
    *copies == UNESTIMATED
}

/// An absent copy records undocumented ancestry. Estimates travel with each
/// copied allele, including when both the estimated and recorded allele agree.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Background {
    #[serde(rename = "background")]
    copies: [Pair<Option<bool>>; 4],
    #[serde(
        rename = "background_estimates",
        default = "unestimated",
        skip_serializing_if = "no_estimates"
    )]
    estimated: [Pair<bool>; 4],
}

impl Background {
    pub(super) fn known(doses: [u8; 4]) -> Self {
        Self {
            copies: doses.map(|dose| Pair(Some(dose == 2), Some(dose != 0))),
            estimated: UNESTIMATED,
        }
    }

    pub(super) fn founder(strain: Strain) -> Self {
        match strain {
            Strain::SilverA => Self::known([0, 0, 0, 2]),
            Strain::SilverB => Self::known([0, 0, 2, 0]),
            Strain::MoscowBlack => Self::known([0, 1, 2, 2]),
            Strain::HalfBlackWhite => Self::known([0, 1, 1, 2]),
            Strain::BackgroundGrey => Self::known([0; 4]),
            Strain::BackgroundClear => Self::known([2; 4]),
            // Zaytsev plates 22–24 and table 1 of Storozhev. The photographs
            // support the choice of background colour, not an observed genotype.
            Strain::PearlLemon => Self::estimate([2, 2, 2, 0]),
            Strain::PearlGold => Self::estimate([0, 2, 0, 2]),
            Strain::PearlGrey => Self::estimate([0; 4]),
            // Khoo fig. 1C–D and V_yGPiStv1M 05:05/05:13 identify the wild phenotype.
            Strain::Wild | Strain::WildDoubleSword | Strain::WildLowerSword => {
                Self::estimate([0; 4])
            }
            _ => Self {
                copies: [Pair(None, None); 4],
                estimated: UNESTIMATED,
            },
        }
    }

    fn estimate(doses: [u8; 4]) -> Self {
        Self {
            estimated: [Pair(true, true); 4],
            ..Self::known(doses)
        }
    }

    fn alleles(self, locus: usize) -> Pair<(Option<bool>, bool)> {
        let Pair(maternal, paternal) = self.copies[locus];
        let Pair(maternal_estimate, paternal_estimate) = self.estimated[locus];
        Pair((maternal, maternal_estimate), (paternal, paternal_estimate))
    }

    pub(super) fn cross(self, sire: Self, rng: &mut impl Rng) -> Self {
        let inherited: [_; 4] =
            std::array::from_fn(|i| self.alleles(i).cross(sire.alleles(i), rng));
        Self {
            copies: inherited.map(|Pair((dam, _), (sire, _))| Pair(dam, sire)),
            estimated: inherited.map(|Pair((_, dam), (_, sire))| Pair(dam, sire)),
        }
    }

    pub(super) fn inherited(self, dam: Self, sire: Self) -> bool {
        (0..4).all(|i| self.alleles(i).inherited(dam.alleles(i), sire.alleles(i)))
    }

    pub(super) fn has_estimates(self) -> bool {
        !no_estimates(&self.estimated)
    }

    pub(super) fn has_estimates_at(self, locus: usize) -> bool {
        self.estimated
            .get(locus)
            .is_some_and(|pair| pair.0 || pair.1)
    }

    pub(super) fn valid(self) -> bool {
        (0..4).all(|i| {
            let Pair((dam, dam_estimate), (sire, sire_estimate)) = self.alleles(i);
            (!dam_estimate || dam.is_some()) && (!sire_estimate || sire.is_some())
        })
    }

    pub(super) fn matches_founder(self, reference: Self) -> bool {
        self == reference || self == reference.without_estimates()
    }

    pub(super) fn without_estimates(self) -> Self {
        Self {
            copies: std::array::from_fn(|i| {
                let Pair((dam, dam_estimate), (sire, sire_estimate)) = self.alleles(i);
                Pair(
                    dam.filter(|_| !dam_estimate),
                    sire.filter(|_| !sire_estimate),
                )
            }),
            estimated: UNESTIMATED,
        }
    }

    pub(super) fn copies(self) -> [[Option<bool>; 2]; 4] {
        self.copies.map(|Pair(dam, sire)| [dam, sire])
    }

    pub(super) fn estimated_values(self) -> [[Option<bool>; 2]; 4] {
        std::array::from_fn(|i| {
            let Pair((dam, dam_estimate), (sire, sire_estimate)) = self.alleles(i);
            [dam.filter(|_| dam_estimate), sire.filter(|_| sire_estimate)]
        })
    }

    pub(super) fn from_spec(
        values: [[Option<bool>; 2]; 4],
        estimates: [[Option<bool>; 2]; 4],
    ) -> Self {
        Self {
            copies: values.map(|[dam, sire]| Pair(dam, sire)),
            estimated: std::array::from_fn(|i| {
                let [dam, sire] = values[i];
                let [dam_estimate, sire_estimate] = estimates[i];
                Pair(
                    dam.is_some() && dam == dam_estimate,
                    sire.is_some() && sire == sire_estimate,
                )
            }),
        }
    }

    pub(super) fn formula(self, mark_estimates: bool) -> String {
        let mut text = String::with_capacity(11);
        for (index, letter) in BACKGROUND_LOCI.into_iter().enumerate() {
            if !text.is_empty() {
                text.push(' ');
            }
            let Pair(maternal, paternal) = self.alleles(index);
            let mut alleles = [maternal, paternal];
            // Uppercase first and any unknown copy last, regardless of parent of origin.
            alleles.sort_by_key(|(allele, _)| match allele {
                Some(false) => 0,
                Some(true) => 1,
                None => 2,
            });
            for (allele, estimated) in alleles {
                text.push(match allele {
                    Some(false) => letter,
                    Some(true) => letter.to_ascii_lowercase(),
                    None => '?',
                });
                if mark_estimates && estimated {
                    text.push('*');
                }
            }
        }
        text
    }

    pub(super) fn name(self) -> Option<&'static str> {
        let mut mask = 0;
        for pair in self.copies {
            if pair.0 != pair.1 {
                return None;
            }
            mask = mask * 2 + usize::from(pair.0?);
        }
        Some(guppy_garden::localization::text(HOMOZYGOUS[mask].0))
    }

    pub(super) fn locus(self, index: usize) -> Option<Locus> {
        let Pair(first, second) = self.copies[index];
        Some(Locus::from_copies([first?, second?]))
    }

    pub(super) fn loci(self) -> Option<[Locus; 4]> {
        let mut loci = [Locus(0, 0); 4];
        for (index, locus) in loci.iter_mut().enumerate() {
            *locus = self.locus(index)?;
        }
        Some(loci)
    }

    pub(super) fn swatch(self) -> [u8; 3] {
        let Some(loci) = self.loci() else {
            return [157, 171, 165];
        };
        // Interpolate the documented endpoints for the picture only. Unlisted
        // heterozygotes retain an unnamed phenotype in the author table.
        let mut total = [0u16; 3];
        for (mask, (_, rgb)) in HOMOZYGOUS.into_iter().enumerate() {
            let mut weight = 1;
            for (i, locus) in loci.iter().enumerate() {
                let dose = locus.dose() as u16;
                weight *= if mask & (8 >> i) == 0 { 2 - dose } else { dose };
            }
            for (channel, value) in total.iter_mut().zip(rgb) {
                *channel += u16::from(value) * weight;
            }
        }
        total.map(|channel| (channel / 16) as u8)
    }
}
