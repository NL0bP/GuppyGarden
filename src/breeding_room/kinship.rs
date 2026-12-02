use super::{Birth, BreedingRoom, FishId, Parentage};
use std::collections::{HashMap, HashSet, VecDeque};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AncestryCertainty {
    Confirmed,
    Possible,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CommonAncestor {
    pub fish: FishId,
    pub dam_generations: usize,
    pub sire_generations: usize,
    pub certainty: AncestryCertainty,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct PairAncestry {
    pub shared: Vec<CommonAncestor>,
    pub has_possible_fathers: bool,
    pub has_unrecorded_parentage: bool,
}

#[derive(Default)]
struct Paths {
    confirmed: HashMap<FishId, usize>,
    possible: HashMap<FishId, usize>,
    has_possible_fathers: bool,
    has_unrecorded_parentage: bool,
}

impl Paths {
    fn record(&mut self, fish: FishId, generations: usize, possible: bool) -> bool {
        let paths = if possible {
            &mut self.possible
        } else {
            &mut self.confirmed
        };
        if paths
            .get(&fish)
            .is_some_and(|&previous| previous <= generations)
        {
            return false;
        }
        paths.insert(fish, generations);
        true
    }

    fn closest(&self, fish: FishId) -> Option<usize> {
        match (self.confirmed.get(&fish), self.possible.get(&fish)) {
            (Some(&confirmed), Some(&possible)) => Some(confirmed.min(possible)),
            (Some(&confirmed), None) => Some(confirmed),
            (None, Some(&possible)) => Some(possible),
            (None, None) => None,
        }
    }

    fn include(&mut self, other: Self) {
        for (&fish, &distance) in &other.confirmed {
            self.record(fish, distance, false);
        }
        for (&fish, &distance) in &other.possible {
            self.record(fish, distance, true);
        }
        self.has_possible_fathers |= other.has_possible_fathers;
        self.has_unrecorded_parentage |= other.has_unrecorded_parentage;
    }
}

impl BreedingRoom {
    /// Finds shared ancestors in the saved pedigree without inferring unknown parents.
    pub fn pair_ancestry(&self, dam: FishId, sire: Option<Parentage>) -> PairAncestry {
        let dam_paths = self.ancestry_paths(dam, false);
        let sire_paths = match sire {
            Some(Parentage::Known(id)) => self.ancestry_paths(id, false),
            Some(Parentage::Candidates([first, second])) => {
                let mut paths = self.ancestry_paths(first, true);
                paths.include(self.ancestry_paths(second, true));
                paths.has_possible_fathers = true;
                paths
            }
            Some(Parentage::Unrecorded) | None => Paths {
                has_unrecorded_parentage: true,
                ..Paths::default()
            },
        };
        let mut candidates = HashSet::new();
        candidates.extend(dam_paths.confirmed.keys().copied());
        candidates.extend(dam_paths.possible.keys().copied());

        let mut shared = Vec::new();
        for ancestor in candidates {
            let Some(sire_distance) = sire_paths.closest(ancestor) else {
                continue;
            };
            let confirmed = dam_paths.confirmed.contains_key(&ancestor)
                && sire_paths.confirmed.contains_key(&ancestor);
            let dam_distance = if confirmed {
                dam_paths.confirmed[&ancestor]
            } else {
                dam_paths.closest(ancestor).unwrap_or_default()
            };
            let sire_distance = if confirmed {
                sire_paths.confirmed[&ancestor]
            } else {
                sire_distance
            };
            shared.push(CommonAncestor {
                fish: ancestor,
                dam_generations: dam_distance,
                sire_generations: sire_distance,
                certainty: if confirmed {
                    AncestryCertainty::Confirmed
                } else {
                    AncestryCertainty::Possible
                },
            });
        }
        shared.sort_by_key(|ancestor| {
            (
                ancestor
                    .dam_generations
                    .saturating_add(ancestor.sire_generations),
                ancestor.fish,
            )
        });

        PairAncestry {
            shared,
            has_possible_fathers: dam_paths.has_possible_fathers || sire_paths.has_possible_fathers,
            has_unrecorded_parentage: dam_paths.has_unrecorded_parentage
                || sire_paths.has_unrecorded_parentage,
        }
    }

    fn ancestry_paths(&self, root: FishId, possible_root: bool) -> Paths {
        let mut paths = Paths::default();
        let mut pending = VecDeque::from([(root, 0_usize, possible_root)]);

        while let Some((fish_id, generations, possible)) = pending.pop_front() {
            if possible
                && paths
                    .confirmed
                    .get(&fish_id)
                    .is_some_and(|&known| known <= generations)
            {
                continue;
            }
            if !paths.record(fish_id, generations, possible) {
                continue;
            }
            let Some(fish) = self.fish(fish_id) else {
                paths.has_unrecorded_parentage = true;
                continue;
            };
            let index = match fish.birth {
                Birth::Litter(index) => index,
                Birth::Founder(_) | Birth::Designed | Birth::Exchange(_) => {
                    paths.has_unrecorded_parentage = true;
                    continue;
                }
            };
            let Some(litter) = self.broods.get(index) else {
                paths.has_unrecorded_parentage = true;
                continue;
            };

            let next = generations.saturating_add(1);
            pending.push_back((litter.dam, next, possible));
            match litter.father {
                Parentage::Known(id) => pending.push_back((id, next, possible)),
                Parentage::Candidates(ids) => {
                    paths.has_possible_fathers = true;
                    pending.push_back((ids[0], next, true));
                    pending.push_back((ids[1], next, true));
                }
                Parentage::Unrecorded => paths.has_unrecorded_parentage = true,
            }
        }
        paths
    }
}
