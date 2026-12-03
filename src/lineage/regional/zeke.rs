use super::{Profile, model};
use crate::lineage::{TailForm, TailForm::*, appearance::*};
use crate::localization::pick;
use serde::{Deserialize, Serialize};

// Founder palettes are body, caudal and dorsal, sampled separately from the
// specimen. Measured fin silhouettes are recorded in docs/visual-review/zeke-fin-shapes.tsv.
// The founder allele ranges remain game reconstructions.
macro_rules! lines {
    ($( $id:ident, $ru:literal, $en:literal,
        $palette:expr, $form:ident, $marks:expr, $tail:expr, $body:expr; )+) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
        pub enum ZekeLine { $( $id, )+ }

        impl ZekeLine {
            pub(crate) fn label(self) -> &'static str {
                match self { $(Self::$id => pick($ru, $en),)+ }
            }

            pub(super) fn profile(self) -> Profile {
                match self { $(Self::$id => model($palette, $form, $marks, $tail, $body),)+ }
            }
        }
    }
}

lines! {
    MoscowPurple, "Московская фиолетовая", "Purple Moscow",
        [[81, 162, 146], [86, 55, 114], [87, 82, 114]], Fan, PEARL, [60, 76], [28, 22, 19, 32];
    MoscowGreen, "Московская зелёная", "Green Moscow",
        [[96, 187, 130], [109, 214, 157], [101, 184, 128]], Fan, PEARL, [60, 76], [28, 22, 19, 32];
    AlbinoBlueMoscow, "Голубая московская альбинос", "Albino Blue Moscow",
        [[249, 232, 190], [50, 131, 174], [107, 181, 192]], Fan, PEARL, [61, 78], [28, 22, 19, 32];
    MoscowWhite, "Московская белая", "White Moscow",
        [[232, 242, 234], [206, 219, 210], [238, 250, 246]], Fan, PEARL, [59, 74], [28, 22, 18, 32];
    HalfBlackYellow, "Получёрная жёлтая", "Half Black Yellow",
        [[160, 178, 130], [232, 249, 107], [225, 248, 134]], Fan, HALF_BLACK, [60, 76], [28, 22, 19, 32];
    HalfBlackRedRose, "Получёрная красная роза", "Half Black Red Rose",
        [[83, 121, 135], [97, 6, 1], [146, 18, 7]], Fan, HALF_BLACK, [63, 80], [28, 22, 20, 32];
    HalfBlackBlack, "Получёрная чёрная", "Half Black Black",
        [[103, 104, 107], [39, 37, 48], [43, 43, 54]], Fan, HALF_BLACK, [60, 76], [28, 22, 19, 32];
    RedDragon, "Красный дракон", "Red Dragon",
        [[160, 183, 217], [157, 51, 29], [161, 109, 90]], Fan, MOSAIC, [62, 79], [28, 22, 20, 32];
    PlatinumRedDragon, "Платиновый красный дракон", "Platinum Red Dragon",
        [[170, 176, 203], [218, 72, 48], [139, 162, 190]], Fan, MOSAIC | PEARL, [62, 78], [28, 22, 19, 32];
    MetalYellowDragon, "Металлический жёлтый дракон", "Metal Yellow Dragon",
        [[114, 197, 171], [219, 224, 99], [179, 201, 125]], Fan, MOSAIC | METAL_HEAD, [59, 74], [28, 22, 18, 32];
    YellowMosaic, "Жёлтая мозаика", "Yellow Mosaic",
        [[104, 183, 165], [220, 211, 48], [229, 220, 44]], Triangle, MOSAIC, [66, 85], [28, 22, 20, 32];
    PlatinumRedMosaic, "Платиновая красная мозаика", "Platinum Red Mosaic",
        [[119, 206, 176], [205, 54, 56], [195, 73, 77]], Triangle, MOSAIC | PEARL, [63, 80], [28, 22, 18, 32];
    BlueMosaic, "Синяя мозаика", "Blue Mosaic",
        [[159, 159, 226], [141, 137, 216], [232, 126, 77]], Triangle, MOSAIC, [62, 79], [28, 22, 18, 32];
    ChiliMosaic, "Мозаика чили", "Chili Mosaic",
        [[130, 62, 119], [152, 48, 57], [135, 41, 93]], Triangle, MOSAIC, [63, 81], [28, 22, 18, 32];
    PandoraBlueMosaic, "Синяя мозаика Пандора", "Pandora Blue Mosaic",
        [[139, 151, 175], [178, 187, 207], [126, 136, 161]], Triangle, MOSAIC, [63, 81], [28, 22, 18, 32];
    PlatinumIvoryMosaic, "Платиновая мозаика айвори", "Platinum Ivory Mosaic",
        [[204, 225, 88], [128, 184, 207], [174, 227, 231]], Triangle, MOSAIC | PEARL, [67, 86], [28, 22, 20, 32];
    MetalBlueLace, "Металлическое синее кружево", "Metal Blue Lace",
        [[143, 158, 201], [200, 208, 244], [98, 124, 159]], Triangle, FINE_LACE | METAL_HEAD, [64, 82], [28, 22, 19, 32];
    MetalRedLace, "Металлическое красное кружево", "Metal Red Lace",
        [[152, 127, 123], [180, 60, 40], [170, 70, 45]], Triangle, FINE_LACE | METAL_HEAD, [64, 81], [28, 22, 18, 32];
    MetalYellowLace, "Металлическое жёлтое кружево", "Metal Yellow Lace",
        [[158, 188, 224], [189, 181, 137], [149, 160, 162]], Triangle, FINE_LACE | METAL_HEAD, [66, 85], [28, 22, 20, 32];
    BlackLace, "Чёрное кружево", "Black Lace",
        [[179, 192, 198], [35, 38, 45], [40, 44, 52]], Triangle, FINE_LACE, [72, 93], [28, 22, 22, 32];
    MetalBlackLace, "Металлическое чёрное кружево", "Metal Black Lace",
        [[98, 103, 97], [40, 42, 48], [83, 90, 108]], Triangle, FINE_LACE | METAL_HEAD, [69, 89], [28, 22, 21, 32];
    MetalBlackLaceDark, "Металлическое чёрное кружево · тёмный вариант", "Metal Black (New Version) Lace",
        [[98, 109, 93], [27, 28, 22], [46, 49, 42]], Triangle, FINE_LACE | METAL_HEAD, [59, 76], [28, 22, 17, 32];
    JapanBlueGrass, "Японская голубая трава", "Japanese Blue Grass",
        [[219, 247, 185], [133, 205, 224], [182, 227, 224]], Triangle, GRASS_STIPPLE, [66, 85], [28, 22, 19, 32];
    JapanRedGrass, "Японская красная трава", "Japanese Red Grass",
        [[238, 225, 166], [229, 214, 208], [246, 213, 178]], Triangle, GRASS_STIPPLE, [65, 83], [28, 22, 19, 32];
    PurpleGrass, "Фиолетовая трава", "Purple Grass",
        [[197, 204, 223], [174, 167, 201], [175, 178, 229]], Triangle, GRASS_STIPPLE, [63, 80], [28, 22, 18, 32];
    PinkGrass, "Розовая трава", "Pink Grass",
        [[137, 202, 192], [214, 124, 161], [155, 133, 172]], Triangle, GRASS_STIPPLE, [67, 86], [28, 22, 20, 32];
    GalaxyOrangeGrass, "Оранжевая трава галактика", "Galaxy Orange Grass",
        [[250, 239, 175], [216, 168, 104], [245, 238, 132]], Triangle, GRASS_STIPPLE | METAL_HEAD, [65, 84], [28, 22, 19, 32];
    GreyCherryPinkGrass, "Серо-вишнёвая розовая трава", "Grey Cherry Pink Grass",
        [[214, 200, 172], [148, 155, 205], [166, 203, 197]], Triangle, GRASS_STIPPLE, [67, 86], [28, 22, 20, 32];
    RedSnakeskin, "Красная змеиная кожа", "Red Snakeskin",
        [[242, 186, 99], [206, 58, 12], [238, 81, 14]], Fan, COBRA, [60, 76], [28, 22, 19, 32];
    MetalRedSnakeskin, "Металлическая красная змеиная кожа", "Metal Red Snakeskin",
        [[198, 111, 68], [137, 31, 18], [157, 20, 14]], Fan, COBRA | METAL_HEAD, [58, 73], [28, 22, 18, 32];
    BlueSnakeskin, "Синяя змеиная кожа", "Blue Snakeskin",
        [[77, 108, 152], [138, 176, 240], [110, 145, 222]], Fan, COBRA, [59, 74], [28, 22, 18, 32];
    MetalBlueSnakeskin, "Металлическая синяя змеиная кожа", "Metal Blue Snakeskin",
        [[138, 148, 173], [151, 202, 221], [169, 202, 223]], Fan, COBRA | METAL_HEAD, [63, 81], [28, 22, 20, 32];
    MetalBlueTailSnakeskin, "Металлическая змеиная кожа с синим хвостом", "Metal Blue Tail Snakeskin",
        [[95, 112, 130], [66, 94, 141], [86, 108, 122]], Fan, COBRA | METAL_HEAD, [54, 67], [28, 22, 16, 32];
    MetalBlackTailSnakeskin, "Металлическая змеиная кожа с чёрным хвостом", "Metal Black Tail Snakeskin",
        [[58, 58, 50], [45, 44, 39], [39, 38, 34]], Fan, COBRA | METAL_HEAD, [59, 75], [28, 22, 18, 32];
    MetalPurpleTailSnakeskin, "Металлическая змеиная кожа с фиолетовым хвостом", "Metal Purple Tail Snakeskin",
        [[207, 192, 195], [92, 88, 103], [224, 208, 211]], Fan, COBRA | METAL_HEAD, [65, 83], [28, 22, 21, 32];
    MetalBlackBlueTailSnakeskin, "Металлическая чёрная змеиная кожа с синим хвостом", "Metal Black Blue Tail Snakeskin",
        [[54, 75, 128], [76, 83, 111], [48, 57, 100]], Fan, COBRA | METAL_HEAD, [61, 78], [28, 22, 19, 32];
    GreenSnakeskin, "Зелёная змеиная кожа", "Green Snakeskin",
        [[137, 182, 123], [144, 181, 67], [164, 195, 127]], Fan, COBRA, [60, 76], [28, 22, 19, 32];
    YellowSnakeskin, "Жёлтая змеиная кожа", "Yellow Snakeskin",
        [[118, 224, 184], [160, 170, 84], [167, 169, 104]], Fan, COBRA, [56, 71], [28, 22, 17, 32];
    GoldSnakeskin, "Золотая змеиная кожа", "Gold Snakeskin",
        [[176, 156, 106], [223, 210, 114], [172, 155, 112]], Fan, COBRA, [62, 78], [28, 22, 19, 32];
    MetalYellowSnakeskin, "Металлическая жёлтая змеиная кожа", "Metal Yellow Snakeskin",
        [[225, 232, 181], [198, 192, 121], [203, 206, 161]], Fan, COBRA | METAL_HEAD, [60, 76], [28, 22, 19, 32];
    WhiteKingCobra, "Белая королевская кобра", "White King Cobra",
        [[170, 174, 177], [201, 205, 211], [181, 188, 194]], Triangle, COBRA, [57, 72], [28, 22, 18, 32];
    MetalBlackCobra, "Металлическая чёрная кобра", "Metal Black Cobra",
        [[81, 83, 124], [73, 78, 97], [60, 62, 101]], Triangle, COBRA | METAL_HEAD, [60, 77], [28, 22, 19, 32];
    MetalBlueKingCobra, "Металлическая синяя королевская кобра", "Metal Blue King Cobra",
        [[148, 109, 172], [176, 133, 208], [142, 124, 206]], Triangle, COBRA | METAL_HEAD, [62, 79], [28, 22, 19, 32];
    RedKingSpadeCobra, "Красная королевская кобра с лопатохвостым плавником", "Red King Coffer/Spade Tail Cobra",
        [[182, 168, 159], [201, 29, 25], [175, 127, 125]], Spade, COBRA, [56, 58], [28, 22, 18, 32];
    AlbinoBlueTopaz, "Голубой топаз альбинос", "Albino Blue Topaz",
        [[185, 181, 156], [50, 88, 173], [118, 169, 216]], Fan, 0, [63, 80], [28, 22, 20, 32];
    AlbinoBlueGrass, "Голубая трава альбинос", "Albino Blue Grass",
        [[209, 199, 191], [88, 108, 169], [101, 133, 171]], Fan, GRASS_STIPPLE, [64, 82], [28, 22, 20, 32];
    AlbinoBlueTuxedo, "Синий тукседо альбинос", "Albino Blue Tuxedo",
        [[218, 185, 144], [96, 129, 161], [110, 167, 186]], Fan, HALF_BLACK, [59, 74], [28, 22, 18, 32];
    AlbinoFullWhite, "Белоснежный альбинос", "Albino Full White",
        [[226, 229, 220], [214, 222, 211], [233, 236, 227]], Fan, 0, [59, 74], [28, 22, 18, 32];
    AlbinoRedLace, "Красное кружево альбинос", "Albino Red Lace",
        [[215, 179, 117], [204, 77, 32], [203, 76, 35]], Fan, FINE_LACE, [60, 76], [28, 22, 19, 32];
    AlbinoRedTopaz, "Красный топаз альбинос", "Albino Red Topaz",
        [[224, 228, 177], [183, 108, 15], [186, 209, 183]], Fan, 0, [59, 75], [28, 22, 18, 32];
    AlbinoRedGrass, "Красная трава альбинос", "Albino Red Grass",
        [[233, 194, 190], [218, 221, 211], [191, 172, 158]], Fan, GRASS_STIPPLE, [58, 74], [28, 22, 18, 32];
    AlbinoPlatinumRedtail, "Платиновый краснохвостый альбинос", "Albino Platinum Redtail",
        [[230, 232, 234], [235, 158, 43], [237, 226, 215]], Fan, PEARL, [60, 76], [28, 22, 19, 32];
    AlbinoRedPhoenix, "Красный феникс альбинос", "Albino Red Phoenix",
        [[164, 143, 88], [108, 58, 21], [170, 133, 81]], Fan, BOLD_RAYS, [62, 78], [28, 22, 19, 32];
    AlbinoJapanBlueRedTail, "Японский синий краснохвостый альбинос", "Albino Japan Blue Red Tail",
        [[248, 214, 198], [214, 87, 16], [232, 113, 55]], Fan, 0, [59, 74], [28, 22, 18, 32];
    AlbinoGermanYellow, "Немецкий жёлтый альбинос", "Albino German Yellow",
        [[215, 214, 141], [188, 205, 189], [192, 204, 156]], Fan, 0, [64, 81], [28, 22, 20, 32];
    AlbinoYellowKingCobra, "Жёлтая королевская кобра альбинос", "Albino Yellow King Cobra",
        [[233, 193, 98], [229, 171, 48], [230, 178, 79]], Fan, COBRA | TIGER_BANDS, [63, 80], [28, 22, 20, 32];
    AlbinoKohakuKoi, "Кохаку кои альбинос", "Albino Kohaku Koi",
        [[196, 138, 41], [131, 62, 5], [177, 135, 75]], Fan, KOI_CAP, [56, 71], [28, 22, 17, 32];
    AlbinoSnakeskinKoiRibbon, "Ленточный кои альбинос со змеиным рисунком", "Albino Snakeskin Koi Ribbon",
        [[245, 167, 33], [205, 0, 4], [239, 70, 11]], Fan, RIBBON | KOI_CAP | COBRA, [57, 72], [28, 22, 17, 32];
    AlbinoCherryPinkGrass, "Вишнёво-розовая трава альбинос", "Albino Cherry Pink Grass",
        [[227, 81, 141], [167, 63, 52], [192, 134, 164]], Fan, GRASS_STIPPLE, [67, 85], [28, 22, 21, 32];
    AlbinoGalaxyRedtail, "Краснохвостая галактика альбинос", "Albino Galaxy Redtail",
        [[168, 134, 109], [112, 181, 201], [151, 85, 36]], Fan, METAL_HEAD, [60, 76], [28, 22, 19, 32];
    AlbinoDragonMosaic, "Драконовая мозаика альбинос", "Albino Dragon Mosaic",
        [[225, 197, 175], [191, 175, 110], [225, 207, 169]], Fan, MOSAIC, [60, 76], [28, 22, 19, 32];
    AlbinoRoundTigerKing, "Круглохвостая тигровая королевская кобра альбинос", "Albino Tiger King Cobra Roundtail",
        [[209, 195, 146], [210, 187, 99], [198, 181, 110]], Round, COBRA | TIGER_BANDS, [48, 65], [28, 22, 18, 32];
    DumboRedDragon, "Красный дракон дамбо", "Dumbo Ear Red Dragon",
        [[220, 202, 55], [219, 159, 58], [239, 186, 82]], Fan, DUMBO | MOSAIC, [59, 75], [28, 22, 18, 32];
    DumboBlueLeopard, "Синий леопард дамбо", "Dumbo Blue Leopard",
        [[125, 160, 176], [147, 174, 194], [128, 164, 188]], Fan, DUMBO | FIN_SPOTS | BOLD_RAYS, [62, 79], [28, 22, 19, 32];
    DumboPlatinumRedMosaic, "Платиновая красная мозаика дамбо", "Dumbo Platinum Red Mosaic",
        [[220, 223, 232], [214, 96, 57], [185, 69, 44]], Fan, DUMBO | MOSAIC | PEARL, [61, 77], [28, 22, 19, 32];
    DumboSantaClaus, "Санта-Клаус дамбо", "Dumbo Santa Claus",
        [[165, 209, 196], [122, 68, 21], [198, 238, 230]], Fan, DUMBO | PEARL, [62, 79], [28, 22, 19, 32];
    DumboFullGold, "Золотой дамбо", "Dumbo Full Gold",
        [[216, 215, 109], [201, 211, 88], [218, 220, 181]], Fan, DUMBO, [60, 76], [28, 22, 19, 32];
    DumboBlueDragon, "Синий дракон дамбо", "Dumbo Blue Dragon",
        [[79, 139, 202], [28, 58, 120], [48, 115, 220]], Fan, DUMBO | MOSAIC, [61, 78], [28, 22, 19, 32];
    WhiteLeopard, "Белый леопард", "White Leopard",
        [[158, 160, 159], [207, 220, 223], [158, 174, 190]], Triangle, FIN_SPOTS | BOLD_RAYS, [61, 77], [28, 22, 19, 32];
    NeonBlueLeopard, "Неоново-голубой леопард", "Neon Blue Leopard",
        [[207, 233, 230], [164, 217, 228], [233, 249, 248]], Triangle, FIN_SPOTS | BOLD_RAYS, [70, 89], [28, 22, 22, 32];
    RedLeopard, "Красный леопард", "Red Leopard",
        [[144, 131, 125], [150, 40, 25], [163, 54, 23]], Triangle, FIN_SPOTS | BOLD_RAYS, [58, 73], [28, 22, 18, 32];
    YellowLeopard, "Жёлтый леопард", "Yellow Leopard",
        [[165, 144, 89], [142, 136, 84], [179, 164, 109]], Triangle, FIN_SPOTS | BOLD_RAYS, [58, 74], [28, 22, 18, 32];
    AlbinoLeopardSharkfin, "Леопард альбинос с акульим плавником", "Albino Leopard Sharkfin",
        [[171, 158, 142], [232, 235, 214], [138, 134, 123]], Triangle, FIN_SPOTS | BOLD_RAYS, [65, 82], [27, 22, 35, 44];
    GalaxyRedCobra, "Красная кобра галактика", "Galaxy Red Cobra",
        [[129, 131, 100], [92, 55, 26], [132, 96, 62]], Fan, METAL_HEAD | COBRA, [56, 70], [27, 22, 35, 44];
    AlbinoBlueGalaxy, "Синяя галактика альбинос", "Albino Blue Galaxy",
        [[154, 170, 144], [129, 186, 164], [156, 160, 133]], Fan, METAL_HEAD, [65, 83], [28, 22, 20, 32];
    RedGalaxyMosaic, "Красная мозаичная галактика", "Red Galaxy Mosaic",
        [[130, 176, 140], [105, 152, 110], [150, 191, 159]], Fan, METAL_HEAD | MOSAIC, [60, 76], [28, 22, 19, 32];
    GalaxyBlueGrass, "Голубая трава галактика", "Galaxy Blue Grass",
        [[166, 205, 200], [154, 239, 244], [201, 238, 230]], Fan, METAL_HEAD | GRASS_STIPPLE, [57, 72], [28, 22, 18, 32];
    GalaxyMedusa, "Медуза галактика", "Galaxy Medusa",
        [[174, 208, 184], [77, 189, 130], [186, 193, 141]], Fan, METAL_HEAD | FINE_LACE, [60, 76], [28, 22, 19, 32];
    GoldPhoenix, "Золотой феникс", "Golden Phoenix",
        [[128, 190, 211], [212, 150, 103], [239, 195, 130]], Fan, BOLD_RAYS, [60, 77], [27, 22, 35, 44];
    RedPhoenix, "Красный феникс", "Red Phoenix",
        [[246, 218, 197], [247, 202, 96], [239, 161, 139]], Fan, BOLD_RAYS, [64, 81], [28, 22, 20, 32];
    BluePhoenix, "Синий феникс", "Blue Phoenix",
        [[244, 249, 133], [152, 217, 209], [234, 255, 240]], Fan, BOLD_RAYS, [60, 76], [28, 22, 19, 32];
    GoldKoi, "Золотой кои", "Gold Koi",
        [[238, 181, 49], [239, 203, 47], [235, 192, 57]], Round, 0, [48, 65], [28, 22, 20, 32];
    ShortWhiteEarKoi, "Короткотелый кои с белыми грудными плавниками", "Koi Short Body White Ear",
        [[221, 219, 190], [229, 93, 15], [224, 179, 112]], Round, KOI_CAP | DUMBO, [48, 65], [23, 26, 17, 27];
    RedEarKingKoi, "Королевский кои с красными грудными плавниками", "King Koi Red Ear",
        [[232, 129, 71], [188, 87, 63], [229, 115, 65]], Fan, KOI_CAP | DUMBO, [55, 70], [28, 22, 17, 32];
    RedSnakeskinKoi, "Красный кои со змеиным рисунком", "Snakeskin Red Koi",
        [[222, 181, 101], [204, 47, 34], [198, 42, 33]], Fan, KOI_CAP | COBRA, [56, 70], [28, 22, 17, 32];
    AlbinoPlatinumKoi, "Платиновый кои альбинос", "Koi Albino Platinum",
        [[246, 220, 183], [235, 69, 11], [228, 92, 26]], Fan, KOI_CAP | PEARL, [58, 73], [28, 22, 18, 32];
    GlassShortKoiBlack, "Короткотелый чёрный кои", "Black Koi Short Body",
        [[190, 159, 167], [196, 82, 32], [216, 101, 36]], Round, KOI_CAP | HALF_BLACK, [48, 65], [23, 26, 17, 27];
    SilveradoKoiRibbon, "Ленточный кои сильверадо", "Koi Silverado Ribbon",
        [[31, 37, 48], [128, 32, 36], [194, 46, 39]], Fan, KOI_CAP | RIBBON | PEARL, [53, 66], [28, 22, 16, 32];
    BalloonKoi, "Баллон кои", "Koi Balloon",
        [[213, 212, 168], [167, 72, 25], [179, 64, 15]], Round, KOI_CAP, [48, 65], [23, 27, 17, 27];
    RedGalaxyKoi, "Красный кои галактика", "Red Koi Galaxy",
        [[191, 209, 213], [235, 108, 15], [240, 146, 24]], Fan, KOI_CAP | METAL_HEAD, [56, 71], [28, 22, 17, 32];
    SwallowGoldRedtail, "Золотая ласточка с красным хвостом", "Swallow Golden Redtail",
        [[214, 193, 184], [177, 60, 23], [165, 166, 104]], Fan, SWALLOW, [78, 85], [28, 22, 18, 32];
    SwallowPlatinum, "Платиновая ласточка", "Swallow Full Platinum",
        [[190, 192, 178], [225, 231, 215], [219, 228, 211]], Fan, SWALLOW | PEARL, [78, 85], [28, 22, 18, 32];
    SwallowHBRibbon, "Получёрная ленточная ласточка", "Swallow HB Black Ribbon",
        [[76, 73, 66], [51, 53, 52], [70, 66, 63]], Fan, SWALLOW | HALF_BLACK | RIBBON, [78, 85], [28, 22, 20, 32];
    BlueAlbinoSwallow, "Синяя ласточка альбинос", "Swallow Blue Albino",
        [[160, 157, 142], [55, 114, 172], [32, 98, 172]], Fan, SWALLOW, [78, 85], [28, 22, 19, 32];
    SwallowGalaxyMedusa, "Ласточка медуза галактика", "Swallow Galaxy Medusa",
        [[124, 142, 128], [136, 152, 79], [117, 140, 88]], Fan, SWALLOW | FINE_LACE, [78, 85], [28, 22, 17, 32];
    SwallowMoscowBlack, "Чёрная московская ласточка", "Swallow Moscow Black",
        [[118, 149, 141], [70, 86, 83], [108, 132, 132]], Fan, SWALLOW, [78, 85], [28, 22, 22, 32];
    SwallowMetalBlueGrass, "Металлическая голубая трава ласточка", "Swallow Metal Blue Grass",
        [[177, 217, 167], [164, 219, 166], [175, 225, 174]], Fan, SWALLOW | METAL_HEAD | GRASS_STIPPLE, [78, 85], [28, 22, 19, 32];
    SwallowFullRed, "Красная ласточка", "Swallow Full Red",
        [[135, 47, 1], [97, 36, 5], [150, 47, 6]], Fan, SWALLOW, [78, 85], [28, 22, 19, 32];
    AlbinoRedSwallow, "Красная ласточка альбинос", "Swallow Albino Red",
        [[242, 232, 225], [234, 75, 10], [239, 141, 66]], Fan, SWALLOW, [78, 85], [28, 22, 19, 32];
    AlbinoTopazSwallow, "Голубой топаз ласточка альбинос", "Swallow Albino Blue Topaz",
        [[192, 197, 235], [155, 162, 234], [71, 112, 217]], Fan, SWALLOW, [78, 85], [28, 22, 19, 32];
    SwallowPurpleCobraLace, "Фиолетовая кружевная кобра ласточка", "Swallow Cobra Purple Lace",
        [[163, 160, 145], [174, 174, 164], [192, 196, 205]], Fan, SWALLOW | COBRA | FINE_LACE, [78, 85], [28, 22, 20, 32];
    CrownHalfBlackRed, "Коронохвостый получёрный красный", "Crowntail Half Black Red",
        [[151, 166, 144], [167, 62, 40], [131, 63, 48]], Fan, CROWNTAIL | HALF_BLACK, [78, 85], [28, 22, 19, 32];
    CrownRedSaddleback, "Коронохвостый красный седловидный", "Crowntail Red Sadleback",
        [[140, 63, 81], [150, 64, 65], [199, 90, 87]], Fan, CROWNTAIL, [78, 85], [28, 22, 17, 32];
    AlbinoCrownPlatinum, "Коронохвостый платиновый альбинос", "Crowntail Albino Platinum",
        [[229, 224, 182], [216, 218, 171], [220, 224, 180]], Fan, CROWNTAIL | PEARL, [78, 85], [28, 22, 19, 32];
    CrownFullRed, "Коронохвостый красный", "Crowntail Full Red",
        [[159, 11, 11], [132, 8, 10], [142, 15, 9]], Fan, CROWNTAIL, [78, 85], [28, 22, 19, 32];
    YellowPingu, "Жёлтый пингу", "Yellow Pingu",
        [[222, 204, 132], [244, 242, 45], [236, 250, 162]], Round, PEARL, [48, 65], [28, 22, 18, 32];
    PandaPingu, "Пингу панда", "Panda Pingu",
        [[189, 187, 198], [241, 217, 91], [215, 205, 204]], Round, PEARL | HALF_BLACK, [48, 65], [28, 22, 17, 32];
    PinkPingu, "Розовый пингу", "Pink Pingu",
        [[154, 146, 125], [175, 160, 119], [175, 166, 151]], Round, PEARL, [48, 65], [28, 22, 16, 32];
    JapanPingu, "Японский пингу", "Japanese Pingu",
        [[255, 214, 218], [200, 230, 204], [243, 217, 200]], Round, PEARL, [48, 65], [28, 22, 17, 32];
    ClassicPanda, "Панда классическая", "Old Version Panda",
        [[235, 225, 229], [42, 38, 50], [51, 48, 61]], Fan, HALF_BLACK, [59, 74], [28, 22, 18, 32];
    BluePanda, "Синяя панда", "Blue Panda",
        [[121, 153, 191], [19, 38, 71], [18, 33, 90]], Round, HALF_BLACK, [48, 65], [28, 22, 16, 32];
    BlondPanda, "Панда блонд", "Blonde Panda",
        [[190, 200, 212], [118, 142, 178], [67, 63, 86]], Round, HALF_BLACK, [48, 65], [28, 22, 16, 32];
    AlbinoRedPanda, "Красная панда альбинос", "Albino Red Panda",
        [[219, 165, 116], [217, 84, 34], [209, 80, 32]], Fan, HALF_BLACK, [55, 70], [28, 22, 17, 32];
    GlassBellyTigerKing, "Золотисто-чёрный тигровый король с прозрачным брюшком", "Gold Black Tiger King Glass Belly",
        [[166, 193, 118], [128, 159, 93], [152, 181, 107]], Round, SHEER_BODY | TIGER_BANDS, [48, 65], [23, 26, 17, 27];
    BrazilWild, "Бразильская дикая форма", "Brazilian Wild",
        [[83, 197, 109], [71, 85, 36], [72, 107, 67]], Round, WILD_PATCHES, [48, 65], [28, 22, 16, 32];
    BrazilRedRose, "Бразильская красная роза", "Brazilian Red Rose",
        [[124, 98, 188], [177, 51, 10], [231, 61, 12]], Fan, HALF_BLACK, [61, 77], [28, 22, 19, 32];
    MagentaSpearSnakeskin, "Пурпурная копьехвостая змеиная кожа", "Magenta Snakeskin Speartail",
        [[167, 106, 170], [50, 84, 182], [151, 151, 203]], Spear, COBRA, [80, 45], [28, 22, 17, 32];
    RedIronTopaz, "Красный железный топаз", "Red Iron Topaz",
        [[109, 105, 184], [221, 104, 52], [196, 103, 73]], Fan, 0, [59, 75], [28, 22, 18, 32];
    TequilaSunrise, "Текила санрайз", "Tequila Sunrise",
        [[243, 235, 222], [239, 208, 59], [183, 83, 49]], Round, 0, [48, 65], [28, 22, 19, 32];
    AlbinoPhoenixFiretail, "Огнехвостый феникс альбинос", "Albino Phoenix Firetail",
        [[214, 183, 116], [216, 214, 104], [237, 205, 158]], Fan, BOLD_RAYS, [61, 78], [28, 22, 19, 32];
    YellowMicariff, "Жёлтая микарифф", "Yellow Micariff",
        [[204, 193, 104], [227, 207, 22], [225, 209, 111]], Round, 0, [48, 65], [28, 22, 16, 32];
    SteelNebula, "Стальная туманность", "Steel Nebula",
        [[187, 204, 212], [156, 148, 171], [94, 95, 125]], Fan, FIN_SPOTS, [57, 72], [28, 22, 17, 32];
    GingaRubra, "Гинга рубра", "Ginga Rubra",
        [[213, 133, 79], [167, 153, 65], [174, 126, 64]], Round, WILD_PATCHES, [48, 65], [28, 22, 16, 32];
    LazuliMagenta, "Лазурь маджента", "Lazuli with Magenta Gene",
        [[147, 204, 211], [205, 209, 154], [157, 198, 218]], DoubleSword, PEARL, [80, 45], [28, 22, 18, 32];
    RioAbre, "Рио Абре", "Rio Abre",
        [[229, 213, 197], [166, 174, 161], [226, 218, 199]], DoubleSword, WILD_PATCHES, [80, 45], [28, 22, 17, 32];
    MedusaRibbon, "Ленточная медуза", "Medusa Ribbon",
        [[153, 145, 132], [137, 110, 93], [140, 105, 83]], Fan, RIBBON | FINE_LACE, [65, 82], [28, 22, 20, 32];
}

// An earlier catalogue used different swatches for several of these same fish.
// The caudal and dorsal copies segregate independently in a cross.
fn measured_caudal(copy: [u8; 3]) -> Option<ZekeLine> {
    use ZekeLine::*;
    Some(match copy {
        [220, 211, 48] | [174, 170, 45] => YellowMosaic,
        [178, 187, 207] | [3, 0, 180] => PandoraBlueMosaic,
        [200, 208, 244] | [151, 159, 198] => MetalBlueLace,
        [129, 141, 155] => BlackLace,
        [214, 124, 161] | [173, 103, 137] => PinkGrass,
        [216, 168, 104] => GalaxyOrangeGrass,
        [108, 58, 21] => AlbinoRedPhoenix,
        [191, 175, 110] | [150, 133, 89] => AlbinoDragonMosaic,
        [128, 32, 36] => SilveradoKoiRibbon,
        [167, 72, 25] | [141, 100, 54] => BalloonKoi,
        [227, 207, 22] => YellowMicariff,
        [167, 153, 65] => GingaRubra,
        [166, 174, 161] => RioAbre,
        _ => return None,
    })
}

pub(super) fn fin_form(form: TailForm, copy: [u8; 3], sex: crate::Sex) -> TailForm {
    use ZekeLine::*;
    // These shape corrections have no independently identified dam. Rio Abre
    // dams already express a round membrane through wild-stock dimorphism.
    if sex == crate::Sex::Dam {
        return form;
    }
    match (form, measured_caudal(copy)) {
        (Triangle, Some(YellowMosaic | MetalBlueLace | PinkGrass | GalaxyOrangeGrass)) => Fan,
        (Fan, Some(AlbinoDragonMosaic)) => Triangle,
        (DoubleSword, Some(RioAbre)) => Round,
        _ => form,
    }
}

pub(super) fn sire_caudal_proportions(copy: [u8; 3]) -> (u16, i16) {
    use ZekeLine::*;
    match measured_caudal(copy) {
        Some(YellowMosaic) => (109, 28),
        Some(PandoraBlueMosaic) => (129, -1),
        Some(MetalBlueLace) => (94, 2),
        Some(BlackLace) => (90, -4),
        Some(PinkGrass) => (122, 27),
        Some(GalaxyOrangeGrass) => (89, 28),
        Some(AlbinoRedPhoenix) => (108, 27),
        Some(AlbinoDragonMosaic) => (120, -5),
        Some(SilveradoKoiRibbon) => (117, 12),
        Some(BalloonKoi) => (88, 23),
        Some(YellowMicariff) => (88, 6),
        Some(GingaRubra) => (75, 0),
        Some(RioAbre) => (64, 9),
        _ => (100, 0),
    }
}

pub(super) fn sire_dorsal_proportions(copy: [u8; 3]) -> (u16, u16) {
    match copy {
        [229, 220, 44] | [188, 180, 45] => (162, 113), // Yellow Mosaic
        [126, 136, 161] => (37, 88),                  // Pandora Blue Mosaic
        [98, 124, 159] => (180, 219),                 // Metal Blue Lace
        [126, 140, 153] => (230, 197),                // Black Lace
        [155, 133, 172] => (167, 172),                // Pink Grass
        [245, 238, 132] => (180, 203),                // Galaxy Orange Grass
        [170, 133, 81] => (245, 178),                 // Albino Red Phoenix
        [225, 207, 169] => (100, 250),                // Albino Dragon Mosaic
        [194, 46, 39] | [156, 109, 91] => (82, 156),  // Silverado Koi Ribbon
        [179, 64, 15] | [213, 186, 83] => (111, 111), // Balloon Koi
        [225, 209, 111] => (71, 81),                  // Yellow Micariff
        [174, 126, 64] => (94, 241),                  // Ginga Rubra
        [226, 218, 199] => (78, 150),                 // Rio Abre
        _ => (100, 100),
    }
}

impl ZekeLine {
    // On these cutouts the colour changes across the membrane, beyond the
    // peduncle. The existing caudal accent carries that second colour in crosses.
    pub(crate) fn caudal_accent(self) -> Option<[u8; 3]> {
        Some(match self {
            Self::BlueMosaic => [235, 122, 54],
            Self::AlbinoRedGrass => [108, 146, 86],
            Self::AlbinoGalaxyRedtail => [196, 102, 39],
            Self::RedPhoenix => [193, 63, 34],
            Self::SwallowGoldRedtail => [110, 117, 103],
            Self::TequilaSunrise => [191, 55, 24],
            Self::AlbinoPhoenixFiretail => [215, 54, 25],
            _ => return None,
        })
    }

    pub(crate) fn is_albino(self) -> bool {
        matches!(self,
            Self::AlbinoBlueMoscow
            | Self::AlbinoBlueTopaz
            | Self::AlbinoBlueGrass
            | Self::AlbinoBlueTuxedo
            | Self::AlbinoFullWhite
            | Self::AlbinoRedLace
            | Self::AlbinoRedTopaz
            | Self::AlbinoRedGrass
            | Self::AlbinoPlatinumRedtail
            | Self::AlbinoRedPhoenix
            | Self::AlbinoJapanBlueRedTail
            | Self::AlbinoGermanYellow
            | Self::AlbinoYellowKingCobra
            | Self::AlbinoKohakuKoi
            | Self::AlbinoSnakeskinKoiRibbon
            | Self::AlbinoCherryPinkGrass
            | Self::AlbinoGalaxyRedtail
            | Self::AlbinoDragonMosaic
            | Self::AlbinoRoundTigerKing
            | Self::AlbinoLeopardSharkfin
            | Self::AlbinoBlueGalaxy
            | Self::AlbinoPlatinumKoi
            | Self::BlueAlbinoSwallow
            | Self::AlbinoRedSwallow
            | Self::AlbinoTopazSwallow
            | Self::AlbinoCrownPlatinum
            | Self::AlbinoRedPanda
            | Self::AlbinoPhoenixFiretail
        )
    }
}

// These previously shipped caudal pigment copies accompany a reticulated
// flank and a smooth caudal membrane in the Zeke specimens. Evaluate each
// copy before mixing it so the same placement follows a saved descendant.
pub(crate) fn plain_cobra_caudal(copy: [u8; 3]) -> bool {
    matches!(copy,
        [206, 58, 12]  // Red Snakeskin
        | [66, 94, 141] // Metal Blue Tail Snakeskin
        | [45, 44, 39] // Metal Black Tail Snakeskin
        | [92, 88, 103] // Metal Purple Tail Snakeskin
        | [76, 83, 111] // Metal Black Blue Tail Snakeskin
        | [73, 78, 97] // Metal Black Cobra
        | [205, 0, 4] // Albino Snakeskin Koi Ribbon
        | [204, 47, 34] // Snakeskin Red Koi
    )
}

// Coloured markings on the photographed caudal membrane, sampled separately
// from its ground colour. Earlier catalogue swatches identify saved fish.
pub(super) fn albino_caudal_print(copy: [u8; 3]) -> Option<(u32, [u8; 3])> {
    Some(match copy {
        [204, 77, 32] | [181, 88, 29] => (FINE_LACE, [226, 183, 110]), // Red Lace, 384 s
        [229, 171, 48] => (TIGER_BANDS, [180, 83, 0]), // Yellow King Cobra, 430 s
        [232, 235, 214] | [205, 200, 160] => (FIN_SPOTS, [78, 78, 60]), // Leopard Sharkfin, 539 s
        _ => return None,
    })
}

// Coloured pectorals observed on the single display specimens. Match their
// inherited body colour and its earlier catalogue value where it changed.
pub(crate) fn pectoral_colour(copy: [u8; 3]) -> Option<[u8; 3]> {
    Some(match copy {
        [125, 160, 176] => [26, 38, 38],                    // Dumbo Blue Leopard
        [149, 132, 138] | [220, 223, 232] => [23, 26, 33],  // Dumbo Platinum Red Mosaic
        [165, 209, 196] => [158, 215, 211],                 // Dumbo Santa Claus
        [216, 215, 109] => [210, 204, 82],                  // Dumbo Full Gold
        [79, 139, 202] => [36, 84, 159],                    // Dumbo Blue Dragon
        [232, 129, 71] => [230, 185, 130],                  // King Koi Red Ear
        [212, 164, 116] | [221, 219, 190] => [195, 191, 165], // Koi Short Body White Ear
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Sex;
    use crate::lineage::{Genome, Strain};
    use rand::{SeedableRng, rngs::StdRng};

    #[test]
    fn measured_sire_sails_follow_the_saved_copies_without_changing_the_unpictured_dam() {
        let strain = Strain::Zeke(ZekeLine::PinkGrass);
        let dam = Genome::founder(strain, Sex::Dam).appearance(Sex::Dam);
        let sire = Genome::founder(strain, Sex::Sire);
        let dims = |look: Appearance| (
            look.tail_length,
            look.tail_angle,
            look.dorsal_height_pct,
            look.dorsal_length_pct,
        );
        let male = sire.appearance(Sex::Sire);
        assert_eq!((male.tail_form, male.tail_edge), (Fan, 1));
        assert_eq!(dims(male), (82, 113, 35, 55));
        assert_eq!((dam.tail_form, dam.tail_edge), (Triangle, 0));
        assert_eq!(dims(dam), (50, 79, 15, 22));

        let mut saved = serde_json::to_value(sire).unwrap();
        saved["selection"]["fin"] = serde_json::json!([[173, 103, 137], [173, 103, 137]]);
        let older: Genome = serde_json::from_value(saved).unwrap();
        assert!(older.valid() && older.matches_founder_loci(sire));
        assert_eq!(dims(older.appearance(Sex::Sire)), dims(male));
        assert_eq!(older.appearance(Sex::Sire).tail_form, Fan);

        let other = Genome::form_founder(Spade, Sex::Dam);
        let son = Genome::offspring(other, older, Sex::Sire, &mut StdRng::seed_from_u64(235));
        assert!(son.possible_child(other, older, Sex::Sire));
        assert_eq!(
            son.appearance(Sex::Sire).tail_form,
            TailForm::intermediate(Spade, Fan),
        );
        assert_eq!(fin_form(Spade, [173, 103, 137], Sex::Sire), Spade);
    }

    #[test]
    fn rio_abre_has_a_continuous_caudal_and_retains_independently_selected_edges() {
        let strain = Strain::Zeke(ZekeLine::RioAbre);
        let sire = Genome::founder(strain, Sex::Sire);
        let look = sire.appearance(Sex::Sire);
        assert_eq!(
            (look.tail_form, look.tail_edge, look.tail_length, look.tail_angle),
            (Round, 1, 51, 54),
        );
        let dam = Genome::founder(strain, Sex::Dam).appearance(Sex::Dam);
        assert_eq!(
            (dam.tail_form, dam.tail_edge, dam.tail_length, dam.tail_angle),
            (Round, -1, 60, 41),
        );

        let mut saved = serde_json::to_value(sire).unwrap();
        saved["selection"]["edge"] = serde_json::json!([0, 0]);
        let edited: Genome = serde_json::from_value(saved).unwrap();
        let look = edited.appearance(Sex::Sire);
        assert_eq!((look.tail_form, look.tail_edge), (Round, 0));
    }

    #[test]
    fn the_two_photographed_koi_pairs_keep_their_separate_sizes_in_saved_families() {
        for (line, old_fin, old_dorsal, sire, dam) in [
            (ZekeLine::BalloonKoi, [141, 100, 54], [213, 186, 83], [42, 88, 20, 30], [30, 73, 15, 23]),
            (ZekeLine::SilveradoKoiRibbon, [128, 32, 36], [156, 109, 91], [62, 78, 14, 50], [32, 85, 14, 23]),
        ] {
            for (sex, expected) in [(Sex::Sire, sire), (Sex::Dam, dam)] {
                let founder = Genome::founder(Strain::Zeke(line), sex);
                let mut saved = serde_json::to_value(founder).unwrap();
                saved["selection"]["fin"] = serde_json::json!([old_fin, old_fin]);
                saved["selection"]["fin_details"]["dorsal"] = serde_json::json!([old_dorsal, old_dorsal]);
                let older: Genome = serde_json::from_value(saved).unwrap();
                assert!(older.valid() && older.matches_founder_loci(founder));
                for fish in [founder, older] {
                    let look = fish.appearance(sex);
                    assert_eq!(
                        [look.tail_length, look.tail_angle, look.dorsal_height_pct, look.dorsal_length_pct],
                        expected, "{line:?} {sex:?}",
                    );
                }
            }
        }
    }

    #[test]
    fn dumbo_pectoral_follows_the_body_copy_in_sons_and_older_saved_founders() {
        let dark = Strain::Zeke(ZekeLine::DumboPlatinumRedMosaic);
        let light = Strain::Zeke(ZekeLine::DumboSantaClaus);
        let dam = Genome::founder(light, Sex::Dam);
        let sire = Genome::founder(dark, Sex::Sire);
        let dark_tint = sire.appearance(Sex::Sire).pectoral.unwrap();
        let light_tint = Genome::founder(light, Sex::Sire)
            .appearance(Sex::Sire)
            .pectoral
            .unwrap();
        assert!(dark_tint[1] < 50 && light_tint[1] > 170);
        assert!(dam.appearance(Sex::Dam).pectoral.is_none());

        let mut saved = serde_json::to_value(sire).unwrap();
        saved["selection"]["body"] = serde_json::json!([[149, 132, 138], [149, 132, 138]]);
        let older: Genome = serde_json::from_value(saved).unwrap();
        assert!(older.matches_founder_loci(sire));
        assert_eq!(older.appearance(Sex::Sire).pectoral, Some(dark_tint));

        let son = Genome::offspring(dam, older, Sex::Sire, &mut StdRng::seed_from_u64(509));
        assert!(son.possible_child(dam, older, Sex::Sire));
        let mixed = son.appearance(Sex::Sire).pectoral.unwrap();
        for i in 0..3 {
            assert!(dark_tint[i] < mixed[i] && mixed[i] < light_tint[i]);
        }
    }

    #[test]
    fn red_outer_caudal_is_inherited_and_older_single_colour_families_still_load() {
        let strain = Strain::Zeke(ZekeLine::TequilaSunrise);
        let sire = Genome::founder(strain, Sex::Sire);
        let dam = Genome::founder(strain, Sex::Dam);
        let mut saved = serde_json::to_value(dam).unwrap();
        let fins = saved["selection"]["fin_details"].as_object_mut().unwrap();
        assert!(fins.remove("caudal_accent").is_some());
        saved["selection"]["fin"] = serde_json::json!([[193, 136, 21], [193, 136, 21]]);
        let older: Genome = serde_json::from_value(saved).unwrap();
        assert!(older.matches_founder_loci(dam));
        assert!(older.appearance(Sex::Dam).fin_accent.is_none());

        let son = Genome::offspring(older, sire, Sex::Sire, &mut StdRng::seed_from_u64(754));
        assert!(son.possible_child(older, sire, Sex::Sire));
        let look = son.appearance(Sex::Sire);
        let outer = look.fin_accent.unwrap();
        assert!(outer[0] > outer[1] && outer[1] < look.fin[1]);
        let loaded: Genome = serde_json::from_value(serde_json::to_value(son).unwrap()).unwrap();
        assert_eq!(loaded.appearance(Sex::Sire), look);
    }

    #[test]
    fn coloured_albino_caudals_follow_each_saved_copy_and_their_source_area() {
        let founder = |line, sex| Genome::founder(Strain::Zeke(line), sex);
        for (line, motif, ink) in [
            (ZekeLine::AlbinoRedLace, FINE_LACE, [226, 183, 110]),
            (ZekeLine::AlbinoYellowKingCobra, TIGER_BANDS, [180, 83, 0]),
            (ZekeLine::AlbinoLeopardSharkfin, FIN_SPOTS, [78, 78, 60]),
        ] {
            let sire = founder(line, Sex::Sire).appearance(Sex::Sire);
            let dam = founder(line, Sex::Dam).appearance(Sex::Dam);
            assert_eq!(sire.albino_caudal_print, Some((motif, ink, 255)));
            assert_eq!(sire.ornaments & motif, 0);
            assert!(dam.albino_caudal_print.is_none());
        }

        let lace = founder(ZekeLine::AlbinoRedLace, Sex::Sire);
        assert_eq!(albino_caudal_print([205, 200, 160]), albino_caudal_print([232, 235, 214]));
        let mut saved = serde_json::to_value(lace).unwrap();
        saved["selection"]["fin"] = serde_json::json!([[181, 88, 29], [181, 88, 29]]);
        let earlier: Genome = serde_json::from_value(saved).unwrap();
        assert!(earlier.matches_founder_loci(lace));
        assert_eq!(
            earlier.appearance(Sex::Sire).albino_caudal_print,
            lace.appearance(Sex::Sire).albino_caudal_print,
        );

        let mut rng = StdRng::seed_from_u64(384);
        let plain = founder(ZekeLine::AlbinoFullWhite, Sex::Dam);
        let banded = founder(ZekeLine::AlbinoYellowKingCobra, Sex::Dam);
        let single = Genome::offspring(plain, earlier, Sex::Sire, &mut rng);
        let mixed = Genome::offspring(banded, earlier, Sex::Sire, &mut rng);
        assert_eq!(
            single.appearance(Sex::Sire).albino_caudal_print,
            Some((FINE_LACE, [226, 183, 110], 128)),
        );
        assert_eq!(
            mixed.appearance(Sex::Sire).albino_caudal_print,
            Some((FINE_LACE | TIGER_BANDS, [203, 133, 55], 128)),
        );
        assert!(mixed.possible_child(banded, earlier, Sex::Sire));
    }
}
