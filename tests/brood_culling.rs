use guppy_garden::breeding_room::{BreedingRoom, RoeError};
use rand::{SeedableRng, rngs::StdRng};

#[test]
fn culling_keeps_birth_records_and_breeders_and_exports_only_remaining_fry() {
    let mut room = BreedingRoom::default();
    let mut rng = StdRng::seed_from_u64(42);
    let index = room.cross_with_count(4, &mut rng).unwrap();
    let first = room.broods[index].first;
    let later = room.cross_with_count(2, &mut rng).unwrap();
    let later_id = room.broods[later].first;
    room.set_nursery_owner("Marina").unwrap();
    room.select(first + 1).unwrap();
    for id in [first, first + 1, first + 3, later_id] {
        room.set_marked(id, true);
    }

    assert_eq!(room.cull_marked_fry(index), 2);
    assert_eq!(room.cull_marked_fry(index), 0);
    assert_eq!(
        room.broods[index].remaining_ids().collect::<Vec<_>>(),
        [first + 1, first + 2]
    );
    assert_eq!(
        room.broods[index].ids().collect::<Vec<_>>(),
        [first, first + 1, first + 2, first + 3]
    );
    assert!(room.birth(first).is_some());
    assert!(room.select(first).is_err());
    assert!(!room.can_export_fsh(first));
    assert_eq!(room.export_roe(index, false).unwrap().count(), 2);
    assert_eq!(room.export_roe(index, true).unwrap().count(), 1);
    assert!(room.fish(later_id).unwrap().marked);

    let mut reopened: BreedingRoom =
        serde_json::from_slice(&serde_json::to_vec(&room).unwrap()).unwrap();
    assert!(reopened.valid());
    assert_eq!(reopened.broods[index].remaining_count(), 2);
    reopened.set_marked(first + 2, true);
    assert_eq!(reopened.cull_marked_fry(index), 1);
    assert!(reopened.valid());
}

#[test]
fn a_fully_culled_brood_retains_its_index_and_original_size() {
    let mut room = BreedingRoom::default();
    let mut rng = StdRng::seed_from_u64(13);
    room.set_nursery_owner("Marina").unwrap();
    let index = room.cross_with_count(1, &mut rng).unwrap();
    let id = room.broods[index].first;
    room.set_marked(id, true);
    assert_eq!(room.cull_marked_fry(index), 1);
    assert_eq!(room.broods[index].remaining_count(), 0);
    assert_eq!(room.broods[index].count, 1);
    assert_eq!(room.export_roe(index, false).unwrap_err(), RoeError::Empty);
    room.set_stored().unwrap();
    let next = room.cross_with_count(1, &mut rng).unwrap();
    assert_eq!(next, index + 1);
    assert_eq!(room.broods[next].first, id + 1);
    assert!(room.valid());
}
