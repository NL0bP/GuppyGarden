use super::{
    FINE_LACE, GRASS_STIPPLE, Pair, RED_COBRA_BODY, RED_COBRA_CAUDAL, Sex, mean_rgb,
    regional::{WILD_SWORD_BODY, WILD_SWORD_DORSAL, zeke},
};

type Rgb = [u8; 3];

pub(super) const WHITE_BODY: Rgb = [182, 190, 186];
pub(super) const WHITE_FIN: Rgb = [234, 232, 212];

pub(super) fn white_pigment(sex: Sex) -> Rgb {
    match sex {
        Sex::Sire => [248, 248, 241],
        Sex::Dam => [166, 205, 227],
    }
}

/// Localised pigments on the expressed fish. Their strengths count the two
/// inherited copies. The genome and the photographs use independent storage.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct LinePigments {
    pub white_body: u8,
    pub white_caudal: u8,
    pub white_dorsal: u8,
    pub juvenile_caudal: Option<(Rgb, u8)>,
    pub metal_head: Option<(Rgb, u8)>,
    pub caudal_rays: Option<(Rgb, u8)>,
    pub dorsal_rays: Option<(Rgb, u8)>,
    pub plain_ray_flank: u8,
    pub plain_cobra_flank: u8,
    pub caudal_lace: Option<(Rgb, u8)>,
    pub caudal_grass: Option<(Rgb, u8)>,
    pub pearl_stipple: Option<(Rgb, u8)>,
    pub lower_caudal_red: u8,
    pub narrow_caudal_margin: u8,
    pub fine_streaks: u8,
    pub red_back: u8,
    pub plain_dorsal: u8,
    pub wild_double_sword_flank: u8,
}

pub(super) fn expressed_tint(left: Option<Rgb>, right: Option<Rgb>) -> Option<(Rgb, u8)> {
    match (left, right) {
        (Some(a), Some(b)) => Some((mean_rgb(a, b), 255)),
        (Some(a), None) | (None, Some(a)) => Some((a, 128)),
        (None, None) => None,
    }
}

impl LinePigments {
    pub(super) fn from_copies(
        sex: Sex,
        body: Pair<Option<Rgb>>,
        fin: Pair<Rgb>,
        dorsal: Pair<Option<Rgb>>,
    ) -> Self {
        // Workshop #12 dates the orange-tailed broods at 05:11 and 19:13.
        // The breeder could not sex the five-week rose fry individually.
        let early = |copy: Rgb| match copy {
            [240, 90, 30] => Some([246, 165, 70]),
            [236, 138, 49] if sex == Sex::Sire => Some([238, 143, 50]),
            _ => None,
        };
        let juvenile_caudal = expressed_tint(early(fin.0), early(fin.1));
        let dose = |left, right| match (left, right) {
            (true, true) => 255,
            (false, false) => 0,
            _ => 128,
        };
        let shared = Self {
            juvenile_caudal,
            white_body: dose(body.0 == Some(WHITE_BODY), body.1 == Some(WHITE_BODY)),
            white_caudal: dose(fin.0 == WHITE_FIN, fin.1 == WHITE_FIN),
            white_dorsal: dose(
                dorsal.0.unwrap_or(fin.0) == WHITE_FIN,
                dorsal.1.unwrap_or(fin.1) == WHITE_FIN,
            ),
            ..Self::default()
        };
        if sex == Sex::Dam {
            return shared;
        }
        let head = |copy: Option<Rgb>| match copy {
            // MS23, MS34 and the sire at Workshop 05:18 show different metals.
            Some([57, 66, 86] | [167, 174, 178]) => Some([27, 30, 50]),
            Some([197, 205, 218]) => Some([34, 39, 78]),
            Some([132, 150, 138]) => Some([51, 42, 111]),
            _ => copy.and_then(zeke::sire_metal_head),
        };
        let pearl = |copy: Rgb| match copy {
            // Zaytsev plates 22–24: pale flecks on gold, dark flecks on grey.
            [195, 198, 104] | [188, 141, 61] => Some([236, 226, 164]),
            [113, 126, 133] => Some([52, 48, 34]),
            _ => None,
        };
        let print = |motif| {
            let ink = |copy| {
                zeke::sire_caudal_print_ink(copy)
                    .and_then(|(mark, rgb)| (mark == motif).then_some(rgb))
            };
            expressed_tint(ink(fin.0), ink(fin.1))
        };
        // At 09:29 and 09:32 the flank is plain even where the fins carry rays.
        // Only the blue specimen has cyan rays on its pale dorsal (09:32).
        let plain_ray_flank =
            |copy: Option<Rgb>| matches!(copy, Some([246, 218, 197] | [244, 249, 133]));
        let dorsal_ray = |copy| (copy == Some([234, 255, 240])).then_some([91, 171, 200]);
        let plain_dorsal = |copy: Option<Rgb>| matches!(copy, Some([170, 55, 38] | [185, 45, 35]));
        Self {
            metal_head: expressed_tint(head(body.0), head(body.1)),
            caudal_rays: expressed_tint(zeke::sire_ray_ink(fin.0), zeke::sire_ray_ink(fin.1)),
            dorsal_rays: expressed_tint(dorsal_ray(dorsal.0), dorsal_ray(dorsal.1)),
            plain_ray_flank: dose(plain_ray_flank(body.0), plain_ray_flank(body.1)),
            plain_cobra_flank: dose(
                body.0 == Some(RED_COBRA_BODY),
                body.1 == Some(RED_COBRA_BODY),
            ),
            caudal_lace: print(FINE_LACE),
            caudal_grass: print(GRASS_STIPPLE),
            pearl_stipple: expressed_tint(pearl(fin.0), pearl(fin.1)),
            lower_caudal_red: dose(fin.0 == [250, 104, 40], fin.1 == [250, 104, 40]),
            narrow_caudal_margin: dose(fin.0 == [219, 159, 58], fin.1 == [219, 159, 58]),
            fine_streaks: dose(fin.0 == [228, 128, 52], fin.1 == [228, 128, 52]),
            red_back: dose(
                body.0 == Some([185, 194, 181]),
                body.1 == Some([185, 194, 181]),
            ),
            plain_dorsal: dose(plain_dorsal(dorsal.0), plain_dorsal(dorsal.1)),
            wild_double_sword_flank: dose(
                body.0 == Some(WILD_SWORD_BODY),
                body.1 == Some(WILD_SWORD_BODY),
            ),
            ..shared
        }
    }
}

// Archive males are identifiable; the unlabelled companion of the Marlboro
// sire on Gulfstream plate 4 is not evidence for the line's female palette.
pub(super) fn male_body(copy: Rgb, matching_copies: bool) -> Rgb {
    match copy {
        RED_COBRA_BODY => [193, 190, 186], // Ariyan plate 21 and Popular Guppies at 01:46.
        // The Moscow Blue stock is ink-dark. Its single copy against Yellow
        // Pearl still supplies the bright blue flank of the Gulfstream sons.
        [59, 102, 146] if matching_copies => [32, 45, 80],
        [204, 134, 98] => [139, 181, 178],  // Flamenco 017
        [85, 153, 114] => [159, 181, 177],  // Green Delta 018
        [91, 142, 201] => [166, 189, 201],  // Kochetov: Carnation
        [121, 130, 129] => [157, 145, 109], // Zaytsev: grey pearl under warm light
        [112, 189, 146] => [202, 195, 158], // Moscow Green Cobra, 04:22
        [220, 202, 55] => [63, 107, 143],   // Fish UA 02:00, Dumbo Ear Red Dragon, photo 2
        [107, 157, 211] => [193, 210, 218], // Blue Sapphire side views, 02:22–02:26
        WILD_SWORD_BODY => [157, 170, 182], // OT-162, 5:05.
        _ => zeke::sire_pigment(copy),
    }
}

pub(super) fn male_fin(copy: Rgb) -> Rgb {
    match copy {
        RED_COBRA_CAUDAL => [224, 97, 55],
        [228, 128, 52] => [170, 105, 99], // Flamenco: muted brick red
        [55, 157, 107] => [74, 144, 156], // Green Delta: blue-green web
        [113, 126, 133] => [170, 162, 107], // Pearl Grey: olive/cream interspaces
        [250, 104, 40] => [229, 220, 187], // Carnation: cream above the red lower web
        [246, 86, 43] => [224, 222, 200], // its cream and black dorsal
        [229, 226, 34] => [202, 208, 118], // Green Cobra: muted yellow-green
        [219, 159, 58] => [50, 87, 92],   // Dark teal web inside the red margin
        [239, 186, 82] => [147, 75, 86],  // Red dorsal above the blue flank
        [72, 102, 212] => [173, 172, 209], // Blue Sapphire: lavender caudal under cool light
        [107, 130, 208] => [163, 173, 195], // its smaller dorsal
        WILD_SWORD_DORSAL => [93, 94, 88],
        _ => zeke::sire_pigment(copy),
    }
}

#[cfg(test)]
mod red_cobra_tests {
    use super::*;
    use crate::lineage::{Genome, Strain, TailForm};

    #[test]
    fn red_cobra_sire_has_a_pale_flank_and_a_short_rounded_orange_fan() {
        let fish = Genome::founder(Strain::RedCobra, Sex::Sire).appearance(Sex::Sire);
        assert_eq!(fish.tail_form, TailForm::Fan);
        assert!(fish.tail_length <= 45);
        assert!(fish.body.iter().max().unwrap() - fish.body.iter().min().unwrap() < 22);
        assert!(fish.fin[0] > fish.fin[1] && fish.fin[1] > fish.fin[2]);
        assert!((50..120).contains(&fish.caudal_cobra_strength));
        assert_eq!(fish.line_pigments.plain_cobra_flank, 255);
        let crossed = LinePigments::from_copies(
            Sex::Sire,
            Pair(Some([184, 157, 100]), Some([227, 189, 90])),
            Pair([243, 70, 39], [251, 191, 48]),
            Pair(None, None),
        );
        assert_eq!(crossed.plain_cobra_flank, 128);
        for (strain, sex) in [
            (Strain::GoldenCobra, Sex::Sire),
            (Strain::RedCobra, Sex::Dam),
        ] {
            let other = Genome::founder(strain, sex).appearance(sex);
            assert_eq!(other.tail_form, TailForm::Triangle);
            assert_eq!(other.caudal_cobra_strength, 255);
            assert_eq!(other.line_pigments.plain_cobra_flank, 0);
        }
    }
}
