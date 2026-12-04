use super::{Selection, Sex, Strain, ZekeLine};
use std::{collections::HashMap, sync::LazyLock};

type Rgb = [u8; 3];

#[derive(Default)]
pub(super) struct Swatches {
    // Visible dye and strength of the half-black area on this body pigment.
    pub body: HashMap<Rgb, (Rgb, u8)>,
    // Visible dye and whether the fin web transmits light between the rays.
    pub caudal: HashMap<Rgb, (Rgb, bool)>,
    pub caudal_accent: HashMap<Rgb, Rgb>,
    pub dorsal: HashMap<Rgb, Rgb>,
}

// The recorded colour copies survive breeding and save/load. Resolve them
// separately so a daughter can inherit a caudal without its founder's body
// or dorsal. The catalogue names are used only to index the original dyes.
pub(super) static SWATCHES: LazyLock<Swatches> = LazyLock::new(|| {
    use Strain::*;
    let mut swatches = Swatches::default();
    let mut add = |strain, body, caudal, dorsal| {
        let selection = Selection::founder(strain, Sex::Sire);
        if let (Some(copy), Some(paint)) = (selection.body.0, body) {
            swatches.body.insert(copy, paint);
        }
        if let Some(paint) = caudal {
            swatches.caudal.insert(selection.fin.0, paint);
        }
        if let (Some(copy), Some(paint)) = (selection.fin_details.dorsal.0, dorsal) {
            swatches.dorsal.insert(copy, paint);
        }
    };
    let body = |rgb| Some((rgb, 255));
    let fin = |rgb| Some((rgb, false));
    let sheer = |rgb| Some((rgb, true));

    // Dat Guppy. Keep the amber, red or patterned caudal of the dam where
    // it is visible; a silver body does not imply a colourless tail.
    add(
        DumboRedMosaic,
        Some(([188, 192, 180], 48)),
        fin([44, 58, 76]),
        Some([127, 163, 205]),
    );
    add(
        RedLace,
        body([181, 178, 160]),
        sheer([119, 131, 146]),
        Some([124, 143, 166]),
    );
    add(
        BlueGalaxy,
        body([196, 191, 194]),
        fin([139, 179, 185]),
        Some([106, 135, 166]),
    );
    add(
        TigerKingCobra,
        body([139, 144, 145]),
        fin([106, 120, 122]),
        Some([118, 144, 190]),
    );
    add(
        BlueTailSnakeskin,
        body([148, 153, 159]),
        fin([79, 80, 95]),
        None,
    );
    add(
        JapanBlueTail,
        body([177, 182, 180]),
        sheer([75, 79, 100]),
        Some([82, 88, 102]),
    );
    add(
        HalfBlackBlue,
        body([154, 160, 159]),
        fin([69, 70, 105]),
        Some([83, 87, 108]),
    );
    add(WhiteMosaic, None, fin([35, 50, 73]), Some([111, 121, 127]));
    add(
        BlueLace,
        body([185, 183, 181]),
        fin([118, 167, 208]),
        Some([91, 157, 213]),
    );
    add(
        SilveradoAlbino,
        body([228, 198, 200]),
        fin([237, 129, 55]),
        Some([149, 166, 189]),
    );
    add(
        MetalBlack,
        body([174, 178, 185]),
        fin([72, 66, 94]),
        Some([100, 98, 116]),
    );
    add(
        ShortDumboKoi,
        Some(([216, 217, 180], 52)),
        fin([239, 106, 44]),
        None,
    );
    add(
        ShortKoiRibbon,
        body([218, 215, 187]),
        fin([233, 142, 60]),
        Some([134, 148, 157]),
    );
    add(
        BlueKoiSnakeskin,
        body([209, 211, 199]),
        fin([197, 216, 235]),
        None,
    );
    add(GreenHalfMoon, body([193, 194, 205]), None, None);
    add(
        ShortBlueKoiSnakeskin,
        body([213, 216, 208]),
        fin([198, 217, 236]),
        None,
    );
    add(
        WhiteTigerSnakeskin,
        body([172, 176, 164]),
        fin([145, 202, 225]),
        Some([133, 198, 218]),
    );
    add(
        PandaDumboRibbon,
        Some(([205, 214, 223], 52)),
        fin([79, 104, 170]),
        Some([93, 110, 142]),
    );
    add(
        DragonSnakeskinRibbon,
        body([201, 205, 209]),
        fin([134, 154, 185]),
        Some([148, 178, 206]),
    );
    add(
        MetalRedLaceRibbon,
        body([187, 190, 186]),
        sheer([105, 117, 129]),
        Some([127, 148, 155]),
    );
    add(
        AlbinoRedLaceRibbon,
        body([243, 229, 187]),
        sheer([160, 179, 207]),
        Some([154, 197, 224]),
    );
    add(
        MoscowRibbon,
        body([192, 196, 181]),
        sheer([100, 113, 139]),
        Some([100, 109, 124]),
    );
    add(
        MetalYellowRibbon,
        body([185, 188, 179]),
        sheer([111, 129, 133]),
        None,
    );
    add(
        AlbinoYellowMetalLace,
        body([229, 217, 198]),
        fin([120, 139, 154]),
        None,
    );
    add(
        AlbinoSwallowRedRibbon,
        body([245, 224, 173]),
        fin([233, 142, 60]),
        Some([230, 160, 88]),
    );
    add(
        AlbinoYellowMetalRibbon,
        body([242, 231, 205]),
        sheer([117, 151, 185]),
        Some([158, 177, 198]),
    );
    add(
        DarkBlueRibbon,
        body([205, 209, 207]),
        sheer([105, 99, 123]),
        Some([106, 106, 133]),
    );
    add(
        BlueGrassRibbon,
        body([197, 212, 219]),
        fin([110, 147, 177]),
        None,
    );
    add(
        HalfBlackBlueRibbon,
        Some(([211, 214, 207], 88)),
        fin([121, 149, 193]),
        None,
    );
    add(
        ShortHalfBlackBlueRibbon,
        Some(([211, 214, 207], 88)),
        fin([121, 149, 193]),
        None,
    );
    add(
        TigerKingCobraRibbon,
        body([198, 196, 178]),
        fin([101, 114, 147]),
        Some([129, 180, 201]),
    );
    add(
        ShortRedTailDumboRibbon,
        body([195, 205, 204]),
        fin([190, 153, 111]),
        Some([121, 156, 185]),
    );
    add(
        PhoenixRibbon,
        body([207, 212, 209]),
        fin([200, 220, 226]),
        Some([143, 205, 223]),
    );
    add(
        AlbinoYellowKingRibbon,
        body([236, 220, 215]),
        sheer([145, 176, 211]),
        None,
    );
    add(
        MetalBlueRibbon,
        body([212, 216, 219]),
        sheer([103, 116, 149]),
        Some([134, 158, 186]),
    );
    add(
        GlassShortKingRibbon,
        body([222, 220, 207]),
        sheer([138, 158, 146]),
        None,
    );
    add(
        PastelRibbon,
        Some(([200, 202, 216], 194)),
        fin([228, 218, 91]),
        Some([150, 203, 224]),
    );
    add(
        GlassShortHalfBlackRibbon,
        Some(([229, 213, 218], 106)),
        None,
        Some([152, 167, 185]),
    );
    add(
        GlassAlbinoYellowLace,
        body([228, 211, 192]),
        sheer([124, 140, 141]),
        Some([114, 133, 162]),
    );

    // Moscow 2023 and Gulfstream. A shared stock has one expression in every
    // atlas, on the breeder and in its descendants.
    add(
        MoscowFiligree,
        body([184, 159, 133]),
        sheer([151, 118, 103]),
        None,
    );
    add(
        MoscowAlbino,
        body([225, 188, 133]),
        sheer([153, 147, 136]),
        None,
    );
    add(BerlinHalfBlackRed, Some(([195, 167, 131], 51)), None, None);
    add(
        FullRedAlbino,
        body([231, 199, 157]),
        fin([231, 72, 37]),
        None,
    );
    add(
        PlatinumAlbino,
        body([222, 189, 129]),
        fin([165, 201, 202]),
        None,
    );
    add(
        GalaxyTigerShow,
        body([181, 164, 146]),
        fin([159, 157, 105]),
        None,
    );
    add(RedMoscow, body([185, 157, 123]), fin([218, 48, 36]), None);
    add(
        MoscowBlue,
        body([157, 157, 139]),
        sheer([100, 106, 111]),
        None,
    );

    // Paired views in the other atlas sources.
    add(
        DumboMosaic,
        body([165, 160, 148]),
        sheer([124, 129, 133]),
        Some([127, 131, 135]),
    );
    add(
        Variegated,
        body([167, 168, 155]),
        fin([120, 166, 168]),
        None,
    );
    add(
        WorkshopYellowSaddleback,
        body([164, 170, 155]),
        sheer([135, 147, 142]),
        Some([126, 137, 131]),
    );
    add(
        PlantedYellowMosaic,
        body([170, 172, 153]),
        fin([214, 204, 148]),
        Some([108, 111, 116]),
    );
    add(
        WorkshopIvoryPurpleMosaic,
        body([205, 197, 194]),
        fin([179, 176, 204]),
        Some([171, 168, 193]),
    );
    add(
        WorkshopBlueMetalSnakeskin,
        body([167, 174, 156]),
        sheer([119, 146, 162]),
        Some([124, 145, 151]),
    );
    add(
        WorkshopDragonImport,
        body([155, 151, 124]),
        fin([41, 42, 40]),
        Some([76, 80, 72]),
    );
    add(
        Zeke(ZekeLine::SilveradoKoiRibbon),
        body([162, 160, 122]),
        fin([161, 30, 34]),
        Some([123, 47, 47]),
    );
    add(
        Zeke(ZekeLine::BalloonKoi),
        body([226, 220, 163]),
        fin([161, 65, 16]),
        Some([39, 41, 24]),
    );
    add(
        Zeke(ZekeLine::AlbinoRoundTigerKing),
        body([199, 193, 147]),
        sheer([152, 155, 132]),
        Some([165, 162, 119]),
    );
    add(
        Zeke(ZekeLine::PinkPingu),
        body([164, 146, 160]),
        fin([200, 187, 162]),
        Some([175, 166, 151]),
    );
    add(
        Zeke(ZekeLine::GlassBellyTigerKing),
        body([178, 191, 108]),
        fin([117, 153, 85]),
        Some([133, 186, 148]),
    );

    // Proximal and distal caudal pigment are separately visible in side view.
    for (strain, accent) in [
        (PastelRibbon, [146, 183, 220]),
        (ShortKoiRibbon, [116, 113, 143]),
        (ShortRedTailDumboRibbon, [125, 141, 176]),
    ] {
        let selection = Selection::founder(strain, Sex::Sire);
        swatches.caudal_accent.insert(selection.fin.0, accent);
    }

    // Previously shipped copies whose source palettes have since been refined.
    swatches.body.insert([57, 66, 86], ([174, 178, 185], 255));
    swatches
        .body
        .insert([103, 120, 146], ([205, 209, 207], 255));
    swatches
        .body
        .insert([216, 177, 178], ([229, 217, 198], 255));
    swatches
        .body
        .insert([148, 157, 155], ([139, 144, 145], 255));
    swatches
        .caudal
        .insert([56, 66, 169], ([139, 179, 185], false));
    swatches
        .caudal
        .insert([233, 185, 89], ([120, 139, 154], false));
    swatches
        .caudal
        .insert([228, 205, 144], ([145, 176, 211], true));
    swatches
        .caudal
        .insert([96, 122, 183], ([75, 79, 100], true));
    swatches
        .body
        .insert([143, 179, 170], ([193, 194, 205], 255));
    swatches
        .body
        .insert([183, 163, 131], ([184, 159, 133], 255));
    swatches
        .body
        .insert([225, 195, 119], ([222, 189, 129], 255));
    swatches
        .caudal
        .insert([253, 122, 31], ([151, 118, 103], true));
    swatches
        .caudal
        .insert([188, 220, 207], ([228, 218, 91], false));
    swatches.dorsal.insert([186, 206, 214], [150, 203, 224]);
    swatches
        .caudal_accent
        .insert([188, 220, 207], [146, 183, 220]);
    swatches.body.insert([152, 111, 83], ([162, 160, 122], 255));
    swatches.dorsal.insert([156, 109, 91], [123, 47, 47]);
    swatches
        .body
        .insert([206, 187, 110], ([226, 220, 163], 255));
    swatches
        .caudal
        .insert([141, 100, 54], ([161, 65, 16], false));
    swatches.dorsal.insert([213, 186, 83], [39, 41, 24]);
    swatches
});

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        Locus,
        lineage::{Genome, Pair, TailForm},
    };
    use rand::{SeedableRng, rngs::StdRng};

    #[test]
    fn female_fin_pigments_follow_each_saved_copy_and_keep_the_sires_orange() {
        use crate::lineage::{FIN_SPOTS, TIGER_BANDS};
        let dam = Genome::founder(Strain::DumboRedMosaic, Sex::Dam);
        let sire = Genome::founder(Strain::PhoenixRibbon, Sex::Sire);
        let female = dam.appearance(Sex::Dam);
        assert_eq!(female.half_black_strength, 48);
        assert_eq!(female.ornaments & (FIN_SPOTS | TIGER_BANDS), FIN_SPOTS);
        let male = Genome::founder(Strain::DumboRedMosaic, Sex::Sire).appearance(Sex::Sire);
        assert_eq!(male.ornaments & (FIN_SPOTS | TIGER_BANDS), TIGER_BANDS);
        let white = Genome::founder(Strain::WhiteMosaic, Sex::Dam).appearance(Sex::Dam);
        assert_eq!((white.tail_length, white.tail_angle), (32, 105));
        assert_ne!(white.ornaments & FIN_SPOTS, 0);
        assert!(white.fin.into_iter().max().unwrap() < 107);
        let white_sire = Genome::founder(Strain::WhiteMosaic, Sex::Sire).appearance(Sex::Sire);
        assert_eq!((white_sire.tail_length, white_sire.tail_angle), (65, 84));
        assert_eq!(white_sire.ornaments & FIN_SPOTS, 0);
        let mut rng = StdRng::seed_from_u64(51);
        for sex in [Sex::Dam, Sex::Sire] {
            let child = Genome::offspring(dam, sire, sex, &mut rng);
            assert!(child.possible_child(dam, sire, sex));
            let restored: Genome =
                serde_json::from_str(&serde_json::to_string(&child).unwrap()).unwrap();
            assert_eq!(
                restored.selection.fin,
                Pair(dam.selection.fin.0, sire.selection.fin.1)
            );
            let look = restored.appearance(sex);
            assert_eq!(look, child.appearance(sex));
            if sex == Sex::Dam {
                assert!(look.fin[2] > look.fin[0]);
                assert_eq!(look.half_black_strength, 151);
            } else {
                assert!(look.fin[0] > look.fin[2] + 85);
                assert_eq!(look.half_black_strength, 255);
            }
        }
        let mut older = Genome::founder(Strain::PastelRibbon, Sex::Dam);
        let today = older.appearance(Sex::Dam);
        older.selection.fin = Pair::same([188, 220, 207]);
        older.selection.fin_details.dorsal = Pair::same(Some([186, 206, 214]));
        assert_eq!(older.appearance(Sex::Dam), today);
        assert!(
            today.fin[1] > today.fin[2]
                && today.fin_accent.unwrap()[2] > today.fin_accent.unwrap()[0]
        );
    }

    #[test]
    fn cobra_flank_can_have_a_plain_caudal_in_saved_stocks_and_hybrids() {
        let plain = Genome::founder(Strain::BlueTailSnakeskin, Sex::Dam);
        let printed = Genome::founder(Strain::BlueCobra, Sex::Sire);
        assert_eq!(plain.appearance(Sex::Dam).caudal_cobra_strength, 0);
        assert_eq!(printed.appearance(Sex::Sire).caudal_cobra_strength, 255);
        let child = Genome::offspring(plain, printed, Sex::Sire, &mut StdRng::seed_from_u64(12));
        assert_eq!(child.appearance(Sex::Sire).caudal_cobra_strength, 128);
        let mut older = Genome::founder(Strain::AlbinoRedKingCobra, Sex::Sire);
        older.selection.fin = Pair::same([233, 100, 51]);
        assert_eq!(older.appearance(Sex::Sire).caudal_cobra_strength, 0);
    }

    #[test]
    fn red_endler_dams_have_a_short_open_caudal_and_grade_the_copies_in_crosses() {
        let mut dam = Genome::founder(Strain::RedEndler, Sex::Dam);
        let pure = dam.appearance(Sex::Dam);
        assert_eq!(
            (pure.tail_form, pure.tail_length, pure.tail_angle),
            (TailForm::Round, 35, 73)
        );
        dam.selection.surface_patterns[1] = Locus(0, 1);
        let mixed = dam.appearance(Sex::Dam);
        assert_eq!((mixed.tail_length, mixed.tail_angle), (50, 55));
        let common = Genome::founder(Strain::Endler, Sex::Dam).appearance(Sex::Dam);
        assert_eq!((common.tail_length, common.tail_angle), (36, 33));
        let sire = Genome::founder(Strain::RedEndler, Sex::Sire).appearance(Sex::Sire);
        assert_eq!(
            (sire.tail_form, sire.tail_length, sire.tail_angle),
            (TailForm::DoubleSword, 87, 40)
        );
    }

    #[test]
    fn glass_blond_and_saddleback_keep_their_source_fin_and_body_expression() {
        use crate::lineage::{HALF_BLACK, SADDLEBACK_BAND, SHEER_FINS};
        for sex in [Sex::Dam, Sex::Sire] {
            let glass = Genome::founder(Strain::GlassRedBlond, sex).appearance(sex);
            assert!(glass.blond && glass.fin[0] > glass.fin[1] + 45);
        }
        let dam = Genome::founder(Strain::WorkshopYellowSaddleback, Sex::Dam);
        let sire = Genome::founder(Strain::WorkshopYellowSaddleback, Sex::Sire);
        assert_eq!(
            dam.appearance(Sex::Dam).ornaments & (SADDLEBACK_BAND | HALF_BLACK),
            0
        );
        assert_ne!(dam.appearance(Sex::Dam).ornaments & SHEER_FINS, 0);
        let child = Genome::offspring(dam, sire, Sex::Sire, &mut StdRng::seed_from_u64(7));
        assert!(child.possible_child(dam, sire, Sex::Sire));
        assert_ne!(child.appearance(Sex::Sire).ornaments & SADDLEBACK_BAND, 0);
        assert_eq!(dam.selection.markings, sire.selection.markings);
    }
}
