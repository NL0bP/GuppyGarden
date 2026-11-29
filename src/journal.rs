use crate::{BodyColor, ColorModel, Fish, Garden, TEST_SIRES};
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tally {
    pub broods: usize,
    pub grey: usize,
    pub blond: usize,
}

impl Tally {
    pub fn from_brood(brood: &[Fish]) -> Self {
        let blond = brood
            .iter()
            .filter(|f| ColorModel::Blond.color(f.genes) == BodyColor::Blond)
            .count();
        Self {
            broods: usize::from(!brood.is_empty()),
            grey: brood.len() - blond,
            blond,
        }
    }
}

#[derive(Clone, Copy, Default)]
pub struct SireRecord {
    pub test_crosses: Tally,
    pub confirmed_at: Option<usize>,
}

#[derive(Default)]
pub struct BlondJournal {
    sires: [SireRecord; 2],
    /// Number of the first observed brood born to two light parents, starting at one.
    pub fixed_at: Option<usize>,
}

impl BlondJournal {
    pub fn from_garden(garden: &Garden) -> Self {
        let mut journal = Self::default();
        if garden.model == ColorModel::Blond {
            let stock: HashMap<_, _> = garden.stock.iter().map(|f| (f.id, *f)).collect();
            for (index, brood) in garden.broods().enumerate() {
                let parents = brood[0]
                    .parents
                    .expect("recorded parents")
                    .map(|id| stock[&id]);
                journal.observe(index + 1, parents, brood);
            }
        }
        journal
    }

    pub fn record_for(&self, sire: u64) -> Option<SireRecord> {
        TEST_SIRES
            .iter()
            .position(|id| *id == sire)
            .map(|i| self.sires[i])
    }

    pub fn carrier_identified(&self) -> bool {
        self.sires.iter().any(|sire| sire.confirmed_at.is_some())
    }

    pub fn observe(&mut self, number: usize, [dam, sire]: [Fish; 2], brood: &[Fish]) {
        let model = ColorModel::Blond;
        if brood.is_empty() {
            return;
        }
        let light_dam = model.color(dam.genes) == BodyColor::Blond;
        if light_dam && model.color(sire.genes) == BodyColor::Blond {
            self.fixed_at.get_or_insert(number);
        }
        let Some(slot) = TEST_SIRES.iter().position(|id| *id == sire.id) else {
            return;
        };
        let observed = Tally::from_brood(brood);
        let record = &mut self.sires[slot];
        if observed.blond > 0 {
            record.confirmed_at.get_or_insert(number);
        }
        if light_dam {
            let total = &mut record.test_crosses;
            total.broods += observed.broods;
            total.grey += observed.grey;
            total.blond += observed.blond;
        }
    }
}
