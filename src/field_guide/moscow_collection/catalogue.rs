use super::{Strain, TANK_SIZE};
use crate::storage::AtlasSex;
use guppy_garden::{
    Sex,
    breeding_room::{BreedingRoom, FishId},
    lineage::{Appearance, Genome},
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
    nursery: Vec<FishId>,
    pages: Vec<BroodPage>,
}

impl Catalogue {
    pub(super) fn new(book: &BreedingRoom) -> Self {
        let mut catalogue = Self {
            filter: AtlasSex::Both,
            nursery: Vec::new(),
            pages: Vec::new(),
        };
        catalogue.index_broods(book);
        catalogue
    }

    pub(super) fn len(&self) -> usize {
        Strain::ALL.len() + self.pages.len()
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

    pub(super) fn set_filter(
        &mut self,
        book: &BreedingRoom,
        filter: AtlasSex,
        current_group: usize,
    ) -> usize {
        let current_group = current_group.min(self.len() - 1);
        if filter == self.filter {
            return current_group;
        }

        let first = Strain::ALL.len();
        let previous = (current_group >= first).then(|| {
            let page = &self.pages[current_group - first];
            (page.brood, page.page_index)
        });
        self.filter = filter;
        self.index_broods(book);

        let Some((brood, page_index)) = previous else {
            return current_group;
        };
        let next = self.pages.partition_point(|page| page.brood < brood);
        let Some(page) = self.pages.get(next) else {
            return self.len() - 1;
        };
        if page.brood == brood {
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
            self.nursery.extend(litter.ids().filter(|&id| {
                book.fish(id)
                    .is_some_and(|fish| only_sex.is_none_or(|sex| sex == fish.sex))
            }));
            let end = self.nursery.len();
            let page_count = (end - start).div_ceil(TANK_SIZE);
            for (page_index, start) in (start..end).step_by(TANK_SIZE).enumerate() {
                self.pages.push(BroodPage {
                    brood,
                    page_index,
                    page_count,
                    fish: start..(start + TANK_SIZE).min(end),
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
                fill_strain(strain, self.filter, fish);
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

        let nursery_count = self.nursery.len().min(TANK_SIZE / 2);
        let strain_count = TANK_SIZE - nursery_count;
        let strains = Strain::ALL;
        fish.clear();
        fish.extend(
            sample(rng, strains.len(), strain_count)
                .into_iter()
                .enumerate()
                .map(|(position, index)| {
                    let sex = display_sex(self.filter, position);
                    (sex, Genome::founder(strains[index], sex).appearance(sex))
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

pub(super) fn fill_strain(strain: Strain, filter: AtlasSex, fish: &mut Vec<(Sex, Appearance)>) {
    fish.clear();
    let mut looks = [None; 2];
    fish.extend((0..TANK_SIZE).map(|position| {
        let sex = display_sex(filter, position);
        let look =
            looks[sex.slot()].get_or_insert_with(|| Genome::founder(strain, sex).appearance(sex));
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
    use rand::{SeedableRng, rngs::SmallRng};

    #[test]
    fn every_catalogue_line_gets_a_full_tank_in_catalogue_order() {
        let book = BreedingRoom::default();
        let catalogue = Catalogue::new(&book);
        let mut rng = SmallRng::seed_from_u64(2023);
        let mut fish = Vec::new();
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
    fn sex_filters_fill_single_and_random_tanks() {
        let mut book = BreedingRoom::default();
        let mut rng = SmallRng::seed_from_u64(2023);
        book.cross_with_count(49, &mut rng).unwrap();
        let mut catalogue = Catalogue::new(&book);
        let mut fish = Vec::new();
        for (filter, expected) in [(AtlasSex::Males, Sex::Sire), (AtlasSex::Females, Sex::Dam)] {
            assert_eq!(catalogue.set_filter(&book, filter, 0), 0);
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
        let remapped = catalogue.set_filter(&book, filter, start + 2);
        assert_eq!(remapped, last_page);
        assert_eq!(catalogue.len(), last_page + 1);
        assert_eq!(catalogue.nursery, expected);

        catalogue.set_filter(&book, AtlasSex::Both, remapped);
        assert_eq!(catalogue.set_filter(&book, filter, start + 3), last_page);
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
