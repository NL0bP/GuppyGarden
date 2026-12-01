use crate::lineage::appearance::GRASS_CAUDAL;
use crate::{
    Sex,
    lineage::{GrassColour, Pair, TailForm},
};

// Each old genome already records separate caudal and dorsal stock copies.
// Apply each copy's effect to the expressed measurements, including in an
// outcross. The measurements themselves remain editable, heritable alleles.
pub(in crate::lineage) fn outline(
    inherited: TailForm,
    edge: i8,
    copy: [u8; 3],
    sex: Sex,
) -> (TailForm, i8) {
    let form = match (inherited, copy, sex) {
        // The archive identifies the males on Gulfstream 4 and Flamenco 017.
        // Both have a rounded trailing membrane. A different inherited fin
        // form or explicitly selected edge remains selectable in crosses.
        (TailForm::Triangle, [199, 81, 56] | [228, 128, 52], Sex::Sire) => TailForm::Fan,
        _ => super::zeke::fin_form(inherited, copy, sex),
    };
    let edge = if form != inherited && edge == inherited.reference().2 {
        form.reference().2
    } else {
        edge
    };
    (form, edge)
}

fn caudal(copy: [u8; 3], sex: Sex, grass: Option<GrassColour>) -> (u16, i16) {
    use Sex::{Dam, Sire};
    // Scale axial reach (%), then adjust the angle between the outer rays (°).
    match (copy, sex) {
        // Dat MS4 at 2:29 and the Moscow pair at 10:05.
        ([246, 62, 22], Sire) => (76, 12),
        ([246, 62, 22], Dam) => (86, 13),
        // Moscow filigree at 0:55–1:00; Gulfstream photo 1, lower fish.
        ([242, 98, 45] | [253, 122, 31], Dam) => (59, 9),
        ([35, 62, 111], Dam) => (80, 21),
        // The named males in Gulfstream photo 4 and Flamenco photo 017.
        ([199, 81, 56], Sire) => (55, 0),
        ([228, 128, 52], Sire) => (52, 7),
        // BcnC5Hkjads at 2:19–2:21 and Fish Keeping Tips at 7:05.
        (GRASS_CAUDAL, Dam) if grass == Some(GrassColour::Blue) => (79, 38),
        // Dat MS45 at 23:09–23:15; Zeke's Blue Grass Ribbon at 13:02.
        ([98, 146, 192], Sire) => (86, 0),
        ([98, 146, 192], Dam) => (76, -9),
        // The large, deep-bodied fish in Zeke's paired koi images at
        // 10:26 and 10:30. Earlier saves contain the original palette copies.
        ([128, 32, 36], Dam) => (80, 25),
        ([167, 72, 25] | [141, 100, 54], Dam) => (83, 14),
        (_, Sire) => super::zeke::sire_caudal_proportions(copy),
        _ => (100, 0),
    }
}

fn dorsal(copy: [u8; 3], sex: Sex, grass: Option<GrassColour>) -> (u16, u16) {
    use Sex::{Dam, Sire};
    // Scale height above the back and total fore-aft extent independently.
    match (copy, sex) {
        // Dat MS1: the male's blue fin sweeps aft, clear of the two swords.
        ([148, 183, 225], Sire) => (64, 148),
        // MS4: a long red male membrane and a smaller upright female fan.
        ([232, 95, 57], Sire) => (100, 166),
        ([232, 95, 57], Dam) => (150, 100),
        ([228, 91, 48] | [244, 111, 32], Sire) => (74, 106),
        ([228, 91, 48] | [244, 111, 32], Dam) => (57, 65),
        ([35, 62, 111], Dam) => (125, 132),
        ([199, 81, 56], Sire) => (74, 146),
        ([228, 128, 52], Sire) => (70, 155),
        // The extended dark dorsal overlaps the caudal in Flamenco photo 018.
        ([55, 157, 107], Sire) => (73, 194),
        // C7 at 2:55 and 6:10 shows the same pale ray lowered and raised.
        (super::WORKSHOP_SADDLEBACK_DORSAL, Sire) => (88, 130),
        (GRASS_CAUDAL, Sire) if grass == Some(GrassColour::Blue) => (145, 100),
        (GRASS_CAUDAL, Dam) if grass == Some(GrassColour::Blue) => (165, 100),
        ([133, 175, 208], Sire) => (164, 135),
        ([133, 175, 208], Dam) => (100, 133),
        ([194, 46, 39] | [156, 109, 91], Dam) => (117, 105),
        ([179, 64, 15] | [213, 186, 83], Dam) => (115, 121),
        (_, Sire) => super::zeke::sire_dorsal_proportions(copy),
        _ => (100, 100),
    }
}

pub(in crate::lineage) fn expressed(
    sex: Sex,
    grass: Option<GrassColour>,
    form: TailForm,
    fins: Pair<[u8; 3]>,
    dorsals: Pair<Option<[u8; 3]>>,
    [length, angle, height, extent]: [u8; 4],
) -> [u8; 4] {
    // The four open fans in Arowanafishfarm's side photographs spread almost
    // to a semicircle. Only the males with an expressed fan use that opening.
    let tail = |copy: [u8; 3]| {
        if sex == Sex::Sire && form == TailForm::Fan {
            match copy {
                [218, 66, 40] => return (76, 68, 178),
                [97, 153, 223] => return (103, 55, 178),
                [160, 219, 202] => return (84, 60, 178),
                [211, 225, 212] => return (74, 58, 178),
                _ => {}
            }
        }
        let (reach, opening) = caudal(copy, sex, grass);
        (reach, opening, 120)
    };
    let (length_a, angle_a, limit_a) = tail(fins.0);
    let (length_b, angle_b, limit_b) = tail(fins.1);
    // Founders with a shared fin pigment record None for the separate dorsal.
    let (height_a, extent_a) = dorsal(dorsals.0.unwrap_or(fins.0), sex, grass);
    let (height_b, extent_b) = dorsal(dorsals.1.unwrap_or(fins.1), sex, grass);
    let scale = |value: u8, a: u16, b: u16| ((u16::from(value) * (a + b) + 100) / 200) as u8;
    [
        scale(length, length_a, length_b),
        ((2 * i16::from(angle) + angle_a + angle_b + 1) / 2).clamp(12, limit_a.max(limit_b)) as u8,
        scale(height, height_a, height_b),
        scale(extent, extent_a, extent_b),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lineage::{Appearance, BodyMeasure, Genome, Strain};
    use rand::{SeedableRng, rngs::StdRng};

    fn dimensions(look: Appearance) -> [u8; 4] {
        [
            look.tail_length,
            look.tail_angle,
            look.dorsal_height_pct,
            look.dorsal_length_pct,
        ]
    }

    #[test]
    fn side_view_stocks_keep_their_distinct_adult_fin_proportions() {
        use Sex::{Dam, Sire};
        use Strain::*;
        for (stock, sex, expected) in [
            (RedKoiAlbino, Sire, [40, 82, 17, 50]),
            (RedKoiAlbino, Dam, [34, 77, 18, 21]),
            (BlueGrass, Sire, [63, 88, 35, 36]),
            (BlueGrass, Dam, [30, 95, 28, 25]),
            (BlueGrassRibbon, Sire, [62, 88, 48, 54]),
            (BlueGrassRibbon, Dam, [41, 71, 20, 37]),
            (MoscowFiligree, Sire, [62, 92, 28, 52]),
            (MoscowFiligree, Dam, [28, 93, 15, 22]),
            (Marlboro, Sire, [44, 70, 13, 45]),
            (Flamenco, Sire, [42, 77, 12, 48]),
            (GreenDelta, Sire, [80, 70, 13, 66]),
        ] {
            assert_eq!(
                dimensions(Genome::founder(stock, sex).appearance(sex)),
                expected,
                "{stock:?} {sex:?}"
            );
        }
    }

    #[test]
    fn edited_and_saved_fin_measurements_still_segregate_in_an_outcross() {
        let mut koi = Genome::founder(Strain::RedKoiAlbino, Sex::Dam).genotype();
        let mut wild = Genome::founder(Strain::Wild, Sex::Sire).genotype();
        koi.set_body_alleles(BodyMeasure::DorsalLength, [40, 40])
            .unwrap();
        wild.set_body_alleles(BodyMeasure::DorsalLength, [24, 24])
            .unwrap();
        let koi = koi.build().unwrap();
        let wild = wild.build().unwrap();
        let offspring = Genome::offspring(koi, wild, Sex::Sire, &mut StdRng::seed_from_u64(7));
        let saved = serde_json::to_string(&offspring).unwrap();
        let restored: Genome = serde_json::from_str(&saved).unwrap();
        assert!(restored.possible_child(koi, wild, Sex::Sire));
        assert_eq!(
            restored.genotype().body_alleles(BodyMeasure::DorsalLength),
            [40, 24]
        );
        // One koi copy modifies the mean of 32; a pure koi male with the
        // same two length alleles would express the full extent adjustment.
        assert_eq!(restored.appearance(Sex::Sire).dorsal_length_pct, 43);
    }

    #[test]
    fn near_semicircular_opening_follows_the_male_fan_and_each_saved_copy() {
        let red = [218, 66, 40];
        let fan = |sex, form, fins, angle| {
            expressed(sex, None, form, fins, Pair::same(None), [70, angle, 40, 50])
        };
        assert_eq!(
            fan(Sex::Sire, TailForm::Fan, Pair::same(red), 96)[..2],
            [53, 164]
        );
        assert_eq!(
            fan(Sex::Sire, TailForm::Fan, Pair(red, [0; 3]), 96)[..2],
            [62, 130]
        );
        assert_eq!(fan(Sex::Sire, TailForm::Fan, Pair::same(red), 120)[1], 178);
        assert_eq!(
            fan(Sex::Dam, TailForm::Fan, Pair::same(red), 96)[..2],
            [70, 96]
        );
        assert_eq!(
            fan(Sex::Sire, TailForm::Round, Pair::same(red), 96)[..2],
            [70, 96]
        );
    }

    #[test]
    fn older_stock_pigment_copies_express_the_same_female_measurements() {
        let female = |fin, dorsal| {
            expressed(
                Sex::Dam,
                None,
                TailForm::Fan,
                Pair::same(fin),
                Pair::same(Some(dorsal)),
                [38, 65, 14, 23],
            )
        };
        assert_eq!(
            female([167, 72, 25], [179, 64, 15]),
            female([141, 100, 54], [213, 186, 83])
        );
        assert_eq!(
            female([128, 32, 36], [194, 46, 39]),
            female([128, 32, 36], [156, 109, 91])
        );
        assert_eq!(
            female([242, 98, 45], [228, 91, 48]),
            female([253, 122, 31], [244, 111, 32])
        );
    }
}
