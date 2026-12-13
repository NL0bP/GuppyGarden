use guppy_garden::Sex::{Dam, Sire};
use guppy_garden::breeding_room::{Birth, BreedingRoom, Parentage};
use guppy_garden::lineage::{
    Genome, GenotypeSpec, MACULATUS, MALINKA, PEARL, Strain, VAR, forecast,
};
use rand::{SeedableRng, rngs::StdRng};

#[test]
fn a_real_fry_can_be_copied_without_losing_parental_phase_or_unrecorded_alleles() {
    let mut rng = StdRng::seed_from_u64(681);
    let dam = Genome::founder(Strain::SilverA, Dam);
    let sire = Genome::founder(Strain::Malinka, Sire);
    for sex in [Dam, Sire] {
        let original = Genome::offspring(dam, sire, sex, &mut rng);
        let spec = original.genotype();
        assert_eq!(
            spec.background,
            [
                [Some(false), None],
                [Some(false), None],
                [Some(false), None],
                [Some(true), None]
            ]
        );
        assert_eq!(spec.build().unwrap(), original);
        assert_eq!(
            serde_json::from_slice::<GenotypeSpec>(&serde_json::to_vec(&spec).unwrap())
                .unwrap()
                .build()
                .unwrap(),
            original
        );
        let mut carrier = spec;
        carrier.blond = [true, false];
        let edited = carrier.build().unwrap();
        assert_eq!(edited.genotype(), carrier);
        assert_eq!(edited.appearance(sex), original.appearance(sex));
        assert_eq!(edited.genotype().blond, [true, false]);
        let mut revert = edited.genotype();
        revert.blond = spec.blond;
        assert_eq!(revert.build().unwrap(), original);
    }
}

#[test]
fn setting_both_chromosome_copies_drives_the_existing_sex_specific_cross() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let mut spec = GenotypeSpec::from_strain(Strain::Wild, Sire);
    spec.var = [false, true];
    spec.malinka = [true, false];
    spec.maculatus = true;
    spec.background = [
        [Some(false); 2],
        [Some(true), Some(false)],
        [Some(true); 2],
        [Some(true); 2],
    ];
    let sire = spec.build().unwrap();
    let father = sire.appearance(Sire);
    assert_eq!(
        father.ornaments & (VAR | MALINKA | MACULATUS),
        VAR | MALINKA | MACULATUS
    );
    assert_eq!(sire.background_formula(), "MM Gg ee xx");
    let dam = Genome::founder(Strain::Wild, Dam);
    let rows = forecast(dam, sire);
    assert!(
        rows.iter()
            .any(|r| r.contains("Var") && r.contains("дочери 1,9%") && r.contains("сыновья 98,1%"))
    );
    let mut rng = StdRng::seed_from_u64(704);
    let son = Genome::offspring(dam, sire, Sire, &mut rng);
    let daughter = Genome::offspring(dam, sire, Dam, &mut rng);
    assert_ne!(son.appearance(Sire).ornaments & MACULATUS, 0);
    assert_eq!(son.genotype().malinka, [false, false]);
    assert_eq!(daughter.genotype().malinka, [false, true]);
    assert!(!daughter.genotype().maculatus);
}

#[test]
fn switching_sex_drops_incompatible_marks_and_invalid_explicit_combinations_are_rejected() {
    let mut spec = GenotypeSpec::from_strain(Strain::Malinka, Dam);
    assert_eq!(spec.malinka, [true, true]);
    spec.maculatus = true;
    assert!(spec.build().is_err());
    spec.maculatus = false;
    spec.set_sex(Sire);
    assert_eq!(spec.malinka, [true, false]);
    assert!(spec.build().is_ok());
    spec.malinka[1] = true;
    assert!(spec.build().is_err());
    spec.malinka[1] = false;
    spec.maculatus = true;
    spec.set_sex(Dam);
    assert!(!spec.maculatus);
    assert!(spec.build().is_ok());
}

#[test]
fn changing_the_coat_template_keeps_the_edited_background_and_carrier_status() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let mut spec = GenotypeSpec::from_strain(Strain::SilverA, Sire);
    assert_eq!(spec.background_name(), Some("Серебряный"));
    spec.blond = [false, true];
    let prior = spec.build().unwrap();
    spec.use_strain_appearance(Strain::PearlLemon);
    let fish = spec.build().unwrap();
    assert_eq!(fish.background_formula(), prior.background_formula());
    assert_eq!(fish.blond_locus(), prior.blond_locus());
    assert_ne!(fish.appearance(Sire).ornaments & PEARL, 0);
    assert_ne!(fish.appearance(Sire).body, prior.appearance(Sire).body);
}

#[test]
fn applying_only_the_coat_preserves_the_original_y_linked_mark() {
    for (original, template, marked) in [
        (Strain::Wild, Strain::Maculatus, false),
        (Strain::Maculatus, Strain::Wild, true),
    ] {
        let mut spec = GenotypeSpec::from_strain(original, Sire);
        assert_ne!(spec.maculatus, GenotypeSpec::from_strain(template, Sire).maculatus);
        spec.use_strain_appearance(template);
        assert_eq!(spec.maculatus, marked);
        let look = spec.build().unwrap().appearance(Sire);
        assert_eq!(look.ornaments & MACULATUS != 0, marked);
    }
}

#[test]
fn named_founders_get_distinct_numbers_and_can_parent_a_litter_without_editing_the_original() {
    let mut room = BreedingRoom::default();
    let mut rng = StdRng::seed_from_u64(52);
    let first = room.cross(&mut rng).unwrap();
    let id = room.broods[first].ids().next().unwrap();
    let original = room.fish(id).unwrap();
    let before = original.genome;
    let parents = room.family().pair;
    let mut spec = before.genotype();
    spec.blond = [true, true];
    let requested = spec.build().unwrap();
    let created = room.create_founder("  Линия Софьи  ", requested).unwrap();
    let twin = room.create_founder("Линия Софьи", requested).unwrap();
    assert_ne!(created, twin);
    assert_eq!(room.name(created), format!("Линия Софьи №{created}"));
    assert_eq!(room.family().pair, parents);
    assert_eq!(room.fish(id).unwrap().genome, before);
    assert_eq!(room.fish(id).unwrap().birth, Birth::Litter(first));
    assert_eq!(room.fish(created).unwrap().birth, Birth::Designed);
    assert_eq!(room.fish(created).unwrap().generation, Some(0));
    assert!(room.birth(created).is_none());
    room.select(created).unwrap();
    let litter = room.cross(&mut rng).unwrap();
    let pair = room.family().pair;
    assert_eq!(room.broods[litter].dam, pair[0]);
    assert_eq!(room.broods[litter].father, Parentage::Known(pair[1]));
    let saved: BreedingRoom = serde_json::from_slice(&serde_json::to_vec(&room).unwrap()).unwrap();
    assert!(saved.valid());
    assert_eq!(saved.name(created), format!("Линия Софьи №{created}"));
    assert_eq!(saved.fish(created).unwrap().genome, requested);
    assert_eq!(saved.fish(id).unwrap().genome, before);
    for fry in saved.broods[litter].ids() {
        let fish = saved.fish(fry).unwrap();
        assert!(fish.genome.possible_child(
            saved.fish(pair[0]).unwrap().genome,
            saved.fish(pair[1]).unwrap().genome,
            fish.sex
        ));
    }
}

#[test]
fn old_rooms_load_and_invalid_designer_names_records_or_genomes_are_rejected() {
    let old = serde_json::to_value(BreedingRoom::default()).unwrap();
    assert!(old.get("designed_names").is_none());
    let mut room: BreedingRoom = serde_json::from_value(old).unwrap();
    assert!(room.valid());
    let genome = Genome::founder(Strain::Variegated, Sire);
    let snapshot = serde_json::to_vec(&room).unwrap();
    for invalid in ["   ", "Икра\n№", &"Я".repeat(49)] {
        assert!(room.create_founder(invalid, genome).is_err());
        assert_eq!(serde_json::to_vec(&room).unwrap(), snapshot);
    }
    let id = room.create_founder("Парус", genome).unwrap();
    let clean = serde_json::to_value(&room).unwrap();
    let mut unnamed = clean.clone();
    unnamed.as_object_mut().unwrap().remove("designed_names");
    let damaged: BreedingRoom = serde_json::from_value(unnamed).unwrap();
    assert!(!damaged.valid());
    let mut wrong_sex = clean;
    wrong_sex["stock"][id as usize - 1]["sex"] = serde_json::json!("Dam");
    let damaged: BreedingRoom = serde_json::from_value(wrong_sex).unwrap();
    assert!(!damaged.valid());
}
