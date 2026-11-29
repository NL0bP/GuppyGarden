use super::{Profile, model};
use crate::lineage::{TailForm::*, appearance::*};
use crate::localization::pick;
use serde::{Deserialize, Serialize};

// Founder palettes are body, caudal and dorsal, sampled separately from the
// specimen. Dimensions and breeding traits are game reconstructions.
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
        [[97, 88, 117], [86, 55, 114], [87, 82, 114]], Fan, PEARL, [60, 76], [28, 22, 19, 32];
    MoscowGreen, "Московская зелёная", "Green Moscow",
        [[96, 187, 130], [87, 204, 136], [101, 184, 128]], Fan, PEARL, [60, 76], [28, 22, 19, 32];
    AlbinoBlueMoscow, "Голубая московская альбинос", "Albino Blue Moscow",
        [[199, 201, 179], [50, 131, 174], [107, 181, 192]], Fan, PEARL, [61, 78], [28, 22, 19, 32];
    MoscowWhite, "Московская белая", "White Moscow",
        [[232, 242, 234], [206, 219, 210], [238, 250, 246]], Fan, PEARL, [59, 74], [28, 22, 18, 32];
    HalfBlackYellow, "Получёрная жёлтая", "Half Black Yellow",
        [[160, 178, 130], [193, 228, 124], [225, 248, 134]], Fan, HALF_BLACK, [60, 76], [28, 22, 19, 32];
    HalfBlackRedRose, "Получёрная красная роза", "Half Black Red Rose",
        [[111, 57, 47], [97, 6, 1], [146, 18, 7]], Fan, HALF_BLACK, [63, 80], [28, 22, 20, 32];
    HalfBlackBlack, "Получёрная чёрная", "Half Black Black",
        [[103, 104, 107], [39, 37, 48], [43, 43, 54]], Fan, HALF_BLACK, [60, 76], [28, 22, 19, 32];
    RedDragon, "Красный дракон", "Red Dragon",
        [[147, 131, 142], [157, 51, 29], [154, 152, 153]], Fan, MOSAIC, [62, 79], [28, 22, 20, 32];
    PlatinumRedDragon, "Платиновый красный дракон", "Platinum Red Dragon",
        [[170, 176, 203], [218, 72, 48], [139, 162, 190]], Fan, MOSAIC | PEARL, [62, 78], [28, 22, 19, 32];
    MetalYellowDragon, "Металлический жёлтый дракон", "Metal Yellow Dragon",
        [[114, 197, 171], [219, 224, 99], [179, 201, 125]], Fan, MOSAIC | METAL_HEAD, [59, 74], [28, 22, 18, 32];
    YellowMosaic, "Жёлтая мозаика", "Yellow Mosaic",
        [[170, 178, 137], [174, 170, 45], [188, 180, 45]], Triangle, MOSAIC, [66, 85], [28, 22, 20, 32];
    PlatinumRedMosaic, "Платиновая красная мозаика", "Platinum Red Mosaic",
        [[119, 206, 176], [205, 54, 56], [195, 73, 77]], Triangle, MOSAIC | PEARL, [63, 80], [28, 22, 18, 32];
    BlueMosaic, "Синяя мозаика", "Blue Mosaic",
        [[147, 138, 159], [162, 104, 82], [218, 165, 175]], Triangle, MOSAIC, [62, 79], [28, 22, 18, 32];
    ChiliMosaic, "Мозаика чили", "Chili Mosaic",
        [[130, 62, 119], [152, 48, 57], [135, 41, 93]], Triangle, MOSAIC, [63, 81], [28, 22, 18, 32];
    PandoraBlueMosaic, "Синяя мозаика Пандора", "Pandora Blue Mosaic",
        [[139, 151, 175], [3, 0, 180], [126, 136, 161]], Triangle, MOSAIC, [63, 81], [28, 22, 18, 32];
    PlatinumIvoryMosaic, "Платиновая мозаика айвори", "Platinum Ivory Mosaic",
        [[156, 192, 156], [101, 166, 188], [174, 227, 231]], Triangle, MOSAIC | PEARL, [67, 86], [28, 22, 20, 32];
    MetalBlueLace, "Металлическое синее кружево", "Metal Blue Lace",
        [[143, 158, 201], [151, 159, 198], [98, 124, 159]], Triangle, FINE_LACE | METAL_HEAD, [64, 82], [28, 22, 19, 32];
    MetalRedLace, "Металлическое красное кружево", "Metal Red Lace",
        [[152, 127, 123], [137, 121, 98], [179, 148, 119]], Triangle, FINE_LACE | METAL_HEAD, [64, 81], [28, 22, 18, 32];
    MetalYellowLace, "Металлическое жёлтое кружево", "Metal Yellow Lace",
        [[158, 188, 224], [107, 111, 88], [149, 160, 162]], Triangle, FINE_LACE | METAL_HEAD, [66, 85], [28, 22, 20, 32];
    BlackLace, "Чёрное кружево", "Black Lace",
        [[179, 192, 198], [129, 141, 155], [126, 140, 153]], Triangle, FINE_LACE, [72, 93], [28, 22, 22, 32];
    MetalBlackLace, "Металлическое чёрное кружево", "Metal Black Lace",
        [[98, 103, 97], [147, 153, 169], [83, 90, 108]], Triangle, FINE_LACE | METAL_HEAD, [69, 89], [28, 22, 21, 32];
    MetalBlackLaceDark, "Металлическое чёрное кружево · тёмный вариант", "Metal Black (New Version) Lace",
        [[98, 109, 93], [27, 28, 22], [46, 49, 42]], Triangle, FINE_LACE | METAL_HEAD, [59, 76], [28, 22, 17, 32];
    JapanBlueGrass, "Японская голубая трава", "Japanese Blue Grass",
        [[182, 231, 225], [67, 123, 172], [182, 227, 224]], Triangle, GRASS_STIPPLE, [66, 85], [28, 22, 19, 32];
    JapanRedGrass, "Японская красная трава", "Japanese Red Grass",
        [[234, 196, 160], [199, 175, 171], [246, 213, 178]], Triangle, GRASS_STIPPLE, [65, 83], [28, 22, 19, 32];
    PurpleGrass, "Фиолетовая трава", "Purple Grass",
        [[197, 204, 223], [145, 138, 169], [175, 178, 229]], Triangle, GRASS_STIPPLE, [63, 80], [28, 22, 18, 32];
    PinkGrass, "Розовая трава", "Pink Grass",
        [[195, 127, 178], [173, 103, 137], [155, 133, 172]], Triangle, GRASS_STIPPLE, [67, 86], [28, 22, 20, 32];
    GalaxyOrangeGrass, "Оранжевая трава галактика", "Galaxy Orange Grass",
        [[250, 239, 175], [216, 168, 104], [245, 238, 132]], Triangle, GRASS_STIPPLE | METAL_HEAD, [65, 84], [28, 22, 19, 32];
    GreyCherryPinkGrass, "Серо-вишнёвая розовая трава", "Grey Cherry Pink Grass",
        [[170, 177, 185], [112, 145, 188], [181, 184, 167]], Triangle, GRASS_STIPPLE, [67, 86], [28, 22, 20, 32];
    RedSnakeskin, "Красная змеиная кожа", "Red Snakeskin",
        [[242, 186, 99], [206, 58, 12], [238, 81, 14]], Fan, COBRA, [60, 76], [28, 22, 19, 32];
    MetalRedSnakeskin, "Металлическая красная змеиная кожа", "Metal Red Snakeskin",
        [[198, 111, 68], [137, 31, 18], [157, 20, 14]], Fan, COBRA | METAL_HEAD, [58, 73], [28, 22, 18, 32];
    BlueSnakeskin, "Синяя змеиная кожа", "Blue Snakeskin",
        [[77, 108, 152], [95, 111, 171], [85, 112, 199]], Fan, COBRA, [59, 74], [28, 22, 18, 32];
    MetalBlueSnakeskin, "Металлическая синяя змеиная кожа", "Metal Blue Snakeskin",
        [[138, 148, 173], [94, 144, 181], [168, 179, 181]], Fan, COBRA | METAL_HEAD, [63, 81], [28, 22, 20, 32];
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
        [[173, 212, 133], [160, 170, 84], [167, 169, 104]], Fan, COBRA, [56, 71], [28, 22, 17, 32];
    GoldSnakeskin, "Золотая змеиная кожа", "Gold Snakeskin",
        [[176, 156, 106], [223, 210, 114], [172, 155, 112]], Fan, COBRA, [62, 78], [28, 22, 19, 32];
    MetalYellowSnakeskin, "Металлическая жёлтая змеиная кожа", "Metal Yellow Snakeskin",
        [[225, 232, 181], [174, 165, 88], [203, 206, 161]], Fan, COBRA | METAL_HEAD, [60, 76], [28, 22, 19, 32];
    WhiteKingCobra, "Белая королевская кобра", "White King Cobra",
        [[170, 174, 177], [141, 148, 156], [181, 188, 194]], Triangle, COBRA, [57, 72], [28, 22, 18, 32];
    MetalBlackCobra, "Металлическая чёрная кобра", "Metal Black Cobra",
        [[81, 83, 124], [73, 78, 97], [60, 62, 101]], Triangle, COBRA | METAL_HEAD, [60, 77], [28, 22, 19, 32];
    MetalBlueKingCobra, "Металлическая синяя королевская кобра", "Metal Blue King Cobra",
        [[148, 109, 172], [148, 116, 192], [142, 124, 206]], Triangle, COBRA | METAL_HEAD, [62, 79], [28, 22, 19, 32];
    RedKingSpadeCobra, "Красная королевская кобра с лопатохвостым плавником", "Red King Coffer/Spade Tail Cobra",
        [[182, 168, 159], [201, 29, 25], [175, 127, 125]], Spade, COBRA, [56, 58], [28, 22, 18, 32];
    AlbinoBlueTopaz, "Голубой топаз альбинос", "Albino Blue Topaz",
        [[185, 181, 156], [50, 88, 173], [118, 169, 216]], Fan, 0, [63, 80], [28, 22, 20, 32];
    AlbinoBlueGrass, "Голубая трава альбинос", "Albino Blue Grass",
        [[155, 158, 173], [88, 108, 169], [101, 133, 171]], Fan, GRASS_STIPPLE, [64, 82], [28, 22, 20, 32];
    AlbinoBlueTuxedo, "Синий тукседо альбинос", "Albino Blue Tuxedo",
        [[218, 185, 144], [81, 112, 140], [110, 167, 186]], Fan, HALF_BLACK, [59, 74], [28, 22, 18, 32];
    AlbinoFullWhite, "Белоснежный альбинос", "Albino Full White",
        [[226, 229, 220], [214, 222, 211], [233, 236, 227]], Fan, 0, [59, 74], [28, 22, 18, 32];
    AlbinoRedLace, "Красное кружево альбинос", "Albino Red Lace",
        [[215, 179, 117], [181, 88, 29], [220, 150, 101]], Fan, FINE_LACE, [60, 76], [28, 22, 19, 32];
    AlbinoRedTopaz, "Красный топаз альбинос", "Albino Red Topaz",
        [[224, 228, 177], [183, 108, 15], [186, 209, 183]], Fan, 0, [59, 75], [28, 22, 18, 32];
    AlbinoRedGrass, "Красная трава альбинос", "Albino Red Grass",
        [[203, 154, 150], [133, 152, 132], [191, 172, 158]], Fan, GRASS_STIPPLE, [58, 74], [28, 22, 18, 32];
    AlbinoPlatinumRedtail, "Платиновый краснохвостый альбинос", "Albino Platinum Redtail",
        [[232, 201, 185], [235, 158, 43], [243, 201, 155]], Fan, PEARL, [60, 76], [28, 22, 19, 32];
    AlbinoRedPhoenix, "Красный феникс альбинос", "Albino Red Phoenix",
        [[164, 143, 88], [108, 58, 21], [170, 133, 81]], Fan, BOLD_RAYS, [62, 78], [28, 22, 19, 32];
    AlbinoJapanBlueRedTail, "Японский синий краснохвостый альбинос", "Albino Japan Blue Red Tail",
        [[233, 186, 134], [214, 87, 16], [240, 169, 103]], Fan, 0, [59, 74], [28, 22, 18, 32];
    AlbinoGermanYellow, "Немецкий жёлтый альбинос", "Albino German Yellow",
        [[187, 197, 144], [188, 205, 189], [192, 204, 156]], Fan, 0, [64, 81], [28, 22, 20, 32];
    AlbinoYellowKingCobra, "Жёлтая королевская кобра альбинос", "Albino Yellow King Cobra",
        [[233, 193, 98], [229, 171, 48], [230, 178, 79]], Fan, COBRA | TIGER_BANDS, [63, 80], [28, 22, 20, 32];
    AlbinoKohakuKoi, "Кохаку кои альбинос", "Albino Kohaku Koi",
        [[196, 138, 41], [131, 62, 5], [177, 135, 75]], Fan, KOI_CAP, [56, 71], [28, 22, 17, 32];
    AlbinoSnakeskinKoiRibbon, "Ленточный кои альбинос со змеиным рисунком", "Albino Snakeskin Koi Ribbon",
        [[245, 167, 33], [205, 0, 4], [239, 70, 11]], Fan, RIBBON | KOI_CAP | COBRA, [57, 72], [28, 22, 17, 32];
    AlbinoCherryPinkGrass, "Вишнёво-розовая трава альбинос", "Albino Cherry Pink Grass",
        [[202, 141, 94], [167, 63, 52], [196, 166, 132]], Fan, GRASS_STIPPLE, [67, 85], [28, 22, 21, 32];
    AlbinoGalaxyRedtail, "Краснохвостая галактика альбинос", "Albino Galaxy Redtail",
        [[168, 134, 109], [101, 119, 141], [133, 113, 102]], Fan, METAL_HEAD, [60, 76], [28, 22, 19, 32];
    AlbinoDragonMosaic, "Драконовая мозаика альбинос", "Albino Dragon Mosaic",
        [[225, 197, 175], [150, 133, 89], [225, 207, 169]], Fan, MOSAIC, [60, 76], [28, 22, 19, 32];
    AlbinoRoundTigerKing, "Круглохвостая тигровая королевская кобра альбинос", "Albino Tiger King Cobra Roundtail",
        [[209, 195, 146], [210, 187, 99], [198, 181, 110]], Round, COBRA | TIGER_BANDS, [48, 65], [28, 22, 18, 32];
    DumboRedDragon, "Красный дракон дамбо", "Dumbo Ear Red Dragon",
        [[206, 170, 58], [157, 90, 22], [239, 186, 82]], Fan, DUMBO | MOSAIC, [59, 75], [28, 22, 18, 32];
    DumboBlueLeopard, "Синий леопард дамбо", "Dumbo Blue Leopard",
        [[125, 160, 176], [147, 174, 194], [128, 164, 188]], Fan, DUMBO | FIN_SPOTS, [62, 79], [28, 22, 19, 32];
    DumboPlatinumRedMosaic, "Платиновая красная мозаика дамбо", "Dumbo Platinum Red Mosaic",
        [[149, 132, 138], [154, 83, 53], [185, 69, 44]], Fan, DUMBO | MOSAIC | PEARL, [61, 77], [28, 22, 19, 32];
    DumboSantaClaus, "Санта-Клаус дамбо", "Dumbo Santa Claus",
        [[165, 209, 196], [122, 68, 21], [198, 238, 230]], Fan, DUMBO | PEARL, [62, 79], [28, 22, 19, 32];
    DumboFullGold, "Золотой дамбо", "Dumbo Full Gold",
        [[216, 215, 109], [201, 211, 88], [218, 220, 181]], Fan, DUMBO, [60, 76], [28, 22, 19, 32];
    DumboBlueDragon, "Синий дракон дамбо", "Dumbo Blue Dragon",
        [[79, 139, 202], [28, 58, 120], [48, 115, 220]], Fan, DUMBO | MOSAIC, [61, 78], [28, 22, 19, 32];
    WhiteLeopard, "Белый леопард", "White Leopard",
        [[158, 160, 159], [182, 198, 198], [158, 174, 190]], Triangle, FIN_SPOTS, [61, 77], [28, 22, 19, 32];
    NeonBlueLeopard, "Неоново-голубой леопард", "Neon Blue Leopard",
        [[207, 233, 230], [97, 150, 164], [233, 249, 248]], Triangle, FIN_SPOTS, [70, 89], [28, 22, 22, 32];
    RedLeopard, "Красный леопард", "Red Leopard",
        [[144, 131, 125], [150, 40, 25], [163, 54, 23]], Triangle, FIN_SPOTS, [58, 73], [28, 22, 18, 32];
    YellowLeopard, "Жёлтый леопард", "Yellow Leopard",
        [[165, 144, 89], [142, 136, 84], [179, 164, 109]], Triangle, FIN_SPOTS, [58, 74], [28, 22, 18, 32];
    AlbinoLeopardSharkfin, "Леопард альбинос с акульим плавником", "Albino Leopard Sharkfin",
        [[171, 158, 142], [205, 200, 160], [138, 134, 123]], Triangle, FIN_SPOTS, [65, 82], [27, 22, 35, 44];
    GalaxyRedCobra, "Красная кобра галактика", "Galaxy Red Cobra",
        [[115, 104, 72], [92, 55, 26], [132, 96, 62]], Fan, METAL_HEAD | COBRA, [56, 70], [27, 22, 35, 44];
    AlbinoBlueGalaxy, "Синяя галактика альбинос", "Albino Blue Galaxy",
        [[154, 170, 144], [83, 114, 108], [156, 160, 133]], Fan, METAL_HEAD, [65, 83], [28, 22, 20, 32];
    RedGalaxyMosaic, "Красная мозаичная галактика", "Red Galaxy Mosaic",
        [[130, 176, 140], [105, 152, 110], [150, 191, 159]], Fan, METAL_HEAD | MOSAIC, [60, 76], [28, 22, 19, 32];
    GalaxyBlueGrass, "Голубая трава галактика", "Galaxy Blue Grass",
        [[166, 205, 200], [154, 239, 244], [201, 238, 230]], Fan, METAL_HEAD | GRASS_STIPPLE, [57, 72], [28, 22, 18, 32];
    GalaxyMedusa, "Медуза галактика", "Galaxy Medusa",
        [[174, 208, 184], [77, 189, 130], [186, 193, 141]], Fan, METAL_HEAD | FINE_LACE, [60, 76], [28, 22, 19, 32];
    GoldPhoenix, "Золотой феникс", "Golden Phoenix",
        [[192, 183, 184], [187, 120, 68], [239, 195, 130]], Fan, BOLD_RAYS, [60, 77], [27, 22, 35, 44];
    RedPhoenix, "Красный феникс", "Red Phoenix",
        [[246, 218, 197], [197, 73, 37], [239, 161, 139]], Fan, BOLD_RAYS, [64, 81], [28, 22, 20, 32];
    BluePhoenix, "Синий феникс", "Blue Phoenix",
        [[244, 249, 133], [152, 217, 209], [234, 255, 240]], Fan, BOLD_RAYS, [60, 76], [28, 22, 19, 32];
    GoldKoi, "Золотой кои", "Gold Koi",
        [[238, 181, 49], [239, 203, 47], [235, 192, 57]], Round, 0, [48, 65], [28, 22, 20, 32];
    ShortWhiteEarKoi, "Короткотелый кои с белыми грудными плавниками", "Koi Short Body White Ear",
        [[212, 164, 116], [229, 93, 15], [224, 179, 112]], Round, KOI_CAP | DUMBO, [48, 65], [23, 26, 17, 27];
    RedEarKingKoi, "Королевский кои с красными грудными плавниками", "King Koi Red Ear",
        [[232, 129, 71], [163, 83, 48], [229, 115, 65]], Fan, KOI_CAP | DUMBO, [55, 70], [28, 22, 17, 32];
    RedSnakeskinKoi, "Красный кои со змеиным рисунком", "Snakeskin Red Koi",
        [[222, 181, 101], [204, 47, 34], [198, 42, 33]], Fan, KOI_CAP | COBRA, [56, 70], [28, 22, 17, 32];
    AlbinoPlatinumKoi, "Платиновый кои альбинос", "Koi Albino Platinum",
        [[246, 220, 183], [235, 69, 11], [246, 228, 190]], Fan, KOI_CAP | PEARL, [58, 73], [28, 22, 18, 32];
    GlassShortKoiBlack, "Короткотелый чёрный кои", "Black Koi Short Body",
        [[190, 159, 167], [196, 82, 32], [216, 101, 36]], Round, KOI_CAP | HALF_BLACK, [48, 65], [23, 26, 17, 27];
    SilveradoKoiRibbon, "Ленточный кои сильверадо", "Koi Silverado Ribbon",
        [[152, 111, 83], [128, 32, 36], [156, 109, 91]], Fan, KOI_CAP | RIBBON | PEARL, [53, 66], [28, 22, 16, 32];
    BalloonKoi, "Баллон кои", "Koi Balloon",
        [[206, 187, 110], [141, 100, 54], [213, 186, 83]], Round, KOI_CAP, [48, 65], [23, 27, 17, 27];
    RedGalaxyKoi, "Красный кои галактика", "Red Koi Galaxy",
        [[191, 209, 213], [235, 108, 15], [240, 146, 24]], Fan, KOI_CAP | METAL_HEAD, [56, 71], [28, 22, 17, 32];
    SwallowGoldRedtail, "Золотая ласточка с красным хвостом", "Swallow Golden Redtail",
        [[214, 193, 184], [186, 92, 51], [165, 166, 104]], Fan, SWALLOW, [78, 85], [28, 22, 18, 32];
    SwallowPlatinum, "Платиновая ласточка", "Swallow Full Platinum",
        [[190, 192, 178], [185, 200, 181], [219, 228, 211]], Fan, SWALLOW | PEARL, [78, 85], [28, 22, 18, 32];
    SwallowHBRibbon, "Получёрная ленточная ласточка", "Swallow HB Black Ribbon",
        [[76, 73, 66], [51, 53, 52], [70, 66, 63]], Fan, SWALLOW | HALF_BLACK | RIBBON, [78, 85], [28, 22, 20, 32];
    BlueAlbinoSwallow, "Синяя ласточка альбинос", "Swallow Blue Albino",
        [[160, 157, 142], [38, 72, 97], [32, 98, 172]], Fan, SWALLOW, [78, 85], [28, 22, 19, 32];
    SwallowGalaxyMedusa, "Ласточка медуза галактика", "Swallow Galaxy Medusa",
        [[124, 142, 128], [136, 152, 79], [117, 140, 88]], Fan, SWALLOW | FINE_LACE, [78, 85], [28, 22, 17, 32];
    SwallowMoscowBlack, "Чёрная московская ласточка", "Swallow Moscow Black",
        [[118, 149, 141], [70, 86, 83], [108, 132, 132]], Fan, SWALLOW, [78, 85], [28, 22, 22, 32];
    SwallowMetalBlueGrass, "Металлическая голубая трава ласточка", "Swallow Metal Blue Grass",
        [[177, 217, 167], [122, 183, 149], [175, 225, 174]], Fan, SWALLOW | METAL_HEAD | GRASS_STIPPLE, [78, 85], [28, 22, 19, 32];
    SwallowFullRed, "Красная ласточка", "Swallow Full Red",
        [[135, 47, 1], [97, 36, 5], [150, 47, 6]], Fan, SWALLOW, [78, 85], [28, 22, 19, 32];
    AlbinoRedSwallow, "Красная ласточка альбинос", "Swallow Albino Red",
        [[246, 201, 159], [234, 75, 10], [239, 141, 66]], Fan, SWALLOW, [78, 85], [28, 22, 19, 32];
    AlbinoTopazSwallow, "Голубой топаз ласточка альбинос", "Swallow Albino Blue Topaz",
        [[101, 140, 233], [155, 162, 234], [71, 112, 217]], Fan, SWALLOW, [78, 85], [28, 22, 19, 32];
    SwallowPurpleCobraLace, "Фиолетовая кружевная кобра ласточка", "Swallow Cobra Purple Lace",
        [[163, 160, 145], [133, 135, 130], [192, 196, 205]], Fan, SWALLOW | COBRA | FINE_LACE, [78, 85], [28, 22, 20, 32];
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
        [[229, 213, 200], [250, 234, 234], [243, 217, 200]], Round, PEARL, [48, 65], [28, 22, 17, 32];
    ClassicPanda, "Панда классическая", "Old Version Panda",
        [[205, 186, 177], [42, 38, 50], [51, 48, 61]], Fan, HALF_BLACK, [59, 74], [28, 22, 18, 32];
    BluePanda, "Синяя панда", "Blue Panda",
        [[121, 153, 191], [19, 38, 71], [56, 86, 184]], Round, HALF_BLACK, [48, 65], [28, 22, 16, 32];
    BlondPanda, "Панда блонд", "Blonde Panda",
        [[190, 200, 212], [118, 142, 178], [67, 63, 86]], Round, HALF_BLACK, [48, 65], [28, 22, 16, 32];
    AlbinoRedPanda, "Красная панда альбинос", "Albino Red Panda",
        [[219, 165, 116], [217, 84, 34], [209, 80, 32]], Fan, HALF_BLACK, [55, 70], [28, 22, 17, 32];
    GlassBellyTigerKing, "Золотисто-чёрный тигровый король с прозрачным брюшком", "Gold Black Tiger King Glass Belly",
        [[166, 193, 118], [128, 159, 93], [152, 181, 107]], Round, SHEER_BODY | TIGER_BANDS, [48, 65], [23, 26, 17, 27];
    BrazilWild, "Бразильская дикая форма", "Brazilian Wild",
        [[83, 197, 109], [71, 85, 36], [72, 107, 67]], Round, WILD_PATCHES, [48, 65], [28, 22, 16, 32];
    BrazilRedRose, "Бразильская красная роза", "Brazilian Red Rose",
        [[211, 99, 62], [177, 51, 10], [231, 61, 12]], Fan, HALF_BLACK, [61, 77], [28, 22, 19, 32];
    MagentaSpearSnakeskin, "Пурпурная копьехвостая змеиная кожа", "Magenta Snakeskin Speartail",
        [[169, 149, 174], [50, 84, 182], [151, 151, 203]], Spear, COBRA, [80, 45], [28, 22, 17, 32];
    RedIronTopaz, "Красный железный топаз", "Red Iron Topaz",
        [[109, 105, 184], [221, 104, 52], [196, 103, 73]], Fan, 0, [59, 75], [28, 22, 18, 32];
    TequilaSunrise, "Текила санрайз", "Tequila Sunrise",
        [[243, 235, 222], [193, 136, 21], [183, 83, 49]], Round, 0, [48, 65], [28, 22, 19, 32];
    AlbinoPhoenixFiretail, "Огнехвостый феникс альбинос", "Albino Phoenix Firetail",
        [[214, 183, 116], [210, 75, 28], [237, 205, 158]], Fan, BOLD_RAYS, [61, 78], [28, 22, 19, 32];
    YellowMicariff, "Жёлтая микарифф", "Yellow Micariff",
        [[204, 193, 104], [227, 207, 22], [225, 209, 111]], Round, 0, [48, 65], [28, 22, 16, 32];
    SteelNebula, "Стальная туманность", "Steel Nebula",
        [[187, 204, 212], [156, 148, 171], [94, 95, 125]], Fan, FIN_SPOTS, [57, 72], [28, 22, 17, 32];
    GingaRubra, "Гинга рубра", "Ginga Rubra",
        [[213, 133, 79], [167, 153, 65], [174, 126, 64]], Round, WILD_PATCHES, [48, 65], [28, 22, 16, 32];
    LazuliMagenta, "Лазурь маджента", "Lazuli with Magenta Gene",
        [[147, 204, 211], [164, 124, 114], [157, 198, 218]], DoubleSword, PEARL, [80, 45], [28, 22, 18, 32];
    RioAbre, "Рио Абре", "Rio Abre",
        [[229, 213, 197], [166, 174, 161], [226, 218, 199]], DoubleSword, WILD_PATCHES, [80, 45], [28, 22, 17, 32];
    MedusaRibbon, "Ленточная медуза", "Medusa Ribbon",
        [[153, 145, 132], [99, 85, 82], [140, 105, 83]], Fan, RIBBON | FINE_LACE, [65, 82], [28, 22, 20, 32];
}

impl ZekeLine {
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
