use super::*;
use guppy_garden::{
    Sex::{Dam, Sire},
    lineage::{Genome, Strain},
};
use rand::SeedableRng;

#[test]
fn workshop_cross1_square_separates_f2_from_red_rose_backcross() {
    let mut rng = rand::rngs::SmallRng::seed_from_u64(19);
    let rose = Genome::founder(Strain::WorkshopHalfBlackRedRose, Dam);
    let silverado = Genome::founder(Strain::WorkshopSilveradoRed, Sire);
    let daughter = Genome::offspring(rose, silverado, Dam, &mut rng);
    let son = Genome::offspring(rose, silverado, Sire, &mut rng);
    let f2 = Square::cross(Marker::WorkshopCross1, daughter.genotype(), son.genotype()).unwrap();
    assert_eq!(f2.total, 4);
    assert_eq!(f2.distribution.genotypes[&(Group::Sons, "X(Hb) / Y(Sr)".into())], 1);
    assert_eq!(f2.distribution.genotypes[&(Group::Sons, "X(+) / Y(Sr)".into())], 1);
    assert_eq!(f2.distribution.genotypes[&(Group::Daughters, "X(Hb) / X(Hb)".into())], 1);
    assert_eq!(f2.distribution.genotypes[&(Group::Daughters, "X(+) / X(Hb)".into())], 1);
    let f2_sire = Genome::offspring(daughter, son, Sire, &mut rng);
    let bc = Square::cross(Marker::WorkshopCross1, rose.genotype(), f2_sire.genotype()).unwrap();
    assert_eq!(bc.distribution.genotypes[&(Group::Sons, "X(Hb) / Y(Sr)".into())], 2);
}

fn parents() -> (GenotypeSpec, GenotypeSpec) {
    (
        Genome::founder(Strain::Wild, Dam).genotype(),
        Genome::founder(Strain::Wild, Sire).genotype(),
    )
}

#[test]
fn asian_blau_square_matches_all_three_video_crosses() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    for (dam, sire, expected) in [
        (Strain::BlueGrass, Strain::BlueGrass, [1, 2, 1]),
        (Strain::RedGrass, Strain::BlueGrass, [2, 2, 0]),
        (Strain::SmoothBlue, Strain::RedGrass, [0, 4, 0]),
    ] {
        let square = Square::cross(
            Marker::AsianBlau,
            GenotypeSpec::from_strain(dam, Dam),
            GenotypeSpec::from_strain(sire, Sire),
        )
        .unwrap();
        assert_eq!(square.total, 4);
        for ((genotype, phenotype), weight) in [
            ("RR", "Красная трава"),
            ("Rr", "Голубая трава"),
            ("rr", "Гладкая синяя"),
        ]
        .into_iter()
        .zip(expected)
        {
            let count = |classes: &BTreeMap<(Group, String), u32>, key: &str| {
                classes.get(&(Group::All, key.to_owned())).copied().unwrap_or_default()
            };
            assert_eq!(count(&square.distribution.genotypes, genotype), weight);
            assert_eq!(count(&square.distribution.phenotypes, phenotype), weight);
        }
    }
}

#[test]
fn grass_square_accounts_for_the_fathers_x_in_a_mixed_line_cross() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let square = Square::cross(
        Marker::AsianBlau,
        GenotypeSpec::from_strain(Strain::Wild, Dam),
        GenotypeSpec::from_strain(Strain::BlueGrass, Sire),
    )
    .unwrap();
    assert_eq!(square.total, 16);
    assert_eq!(square.distribution.genotypes[&(Group::All, "Rr".into())], 8);
    assert_eq!(square.distribution.phenotypes[&(Group::All, "Голубая трава".into())], 4);
    assert_eq!(square.distribution.phenotypes[&(Group::All, "Красная трава".into())], 4);
    assert_eq!(square.distribution.phenotypes[&(Group::All, "Без фактора Gra".into())], 8);
}

#[test]
fn blond_carriers_give_one_two_one_genotypes_and_three_one_visible_classes() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let (mut a, mut b) = parents();
    a.blond = [true, false];
    b.blond = [false, true];
    let square = Square::cross(Marker::Blond, a, b).expect("known alleles");
    assert_eq!(square.total, 4);
    for (key, n) in [("+/+", 1), ("+/b", 2), ("b/b", 1)] {
        assert_eq!(
            square.distribution.genotypes.get(&(Group::All, key.into())),
            Some(&n)
        );
    }
    assert_eq!(
        square
            .distribution
            .phenotypes
            .get(&(Group::All, "Без blond".into())),
        Some(&3)
    );
    assert_eq!(
        square
            .distribution
            .phenotypes
            .get(&(Group::All, "Светлый blond".into())),
        Some(&1)
    );
    a.blond = [true, true];
    b.blond = [true, true];
    let fixed = Square::cross(Marker::Blond, a, b).unwrap();
    assert_eq!(fixed.distribution.genotypes.len(), 1);
    assert_eq!(fixed.distribution.genotypes[&(Group::All, "b/b".into())], 4);
}

#[test]
fn a_dihybrid_square_preserves_independent_segregation_and_unknowns_stay_unknown() {
    let (mut a, mut b) = parents();
    a.background = [[None; 2]; 4];
    b.background = [[None; 2]; 4];
    assert!(Square::cross(Marker::G, a, b).is_err());
    a.background = b.background.map(|_| [Some(false), Some(false)]);
    a.background[1] = [Some(false), Some(true)];
    a.background[2] = [Some(false), Some(true)];
    b.background = a.background;
    let square = Square::cross(Marker::GE, a, b).unwrap();
    assert_eq!(square.total, 16);
    assert_eq!(square.distribution.genotypes.len(), 9);
    assert_eq!(
        square.distribution.genotypes[&(Group::All, "Gg Ee".into())],
        4
    );
    assert_eq!(
        square.distribution.genotypes[&(Group::All, "gg ee".into())],
        1
    );
    a.background[0][1] = None;
    assert!(Square::cross(Marker::M, a, b).is_err());
    assert!(Square::cross(Marker::GE, a, b).is_ok());
}

#[test]
fn recombinant_paternal_var_gametes_are_weighted_in_each_sex() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let (a, mut b) = parents();
    b.var = [true, false];
    let square = Square::cross(Marker::Var, a, b).unwrap();
    assert_eq!(square.total, 4000);
    assert_eq!(
        square.distribution.phenotypes[&(Group::Daughters, "Пёстрый хвост".into())],
        1962
    );
    assert_eq!(
        square.distribution.phenotypes[&(Group::Sons, "Пёстрый хвост".into())],
        38
    );
}

#[test]
fn background_x_is_autosomal_and_named_backgrounds_require_all_four_loci() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let mother = GenotypeSpec::from_strain(Strain::BackgroundClear, Dam);
    let father = GenotypeSpec::from_strain(Strain::BackgroundClear, Sire);
    for (marker, pair) in [
        (Marker::M, "mm"),
        (Marker::G, "gg"),
        (Marker::E, "ee"),
        (Marker::X, "xx"),
    ] {
        let square = Square::cross(marker, mother, father).unwrap();
        assert_eq!(square.distribution.genotypes[&(Group::All, pair.into())], 4);
        assert_eq!(
            square.distribution.phenotypes[&(Group::All, "Прозрачный".into())],
            4
        );
    }
    let mut unknown = mother;
    unknown.background[0][0] = None;
    let square = Square::cross(Marker::X, unknown, father).unwrap();
    assert_eq!(square.distribution.genotypes[&(Group::All, "xx".into())], 4);
    assert_eq!(
        square.distribution.phenotypes[&(Group::All, "Полный фон не определён".into())],
        4
    );
}

#[test]
fn daughters_pass_malinka_to_sons_and_blond_can_mask_the_paternal_y_spot() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let (mut a, mut b) = parents();
    a.malinka = [true, false];
    b.malinka = [true, false];
    let x = Square::cross(Marker::Malinka, a, b).unwrap();
    assert_eq!(
        x.distribution.phenotypes[&(Group::Sons, "Есть малинка".into())],
        1
    );
    assert_eq!(
        x.distribution.phenotypes[&(Group::Daughters, "Без малинки".into())],
        2
    );
    a.blond = [true, true];
    b.blond = [true, false];
    b.maculatus = true;
    let y = Square::cross(Marker::Maculatus, a, b).unwrap();
    assert_eq!(y.total, 8);
    assert_eq!(
        y.distribution.phenotypes[&(Group::Sons, "Пятно видно".into())],
        2
    );
    assert_eq!(
        y.distribution.phenotypes[&(Group::Sons, "Пятно скрыто фоном blond".into())],
        2
    );
    assert_eq!(
        y.distribution.phenotypes[&(Group::Daughters, "Без пятна".into())],
        4
    );
}
