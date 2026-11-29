use super::*;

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

/// An absent copy records undocumented ancestry. A known grandparental copy can
/// reappear in a later generation even when the other parent had no formula.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Background(pub(super) [Pair<Option<bool>>; 4]);

impl Background {
    pub(super) fn known(doses: [u8; 4]) -> Self {
        Self(doses.map(|dose| Pair(Some(dose == 2), Some(dose != 0))))
    }

    pub(super) fn founder(strain: Strain) -> Self {
        match strain {
            Strain::SilverA => Self::known([0, 0, 0, 2]),
            Strain::SilverB => Self::known([0, 0, 2, 0]),
            Strain::MoscowBlack => Self::known([0, 1, 2, 2]),
            Strain::HalfBlackWhite => Self::known([0, 1, 1, 2]),
            Strain::BackgroundGrey => Self::known([0; 4]),
            Strain::BackgroundClear => Self::known([2; 4]),
            _ => Self([Pair::same(None); 4]),
        }
    }

    pub(super) fn cross(self, sire: Self, rng: &mut impl Rng) -> Self {
        Self(std::array::from_fn(|i| self.0[i].cross(sire.0[i], rng)))
    }

    pub(super) fn inherited(self, dam: Self, sire: Self) -> bool {
        (0..4).all(|i| self.0[i].inherited(dam.0[i], sire.0[i]))
    }

    pub(super) fn formula(self) -> String {
        let mut text = String::with_capacity(11);
        for (letter, pair) in ['M', 'G', 'E', 'X'].into_iter().zip(self.0) {
            if !text.is_empty() {
                text.push(' ');
            }
            let mut alleles = [pair.0, pair.1];
            // Uppercase first and any unknown copy last, regardless of parent of origin.
            alleles.sort_by_key(|allele| match allele {
                Some(false) => 0,
                Some(true) => 1,
                None => 2,
            });
            for allele in alleles {
                text.push(match allele {
                    Some(false) => letter,
                    Some(true) => letter.to_ascii_lowercase(),
                    None => '?',
                });
            }
        }
        text
    }

    pub(super) fn name(self) -> Option<&'static str> {
        let mut mask = 0;
        for pair in self.0 {
            if pair.0 != pair.1 {
                return None;
            }
            mask = mask * 2 + usize::from(pair.0?);
        }
        Some(guppy_garden::localization::text(HOMOZYGOUS[mask].0))
    }

    pub(super) fn loci(self) -> Option<[Locus; 4]> {
        let mut loci = [Locus(0, 0); 4];
        for (locus, pair) in loci.iter_mut().zip(self.0) {
            *locus = Locus(u8::from(pair.0?), u8::from(pair.1?));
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
