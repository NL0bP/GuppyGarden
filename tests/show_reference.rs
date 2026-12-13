use guppy_garden::{
    Sex,
    breeding_room::{BreedingRoom, FishFile, Origin, RoeExchange},
    lineage::{Genome, Strain, TailForm, ZekeLine},
};
use rand::{SeedableRng, rngs::StdRng};
use serde_json::json;

#[test]
fn yellow_pearl_has_show_measurements_in_preview_and_inspection() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let sex = Sex::Sire;
    let origin = Origin::Stock(Strain::YellowPearl);
    let genome = Genome::founder(Strain::YellowPearl, sex);
    let documentary = genome.appearance(sex);
    assert_eq!(
        (
            documentary.body_length_mm,
            documentary.tail_length,
            documentary.tail_angle
        ),
        (26, 38, 76)
    );

    let mut room = BreedingRoom::default();
    let id = room.introduce(origin, sex);
    let fish = room.fish(id).unwrap();
    let look = fish.look();
    assert_eq!(fish.genome, genome);
    assert!(look.show_reference);
    assert!(!documentary.show_reference);
    assert_eq!(look, origin.appearance(sex));
    assert_eq!(look.tail_form, TailForm::Fan);
    assert_eq!(
        (
            look.body_length_mm,
            look.tail_length,
            look.tail_angle,
            look.tail_edge
        ),
        (28, 80, 90, 1)
    );
    assert_eq!((look.dorsal_height_pct, look.dorsal_length_pct), (20, 83));
    assert_eq!(look.tail_quality, 100);
    assert!(look.tail_notch.is_none());
    assert_eq!(look.visible_body_colour(), [190, 200, 196]);
    assert_eq!(look.visible_tail_colour(), [221, 218, 122]);
    assert_eq!(look.dorsal_pigment(), Some([231, 233, 206]));
    assert_eq!(look.ornaments, documentary.ornaments);
    let description = look.description();
    assert!(description.contains("серебристый корпус, лимонный хвост"));
    assert!(description.contains("Спинной плавник — жемчужно-белый"));
}

#[test]
fn both_sexes_of_a_show_form_have_its_tail_and_dorsal_geometry() {
    for (form, body, tail, angle, edge, dorsal) in [
        (TailForm::Round, 24, 50, 60, 1, 56),
        (TailForm::Needle, 24, 100, 38, 1, 89),
        (TailForm::Spade, 24, 50, 46, 1, 73),
        (TailForm::Spear, 24, 80, 48, 1, 83),
        (TailForm::LowerSword, 25, 100, 38, -1, 89),
        (TailForm::UpperSword, 25, 100, 38, -1, 89),
        (TailForm::DoubleSword, 25, 100, 30, -1, 89),
        (TailForm::Lyre, 25, 80, 58, -1, 83),
        (TailForm::Flag, 28, 70, 45, 0, 79),
        (TailForm::Skirt, 28, 80, 62, -1, 83),
        (TailForm::AcuteFan, 28, 100, 45, 0, 89),
        (TailForm::Triangle, 28, 80, 70, 0, 83),
        (TailForm::Fan, 28, 80, 90, 1, 83),
    ] {
        for sex in [Sex::Dam, Sex::Sire] {
            let origin = Origin::Form(form);
            let ordinary = Genome::form_founder(form, sex).appearance(sex);
            let look = origin.appearance(sex);
            let expected_body = if sex == Sex::Dam {
                ordinary.body_length_mm
            } else {
                body
            };
            assert!(look.show_reference);
            assert!(!ordinary.show_reference);
            assert_eq!(look.tail_form, form);
            assert_eq!(
                (look.tail_length, look.tail_angle, look.tail_edge),
                (tail, angle, edge),
                "{form:?} {sex:?}"
            );
            assert_eq!(look.dorsal_length_pct, dorsal);
            assert_eq!(look.tail_quality, 100);
            assert_eq!(look.body_length_mm, expected_body);
            assert_eq!(look.body_depth_pct, ordinary.body_depth_pct);
        }
    }
}

#[test]
fn description_reports_the_effective_dorsal_colour_including_the_caudal_fallback() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let sex = Sex::Sire;
    let wild = Genome::founder(Strain::Wild, sex).appearance(sex);
    assert!(wild.dorsal_pigment().is_none());
    assert!(
        wild.description()
            .contains(&format!("Спинной плавник — {}", wild.tail_colour_label()))
    );
    let grass = Genome::founder(Strain::BlueGrass, sex).appearance(sex);
    assert!(
        grass
            .description()
            .contains("Спинной плавник — серебристо-голубой")
    );
}

#[test]
fn old_founders_keep_their_alleles_and_records_beside_the_show_appearance() {
    let room = BreedingRoom::default();
    let pair = room.family().pair;
    let mut previous = serde_json::to_value(room).unwrap();
    let sire = pair[1] as usize - 1;
    previous["stock"][sire]["genome"]["selection"]["length"] = json!([32, 36]);
    let mut old: BreedingRoom = serde_json::from_value(previous).unwrap();
    assert!(old.valid());
    old.cross_with_count(24, &mut StdRng::seed_from_u64(0))
        .unwrap();
    let old_data = serde_json::to_value(&old).unwrap();

    let mut reopened: BreedingRoom = serde_json::from_value(old_data.clone()).unwrap();
    assert!(reopened.valid());
    assert_eq!(reopened.family().pair, pair);
    let sire = reopened.fish(pair[1]).unwrap();
    assert_eq!(sire.genome.appearance(Sex::Sire).tail_length, 34);
    assert_eq!(sire.look().tail_length, 80);
    for id in reopened.broods[0].ids() {
        let fry = reopened.fish(id).unwrap();
        assert_eq!(fry.look(), fry.genome.appearance(fry.sex));
    }
    assert_eq!(serde_json::to_value(&reopened).unwrap(), old_data);
    reopened
        .cross_with_count(24, &mut StdRng::seed_from_u64(12))
        .unwrap();
    assert!(reopened.valid());
}

#[test]
fn show_minima_preserve_larger_recorded_stock_dimensions() {
    let sex = Sex::Sire;
    let room = BreedingRoom::default();
    let sire = room.family().pair[1];
    let mut saved = serde_json::to_value(room).unwrap();
    for (form, length, angle, show_length, show_angle) in [
        (TailForm::Fan, 96, 108, 96, 108),
        (TailForm::Skirt, 92, 82, 92, 62),
        (TailForm::Triangle, 71, 96, 80, 96),
    ] {
        // An older catalogue fish has its archived measurements in the genome.
        let selection = &mut saved["stock"][sire as usize - 1]["genome"]["selection"];
        selection["form"] = json!([form, form]);
        selection["length"] = json!([length, length]);
        selection["angle"] = json!([angle, angle]);
        let room: BreedingRoom = serde_json::from_value(saved.clone()).unwrap();
        assert!(room.valid());
        let fish = room.fish(sire).unwrap();
        let raw = fish.genome.appearance(sex);
        assert_eq!((raw.tail_length, raw.tail_angle), (length, angle));
        let look = fish.look();
        assert!(look.show_reference);
        assert_eq!(
            (look.tail_length, look.tail_angle),
            (show_length, show_angle)
        );
        assert_eq!(look.dorsal_length_pct, 56 + (show_length + 1) / 3);
    }
}

#[test]
fn wild_special_female_and_exchanged_fish_keep_their_ordinary_measurements() {
    for strain in [
        Strain::Wild,
        Strain::WildDoubleSword,
        Strain::WildLowerSword,
        Strain::WildShortKoiRibbon,
        Strain::Endler,
        Strain::RedEndler,
        Strain::WorkshopElTigre,
        Strain::Zeke(ZekeLine::BrazilWild),
        Strain::BlueScissortail,
        Strain::SwallowMosaic,
        Strain::Zeke(ZekeLine::CrownFullRed),
        Strain::HalfBlackWhite,
        Strain::HalfBlackBlue,
        Strain::Zeke(ZekeLine::MoscowGreen),
        Strain::BlueGrass,
        Strain::RedGrass,
        Strain::SmoothBlue,
        Strain::CobaltSail,
        Strain::ScarletFan,
        Strain::ShortfinTangerine,
        Strain::WorkshopYellowSaddleback,
    ] {
        let sex = Sex::Sire;
        let documentary = Genome::founder(strain, sex).appearance(sex);
        assert_eq!(
            Origin::Stock(strain).appearance(sex),
            guppy_garden::lineage::Appearance {
                tail_quality: 100,
                ..documentary
            },
            "{strain:?}"
        );
    }
    let origin = Origin::Stock(Strain::YellowPearl);
    let documentary = Genome::founder(Strain::YellowPearl, Sex::Dam).appearance(Sex::Dam);
    assert_eq!(
        origin.appearance(Sex::Dam),
        guppy_garden::lineage::Appearance {
            tail_quality: 100,
            ..documentary
        },
    );

    let mut room = BreedingRoom::default();
    let genome = Genome::founder(Strain::YellowPearl, Sex::Sire);
    let designed = room.create_founder("Selected colour", genome).unwrap();
    let fish = room.fish(designed).unwrap();
    assert_eq!(fish.look(), genome.appearance(fish.sex));

    room.set_nursery_owner("Marina").unwrap();
    let brood = room
        .cross_with_count(6, &mut StdRng::seed_from_u64(42))
        .unwrap();
    let child_id = room.broods[brood].first;
    let child = room.fish(child_id).unwrap();
    room.set_marked(child_id, true);
    let FishFile::Fsh(file) =
        FishFile::decode(&room.export_fsh(child_id).unwrap().encode().unwrap()).unwrap()
    else {
        panic!("expected a fish exchange file");
    };
    let from_fish = room.import_fsh(&file).unwrap();
    let file = room.export_roe(brood, true).unwrap().encode().unwrap();
    let from_roe = room
        .import_roe(RoeExchange::decode(&file).unwrap())
        .unwrap()
        .start;
    for id in [from_fish, from_roe] {
        let fish = room.fish(id).unwrap();
        assert_eq!(fish.genome, child.genome);
        assert_eq!(fish.look(), child.genome.appearance(child.sex));
    }
    assert!(room.valid());
}
