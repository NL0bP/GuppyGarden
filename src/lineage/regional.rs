use super::{Strain, TailForm, appearance::*};
mod dat_guppy;
pub(super) mod fin_proportions;
mod fish_ua;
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
// Original pigment copies in saved OT-162 stocks and their descendants.
pub(super) const WILD_SWORD_BODY: [u8; 3] = [113, 164, 180];
pub(super) const WILD_SWORD_CAUDAL: [u8; 3] = [111, 166, 207];
pub(super) const WILD_SWORD_DORSAL: [u8; 3] = [139, 151, 141];

// The lateral sheen is visible separately from the cheeks and base body
// colour. The earlier palette keys cover the pigment copies in saved families.
pub(super) fn sire_body_accent(copy: [u8; 3]) -> Option<[u8; 3]> {
    Some(match copy {
        [159, 158, 111] | [191, 81, 75] => [91, 157, 151], // Zeke 2:02
        [130, 152, 186] | [98, 156, 171] => [94, 139, 188], // Fish UA 2:12
        [116, 147, 186] => [58, 68, 128],                  // Dat MS8
        [160, 157, 132] | [148, 157, 155] => [96, 95, 98], // Fish UA 3:04
        [197, 205, 218] => [70, 115, 177],                 // Dat MS34
        [139, 166, 176] => [47, 105, 139],                 // Dat MS35
        [142, 146, 149] => [102, 127, 120],                // Fish UA 3:04
        WILD_SWORD_BODY => [149, 169, 193],                // OT-162, 5:05.
        _ => return zeke::sire_body_accent(copy),
    })
}

pub(super) fn sire_caudal_accent(copy: [u8; 3]) -> Option<[u8; 3]> {
    Some(match copy {
        [47, 43, 115] | [56, 66, 169] => [38, 35, 69], // dark rim, Dat MS8
        [62, 65, 139] | [129, 195, 212] => [113, 109, 161], // blue-violet margin, Fish UA 2:12
        [223, 209, 120] => [147, 205, 199],            // Dat MS26
        [209, 205, 150] => [129, 151, 196],            // Dat MS39
        [173, 161, 190] | [228, 205, 144] => [159, 196, 223], // Dat MS52
        _ => return zeke::sire_caudal_accent(copy),
    })
}

// These catalogued fish localize inherited markings differently on their
// own pigment. Restrict changes to two associated copies: a different web
// or body in an outcross retains the independently inherited marking.
pub(super) fn specimen_ornaments(
    body: super::Pair<Option<[u8; 3]>>,
    fin: super::Pair<[u8; 3]>,
    sex: crate::Sex,
    mut marks: u32,
) -> u32 {
    let web = |matches: fn([u8; 3]) -> bool| matches(fin.0) && matches(fin.1);
    let flank =
        |matches: fn([u8; 3]) -> bool| body.0.is_some_and(matches) && body.1.is_some_and(matches);
    // Dat MS28/MS31, both sexes: isolated blue-black spots on a pale web
    // with an independent snakeskin flank.
    if web(|copy| matches!(copy, [166, 180, 210] | [159, 174, 207]))
        && marks & (MOSAIC | COBRA) == (MOSAIC | COBRA)
    {
        marks = (marks & !MOSAIC) | SPARSE_TAIL_SPOTS;
    }
    if sex == crate::Sex::Dam {
        // The Asia PF dam at 2:20 has small pectorals and fine grey caudal
        // rays, although her stored dumbo and mosaic markers pass to her sons.
        if web(|copy| copy == [182, 198, 206]) && marks & DUMBO != 0 {
            marks &= !MOSAIC;
            if flank(|copy| copy == [155, 164, 164]) {
                marks &= !DUMBO;
            }
        }
        return marks;
    }
    if web(|copy| copy == [219, 159, 58]) && marks & MOSAIC != 0 {
        marks |= GRASS_STIPPLE;
    }
    if web(|copy| matches!(copy, [62, 65, 139] | [129, 195, 212])) && marks & COBRA != 0 {
        marks &= !BOLD_RAYS;
    }
    if web(|copy| matches!(copy, [47, 43, 115] | [56, 66, 169])) && marks & STREAKS != 0 {
        marks = (marks & !STREAKS) | COBRA;
    }
    if flank(|copy| matches!(copy, [167, 174, 178] | [57, 66, 86])) && marks & METAL_HEAD != 0 {
        marks |= COBRA;
    }
    if flank(|copy| copy == [197, 205, 218]) && marks & (HALF_BLACK | DUMBO) == (HALF_BLACK | DUMBO)
    {
        marks = (marks & !HALF_BLACK) | METAL_HEAD;
    }
    if flank(|copy| matches!(copy, [216, 177, 178] | [194, 130, 193])) && marks & ALBINO != 0 {
        marks &= !METAL_HEAD;
    }
    if web(|copy| matches!(copy, [236, 119, 32] | [236, 138, 49]))
        && marks & (FIN_SPOTS | METAL_HEAD | DARK_RIM) == (FIN_SPOTS | METAL_HEAD | DARK_RIM)
    {
        marks = (marks & !(FIN_SPOTS | DARK_RIM)) | HALF_BLACK;
    }
    if flank(|copy| matches!(copy, [159, 185, 91] | [172, 170, 147])) && marks & WILD_PATCHES != 0 {
        marks &= !PEARL;
    }
    marks
}

pub(super) fn plain_cobra_caudal(copy: [u8; 3], sex: crate::Sex) -> bool {
    // The dams of MS37, MS40, MS42, MS52 and MS57 have clear or smoky rays.
    let plain_dam = sex == crate::Sex::Dam
        && matches!(
            copy,
            [228, 144, 98]
                | [233, 185, 89]
                | [201, 140, 88]
                | [230, 194, 108]
                | [228, 205, 144]
                | [173, 161, 190]
                | [216, 212, 146]
        );
    // Dat Guppy MS12, MS46 and MS53 and the Fish UA red-tail have a netted flank,
    // with an even field of pigment between the caudal rays.
    // Modern and earlier red-tail stocks. Their flank net does not continue
    // into the brick/scarlet web (Fish UA 3:04; Dat MS46).
    let red_tail = matches!(
        copy,
        [165, 50, 32] | [185, 30, 25] | [189, 88, 55] | [233, 100, 51] | [249, 92, 24]
    );
    // Fish UA blue dragon and galaxy, Dat MS8 and the male parent at 5:18
    // in the Workshop Blue Metal cross all show visible, unnetted blue rays.
    let blue_tail = matches!(
        copy,
        [54, 53, 91]
            | [84, 111, 157]
            | [62, 65, 139]
            | [129, 195, 212]
            | [47, 43, 115]
            | [56, 66, 169]
            | [57, 111, 201]
            | [46, 43, 57]
            | [166, 180, 210]
            | [159, 174, 207]
    );
    plain_dam || red_tail || blue_tail || zeke::plain_cobra_caudal(copy)
}

pub(super) fn pectoral_colour(copy: [u8; 3]) -> Option<[u8; 3]> {
    Some(match copy {
        [141, 174, 189] | [184, 194, 203] => [63, 135, 192], // Dat MS24 and MS25
        [197, 205, 218] => [39, 61, 123],                    // Panda ribbon, MS34
        [166, 177, 198] | RED_MOSAIC_BODY => [53, 48, 96],   // Fish UA 2:00
        [238, 128, 47] | [231, 196, 90] => [43, 46, 60],     // Dat MS9 and MS14
        _ => return zeke::pectoral_colour(copy),
    })
}

pub(super) fn albino_caudal_print(copy: [u8; 3]) -> Option<(u32, [u8; 3])> {
    Some(match copy {
        // Warm non-melanin reticulation visible against the light fan:
        // MS40, MS52 and Fish UA's Albino Yellow Lace at 3:16.
        [233, 185, 89] | [201, 140, 88] => (FINE_LACE, [242, 216, 161]),
        [228, 205, 144] | [173, 161, 190] => (FINE_LACE, [250, 220, 152]),
        [239, 206, 69] => (FINE_LACE, [186, 139, 69]),
        _ => return zeke::albino_caudal_print(copy),
    })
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
            [[168, 161, 185], [91, 82, 147], [117, 113, 162]],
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
            [[159, 158, 111], [223, 91, 55], [207, 108, 72]],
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
            [[167, 174, 178], [46, 43, 57], [49, 52, 66]],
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
            [[130, 152, 186], [62, 65, 139], [89, 92, 161]],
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
            [[180, 182, 183], [236, 138, 49], [119, 92, 93]],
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
            [[209, 207, 196], [226, 161, 63], [221, 152, 57]],
            Fan,
            0,
            [55, 96],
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
            [
                WORKSHOP_SADDLEBACK_BODY,
                WORKSHOP_SADDLEBACK_TAIL,
                WORKSHOP_SADDLEBACK_DORSAL,
            ],
            Lyre,
            HALF_BLACK | BOLD_RAYS,
            [61, 53],
            [25, 20, 16, 32],
        ),
        WorkshopElTigre => model(
            [[172, 170, 147], [151, 151, 136], [158, 155, 143]],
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
            [25, 27, 16, 30],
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
            [
                RED_MOSAIC_BODY,
                DUMBO_RED_MOSAIC_TAIL,
                DUMBO_RED_MOSAIC_DORSAL,
            ],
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
            [WILD_SWORD_BODY, WILD_SWORD_CAUDAL, WILD_SWORD_DORSAL],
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

#[cfg(test)]
mod atlas_specimens {
    use super::*;
    use crate::{Sex, lineage::Genome};

    fn sire(strain: Strain) -> Appearance {
        Genome::founder(strain, Sex::Sire).appearance(Sex::Sire)
    }

    #[test]
    fn colour_refinements_preserve_the_founder_markers_in_archived_families() {
        use Strain::*;
        for (strain, inherited) in [
            (BlueDragon, COBRA | BOLD_RAYS),
            (BlueGalaxy, METAL_HEAD | STREAKS),
            (MetalBlack, METAL_HEAD),
            (PandaDumboRibbon, DUMBO | HALF_BLACK | RIBBON),
            (AlbinoYellowMetalLace, METAL_HEAD | COBRA | SHEER_BODY),
            (WorkshopPurpleDragon, METAL_HEAD | FIN_SPOTS | DARK_RIM),
            (WorkshopElTigre, WILD_PATCHES | PEARL | SHEER_FINS),
        ] {
            assert_eq!(profile(strain).unwrap().ornaments, inherited, "{strain:?}");
        }
    }

    #[test]
    fn archived_fins_and_independent_motifs_survive_an_outcross() {
        use super::super::Pair;
        use rand::{SeedableRng, rngs::StdRng};

        let current = Genome::founder(Strain::BlueDragon, Sex::Sire);
        let mut saved = serde_json::to_value(current).unwrap();
        saved["selection"]["fin"] = serde_json::json!([[129, 195, 212], [129, 195, 212]]);
        let older: Genome = serde_json::from_value(saved).unwrap();
        assert!(older.matches_founder_loci(current));
        assert_eq!(older.appearance(Sex::Sire).caudal_cobra_strength, 0);

        let other = Genome::founder(Strain::DragonHead, Sex::Dam);
        let son = Genome::offspring(other, older, Sex::Sire, &mut StdRng::seed_from_u64(132));
        assert!(son.possible_child(other, older, Sex::Sire));
        // A single Dragon copy expresses half the caudal reticulation and
        // leaves the spotted, ray-marked pattern of the other stock visible.
        let look = son.appearance(Sex::Sire);
        assert_eq!(look.caudal_cobra_strength, 128);
        assert_eq!(
            look.ornaments & (BOLD_RAYS | FIN_SPOTS),
            BOLD_RAYS | FIN_SPOTS
        );
        let marks = HALF_BLACK | DUMBO | FINE_LACE;
        let pigment = Pair(Some([197, 205, 218]), Some([57, 66, 86]));
        assert_eq!(
            specimen_ornaments(pigment, Pair::same([0; 3]), Sex::Sire, marks),
            marks
        );
    }

    #[test]
    fn the_asia_pf_dam_and_dat_koi_have_distinct_caudal_patterns() {
        let female = |strain| Genome::founder(strain, Sex::Dam).appearance(Sex::Dam);
        assert_eq!(female(Strain::DumboMosaic).ornaments & (MOSAIC | DUMBO), 0);
        assert_eq!(
            sire(Strain::DumboMosaic).ornaments & (MOSAIC | DUMBO),
            MOSAIC | DUMBO
        );
        for stock in [Strain::BlueKoiSnakeskin, Strain::ShortBlueKoiSnakeskin] {
            for look in [sire(stock), female(stock)] {
                assert_eq!(
                    look.ornaments & (MOSAIC | SPARSE_TAIL_SPOTS),
                    SPARSE_TAIL_SPOTS
                );
                assert_eq!(look.caudal_cobra_strength, 0);
            }
        }
    }

    #[test]
    fn blue_highlights_follow_the_individual_body_and_fin_pigments() {
        let red = sire(Strain::RedMosaic);
        let flank = red
            .body_accent
            .expect("Zeke's red mosaic has a blue-green lateral sheen");
        assert!(flank[1] > flank[0] && flank[2] > flank[0]);
        let male = sire(Strain::GoldTuxedoRibbon);
        let outer = male.fin_accent.expect("MS26 has a blue-green distal web");
        assert!(outer[2] > outer[0] && outer[1] > outer[0]);
        assert!(male.fin[0] > male.fin[2]);
        assert!(
            Genome::founder(Strain::RedMosaic, Sex::Dam)
                .appearance(Sex::Dam)
                .body_accent
                .is_none()
        );
    }

    #[test]
    fn blue_sapphire_male_has_a_silver_flank_and_a_lavender_fan_inside_the_dark_rim() {
        let male = sire(Strain::BlueSapphire);
        assert!(male.body[0] > 170 && male.body[2].saturating_sub(male.body[0]) < 50);
        assert!(male.fin[0] > 145 && (20..76).contains(&male.fin[2].saturating_sub(male.fin[0])));
        assert_ne!(male.ornaments & DARK_RIM, 0);
        let dam = Genome::founder(Strain::BlueSapphire, Sex::Dam).appearance(Sex::Dam);
        assert!(male.fin[0] > dam.fin[0] + 30);
    }

    #[test]
    fn dragon_and_galaxy_have_blue_fins_with_unprinted_centres() {
        for strain in [
            Strain::BlueDragon,
            Strain::BlueGalaxy,
            Strain::WorkshopBlueMetalSnakeskin,
        ] {
            let fish = sire(strain);
            assert!(
                i16::from(fish.fin[2]) - i16::from(fish.fin[1]) > 48,
                "{strain:?}: {:?}",
                fish.fin
            );
            assert_eq!(
                fish.ornaments & (BOLD_RAYS | STREAKS | MOSAIC),
                0,
                "{strain:?}"
            );
            if fish.ornaments & COBRA != 0 {
                assert_eq!(fish.caudal_cobra_strength, 0, "{strain:?}");
            }
        }
    }

    #[test]
    fn mosaic_flanks_and_fans_have_separate_pigments() {
        let red = sire(Strain::RedMosaic);
        assert!(red.body[1] > red.body[2] && red.body[1].abs_diff(red.body[0]) < 45);
        assert!(red.fin[0] > red.fin[1] && red.fin[0] > red.fin[2]);
        let purple = sire(Strain::PurpleMosaic);
        assert!(purple.body[2].abs_diff(purple.body[1]) < 32);
        assert!(purple.fin[2] > purple.fin[1] && purple.fin[1] < 108);
    }

    #[test]
    fn dat_ribbon_males_have_distinct_flanks_and_pigmented_ears() {
        let dark = sire(Strain::DarkBlueRibbon);
        assert!(dark.body.into_iter().max().unwrap() < 90);
        let panda = sire(Strain::PandaDumboRibbon);
        assert_eq!(panda.ornaments & HALF_BLACK, 0);
        let pectoral = panda.pectoral.unwrap();
        assert!(pectoral[2] > pectoral[0] && pectoral[2] > pectoral[1]);
        let metal = sire(Strain::AlbinoYellowMetalLace);
        assert!(metal.body[0] > metal.body[1] && metal.body[2] > metal.body[1]);
        assert!(metal.albino_caudal_print.is_some());
    }

    #[test]
    fn workshop_fish_match_the_identified_parental_sex() {
        let purple = sire(Strain::WorkshopPurpleDragon);
        assert_eq!(purple.ornaments & (FIN_SPOTS | HALF_BLACK), HALF_BLACK);
        let silverado = sire(Strain::WorkshopSilveradoRed);
        assert_eq!(silverado.tail_form, TailForm::Fan);
        assert!(silverado.fin[1] > 115 && silverado.fin[1] > silverado.fin[2]);
        let tigre = sire(Strain::WorkshopElTigre);
        assert!(tigre.body[1].abs_diff(tigre.body[2]) < 45);
        assert_ne!(tigre.ornaments & WILD_PATCHES, 0);
    }
}
