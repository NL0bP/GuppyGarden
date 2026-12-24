//! Documented crosses and explicitly illustrative selection traits of the guppy collection.

use crate::{Locus, Sex};
use guppy_garden::localization::text as tr;
use rand::Rng;
use serde::{Deserialize, Serialize};

mod appearance;
mod background;
mod designer;
mod forecast;
mod forms;
mod grass;
mod morphology;
mod regional;
use morphology::Morphology;
pub use morphology::{BodyMeasure, VisualMeasure};
pub use regional::zeke::ZekeLine;

pub(crate) use appearance::FinCopyChange;
use appearance::Selection;
pub use appearance::{
    ALBINO, Appearance, BLUE_CAP, BOLD_RAYS, BirthVariation, CARPET, COBRA, CROWNTAIL, CaudalLobe,
    DARK_RIM, DUMBO, DecorativeSpot, ENDLER_PATCHES, FIN_SPOTS, FINE_LACE, FinFolds, FlankSpot, ColorRegion, GOLD_PEDUNCLE,
    GRASS_STIPPLE, HALF_BLACK, KOI_CAP, LUTINO, MACULATUS, MALINKA, METAL_HEAD, MOSAIC, PEARL,
    RED_FLANK, RIBBON, SADDLEBACK_BAND, SHEER_BODY, SHEER_FINS, SPARSE_TAIL_SPOTS, STREAKS,
    SWALLOW, TIGER_BANDS, TailNotch, VAR, WILD_PATCHES,
};
pub use appearance::{CoverPigments, LinePigments};
use background::Background;
pub use designer::GenotypeSpec;
pub use forecast::{forecast, probability_percent};
pub use forms::{DorsalForm, TailForm};
pub use grass::GrassColour;

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Strain {
    MoscowBlue,
    YellowPearl,
    Marlboro,
    Flamenco,
    GreenDelta,
    BlueTopaz,
    BluePlatinum,
    Carpet,
    BroadFan,
    PearlLemon,
    PearlGold,
    PearlGrey,
    MoscowBlack,
    HalfBlackWhite,
    Wild,
    Blond,
    Maculatus,
    Variegated,
    Malinka,
    SilverA,
    SilverB,
    MoscowVeil,
    CarpetFixed,
    BackgroundGrey,
    BackgroundClear,
    CobaltSail,
    ShortfinTangerine,
    ScarletFan,
    SpottedTurquoise,
    AmberDorsalZebra,
    RedBlond,
    GreenCobra,
    BlueSapphire,
    BlueScissortail,
    SnowWhite,
    Black,
    WhiteGhost,
    RedCoral,
    Endler,
    TuxedoKoi,
    BlueCobra,
    Carnation,
    RedCobra,
    GoldenCobra,
    Albino,
    FullRedAlbino,
    SpanishMosaic,
    DumboRedMosaic,
    BlueEagle,
    SkyBlueAlbino,
    YellowPlatinumAlbino,
    PinkAlbino,
    YellowCobraAlbino,
    RedLutino,
    MoscowFiligree,
    GalaxyTigerShow,
    WildDoubleSword,
    WildLowerSword,
    BlueGrass,
    RedGrass,
    SmoothBlue,
    GoldenLace,
    OrangeSnakeskin,
    IridescentBlue,
    MoscowAlbino,
    BerlinHalfBlackRed,
    Malachite,
    SkyRedAlbino,
    PlatinumAlbino,
    RedLace,
    RedMoscow,
    RedKoiAlbino,
    RedKoiBlond,
    PurpleMosaic,
    OrangeMosaic,
    AlbinoMosaic,
    WhiteMosaic,
    JapanBlueMosaic,
    PlatinumMosaic,
    RedMosaic,
    DumboMosaic,
    RibbonMosaic,
    SwallowMosaic,
    BlueEarDumbo,
    KoiMosaic,
    MetalBlack,
    LimeGrass,
    BlackGoldBhb,
    StarGalaxy,
    BlueDragon,
    RedRibbon,
    GoldTopSword,
    DragonHead,
    ViennaEmerald,
    SmokyTurquoise,
    NeonBlue,
    RainbowFan,
    DragonTuxedo,
    NeonRed,
    MetallicVioletNeon,
    VioletNeon,
    FlameCobra,
    GreenMosaic,
    GoldenDoubleSword,
    BlackCobra,
    LeopardCobra,
    RedEndler,
    BlueTarzan,
    GlassShortKoi,
    BlueGalaxy,
    FullRedBlueEar,
    TigerKingCobra,
    BlueTailSnakeskin,
    AlbinoGoldRibbon,
    YellowBackRedDumbo,
    FullGoldRibbon,
    JapanBlueTail,
    RedTailDumbo,
    HalfBlackBlue,
    BlueLace,
    SilveradoAlbino,
    ShortDumboKoi,
    DumboKoi,
    GoldTuxedoRibbon,
    ShortKoiRibbon,
    BlueKoiSnakeskin,
    GreenHalfMoon,
    ShortBlueKoiSnakeskin,
    WhiteTigerSnakeskin,
    GlassRedBlond,
    PandaDumboRibbon,
    DragonSnakeskinRibbon,
    MetalRedLaceRibbon,
    AlbinoRedLaceRibbon,
    MoscowRibbon,
    MetalYellowRibbon,
    AlbinoYellowMetalLace,
    AlbinoSwallowRedRibbon,
    AlbinoYellowMetalRibbon,
    DarkBlueRibbon,
    GlassShortKoiRibbon,
    BlueGrassRibbon,
    AlbinoRedKingCobra,
    HalfBlackBlueRibbon,
    TigerKingCobraRibbon,
    ShortRedTailDumboRibbon,
    BlueDragonRibbon,
    PhoenixRibbon,
    AlbinoYellowKingRibbon,
    MetalBlueRibbon,
    GlassShortKingRibbon,
    PastelRibbon,
    GlassShortHalfBlackRibbon,
    GlassAlbinoYellowLace,
    AlbinoShortBlueKoi,
    WildShortKoiRibbon,
    ShortHalfBlackBlueRibbon,
    Zeke(ZekeLine),
    HalfBlackBlueGrass,
    AmericanBlueGrass,
    RedMosaicHalfmoon,
    YellowTigerMosaicHalfmoon,
    IvoryMosaicHalfmoon,
    KingKoi,
    BlueKoi,
    PandaWhiteFront,
    FullGold,
    SingaBlueTail,
    TuxedoLeopard,
    LeopardHalfmoon,
    ShortKoi,
    SantaClaus,
    RedTailSnakeskin,
    YellowKingCobra,
    MetalWhiteCobra,
    GalaxyWhiteCobra,
    AlbinoYellowLace,
    MetalGoldBlackLace,
    GoldBlackLace,
    PlantedStrawberry,
    PlantedMosaic,
    PlantedYellowMosaic,
    GoldBlackPhoenix,
    WorkshopPurpleDragon,
    WorkshopAlbinoRedRose,
    WorkshopMagnoliaTiger,
    WorkshopSilveradoBlue,
    WorkshopIvoryPurpleMosaic,
    WorkshopBlueMetalSnakeskin,
    WorkshopViennaRoundtail,
    WorkshopYellowSaddleback,
    WorkshopElTigre,
    WorkshopDragonImport,
    WorkshopDragonTrioBlue,
    WorkshopHalfBlackRedRose,
    WorkshopSilveradoRed,
}

impl Strain {
    pub const ALL: &'static [Self] = &[
        Self::MoscowBlue,
        Self::YellowPearl,
        Self::Marlboro,
        Self::Flamenco,
        Self::GreenDelta,
        Self::BlueTopaz,
        Self::BluePlatinum,
        Self::Carpet,
        Self::BroadFan,
        Self::PearlLemon,
        Self::PearlGold,
        Self::PearlGrey,
        Self::MoscowBlack,
        Self::HalfBlackWhite,
        Self::Wild,
        Self::Blond,
        Self::Maculatus,
        Self::Variegated,
        Self::Malinka,
        Self::SilverA,
        Self::SilverB,
        Self::MoscowVeil,
        Self::CarpetFixed,
        Self::BackgroundGrey,
        Self::BackgroundClear,
        Self::CobaltSail,
        Self::ShortfinTangerine,
        Self::ScarletFan,
        Self::SpottedTurquoise,
        Self::AmberDorsalZebra,
        Self::RedBlond,
        Self::GreenCobra,
        Self::BlueSapphire,
        Self::BlueScissortail,
        Self::SnowWhite,
        Self::Black,
        Self::WhiteGhost,
        Self::RedCoral,
        Self::Endler,
        Self::TuxedoKoi,
        Self::BlueCobra,
        Self::Carnation,
        Self::RedCobra,
        Self::GoldenCobra,
        Self::Albino,
        Self::FullRedAlbino,
        Self::SpanishMosaic,
        Self::DumboRedMosaic,
        Self::BlueEagle,
        Self::SkyBlueAlbino,
        Self::YellowPlatinumAlbino,
        Self::PinkAlbino,
        Self::YellowCobraAlbino,
        Self::RedLutino,
        Self::MoscowFiligree,
        Self::GalaxyTigerShow,
        Self::WildDoubleSword,
        Self::WildLowerSword,
        Self::BlueGrass,
        Self::RedGrass,
        Self::SmoothBlue,
        Self::GoldenLace,
        Self::OrangeSnakeskin,
        Self::IridescentBlue,
        Self::MoscowAlbino,
        Self::BerlinHalfBlackRed,
        Self::Malachite,
        Self::SkyRedAlbino,
        Self::PlatinumAlbino,
        Self::RedLace,
        Self::RedMoscow,
        Self::RedKoiAlbino,
        Self::RedKoiBlond,
        Self::PurpleMosaic,
        Self::OrangeMosaic,
        Self::AlbinoMosaic,
        Self::WhiteMosaic,
        Self::JapanBlueMosaic,
        Self::PlatinumMosaic,
        Self::RedMosaic,
        Self::DumboMosaic,
        Self::RibbonMosaic,
        Self::SwallowMosaic,
        Self::BlueEarDumbo,
        Self::KoiMosaic,
        Self::MetalBlack,
        Self::LimeGrass,
        Self::BlackGoldBhb,
        Self::StarGalaxy,
        Self::BlueDragon,
        Self::RedRibbon,
        Self::GoldTopSword,
        Self::DragonHead,
        Self::ViennaEmerald,
        Self::SmokyTurquoise,
        Self::NeonBlue,
        Self::RainbowFan,
        Self::DragonTuxedo,
        Self::NeonRed,
        Self::MetallicVioletNeon,
        Self::VioletNeon,
        Self::FlameCobra,
        Self::GreenMosaic,
        Self::GoldenDoubleSword,
        Self::BlackCobra,
        Self::LeopardCobra,
        Self::RedEndler,
        Self::BlueTarzan,
        Self::GlassShortKoi,
        Self::BlueGalaxy,
        Self::FullRedBlueEar,
        Self::TigerKingCobra,
        Self::BlueTailSnakeskin,
        Self::AlbinoGoldRibbon,
        Self::YellowBackRedDumbo,
        Self::FullGoldRibbon,
        Self::JapanBlueTail,
        Self::RedTailDumbo,
        Self::HalfBlackBlue,
        Self::BlueLace,
        Self::SilveradoAlbino,
        Self::ShortDumboKoi,
        Self::DumboKoi,
        Self::GoldTuxedoRibbon,
        Self::ShortKoiRibbon,
        Self::BlueKoiSnakeskin,
        Self::GreenHalfMoon,
        Self::ShortBlueKoiSnakeskin,
        Self::WhiteTigerSnakeskin,
        Self::GlassRedBlond,
        Self::PandaDumboRibbon,
        Self::DragonSnakeskinRibbon,
        Self::MetalRedLaceRibbon,
        Self::AlbinoRedLaceRibbon,
        Self::MoscowRibbon,
        Self::MetalYellowRibbon,
        Self::AlbinoYellowMetalLace,
        Self::AlbinoSwallowRedRibbon,
        Self::AlbinoYellowMetalRibbon,
        Self::DarkBlueRibbon,
        Self::GlassShortKoiRibbon,
        Self::BlueGrassRibbon,
        Self::AlbinoRedKingCobra,
        Self::HalfBlackBlueRibbon,
        Self::TigerKingCobraRibbon,
        Self::ShortRedTailDumboRibbon,
        Self::BlueDragonRibbon,
        Self::PhoenixRibbon,
        Self::AlbinoYellowKingRibbon,
        Self::MetalBlueRibbon,
        Self::GlassShortKingRibbon,
        Self::PastelRibbon,
        Self::GlassShortHalfBlackRibbon,
        Self::GlassAlbinoYellowLace,
        Self::AlbinoShortBlueKoi,
        Self::WildShortKoiRibbon,
        Self::ShortHalfBlackBlueRibbon,
        Self::HalfBlackBlueGrass,
        Self::AmericanBlueGrass,
        Self::RedMosaicHalfmoon,
        Self::YellowTigerMosaicHalfmoon,
        Self::IvoryMosaicHalfmoon,
        Self::KingKoi,
        Self::BlueKoi,
        Self::PandaWhiteFront,
        Self::FullGold,
        Self::SingaBlueTail,
        Self::TuxedoLeopard,
        Self::LeopardHalfmoon,
        Self::ShortKoi,
        Self::SantaClaus,
        Self::RedTailSnakeskin,
        Self::YellowKingCobra,
        Self::MetalWhiteCobra,
        Self::GalaxyWhiteCobra,
        Self::AlbinoYellowLace,
        Self::MetalGoldBlackLace,
        Self::GoldBlackLace,
        Self::PlantedStrawberry,
        Self::PlantedMosaic,
        Self::PlantedYellowMosaic,
        Self::GoldBlackPhoenix,
        Self::Zeke(ZekeLine::MoscowPurple),
        Self::Zeke(ZekeLine::MoscowGreen),
        Self::Zeke(ZekeLine::AlbinoBlueMoscow),
        Self::Zeke(ZekeLine::MoscowWhite),
        Self::Zeke(ZekeLine::HalfBlackYellow),
        Self::Zeke(ZekeLine::HalfBlackRedRose),
        Self::Zeke(ZekeLine::HalfBlackBlack),
        Self::Zeke(ZekeLine::RedDragon),
        Self::Zeke(ZekeLine::PlatinumRedDragon),
        Self::Zeke(ZekeLine::MetalYellowDragon),
        Self::Zeke(ZekeLine::YellowMosaic),
        Self::Zeke(ZekeLine::PlatinumRedMosaic),
        Self::Zeke(ZekeLine::BlueMosaic),
        Self::Zeke(ZekeLine::ChiliMosaic),
        Self::Zeke(ZekeLine::PandoraBlueMosaic),
        Self::Zeke(ZekeLine::PlatinumIvoryMosaic),
        Self::Zeke(ZekeLine::MetalBlueLace),
        Self::Zeke(ZekeLine::MetalRedLace),
        Self::Zeke(ZekeLine::MetalYellowLace),
        Self::Zeke(ZekeLine::BlackLace),
        Self::Zeke(ZekeLine::MetalBlackLace),
        Self::Zeke(ZekeLine::MetalBlackLaceDark),
        Self::Zeke(ZekeLine::JapanBlueGrass),
        Self::Zeke(ZekeLine::JapanRedGrass),
        Self::Zeke(ZekeLine::PurpleGrass),
        Self::Zeke(ZekeLine::PinkGrass),
        Self::Zeke(ZekeLine::GalaxyOrangeGrass),
        Self::Zeke(ZekeLine::GreyCherryPinkGrass),
        Self::Zeke(ZekeLine::RedSnakeskin),
        Self::Zeke(ZekeLine::MetalRedSnakeskin),
        Self::Zeke(ZekeLine::BlueSnakeskin),
        Self::Zeke(ZekeLine::MetalBlueSnakeskin),
        Self::Zeke(ZekeLine::MetalBlueTailSnakeskin),
        Self::Zeke(ZekeLine::MetalBlackTailSnakeskin),
        Self::Zeke(ZekeLine::MetalPurpleTailSnakeskin),
        Self::Zeke(ZekeLine::MetalBlackBlueTailSnakeskin),
        Self::Zeke(ZekeLine::GreenSnakeskin),
        Self::Zeke(ZekeLine::YellowSnakeskin),
        Self::Zeke(ZekeLine::GoldSnakeskin),
        Self::Zeke(ZekeLine::MetalYellowSnakeskin),
        Self::Zeke(ZekeLine::WhiteKingCobra),
        Self::Zeke(ZekeLine::MetalBlackCobra),
        Self::Zeke(ZekeLine::MetalBlueKingCobra),
        Self::Zeke(ZekeLine::RedKingSpadeCobra),
        Self::Zeke(ZekeLine::AlbinoBlueTopaz),
        Self::Zeke(ZekeLine::AlbinoBlueGrass),
        Self::Zeke(ZekeLine::AlbinoBlueTuxedo),
        Self::Zeke(ZekeLine::AlbinoFullWhite),
        Self::Zeke(ZekeLine::AlbinoRedLace),
        Self::Zeke(ZekeLine::AlbinoRedTopaz),
        Self::Zeke(ZekeLine::AlbinoRedGrass),
        Self::Zeke(ZekeLine::AlbinoPlatinumRedtail),
        Self::Zeke(ZekeLine::AlbinoRedPhoenix),
        Self::Zeke(ZekeLine::AlbinoJapanBlueRedTail),
        Self::Zeke(ZekeLine::AlbinoGermanYellow),
        Self::Zeke(ZekeLine::AlbinoYellowKingCobra),
        Self::Zeke(ZekeLine::AlbinoKohakuKoi),
        Self::Zeke(ZekeLine::AlbinoSnakeskinKoiRibbon),
        Self::Zeke(ZekeLine::AlbinoCherryPinkGrass),
        Self::Zeke(ZekeLine::AlbinoGalaxyRedtail),
        Self::Zeke(ZekeLine::AlbinoDragonMosaic),
        Self::Zeke(ZekeLine::AlbinoRoundTigerKing),
        Self::Zeke(ZekeLine::DumboRedDragon),
        Self::Zeke(ZekeLine::DumboBlueLeopard),
        Self::Zeke(ZekeLine::DumboPlatinumRedMosaic),
        Self::Zeke(ZekeLine::DumboSantaClaus),
        Self::Zeke(ZekeLine::DumboFullGold),
        Self::Zeke(ZekeLine::DumboBlueDragon),
        Self::Zeke(ZekeLine::WhiteLeopard),
        Self::Zeke(ZekeLine::NeonBlueLeopard),
        Self::Zeke(ZekeLine::RedLeopard),
        Self::Zeke(ZekeLine::YellowLeopard),
        Self::Zeke(ZekeLine::AlbinoLeopardSharkfin),
        Self::Zeke(ZekeLine::GalaxyRedCobra),
        Self::Zeke(ZekeLine::AlbinoBlueGalaxy),
        Self::Zeke(ZekeLine::RedGalaxyMosaic),
        Self::Zeke(ZekeLine::GalaxyBlueGrass),
        Self::Zeke(ZekeLine::GalaxyMedusa),
        Self::Zeke(ZekeLine::GoldPhoenix),
        Self::Zeke(ZekeLine::RedPhoenix),
        Self::Zeke(ZekeLine::BluePhoenix),
        Self::Zeke(ZekeLine::GoldKoi),
        Self::Zeke(ZekeLine::ShortWhiteEarKoi),
        Self::Zeke(ZekeLine::RedEarKingKoi),
        Self::Zeke(ZekeLine::RedSnakeskinKoi),
        Self::Zeke(ZekeLine::AlbinoPlatinumKoi),
        Self::Zeke(ZekeLine::GlassShortKoiBlack),
        Self::Zeke(ZekeLine::SilveradoKoiRibbon),
        Self::Zeke(ZekeLine::BalloonKoi),
        Self::Zeke(ZekeLine::RedGalaxyKoi),
        Self::Zeke(ZekeLine::SwallowGoldRedtail),
        Self::Zeke(ZekeLine::SwallowPlatinum),
        Self::Zeke(ZekeLine::SwallowHBRibbon),
        Self::Zeke(ZekeLine::BlueAlbinoSwallow),
        Self::Zeke(ZekeLine::SwallowGalaxyMedusa),
        Self::Zeke(ZekeLine::SwallowMoscowBlack),
        Self::Zeke(ZekeLine::SwallowMetalBlueGrass),
        Self::Zeke(ZekeLine::SwallowFullRed),
        Self::Zeke(ZekeLine::AlbinoRedSwallow),
        Self::Zeke(ZekeLine::AlbinoTopazSwallow),
        Self::Zeke(ZekeLine::SwallowPurpleCobraLace),
        Self::Zeke(ZekeLine::CrownHalfBlackRed),
        Self::Zeke(ZekeLine::CrownRedSaddleback),
        Self::Zeke(ZekeLine::AlbinoCrownPlatinum),
        Self::Zeke(ZekeLine::CrownFullRed),
        Self::Zeke(ZekeLine::YellowPingu),
        Self::Zeke(ZekeLine::PandaPingu),
        Self::Zeke(ZekeLine::PinkPingu),
        Self::Zeke(ZekeLine::JapanPingu),
        Self::Zeke(ZekeLine::ClassicPanda),
        Self::Zeke(ZekeLine::BluePanda),
        Self::Zeke(ZekeLine::BlondPanda),
        Self::Zeke(ZekeLine::AlbinoRedPanda),
        Self::Zeke(ZekeLine::GlassBellyTigerKing),
        Self::Zeke(ZekeLine::BrazilWild),
        Self::Zeke(ZekeLine::BrazilRedRose),
        Self::Zeke(ZekeLine::MagentaSpearSnakeskin),
        Self::Zeke(ZekeLine::RedIronTopaz),
        Self::Zeke(ZekeLine::TequilaSunrise),
        Self::Zeke(ZekeLine::AlbinoPhoenixFiretail),
        Self::Zeke(ZekeLine::YellowMicariff),
        Self::Zeke(ZekeLine::SteelNebula),
        Self::Zeke(ZekeLine::GingaRubra),
        Self::Zeke(ZekeLine::LazuliMagenta),
        Self::Zeke(ZekeLine::RioAbre),
        Self::Zeke(ZekeLine::MedusaRibbon),
        Self::WorkshopPurpleDragon,
        Self::WorkshopAlbinoRedRose,
        Self::WorkshopMagnoliaTiger,
        Self::WorkshopSilveradoBlue,
        Self::WorkshopIvoryPurpleMosaic,
        Self::WorkshopBlueMetalSnakeskin,
        Self::WorkshopViennaRoundtail,
        Self::WorkshopYellowSaddleback,
        Self::WorkshopElTigre,
        Self::WorkshopDragonImport,
        Self::WorkshopDragonTrioBlue,
        Self::WorkshopHalfBlackRedRose,
        Self::WorkshopSilveradoRed,
    ];

    pub fn is_video_line(self) -> bool {
        regional::profile(self).is_some()
            || matches!(
                self,
                Self::CobaltSail
                    | Self::ShortfinTangerine
                    | Self::ScarletFan
                    | Self::SpottedTurquoise
                    | Self::AmberDorsalZebra
                    | Self::RedBlond
                    | Self::GreenCobra
                    | Self::BlueSapphire
                    | Self::BlueScissortail
                    | Self::SnowWhite
                    | Self::Black
                    | Self::WhiteGhost
                    | Self::RedCoral
                    | Self::Endler
                    | Self::TuxedoKoi
                    | Self::BlueCobra
                    | Self::Carnation
                    | Self::RedCobra
                    | Self::GoldenCobra
                    | Self::Albino
                    | Self::BlueGrass
                    | Self::RedGrass
                    | Self::SmoothBlue
                    | Self::GoldenLace
                    | Self::OrangeSnakeskin
                    | Self::IridescentBlue
            )
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::HalfBlackBlueGrass => {
                crate::localization::pick("Получёрная голубая трава", "Half Black Blue Grass")
            }
            Self::AmericanBlueGrass => {
                crate::localization::pick("Американская голубая трава", "American Blue Grass")
            }
            Self::RedMosaicHalfmoon => {
                crate::localization::pick("Красная мозаика полумесяц", "Red Mosaic Halfmoon")
            }
            Self::YellowTigerMosaicHalfmoon => crate::localization::pick(
                "Тигровая жёлтая мозаика полумесяц",
                "Yellow Tiger Mosaic Halfmoon",
            ),
            Self::IvoryMosaicHalfmoon => {
                crate::localization::pick("Мозаика айвори полумесяц", "Ivory Mosaic Halfmoon")
            }
            Self::KingKoi => crate::localization::pick("Королевский кои", "King Koi"),
            Self::BlueKoi => crate::localization::pick("Голубой кои", "Blue Koi"),
            Self::PandaWhiteFront => {
                crate::localization::pick("Панда с белым корпусом", "White-front Panda")
            }
            Self::FullGold => crate::localization::pick("Сплошная золотая", "Full Gold"),
            Self::SingaBlueTail => {
                crate::localization::pick("Синга с синим хвостом", "Singa Blue Tail")
            }
            Self::TuxedoLeopard => crate::localization::pick("Леопард тукседо", "Tuxedo Leopard"),
            Self::LeopardHalfmoon => {
                crate::localization::pick("Леопард полумесяц", "Leopard Halfmoon")
            }
            Self::ShortKoi => crate::localization::pick("Короткотелый кои", "Short Koi"),
            Self::SantaClaus => crate::localization::pick("Санта-Клаус", "Santa Claus"),
            Self::RedTailSnakeskin => {
                crate::localization::pick("Змеиная кожа с красным хвостом", "Red Tail Snakeskin")
            }
            Self::YellowKingCobra => {
                crate::localization::pick("Жёлтая королевская кобра", "Yellow King Cobra")
            }
            Self::MetalWhiteCobra => {
                crate::localization::pick("Белая металлическая кобра", "Metal White Cobra")
            }
            Self::GalaxyWhiteCobra => {
                crate::localization::pick("Белая кобра галактика", "Galaxy White Cobra")
            }
            Self::AlbinoYellowLace => {
                crate::localization::pick("Жёлтое кружево альбинос", "Albino Yellow Lace")
            }
            Self::MetalGoldBlackLace => crate::localization::pick(
                "Металлическое золотисто-чёрное кружево",
                "Metal Gold Black Lace",
            ),
            Self::GoldBlackLace => {
                crate::localization::pick("Золотисто-чёрное кружево", "Gold Black Lace")
            }
            Self::PlantedStrawberry => {
                crate::localization::pick("Клубничка из травника", "Planted Tank Strawberry")
            }
            Self::PlantedMosaic => {
                crate::localization::pick("Пёстрая мозаика из травника", "Planted Tank Mosaic")
            }
            Self::PlantedYellowMosaic => crate::localization::pick(
                "Жёлтая мозаика из травника",
                "Planted Tank Yellow Mosaic",
            ),
            Self::GoldBlackPhoenix => {
                crate::localization::pick("Золотисто-чёрный феникс", "Gold and Black Phoenix")
            }
            Self::WorkshopPurpleDragon => crate::localization::pick(
                "Фиолетовый дракон · Guppy Workshop",
                "Purple Dragon · Guppy Workshop",
            ),
            Self::WorkshopAlbinoRedRose => crate::localization::pick(
                "Красная роза альбинос · Guppy Workshop",
                "Albino Red Rose · Guppy Workshop",
            ),
            Self::WorkshopMagnoliaTiger => {
                crate::localization::pick("Жёлтая тигровая Магнолия", "Yellow Magnolia Tiger")
            }
            Self::WorkshopSilveradoBlue => {
                crate::localization::pick("Синий Сильверадо", "Silverado Blue")
            }
            Self::WorkshopHalfBlackRedRose => crate::localization::pick(
                "Получёрная красная роза · Guppy Workshop",
                "Half Black Red Rose · Guppy Workshop",
            ),
            Self::WorkshopSilveradoRed => {
                crate::localization::pick("Красный Сильверадо", "Silverado Red")
            }
            Self::WorkshopIvoryPurpleMosaic => {
                crate::localization::pick("Пурпурная мозаика айвори", "Ivory Purple Mosaic")
            }
            Self::WorkshopBlueMetalSnakeskin => crate::localization::pick(
                "Синяя металлическая змеиная кожа",
                "Blue Metal Snakeskin",
            ),
            Self::WorkshopViennaRoundtail => {
                crate::localization::pick("Венская круглохвостая", "Vienna Roundtail")
            }
            Self::WorkshopYellowSaddleback => {
                crate::localization::pick("Жёлтая седловидная Saddleback", "Yellow Saddleback")
            }
            Self::WorkshopElTigre => {
                crate::localization::pick("Эндлер El Tigre", "El Tigre Endler")
            }
            Self::WorkshopDragonImport => crate::localization::pick(
                "Дракон из привозного трио",
                "Dragon from the imported trio",
            ),
            Self::WorkshopDragonTrioBlue => {
                crate::localization::pick("Синий самец из трио", "Blue male from the trio")
            }
            Self::Zeke(line) => line.label(),
            Self::MoscowBlue => tr("Московская синяя"),
            Self::YellowPearl => tr("Перламутровая жёлтая"),
            Self::Marlboro => tr("Мальборо"),
            Self::Flamenco => tr("Танцор Фламенко"),
            Self::GreenDelta => tr("Зелёная дельта IFGA"),
            Self::BlueTopaz => tr("Синий Топаз"),
            Self::BluePlatinum => tr("Синяя Платина"),
            Self::Carpet => tr("Ковровая, отбор на веер"),
            Self::CarpetFixed => tr("Ковровая, узкохвостая семья"),
            Self::BroadFan => tr("Широкохвостая"),
            Self::PearlLemon => tr("Перламутр на лимонном"),
            Self::PearlGold => tr("Перламутр на золотом"),
            Self::PearlGrey => tr("Перламутр на сером"),
            Self::MoscowBlack => tr("Чёрная московская"),
            Self::HalfBlackWhite => tr("Получёрная белая (Канада)"),
            Self::Wild => tr("Дикий тип"),
            Self::Blond => tr("Светлый фон blond"),
            Self::Maculatus => tr("Дикое пятно maculatus"),
            Self::Variegated => "Green Variegated",
            Self::Malinka => tr("Малинка"),
            Self::MoscowVeil => tr("Московская вуалевая"),
            Self::SilverA => tr("Серебряная A"),
            Self::SilverB => tr("Серебряная B"),
            Self::BackgroundGrey => tr("Серый фон Сторожева"),
            Self::BackgroundClear => tr("Прозрачный фон Сторожева"),
            Self::CobaltSail => tr("Кобальтовый парус"),
            Self::GoldenLace => crate::localization::pick("Золотистое кружево", "Golden Lace"),
            Self::OrangeSnakeskin => {
                crate::localization::pick("Оранжевая змеиная кожа", "Orange Snakeskin")
            }
            Self::IridescentBlue => {
                crate::localization::pick("Переливчато-синяя", "Iridescent Blue")
            }
            Self::MoscowAlbino => crate::localization::pick("Московский альбинос", "Moscow Albino"),
            Self::BerlinHalfBlackRed => crate::localization::pick(
                "Получёрные красные (берлинцы)",
                "Half Black Red (Berlin)",
            ),
            Self::Malachite => crate::localization::pick("Малахит", "Malachite"),
            Self::SkyRedAlbino => crate::localization::pick("Скай Ред Альбино", "Sky Red Albino"),
            Self::PlatinumAlbino => crate::localization::pick("Платина альбино", "Platinum Albino"),
            Self::RedLace => crate::localization::pick("Красное кружево", "Red Lace"),
            Self::RedMoscow => crate::localization::pick("Московская алая", "Red Moscow"),
            Self::RedKoiAlbino => {
                crate::localization::pick("Красные кои альбино", "Red Koi Albino")
            }
            Self::PurpleMosaic => crate::localization::pick("Фиолетовая мозаика", "Purple Mosaic"),
            Self::OrangeMosaic => crate::localization::pick("Оранжевая мозаика", "Orange Mosaic"),
            Self::AlbinoMosaic => crate::localization::pick("Альбиносная мозаика", "Albino Mosaic"),
            Self::WhiteMosaic => crate::localization::pick("Белая мозаика", "White Mosaic"),
            Self::JapanBlueMosaic => {
                crate::localization::pick("Японская голубая мозаика", "Japan Blue Mosaic")
            }
            Self::PlatinumMosaic => {
                crate::localization::pick("Платиновая мозаика", "Platinum Mosaic")
            }
            Self::RedMosaic => crate::localization::pick("Красная мозаика", "Red Mosaic"),
            Self::DumboMosaic => crate::localization::pick("Мозаика Дамбо", "Dumbo Mosaic"),
            Self::RibbonMosaic => crate::localization::pick("Ленточная мозаика", "Ribbon Mosaic"),
            Self::SwallowMosaic => {
                crate::localization::pick("Мозаика «ласточка»", "Swallow Mosaic")
            }
            Self::BlueEarDumbo => {
                crate::localization::pick("Дамбо с синими грудными плавниками", "Blue Ear Dumbo")
            }
            Self::KoiMosaic => crate::localization::pick("Мозаичные кои", "Mosaic Koi"),
            Self::MetalBlack => crate::localization::pick("Чёрный металлик", "Metal Black"),
            Self::LimeGrass => crate::localization::pick("Лаймовая трава", "Lime Grass"),
            Self::BlackGoldBhb => {
                crate::localization::pick("Чёрно-золотая BHB", "Black and Gold BHB")
            }
            Self::StarGalaxy => crate::localization::pick("Тёмная галактика", "Dark Galaxy"),
            Self::BlueDragon => crate::localization::pick("Голубой дракон", "Blue Dragon"),
            Self::RedRibbon => {
                crate::localization::pick("Краснохвостая ленточная", "Red-tailed Ribbon")
            }
            Self::DragonHead => crate::localization::pick("Драконья голова", "Dragon Head"),
            Self::SmokyTurquoise => {
                crate::localization::pick("Дымчато-бирюзовая", "Smoky Turquoise")
            }
            Self::NeonBlue => crate::localization::pick("Голубой неон", "Neon Blue"),
            Self::RainbowFan => crate::localization::pick("Радужная веерохвостая", "Rainbow Fan"),
            Self::DragonTuxedo => crate::localization::pick("Тукседо-дракон", "Dragon Tuxedo"),
            Self::NeonRed => crate::localization::pick("Красный неон", "Neon Red"),
            Self::MetallicVioletNeon => {
                crate::localization::pick("Металлический фиолетовый неон", "Metallic Violet Neon")
            }
            Self::VioletNeon => crate::localization::pick("Фиолетовый неон", "Violet Neon"),
            Self::FlameCobra => crate::localization::pick("Пламенная кобра", "Flame Cobra"),
            Self::GreenMosaic => crate::localization::pick("Зелёная мозаика", "Green Mosaic"),
            Self::GoldenDoubleSword => {
                crate::localization::pick("Золотой двойной меч", "Golden Double Sword")
            }
            Self::BlackCobra => crate::localization::pick("Чёрная кобра", "Black Cobra"),
            Self::LeopardCobra => crate::localization::pick("Леопардовая кобра", "Leopard Cobra"),
            Self::RedEndler => crate::localization::pick("Красный Эндлер", "Red Endler"),
            Self::BlueTarzan => crate::localization::pick("Синий Тарзан", "Blue Tarzan"),
            Self::GlassShortKoi => {
                crate::localization::pick("Прозрачный короткотелый кои", "See-through Short Koi")
            }
            Self::BlueGalaxy => crate::localization::pick("Синяя галактика", "Blue Galaxy"),
            Self::FullRedBlueEar => crate::localization::pick(
                "Красная с синими грудными плавниками",
                "Full Red Blue Ear",
            ),
            Self::TigerKingCobra => crate::localization::pick(
                "Тигровая жёлтая королевская кобра",
                "Tiger Yellow King Cobra",
            ),
            Self::BlueTailSnakeskin => {
                crate::localization::pick("Змеиная кожа с синим хвостом", "Blue-tail Snakeskin")
            }
            Self::AlbinoGoldRibbon => crate::localization::pick(
                "Золотой альбинос с ленточными плавниками",
                "Albino Full Gold Ribbon",
            ),
            Self::YellowBackRedDumbo => crate::localization::pick(
                "Дамбо с жёлтой спиной и красным хвостом",
                "Yellow-back Red-tail Dumbo",
            ),
            Self::FullGoldRibbon => {
                crate::localization::pick("Золотая ленточная", "Full Gold Ribbon")
            }
            Self::JapanBlueTail => {
                crate::localization::pick("Японская голубая с синим хвостом", "Japan Blue Tail")
            }
            Self::RedTailDumbo => {
                crate::localization::pick("Краснохвостая дамбо", "Red-tail Dumbo")
            }
            Self::HalfBlackBlue => crate::localization::pick("Получёрная синяя", "Half Black Blue"),
            Self::BlueLace => crate::localization::pick("Синее кружево", "Blue Lace"),
            Self::SilveradoAlbino => crate::localization::pick(
                "Альбинос сильверадо с красным хвостом",
                "Albino Silverado Red Tail",
            ),
            Self::ShortDumboKoi => {
                crate::localization::pick("Короткотелый кои дамбо", "Short Dumbo Koi")
            }
            Self::DumboKoi => crate::localization::pick("Кои дамбо", "Dumbo Koi"),
            Self::GoldTuxedoRibbon => crate::localization::pick(
                "Золотая тукседо с ленточными плавниками",
                "Gold Tuxedo Ribbon",
            ),
            Self::ShortKoiRibbon => {
                crate::localization::pick("Короткотелый ленточный кои", "Short Koi Ribbon")
            }
            Self::BlueKoiSnakeskin => {
                crate::localization::pick("Синий кои со змеиным рисунком", "Blue Koi Snakeskin")
            }
            Self::GreenHalfMoon => {
                crate::localization::pick("Зелёный полумесяц", "Green Half Moon")
            }
            Self::ShortBlueKoiSnakeskin => crate::localization::pick(
                "Короткотелый синий кои со змеиным рисунком",
                "Short Blue Koi Snakeskin",
            ),
            Self::WhiteTigerSnakeskin => {
                crate::localization::pick("Белая тигровая змеиная кожа", "White Tiger Snakeskin")
            }
            Self::GlassRedBlond => crate::localization::pick(
                "Светлая красная короткотелая прозрачная",
                "Blond Red Short See-through",
            ),
            Self::PandaDumboRibbon => {
                crate::localization::pick("Ленточная панда дамбо", "Dumbo Panda Ribbon")
            }
            Self::DragonSnakeskinRibbon => crate::localization::pick(
                "Красный дракон со змеиным рисунком и лентами",
                "Red Dragon Snakeskin Ribbon",
            ),
            Self::MetalRedLaceRibbon => crate::localization::pick(
                "Металлическое красное кружево с лентами",
                "Metal Red Lace Ribbon",
            ),
            Self::AlbinoRedLaceRibbon => crate::localization::pick(
                "Альбинос с красным металлическим кружевом и лентами",
                "Albino Metal Red Lace Ribbon",
            ),
            Self::MoscowRibbon => {
                crate::localization::pick("Московская ленточная", "Moscow Ribbon")
            }
            Self::MetalYellowRibbon => {
                crate::localization::pick("Жёлтая металлическая ленточная", "Metal Yellow Ribbon")
            }
            Self::AlbinoYellowMetalLace => crate::localization::pick(
                "Жёлтое металлическое кружево альбинос",
                "Albino Metal Yellow Lace",
            ),
            Self::AlbinoSwallowRedRibbon => crate::localization::pick(
                "Красный альбинос с лентами и хвостом «ласточка»",
                "Albino Full Red Ribbon Swallow",
            ),
            Self::AlbinoYellowMetalRibbon => crate::localization::pick(
                "Жёлтое металлическое кружево альбинос с лентами",
                "Albino Metal Yellow Lace Ribbon",
            ),
            Self::DarkBlueRibbon => {
                crate::localization::pick("Тёмно-синяя ленточная", "Dark Blue Ribbon")
            }
            Self::GlassShortKoiRibbon => crate::localization::pick(
                "Прозрачный короткотелый кои с лентами",
                "See-through Short Koi Ribbon",
            ),
            Self::BlueGrassRibbon => crate::localization::pick(
                "Голубая трава с ленточными плавниками",
                "Blue Grass Ribbon",
            ),
            Self::AlbinoRedKingCobra => crate::localization::pick(
                "Краснохвостая королевская кобра альбинос",
                "Albino Red-tail King Cobra",
            ),
            Self::HalfBlackBlueRibbon => {
                crate::localization::pick("Получёрная синяя ленточная", "Half Black Blue Ribbon")
            }
            Self::TigerKingCobraRibbon => crate::localization::pick(
                "Тигровая жёлтая королевская кобра с лентами и лучами",
                "Tiger Yellow King Cobra Ribbon Swallow",
            ),
            Self::ShortRedTailDumboRibbon => crate::localization::pick(
                "Короткотелая краснохвостая дамбо с лентами",
                "Short Red-tail Dumbo Ribbon",
            ),
            Self::BlueDragonRibbon => {
                crate::localization::pick("Синий дракон с лентами", "Blue Dragon Ribbon")
            }
            Self::PhoenixRibbon => crate::localization::pick("Ленточный феникс", "Phoenix Ribbon"),
            Self::AlbinoYellowKingRibbon => crate::localization::pick(
                "Жёлтая королевская кобра альбинос с лентами",
                "Albino Yellow King Cobra Ribbon",
            ),
            Self::MetalBlueRibbon => {
                crate::localization::pick("Синяя металлическая ленточная", "Metal Blue Ribbon")
            }
            Self::GlassShortKingRibbon => crate::localization::pick(
                "Прозрачная короткотелая жёлтая королевская кобра с лентами",
                "See-through Short Yellow King Cobra Ribbon",
            ),
            Self::PastelRibbon => {
                crate::localization::pick("Пастельная ленточная", "Pastel Ribbon")
            }
            Self::GlassShortHalfBlackRibbon => crate::localization::pick(
                "Прозрачная короткотелая получёрная с лентами",
                "See-through Short Half Black Ribbon",
            ),
            Self::GlassAlbinoYellowLace => crate::localization::pick(
                "Прозрачное жёлтое кружево альбинос с лентами",
                "See-through Albino Yellow Lace Ribbon",
            ),
            Self::AlbinoShortBlueKoi => crate::localization::pick(
                "Короткотелый синий кои альбинос",
                "Albino Short Blue Koi",
            ),
            Self::WildShortKoiRibbon => crate::localization::pick(
                "Короткотелый дикий кои с лентами",
                "Wild Short Koi Ribbon",
            ),
            Self::ShortHalfBlackBlueRibbon => crate::localization::pick(
                "Короткотелая получёрная синяя с лентами",
                "Short Half Black Blue Ribbon",
            ),
            Self::ViennaEmerald => crate::localization::pick("Венский изумруд", "Vienna Emerald"),
            Self::GoldTopSword => {
                crate::localization::pick("Золотистый верхний меч", "Golden Top Sword")
            }
            Self::RedKoiBlond => crate::localization::pick("Красные кои (blond)", "Red Koi Blonde"),
            Self::ShortfinTangerine => tr("Мандариновая короткохвостая"),
            Self::ScarletFan => tr("Алый веер"),
            Self::SpottedTurquoise => tr("Бирюзовая в крапинку"),
            Self::AmberDorsalZebra => tr("Зебра с янтарным спинным"),
            Self::RedBlond => tr("Красный блондин"),
            Self::GreenCobra => tr("Зелёная кобра"),
            Self::BlueSapphire => tr("Синий сапфир"),
            Self::BlueScissortail => tr("Голубой хвост-ножницы"),
            Self::SnowWhite => tr("Белый снег"),
            Self::Black => tr("Чёрная"),
            Self::WhiteGhost => tr("Белый призрак"),
            Self::RedCoral => tr("Красный коралл"),
            Self::Endler => tr("Гуппи Эндлера"),
            Self::TuxedoKoi => tr("Тукседо кои"),
            Self::BlueCobra => tr("Синяя кобра"),
            Self::Carnation => tr("Гуппи-гвоздика"),
            Self::RedCobra => tr("Красная кобра"),
            Self::GoldenCobra => tr("Золотая кобра"),
            Self::Albino => tr("Белый альбинос"),
            Self::FullRedAlbino => tr("Красный альбинос"),
            Self::SpanishMosaic => tr("Испанцы"),
            Self::DumboRedMosaic => tr("Красный дракон Дамбо"),
            Self::BlueEagle => tr("Синий орёл"),
            Self::SkyBlueAlbino => tr("Небесно-голубой альбинос"),
            Self::YellowPlatinumAlbino => tr("Жёлтая платина альбинос"),
            Self::PinkAlbino => tr("Розовый альбинос"),
            Self::YellowCobraAlbino => tr("Жёлтая кобра альбинос"),
            Self::RedLutino => tr("Красный лютино"),
            Self::MoscowFiligree => tr("Московская филигрань-черноголовка"),
            Self::GalaxyTigerShow => "Galaxy Tiger Show",
            Self::WildDoubleSword => tr("Дикий двойной меч"),
            Self::WildLowerSword => tr("Дикий нижний меч"),
            Self::BlueGrass => GrassColour::Blue.label(),
            Self::RedGrass => GrassColour::Red.label(),
            Self::SmoothBlue => GrassColour::SmoothBlue.label(),
        }
    }
}

#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
enum GuppyAncestry {
    #[default]
    Reticulata,
    Wingei,
    Hybrid,
}

impl GuppyAncestry {
    fn is_reticulata(&self) -> bool {
        *self == Self::Reticulata
    }

    fn offspring(self, other: Self) -> Self {
        if self == other { self } else { Self::Hybrid }
    }
}

const fn normal_pigment() -> Locus {
    Locus(0, 0)
}

fn is_normal_pigment(alleles: &Locus) -> bool {
    *alleles == normal_pigment()
}

fn pigment_cross(dam: Locus, sire: Locus, rng: &mut impl Rng) -> Locus {
    if dam == normal_pigment() && sire == normal_pigment() {
        normal_pigment()
    } else {
        dam.cross(sire, rng)
    }
}

/// Ordered copies in the offspring: maternal first, paternal second.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Pair<T>(T, T);

impl<T: Copy + Eq> Pair<T> {
    fn same(value: T) -> Self {
        Self(value, value)
    }
    fn sample(self, rng: &mut impl Rng) -> T {
        if rng.random() { self.0 } else { self.1 }
    }
    fn cross(self, sire: Self, rng: &mut impl Rng) -> Self {
        Self(self.sample(rng), sire.sample(rng))
    }
    fn has(self, value: T) -> bool {
        self.0 == value || self.1 == value
    }
    fn inherited(self, dam: Self, sire: Self) -> bool {
        dam.has(self.0) && sire.has(self.1)
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct SexMarks {
    var: bool,
    malinka: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    grass: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    rose_half_black: bool,
}

// Khoo et al., 1999, Green Variegated. Applied solely to the paternal Var
// marker relative to the sex-determining region, not to other markings.
pub const VAR_RECOMBINANTS_PER_THOUSAND: u32 = 19;

fn valid_locus(locus: Locus) -> bool {
    locus.0 <= 1 && locus.1 <= 1
}

fn inherited_locus(child: Locus, dam: Locus, sire: Locus) -> bool {
    [dam.0, dam.1].contains(&child.0) && [sire.0, sire.1].contains(&child.1)
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Genome {
    sex: Sex,
    blond: Locus,
    #[serde(default = "normal_pigment", skip_serializing_if = "is_normal_pigment")]
    albino: Locus,
    #[serde(default = "normal_pigment", skip_serializing_if = "is_normal_pigment")]
    lutino: Locus,
    #[serde(default = "normal_pigment", skip_serializing_if = "is_normal_pigment")]
    asian_blau: Locus,
    #[serde(default, skip_serializing_if = "GuppyAncestry::is_reticulata")]
    ancestry: GuppyAncestry,
    #[serde(flatten)]
    background: Background,
    chromosomes: Pair<SexMarks>,
    y_maculatus: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    y_silverado_red: bool,
    selection: Selection,
    #[serde(default)]
    morphology: Morphology,
}

impl Genome {
    pub(crate) fn vary_fins(&mut self, rng: &mut impl Rng) -> FinCopyChange {
        self.selection.vary_fins(rng)
    }

    pub(crate) fn before_birth_variation(mut self, change: FinCopyChange) -> Option<Self> {
        self.selection.restore_birth_copy(change).then_some(self)
    }

    pub(crate) fn variation_copies(&self, locus: BirthVariation) -> [i8; 2] {
        self.selection.variation_copies(locus)
    }

    pub(crate) fn exchange_version(self) -> u8 {
        if self.selection.has_body_contour() || self.selection.has_fin_ray_bends() { 15 }
        else if self.selection.has_extended_fin_rays() { 14 }
        else if self.selection.has_fin_rays() { 13 }
        else if self.selection.has_extended_contours() { 12 }
        else if self.selection.has_fin_contours() { 11 }
        else if self.morphology.has_targets() || self.selection.has_large_spots() { 10 }
        else if self.selection.has_free_dorsal() { 9 }
        else if self.selection.has_spots() || self.genotype().requires_extended_shape() { 8 }
        else if self.selection.requires_editor_exchange() { 7 }
        else if [self.morphology.anal_scale, self.morphology.pectoral_scale, self.morphology.pelvic_scale]
            .into_iter().any(|pair| pair != Pair::same(100)) { 6 }
        else { self.selection.exchange_version() }
    }

    pub(crate) fn roe_exchange_version(self) -> u8 {
        if self.selection.has_body_contour() || self.selection.has_fin_ray_bends() { 14 }
        else if self.selection.has_extended_fin_rays() { 13 }
        else if self.selection.has_fin_rays() { 12 }
        else if self.selection.has_extended_contours() { 11 }
        else if self.selection.has_fin_contours() { 10 }
        else if self.morphology.has_targets() || self.selection.has_large_spots() { 9 }
        else if self.selection.has_free_dorsal() { 8 }
        else if self.selection.has_spots() || self.genotype().requires_extended_shape() { 7 }
        else if self.selection.requires_editor_exchange() { 6 }
        else if [self.morphology.anal_scale, self.morphology.pectoral_scale, self.morphology.pelvic_scale]
            .into_iter().any(|pair| pair != Pair::same(100)) { 5 }
        else { self.selection.exchange_version() }
    }

    pub fn founder(strain: Strain, sex: Sex) -> Self {
        let grass = matches!(
            strain,
            Strain::BlueGrass | Strain::RedGrass | Strain::SmoothBlue
        );
        let x = SexMarks {
            var: strain == Strain::Variegated,
            malinka: strain == Strain::Malinka,
            grass,
            rose_half_black: strain == Strain::WorkshopHalfBlackRedRose,
        };
        // The reference Var male is the usual X(Var) Y(Var) parent in the
        // reciprocal cross. The paper also describes a separate exceptional pair.
        let second = SexMarks {
            var: x.var,
            malinka: x.malinka && sex == Sex::Dam,
            grass: x.grass && sex == Sex::Dam,
            rose_half_black: x.rose_half_black && sex == Sex::Dam,
        };
        // The named blond stocks use the game’s recessive blond background.
        let b = u8::from(matches!(
            strain,
            Strain::Blond
                | Strain::RedBlond
                | Strain::RedKoiBlond
                | Strain::GlassRedBlond
                | Strain::Zeke(ZekeLine::BlondPanda)
        ));
        let a = u8::from(
            matches!(
                strain,
                Strain::Albino
                    | Strain::WorkshopAlbinoRedRose
                    | Strain::FullRedAlbino
                    | Strain::MoscowAlbino
                    | Strain::AlbinoMosaic
                    | Strain::AlbinoGoldRibbon
                    | Strain::SilveradoAlbino
                    | Strain::AlbinoRedLaceRibbon
                    | Strain::AlbinoYellowMetalLace
                    | Strain::AlbinoSwallowRedRibbon
                    | Strain::AlbinoYellowMetalRibbon
                    | Strain::AlbinoRedKingCobra
                    | Strain::AlbinoYellowKingRibbon
                    | Strain::GlassAlbinoYellowLace
                    | Strain::AlbinoShortBlueKoi
                    | Strain::SkyRedAlbino
                    | Strain::PlatinumAlbino
                    | Strain::RedKoiAlbino
                    | Strain::SkyBlueAlbino
                    | Strain::YellowPlatinumAlbino
                    | Strain::PinkAlbino
                    | Strain::AlbinoYellowLace
                    | Strain::YellowCobraAlbino
            ) || matches!(strain, Strain::Zeke(line) if line.is_albino()),
        );
        let l = u8::from(strain == Strain::RedLutino);
        Self {
            sex,
            blond: Locus(b, b),
            albino: Locus(a, a),
            lutino: Locus(l, l),
            asian_blau: match strain {
                Strain::BlueGrass => Locus(0, 1),
                Strain::SmoothBlue => Locus(1, 1),
                _ => normal_pigment(),
            },
            ancestry: match strain {
                Strain::Endler | Strain::RedEndler | Strain::WorkshopElTigre => {
                    GuppyAncestry::Wingei
                }
                Strain::WorkshopYellowSaddleback => GuppyAncestry::Hybrid,
                _ => GuppyAncestry::Reticulata,
            },
            background: Background::founder(strain),
            chromosomes: Pair(x, second),
            y_maculatus: strain == Strain::Maculatus && sex == Sex::Sire,
            y_silverado_red: strain == Strain::WorkshopSilveradoRed && sex == Sex::Sire,
            selection: Selection::founder(strain, sex),
            morphology: Morphology::founder(strain),
        }
    }

    pub fn form_founder(form: TailForm, sex: Sex) -> Self {
        Self {
            selection: Selection::reference(form),
            ..Self::founder(Strain::Wild, sex).without_estimated_background()
        }
    }

    pub fn offspring(dam: Self, sire: Self, sex: Sex, rng: &mut impl Rng) -> Self {
        let maternal = dam.chromosomes.sample(rng);
        let usual = sire.paternal_marks(sex);
        let alternate = if sex == Sex::Dam {
            sire.chromosomes.1
        } else {
            sire.chromosomes.0
        };
        let mut paternal = usual;
        if usual.var != alternate.var && rng.random_ratio(VAR_RECOMBINANTS_PER_THOUSAND, 1000) {
            paternal.var = alternate.var;
        }
        Self {
            sex,
            blond: dam.blond.cross(sire.blond, rng),
            background: dam.background.cross(sire.background, rng),
            chromosomes: Pair(maternal, paternal),
            y_maculatus: sex == Sex::Sire && sire.y_maculatus,
            y_silverado_red: sex == Sex::Sire && sire.y_silverado_red,
            selection: dam.selection.cross(sire.selection, rng),
            morphology: dam.morphology.cross(sire.morphology, rng),
            albino: pigment_cross(dam.albino, sire.albino, rng),
            lutino: pigment_cross(dam.lutino, sire.lutino, rng),
            asian_blau: pigment_cross(dam.asian_blau, sire.asian_blau, rng),
            ancestry: dam.ancestry.offspring(sire.ancestry),
        }
    }

    fn paternal_marks(self, sex: Sex) -> SexMarks {
        if sex == Sex::Dam {
            self.chromosomes.0
        } else {
            self.chromosomes.1
        }
    }

    pub fn possible_child(self, dam: Self, sire: Self, sex: Sex) -> bool {
        self.possible_child_with_variation(dam, sire, sex, None)
    }

    pub(crate) fn possible_child_with_variation(
        self,
        dam: Self,
        sire: Self,
        sex: Sex,
        recorded: Option<FinCopyChange>,
    ) -> bool {
        self.sex == sex
            && dam.sex == Sex::Dam
            && sire.sex == Sex::Sire
            && self.valid()
            && inherited_locus(self.blond, dam.blond, sire.blond)
            && inherited_locus(self.albino, dam.albino, sire.albino)
            && inherited_locus(self.lutino, dam.lutino, sire.lutino)
            && inherited_locus(self.asian_blau, dam.asian_blau, sire.asian_blau)
            && self.ancestry == dam.ancestry.offspring(sire.ancestry)
            && self.background.inherited(dam.background, sire.background)
            && dam.chromosomes.has(self.chromosomes.0)
            && self.chromosomes.1.malinka == sire.paternal_marks(sex).malinka
            && self.chromosomes.1.grass == sire.paternal_marks(sex).grass
            && self.chromosomes.1.rose_half_black == sire.paternal_marks(sex).rose_half_black
            && [sire.chromosomes.0.var, sire.chromosomes.1.var].contains(&self.chromosomes.1.var)
            && self.y_maculatus == (sex == Sex::Sire && sire.y_maculatus)
            && self.y_silverado_red == (sex == Sex::Sire && sire.y_silverado_red)
            && self
                .selection
                .inherited(dam.selection, sire.selection, recorded)
            && self.morphology.inherited(dam.morphology, sire.morphology)
    }

    pub fn appearance(self, sex: Sex) -> Appearance {
        let blond = self.blond.dose() == 2;
        let albino = self.albino.dose() == 2;
        let mut markings = if albino {
            ALBINO
        } else if self.lutino.dose() == 2 {
            LUTINO
        } else {
            0
        };
        if self.chromosomes.0.var || self.chromosomes.1.var {
            markings |= VAR;
        }
        if sex == Sex::Sire {
            if self.y_maculatus && !blond && !albino {
                markings |= MACULATUS;
            }
            if self.chromosomes.0.malinka {
                markings |= MALINKA;
            }
        }
        let rose_dose = u8::from(self.chromosomes.0.rose_half_black)
            + u8::from(self.chromosomes.1.rose_half_black);
        if rose_dose != 0 {
            markings |= HALF_BLACK;
        }
        let mut measures = self.morphology.measures(sex);
        if sex == Sex::Sire && self.ancestry == GuppyAncestry::Wingei {
            // Express the shorter adult male without rewriting inherited
            // length alleles in existing nurseries.
            measures[0] -= 4;
        }
        let mut appearance = self.selection.express(
            sex,
            self.background,
            blond,
            markings,
            self.grass_colour(),
            measures,
        );
        if rose_dose != 0 && appearance.ornaments & HALF_BLACK != 0 {
            appearance.half_black_strength =
                self.selection.rose_half_black_strength(sex, rose_dose);
        }
        appearance.silverado_red = sex == Sex::Sire && self.y_silverado_red;
        appearance.anal_scale_pct = self.morphology.mean_scale(self.morphology.anal_scale);
        appearance.pectoral_scale_pct = self.morphology.mean_scale(self.morphology.pectoral_scale);
        appearance.pelvic_scale_pct = self.morphology.mean_scale(self.morphology.pelvic_scale);
        self.morphology.express_shape(&mut appearance);
        self.morphology.express_targets(&mut appearance);
        appearance
    }

    pub fn grass_colour(self) -> Option<GrassColour> {
        (self.chromosomes.0.grass || self.chromosomes.1.grass)
            .then(|| GrassColour::ALL[self.asian_blau.dose()])
    }

    pub fn background_formula(self) -> String {
        self.background.formula(false)
    }

    pub fn background_formula_with_estimates(self) -> String {
        self.background.formula(true)
    }
    pub fn background_name(self) -> Option<&'static str> {
        self.background.name()
    }

    pub fn has_estimated_background(self) -> bool {
        self.background.has_estimates()
    }

    pub(crate) fn without_estimated_background(mut self) -> Self {
        self.background = self.background.without_estimates();
        self
    }

    pub(crate) fn apply_background_from_founder(&mut self, reference: Self) {
        if reference.has_estimated_background()
            && self.background == reference.background.without_estimates()
        {
            self.background = reference.background;
        }
    }

    pub fn genotype_description(self, sex: Sex) -> String {
        let b = match self.blond.dose() {
            0 => "+/+",
            1 => "+/b",
            _ => "b/b",
        };
        // In Khoo's notation the superscript + identifies the wild-type allele.
        let var = |present| if present { "Var" } else { "Var⁺" };
        let x = |marks: SexMarks| {
            let grass = if marks.grass { ", Gra" } else { "" };
            let rose = if marks.rose_half_black { ", Hb" } else { "" };
            guppy_garden::localized_format!(
                "X({}, малинка{}{grass}{rose})",
                "X({}, raspberry{}{grass}{rose})",
                var(marks.var),
                sign(marks.malinka)
            )
        };
        let second = match sex {
            Sex::Dam => x(self.chromosomes.1),
            Sex::Sire => format!(
                "Y({}, maculatus{}{})",
                var(self.chromosomes.1.var),
                sign(self.y_maculatus),
                if self.y_silverado_red { ", Sr" } else { "" },
            ),
        };
        let background = match (self.background.name(), self.background.loci()) {
            (Some(name), _) => name,
            (None, Some(_)) => tr("гетерозигота вне таблицы названий"),
            _ => tr("неизвестные копии отмечены знаком ?"),
        };
        let mut description = format!(
            "blond {b} · {} / {second} · M/G/E/X {} ({background})",
            x(self.chromosomes.0),
            self.background_formula_with_estimates()
        );
        if self.has_estimated_background() {
            description.push_str(crate::localization::pick(
                " · * копия оценена по внешности",
                " · * copy estimated from appearance",
            ));
        }
        match self.albino.dose() {
            0 => {}
            1 => description.push_str(" · albino A/a"),
            _ => description.push_str(" · albino a/a"),
        }
        match self.lutino.dose() {
            0 => {}
            1 => description.push_str(" · lutino L/l"),
            _ => description.push_str(" · lutino l/l"),
        }
        if self.asian_blau.dose() != 0 || self.grass_colour().is_some() {
            description.push_str(" · Asian Blau ");
            description.push_str(GrassColour::ALL[self.asian_blau.dose()].genotype());
        }
        match self.ancestry {
            GuppyAncestry::Reticulata => {}
            GuppyAncestry::Wingei => description.push_str(" · Poecilia wingei"),
            GuppyAncestry::Hybrid => {
                description.push_str(" · ");
                description.push_str(tr("Потомок гибридной линии P. wingei × P. reticulata"));
            }
        }
        description
    }

    pub fn blond_locus(self) -> Locus {
        self.blond
    }
    pub fn with_blond_locus(mut self, locus: Locus) -> Self {
        self.blond = locus;
        self
    }

    /// The documented founder markers remain stable when photo-based colours
    /// and fin proportions are refined. Stored families retain their own values.
    pub fn matches_founder_loci(self, reference: Self) -> bool {
        self.sex == reference.sex
            && self.blond == reference.blond
            && self.albino == reference.albino
            && self.lutino == reference.lutino
            && self.asian_blau == reference.asian_blau
            && self.ancestry == reference.ancestry
            && self.background.matches_founder(reference.background)
            && self.chromosomes == reference.chromosomes
            && self.y_maculatus == reference.y_maculatus
            && self.y_silverado_red == reference.y_silverado_red
            && self.selection.has_same_markers(reference.selection)
    }

    pub fn valid(self) -> bool {
        valid_locus(self.blond)
            && valid_locus(self.albino)
            && valid_locus(self.lutino)
            && valid_locus(self.asian_blau)
            && self.background.valid()
            && (self.sex == Sex::Sire || !(self.y_maculatus || self.y_silverado_red))
            && (self.sex == Sex::Dam
                || !(self.chromosomes.1.malinka
                    || self.chromosomes.1.grass
                    || self.chromosomes.1.rose_half_black))
            && self.selection.valid()
            && self.morphology.valid()
    }
}

fn sign(present: bool) -> char {
    if present { '+' } else { '−' }
}

#[cfg(test)]
mod tests;
