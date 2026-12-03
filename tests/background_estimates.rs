use guppy_garden::{
    Sex::{Dam, Sire},
    breeding_room::{BreedingRoom, Origin, Study},
    lineage::{Genome, Strain},
};
use rand::{SeedableRng, rngs::StdRng};
use serde_json::{Value, json};

#[test]
fn photographed_backgrounds_have_labelled_game_formulas() {
    for (stock, formula) in [
        (Strain::PearlLemon, "mm gg ee XX"),
        (Strain::PearlGold, "MM gg EE xx"),
        (Strain::PearlGrey, "MM GG EE XX"),
        (Strain::Wild, "MM GG EE XX"),
        (Strain::WildDoubleSword, "MM GG EE XX"),
        (Strain::WildLowerSword, "MM GG EE XX"),
    ] {
        for sex in [Dam, Sire] {
            let genome = Genome::founder(stock, sex);
            assert_eq!(genome.background_formula(), formula, "{stock:?}");
            let saved = serde_json::to_value(genome).unwrap();
            assert_eq!(saved["background_estimates"], json!(([[true; 2]; 4])));
        }
    }

    for (stock, formula) in [
        (Strain::SilverA, "MM GG EE xx"),
        (Strain::HalfBlackWhite, "MM Gg Ee xx"),
        (Strain::Flamenco, "?? ?? ?? ??"),
    ] {
        let genome = Genome::founder(stock, Sire);
        assert_eq!(genome.background_formula(), formula, "{stock:?}");
        assert!(serde_json::to_value(genome).unwrap().get("background_estimates").is_none());
    }
}

#[test]
fn breeding_and_editing_keep_the_source_of_each_selected_copy() {
    let dam = Genome::founder(Strain::PearlGrey, Dam);
    let sire = Genome::founder(Strain::BackgroundGrey, Sire);
    let mut rng = StdRng::seed_from_u64(126);
    let f1 = Genome::offspring(dam, sire, Dam, &mut rng);
    assert_eq!(f1.background_formula(), "MM GG EE XX");
    assert_eq!(f1.background_formula_with_estimates(), "M*M G*G E*E X*X");
    let saved = serde_json::to_value(f1).unwrap();
    assert_eq!(saved["background_estimates"], json!(([[true, false]; 4])));
    assert!(f1.possible_child(dam, sire, Dam));

    let mut edited = f1.genotype();
    edited.background[0][0] = Some(true);
    edited.background[2][0] = None;
    let edited = serde_json::to_value(edited.build().unwrap()).unwrap();
    assert_eq!(edited["background_estimates"], json!([
        [false, false], [true, false], [false, false], [true, false]
    ]));

    let mut counts = [0; 2];
    for _ in 0..64 {
        let fry = Genome::offspring(f1, sire, Sire, &mut rng);
        let saved = serde_json::to_value(fry).unwrap();
        let estimated = saved["background_estimates"][0][0].as_bool().unwrap_or(false);
        counts[usize::from(estimated)] += 1;
        assert!(fry.possible_child(f1, sire, Sire));
    }
    assert!(counts.into_iter().all(|count| count > 0));
}

#[test]
fn estimate_cannot_label_an_unknown_copy() {
    let mut saved = serde_json::to_value(Genome::founder(Strain::PearlLemon, Dam)).unwrap();
    saved["background"][0][0] = Value::Null;
    assert!(!serde_json::from_value::<Genome>(saved).unwrap().valid());
}

#[test]
fn legacy_founder_remains_the_parent_of_its_recorded_brood() {
    let mut old = BreedingRoom::default();
    old.open_study(Study::PearlOnBodies);
    let [dam, sire] = old.family().pair;
    let brood = old.cross_with_count(3, &mut StdRng::seed_from_u64(34)).unwrap();
    let children: Vec<_> = old.broods[brood].ids().collect();
    let mut saved = serde_json::to_value(old).unwrap();
    let stock = saved["stock"].as_array_mut().unwrap();
    for entry in stock {
        let genome = entry["genome"].as_object_mut().unwrap();
        if genome.remove("background_estimates").is_some() {
            genome.insert("background".into(), json!(([[Option::<bool>::None; 2]; 4])));
        }
    }
    let mut restored: BreedingRoom = serde_json::from_value(saved).unwrap();
    assert!(restored.valid());
    let spare = restored.founders(Origin::Stock(Strain::PearlGold), Dam).unwrap();
    assert_eq!(restored.fish(spare).unwrap().genome.background_formula(), "?? ?? ?? ??");
    restored.apply_catalogue_background_estimates();
    assert_eq!(restored.fish(spare).unwrap().genome.background_formula(), "MM gg EE xx");
    assert!(restored.fish(spare).unwrap().genome.has_estimated_background());
    let previous_dam = restored.fish(dam).unwrap();
    assert!(!previous_dam.genome.has_estimated_background());
    let old_child = restored.fish(children[0]).unwrap().genome;
    let guppy_garden::breeding_room::Birth::Founder(origin @ Origin::Stock(_)) = previous_dam.birth else {
        panic!("catalogue mother");
    };
    let offered = restored.introduce(origin, Dam);
    assert_ne!(dam, offered);
    assert_eq!(restored.introduce(origin, Dam), offered);
    assert_eq!(restored.fish(dam).unwrap().genome, previous_dam.genome);
    assert_eq!(restored.fish(children[0]).unwrap().genome, old_child);
    assert_eq!(restored.broods[brood].father, guppy_garden::breeding_room::Parentage::Known(sire));
    assert!(restored.valid());
}
