use super::*;
use crate::{BROOD_SIZE, ColorModel, Fish, Garden};
use rand::{SeedableRng, rngs::StdRng};

const FOUNDERS: [u64; 3] = [1, 2, 4];
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub(super) struct BlondArchive {
    pair: [FishId; 2],
    broods: usize,
}
const CONFLICT: &str =
    "Этот питомник blond отличается от уже перенесённой семьи. Общий аквариум сохранён.";

// Garden::valid checks the original contiguous fry IDs beginning with 5.
// Keeping just aquarium IDs in source order also works when ordinary litters
// and other introductions have appeared between two imports.
fn slot(source_id: u64) -> usize {
    match source_id {
        1 => 0,
        2 => 1,
        _ => source_id as usize - 2,
    }
}

impl BreedingRoom {
    /// Import the history already present in the player's blond garden. An
    /// overlap must agree before anything is appended or the active family changes.
    pub fn import_blond(&mut self, source: &Garden) -> Result<(), &'static str> {
        if source.model != ColorModel::Blond {
            return Err("Для переноса нужен питомник с опытом blond.");
        }
        if !source.valid() || !self.valid() {
            return Err("Не удалось проверить записи питомника или общего аквариума.");
        }
        let mut ids: Vec<_> = self
            .stock
            .iter()
            .enumerate()
            .filter_map(|(index, fish)| fish.blond_id.map(|_| index as FishId + 1))
            .collect();
        let imported_broods = ids.len().saturating_sub(FOUNDERS.len()) / BROOD_SIZE;
        let existing = self.archive_family();
        let new_broods = source.brood_count().saturating_sub(imported_broods);
        let additions = new_broods.checked_mul(BROOD_SIZE).and_then(|n| {
            n.checked_add(if existing.is_none() {
                FOUNDERS.len()
            } else {
                0
            })
        });
        if additions
            .and_then(|n| self.stock.len().checked_add(n))
            .is_none_or(|n| n >= FishId::MAX as usize)
        {
            return Err("Для переноса не хватает номеров особей.");
        }

        if let Some(family) = existing {
            for id in FOUNDERS {
                let original = source.fish(id).expect("validated blond founder");
                if !self.same_source_fish(original, &ids) {
                    return Err(CONFLICT);
                }
            }
            for i in 0..source.brood_count().min(imported_broods) {
                for &original in source.brood_at(i).expect("validated source litter") {
                    if !self.same_source_fish(original, &ids) {
                        return Err(CONFLICT);
                    }
                }
            }
            if source.brood_count() < imported_broods {
                self.active = family;
                return Ok(());
            }
        }

        let family = existing.unwrap_or_else(|| {
            for id in FOUNDERS {
                let original = source.fish(id).expect("validated blond founder");
                let origin = Origin::BlondArchive(original.genes.color);
                self.stock.push(Specimen {
                    sex: original.sex,
                    genome: origin.genome(original.sex),
                    birth: Birth::Founder(origin),
                    generation: Some(0),
                    kept: true,
                    marked: false,
                    blond_id: Some(id),
                });
                ids.push(self.stock.len() as FishId);
            }
            let pair = [ids[0], ids[1]];
            let family = self.families.len();
            self.families.push(Family {
                name: Study::BlondArchive.label().into(),
                study: Study::BlondArchive,
                branch_of: None,
                pair,
                starting_pair: pair,
                mating: Mating::Pair,
            });
            family
        });
        for i in imported_broods..source.brood_count() {
            let litter = source.brood_at(i).expect("validated source litter");
            let [dam, sire] = litter[0]
                .parents
                .expect("validated source parents")
                .map(|id| ids[slot(id)]);
            let dam_genome = self.stock[dam as usize - 1].genome;
            let sire_genome = self.stock[sire as usize - 1].genome;
            let index = self.broods.len();
            let first = self.stock.len() as FishId + 1;
            for &original in litter {
                // The source records only blond. Other display traits follow the
                // actual saved neutral parents, even if newer game art has changed.
                let mut rng = StdRng::seed_from_u64(original.id);
                let genome = Genome::offspring(dam_genome, sire_genome, original.sex, &mut rng)
                    .with_blond_locus(original.genes.color);
                self.stock.push(Specimen {
                    sex: original.sex,
                    genome,
                    birth: Birth::Litter(index),
                    generation: Some(original.generation),
                    kept: false,
                    marked: false,
                    blond_id: Some(original.id),
                });
                ids.push(self.stock.len() as FishId);
            }
            self.broods.push(Litter {
                family,
                dam,
                father: Parentage::Known(sire),
                stored: false,
                first,
                count: BROOD_SIZE as u8,
                culled: BTreeSet::new(),
                birth_variations: None,
            });
        }
        for fish in &source.stock {
            let id = ids[slot(fish.id)];
            let specimen = &mut self.stock[id as usize - 1];
            specimen.kept = true;
            // The original experiment may have selected this fry since the last import.
            if let Birth::Litter(index) = specimen.birth {
                self.broods[index].culled.remove(&id);
            }
        }
        let pair = source.pair.map(|id| ids[slot(id)]);
        let target = &mut self.families[family];
        if self.blond_archive.is_none()
            || (self
                .blond_archive
                .is_some_and(|archive| archive.pair == target.pair)
                && target.mating == Mating::Pair)
        {
            target.pair = pair;
        }
        self.blond_archive = Some(BlondArchive {
            pair,
            broods: source.brood_count(),
        });
        self.active = family;
        Ok(())
    }

    fn archive_family(&self) -> Option<usize> {
        self.families
            .iter()
            .position(|f| f.study == Study::BlondArchive && f.branch_of.is_none())
    }

    fn same_source_fish(&self, source: Fish, ids: &[FishId]) -> bool {
        let id = ids[slot(source.id)];
        let known = self.stock[id as usize - 1];
        if known.sex != source.sex
            || known.generation != Some(source.generation)
            || known.genome.blond_locus() != source.genes.color
        {
            return false;
        }
        match (source.parents, self.birth(id)) {
            (None, None) => true,
            (Some([dam, sire]), Some(litter)) => {
                litter.dam == ids[slot(dam)] && litter.father == Parentage::Known(ids[slot(sire)])
            }
            _ => false,
        }
    }

    pub(super) fn is_archived_blond_litter(&self, litter: &Litter) -> bool {
        self.fish(litter.first)
            .is_some_and(|fish| fish.blond_id.is_some())
    }

    pub(super) fn valid_blond_archive(&self) -> bool {
        let family = self.archive_family();
        let mut founders = [0; 3];
        let mut doses = [0; 3];
        let mut seen = 0;
        for (index, fish) in self.stock.iter().enumerate() {
            let Some(source) = fish.blond_id else {
                if matches!(fish.birth, Birth::Founder(Origin::BlondArchive(_))) {
                    return false;
                }
                continue;
            };
            let Some(family) = family else {
                return false;
            };
            let id = index as FishId + 1;
            let expected = FOUNDERS.get(seen).copied().unwrap_or(seen as u64 + 2);
            if source != expected {
                return false;
            }
            if seen < FOUNDERS.len() {
                if !matches!(fish.birth, Birth::Founder(Origin::BlondArchive(_)))
                    || fish.sex != (if seen == 0 { Sex::Dam } else { Sex::Sire })
                {
                    return false;
                }
                founders[seen] = id;
                doses[seen] = fish.genome.blond_locus().dose();
            } else {
                let Some(litter) = self.birth(id) else {
                    return false;
                };
                let Some(first) = self.fish(litter.first).and_then(|f| f.blond_id) else {
                    return false;
                };
                if litter.family != family
                    || litter.count as usize != BROOD_SIZE
                    || litter.stored
                    || first != 5 + ((source - 5) / BROOD_SIZE as u64) * BROOD_SIZE as u64
                    || source - first != u64::from(id - litter.first)
                    || self.fish(litter.dam).and_then(|f| f.blond_id).is_none()
                    || !matches!(litter.father, Parentage::Known(sire) if self.fish(sire).and_then(|f|f.blond_id).is_some())
                {
                    return false;
                }
            }
            seen += 1;
        }
        match (family, self.blond_archive) {
            (None, None) => true,
            (Some(i), Some(BlondArchive { pair, broods })) => {
                seen >= 3
                    && (seen - 3) % BROOD_SIZE == 0
                    && (seen - 3) / BROOD_SIZE == broods
                    && matches!(doses, [2, 1, 0] | [2, 0, 1])
                    && self.families[i].starting_pair == [founders[0], founders[1]]
                    && self
                        .families
                        .iter()
                        .filter(|f| f.study == Study::BlondArchive && f.branch_of.is_none())
                        .count()
                        == 1
                    && [Sex::Dam, Sex::Sire].into_iter().all(|sex| {
                        self.fish(pair[sex.slot()])
                            .is_some_and(|f| f.sex == sex && f.kept && f.blond_id.is_some())
                    })
            }
            _ => false,
        }
    }
}
