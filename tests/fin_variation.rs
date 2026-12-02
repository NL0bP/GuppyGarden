use guppy_garden::breeding_room::{
    BreedingRoom, FishFile, FshExchange, RoeError, RoeExchange, Specimen,
};
use guppy_garden::lineage::Genome;
use rand::{SeedableRng, rngs::StdRng};

fn variation(genome: Genome) -> serde_json::Value {
    serde_json::to_value(genome).unwrap()["selection"]["fin_variation"].clone()
}

fn brood(seed: u64) -> BreedingRoom {
    let mut room = BreedingRoom::default();
    room.cross_with_count(24, &mut StdRng::seed_from_u64(seed))
        .unwrap();
    room
}

#[test]
fn ordinary_crosses_produce_rare_variation_and_can_have_none() {
    let mut counts = Vec::new();
    for seed in 0..40 {
        let room = brood(seed);
        let changed = room.broods[0]
            .ids()
            .filter(|&id| !variation(room.fish(id).unwrap().genome).is_null())
            .count();
        assert!(room.valid());
        counts.push(changed);
    }
    assert!(counts.contains(&0));
    assert!(
        (8..=34).contains(&counts.iter().sum::<usize>()),
        "{counts:?}"
    );
}

fn changed_fry() -> (BreedingRoom, u32, Specimen) {
    (0..40)
        .find_map(|seed| {
            let room = brood(seed);
            let (id, fish) = room.broods[0].ids().find_map(|id| {
                let fish = room.fish(id).unwrap();
                let traits = variation(fish.genome);
                let has_original_trait = ["tail_length", "dorsal_tint"].into_iter().any(|name| {
                    traits[name]
                        .as_array()
                        .is_some_and(|pair| pair.iter().any(|copy| copy.as_i64() != Some(0)))
                });
                has_original_trait.then_some((id, fish))
            })?;
            Some((room, id, fish))
        })
        .expect("a seeded nursery produces a new trait")
}

#[test]
fn a_new_trait_survives_reload_and_both_exchange_formats() {
    let (mut source, id, original) = changed_fry();
    source.set_nursery_owner("Marina").unwrap();
    source.set_marked(id, true);
    let reopened: BreedingRoom =
        serde_json::from_slice(&serde_json::to_vec(&source).unwrap()).unwrap();
    assert!(reopened.valid());
    let fish = reopened.fish(id).unwrap();
    assert_eq!(fish.genome, original.genome);
    assert_eq!(fish.look(), original.look());
    assert!(fish.marked);

    let fsh = reopened.export_fsh(id).unwrap().encode().unwrap();
    assert!(fsh.starts_with(b"GGFSH 3\n"));
    let FishFile::Fsh(file) = FishFile::decode(&fsh).unwrap() else {
        panic!("expected a fish")
    };
    let mut other = BreedingRoom::default();
    let imported = other.import_fsh(&file).unwrap();
    assert_eq!(other.fish(imported).unwrap().genome, original.genome);
    assert_eq!(other.fish(imported).unwrap().look(), original.look());

    let roe = reopened.export_roe(0, true).unwrap().encode().unwrap();
    assert!(roe.starts_with(b"GGROE 3\n"));
    let ids = other
        .import_roe(RoeExchange::decode(&roe).unwrap())
        .unwrap();
    assert_eq!(ids.len(), 1);
    assert_eq!(other.fish(ids.start).unwrap().genome, original.genome);
    assert_eq!(other.fish(ids.start).unwrap().look(), original.look());
    assert!(other.valid());

    for mut bytes in [fsh, roe] {
        bytes[6] = b'2';
        assert!(FishFile::decode(&bytes).is_ok());
        bytes[6] = b'1';
        assert!(matches!(FishFile::decode(&bytes), Err(RoeError::Version)));
    }
}

#[test]
fn a_new_allele_can_be_selected_and_inherited_by_the_next_brood() {
    let (mut room, id, parent) = changed_fry();
    room.select(id).unwrap();
    let [dam, sire] = room.family().pair.map(|id| room.fish(id).unwrap().genome);
    let mut rng = StdRng::seed_from_u64(202);
    let next = room.cross_with_count(120, &mut rng).unwrap();
    let inherited = room.broods[next]
        .ids()
        .filter(|&id| {
            let child = room.fish(id).unwrap();
            assert!(child.genome.possible_child(dam, sire, child.sex));
            let family_side = usize::from(parent.sex == guppy_garden::Sex::Sire);
            let allele = variation(parent.genome);
            let child_alleles = variation(child.genome);
            ["tail_length", "dorsal_tint"]
                .into_iter()
                .any(|trait_name| {
                    let copy = &child_alleles[trait_name][family_side];
                    copy.as_i64().is_some_and(|value| value != 0)
                        && (copy == &allele[trait_name][0] || copy == &allele[trait_name][1])
                })
        })
        .count();
    assert!(
        (30..=90).contains(&inherited),
        "{inherited} of 120 inherited the allele"
    );
    assert!(room.valid());
}

#[test]
fn one_birth_can_add_only_one_step_to_one_parental_copy() {
    let room = BreedingRoom::default();
    let [dam, sire] = room.family().pair.map(|id| room.fish(id).unwrap().genome);
    let sex = guppy_garden::Sex::Sire;
    let base = Genome::offspring(dam, sire, sex, &mut StdRng::seed_from_u64(42));
    let with_alleles = |tail, tint| {
        let mut genome = serde_json::to_value(base).unwrap();
        genome["selection"]["fin_variation"] = serde_json::json!({
            "tail_length": tail, "dorsal_tint": tint,
        });
        serde_json::from_value::<Genome>(genome).unwrap()
    };
    assert!(with_alleles([0, 8], [0, 0]).possible_child(dam, sire, sex));
    assert!(!with_alleles([0, 16], [0, 0]).possible_child(dam, sire, sex));
    assert!(!with_alleles([0, 8], [-12, 0]).possible_child(dam, sire, sex));
    for genome in [with_alleles([0, 25], [0, 0]), with_alleles([0, 0], [1, 0])] {
        assert_eq!(
            FshExchange::new("Invalid", genome, None).unwrap_err(),
            RoeError::InvalidFile
        );
    }
}
