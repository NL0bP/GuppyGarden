use guppy_garden::breeding_room::{BreedingRoom, Mating, Origin, Parentage, Study};
use guppy_garden::lineage::Strain;
use guppy_garden::{ColorModel, Garden, Sex};
use rand::{SeedableRng, rngs::StdRng};

fn room_id(room: &BreedingRoom, source: u64) -> u32 {
    room.stock
        .iter()
        .position(|fish| fish.blond_id == Some(source))
        .unwrap() as u32
        + 1
}

fn played() -> Garden {
    let mut rng = StdRng::seed_from_u64(523);
    let mut garden = Garden::blond(&mut rng);
    let carrier = *garden
        .stock
        .iter()
        .find(|f| f.sex == Sex::Sire && f.genes.color.dose() == 1)
        .unwrap();
    garden.select(&carrier);
    garden.spawn_brood(&mut rng);
    let kept = garden.brood[1];
    garden.select(&kept);
    garden.spawn_brood(&mut rng);
    assert!(garden.valid());
    garden
}

#[test]
fn both_generations_and_the_founders_keep_their_ordered_blond_alleles_and_parentage() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let source = played();
    let before = serde_json::to_vec(&source).unwrap();
    let mut room = BreedingRoom::default();
    room.import_blond(&source).unwrap();
    assert!(room.valid());
    assert!(!Study::ALL.contains(&room.family().study));
    assert_eq!(room.family().study, Study::BlondArchive);
    assert_eq!(
        room.family().starting_pair,
        [room_id(&room, 1), room_id(&room, 2)]
    );
    assert_eq!(room.family().pair, source.pair.map(|id| room_id(&room, id)));
    for (source_id, name) in [(1, "Лагуна"), (2, "Янтарь"), (4, "Риф")] {
        assert!(room.name(room_id(&room, source_id)).contains(name));
    }
    for i in 0..source.brood_count() {
        for origin in source.brood_at(i).unwrap() {
            let id = room_id(&room, origin.id);
            let copy = room.fish(id).unwrap();
            let litter = room.birth(id).unwrap();
            let [dam, sire] = origin.parents.unwrap().map(|p| room_id(&room, p));
            assert_eq!(
                (copy.sex, copy.generation, copy.genome.blond_locus()),
                (origin.sex, Some(origin.generation), origin.genes.color)
            );
            assert_eq!((litter.dam, litter.father), (dam, Parentage::Known(sire)));
            assert_eq!(copy.kept, source.stock.iter().any(|f| f.id == origin.id));
            assert!(room.name(id).contains(&format!("blond №{}", origin.id)));
        }
    }
    assert_eq!(serde_json::to_vec(&source).unwrap(), before);
    let imported_dam = room.family().pair[0];
    let male = room.introduce(Origin::Stock(Strain::Malinka), Sex::Sire);
    room.select(male).unwrap();
    let new = room.cross(&mut StdRng::seed_from_u64(183)).unwrap();
    assert_eq!(room.broods[new].dam, imported_dam);
    assert_eq!(room.broods[new].father, Parentage::Known(male));
    assert!(
        room.broods[new]
            .ids()
            .all(|id| room.fish(id).unwrap().blond_id.is_none())
    );
    assert!(room.valid());
}

#[test]
fn the_default_name_of_an_archived_blond_family_is_neutral_in_current_and_old_saves() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let source = played();
    let mut room = BreedingRoom::default();
    room.import_blond(&source).unwrap();
    assert_eq!(room.family().name, "Семья из опыта blond");
    let published_family = room.active;
    room.families[published_family].name = "Мой опыт blond".into();
    let branch = room.branch("Мой опыт blond").unwrap();
    let reopened: BreedingRoom =
        serde_json::from_slice(&serde_json::to_vec(&room).unwrap()).unwrap();
    assert!(reopened.valid());
    assert_eq!(
        reopened.families[published_family].display_name(),
        "Семья из опыта blond"
    );
    assert_eq!(reopened.families[branch].display_name(), "Мой опыт blond");
    assert_eq!(reopened.broods.len(), source.brood_count());
    assert_eq!(
        guppy_garden::localization::with_language(
            guppy_garden::localization::Language::English,
            || reopened.families[published_family].display_name()
        ),
        "Family from the blond experiment",
    );
}

#[test]
fn incremental_import_after_reloading_mixes_with_local_broods_and_preserves_the_local_pair() {
    let mut source = played();
    let mut room = BreedingRoom::default();
    room.import_blond(&source).unwrap();
    let family = room.active;
    let initial_families = room.families.len();
    let local_sire = room.introduce(Origin::Stock(Strain::Marlboro), Sex::Sire);
    room.select(local_sire).unwrap();
    let local = room.cross(&mut StdRng::seed_from_u64(10)).unwrap();
    let local_pair = room.family().pair;
    room.set_stored().unwrap();
    let mut room: BreedingRoom =
        serde_json::from_slice(&serde_json::to_vec(&room).unwrap()).unwrap();
    let old_stock = room.stock.len();
    let kept_old = source
        .brood
        .iter()
        .find(|f| f.sex == Sex::Sire)
        .copied()
        .unwrap();
    source.select(&kept_old);
    source.spawn_brood(&mut StdRng::seed_from_u64(44));
    room.import_blond(&source).unwrap();
    assert_eq!(room.active, family);
    assert_eq!(room.families.len(), initial_families);
    assert_eq!(room.stock.len(), old_stock + 6);
    assert!(room.fish(room_id(&room, kept_old.id)).unwrap().kept);
    assert_eq!(room.family().pair, local_pair);
    assert_eq!(room.family().mating, Mating::Stored);
    assert_eq!(room.planned_father(), Some(Parentage::Known(local_sire)));
    assert_eq!(room.broods[local].father, Parentage::Known(local_sire));
    let once = serde_json::to_vec(&room).unwrap();
    room.import_blond(&source).unwrap();
    assert_eq!(serde_json::to_vec(&room).unwrap(), once);
    let stored = room.cross(&mut StdRng::seed_from_u64(12)).unwrap();
    assert_eq!(room.broods[stored].father, Parentage::Known(local_sire));
    assert!(room.valid());
}

#[test]
fn a_matching_source_pair_follows_the_old_garden_on_sync_without_undoing_other_families() {
    let mut source = played();
    let mut room = BreedingRoom::default();
    let original = room.family().pair;
    room.import_blond(&source).unwrap();
    let former = serde_json::to_vec(&source).unwrap();
    let new = source.brood[0];
    source.select(&new);
    source.spawn_brood(&mut StdRng::seed_from_u64(200));
    room.import_blond(&source).unwrap();
    assert_eq!(room.family().pair, source.pair.map(|id| room_id(&room, id)));
    assert_eq!(room.families[0].pair, original);
    let current = serde_json::to_vec(&room).unwrap();
    room.import_blond(&serde_json::from_slice(&former).unwrap())
        .unwrap();
    assert_eq!(serde_json::to_vec(&room).unwrap(), current);
}

#[test]
fn a_different_founder_divergent_litter_and_unsupported_model_are_atomic_rejections() {
    let source = played();
    let mut room = BreedingRoom::default();
    room.import_blond(&source).unwrap();
    let snapshot = serde_json::to_vec(&room).unwrap();
    let other = (0..20)
        .map(|seed| Garden::blond(&mut StdRng::seed_from_u64(seed)))
        .find(|g| g.fish(2).unwrap().genes.color != source.fish(2).unwrap().genes.color)
        .expect("alternate founding carrier");
    assert!(room.import_blond(&other).is_err());
    assert_eq!(serde_json::to_vec(&room).unwrap(), snapshot);
    let mut forked = Garden::blond(&mut StdRng::seed_from_u64(523));
    let original_sire = source.brood_at(0).unwrap()[0].parents.unwrap()[1];
    let different_sire = forked.fish(if original_sire == 2 { 4 } else { 2 }).unwrap();
    forked.select(&different_sire);
    forked.spawn_brood(&mut StdRng::seed_from_u64(23));
    assert!(forked.valid());
    assert!(room.import_blond(&forked).is_err());
    assert_eq!(serde_json::to_vec(&room).unwrap(), snapshot);
    forked.model = ColorModel::Classic;
    assert!(room.import_blond(&forked).is_err());
    assert_eq!(serde_json::to_vec(&room).unwrap(), snapshot);
}

#[test]
fn a_missing_or_duplicated_archive_identity_is_rejected_when_loading() {
    let source = played();
    let mut room = BreedingRoom::default();
    room.import_blond(&source).unwrap();
    let first = room_id(&room, 5) as usize - 1;
    let clean = serde_json::to_value(room).unwrap();
    for bad in [serde_json::Value::Null, serde_json::json!(6)] {
        let mut save = clean.clone();
        save["stock"][first]["blond_id"] = bad;
        let damaged: BreedingRoom = serde_json::from_value(save).unwrap();
        assert!(!damaged.valid());
    }
    let mut missing_litter = clean;
    for fish in missing_litter["stock"].as_array_mut().unwrap() {
        if fish["blond_id"].as_u64().is_some_and(|id| id >= 11) {
            fish.as_object_mut().unwrap().remove("blond_id");
        }
    }
    let damaged: BreedingRoom = serde_json::from_value(missing_litter).unwrap();
    assert!(!damaged.valid());
}

#[test]
fn fresh_litters_inherit_the_historical_neutral_paint_of_saved_founders() {
    let mut source = Garden::blond(&mut StdRng::seed_from_u64(523));
    let mut room = BreedingRoom::default();
    room.import_blond(&source).unwrap();
    let mut save = serde_json::to_value(room).unwrap();
    for fish in save["stock"].as_array_mut().unwrap() {
        if fish["blond_id"].is_number() {
            fish["genome"]["selection"]["angle"] = serde_json::json!([65, 65]);
        }
    }
    let mut room: BreedingRoom = serde_json::from_value(save).unwrap();
    assert!(room.valid());
    source.spawn_brood(&mut StdRng::seed_from_u64(15));
    room.import_blond(&source).unwrap();
    for fish in &source.brood {
        assert_eq!(
            room.fish(room_id(&room, fish.id))
                .unwrap()
                .look()
                .tail_angle,
            if fish.sex == Sex::Sire { 65 } else { 59 }
        );
    }
    assert!(room.valid());
}
