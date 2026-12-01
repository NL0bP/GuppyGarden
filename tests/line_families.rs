use guppy_garden::Sex;
use guppy_garden::breeding_room::{BreedingRoom, Origin, Parentage, Study};
use guppy_garden::lineage::{Strain, TailForm};
use rand::{SeedableRng, rngs::StdRng};

#[test]
fn aqua_paradise_stock_can_be_crossed_and_restored_with_its_pedigree() {
    use Strain::{GoldenLace, IridescentBlue, OrangeSnakeskin, SnowWhite};
    let mut room = BreedingRoom::default();
    let mut rng = StdRng::seed_from_u64(431);
    for (dam, sire) in [(GoldenLace, OrangeSnakeskin), (IridescentBlue, SnowWhite)] {
        for (strain, sex) in [(dam, Sex::Dam), (sire, Sex::Sire)] {
            assert!(Strain::ALL.contains(&strain) && strain.is_video_line());
            let id = room.introduce(Origin::Stock(strain), sex);
            room.select(id).unwrap();
        }
        room.cross_with_count(12, &mut rng).unwrap();
    }
    let restored: BreedingRoom = serde_json::from_str(&serde_json::to_string(&room).unwrap()).unwrap();
    assert!(restored.valid());
    assert_eq!(restored.broods.len(), 2);
    assert_eq!(restored.broods[1].count, 12);
}

#[test]
fn gulfstream_daughter_can_start_a_branch_with_marlboro_and_be_traced_to_both_grandparents() {
    let mut room = BreedingRoom::default();
    let mut rng = StdRng::seed_from_u64(74);
    let first_pair = room.family().pair;
    let first = room.cross(&mut rng).unwrap();
    let daughter = room.broods[first]
        .ids()
        .find(|id| room.fish(*id).unwrap().sex == Sex::Dam)
        .unwrap();
    room.select(daughter).unwrap();
    let branch = room.branch("Дочери Лагуны").unwrap();
    let marlboro = room.introduce(Origin::Stock(Strain::Marlboro), Sex::Sire);
    room.select(marlboro).unwrap();
    let next = room.cross(&mut rng).unwrap();
    let restored: BreedingRoom =
        serde_json::from_str(&serde_json::to_string(&room).unwrap()).unwrap();
    assert!(restored.valid());
    assert_eq!(restored.active, branch);
    assert_eq!(restored.families[0].pair, [daughter, first_pair[1]]);
    assert_eq!(restored.broods[next].dam, daughter);
    assert_eq!(restored.broods[next].father, Parentage::Known(marlboro));
    assert_eq!(
        restored.birth(daughter).unwrap().father,
        Parentage::Known(first_pair[1])
    );
    assert_eq!(restored.birth(daughter).unwrap().dam, first_pair[0]);
    assert_eq!(
        restored
            .fish(restored.broods[next].first)
            .unwrap()
            .generation,
        Some(2)
    );
}

#[test]
fn stored_mating_follows_the_dam_and_preserves_the_candidate_group() {
    let mut room = BreedingRoom::default();
    let mut rng = StdRng::seed_from_u64(43);
    let other = room.introduce(Origin::Stock(Strain::Marlboro), Sex::Sire);
    assert!(room.set_group(room.family().pair[1]).is_err());
    room.set_group(other).unwrap();
    let first = room.cross(&mut rng).unwrap();
    let original = room.broods[first].father;
    assert!(matches!(original, Parentage::Candidates(_)));
    let new_male = room.introduce(Origin::Stock(Strain::Flamenco), Sex::Sire);
    room.select(new_male).unwrap();
    room.set_stored().unwrap();
    let second = room.cross(&mut rng).unwrap();
    assert_eq!(room.broods[second].father, original);
    assert!(room.valid());
    let other_dam = room.introduce(Origin::Stock(Strain::PearlGold), Sex::Dam);
    room.select(other_dam).unwrap();
    assert!(room.set_stored().is_err());
}

#[test]
fn unknown_father_is_not_replaced_by_a_male_visible_in_the_tank() {
    let mut room = BreedingRoom::default();
    room.open_study(Study::Colombia);
    let mut rng = StdRng::seed_from_u64(37);
    let first = room.cross(&mut rng).unwrap();
    assert_eq!(room.broods[first].father, Parentage::Unrecorded);
    assert!(
        room.broods[first]
            .ids()
            .all(|id| room.fish(id).unwrap().generation.is_none())
    );
    room.set_stored().unwrap();
    let second = room.cross(&mut rng).unwrap();
    assert_eq!(room.broods[second].father, Parentage::Unrecorded);
    assert!(room.valid());
}

#[test]
fn form_pairs_and_all_studies_share_one_collection_and_tampered_ancestry_is_rejected() {
    let mut room = BreedingRoom::default();
    for &study in Study::ALL {
        room.open_study(study);
        assert!(room.valid(), "{study:?}");
    }
    let mut rng = StdRng::seed_from_u64(42);
    room.open_study(Study::Standards);
    for sex in [Sex::Dam, Sex::Sire] {
        let id = room.introduce(Origin::Form(TailForm::DoubleSword), sex);
        room.select(id).unwrap();
    }
    let brood = room.cross(&mut rng).unwrap();
    assert!(room.broods[brood].ids().all(|id| {
        let f = room.fish(id).unwrap();
        f.look().tail_form == TailForm::DoubleSword
    }));
    assert!(room.valid());
    room.broods[brood].dam = room.broods[brood].first;
    assert!(!room.valid());
}

#[test]
fn branches_remember_their_original_pair_and_rotation_moves_only_males() {
    let mut room = BreedingRoom::default();
    let initial = room.family().pair;
    room.branch("Резерв").unwrap();
    let other = room.introduce(Origin::Stock(Strain::Marlboro), Sex::Sire);
    room.select(other).unwrap();
    assert_eq!(room.family().starting_pair, initial);
    room.open_study(Study::Rotation);
    let a = room.active;
    let pairs = [0, 1, 2].map(|n| room.families[a + n].pair);
    room.rotate_sires().unwrap();
    for (i, source) in [2, 0, 1].into_iter().enumerate() {
        assert_eq!(room.families[a + i].pair, [pairs[i][0], pairs[source][1]]);
        assert_eq!(room.families[a + i].starting_pair, pairs[i]);
    }
    assert!(room.valid());
}

#[test]
fn a_previous_visual_revision_can_resume_with_its_own_inherited_colours_and_proportions() {
    let room = BreedingRoom::default();
    let mut old = serde_json::to_value(&room).unwrap();
    let genome = &mut old["stock"][1]["genome"];
    assert!(genome["selection"].get("fin_details").is_none());
    genome["selection"]["length"] = serde_json::json!([80, 80]);
    genome["selection"]["body"] = serde_json::json!([[204, 196, 119], [204, 196, 119]]);
    let mut restored: BreedingRoom = serde_json::from_value(old.clone()).unwrap();
    assert!(restored.valid());
    restored.cross(&mut StdRng::seed_from_u64(91)).unwrap();
    assert!(restored.valid());
    old["stock"][1]["genome"]["blond"] = serde_json::json!([1, 1]);
    assert!(!serde_json::from_value::<BreedingRoom>(old).unwrap().valid());
}

#[test]
fn video_founders_in_the_catalogue_and_editor_breed_recombinant_grandchildren() {
    use guppy_garden::lineage::{
        BOLD_RAYS, DARK_RIM, FIN_SPOTS, FINE_LACE, GenotypeSpec, HALF_BLACK,
    };
    use std::collections::BTreeSet;

    let mut room = BreedingRoom::default();
    let mut rng = StdRng::seed_from_u64(4144);
    let mut parents = [0; 2];
    for (strain, marks, dam_reach, sire_reach, sire_opening) in [
        (Strain::CobaltSail, FINE_LACE | DARK_RIM, 45, 62, 159),
        (Strain::ShortfinTangerine, 0, 27, 36, 74),
        (Strain::ScarletFan, HALF_BLACK, 53, 53, 164),
        (Strain::SpottedTurquoise, FIN_SPOTS | DARK_RIM, 47, 52, 158),
        (Strain::AmberDorsalZebra, BOLD_RAYS, 44, 44, 150),
    ] {
        assert!(Strain::ALL.contains(&strain) && strain.is_video_line());
        let [dam, sire] = [Sex::Dam, Sex::Sire].map(|sex| {
            let id = room.introduce(Origin::Stock(strain), sex);
            let fish = room.fish(id).unwrap();
            assert_eq!(
                fish.genome,
                GenotypeSpec::from_strain(strain, sex).build().unwrap()
            );
            assert_eq!(fish.genome.background_formula(), "?? ?? ?? ??");
            assert_eq!(fish.look().ornaments, marks);
            if (strain, sex) == (Strain::CobaltSail, Sex::Dam)
                || (strain, sex) == (Strain::AmberDorsalZebra, Sex::Sire)
            {
                parents[sex.slot()] = id;
            }
            fish.look()
        });
        assert!(
            dam.body_depth_pct > sire.body_depth_pct
                && dam.dorsal_height_pct < sire.dorsal_height_pct
        );
        // The Scarlet and Amber males spread their broad fans sideways.
        // The axial reach alone can equal the female's shorter, narrower fan.
        assert_eq!((dam.tail_length, sire.tail_length, sire.tail_angle),
            (dam_reach, sire_reach, sire_opening), "{strain:?}");
        assert!(dam.tail_angle < sire.tail_angle && dam.fin != sire.fin, "{strain:?}");
        if strain == Strain::CobaltSail {
            assert!(sire.dorsal_height_pct >= 45 && sire.dorsal_length_pct >= 50);
        }
    }
    for parent in parents {
        room.select(parent).unwrap();
    }
    let f1 = room.cross_with_count(24, &mut rng).unwrap();
    let mut siblings = [0; 2];
    for id in room.broods[f1].ids() {
        let fish = room.fish(id).unwrap();
        assert_eq!(fish.look().ornaments, FINE_LACE | DARK_RIM | BOLD_RAYS);
        assert!(fish.look().dorsal.is_some());
        siblings[fish.sex.slot()] = id;
    }
    for parent in siblings {
        room.select(parent).unwrap();
    }
    let f2 = room.cross_with_count(120, &mut rng).unwrap();
    let mut combinations = BTreeSet::new();
    let mut dorsal_colours = BTreeSet::new();
    for id in room.broods[f2].ids() {
        let fish = room.fish(id).unwrap();
        combinations.insert(fish.look().ornaments);
        dorsal_colours.insert(fish.look().dorsal);
    }
    assert!(combinations.contains(&(BOLD_RAYS | DARK_RIM)) && combinations.contains(&FINE_LACE));
    assert!(dorsal_colours.contains(&None) && dorsal_colours.len() > 2);
    let first_child = room.broods[f1].first as usize - 1;
    let mut saved = serde_json::to_value(room).unwrap();
    assert!(
        serde_json::from_value::<BreedingRoom>(saved.clone())
            .unwrap()
            .valid()
    );
    saved["stock"][first_child]["genome"]["selection"]["fin_details"]["markings"][0] =
        serde_json::json!([0, 0]);
    assert!(
        !serde_json::from_value::<BreedingRoom>(saved)
            .unwrap()
            .valid()
    );
}

#[test]
fn moscow_collection_pairs_breed_and_retain_their_marks_after_reloading() {
    use guppy_garden::lineage::{ALBINO, HALF_BLACK, KOI_CAP};
    use Strain::*;
    let mut room = BreedingRoom::default();
    let mut rng = StdRng::seed_from_u64(2023);
    for (strain, expected) in [
        (MoscowAlbino, ALBINO),
        (BerlinHalfBlackRed, HALF_BLACK),
        (Malachite, guppy_garden::lineage::DARK_RIM),
        (SkyRedAlbino, ALBINO),
        (PlatinumAlbino, ALBINO),
        (RedLace, guppy_garden::lineage::FINE_LACE),
        (RedMoscow, 0),
        (RedKoiAlbino, KOI_CAP | ALBINO),
        (RedKoiBlond, KOI_CAP),
    ] {
        assert!(Strain::ALL.contains(&strain));
        for sex in [Sex::Dam, Sex::Sire] {
            let id = room.introduce(Origin::Stock(strain), sex);
            room.select(id).unwrap();
        }
        let index = room.cross_with_count(8, &mut rng).unwrap();
        for id in room.broods[index].ids() {
            let fish = room.fish(id).unwrap();
            let look = fish.look();
            let tracked = HALF_BLACK | ALBINO | KOI_CAP | guppy_garden::lineage::DARK_RIM | guppy_garden::lineage::FINE_LACE;
            assert_eq!(look.ornaments & tracked, expected, "{strain:?}");
            assert_eq!(look.blond, strain == RedKoiBlond);
            if strain == BerlinHalfBlackRed {
                assert_eq!(look.half_black_strength, if fish.sex == Sex::Dam { 51 } else { 255 });
            }
        }
    }
    let restored: BreedingRoom = serde_json::from_str(&serde_json::to_string(&room).unwrap()).unwrap();
    assert!(restored.valid());
}

#[test]
fn ribbon_and_swallow_traits_survive_a_cross_and_save_reload() {
    use guppy_garden::lineage::{ALBINO, Genome, MOSAIC, RIBBON, SWALLOW};
    let mut room = BreedingRoom::default();
    let mut rng = StdRng::seed_from_u64(12);
    for (strain, sex, extension) in [
        (Strain::RibbonMosaic, Sex::Dam, RIBBON),
        (Strain::SwallowMosaic, Sex::Sire, SWALLOW),
    ] {
        let id = room.introduce(Origin::Stock(strain), sex);
        room.select(id).unwrap();
        assert_eq!(room.fish(id).unwrap().look().ornaments, MOSAIC | extension);
    }
    let brood = room.cross_with_count(8, &mut rng).unwrap();
    let loaded: BreedingRoom = serde_json::from_str(&serde_json::to_string(&room).unwrap()).unwrap();
    assert!(loaded.valid());
    for id in loaded.broods[brood].ids() {
        assert_eq!(loaded.fish(id).unwrap().look().ornaments, MOSAIC | RIBBON | SWALLOW);
    }
    assert_eq!(Genome::founder(Strain::AlbinoMosaic, Sex::Sire).appearance(Sex::Sire).ornaments, ALBINO | MOSAIC);
}

#[test]
fn vienna_caudal_accent_survives_crossing_and_reloading() {
    let mut room = BreedingRoom::default();
    let mut rng = StdRng::seed_from_u64(13);
    for (strain, sex) in [(Strain::ViennaEmerald, Sex::Dam), (Strain::DragonHead, Sex::Sire)] {
        let id = room.introduce(Origin::Stock(strain), sex);
        assert_eq!(room.fish(id).unwrap().look().fin_accent.is_some(), strain == Strain::ViennaEmerald);
        room.select(id).unwrap();
    }
    let brood = room.cross_with_count(24, &mut rng).unwrap();
    let restored: BreedingRoom = serde_json::from_str(&serde_json::to_string(&room).unwrap()).unwrap();
    assert!(restored.valid());
    for id in restored.broods[brood].ids() {
        let fish = restored.fish(id).unwrap();
        assert!(fish.look().fin_accent.is_some());
        assert_eq!(fish.look(), room.fish(id).unwrap().look());
    }
}

#[test]
fn red_endler_and_translucent_koi_pass_visible_traits_through_a_saved_cross() {
    use guppy_garden::lineage::{RED_FLANK, RIBBON, SHEER_BODY};
    let mut room = BreedingRoom::default();
    let mut rng = StdRng::seed_from_u64(15);
    for (sex, stock) in [(Sex::Dam, Strain::GlassShortKoiRibbon), (Sex::Sire, Strain::RedEndler)] {
        let id = room.introduce(Origin::Stock(stock), sex);
        room.select(id).unwrap();
    }
    let brood = room.cross_with_count(24, &mut rng).unwrap();
    let saved = serde_json::to_string(&room).unwrap();
    let restored: BreedingRoom = serde_json::from_str(&saved).unwrap();
    assert!(restored.valid());
    for id in restored.broods[brood].ids() {
        let fish = restored.fish(id).unwrap();
        let marks = fish.look().ornaments;
        assert_eq!(marks & (SHEER_BODY | RIBBON), SHEER_BODY | RIBBON);
        assert_eq!(marks & RED_FLANK != 0, fish.sex == Sex::Sire);
    }
}
