use guppy_garden::{
    Sex,
    lineage::{Genome, Strain, TailForm, ZekeLine},
};

#[test]
fn filmed_dams_keep_their_compact_caudal_relative_to_the_trunk() {
    for (stock, range) in [
        (Strain::MoscowAlbino, 19..=27),
        (Strain::FullRedAlbino, 30..=39),
        (Strain::RedMoscow, 28..=39),
        (Strain::HalfBlackWhite, 23..=32),
        (Strain::RedLace, 19..=28),
    ] {
        let dam = Genome::founder(stock, Sex::Dam).appearance(Sex::Dam);
        assert!(range.contains(&dam.tail_length), "{stock:?}: {}", dam.tail_length);
    }
}

#[test]
fn photographed_males_open_a_rounded_membrane_behind_the_peduncle() {
    for stock in [
        Strain::BlueCobra,
        Strain::Zeke(ZekeLine::RedDragon),
        Strain::BlueDragon,
        Strain::Zeke(ZekeLine::HalfBlackRedRose),
    ] {
        let sire = Genome::founder(stock, Sex::Sire).appearance(Sex::Sire);
        assert_eq!(sire.tail_form, TailForm::Fan, "{stock:?}");
        assert!(sire.tail_angle >= 130, "{stock:?}: {}", sire.tail_angle);
        assert_eq!(sire.fin_folds.open_caudal, 2, "{stock:?}");
        let dam = Genome::founder(stock, Sex::Dam).appearance(Sex::Dam);
        assert_eq!(dam.fin_folds.open_caudal, 0, "{stock:?}");
    }
}

#[test]
fn short_koi_male_retains_the_deep_body_of_the_labelled_atlas_photo() {
    let sire = Genome::founder(Strain::ShortKoi, Sex::Sire).appearance(Sex::Sire);
    assert!((35..=43).contains(&sire.body_depth_pct), "{}", sire.body_depth_pct);
    let dam = Genome::founder(Strain::ShortKoi, Sex::Dam).appearance(Sex::Dam);
    assert_eq!(dam.body_depth_pct, 34);
    assert!(sire.dorsal_length_pct > 44);
    assert!(sire.tail_angle > 110);
}

#[test]
fn filmed_dumbo_mosaic_dam_has_a_short_rounded_fan_and_tall_dorsal() {
    let look = Genome::founder(Strain::DumboMosaic, Sex::Dam).appearance(Sex::Dam);
    assert_eq!(look.tail_form, TailForm::Fan);
    assert!((22..=31).contains(&look.tail_length));
    assert!(look.dorsal_height_pct >= 30 && look.dorsal_length_pct >= 38);
}

#[test]
fn narrow_blue_scissors_keep_two_short_swords() {
    let look = Genome::founder(Strain::BlueScissortail, Sex::Sire).appearance(Sex::Sire);
    assert_eq!(look.tail_form, TailForm::DoubleSword);
    assert!((36..=44).contains(&look.tail_length), "{}", look.tail_length);
}

#[test]
fn moscow_blue_trunk_depth_follows_each_inherited_male_body_copy() {
    let sire = Genome::founder(Strain::MoscowBlue, Sex::Sire);
    let mut saved = serde_json::to_value(sire).unwrap();
    saved["selection"]["body"][1] = serde_json::Value::Null;
    let mixed = serde_json::from_value(saved.clone()).unwrap();
    saved["selection"]["body"][0] = serde_json::Value::Null;
    let plain = serde_json::from_value(saved).unwrap();
    let depth = |g: Genome, sex| g.appearance(sex).body_depth_pct;
    assert!((30..=33).contains(&depth(sire, Sex::Sire)));
    assert_eq!(depth(sire, Sex::Sire), depth(mixed, Sex::Sire) + 4);
    assert_eq!(depth(mixed, Sex::Sire), depth(plain, Sex::Sire) + 4);
    assert_eq!(depth(sire, Sex::Dam), depth(plain, Sex::Dam));
}

#[test]
fn the_female_ms43_dorsal_clears_the_back_and_the_glass_belly_sail_extends_aft() {
    let dam = |stock| Genome::founder(stock, Sex::Dam).appearance(Sex::Dam);
    assert!(dam(Strain::DarkBlueRibbon).dorsal_height_pct >= 35);
    assert!(dam(Strain::Zeke(ZekeLine::GlassBellyTigerKing)).dorsal_length_pct >= 36);
}

#[test]
fn a_saved_outcross_expresses_the_inherited_share_of_the_lower_ray_length() {
    use rand::{SeedableRng, rngs::StdRng};
    let dam = Genome::founder(Strain::Wild, Sex::Dam);
    let sire = Genome::founder(Strain::RibbonMosaic, Sex::Sire);
    let child = Genome::offspring(dam, sire, Sex::Sire, &mut StdRng::seed_from_u64(8));
    let save = serde_json::to_string(&child).unwrap();
    let restored: Genome = serde_json::from_str(&save).unwrap();
    assert!(restored.possible_child(dam, sire, Sex::Sire));
    assert_eq!(sire.appearance(Sex::Sire).lower_ribbon_pct, [83, 58]);
    assert_eq!(restored.appearance(Sex::Sire).lower_ribbon_pct, [42, 29]);
    assert_eq!(restored.appearance(Sex::Dam).lower_ribbon_pct, [0, 0]);
    let ear = Genome::founder(Strain::Zeke(ZekeLine::DumboFullGold), Sex::Sire);
    assert_eq!(ear.appearance(Sex::Sire).narrow_dumbo_copies, 2);
    assert_eq!(ear.appearance(Sex::Dam).narrow_dumbo_copies, 0);
}
