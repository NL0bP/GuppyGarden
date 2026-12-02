use guppy_garden::Sex;
use guppy_garden::breeding_room::{BreedingRoom, FishFile, FshExchange, RoeError, RoeExchange};
use guppy_garden::lineage::{Appearance, Genome, TailForm};
use guppy_garden::localization::{Language, with_language};
use rand::{SeedableRng, rngs::StdRng};
use serde_json::{Value, json};

fn variants(genome: Genome) -> Value {
    serde_json::to_value(genome).unwrap()["selection"]["fin_variation"].clone()
}

fn with_variants(genome: Genome, tail: [i8; 2], spot: [i8; 2]) -> Genome {
    with_variation(genome, [[0, 0], [0, 0], tail, spot])
}

fn with_variation(genome: Genome, [length, tint, notch, spot]: [[i8; 2]; 4]) -> Genome {
    let mut value = serde_json::to_value(genome).unwrap();
    value["selection"]["fin_variation"] = json!({
        "tail_length": length, "dorsal_tint": tint,
        "tail_notch": notch, "flank_spot": spot,
    });
    serde_json::from_value(value).unwrap()
}

#[test]
fn neutral_and_compensating_copies_have_no_visible_variation() {
    let genome = Genome::form_founder(TailForm::Fan, Sex::Sire);
    let compensated = with_variation(genome, [[8, -8], [-12, 12], [0, 0], [0, 0]]);
    for genome in [genome, compensated] {
        let appearance = genome.appearance(Sex::Sire);
        assert!(!appearance.has_visible_variation());
        assert!(appearance.inherited_variation_labels().is_empty());
    }

    let appearance = Appearance {
        dorsal: Some([248, 156, 91]),
        dorsal_tint: 12,
        ..genome.appearance(Sex::Sire)
    };
    assert!(!appearance.has_visible_variation());
    assert!(appearance.inherited_variation_labels().is_empty());
}

#[test]
fn tail_length_labels_use_the_rendered_difference_in_percentage_points() {
    let genome = Genome::form_founder(TailForm::Fan, Sex::Sire);
    let at_length = |length| {
        let mut value = serde_json::to_value(genome).unwrap();
        value["selection"]["length"] = json!([length, length]);
        serde_json::from_value::<Genome>(value).unwrap()
    };
    for (length, shift, expected_ru, expected_en) in [
        (118, 8, "Длина хвоста +2 п. п.", "Tail length +2 pp"),
        (13, -8, "Длина хвоста -1 п. п.", "Tail length -1 pp"),
    ] {
        let appearance = with_variation(at_length(length), [[shift, 0], [0, 0], [0, 0], [0, 0]])
            .appearance(Sex::Sire);
        assert!(appearance.has_visible_variation());
        for (language, expected) in [
            (Language::Russian, expected_ru),
            (Language::English, expected_en),
        ] {
            assert_eq!(
                with_language(language, || appearance.inherited_variation_labels()),
                [expected]
            );
        }
    }
    let at_limit =
        with_variation(at_length(120), [[8, 0], [0, 0], [0, 0], [0, 0]]).appearance(Sex::Sire);
    assert!(!at_limit.has_visible_variation());
    assert!(at_limit.inherited_variation_labels().is_empty());
}

#[test]
fn expressed_patterns_and_dorsal_tints_are_described_in_both_languages() {
    let genome = Genome::form_founder(TailForm::Fan, Sex::Sire);
    for (tint, notch, spot, ru, en) in [
        (
            12,
            3,
            1,
            ["теплее", "Верхняя", "ближе к голове", "чёрный"],
            ["Warmer", "Upper", "near the head", "black"],
        ),
        (
            -12,
            4,
            3,
            ["холоднее", "Нижняя", "ближе к хвосту", "чёрный"],
            ["Cooler", "Lower", "near the tail", "black"],
        ),
        (
            12,
            1,
            2,
            ["теплее", "Верхняя", "посередине корпуса", "красный"],
            ["Warmer", "Upper", "mid-body", "red"],
        ),
    ] {
        let appearance = with_variation(genome, [[0, 0], [tint, 0], [notch, 0], [spot, 0]])
            .appearance(Sex::Sire);
        assert!(appearance.has_visible_variation());
        for (language, [tint, notch, position, colour]) in
            [(Language::Russian, ru), (Language::English, en)]
        {
            let labels = with_language(language, || appearance.inherited_variation_labels());
            assert_eq!(labels.len(), 3);
            assert!(labels[0].contains(tint));
            assert!(labels[1].contains(notch));
            assert!(labels[2].contains(position) && labels[2].contains(colour));
        }
    }
}

#[test]
fn born_variants_cannot_be_assigned_to_built_in_founders() {
    for (tail, spot) in [([3, 0], [0, 0]), ([0, 0], [0, 4])] {
        let mut room = BreedingRoom::default();
        assert!(room.valid());
        let founder = &mut room.stock[0];
        founder.genome = with_variants(founder.genome, tail, spot);
        assert!(!room.valid(), "a built-in founder had a born variant");
    }
}

#[test]
fn new_patterns_survive_fish_and_roe_exchange_and_require_version_three() {
    let mut room = BreedingRoom::default();
    let index = room
        .cross_with_count(6, &mut StdRng::seed_from_u64(42))
        .unwrap();
    room.set_nursery_owner("Marina").unwrap();
    let mut receiving = BreedingRoom::default();
    let first = room.broods[index].first;
    for (id, tail, spot) in [(first, [3, 0], [0, 0]), (first + 1, [0, 0], [0, 4])] {
        let fish = &mut room.stock[id as usize - 1];
        fish.genome = with_variants(fish.genome, tail, spot);
        let original = fish.genome;
        assert!(room.valid());
        room.set_marked(id, true);

        let fsh = room.export_fsh(id).unwrap().encode().unwrap();
        let roe = room.export_roe(index, true).unwrap().encode().unwrap();
        assert!(fsh.starts_with(b"GGFSH 3\n"));
        assert!(roe.starts_with(b"GGROE 3\n"));
        for mut bytes in [fsh, roe] {
            let imported = match FishFile::decode(&bytes).unwrap() {
                FishFile::Fsh(file) => receiving.import_fsh(&file).unwrap(),
                FishFile::Roe(file) => receiving.import_roe(file).unwrap().start,
                _ => panic!("expected a Guppy Garden file"),
            };
            assert_eq!(receiving.fish(imported).unwrap().genome, original);
            for earlier in [b'1', b'2'] {
                bytes[6] = earlier;
                assert!(matches!(FishFile::decode(&bytes), Err(RoeError::Version)));
            }
        }
        room.set_marked(id, false);
    }
    assert!(receiving.valid());
}

#[test]
fn inherited_patterns_keep_the_copy_from_each_parent() {
    let room = BreedingRoom::default();
    let [dam, sire] = room.family().pair.map(|id| room.fish(id).unwrap().genome);
    let dam = with_variants(dam, [2, 2], [1, 1]);
    let sire = with_variants(sire, [3, 3], [4, 4]);
    let sex = guppy_garden::Sex::Dam;
    let child = Genome::offspring(dam, sire, sex, &mut StdRng::seed_from_u64(42));
    assert_eq!(variants(child)["tail_notch"], json!([2, 3]));
    assert_eq!(variants(child)["flank_spot"], json!([1, 4]));
    assert!(child.possible_child(dam, sire, sex));
    assert!(with_variants(child, [1, 3], [1, 4]).possible_child(dam, sire, sex));
    assert!(!with_variants(child, [1, 3], [2, 4]).possible_child(dam, sire, sex));
    assert_eq!(
        FshExchange::new("Invalid", with_variants(child, [5, 0], [0, 0]), None).unwrap_err(),
        RoeError::InvalidFile
    );
}

#[test]
fn an_imported_flank_pattern_can_be_kept_and_passed_to_a_local_brood() {
    let mut room = BreedingRoom::default();
    let dam = room.fish(room.family().pair[0]).unwrap().genome;
    let parent = with_variants(dam, [0, 0], [2, 2]);
    let bytes = FshExchange::new("Spotted", parent, None)
        .unwrap()
        .encode()
        .unwrap();
    let FishFile::Fsh(file) = FishFile::decode(&bytes).unwrap() else {
        panic!("expected a fish")
    };
    let id = room.import_fsh(&file).unwrap();
    room.select(id).unwrap();
    let index = room
        .cross_with_count(24, &mut StdRng::seed_from_u64(7))
        .unwrap();
    assert!(room.valid());
    assert!(
        room.broods[index]
            .ids()
            .any(|id| { variants(room.fish(id).unwrap().genome)["flank_spot"] == json!([2, 0]) })
    );
    room.set_nursery_owner("Marina").unwrap();
    let bytes = room.export_roe(index, false).unwrap().encode().unwrap();
    assert!(RoeExchange::decode(&bytes).is_ok());
}
