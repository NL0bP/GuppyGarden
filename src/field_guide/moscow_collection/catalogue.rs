use super::{Strain, TANK_SIZE};
use crate::storage::AtlasSex;
use guppy_garden::{
    Sex,
    breeding_room::{BreedingRoom, FishId},
    lineage::Appearance,
    localized_format,
};
use rand::{
    Rng,
    seq::{SliceRandom, index::sample},
};
use std::{borrow::Cow, ops::Range};

struct BroodPage {
    brood: usize,
    page_index: usize,
    page_count: usize,
    fish: Range<usize>,
}

pub(super) struct Catalogue {
    filter: AtlasSex,
    fish_count: usize,
    nursery: Vec<FishId>,
    pages: Vec<BroodPage>,
}

impl Catalogue {
    pub(super) fn new(book: &BreedingRoom) -> Self {
        let mut catalogue = Self {
            filter: AtlasSex::Both,
            fish_count: TANK_SIZE,
            nursery: Vec::new(),
            pages: Vec::new(),
        };
        catalogue.index_broods(book);
        catalogue
    }

    pub(super) fn len(&self) -> usize {
        Strain::ALL.len() + self.pages.len()
    }

    pub(super) fn fish_count(&self) -> usize {
        self.fish_count
    }

    pub(super) fn first_brood_group(&self) -> Option<usize> {
        (!self.pages.is_empty()).then_some(Strain::ALL.len())
    }

    pub(super) fn label(&self, book: &BreedingRoom, group: usize) -> Cow<'static, str> {
        if let Some(strain) = Strain::ALL.get(group) {
            return Cow::Borrowed(strain.label());
        }
        let page = &self.pages[group - Strain::ALL.len()];
        let family = book.families[book.broods[page.brood].family].display_name();
        let brood = page.brood + 1;
        if page.page_count == 1 {
            Cow::Owned(localized_format!(
                "{family} · Выводок №{brood}",
                "{family} · Brood #{brood}"
            ))
        } else {
            let number = page.page_index + 1;
            let count = page.page_count;
            Cow::Owned(localized_format!(
                "{family} · Выводок №{brood} · {number}/{count}",
                "{family} · Brood #{brood} · {number}/{count}",
            ))
        }
    }

    pub(super) fn set_population(
        &mut self,
        book: &BreedingRoom,
        filter: AtlasSex,
        count: usize,
        current_group: usize,
    ) -> usize {
        let current_group = current_group.min(self.len() - 1);
        if filter == self.filter && count == self.fish_count {
            return current_group;
        }

        let first = Strain::ALL.len();
        let previous = (current_group >= first).then(|| {
            let page = &self.pages[current_group - first];
            (page.brood, page.page_index * self.fish_count)
        });
        self.filter = filter;
        self.fish_count = count;
        self.index_broods(book);

        let Some((brood, fish_offset)) = previous else {
            return current_group;
        };
        let next = self.pages.partition_point(|page| page.brood < brood);
        let Some(page) = self.pages.get(next) else {
            return self.len() - 1;
        };
        if page.brood == brood {
            let page_index = fish_offset / self.fish_count;
            return first + next + page_index.min(page.page_count - 1);
        }
        if next > 0 && brood - self.pages[next - 1].brood < page.brood - brood {
            first + next - 1
        } else {
            first + next
        }
    }

    fn index_broods(&mut self, book: &BreedingRoom) {
        self.nursery.clear();
        self.pages.clear();
        let only_sex = match self.filter {
            AtlasSex::Both => None,
            AtlasSex::Males => Some(Sex::Sire),
            AtlasSex::Females => Some(Sex::Dam),
        };
        for (brood, litter) in book.broods.iter().enumerate() {
            let start = self.nursery.len();
            self.nursery.extend(litter.remaining_ids().filter(|&id| {
                book.fish(id)
                    .is_some_and(|fish| only_sex.is_none_or(|sex| sex == fish.sex))
            }));
            let end = self.nursery.len();
            let page_count = (end - start).div_ceil(self.fish_count);
            for (page_index, start) in (start..end).step_by(self.fish_count).enumerate() {
                self.pages.push(BroodPage {
                    brood,
                    page_index,
                    page_count,
                    fish: start..(start + self.fish_count).min(end),
                });
            }
        }
    }

    pub(super) fn fill(
        &self,
        book: &BreedingRoom,
        group: usize,
        mixed: bool,
        rng: &mut impl Rng,
        fish: &mut Vec<(Sex, Appearance)>,
    ) {
        if !mixed {
            if let Some(&strain) = Strain::ALL.get(group) {
                fill_strain(strain, self.filter, self.fish_count, fish);
            } else {
                let page = &self.pages[group - Strain::ALL.len()];
                fish.clear();
                fish.extend(
                    self.nursery[page.fish.clone()]
                        .iter()
                        .filter_map(|&id| book.fish(id).map(|fish| (fish.sex, fish.look()))),
                );
            }
            return;
        }

        let nursery_count = if self.fish_count == 1 {
            usize::from(!self.nursery.is_empty() && rng.random_bool(0.5))
        } else {
            self.nursery.len().min(self.fish_count / 2)
        };
        let strain_count = self.fish_count - nursery_count;
        let strains = Strain::ALL;
        fish.clear();
        fish.extend(
            sample(rng, strains.len(), strain_count)
                .into_iter()
                .enumerate()
                .map(|(position, index)| {
                    let sex = display_sex(self.filter, position);
                    (sex, crate::atlas_models::stock(strains[index], sex))
                }),
        );
        fish.extend(
            sample(rng, self.nursery.len(), nursery_count)
                .into_iter()
                .filter_map(|index| {
                    book.fish(self.nursery[index])
                        .map(|fish| (fish.sex, fish.look()))
                }),
        );
        fish.shuffle(rng);
    }
}

pub(super) fn fill_strain(
    strain: Strain,
    filter: AtlasSex,
    count: usize,
    fish: &mut Vec<(Sex, Appearance)>,
) {
    fish.clear();
    let mut looks = [None; 2];
    fish.extend((0..count).map(|position| {
        let sex = display_sex(filter, position);
        let look = looks[sex.slot()].get_or_insert_with(|| crate::atlas_models::stock(strain, sex));
        (sex, *look)
    }));
}

fn display_sex(filter: AtlasSex, position: usize) -> Sex {
    match filter {
        AtlasSex::Both if position % 3 == 1 => Sex::Dam,
        AtlasSex::Both | AtlasSex::Males => Sex::Sire,
        AtlasSex::Females => Sex::Dam,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use guppy_garden::lineage::Genome;
    use rand::{SeedableRng, rngs::SmallRng};

    #[test]
    fn every_catalogue_line_gets_a_full_tank_in_catalogue_order() {
        let book = BreedingRoom::default();
        let catalogue = Catalogue::new(&book);
        let mut rng = SmallRng::seed_from_u64(2023);
        let mut fish = Vec::new();
        assert_eq!(catalogue.fish_count(), 24);
        assert_eq!(catalogue.len(), Strain::ALL.len());
        assert_eq!(catalogue.first_brood_group(), None);

        for (group, &strain) in Strain::ALL.iter().enumerate() {
            assert_eq!(catalogue.label(&book, group), strain.label());
            catalogue.fill(&book, group, false, &mut rng, &mut fish);
            assert_eq!(fish.len(), 24, "{strain:?}");
            assert_eq!(fish.iter().filter(|(sex, _)| *sex == Sex::Dam).count(), 8);
            for &(sex, look) in &fish {
                assert_eq!(look, Genome::founder(strain, sex).appearance(sex));
            }
        }
    }

    #[test]
    fn single_and_mixed_tanks_fill_at_both_population_limits() {
        let book = BreedingRoom::default();
        let mut catalogue = Catalogue::new(&book);
        let mut rng = SmallRng::seed_from_u64(2023);
        let mut fish = Vec::new();
        for count in [1, 120] {
            assert_eq!(
                catalogue.set_population(&book, AtlasSex::Females, count, 0),
                0
            );
            assert_eq!(catalogue.fish_count(), count);
            for mixed in [false, true] {
                catalogue.fill(&book, 0, mixed, &mut rng, &mut fish);
                assert_eq!(fish.len(), count);
                assert!(fish.iter().all(|(sex, _)| *sex == Sex::Dam));
            }
        }
    }

    #[test]
    fn a_single_random_fish_can_come_from_saved_broods() {
        let mut book = BreedingRoom::default();
        let mut rng = SmallRng::seed_from_u64(2023);
        let brood = book.cross_with_count(1, &mut rng).unwrap();
        let saved = book.fish(book.broods[brood].first).unwrap();
        let saved_look = saved.look();
        assert!(Strain::ALL.iter().all(|&strain| {
            Genome::founder(strain, saved.sex).appearance(saved.sex) != saved_look
        }));

        let mut catalogue = Catalogue::new(&book);
        catalogue.set_population(&book, AtlasSex::Both, 1, 0);
        let mut fish = Vec::new();
        let mut from_nursery = 0;
        for _ in 0..32 {
            catalogue.fill(&book, 0, true, &mut rng, &mut fish);
            assert_eq!(fish.len(), 1);
            from_nursery += usize::from(fish[0] == (saved.sex, saved_look));
        }
        assert!((1..32).contains(&from_nursery));
    }

    #[test]
    fn repaging_keeps_the_saved_brood_and_preserves_every_fish() {
        let mut book = BreedingRoom::default();
        let mut rng = SmallRng::seed_from_u64(2023);
        book.cross_with_count(3, &mut rng).unwrap();
        let brood = book.cross_with_count(120, &mut rng).unwrap();
        book.cross_with_count(5, &mut rng).unwrap();

        let mut catalogue = Catalogue::new(&book);
        let start = catalogue.first_brood_group().unwrap();
        let one_fish_group = catalogue.set_population(&book, AtlasSex::Both, 1, start + 3);
        assert_eq!(one_fish_group, start + 3 + 48);

        let mut fish = Vec::new();
        let mut split = Vec::new();
        for group in start + 3..start + 123 {
            catalogue.fill(&book, group, false, &mut rng, &mut fish);
            assert_eq!(fish.len(), 1);
            split.extend_from_slice(&fish);
        }
        let full_group = catalogue.set_population(&book, AtlasSex::Both, 120, one_fish_group);
        assert_eq!(full_group, start + 1);
        assert_eq!(catalogue.len(), start + 3);
        catalogue.fill(&book, full_group, false, &mut rng, &mut fish);
        let expected: Vec<_> = book.broods[brood]
            .ids()
            .map(|id| {
                let fish = book.fish(id).unwrap();
                (fish.sex, fish.look())
            })
            .collect();
        assert_eq!(split, expected);
        assert_eq!(fish, expected);
    }

    #[test]
    fn sex_filters_fill_single_and_random_tanks() {
        let mut book = BreedingRoom::default();
        let mut rng = SmallRng::seed_from_u64(2023);
        book.cross_with_count(49, &mut rng).unwrap();
        let mut catalogue = Catalogue::new(&book);
        let mut fish = Vec::new();
        for (filter, expected) in [(AtlasSex::Males, Sex::Sire), (AtlasSex::Females, Sex::Dam)] {
            assert_eq!(catalogue.set_population(&book, filter, TANK_SIZE, 0), 0);
            for mixed in [false, true] {
                catalogue.fill(&book, 0, mixed, &mut rng, &mut fish);
                assert_eq!(fish.len(), 24);
                assert!(fish.iter().all(|(sex, _)| *sex == expected));
                assert_eq!(fish.iter().any(|entry| *entry != fish[0]), mixed);
            }
        }
    }

    #[test]
    fn saved_broods_each_get_as_many_pages_as_their_fish_need() {
        let mut book = BreedingRoom::default();
        let mut rng = SmallRng::seed_from_u64(2023);
        let first = book.cross_with_count(49, &mut rng).unwrap();
        let second = book.cross_with_count(6, &mut rng).unwrap();
        book.branch("Новая семья").unwrap();
        let third = book.cross_with_count(25, &mut rng).unwrap();

        let catalogue = Catalogue::new(&book);
        let start = Strain::ALL.len();
        assert_eq!(catalogue.first_brood_group(), Some(start));
        assert_eq!(catalogue.len(), start + 6);
        let mut fish = Vec::new();
        let mut seen = Vec::new();
        for (page_index, (brood, size)) in [
            (first, 24),
            (first, 24),
            (first, 1),
            (second, 6),
            (third, 24),
            (third, 1),
        ]
        .into_iter()
        .enumerate()
        {
            let page = &catalogue.pages[page_index];
            assert_eq!(page.brood, brood);
            let ids = &catalogue.nursery[page.fish.clone()];
            seen.extend_from_slice(ids);
            let expected: Vec<_> = ids
                .iter()
                .map(|&id| {
                    let fish = book.fish(id).unwrap();
                    (fish.sex, fish.look())
                })
                .collect();
            catalogue.fill(&book, start + page_index, false, &mut rng, &mut fish);
            assert_eq!(fish.len(), size);
            assert_eq!(fish, expected);
        }
        let expected: Vec<_> = book.broods.iter().flat_map(|brood| brood.ids()).collect();
        assert_eq!(seen, expected);
        guppy_garden::localization::with_language(
            guppy_garden::localization::Language::Russian,
            || {
                assert!(
                    catalogue
                        .label(&book, start + 2)
                        .ends_with("Выводок №1 · 3/3")
                );
                assert_eq!(
                    catalogue.label(&book, start + 5),
                    "Новая семья · Выводок №3 · 2/2"
                );
            },
        );
    }

    #[test]
    fn filtering_remaps_the_current_brood_page_and_skips_empty_broods() {
        let mut book = BreedingRoom::default();
        let mut rng = SmallRng::seed_from_u64(2023);
        let first = book.cross_with_count(49, &mut rng).unwrap();
        let last = book.cross_with_count(1, &mut rng).unwrap();
        let sex = if book.fish(book.broods[last].first).unwrap().sex == Sex::Dam {
            Sex::Sire
        } else {
            Sex::Dam
        };
        let filter = if sex == Sex::Sire {
            AtlasSex::Males
        } else {
            AtlasSex::Females
        };
        let expected: Vec<_> = book.broods[first]
            .ids()
            .filter(|&id| book.fish(id).unwrap().sex == sex)
            .collect();
        assert!(!expected.is_empty());
        assert!(expected.len() <= 48);

        let mut catalogue = Catalogue::new(&book);
        let start = catalogue.first_brood_group().unwrap();
        let last_page = start + expected.len().div_ceil(TANK_SIZE) - 1;
        let remapped = catalogue.set_population(&book, filter, TANK_SIZE, start + 2);
        assert_eq!(remapped, last_page);
        assert_eq!(catalogue.len(), last_page + 1);
        assert_eq!(catalogue.nursery, expected);

        catalogue.set_population(&book, AtlasSex::Both, TANK_SIZE, remapped);
        assert_eq!(
            catalogue.set_population(&book, filter, TANK_SIZE, start + 3),
            last_page
        );
    }

    #[test]
    fn a_large_nursery_cannot_crowd_out_the_builtin_lines_in_a_random_tank() {
        let mut book = BreedingRoom::default();
        let mut rng = SmallRng::seed_from_u64(2023);
        let brood = book.cross_with_count(49, &mut rng).unwrap();
        let nursery: Vec<_> = book.broods[brood]
            .ids()
            .map(|id| {
                let fish = book.fish(id).unwrap();
                (fish.sex, fish.look())
            })
            .collect();
        let catalogue = Catalogue::new(&book);
        let mut fish = Vec::new();
        catalogue.fill(&book, 0, true, &mut rng, &mut fish);
        assert_eq!(fish.len(), TANK_SIZE);
        assert_eq!(
            fish.iter().filter(|fish| nursery.contains(fish)).count(),
            12
        );
    }
}
