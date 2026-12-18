use guppy_garden::breeding_room::{Birth, BreedingRoom, RoeError, RoeExchange};
use rand::{SeedableRng, rngs::StdRng};

#[test]
fn old_nursery_can_set_and_persist_its_owner() {
    let mut previous = serde_json::to_value(BreedingRoom::default()).unwrap();
    previous.as_object_mut().unwrap().remove("nursery_owner");
    previous.as_object_mut().unwrap().remove("roe_imports");
    let mut room: BreedingRoom = serde_json::from_value(previous).unwrap();
    assert!(room.valid());
    assert_eq!(room.nursery_owner(), None);

    room.set_nursery_owner("  Марина  ").unwrap();
    assert!(room.set_nursery_owner("first\nsecond").is_err());
    let reopened: BreedingRoom =
        serde_json::from_slice(&serde_json::to_vec(&room).unwrap()).unwrap();
    assert_eq!(reopened.nursery_owner(), Some("Марина"));
    assert!(reopened.valid());
}

#[test]
fn round_trip_transfers_the_marked_genomes_and_the_source_owner() {
    let mut rng = StdRng::seed_from_u64(42);
    let mut source = BreedingRoom::default();
    let brood = source.cross_with_count(4, &mut rng).unwrap();
    let first = source.broods[brood].first;
    assert_eq!(
        source.export_roe(brood, false).unwrap_err(),
        RoeError::OwnerRequired
    );
    source.set_nursery_owner("Марина").unwrap();
    assert_eq!(source.export_roe(brood, true).unwrap_err(), RoeError::Empty);
    source.set_marked(first + 1, true);
    source.set_marked(first + 3, true);
    let expected = [first + 1, first + 3].map(|id| source.fish(id).unwrap().genome);
    let packet = source.export_roe(brood, true).unwrap();
    let mut bytes = packet.encode().unwrap();
    assert!(bytes.starts_with(b"GGROE 3\n"));
    let packet = RoeExchange::decode(&bytes).unwrap();
    bytes[6] = b'1';
    assert_eq!(RoeExchange::decode(&bytes).unwrap().count(), 2);
    assert_eq!(packet.owner(), "Марина");
    assert_eq!(packet.count(), 2);

    let mut recipient = BreedingRoom::default();
    recipient.set_nursery_owner("Лев").unwrap();
    let existing_pair = recipient.family().pair;
    let next_id = recipient.stock.len() as u32 + 1;
    let imported = recipient.import_roe(packet).unwrap();
    assert_eq!(imported, next_id..next_id + 2);
    assert_eq!(recipient.family().pair, existing_pair);
    assert_eq!(recipient.nursery_owner(), Some("Лев"));
    for (id, genome) in imported.zip(expected) {
        let fish = recipient.fish(id).unwrap();
        assert_eq!(fish.genome, genome);
        assert_eq!(fish.sex, genome.sex());
        assert!(fish.kept);
        assert_eq!(fish.birth, Birth::Exchange(0));
        assert_eq!(recipient.roe_source(id).unwrap().owner(), "Марина");
        assert!(recipient.birth(id).is_none());
    }
    assert!(recipient.valid());

    let mut reopened: BreedingRoom =
        serde_json::from_slice(&serde_json::to_vec(&recipient).unwrap()).unwrap();
    assert!(reopened.valid());
    assert_eq!(reopened.roe_source(next_id).unwrap().owner(), "Марина");
    reopened.select(next_id).unwrap();
    reopened.cross_with_count(4, &mut rng).unwrap();
    assert!(reopened.valid());
}

#[test]
fn roe_exports_a_saved_family_name_with_a_tab_as_a_single_line() {
    let mut room = BreedingRoom::default();
    room.set_nursery_owner("Marina").unwrap();
    room.branch("  Line\tA  ").unwrap();
    let mut rng = StdRng::seed_from_u64(42);
    let index = room.cross_with_count(3, &mut rng).unwrap();

    let packet = room.export_roe(index, false).unwrap();
    assert_eq!(packet.family(), "Line A");
    assert_eq!(room.family().name, "Line\tA");
}

#[test]
fn file_decoder_distinguishes_legacy_wrong_version_and_invalid_content() {
    assert_eq!(
        RoeExchange::decode(&[0; 1548]).unwrap_err(),
        RoeError::LegacyElFish
    );
    let unsupported = format!("GGROE {}\n{{}}", u8::MAX);
    assert_eq!(
        RoeExchange::decode(unsupported.as_bytes()).unwrap_err(),
        RoeError::Version
    );
    assert_eq!(
        RoeExchange::decode(b"GGROE 1\n{").unwrap_err(),
        RoeError::InvalidFile
    );
    assert_eq!(
        RoeExchange::decode(b"GGROE 1\n{\"owner\":\"A\",\"family\":\"B\",\"fry\":[]}").unwrap_err(),
        RoeError::Empty
    );
    assert_eq!(
        RoeExchange::decode(&vec![0; RoeExchange::MAX_BYTES + 1]).unwrap_err(),
        RoeError::TooLarge
    );
}

#[test]
fn fin_rays_survive_a_full_litter_with_all_spots_and_both_parental_copies() {
    use guppy_garden::{
        Sex,
        breeding_room::{FishFile, MAX_LITTER},
        lineage::{ColorRegion, DecorativeSpot, GenotypeSpec, Strain},
    };

    let mut room = BreedingRoom::default();
    room.set_nursery_owner("Rays").unwrap();
    for (sex, sign) in [(Sex::Dam, -1), (Sex::Sire, 1)] {
        let mut spec = GenotypeSpec::from_strain(Strain::Wild, sex);
        for i in 0..6 {
            assert!(spec.set_spot(i, Some(DecorativeSpot {
                region: ColorRegion::Pectoral,
                center: [100; 2],
                radii: [60; 2],
                rgb: [255; 3],
            })));
        }
        for fin in 0..5 {
            spec.set_fin_contour(fin, Some([[0, 0], [-500, 300], [-650, 0], [-500, -300]]));
            for ray in 0..9 {
                let offset = [[-120, 110], [sign * (100 + ray as i32), -230]];
                spec.set_fin_ray(fin, ray, Some(offset));
            }
        }
        let id = room.create_founder("Photo", spec.build().unwrap()).unwrap();
        room.select(id).unwrap();
    }

    let brood = room.cross_with_count(MAX_LITTER, &mut StdRng::seed_from_u64(42)).unwrap();
    let mut bytes = room.export_roe(brood, false).unwrap().encode().unwrap();
    assert!(bytes.len() > 512 * 1024);
    assert!(bytes.starts_with(b"GGROE 12\n"));
    let FishFile::Roe(fry) = FishFile::decode(&bytes).unwrap() else { panic!() };
    let mut recipient = BreedingRoom::default();
    let received = recipient.import_roe(fry).unwrap();
    assert_eq!(received.len(), usize::from(MAX_LITTER));
    for (a, b) in room.broods[brood].ids().zip(received) {
        assert_eq!(room.fish(a).unwrap().genome, recipient.fish(b).unwrap().genome);
    }
    for header in [b"GGROE 11\n", b"GGFSH 13\n"] {
        bytes[..header.len()].copy_from_slice(header);
        assert!(matches!(FishFile::decode(&bytes), Err(RoeError::TooLarge)));
    }
}

#[test]
fn extended_shape_spots_survive_a_full_roe_exchange() {
    use guppy_garden::{Sex, lineage::{ColorRegion, DecorativeSpot, Genome, Strain}};
    let mut room = BreedingRoom::default();
    room.set_nursery_owner("Spots").unwrap();
    for sex in [Sex::Dam, Sex::Sire] {
        let mut spec = Genome::founder(Strain::Wild, sex).genotype();
        for i in 0..6 {
            let spot = DecorativeSpot {
                region: ColorRegion::Pectoral,
                center: [100, 100],
                radii: [60, 60],
                rgb: if sex == Sex::Dam { [255; 3] } else { [155; 3] },
            };
            assert!(spec.set_spot(i, Some(spot)));
        }
        let id = room.create_founder("Photo", spec.build().unwrap()).unwrap();
        room.select(id).unwrap();
    }
    let index = room.cross_with_count(120, &mut StdRng::seed_from_u64(23)).unwrap();
    let mut bytes = room.export_roe(index, false).unwrap().encode().unwrap();
    assert!(bytes.starts_with(b"GGROE 7\n"));
    let mut recipient = BreedingRoom::default();
    let imported = recipient.import_roe(RoeExchange::decode(&bytes).unwrap()).unwrap();
    assert_eq!(imported.len(), 120);
    for id in imported {
        let fish = recipient.fish(id).unwrap();
        assert!(fish.look().spots.iter().all(|spot| spot.unwrap().rgb == [205; 3]));
    }
    bytes[6] = b'6';
    assert_eq!(RoeExchange::decode(&bytes).unwrap_err(), RoeError::Version);
}

#[test]
fn extended_shape_roe_carries_both_parental_copies() {
    use guppy_garden::{Sex, lineage::{Genome, Strain, VisualMeasure}};
    let mut room = BreedingRoom::default();
    room.set_nursery_owner("Studio").unwrap();
    for (sex, width) in [(Sex::Dam, 60), (Sex::Sire, 140)] {
        let mut spec = Genome::founder(Strain::Wild, sex).genotype();
        spec.set_visual_measure(VisualMeasure::HeadWidth, width).unwrap();
        let id = room.create_founder("Photo", spec.build().unwrap()).unwrap();
        room.select(id).unwrap();
    }
    let index = room.cross_with_count(3, &mut StdRng::seed_from_u64(42)).unwrap();
    let mut bytes = room.export_roe(index, false).unwrap().encode().unwrap();
    assert!(bytes.starts_with(b"GGROE 7\n"));
    let mut recipient = BreedingRoom::default();
    for id in recipient.import_roe(RoeExchange::decode(&bytes).unwrap()).unwrap() {
        let genome = recipient.fish(id).unwrap().genome;
        assert_eq!(genome.genotype().visual_measure(VisualMeasure::HeadWidth), [60, 140]);
        assert_eq!(genome.appearance(genome.sex()).head_width_pct, 100);
    }
    bytes[6] = b'6';
    assert_eq!(RoeExchange::decode(&bytes).unwrap_err(), RoeError::Version);
}
