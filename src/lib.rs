use guppy_garden::localization::text as tr;
use rand::Rng;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

extern crate self as guppy_garden;

pub mod breeding_room;
pub mod localization;

pub const BROOD_SIZE: usize = 6;
pub const TEST_SIRES: [u64; 2] = [2, 4];
const CLASSIC_PALETTE: [BodyColor; 3] =
    [BodyColor::Sapphire, BodyColor::Turquoise, BodyColor::Coral];
pub const COLORS: [&str; 3] = [
    CLASSIC_PALETTE[0].label(),
    CLASSIC_PALETTE[1].label(),
    CLASSIC_PALETTE[2].label(),
];

mod journal;
pub mod lineage;
pub use journal::{BlondJournal, SireRecord, Tally};

#[cfg(test)]
mod blond_tests;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ColorModel {
    #[default]
    Classic, // Older saves omit this field.
    Blond,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BodyColor {
    Grey,
    Blond,
    Sapphire,
    Turquoise,
    Coral,
}

impl BodyColor {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Grey => "Серый фон",
            Self::Blond => "Светлый фон",
            Self::Sapphire => "Сапфир",
            Self::Turquoise => "Бирюза",
            Self::Coral => "Коралл",
        }
    }
}

impl ColorModel {
    pub fn color(self, genes: Genes) -> BodyColor {
        match self {
            Self::Blond if genes.color.dose() == 2 => BodyColor::Blond,
            Self::Blond => BodyColor::Grey,
            Self::Classic => CLASSIC_PALETTE[genes.color.dose()],
        }
    }

    fn is_classic(&self) -> bool {
        *self == Self::Classic
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Locus(u8, u8);

impl Locus {
    pub fn from_copies([maternal, paternal]: [bool; 2]) -> Self {
        Self(u8::from(maternal), u8::from(paternal))
    }

    pub fn dose(self) -> usize {
        usize::from(self.0) + usize::from(self.1)
    }

    fn cross(self, sire: Self, rng: &mut impl Rng) -> Self {
        Self(
            if rng.random() { self.0 } else { self.1 },
            if rng.random() { sire.0 } else { sire.1 },
        )
    }

    /// Counts among the four equally likely parental allele combinations.
    pub fn odds(self, sire: Self) -> [u8; 3] {
        let mut counts = [0; 3];
        for a in [self.0, self.1] {
            for b in [sire.0, sire.1] {
                counts[usize::from(a + b)] += 1;
            }
        }
        counts
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Genes {
    pub color: Locus,
    pub tail: Locus,
    pub pattern: Locus,
}

impl Genes {
    pub fn wide(self) -> bool {
        self.tail.dose() > 0
    }
    pub fn spotted(self) -> bool {
        self.pattern.dose() == 2
    }
    fn cross(self, sire: Self, rng: &mut impl Rng) -> Self {
        Self {
            color: self.color.cross(sire.color, rng),
            tail: self.tail.cross(sire.tail, rng),
            pattern: self.pattern.cross(sire.pattern, rng),
        }
    }

    fn inherited_from(self, dam: Self, sire: Self) -> bool {
        [
            (self.color, dam.color, sire.color),
            (self.tail, dam.tail, sire.tail),
            (self.pattern, dam.pattern, sire.pattern),
        ]
        .into_iter()
        .all(|(child, dam, sire)| {
            [dam.0, dam.1].contains(&child.0) && [sire.0, sire.1].contains(&child.1)
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Sex {
    Dam,
    Sire,
}

impl Sex {
    pub fn slot(self) -> usize {
        if self == Self::Dam { 0 } else { 1 }
    }
    pub fn label(self) -> &'static str {
        if self == Self::Dam {
            tr("Самка")
        } else {
            tr("Самец")
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fish {
    pub id: u64,
    pub sex: Sex,
    pub genes: Genes,
    pub generation: u32,
    pub parents: Option<[u64; 2]>,
}

impl Fish {
    pub fn name(self) -> String {
        match self.id {
            1 => tr("Лагуна").into(),
            2 => tr("Янтарь").into(),
            3 => tr("Ирис").into(),
            4 => tr("Риф").into(),
            id => guppy_garden::localized_format!("Гуппи №{id}", "Guppy #{id}"),
        }
    }

    fn valid_in(self, stock: &HashMap<u64, &Fish>, next_id: u64) -> bool {
        let genes = self.genes;
        if self.id == 0
            || self.id >= next_id
            || self.generation >= u32::MAX - 1
            || [genes.color, genes.tail, genes.pattern]
                .into_iter()
                .any(|g| g.0 > 1 || g.1 > 1)
        {
            return false;
        }
        let Some(ids) = self.parents else {
            return self.generation == 0;
        };
        stock_pair(stock, ids).is_some_and(|[dam, sire]| {
            dam.id < self.id
                && sire.id < self.id
                && dam.generation.max(sire.generation).checked_add(1) == Some(self.generation)
                && genes.inherited_from(dam.genes, sire.genes)
        })
    }
}

fn stock_pair(stock: &HashMap<u64, &Fish>, [dam, sire]: [u64; 2]) -> Option<[Fish; 2]> {
    let (dam, sire) = (**stock.get(&dam)?, **stock.get(&sire)?);
    (dam.sex == Sex::Dam && sire.sex == Sex::Sire).then_some([dam, sire])
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Garden {
    #[serde(default, skip_serializing_if = "ColorModel::is_classic")]
    pub model: ColorModel,
    pub stock: Vec<Fish>,
    pub pair: [u64; 2],
    pub brood: Vec<Fish>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    earlier_broods: Vec<Vec<Fish>>,
    next_id: u64,
}

impl Default for Garden {
    fn default() -> Self {
        Self::new()
    }
}

impl Garden {
    pub fn new() -> Self {
        Self::blond(&mut rand::rng())
    }

    pub fn blond(rng: &mut impl Rng) -> Self {
        let carrier = TEST_SIRES[usize::from(rng.random::<bool>())];
        let founder = |id, sex, color| Fish {
            id,
            sex,
            genes: Genes {
                color,
                tail: Locus(0, 0),
                pattern: Locus(0, 0),
            },
            generation: 0,
            parents: None,
        };
        let mut stock = vec![founder(1, Sex::Dam, Locus(1, 1))];
        for id in TEST_SIRES {
            stock.push(founder(id, Sex::Sire, Locus(0, u8::from(id == carrier))));
        }
        Self {
            model: ColorModel::Blond,
            stock,
            pair: [1, 2],
            brood: Vec::new(),
            earlier_broods: Vec::new(),
            next_id: 5,
        }
    }

    pub fn fish(&self, id: u64) -> Option<Fish> {
        self.stock.iter().find(|f| f.id == id).copied()
    }

    pub fn parent(&self, sex: Sex) -> Fish {
        self.fish(self.pair[sex.slot()])
            .expect("validated breeding pair")
    }

    pub fn brood_count(&self) -> usize {
        self.earlier_broods.len() + usize::from(!self.brood.is_empty())
    }

    pub fn brood_at(&self, index: usize) -> Option<&[Fish]> {
        if index == self.earlier_broods.len() && !self.brood.is_empty() {
            return Some(&self.brood);
        }
        self.earlier_broods.get(index).map(Vec::as_slice)
    }

    fn broods(&self) -> impl Iterator<Item = &[Fish]> {
        self.earlier_broods
            .iter()
            .chain((!self.brood.is_empty()).then_some(&self.brood))
            .map(Vec::as_slice)
    }

    pub fn spawn_brood(&mut self, rng: &mut impl Rng) {
        let dam = self.parent(Sex::Dam);
        let sire = self.parent(Sex::Sire);
        if self.model == ColorModel::Blond && !self.brood.is_empty() {
            self.earlier_broods.push(std::mem::take(&mut self.brood));
        } else {
            self.brood.clear();
        }
        for _ in 0..BROOD_SIZE {
            self.brood.push(Fish {
                id: self.next_id,
                sex: if rng.random() { Sex::Dam } else { Sex::Sire },
                genes: dam.genes.cross(sire.genes, rng),
                generation: 1 + dam.generation.max(sire.generation),
                parents: Some(self.pair),
            });
            self.next_id += 1;
        }
    }
    pub fn select(&mut self, fish: &Fish) {
        if self.stock.contains(fish) || self.brood.contains(fish) {
            self.retain_parent(*fish);
        }
    }

    pub fn select_from_brood(&mut self, index: usize, id: u64) {
        if let Some(fry) = self
            .brood_at(index)
            .and_then(|brood| brood.iter().find(|f| f.id == id))
            .copied()
        {
            self.retain_parent(fry);
        }
    }

    fn retain_parent(&mut self, fish: Fish) {
        if !self.stock.contains(&fish) {
            self.stock.push(fish);
        }
        self.pair[fish.sex.slot()] = fish.id;
    }

    fn valid_blond_founders(&self, stock: &HashMap<u64, &Fish>) -> bool {
        let founders = self.stock.iter().filter(|f| f.parents.is_none());
        let dose = |id| stock.get(&id).map(|f| f.genes.color.dose());
        founders.clone().count() == 3
            && dose(1) == Some(2)
            && matches!(
                TEST_SIRES.map(dose),
                [Some(0), Some(1)] | [Some(1), Some(0)]
            )
            && TEST_SIRES
                .into_iter()
                .all(|id| stock_pair(stock, [1, id]).is_some())
            && founders.into_iter().all(|f| {
                (f.id == 1 || TEST_SIRES.contains(&f.id))
                    && f.genes.tail == Locus(0, 0)
                    && f.genes.pattern == Locus(0, 0)
            })
    }

    pub fn valid(&self) -> bool {
        if self.next_id > u64::MAX - 2 * BROOD_SIZE as u64 {
            return false;
        }
        let stock: HashMap<_, _> = self.stock.iter().map(|f| (f.id, f)).collect();
        if stock.len() != self.stock.len()
            || stock_pair(&stock, self.pair).is_none()
            || !self.stock.iter().all(|f| f.valid_in(&stock, self.next_id))
            || (!self.earlier_broods.is_empty()
                && (self.model == ColorModel::Classic || self.brood.is_empty()))
        {
            return false;
        }
        if self.model == ColorModel::Blond && !self.valid_blond_founders(&stock) {
            return false;
        }
        let mut seen = HashSet::new();
        let mut expected_id = 5;
        for brood in self.broods() {
            if brood.len() != BROOD_SIZE {
                return false;
            }
            for fry in brood {
                if !fry.valid_in(&stock, self.next_id)
                    || fry.parents.is_none()
                    || fry.parents != brood[0].parents
                    || !seen.insert(fry.id)
                    || stock.get(&fry.id).is_some_and(|stored| *stored != fry)
                {
                    return false;
                }
                if self.model == ColorModel::Blond {
                    if fry.id != expected_id {
                        return false;
                    }
                    expected_id += 1;
                }
            }
        }
        self.model == ColorModel::Classic
            || (expected_id == self.next_id
                && self
                    .stock
                    .iter()
                    .all(|f| f.parents.is_none() || seen.contains(&f.id)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::{SeedableRng, rngs::StdRng};

    #[test]
    fn carrier_cross_predicts_quarters_and_homozygotes_breed_true() {
        assert_eq!(Locus(1, 0).odds(Locus(0, 1)), [1, 2, 1]);
        assert_eq!(Locus(0, 0).odds(Locus(1, 1)), [0, 4, 0]);
        let mut rng = StdRng::seed_from_u64(12);
        for _ in 0..32 {
            assert_eq!(Locus(0, 0).cross(Locus(1, 1), &mut rng), Locus(0, 1));
        }
    }

    #[test]
    fn selected_fry_can_parent_a_second_generation_after_reloading() {
        let mut garden = Garden::new();
        let mut rng = StdRng::seed_from_u64(73);
        let first_parents = garden.pair;
        garden.spawn_brood(&mut rng);
        assert_eq!(garden.brood.len(), 6);
        assert!(
            garden
                .brood
                .iter()
                .all(|f| f.parents == Some(first_parents) && f.generation == 1)
        );
        let chosen = garden.brood[2];
        garden.select(&chosen);
        garden.select(&chosen);
        assert_eq!(garden.stock.len(), 4);
        let mut loaded: Garden =
            serde_json::from_str(&serde_json::to_string(&garden).unwrap()).unwrap();
        assert!(loaded.valid());
        loaded.spawn_brood(&mut rng);
        assert!(
            loaded
                .brood
                .iter()
                .all(|f| f.generation == 2 && f.parents.unwrap().contains(&chosen.id))
        );
        assert!(loaded.brood.iter().all(|f| f.id > chosen.id));
    }

    #[test]
    fn breeding_two_unspotted_carriers_can_reveal_spots_in_the_next_generation() {
        let mut rng = StdRng::seed_from_u64(313);
        let carrier = Genes {
            color: Locus(0, 1),
            tail: Locus(0, 1),
            pattern: Locus(0, 1),
        };
        assert!(carrier.wide());
        assert!(!carrier.spotted());
        let mut spots = 0;
        let mut wide = 0;
        let mut colors = [0; 3];
        for _ in 0..4096 {
            let fry = carrier.cross(carrier, &mut rng);
            spots += u32::from(fry.spotted());
            wide += u32::from(fry.wide());
            colors[fry.color.dose()] += 1;
        }
        assert!((880..1160).contains(&spots));
        assert!((2910..3250).contains(&wide));
        assert!((880..1160).contains(&colors[0]) && (880..1160).contains(&colors[2]));
    }

    #[test]
    fn unselected_fry_do_not_replace_retained_parents_or_reuse_ids() {
        let mut garden = Garden::new();
        let mut rng = StdRng::seed_from_u64(23);
        garden.spawn_brood(&mut rng);
        let kept = garden.brood[0];
        let discarded = garden.brood[1];
        garden.select(&kept);
        let last_id = garden.brood.last().unwrap().id;
        garden.spawn_brood(&mut rng);
        garden.select(&discarded);
        assert_eq!(garden.stock.len(), 4);
        assert_eq!(garden.parent(kept.sex), kept);
        assert!(garden.brood.iter().all(|f| f.id > last_id));
        garden.pair.swap(0, 1);
        assert!(!garden.valid());
    }
}
