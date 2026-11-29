use super::*;
use guppy_garden::{Sex, breeding_room::Origin, lineage::Strain};

#[test]
fn each_saved_fry_detaches_once_including_in_a_brood_of_120() {
    let mut room = BreedingRoom::default();
    let mut rng = StdRng::seed_from_u64(25);
    for count in [1, 6, 32, 120] {
        let index = room.cross_with_count(count, &mut rng).unwrap();
        let scene = BirthScene::lines(&room, index);
        assert_eq!(scene.fry.len(), count as usize);
        assert_eq!(scene.born(0.), 0);
        assert_eq!(scene.remaining_fraction(0.), 1.);
        let mut previous = 0.;
        for (i, (fry, id)) in scene.fry.iter().zip(room.broods[index].ids()).enumerate() {
            assert!(fry.at > previous);
            assert_eq!(
                scene.born(fry.at),
                i,
                "the preceding fry must already be detached"
            );
            assert_eq!(scene.born(fry.at + fry.emergence - 0.001), i);
            assert_eq!(scene.born(fry.at + fry.emergence), i + 1);
            let midway = scene.remaining_fraction(fry.at + fry.emergence * 0.5);
            assert!((midway - (1. - (i as f32 + 0.5) / count as f32)).abs() < 1e-4);
            assert_eq!(fry.pale, room.fish(id).unwrap().look().blond);
            previous = fry.at;
        }
        assert!(scene.duration() < 30.);
        assert_eq!(scene.born(scene.duration() - 0.01), count as usize);
        assert_eq!(scene.remaining_fraction(scene.duration()), 0.);
    }
}

#[test]
fn replay_uses_the_historical_mother_after_a_different_female_is_selected() {
    let mut room = BreedingRoom::default();
    let original = room.family().pair[0];
    let index = room
        .cross_with_count(6, &mut StdRng::seed_from_u64(9))
        .unwrap();
    let before = BirthScene::lines(&room, index);
    let other = room.introduce(Origin::Stock(Strain::YellowPearl), Sex::Dam);
    room.select(other).unwrap();
    let replay = BirthScene::lines(&room, index);
    let BirthMother::Line(look) = replay.mother else {
        panic!("expected the recorded line female")
    };
    assert_ne!(look, room.fish(other).unwrap().look());
    assert_eq!(look, room.fish(original).unwrap().look());
    let space = BirthSpace::new(Rect::from_min_size(Pos2::ZERO, vec2(900., 220.)), 212.);
    for (left, right) in before.fry.iter().zip(replay.fry) {
        assert_eq!(left.at, right.at);
        assert_eq!(left.pose(&space, 3.4).head, right.pose(&space, 3.4).head);
    }
}

#[test]
fn the_first_fry_leaves_the_vent_curled_then_reaches_the_gravel_and_swims_clear() {
    let mut room = BreedingRoom::default();
    let index = room
        .cross_with_count(6, &mut StdRng::seed_from_u64(9))
        .unwrap();
    let scene = BirthScene::lines(&room, index);
    let fry = &scene.fry[0];
    for size in [vec2(280., 100.), vec2(1100., 235.)] {
        let space = BirthSpace::new(
            Rect::from_min_size(pos2(18., 130.), size),
            130. + size.y * 0.97,
        );
        let start = fry.pose(&space, 0.);
        assert_eq!(start.head, space.vent_at(fry.at));
        let drop = fry.pose(&space, 1.3);
        assert!(drop.head.y > start.head.y && drop.curl > 0.9);
        let landed = fry.pose(&space, fry.emergence + 1.13 / fry.pace);
        assert!((space.bed - landed.head.y).abs() < size.y * 0.05);
        let swimming = fry.pose(&space, 4.6);
        assert!(swimming.curl < 0.05 && (swimming.head.x - landed.head.x).abs() > size.x * 0.06);
        for tick in 0..300 {
            let head = fry.pose(&space, tick as f32 * 0.05).head;
            assert!(space.rect.contains(head) && head.y <= space.bed);
        }
    }
}

#[test]
fn a_blond_batch_plays_its_four_actual_records_then_returns_to_the_game() {
    let mut rng = StdRng::seed_from_u64(31);
    let mut garden = Garden::blond(&mut rng);
    for _ in 0..4 {
        garden.spawn_brood(&mut rng);
    }
    let mut player = BirthPlayer::default();
    player.play((0..4).map(|i| BirthScene::garden(&garden, i).unwrap()));
    let mut time = 0.;
    for index in 0..4 {
        let (scene, _) = player.frame_at(time + 0.01).unwrap();
        assert_eq!((scene.index, scene.fry.len()), (index, 6));
        let BirthMother::Stock(dam, _) = scene.mother else {
            panic!("expected the blond mother")
        };
        assert_eq!(
            dam.id,
            garden.brood_at(index).unwrap()[0].parents.unwrap()[0]
        );
        time += scene.duration();
    }
    assert!(player.frame_at(time + 0.01).is_none());
}
