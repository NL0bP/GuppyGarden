use guppy_garden::Sex;
use guppy_garden::breeding_room::{
    BirthVariationPairForecast, BirthVariationPairObservation, BirthVariationRecipient,
    BirthVariationTransmission, BreedingRoom, FishId, Origin, Parentage,
};
use guppy_garden::lineage::Strain;
use rand::{SeedableRng, rngs::StdRng};
use serde_json::{Value, json};

fn cross(room: &mut BreedingRoom, count: u8, seed: u64) -> usize {
    room.cross_with_count(count, &mut StdRng::seed_from_u64(seed))
        .unwrap()
}

fn changed_parent(sex: Sex) -> (BreedingRoom, FishId) {
    let mut room = BreedingRoom::default();
    cross(&mut room, 24, 0);
    select_changed_parent(room, sex)
}

fn select_changed_parent(room: BreedingRoom, sex: Sex) -> (BreedingRoom, FishId) {
    let parent = room.broods[0]
        .ids()
        .find(|&id| room.fish(id).unwrap().sex == sex && room.birth_variation(id).is_none())
        .unwrap();
    let mut saved = serde_json::to_value(&room).unwrap();
    set_tail(&mut saved, parent, [0, 8]);
    saved["broods"][0]["birth_variations"]
        .as_array_mut()
        .unwrap()
        .push(tail_change(parent - room.broods[0].first, "paternal", 0, 8));
    let mut room: BreedingRoom = serde_json::from_value(saved).unwrap();
    room.select(parent).unwrap();
    assert!(room.valid());
    (room, parent)
}

fn set_tail(saved: &mut Value, id: FishId, values: [i8; 2]) {
    let selection = &mut saved["stock"][(id - 1) as usize]["genome"]["selection"];
    if selection["fin_variation"].is_null() {
        selection["fin_variation"] = json!({"tail_length": [0, 0], "dorsal_tint": [0, 0]});
    }
    selection["fin_variation"]["tail_length"] = json!(values);
}

fn tail_change(offset: FishId, side: &str, before: i8, after: i8) -> Value {
    json!({
        "offset": offset, "locus": "tail_length", "side": side,
        "before": before, "after": after,
    })
}

#[test]
fn forecast_counts_both_copies_including_neutral_values() {
    let (mut room, parent) = changed_parent(Sex::Dam);
    assert_eq!(
        room.birth_variation_transmission(parent),
        Some(BirthVariationTransmission {
            chance_percent: 50,
            checked_offspring: 0,
            inherited_offspring: 0,
        })
    );
    assert!(room.birth_variation_recipients(parent).is_empty());

    let litter = cross(&mut room, 1, 42);
    let fry = room.broods[litter].first;
    let mut saved = serde_json::to_value(&room).unwrap();
    set_tail(&mut saved, fry, [0, 0]);
    saved["broods"][litter]["birth_variations"] = json!([tail_change(0, "maternal", 8, 0)]);
    let room: BreedingRoom = serde_json::from_value(saved).unwrap();
    assert!(room.valid());
    assert_eq!(
        room.birth_variation_transmission(fry),
        Some(BirthVariationTransmission {
            chance_percent: 100,
            checked_offspring: 0,
            inherited_offspring: 0,
        })
    );
    assert_eq!(
        room.birth_variation_pair_forecast(fry)
            .unwrap()
            .copy_percent,
        [0, 50, 50]
    );
    assert_eq!(
        room.birth_variation_pair_observation(fry),
        Some(BirthVariationPairObservation {
            brood_index: litter,
            copy_counts: [0, 1, 0],
            current_two_copy_ids: vec![fry],
        })
    );
}

#[test]
fn pair_forecast_follows_the_active_family_even_for_a_fish_outside_the_pair() {
    let (room, dam) = changed_parent(Sex::Dam);
    let (mut room, sire) = select_changed_parent(room, Sex::Sire);
    let [founder_dam, founder_sire] = room.family().starting_pair;
    assert_eq!(
        room.birth_variation_pair_forecast(dam),
        Some(BirthVariationPairForecast {
            dam,
            sire,
            copy_percent: [25, 50, 25],
        })
    );

    room.branch_from_pair("Variant comparison", [founder_dam, sire])
        .unwrap();
    assert_eq!(
        room.birth_variation_pair_forecast(dam),
        Some(BirthVariationPairForecast {
            dam: founder_dam,
            sire,
            copy_percent: [50, 50, 0],
        })
    );
    room.select(founder_sire).unwrap();
    assert_eq!(
        room.birth_variation_pair_forecast(dam),
        Some(BirthVariationPairForecast {
            dam: founder_dam,
            sire: founder_sire,
            copy_percent: [100, 0, 0],
        })
    );
}

#[test]
fn pair_forecast_uses_the_known_stored_sire_and_requires_known_paternity() {
    let (room, dam) = changed_parent(Sex::Dam);
    let (mut room, stored_sire) = select_changed_parent(room, Sex::Sire);
    let listed_sire = room.family().starting_pair[1];
    let brood = cross(&mut room, 1, 42);
    room.select(listed_sire).unwrap();
    room.set_stored().unwrap();
    assert_eq!(
        room.birth_variation_pair_forecast(dam),
        Some(BirthVariationPairForecast {
            dam,
            sire: stored_sire,
            copy_percent: [25, 50, 25],
        })
    );
    let observed = room.birth_variation_pair_observation(dam).unwrap();
    assert_eq!(observed.brood_index, brood);
    assert_eq!(observed.copy_counts.iter().sum::<u8>(), 1);
    let stored_brood = cross(&mut room, 1, 44);
    assert!(room.broods[stored_brood].stored);
    assert_eq!(
        room.birth_variation_pair_observation(dam)
            .unwrap()
            .brood_index,
        stored_brood
    );

    room.set_group(stored_sire).unwrap();
    assert_eq!(
        room.planned_father(),
        Some(Parentage::Candidates([listed_sire, stored_sire]))
    );
    assert_eq!(room.birth_variation_pair_forecast(dam), None);
    assert_eq!(room.birth_variation_pair_observation(dam), None);
    cross(&mut room, 1, 43);
    room.set_stored().unwrap();
    assert_eq!(room.birth_variation_pair_forecast(dam), None);
    assert_eq!(room.birth_variation_pair_observation(dam), None);

    let imported_dam = room.introduce(Origin::Imported, Sex::Dam);
    room.select(imported_dam).unwrap();
    room.set_stored().unwrap();
    assert_eq!(room.planned_father(), Some(Parentage::Unrecorded));
    assert_eq!(room.birth_variation_pair_forecast(dam), None);
    assert_eq!(room.birth_variation_pair_observation(dam), None);
}

#[test]
fn pair_forecast_requires_both_planned_parents_to_exist() {
    let (mut room, source) = changed_parent(Sex::Dam);
    let active = room.active;
    let [dam, sire] = room.family().pair;
    room.families[active].pair = [0, sire];
    assert_eq!(room.birth_variation_pair_forecast(source), None);
    assert_eq!(room.birth_variation_pair_observation(source), None);
    room.families[active].pair = [dam, 0];
    assert_eq!(room.birth_variation_pair_forecast(source), None);
    assert_eq!(room.birth_variation_pair_observation(source), None);
}

#[test]
fn pair_observation_chooses_the_latest_recorded_brood_of_the_active_pair() {
    let (room, dam) = changed_parent(Sex::Dam);
    let (mut room, sire) = select_changed_parent(room, Sex::Sire);
    let home = room.active;
    cross(&mut room, 1, 41);
    let matching = cross(&mut room, 4, 42);
    let unrecorded = cross(&mut room, 1, 43);
    let other_sire = room.family().starting_pair[1];
    room.set_group(other_sire).unwrap();
    cross(&mut room, 1, 44);
    room.select(other_sire).unwrap();
    cross(&mut room, 1, 45);
    room.select(sire).unwrap();
    room.branch_from_pair("Variant comparison", [dam, sire])
        .unwrap();
    assert_eq!(room.birth_variation_pair_observation(dam), None);
    cross(&mut room, 1, 46);
    room.active = home;

    let mut saved = serde_json::to_value(&room).unwrap();
    let first = room.broods[matching].first;
    set_tail(&mut saved, first, [8, 8]);
    set_tail(&mut saved, first + 1, [0, 0]);
    set_tail(&mut saved, first + 2, [0, 8]);
    set_tail(&mut saved, first + 3, [8, 8]);
    saved["broods"][matching]["birth_variations"] = json!([
        tail_change(0, "maternal", 0, 8),
        tail_change(2, "maternal", 8, 0),
    ]);
    saved["broods"][unrecorded]
        .as_object_mut()
        .unwrap()
        .remove("birth_variations");
    let room: BreedingRoom = serde_json::from_value(saved).unwrap();
    assert!(room.valid());
    assert_eq!(
        room.birth_variation_pair_observation(dam),
        Some(BirthVariationPairObservation {
            brood_index: matching,
            copy_counts: [1, 1, 2],
            current_two_copy_ids: vec![first, first + 3],
        })
    );
}

#[test]
fn pair_observation_rejects_an_inconsistent_brood_instead_of_counting_part_of_it() {
    let (mut room, dam) = changed_parent(Sex::Dam);
    cross(&mut room, 1, 41);
    let latest = cross(&mut room, 2, 42);
    let mut saved = serde_json::to_value(&room).unwrap();
    let changed = room.broods[latest].first + 1;
    set_tail(&mut saved, changed, [0, 0]);
    for history in [
        json!([tail_change(1, "maternal", 0, 8)]),
        json!([
            tail_change(1, "maternal", 8, 0),
            tail_change(1, "maternal", 8, 0)
        ]),
        json!([tail_change(2, "maternal", 8, 0)]),
    ] {
        saved["broods"][latest]["birth_variations"] = history;
        let room: BreedingRoom = serde_json::from_value(saved.clone()).unwrap();
        assert_eq!(room.birth_variation_pair_observation(dam), None);
    }

    saved["broods"][latest]["birth_variations"] = json!([]);
    saved["stock"][(changed - 1) as usize]["birth"] = json!({"Litter": 0});
    let room: BreedingRoom = serde_json::from_value(saved).unwrap();
    assert_eq!(room.birth_variation_pair_observation(dam), None);
}

#[test]
fn observations_restore_the_offspring_copies_before_their_own_changes() {
    for (sex, side, gained, lost) in [
        (Sex::Dam, "maternal", [8, 0], [0, 8]),
        (Sex::Sire, "paternal", [0, 8], [8, 0]),
    ] {
        let (room, parent) = changed_parent(sex);
        let other_sex = if sex == Sex::Dam { Sex::Sire } else { Sex::Dam };
        let (mut room, _) = select_changed_parent(room, other_sex);
        let litter = cross(&mut room, 4, 42);
        let next_litter = cross(&mut room, 1, 43);
        let first = room.broods[litter].first;
        let next = room.broods[next_litter].first;
        let mut saved = serde_json::to_value(&room).unwrap();
        set_tail(&mut saved, first, gained);
        set_tail(&mut saved, first + 1, [0, 0]);
        set_tail(&mut saved, first + 2, lost);
        set_tail(&mut saved, first + 3, [8, 8]);
        set_tail(&mut saved, next, gained);
        saved["broods"][litter]["birth_variations"] = json!([
            tail_change(1, side, 8, 0),
            tail_change(0, side, 0, 8),
            tail_change(2, side, 8, 0),
        ]);
        saved["broods"][next_litter]["birth_variations"] = json!([]);
        let room: BreedingRoom = serde_json::from_value(saved).unwrap();
        assert!(room.valid());
        let transmission = room.birth_variation_transmission(parent).unwrap();
        assert_eq!(
            transmission,
            BirthVariationTransmission {
                chance_percent: 50,
                checked_offspring: 5,
                inherited_offspring: 4,
            }
        );
        let recipients = room.birth_variation_recipients(parent);
        assert_eq!(recipients.len(), transmission.inherited_offspring);
        assert_eq!(
            recipients,
            [
                BirthVariationRecipient {
                    id: first + 1,
                    brood_index: litter,
                    same_copy_retained: false,
                    current_value_copies: 0,
                },
                BirthVariationRecipient {
                    id: first + 2,
                    brood_index: litter,
                    same_copy_retained: false,
                    current_value_copies: 1,
                },
                BirthVariationRecipient {
                    id: first + 3,
                    brood_index: litter,
                    same_copy_retained: true,
                    current_value_copies: 2,
                },
                BirthVariationRecipient {
                    id: next,
                    brood_index: next_litter,
                    same_copy_retained: true,
                    current_value_copies: 1,
                },
            ]
        );
    }
}

#[test]
fn only_known_direct_parent_roles_with_recorded_history_are_counted() {
    for (sex, inherited) in [(Sex::Dam, [8, 0]), (Sex::Sire, [0, 8])] {
        let (mut room, parent) = changed_parent(sex);
        let known_litter = cross(&mut room, 1, 42);
        let old_litter = cross(&mut room, 1, 43);
        let other_sire = room.introduce(Origin::Stock(Strain::Wild), Sex::Sire);
        room.set_group(other_sire).unwrap();
        let group = cross(&mut room, 1, 44);
        room.select(room.broods[group].first).unwrap();
        // Change the remaining breeder too, so no direct descendant is added.
        let founders = room.families[0].starting_pair;
        let other_sex = room.fish(room.broods[group].first).unwrap().sex;
        room.select(if other_sex == Sex::Dam {
            founders[1]
        } else {
            founders[0]
        })
        .unwrap();
        cross(&mut room, 1, 45);
        let mut saved = serde_json::to_value(&room).unwrap();
        for litter in [known_litter, old_litter, group] {
            set_tail(&mut saved, room.broods[litter].first, inherited);
            saved["broods"][litter]["birth_variations"] = json!([]);
        }
        saved["broods"][old_litter]
            .as_object_mut()
            .unwrap()
            .remove("birth_variations");
        let room: BreedingRoom = serde_json::from_value(saved).unwrap();
        assert!(room.valid());
        let mut expected = vec![BirthVariationRecipient {
            id: room.broods[known_litter].first,
            brood_index: known_litter,
            same_copy_retained: true,
            current_value_copies: 1,
        }];
        if sex == Sex::Dam {
            expected.push(BirthVariationRecipient {
                id: room.broods[group].first,
                brood_index: group,
                same_copy_retained: true,
                current_value_copies: 1,
            });
        }
        let transmission = room.birth_variation_transmission(parent).unwrap();
        let recipients = room.birth_variation_recipients(parent);
        assert_eq!(transmission.checked_offspring, expected.len());
        assert_eq!(recipients.len(), transmission.inherited_offspring);
        assert_eq!(recipients, expected);
    }
}

#[test]
fn forecast_requires_a_consistent_birth_record() {
    let (room, parent) = changed_parent(Sex::Sire);
    assert_eq!(room.birth_variation_transmission(0), None);
    assert_eq!(room.birth_variation_transmission(room.broods[0].dam), None);
    assert_eq!(room.birth_variation_pair_forecast(0), None);
    assert_eq!(room.birth_variation_pair_forecast(room.broods[0].dam), None);
    assert!(room.birth_variation_recipients(0).is_empty());
    assert!(
        room.birth_variation_recipients(room.broods[0].dam)
            .is_empty()
    );
    let mut saved = serde_json::to_value(&room).unwrap();
    let record = saved["broods"][0]["birth_variations"]
        .as_array_mut()
        .unwrap()
        .last_mut()
        .unwrap();
    // A decrease from 16 to 8 is possible, but the sire had only neutral copies.
    record["before"] = json!(16);
    let inconsistent: BreedingRoom = serde_json::from_value(saved).unwrap();
    assert_eq!(inconsistent.birth_variation_transmission(parent), None);
    assert_eq!(inconsistent.birth_variation_pair_forecast(parent), None);
    assert_eq!(inconsistent.birth_variation_pair_observation(parent), None);
    assert!(inconsistent.birth_variation_recipients(parent).is_empty());
}
