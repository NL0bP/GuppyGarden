use super::*;
use rand::{SeedableRng, rngs::StdRng};

fn setup(seed: u64) -> (Garden, StdRng) {
    let mut rng = StdRng::seed_from_u64(seed);
    (Garden::blond(&mut rng), rng)
}

fn sire_with_dose(garden: &Garden, dose: usize) -> Fish {
    *garden
        .stock
        .iter()
        .find(|f| f.sex == Sex::Sire && f.genes.color.dose() == dose)
        .unwrap()
}

#[test]
fn grey_founders_look_alike_and_either_can_be_the_carrier() {
    let mut carrier_ids = HashSet::new();
    for seed in 0..48 {
        let (garden, _) = setup(seed);
        assert!(garden.valid());
        assert_eq!(garden.model, ColorModel::Blond);
        assert_eq!(garden.stock.len(), 3);
        let carrier = sire_with_dose(&garden, 1);
        let other = sire_with_dose(&garden, 0);
        assert_eq!(garden.model.color(carrier.genes), BodyColor::Grey);
        assert_eq!(garden.model.color(other.genes), BodyColor::Grey);
        assert_eq!(carrier.genes.tail, other.genes.tail);
        assert_eq!(carrier.genes.pattern, other.genes.pattern);
        assert_eq!(
            garden.model.color(garden.parent(Sex::Dam).genes),
            BodyColor::Blond
        );
        carrier_ids.insert(carrier.id);
    }
    assert_eq!(carrier_ids.len(), 2);
}

#[test]
fn blond_ratios_follow_all_four_gamete_combinations_in_either_direction() {
    let wild = Locus(0, 0);
    let carrier = Locus(0, 1);
    let blond = Locus(1, 1);
    for (dam, sire, light_in_four) in [
        (wild, blond, 0),
        (carrier, blond, 2),
        (carrier, carrier, 1),
        (blond, blond, 4),
    ] {
        for (a, b) in [(dam, sire), (sire, dam)] {
            let light = [a.0, a.1]
                .into_iter()
                .flat_map(|x| {
                    [b.0, b.1].map(|y| {
                        ColorModel::Blond.color(Genes {
                            color: Locus(x, y),
                            tail: wild,
                            pattern: wild,
                        })
                    })
                })
                .filter(|color| *color == BodyColor::Blond)
                .count();
            assert_eq!(light, light_in_four);
        }
    }
}

#[test]
fn test_cross_evidence_uses_actual_fry_and_survives_reselection_and_reload() {
    let (mut garden, mut rng) = setup(73);
    let other = sire_with_dose(&garden, 0);
    let carrier = sire_with_dose(&garden, 1);
    garden.select(&other);
    garden.spawn_brood(&mut rng);
    let first = garden.brood.clone();
    assert!(first.iter().all(|f| f.genes.color.dose() == 1));
    let notes = BlondJournal::from_garden(&garden);
    assert_eq!(
        notes.record_for(other.id).unwrap().test_crosses,
        Tally {
            broods: 1,
            grey: 6,
            blond: 0
        }
    );
    assert_eq!(
        notes.record_for(carrier.id).unwrap().test_crosses,
        Tally::default()
    );
    garden.select(&carrier);
    let mut light = 0;
    for _ in 0..15 {
        garden.spawn_brood(&mut rng);
        light += garden
            .brood
            .iter()
            .filter(|f| f.genes.color.dose() == 2)
            .count();
    }
    assert!(light > 0 && light < 15 * BROOD_SIZE);
    let mut restored: Garden =
        serde_json::from_str(&serde_json::to_string(&garden).unwrap()).unwrap();
    assert!(restored.valid());
    assert_eq!(restored.brood_count(), 16);
    assert_eq!(restored.brood_at(0).unwrap(), first);
    assert_eq!(restored.brood_at(15).unwrap(), garden.brood);
    let notes = BlondJournal::from_garden(&restored);
    assert_eq!(
        notes.record_for(carrier.id).unwrap().test_crosses,
        Tally {
            broods: 15,
            grey: 90 - light,
            blond: light
        }
    );
    assert_eq!(notes.fixed_at, None);
    restored.select_from_brood(0, first[0].id);
    assert_eq!(restored.parent(first[0].sex), first[0]);
    assert!(restored.valid());
}

#[test]
fn small_carrier_litters_can_be_all_grey_or_all_blond_and_neither_fixes_a_line() {
    let (mut garden, mut rng) = setup(97);
    garden.select(&sire_with_dose(&garden, 1));
    let (mut all_grey, mut all_blond) = (false, false);
    for _ in 0..1024 {
        garden.spawn_brood(&mut rng);
        let counts = Tally::from_brood(&garden.brood);
        all_grey |= counts.blond == 0;
        all_blond |= counts.grey == 0;
        if all_grey && all_blond {
            break;
        }
    }
    assert!(all_grey && all_blond);
    assert_eq!(BlondJournal::from_garden(&garden).fixed_at, None);
}

#[test]
fn selected_light_siblings_breed_true_in_both_sexes_and_the_journal_marks_the_cross() {
    let (mut garden, mut rng) = setup(17);
    garden.select(&sire_with_dose(&garden, 1));
    let pair = (0..64)
        .find_map(|_| {
            garden.spawn_brood(&mut rng);
            let light = |sex| {
                garden
                    .brood
                    .iter()
                    .copied()
                    .find(|f| f.sex == sex && f.genes.color.dose() == 2)
            };
            Some([light(Sex::Dam)?, light(Sex::Sire)?])
        })
        .unwrap();
    for fish in pair {
        garden.select(&fish);
    }
    let previous = garden.brood_count();
    assert_eq!(BlondJournal::from_garden(&garden).fixed_at, None);
    let mut sexes = [false; 2];
    for _ in 0..12 {
        garden.spawn_brood(&mut rng);
        for fry in &garden.brood {
            assert_eq!(garden.model.color(fry.genes), BodyColor::Blond);
            assert_eq!(fry.generation, 2);
            assert_eq!(fry.parents, Some(pair.map(|p| p.id)));
            sexes[fry.sex.slot()] = true;
        }
    }
    assert_eq!(sexes, [true, true]);
    assert_eq!(
        BlondJournal::from_garden(&garden).fixed_at,
        Some(previous + 1)
    );
}

#[test]
fn a_light_fry_from_a_grey_dam_also_proves_the_founding_sires_carrier_status() {
    let (mut garden, mut rng) = setup(27);
    let wild = sire_with_dose(&garden, 0);
    let carrier = sire_with_dose(&garden, 1);
    garden.select(&wild);
    let grey_daughter = (0..20)
        .find_map(|_| {
            garden.spawn_brood(&mut rng);
            garden.brood.iter().copied().find(|f| f.sex == Sex::Dam)
        })
        .unwrap();
    garden.select(&grey_daughter);
    garden.select(&carrier);
    let proof = (0..40)
        .find_map(|_| {
            garden.spawn_brood(&mut rng);
            garden
                .brood
                .iter()
                .any(|f| garden.model.color(f.genes) == BodyColor::Blond)
                .then(|| garden.brood_count())
        })
        .unwrap();
    let notes = BlondJournal::from_garden(&garden);
    let sire = notes.record_for(carrier.id).unwrap();
    assert_eq!(sire.confirmed_at, Some(proof));
    assert_eq!(sire.test_crosses, Tally::default());
    assert_eq!(notes.record_for(wild.id).unwrap().confirmed_at, None);
}

#[test]
fn a_test_cross_segregates_in_daughters_and_sons() {
    let (mut garden, mut rng) = setup(2026);
    garden.select(&sire_with_dose(&garden, 1));
    let mut observed = [[0; 2]; 2];
    for _ in 0..600 {
        garden.spawn_brood(&mut rng);
        for f in &garden.brood {
            let light = garden.model.color(f.genes) == BodyColor::Blond;
            observed[f.sex.slot()][usize::from(light)] += 1;
        }
    }
    for [grey, light] in observed {
        assert!((770..1030).contains(&grey) && (770..1030).contains(&light));
    }
}

#[test]
fn a_damaged_archive_with_impossible_offspring_or_records_out_of_order_is_rejected() {
    let (mut garden, mut rng) = setup(31);
    garden.select(&sire_with_dose(&garden, 0));
    for _ in 0..3 {
        garden.spawn_brood(&mut rng);
    }
    assert!(garden.valid());
    garden.earlier_broods.swap(0, 1);
    assert!(!garden.valid());
    garden.earlier_broods.swap(0, 1);
    let original = garden.earlier_broods[0][0];
    garden.earlier_broods[0][0].genes.color = Locus(1, 1);
    assert!(!garden.valid());
    garden.earlier_broods[0][0] = original;
    garden.select_from_brood(0, original.id);
    assert!(garden.valid());
    let last = garden.stock.last_mut().unwrap();
    last.sex = if last.sex == Sex::Sire {
        Sex::Dam
    } else {
        Sex::Sire
    };
    assert!(!garden.valid());
}
