use super::{Strain, TailForm, appearance::*};
mod dat_guppy;
mod fish_ua;
pub(super) mod fin_proportions;
pub(super) mod zeke;

pub(super) struct Profile {
    pub(super) colours: [[u8; 3]; 3],
    pub(super) form: TailForm,
    pub(super) ornaments: u32,
    pub(super) tail: [u8; 2],
    pub(super) body: [u8; 4],
}

pub(super) const WORKSHOP_SILVERADO_TAIL: [u8; 3] = [39, 70, 102];
pub(super) const WORKSHOP_SADDLEBACK_TAIL: [u8; 3] = [226, 190, 66];
pub(super) const WORKSHOP_SADDLEBACK_BODY: [u8; 3] = [169, 174, 98];
pub(super) const WORKSHOP_SADDLEBACK_DORSAL: [u8; 3] = [199, 172, 89];
pub(super) const WORKSHOP_RED_ROSE_BODY: [u8; 3] = [155, 126, 113];
pub(super) const PLATINUM_CAUDAL: [u8; 3] = [225, 236, 212];
pub(super) const PLATINUM_DORSAL: [u8; 3] = [221, 236, 220];
pub(super) const RED_MOSAIC_BODY: [u8; 3] = [94, 126, 146];
pub(super) const RED_MOSAIC_TAIL: [u8; 3] = [253, 127, 32];
pub(super) const RED_MOSAIC_DORSAL: [u8; 3] = [235, 124, 36];
// The filmed MS2 dam carries pale islands on a crimson web, deeper than RedMosaic.
pub(super) const DUMBO_RED_MOSAIC_TAIL: [u8; 3] = [180, 40, 50];
pub(super) const DUMBO_RED_MOSAIC_DORSAL: [u8; 3] = [170, 42, 52];
pub(super) const WHITE_MOSAIC_CAUDAL: [u8; 3] = [232, 231, 220];
pub(super) const WHITE_MOSAIC_DORSAL: [u8; 3] = [218, 220, 211];

pub(super) fn plain_cobra_caudal(copy: [u8; 3], sex: crate::Sex) -> bool {
    // The dams of MS37, MS40, MS42, MS52 and MS57 have clear or smoky rays.
    let plain_dam = sex == crate::Sex::Dam && matches!(copy,
        [228, 144, 98] | [233, 185, 89] | [230, 194, 108] | [228, 205, 144] | [216, 212, 146]
    );
    // Dat Guppy MS12, MS46 and MS53 and the Fish UA red-tail have a netted flank,
    // with an even field of pigment between the caudal rays.
    plain_dam || matches!(copy, [54, 53, 91] | [84, 111, 157] | [189, 88, 55] | [233, 100, 51] | [249, 92, 24])
        || zeke::plain_cobra_caudal(copy)
}

pub(super) fn pectoral_colour(copy: [u8; 3]) -> Option<[u8; 3]> {
    // MS24 shows the open blue pectoral against the male's orange fins.
    if copy == [141, 174, 189] { Some([63, 135, 192]) } else { zeke::pectoral_colour(copy) }
}

pub(super) fn albino_caudal_print(copy: [u8; 3]) -> Option<(u32, [u8; 3])> {
    zeke::albino_caudal_print(copy)
}

const fn model(
    colours: [[u8; 3]; 3],
    form: TailForm,
    ornaments: u32,
    tail: [u8; 2],
    body: [u8; 4],
) -> Profile {
    Profile {
        colours,
        form,
        ornaments,
        tail,
        body,
    }
}

// Each palette contains the body, tail and dorsal colours, in that order.
pub(super) fn profile(strain: Strain) -> Option<Profile> {
    use Strain::*;
    use TailForm::*;
    Some(match strain {
        Zeke(line) => line.profile(),
        PurpleMosaic => model(
            [[135, 96, 166], [184, 123, 206], [166, 118, 200]],
            Triangle,
            MOSAIC,
            [65, 84],
            [28, 22, 23, 37],
        ),
        OrangeMosaic => model(
            [[109, 137, 165], [240, 162, 48], [211, 164, 87]],
            Triangle,
            MOSAIC,
            [65, 82],
            [28, 22, 21, 35],
        ),
        AlbinoMosaic => model(
            [[232, 191, 166], [244, 219, 199], [233, 208, 188]],
            Triangle,
            MOSAIC,
            [64, 83],
            [28, 22, 22, 38],
        ),
        WhiteMosaic => model(
            [[183, 188, 182], WHITE_MOSAIC_CAUDAL, WHITE_MOSAIC_DORSAL],
            Triangle,
            MOSAIC,
            [65, 84],
            [28, 22, 21, 38],
        ),
        JapanBlueMosaic => model(
            [[62, 143, 185], [136, 198, 224], [120, 177, 209]],
            Triangle,
            MOSAIC | METAL_HEAD,
            [66, 84],
            [28, 22, 23, 38],
        ),
        PlatinumMosaic => model(
            [[215, 218, 213], [224, 224, 220], [225, 227, 220]],
            Triangle,
            MOSAIC | PEARL,
            [65, 82],
            [28, 22, 22, 38],
        ),
        RedMosaic => model(
            [[191, 81, 75], [235, 103, 94], [219, 110, 101]],
            Triangle,
            MOSAIC,
            [65, 83],
            [28, 22, 23, 37],
        ),
        DumboMosaic => model(
            [[155, 164, 164], [182, 198, 206], [184, 190, 188]],
            Triangle,
            MOSAIC | DUMBO,
            [64, 84],
            [28, 22, 24, 38],
        ),
        RibbonMosaic => model(
            [[155, 164, 150], [206, 206, 114], [210, 212, 126]],
            Fan,
            MOSAIC | RIBBON,
            [70, 79],
            [28, 22, 24, 43],
        ),
        SwallowMosaic => model(
            [[112, 158, 174], [210, 208, 149], [179, 193, 180]],
            Triangle,
            MOSAIC | SWALLOW,
            [82, 79],
            [28, 22, 22, 37],
        ),
        BlueEarDumbo => model(
            [[62, 147, 187], [240, 211, 168], [180, 206, 209]],
            Fan,
            DUMBO | MOSAIC,
            [67, 90],
            [28, 22, 20, 33],
        ),
        KoiMosaic => model(
            [[221, 218, 207], [246, 105, 61], [232, 158, 118]],
            Fan,
            KOI_CAP | MOSAIC,
            [67, 85],
            [28, 22, 23, 39],
        ),
        MetalBlack => model(
            [[57, 66, 86], [46, 43, 57], [49, 52, 66]],
            Fan,
            METAL_HEAD,
            [69, 89],
            [28, 22, 28, 44],
        ),
        LimeGrass => model(
            [[179, 193, 126], [191, 216, 74], [182, 205, 93]],
            Fan,
            FIN_SPOTS,
            [66, 88],
            [28, 22, 24, 39],
        ),
        BlackGoldBhb => model(
            [[142, 138, 117], [244, 200, 85], [215, 179, 100]],
            Fan,
            HALF_BLACK | BOLD_RAYS | DARK_RIM,
            [62, 81],
            [28, 22, 20, 34],
        ),
        StarGalaxy => model(
            [[57, 63, 89], [47, 47, 78], [52, 57, 84]],
            Fan,
            FIN_SPOTS | DARK_RIM,
            [62, 83],
            [28, 22, 21, 36],
        ),
        BlueDragon => model(
            [[98, 156, 171], [129, 195, 212], [110, 163, 184]],
            Fan,
            COBRA | BOLD_RAYS,
            [67, 88],
            [28, 22, 25, 42],
        ),
        RedRibbon => model(
            [[98, 158, 178], [234, 85, 39], [131, 169, 191]],
            Fan,
            RIBBON,
            [69, 80],
            [28, 22, 33, 55],
        ),
        SmokyTurquoise => model(
            [[146, 165, 154], [116, 150, 155], [173, 199, 194]],
            Triangle,
            SHEER_FINS,
            [53, 68],
            [28, 22, 13, 34],
        ),
        NeonBlue => model(
            [[224, 220, 196], [103, 178, 226], [154, 211, 233]],
            Triangle,
            0,
            [53, 72],
            [28, 22, 14, 34],
        ),
        RainbowFan => model(
            [[174, 178, 192], [102, 153, 189], [166, 172, 188]],
            Fan,
            BOLD_RAYS,
            [46, 75],
            [28, 22, 14, 28],
        ),
        DragonTuxedo => model(
            [[148, 147, 131], [238, 166, 63], [219, 153, 87]],
            Fan,
            HALF_BLACK | TIGER_BANDS,
            [64, 87],
            [28, 22, 23, 37],
        ),
        NeonRed => model(
            [[223, 192, 192], [211, 99, 79], [206, 132, 132]],
            Fan,
            SHEER_FINS,
            [57, 78],
            [28, 22, 22, 36],
        ),
        MetallicVioletNeon => model(
            [[172, 134, 121], [170, 112, 78], [192, 143, 126]],
            Fan,
            METAL_HEAD | FINE_LACE,
            [53, 78],
            [28, 22, 19, 35],
        ),
        VioletNeon => model(
            [[176, 184, 204], [78, 71, 145], [102, 110, 159]],
            Fan,
            0,
            [57, 80],
            [28, 22, 17, 33],
        ),
        FlameCobra => model(
            [[225, 198, 163], [231, 187, 68], [222, 169, 97]],
            Fan,
            COBRA | GOLD_PEDUNCLE,
            [51, 74],
            [28, 22, 17, 32],
        ),
        GreenMosaic => model(
            [[192, 192, 176], [207, 213, 143], [195, 202, 156]],
            Triangle,
            MOSAIC | SHEER_FINS,
            [52, 66],
            [28, 22, 16, 31],
        ),
        GoldenDoubleSword => model(
            [[218, 197, 164], [187, 186, 152], [172, 191, 204]],
            DoubleSword,
            SHEER_FINS,
            [75, 40],
            [28, 22, 19, 34],
        ),
        BlackCobra => model(
            [[185, 184, 174], [51, 55, 66], [94, 98, 99]],
            Fan,
            COBRA,
            [61, 75],
            [28, 22, 18, 32],
        ),
        LeopardCobra => model(
            [[190, 183, 143], [243, 221, 159], [183, 185, 161]],
            Triangle,
            COBRA | TIGER_BANDS,
            [54, 75],
            [28, 22, 16, 29],
        ),
        DragonHead => model(
            [[69, 88, 87], [228, 129, 73], [207, 142, 104]],
            Fan,
            METAL_HEAD | FIN_SPOTS | BOLD_RAYS,
            [56, 79],
            [29, 23, 18, 36],
        ),
        WorkshopPurpleDragon => model(
            [[107, 116, 153], [236, 119, 32], [57, 43, 74]],
            Fan,
            METAL_HEAD | FIN_SPOTS | DARK_RIM,
            [52, 80],
            [29, 21, 18, 33],
        ),
        WorkshopAlbinoRedRose => model(
            [[232, 207, 162], [240, 90, 30], [230, 108, 56]],
            Fan,
            0,
            [59, 83],
            [28, 21, 18, 36],
        ),
        WorkshopMagnoliaTiger => model(
            [[173, 169, 148], [227, 209, 81], [167, 166, 116]],
            Fan,
            HALF_BLACK | TIGER_BANDS | DARK_RIM,
            [71, 94],
            [29, 23, 23, 43],
        ),
        WorkshopSilveradoBlue => model(
            [[114, 166, 200], WORKSHOP_SILVERADO_TAIL, [68, 119, 165]],
            Triangle,
            PEARL,
            [73, 90],
            [29, 22, 23, 43],
        ),
        WorkshopHalfBlackRedRose => model(
            [WORKSHOP_RED_ROSE_BODY, [196, 45, 17], [177, 54, 29]],
            Fan,
            0,
            [65, 91],
            [30, 23, 21, 36],
        ),
        WorkshopSilveradoRed => model(
            [[209, 207, 196], [228, 68, 26], [205, 82, 47]],
            Triangle,
            0,
            [60, 76],
            [28, 21, 19, 35],
        ),
        WorkshopIvoryPurpleMosaic => model(
            [[193, 192, 169], [144, 149, 193], [151, 154, 198]],
            Fan,
            MOSAIC,
            [72, 88],
            [29, 22, 19, 37],
        ),
        WorkshopBlueMetalSnakeskin => model(
            [[132, 150, 138], [57, 111, 201], [94, 151, 216]],
            Triangle,
            METAL_HEAD | COBRA | GOLD_PEDUNCLE,
            [74, 86],
            [28, 21, 20, 36],
        ),
        WorkshopViennaRoundtail => model(
            [[150, 149, 110], [197, 153, 74], [174, 145, 99]],
            Round,
            FIN_SPOTS | BOLD_RAYS,
            [42, 64],
            [25, 20, 17, 34],
        ),
        WorkshopYellowSaddleback => model(
            [WORKSHOP_SADDLEBACK_BODY, WORKSHOP_SADDLEBACK_TAIL, WORKSHOP_SADDLEBACK_DORSAL],
            Lyre,
            HALF_BLACK | BOLD_RAYS,
            [61, 53],
            [25, 20, 16, 32],
        ),
        WorkshopElTigre => model(
            [[159, 185, 91], [151, 164, 99], [151, 162, 112]],
            Round,
            WILD_PATCHES | PEARL | SHEER_FINS,
            [32, 57],
            [23, 19, 14, 26],
        ),
        WorkshopDragonImport => model(
            [[169, 173, 122], [45, 47, 37], [61, 66, 58]],
            Fan,
            MOSAIC | BOLD_RAYS,
            [51, 83],
            [30, 25, 19, 33],
        ),
        WorkshopDragonTrioBlue => model(
            [[141, 169, 159], [39, 47, 79], [91, 109, 170]],
            Fan,
            PEARL | FINE_LACE | BOLD_RAYS,
            [60, 86],
            [27, 22, 19, 37],
        ),
        ViennaEmerald => model(
            [[83, 150, 126], [145, 199, 185], [168, 209, 199]],
            Triangle,
            FIN_SPOTS | BOLD_RAYS,
            [49, 73],
            [28, 22, 20, 40],
        ),
        GoldTopSword => model(
            [[165, 158, 112], [224, 175, 63], [205, 177, 81]],
            UpperSword,
            MOSAIC,
            [93, 43],
            [28, 22, 20, 35],
        ),
        MoscowAlbino => model(
            [[235, 181, 170], [223, 160, 189], [226, 166, 192]],
            Fan,
            SHEER_FINS,
            [69, 88],
            [29, 22, 23, 41],
        ),
        BerlinHalfBlackRed => model(
            [BERLIN_BODY, [205, 30, 24], [170, 32, 28]],
            Fan,
            HALF_BLACK,
            [63, 82],
            [28, 22, 20, 40],
        ),
        Malachite => model(
            [[43, 99, 83], [87, 187, 159], [53, 129, 115]],
            Fan,
            DARK_RIM,
            [63, 90],
            [27, 22, 26, 36],
        ),
        SkyRedAlbino => model(
            [[235, 88, 60], [250, 53, 18], [166, 166, 205]],
            Fan,
            0,
            [70, 94],
            [28, 22, 27, 41],
        ),
        PlatinumAlbino => model(
            [[231, 222, 192], PLATINUM_CAUDAL, PLATINUM_DORSAL],
            Fan,
            SHEER_FINS,
            [65, 82],
            [28, 23, 21, 37],
        ),
        RedLace => model(
            [[172, 174, 154], [160, 28, 32], [150, 30, 34]],
            Triangle,
            FINE_LACE,
            [68, 81],
            [29, 22, 21, 37],
        ),
        RedMoscow => model(
            [[218, 44, 34], [228, 33, 27], [212, 43, 32]],
            Fan,
            0,
            [66, 90],
            [29, 23, 25, 41],
        ),
        RedKoiAlbino => model(
            [[249, 189, 244], [246, 62, 22], [232, 95, 57]],
            Fan,
            KOI_CAP | SHEER_BODY,
            [53, 70],
            [27, 24, 16, 30],
        ),
        RedKoiBlond => model(
            [[238, 203, 133], [246, 76, 19], [230, 111, 40]],
            Fan,
            KOI_CAP,
            [48, 69],
            [26, 23, 15, 29],
        ),
        FullRedAlbino => model(
            [[230, 45, 28], [235, 35, 26], [235, 40, 28]],
            Fan,
            0,
            [65, 88],
            [29, 23, 32, 49],
        ),
        SpanishMosaic => model(
            [[189, 204, 217], [253, 129, 25], [235, 142, 54]],
            Triangle,
            HALF_BLACK | MOSAIC,
            [73, 82],
            [28, 22, 29, 45],
        ),
        DumboRedMosaic => model(
            [RED_MOSAIC_BODY, DUMBO_RED_MOSAIC_TAIL, DUMBO_RED_MOSAIC_DORSAL],
            Fan,
            HALF_BLACK | MOSAIC | TIGER_BANDS | DUMBO,
            [72, 95],
            [30, 24, 33, 49],
        ),
        BlueEagle => model(
            [[137, 180, 218], [122, 146, 184], [101, 141, 198]],
            Fan,
            BOLD_RAYS | DARK_RIM,
            [68, 95],
            [28, 21, 24, 43],
        ),
        SkyBlueAlbino => model(
            [[239, 222, 200], [119, 186, 242], [128, 194, 239]],
            Triangle,
            SHEER_BODY,
            [68, 85],
            [28, 22, 28, 41],
        ),
        YellowPlatinumAlbino => model(
            [[239, 216, 168], [252, 204, 23], [245, 219, 78]],
            Triangle,
            0,
            [58, 78],
            [28, 21, 22, 38],
        ),
        PinkAlbino => model(
            [[244, 213, 225], [168, 169, 232], [174, 183, 239]],
            Fan,
            SHEER_BODY,
            [72, 95],
            [23, 26, 36, 45],
        ),
        YellowCobraAlbino => model(
            [[244, 208, 143], [243, 194, 54], [222, 182, 87]],
            Triangle,
            COBRA | SHEER_BODY,
            [62, 83],
            [28, 22, 18, 29],
        ),
        RedLutino => model(
            [[245, 75, 29], [253, 78, 17], [238, 60, 22]],
            Fan,
            0,
            [61, 86],
            [29, 22, 27, 42],
        ),
        MoscowFiligree => model(
            [[79, 83, 97], [242, 98, 45], [228, 91, 48]],
            Fan,
            METAL_HEAD | FINE_LACE,
            [62, 92],
            [29, 22, 37, 49],
        ),
        GalaxyTigerShow => model(
            [[111, 177, 193], [250, 195, 32], [173, 178, 119]],
            Triangle,
            TIGER_BANDS | DARK_RIM,
            [61, 87],
            [27, 22, 25, 39],
        ),
        WildDoubleSword => model(
            [[113, 164, 180], [111, 166, 207], [139, 151, 141]],
            DoubleSword,
            WILD_PATCHES | SHEER_FINS,
            [95, 36],
            [24, 19, 15, 26],
        ),
        WildLowerSword => model(
            [[177, 169, 124], [141, 172, 186], [175, 188, 169]],
            LowerSword,
            WILD_PATCHES | SHEER_FINS,
            [83, 35],
            [24, 19, 12, 23],
        ),
        _ => return dat_guppy::profile(strain).or_else(|| fish_ua::profile(strain)),
    })
}
