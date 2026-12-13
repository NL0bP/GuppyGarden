use guppy_garden::{
    Sex::{Dam, Sire},
    lineage::{Genome, Strain},
    localization::{Language, with_language},
};
use rand::{SeedableRng, rngs::StdRng};

#[test]
fn marlboro_colour_description_follows_pigment_coverage() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let mut fish = Genome::founder(Strain::Marlboro, Sire).genotype();
    fish.background = [[Some(false); 2]; 4];
    let saturated = fish.build().unwrap().appearance(Sire);
    fish.background = [
        [Some(true); 2],
        [Some(true); 2],
        [Some(false); 2],
        [Some(true); 2],
    ];
    let faded = fish.build().unwrap().appearance(Sire);

    assert_eq!(saturated.body, faded.body);
    assert_eq!(saturated.fin, faded.fin);
    assert_eq!(saturated.tail_colour_label(), "красный");
    assert_eq!(faded.tail_colour_label(), "розовый");
    assert!(saturated
        .description()
        .contains("серебристый корпус, красный хвост"));
    assert!(faded
        .description()
        .contains("жемчужно-белый корпус, розовый хвост"));
    with_language(Language::English, || {
        assert_eq!(faded.tail_colour_label(), "pink");
    });
}

#[test]
fn colour_description_applies_pigment_coverage_to_accents_and_the_dorsal_fin() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let mut fish = Genome::founder(Strain::Marlboro, Sire).genotype();
    fish.background = [
        [Some(true); 2],
        [Some(true); 2],
        [Some(false); 2],
        [Some(true); 2],
    ];
    let mut look = fish.build().unwrap().appearance(Sire);
    look.body_accent = Some(look.fin);
    look.fin_accent = Some(look.fin);
    look.dorsal = Some(look.fin);

    let description = look.description();
    assert!(description.contains("Дополнительный цвет хвоста — розовый"));
    assert!(description.contains("Отлив на боку — розовый"));
    assert!(description.contains("Спинной плавник — розовый"));
    assert_eq!(look.dorsal_pigment(), Some(look.fin));
}

#[test]
fn neutral_background_and_blue_grass_keep_their_colour_labels() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let grey = Genome::founder(Strain::BackgroundGrey, Sire).appearance(Sire);
    assert_eq!(grey.body_colour_label(), "серый");

    let grass = Genome::founder(Strain::BlueGrass, Sire).appearance(Sire);
    assert_eq!(grass.tail_colour_label(), "серебристо-голубой");
    assert!(grass.description().contains("серебристо-голубой хвост"));
}

#[test]
fn grass_fin_labels_follow_an_active_pigment_profile() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let founder = Genome::founder(Strain::RedGrass, Sire);
    assert_eq!(founder.appearance(Sire).tail_colour_label(), "медно-красный");

    let mut fish = founder.genotype();
    fish.background = [[Some(true); 2]; 4];
    let faded = fish.build().unwrap().appearance(Sire);
    assert_eq!(faded.tail_colour_label(), "жемчужно-белый");
    assert!(faded.description().contains("Спинной плавник — жемчужно-белый"));
}

#[test]
fn photographed_males_keep_distinct_flank_and_fin_colours_in_the_archive_cross() {
    let flamenco = Genome::founder(Strain::Flamenco, Sire);
    let green = Genome::founder(Strain::GreenDelta, Sire);
    let dancer = flamenco.appearance(Sire);
    let delta = green.appearance(Sire);
    assert!(dancer.body[2] > dancer.body[0] && dancer.fin[0] > dancer.fin[1] + 30);
    assert!(delta.fin[2] > delta.fin[0] + 30 && delta.fin[2].abs_diff(delta.fin[1]) < 22);
    assert!(delta.dorsal.unwrap()[1] < delta.fin[1]);

    let dam = Genome::founder(Strain::GreenDelta, Dam);
    let child = Genome::offspring(dam, flamenco, Sire, &mut StdRng::seed_from_u64(481));
    assert!(child.possible_child(dam, flamenco, Sire));
    let look = child.appearance(Sire);
    assert_eq!(dancer.line_pigments.fine_streaks, 255);
    assert_eq!(delta.line_pigments.fine_streaks, 0);
    assert_eq!(look.line_pigments.fine_streaks, 128);
    let restored: Genome = serde_json::from_slice(&serde_json::to_vec(&child).unwrap()).unwrap();
    assert_eq!(look, restored.appearance(Sire));
}

#[test]
fn fish_ua_dumbo_dragon_sire_has_a_cool_flank_and_web_with_a_warm_rim() {
    use guppy_garden::lineage::ZekeLine;
    let stock = Strain::Zeke(ZekeLine::DumboRedDragon);
    let founder = Genome::founder(stock, Sire);
    let sire = founder.appearance(Sire);
    assert!(sire.body[2] > sire.body[0] + 25, "{:?}", sire.body);
    assert!(sire.fin[1] > sire.fin[0] && sire.fin[2] > sire.fin[0]);
    let rim = sire.fin_accent.expect("red margin");
    assert!(rim[0] > rim[2] + 40);
    let ear = sire.pectoral.expect("separate blue pectoral");
    assert!(ear[2] > ear[0] + 30);
    assert_ne!(founder.appearance(Dam).body, sire.body);
}

#[test]
fn juvenile_fin_colour_follows_the_inherited_workshop_copy() {
    let mother = Genome::founder(Strain::WorkshopAlbinoRedRose, Dam);
    let father = Genome::founder(Strain::Wild, Sire);
    assert_eq!(mother.appearance(Dam).line_pigments.juvenile_caudal, Some(([246, 165, 70], 255)));
    let offspring = Genome::offspring(mother, father, Dam, &mut StdRng::seed_from_u64(89));
    assert_eq!(offspring.appearance(Dam).line_pigments.juvenile_caudal, Some(([246, 165, 70], 128)));
    assert_eq!(father.appearance(Sire).line_pigments.juvenile_caudal, None);
}

#[test]
fn grey_pearl_and_carnation_keep_the_light_field_behind_their_dark_patterns() {
    let pearl = Genome::founder(Strain::PearlGrey, Sire).appearance(Sire);
    assert!(pearl.fin[0] > 145 && pearl.fin[1] > pearl.fin[2] + 25);
    let carnation = Genome::founder(Strain::Carnation, Sire).appearance(Sire);
    assert!(carnation.fin.iter().all(|&channel| channel > 170));
    assert!(carnation.dorsal.unwrap().iter().all(|&channel| channel > 150));
}

#[test]
fn dat_and_workshop_dams_keep_their_own_pigment_expression() {
    let sire = Genome::founder(Strain::PastelRibbon, Sire).appearance(Sire);
    let dam = Genome::founder(Strain::PastelRibbon, Dam).appearance(Dam);
    assert!(sire.half_black_strength < dam.half_black_strength && sire.half_black_strength > 128);
    let moscow = Genome::founder(Strain::MoscowBlue, Sire).appearance(Sire);
    assert!(moscow.body[0] < 55 && moscow.body[1] < 72 && moscow.body[2] > moscow.body[1]);
    let dragon = Genome::founder(Strain::WorkshopDragonImport, Dam).appearance(Dam);
    assert!(dragon.fin.iter().all(|&c| c < 98) && dragon.body[0] > dragon.body[2]);
}
