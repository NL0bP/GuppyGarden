use guppy_garden::{
    Sex,
    breeding_room::BreedingRoom,
    lineage::{Genome, Strain},
};
use rand::{SeedableRng, rngs::StdRng};
use std::collections::BTreeSet;

#[test]
fn setting_body_alleles_in_the_editor_changes_the_visible_phenotype_and_the_offspring() {
    use guppy_garden::lineage::BodyMeasure;
    let mut dam = Genome::founder(Strain::Wild, Sex::Dam).genotype();
    let mut sire = Genome::founder(Strain::Wild, Sex::Sire).genotype();
    for m in BodyMeasure::ALL {
        let bounds = m.range();
        let lo = *bounds.start();
        let hi = *bounds.end();
        dam.set_body_alleles(m, [lo, lo]).unwrap();
        sire.set_body_alleles(m, [hi, hi]).unwrap();
        assert!(sire.set_body_alleles(m, [0, 0]).is_err());
        assert_eq!(sire.body_alleles(m), [hi, hi]);
    }
    let mut rng = StdRng::seed_from_u64(8);
    let child = Genome::offspring(
        dam.build().unwrap(),
        sire.build().unwrap(),
        Sex::Sire,
        &mut rng,
    );
    let look = child.appearance(Sex::Sire);
    assert_eq!(look.body_length_mm, 29);
    assert_eq!(look.body_depth_pct, 23);
    for m in BodyMeasure::ALL {
        assert_eq!(
            child.genotype().body_alleles(m),
            [*m.range().start(), *m.range().end()]
        );
    }
}

#[test]
fn a_full_large_litter_retains_every_fry_including_the_last_selected_parent() {
    let mut room = BreedingRoom::default();
    let mut rng = StdRng::seed_from_u64(120);
    let initial = room.cross(&mut rng).unwrap();
    assert!((18..=32).contains(&room.broods[initial].count));
    let large = room.cross_with_count(120, &mut rng).unwrap();
    assert_eq!(room.broods[large].ids().count(), 120);
    let last = room.broods[large].ids().next_back().unwrap();
    room.select(last).unwrap();
    let little = room.cross_with_count(1, &mut rng).unwrap();
    assert_eq!(room.broods[little].count, 1);
    assert!(room.cross_with_count(0, &mut rng).is_err());
    assert_eq!(room.broods.len(), 3);
    let recovered: BreedingRoom =
        serde_json::from_str(&serde_json::to_string(&room).unwrap()).unwrap();
    assert!(recovered.valid());
    assert!(recovered.family().pair.contains(&last));
}

#[test]
fn siblings_vary_in_body_build_and_dorsal_size_and_pass_their_measurements_to_the_next_generation()
{
    let dam = Genome::founder(Strain::MoscowBlue, Sex::Dam);
    let sire = Genome::founder(Strain::YellowPearl, Sex::Sire);
    let mut rng = StdRng::seed_from_u64(931);
    let mut dimensions: [BTreeSet<u8>; 4] = Default::default();
    for _ in 0..64 {
        let child = Genome::offspring(dam, sire, Sex::Sire, &mut rng);
        assert!(child.possible_child(dam, sire, Sex::Sire));
        let look = child.appearance(Sex::Sire);
        for (group, value) in dimensions.iter_mut().zip([
            look.body_length_mm,
            look.body_depth_pct,
            look.dorsal_height_pct,
            look.dorsal_length_pct,
        ]) {
            group.insert(value);
        }
        let granddaughter = Genome::offspring(dam, child, Sex::Dam, &mut rng);
        assert!(granddaughter.possible_child(dam, child, Sex::Dam));
    }
    assert!(dimensions.iter().all(|v| v.len() >= 3));
}

#[test]
fn lineage_saved_before_body_measurements_can_continue_breeding_and_invalid_measures_are_rejected()
{
    let mut room = BreedingRoom::default();
    let mut rng = StdRng::seed_from_u64(105);
    room.cross(&mut rng).unwrap();
    room.open_study(guppy_garden::breeding_room::Study::Colombia);
    room.cross(&mut rng).unwrap();
    let mut data = serde_json::to_value(&room).unwrap();
    for entry in data["stock"].as_array_mut().unwrap() {
        entry["genome"]
            .as_object_mut()
            .unwrap()
            .remove("morphology");
    }
    let mut old: BreedingRoom = serde_json::from_value(data.clone()).unwrap();
    assert!(old.valid());
    assert_eq!(old.fish(1).unwrap().look().body_length_mm, 34);
    old.cross(&mut rng).unwrap();
    assert!(old.valid());
    let mut measured = serde_json::to_value(old).unwrap();
    measured["stock"][0]["genome"]["morphology"]["depth"] = serde_json::json!([255, 255]);
    assert!(
        !serde_json::from_value::<BreedingRoom>(measured)
            .unwrap()
            .valid()
    );
}
