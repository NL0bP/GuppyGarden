use guppy_garden::{
    Sex::{Dam, Sire},
    lineage::{Genome, Strain},
};
use rand::{SeedableRng, rngs::StdRng};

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
