use guppy_garden::{
    Sex,
    breeding_room::{BreedingRoom, FishFile, FishId, Origin, RoeError},
    lineage::{Genome, GenotypeSpec, PEARL, Strain},
};
use rand::{SeedableRng, rngs::StdRng};
use serde_json::{Value, json};

fn packet(header: &[u8], payload: &Value) -> Vec<u8> {
    let mut bytes = header.to_vec();
    serde_json::to_writer(&mut bytes, payload).unwrap();
    bytes
}

#[test]
fn versioned_files_require_the_estimate_capable_headers() {
    let documented =
        serde_json::to_value(Genome::founder(Strain::BackgroundGrey, Sex::Dam)).unwrap();
    let mut estimated = documented.clone();
    estimated["background_estimates"] = json!([
        [true, false],
        [false, false],
        [false, false],
        [false, false]
    ]);
    let fsh = json!({"name": "Pearl", "genome": estimated});
    let roe = json!({"owner": "Marina", "family": "Pearl", "fry": [documented, estimated]});

    let FishFile::Fsh(fish) = FishFile::decode(&packet(b"GGFSH 5\n", &fsh))
        .expect("a version 5 fish can carry an estimated background")
    else {
        panic!("expected a Guppy Garden fish file");
    };
    assert_eq!(serde_json::to_value(fish.genome()).unwrap(), estimated);
    let FishFile::Roe(fry) = FishFile::decode(&packet(b"GGROE 4\n", &roe)).unwrap() else {
        panic!("expected a Guppy Garden roe file");
    };
    assert_eq!(fry.count(), 2);

    assert!(matches!(
        FishFile::decode(&packet(b"GGFSH 4\n", &fsh)),
        Err(RoeError::Version)
    ));
    assert!(matches!(
        FishFile::decode(&packet(b"GGROE 3\n", &roe)),
        Err(RoeError::Version)
    ));
}

#[test]
fn legacy_exchange_keeps_documented_and_unknown_copies_without_an_estimate() {
    let mut legacy_genome =
        serde_json::to_value(Genome::founder(Strain::BackgroundGrey, Sex::Sire)).unwrap();
    legacy_genome["background"] =
        json!([[null, false], [true, false], [false, false], [null, null]]);
    assert!(legacy_genome.get("background_estimates").is_none());
    let fsh = json!({"name": "Older fish", "genome": legacy_genome});
    let roe = json!({"owner": "Marina", "family": "Older line", "fry": [legacy_genome]});

    let FishFile::Fsh(fish) = FishFile::decode(&packet(b"GGFSH 1\n", &fsh)).unwrap() else {
        panic!("expected a Guppy Garden fish file");
    };
    let FishFile::Roe(fry) = FishFile::decode(&packet(b"GGROE 1\n", &roe)).unwrap() else {
        panic!("expected a Guppy Garden roe file");
    };
    assert!(fish.encode().unwrap().starts_with(b"GGFSH 3\n"));
    assert!(fry.encode().unwrap().starts_with(b"GGROE 3\n"));

    let mut recipient = BreedingRoom::default();
    let fish_id = recipient.import_fsh(&fish).unwrap();
    let fry_id = recipient.import_roe(fry).unwrap().start;
    for id in [fish_id, fry_id] {
        assert_eq!(
            serde_json::to_value(recipient.fish(id).unwrap().genome).unwrap(),
            legacy_genome
        );
    }
    assert!(recipient.valid());
}

#[test]
fn exchanged_fish_keep_the_ordered_background_estimates_when_bred_again() {
    let mut rng = StdRng::seed_from_u64(185);
    let mut source = BreedingRoom::default();
    let dam = source
        .create_founder("Lemon pearl", Genome::founder(Strain::PearlLemon, Sex::Dam))
        .unwrap();
    let mut sire = GenotypeSpec::from_strain(Strain::BackgroundGrey, Sex::Sire);
    sire.use_strain_appearance(Strain::PearlLemon);
    let sire = source
        .create_founder("Grey pearl", sire.build().unwrap())
        .unwrap();
    for parent in [dam, sire] {
        source.select(parent).unwrap();
    }
    source.set_nursery_owner("Marina").unwrap();

    let brood = source.cross_with_count(6, &mut rng).unwrap();
    let fry = source.broods[brood].ids();
    let marked = [fry.start, fry.end - 1];
    for id in marked {
        source.set_marked(id, true);
        let fish = source.fish(id).unwrap();
        assert_eq!(fish.genome.background_formula(), "Mm Gg Ee XX");
        assert_eq!(
            serde_json::to_value(fish.genome).unwrap()["background_estimates"],
            json!([[true, false], [true, false], [true, false], [true, false]])
        );
        assert_ne!(fish.look().ornaments & PEARL, 0);
    }

    let fsh = source.export_fsh(marked[0]).unwrap().encode().unwrap();
    let roe = source.export_roe(brood, true).unwrap().encode().unwrap();
    assert!(fsh.starts_with(b"GGFSH 5\n"));
    assert!(roe.starts_with(b"GGROE 4\n"));

    let FishFile::Fsh(fish) = FishFile::decode(&fsh).unwrap() else {
        panic!("expected a Guppy Garden fish file");
    };
    let FishFile::Roe(fry) = FishFile::decode(&roe).unwrap() else {
        panic!("expected a Guppy Garden roe file");
    };
    assert_eq!(fish.encode().unwrap(), fsh);
    assert_eq!(fry.encode().unwrap(), roe);

    let mut recipient = BreedingRoom::default();
    let received_fish = recipient.import_fsh(&fish).unwrap();
    let received_fry = recipient.import_roe(fry).unwrap();
    assert_eq!(received_fry.len(), marked.len());
    for (from, to) in [(marked[0], received_fish)]
        .into_iter()
        .chain(marked.into_iter().zip(received_fry.clone()))
    {
        let original = source.fish(from).unwrap();
        let imported = recipient.fish(to).unwrap();
        assert_eq!(imported.genome, original.genome);
        assert_eq!(imported.look(), original.look());
    }

    recipient.set_nursery_owner("Alex").unwrap();
    for parent in [received_fish, received_fry.end - 1] {
        assert_backcross_keeps_the_sampled_estimate(&mut recipient, parent, &mut rng);
    }
    assert!(recipient.valid());
}

fn assert_backcross_keeps_the_sampled_estimate(
    room: &mut BreedingRoom,
    parent: FishId,
    rng: &mut StdRng,
) {
    let (parent_copy, mate_sex) = match room.fish(parent).unwrap().sex {
        Sex::Dam => (0, Sex::Sire),
        Sex::Sire => (1, Sex::Dam),
    };
    let mate = room.introduce(Origin::Stock(Strain::BackgroundGrey), mate_sex);
    room.select(parent).unwrap();
    room.select(mate).unwrap();
    let brood = room.cross_with_count(32, rng).unwrap();
    let mut reexport = None;
    let mut has_sampled_documented_copy = false;
    for id in room.broods[brood].ids() {
        let genome = room.fish(id).unwrap().genome;
        let alleles = genome.genotype().background;
        let data = serde_json::to_value(genome).unwrap();
        let estimates: [[bool; 2]; 4] = data
            .get("background_estimates")
            .map(|value| serde_json::from_value(value.clone()).unwrap())
            .unwrap_or_default();
        for (locus, (copies, sources)) in alleles.into_iter().zip(estimates).enumerate() {
            let estimated = sources[parent_copy];
            assert_eq!(copies[parent_copy], Some(locus < 3 && estimated));
            assert_eq!(copies[1 - parent_copy], Some(false));
            assert!(!sources[1 - parent_copy]);
            if estimated {
                reexport = Some(id);
            } else {
                has_sampled_documented_copy = true;
            }
        }
    }
    assert!(has_sampled_documented_copy);
    let id = reexport.expect("the seeded brood samples at least one estimated copy");
    assert!(
        room.export_fsh(id)
            .unwrap()
            .encode()
            .unwrap()
            .starts_with(b"GGFSH 5\n")
    );
    room.set_marked(id, true);
    assert!(
        room.export_roe(brood, true)
            .unwrap()
            .encode()
            .unwrap()
            .starts_with(b"GGROE 4\n")
    );
}
