use crate::lineage::appearance::{GRASS_CAUDAL, RED_COBRA_CAUDAL};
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
        (TailForm::Triangle, [199, 81, 56] | [228, 128, 52] | RED_COBRA_CAUDAL, Sex::Sire) => {
            TailForm::Fan
        }
        (TailForm::Triangle, [89, 143, 232] | [160, 28, 32] | [234, 111, 35], Sex::Sire) => {
            TailForm::Fan
        }
        (TailForm::Round, [227, 67, 48], Sex::Sire)
        | (TailForm::Triangle, [182, 198, 206], Sex::Dam) => TailForm::Fan,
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
        // Dat MS2, Moscow 10:44 and the Guppy Lab slide at 2:29:
        // the open male Dumbo Mosaic fan reaches 0.36–0.45 standard lengths.
        (super::DUMBO_RED_MOSAIC_TAIL, Sire) => (64, -4),
        // Dat MS4 at 2:29 and the Moscow pair at 10:05.
        ([246, 62, 22], Sire) => (76, 12),
        ([246, 62, 22], Dam) => (86, 13),
        // Moscow filigree at 0:55–1:00; Gulfstream photo 1, lower fish.
        ([242, 98, 45] | [253, 122, 31], Dam) => (59, 9),
        ([35, 62, 111], Dam) => (80, 21),
        // The named males in Gulfstream photo 4 and Flamenco photo 017.
        ([199, 81, 56], Sire) => (55, 0),
        ([228, 128, 52], Sire) => (52, 7),
        // Ariyan plate 21 and the red group before the cut at 01:47.
        (RED_COBRA_CAUDAL, Sire) => (76, 8),
        // BcnC5Hkjads at 2:19–2:21 and Fish Keeping Tips at 7:05.
        (GRASS_CAUDAL, Dam) if grass == Some(GrassColour::Blue) => (79, 38),
        // Dat MS45 at 23:09–23:15; Zeke's Blue Grass Ribbon at 13:02.
        ([98, 146, 192], Sire) => (86, 0),
        ([98, 146, 192], Dam) => (76, -9),
        // The large, deep-bodied fish in Zeke's paired koi images at
        // 10:26 and 10:30. Earlier saves contain the original palette copies.
        ([128, 32, 36], Dam) => (80, 25),
        ([167, 72, 25] | [141, 100, 54], Dam) => (83, 14),
        // The resolver receives the inherited pigment, before the female tint.
        // Moscow 01:44, 02:54, 09:15 and Dat MS3/MS7, lateral adult females.
        ([223, 160, 189], Dam) => (45, 28),
        ([235, 35, 26] | [255, 59, 15], Dam) => (72, 22),
        ([228, 33, 27], Dam) => (67, 25),
        ([234, 232, 212], Dam) => (45, 11),
        ([160, 28, 32] | [234, 111, 35], Dam) => (46, 15),
        ([102, 192, 252], Sire) => (49, 18), // Side-on blue scissortail at 3:30.25–3:30.70.
        ([182, 198, 206], Dam) => (56, 38),  // Asia PF Austin female.
        (_, Sire) => super::zeke::sire_caudal_proportions(copy),
        _ => (100, 0),
    }
}

// Leading insertion in % of standard length from the caudal joint, followed
// by height and length multipliers for the independently inherited measures.
pub(in crate::lineage) fn swept_dorsal(copy: [u8; 3]) -> Option<(u8, u16, u16)> {
    Some(match copy {
        [101, 184, 128] => (54, 63, 225),  // ZK-004, Green Moscow.
        [103, 123, 195] => (36, 83, 183),  // ZK-008, blue tuxedo.
        [234, 232, 212] => (52, 169, 246), // ZK-009, white tuxedo: 0.22 high, 0.69 long.
        [118, 169, 216] => (41, 82, 231),  // ZK-065, albino blue topaz.
        _ => return None,
    })
}

fn dorsal(copy: [u8; 3], sex: Sex, grass: Option<GrassColour>) -> (u16, u16) {
    use Sex::{Dam, Sire};
    if sex == Sire
        && let Some((_, height, extent)) = swept_dorsal(copy)
    {
        return (height, extent);
    }
    // Scale height above the back and total fore-aft extent independently.
    match (copy, sex) {
        ([234, 232, 212], Dam) => (125, 100), // Dat MS3 at 1:57: separate short rounded dorsal.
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
        (super::WILD_SWORD_DORSAL, Sire) => (118, 130), // OT-162, 5:05.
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
        ([110, 163, 184] | [89, 92, 161], Sire) => (133, 137), // Fish UA 2:12, blue dragon.
        ([146, 18, 7], Sire) => (165, 142), // Fish UA 2:32 and Zeke 1:15, red rose.
        ([81, 88, 120], Dam) => (280, 155), // MS43, tall and narrow even when swept back.
        ([152, 181, 107], Dam) => (165, 233), // Zeke 12:13, pale dorsal swept over the peduncle.
        ([184, 190, 188], Dam) => (182, 158), // Austin female, entire free rim visible.
        ([220, 97, 65], Sire) => (158, 184), // Short koi, Fish UA 2:56.
        (_, Sire) => super::zeke::sire_dorsal_proportions(copy),
        _ => (100, 100),
    }
}

// Length and opening of the side-view display. The fin-fold renderer and its
// measurements must recognise the same inherited copy, including in crosses.
pub(in crate::lineage) fn open_fan(copy: [u8; 3]) -> Option<(u16, i16)> {
    Some(match copy {
        [218, 66, 40] => (76, 68),
        [97, 153, 223] => (103, 55),
        [160, 219, 202] => (84, 60),
        [211, 225, 212] => (74, 58),
        [157, 51, 29] => (110, 75), // Red dragon, Zeke 1:25 and Fish UA 2:12.
        [129, 195, 212] | [62, 65, 139] => (101, 65), // Blue dragon, Zeke 1:30 and Fish UA 2:12.
        [97, 6, 1] => (95, 78),     // Half black red rose, Zeke 1:15 and Fish UA 2:32.
        [89, 143, 232] => (85, 65), // Blue cobra, Zeke 5:23, left fish.
        [227, 67, 48] => (117, 78), // Fish UA 2:56, short koi.
        _ => return None,
    })
}

// Reach along a curved, free pelvic ray, as a percentage of standard length.
// Single-fish plates only establish the male expression. MS34 and MS45 also
// show the female, with the paired rays exposed as the fish turns.
pub(in crate::lineage) fn lower_ribbon(sex: Sex, ornaments: u32, copy: [u8; 3]) -> [u8; 2] {
    use crate::lineage::{DUMBO, RIBBON};
    // At 8:31 the Full Gold male also carries long white lower rays. His
    // existing saved stocks record DUMBO, without the separate ribbon locus.
    if sex == Sex::Sire && copy == [201, 211, 88] && ornaments & DUMBO != 0 {
        return [76, 44];
    }
    if ornaments & RIBBON == 0 {
        return [0, 0];
    }
    // Arc length and downward reach, both relative to standard length.
    match (copy, sex) {
        ([56, 76, 128], Sex::Sire) => [63, 24], // MS34, panda dumbo.
        ([56, 76, 128], Sex::Dam) => [42, 18],
        ([57, 73, 99], Sex::Dam) => [67, 45], // MS43, dark blue.
        ([98, 146, 192], Sex::Sire) => [83, 37], // Zeke 13:02.
        ([98, 146, 192], Sex::Dam) => [83, 27], // MS45.
        ([206, 206, 114], Sex::Sire) => [83, 58], // Whimzoo, mosaic plate 9.
        ([234, 85, 39], Sex::Sire) => [79, 45], // InShot plate 19.
        ([137, 110, 93], Sex::Sire) => [69, 51], // Zeke 12:58, Medusa.
        _ => [0, 0],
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
    // Restrict the measured opening to the males with an expressed fan.
    let standard_limit = i16::from(angle).max(120);
    let tail = |copy: [u8; 3]| {
        if sex == Sex::Sire && form == TailForm::DoubleSword && copy == super::WILD_SWORD_CAUDAL {
            // In the OT-162 profile the long sword reaches two-thirds of standard length.
            return (70, 46, standard_limit);
        }
        if sex == Sex::Sire && form == TailForm::Fan {
            if let Some((length, opening)) = open_fan(copy) {
                return (length, opening, 178);
            }
        }
        let (reach, opening) = caudal(copy, sex, grass);
        (reach, opening, standard_limit)
    };
    let (length_a, angle_a, limit_a) = tail(fins.0);
    let (length_b, angle_b, limit_b) = tail(fins.1);
    // Founders with a shared fin pigment record None for the separate dorsal.
    let (height_a, extent_a) = dorsal(dorsals.0.unwrap_or(fins.0), sex, grass);
    let (height_b, extent_b) = dorsal(dorsals.1.unwrap_or(fins.1), sex, grass);
    // At 120% extent the longest dorsal stock can reach 300% of body length.
    // Saturate the byte representation instead of wrapping to a short fin.
    let scale = |value: u8, a: u16, b: u16| {
        let scaled = (u32::from(value) * (u32::from(a) + u32::from(b)) + 100) / 200;
        scaled.clamp(1, u32::from(u8::MAX)) as u8
    };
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

    #[test]
    fn extended_shape_large_dorsal_saturates_instead_of_wrapping() {
        let measurements = expressed(
            Sex::Sire,
            None,
            TailForm::Round,
            Pair::same([0; 3]),
            Pair::same(Some([225, 207, 169])),
            [120, 122, 90, 120],
        );
        assert_eq!(measurements, [120, 122, 90, 255]);
    }

    fn dimensions(look: Appearance) -> [u8; 4] {
        [
            look.tail_length,
            look.tail_angle,
            look.dorsal_height_pct,
            look.dorsal_length_pct,
        ]
    }

    #[test]
    fn dumbo_red_mosaic_male_has_the_compact_fan_seen_in_both_live_stocks() {
        let red = super::super::DUMBO_RED_MOSAIC_TAIL;
        let measure = |sex, fins| {
            expressed(
                sex,
                None,
                TailForm::Fan,
                fins,
                Pair::same(None),
                [72, 95, 33, 49],
            )
        };
        assert_eq!(measure(Sex::Sire, Pair::same(red)), [46, 91, 33, 49]);
        assert_eq!(measure(Sex::Sire, Pair(red, [0; 3])), [59, 93, 33, 49]);
        assert_eq!(measure(Sex::Dam, Pair::same(red)), [72, 95, 33, 49]);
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
    fn saved_tuxedo_dorsal_keeps_its_insertion_and_one_copy_in_a_cross() {
        let white = Genome::founder(Strain::HalfBlackWhite, Sex::Dam);
        let wild = Genome::founder(Strain::Wild, Sex::Sire);
        let child = Genome::offspring(white, wild, Sex::Sire, &mut StdRng::seed_from_u64(42));
        let restored: Genome =
            serde_json::from_str(&serde_json::to_string(&child).unwrap()).unwrap();
        let male = restored.appearance(Sex::Sire);
        assert_eq!(male.fin_folds.swept_sail, 1);
        assert_eq!(male.fin_folds.swept_insertion, 52);
        assert_eq!(restored.appearance(Sex::Dam).fin_folds.swept_sail, 0);

        let full = Genome::founder(Strain::HalfBlackWhite, Sex::Sire).appearance(Sex::Sire);
        assert_eq!(full.fin_folds.swept_insertion, 104);
        assert!(male.dorsal_length_pct < full.dorsal_length_pct);
        assert!(male.dorsal_length_pct > wild.appearance(Sex::Sire).dorsal_length_pct);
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
