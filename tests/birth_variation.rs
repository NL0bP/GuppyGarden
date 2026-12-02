use guppy_garden::breeding_room::{BirthVariation, BreedingRoom, FishFile, FishId, RoeExchange};
use guppy_garden::lineage::Genome;
use guppy_garden::{Garden, Sex};
use rand::{SeedableRng, rngs::StdRng};
use serde_json::{Value, json};

const LOCI: [&str; 4] = ["tail_length", "dorsal_tint", "tail_notch", "flank_spot"];
const KINDS: [BirthVariation; 4] = [
    BirthVariation::TailLength,
    BirthVariation::DorsalTint,
    BirthVariation::TailNotch,
    BirthVariation::FlankSpot,
];

fn brood(seed: u64, count: u8) -> BreedingRoom {
    let mut room = BreedingRoom::default();
    room.cross_with_count(count, &mut StdRng::seed_from_u64(seed))
        .unwrap();
    room
}

fn variation(genome: Genome) -> Value {
    serde_json::to_value(genome).unwrap()["selection"]["fin_variation"].clone()
}

fn changed_brood() -> (BreedingRoom, FishId) {
    (0..32)
        .find_map(|seed| {
            let room = brood(seed, 24);
            let id = room.broods[0]
                .ids()
                .find(|&id| !variation(room.fish(id).unwrap().genome).is_null())?;
            Some((room, id))
        })
        .expect("a seeded brood with a changed copy")
}

#[test]
fn a_new_brood_records_even_an_empty_history() {
    let room = brood(42, 6);
    assert!(room.valid());
    assert!(room.broods[0].records_birth_variations());
    let encoded = serde_json::to_value(room).unwrap();
    assert_eq!(encoded["broods"][0]["birth_variations"], json!([]));
}

#[test]
fn records_report_the_actual_copy_changed_in_seeded_births() {
    let mut seen = [false; 4];
    for seed in 0..40 {
        let room = brood(seed, 24);
        assert!(room.valid());
        let encoded = serde_json::to_value(&room).unwrap();
        let mut expected = Vec::new();
        for (offset, id) in room.broods[0].ids().enumerate() {
            let variants = variation(room.fish(id).unwrap().genome);
            let mut kind = None;
            for (index, locus) in LOCI.into_iter().enumerate() {
                for (slot, side) in ["maternal", "paternal"].into_iter().enumerate() {
                    // This cross uses founders with all four loci neutral.
                    let after = variants[locus][slot].as_i64().unwrap_or(0);
                    if after != 0 {
                        seen[index] = true;
                        assert!(kind.replace(KINDS[index]).is_none());
                        expected.push(json!({
                            "offset": offset, "locus": locus, "side": side,
                            "before": 0, "after": after,
                        }));
                    }
                }
            }
            assert_eq!(room.birth_variation(id), kind);
        }
        assert_eq!(encoded["broods"][0]["birth_variations"], json!(expected));
        if seed == 0 {
            // These are the copies produced by the same seed before histories were added.
            assert_eq!(
                expected,
                [
                    json!({"offset": 5, "locus": "tail_length", "side": "paternal", "before": 0, "after": 8}),
                    json!({"offset": 7, "locus": "flank_spot", "side": "paternal", "before": 0, "after": 4}),
                ]
            );
        }
    }
    assert_eq!(seen, [true; 4]);
}

#[test]
fn reading_litters_preserves_recorded_and_missing_histories() {
    let (room, id) = changed_brood();
    let mut encoded = serde_json::to_value(&room).unwrap();
    let reopened: BreedingRoom = serde_json::from_value(encoded.clone()).unwrap();
    assert!(reopened.valid());
    assert!(reopened.broods[0].records_birth_variations());
    assert_eq!(reopened.birth_variation(id), room.birth_variation(id));
    assert_eq!(serde_json::to_value(reopened).unwrap(), encoded);

    encoded["broods"][0]
        .as_object_mut()
        .unwrap()
        .remove("birth_variations");
    let reopened: BreedingRoom = serde_json::from_value(encoded).unwrap();
    assert!(reopened.valid());
    assert!(!reopened.broods[0].records_birth_variations());
    assert_eq!(reopened.birth_variation(id), None);
    assert!(
        serde_json::to_value(reopened).unwrap()["broods"][0]
            .get("birth_variations")
            .is_none()
    );
}

#[test]
fn an_inherited_copy_does_not_create_a_new_record() {
    let (mut room, id) = changed_brood();
    let parent = room.fish(id).unwrap();
    let parent_copies = variation(parent.genome);
    room.select(id).unwrap();
    let next = room
        .cross_with_count(120, &mut StdRng::seed_from_u64(202))
        .unwrap();
    assert!(room.broods[next].records_birth_variations());
    let side = usize::from(parent.sex == Sex::Sire);
    let inherited = room.broods[next].ids().any(|id| {
        let copies = variation(room.fish(id).unwrap().genome);
        LOCI.into_iter().any(|locus| {
            let child = copies[locus][side].as_i64().unwrap_or(0);
            child != 0 && (parent_copies[locus][0] == child || parent_copies[locus][1] == child)
        }) && room.birth_variation(id).is_none()
    });
    assert!(inherited);
    assert!(room.valid());
}

#[test]
fn a_change_is_recorded_even_if_the_parent_could_pass_down_the_result() {
    let mut room = brood(0, 24);
    let parent = room.broods[0].first + 5;
    let sex = room.fish(parent).unwrap().sex;
    let side = if sex == Sex::Dam {
        "maternal"
    } else {
        "paternal"
    };
    room.select(parent).unwrap();
    let mut rng = StdRng::seed_from_u64(202);
    let found = (0..40).any(|_| {
        let next = room.cross_with_count(120, &mut rng).unwrap();
        let encoded = serde_json::to_value(&room.broods[next]).unwrap();
        let events = encoded["birth_variations"].as_array().unwrap();
        events.iter().any(|change| {
            if change["locus"] == "tail_length"
                && change["side"] == side
                && matches!(
                    (change["before"].as_i64(), change["after"].as_i64()),
                    (Some(0), Some(8)) | (Some(8), Some(0))
                )
            {
                let id = room.broods[next].first + change["offset"].as_u64().unwrap() as FishId;
                assert_eq!(room.birth_variation(id), Some(BirthVariation::TailLength));
                true
            } else {
                false
            }
        })
    });
    assert!(found, "a seeded mutation between the parent's two copies");
    assert!(room.valid());
}

#[cfg(all(
    feature = "variation-preview",
    debug_assertions,
    not(target_arch = "wasm32")
))]
#[test]
fn the_debug_preview_records_the_same_event_types_at_its_higher_rate() {
    let mut room = BreedingRoom::default();
    let index = room
        .cross_for_variation_preview(Some(120), &mut StdRng::seed_from_u64(0))
        .unwrap();
    let litter = &room.broods[index];
    assert!(litter.records_birth_variations());
    let mut recorded = 0;
    for id in litter.ids() {
        let marked = room.birth_variation(id).is_some();
        assert_eq!(marked, !variation(room.fish(id).unwrap().genome).is_null());
        recorded += usize::from(marked);
    }
    assert!((40..=80).contains(&recorded), "recorded {recorded} of 120");
    assert!(room.valid());
}

#[test]
fn imported_fry_have_no_birth_history() {
    let (mut room, id) = changed_brood();
    room.set_nursery_owner("Marina").unwrap();
    room.set_marked(id, true);
    let fsh = room.export_fsh(id).unwrap().encode().unwrap();
    let roe = room.export_roe(0, true).unwrap().encode().unwrap();
    assert!(fsh.starts_with(b"GGFSH 3\n"));
    assert!(roe.starts_with(b"GGROE 3\n"));
    let FishFile::Fsh(file) = FishFile::decode(&fsh).unwrap() else {
        panic!("expected a fish file");
    };
    let mut receiving = BreedingRoom::default();
    let fsh_id = receiving.import_fsh(&file).unwrap();
    let roe_id = receiving
        .import_roe(RoeExchange::decode(&roe).unwrap())
        .unwrap()
        .start;
    for imported in [fsh_id, roe_id] {
        assert_eq!(
            receiving.fish(imported).unwrap().genome,
            room.fish(id).unwrap().genome
        );
        assert!(receiving.birth(imported).is_none());
        assert_eq!(receiving.birth_variation(imported), None);
    }
    let mut rng = StdRng::seed_from_u64(523);
    let mut archive = Garden::blond(&mut rng);
    archive.spawn_brood(&mut rng);
    receiving.import_blond(&archive).unwrap();
    assert!(receiving.valid());
    assert!(!receiving.broods[0].records_birth_variations());
    assert!(
        receiving.broods[0]
            .ids()
            .all(|id| receiving.birth_variation(id).is_none())
    );
    let encoded = serde_json::to_value(receiving).unwrap();
    assert!(encoded["broods"][0].get("birth_variations").is_none());
}

#[test]
fn rejects_claims_for_an_unrelated_fish_or_an_impossible_copy_change() {
    let room = brood(0, 24);
    let original = serde_json::to_value(room).unwrap();
    let change = original["broods"][0]["birth_variations"][0].clone();
    for (field, invalid) in [
        ("offset", json!(24)),
        ("locus", json!("missing_locus")),
        ("locus", json!("dorsal_tint")),
        ("side", json!("neither_parent")),
        ("side", json!("maternal")),
        ("before", change["after"].clone()),
        // A step from 16 to 8 is legal but this sire's copies are both zero.
        ("before", json!(16)),
        ("after", json!(0)),
    ] {
        let mut encoded = original.clone();
        encoded["broods"][0]["birth_variations"][0][field] = invalid;
        assert!(
            !serde_json::from_value::<BreedingRoom>(encoded).is_ok_and(|room| room.valid()),
            "accepted a bad {field}"
        );
    }

    let mut duplicate = original;
    duplicate["broods"][0]["birth_variations"]
        .as_array_mut()
        .unwrap()
        .push(change);
    assert!(
        !serde_json::from_value::<BreedingRoom>(duplicate)
            .unwrap()
            .valid()
    );
}

#[test]
fn appearance_before_birth_variation_uses_only_the_recorded_copy() {
    let room = brood(0, 24);
    let first = room.broods[0].first;
    let tail = first + 5;
    let spot = first + 7;
    let saved = serde_json::to_value(&room).unwrap();

    // Seed 0 changes the paternal tail-length copy from 0 to 8, and the
    // paternal flank-spot copy from 0 to 4, in two otherwise unchanged fry.
    let mut before_tail = room.fish(tail).unwrap().look();
    assert_eq!(before_tail.tail_length_delta, 8);
    before_tail.tail_length -= 8;
    before_tail.tail_length_delta = 0;
    assert_eq!(
        room.appearance_before_birth_variation(tail),
        Some(before_tail)
    );

    let mut before_spot = room.fish(spot).unwrap().look();
    assert!(before_spot.flank_spot.take().is_some());
    assert_eq!(
        room.appearance_before_birth_variation(spot),
        Some(before_spot)
    );
    assert!(room.appearance_before_birth_variation(first).is_none());
    assert!(room.appearance_before_birth_variation(0).is_none());
    assert_eq!(serde_json::to_value(&room).unwrap(), saved);

    let mut inconsistent = saved.clone();
    // The change from 16 to 8 is legal but 16 could not come from this sire.
    inconsistent["broods"][0]["birth_variations"][0]["before"] = json!(16);
    let inconsistent: BreedingRoom = serde_json::from_value(inconsistent).unwrap();
    assert!(inconsistent.appearance_before_birth_variation(tail).is_none());

    let mut duplicate = saved.clone();
    let record = duplicate["broods"][0]["birth_variations"][0].clone();
    duplicate["broods"][0]["birth_variations"]
        .as_array_mut()
        .unwrap()
        .push(record);
    let duplicate: BreedingRoom = serde_json::from_value(duplicate).unwrap();
    assert!(duplicate.appearance_before_birth_variation(tail).is_none());

    let mut old = saved;
    old["broods"][0]
        .as_object_mut()
        .unwrap()
        .remove("birth_variations");
    let old: BreedingRoom = serde_json::from_value(old).unwrap();
    assert!(old.appearance_before_birth_variation(tail).is_none());

    // Both parents carry a +8 tail copy. The first six broods advance
    // the seeded RNG to the seventh, where a fry loses one of those copies.
    let mut room = room;
    let index = room
        .cross_with_count(24, &mut StdRng::seed_from_u64(11))
        .unwrap();
    let other = room.broods[index].first + 19;
    assert_eq!(room.fish(other).unwrap().look().tail_length_delta, 8);
    room.select(tail).unwrap();
    room.select(other).unwrap();

    let mut rng = StdRng::seed_from_u64(202);
    for _ in 0..6 {
        room.cross_with_count(120, &mut rng).unwrap();
    }
    let index = room.cross_with_count(120, &mut rng).unwrap();
    let id = room.broods[index].first + 37;
    let fish = room.fish(id).unwrap();
    assert_eq!(variation(fish.genome)["tail_length"], json!([8, 0]));
    let mut before_tail = fish.look();
    assert_eq!(before_tail.tail_length_delta, 8);
    before_tail.tail_length += 8;
    before_tail.tail_length_delta = 16;
    assert_eq!(
        room.appearance_before_birth_variation(id),
        Some(before_tail)
    );
    assert_eq!(room.fish(id).unwrap().genome, fish.genome);
}
