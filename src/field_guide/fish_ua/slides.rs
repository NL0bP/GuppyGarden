use super::Slide;
use guppy_garden::lineage::{Strain, ZekeLine};

pub(super) const SLIDES: &[Slide] = &[
    Slide {
        seconds: 120,
        name: ("Слоновые уши", "Dumbo Ear"),
        note: (
            "У этих рыб хорошо видны увеличенные грудные плавники сразу за жабрами.",
            "The enlarged pectoral fins stand out just behind the gills.",
        ),
        fish: &[
            ("Dumbo Ear Red Mosaic", Strain::DumboRedMosaic),
            (
                "Dumbo Ear Red Dragon",
                Strain::Zeke(ZekeLine::DumboRedDragon),
            ),
            ("Dumbo Ear Red Tail", Strain::RedTailDumbo),
        ],
    },
    Slide {
        seconds: 124,
        name: ("Трава", "Grass"),
        note: (
            "Сравните мелкий крап на голубых плавниках. У HB Blue Grass тёмная задняя половина корпуса, у American Blue Grass хвост светлее, с бирюзовым отливом.",
            "Compare the fine flecks on the blue fins. HB Blue Grass has a dark rear body, while American Blue Grass has a paler, turquoise tail.",
        ),
        fish: &[
            ("Blue Grass", Strain::BlueGrass),
            ("HB Blue Grass", Strain::HalfBlackBlueGrass),
            ("Red Grass", Strain::RedGrass),
            ("American Blue Grass", Strain::AmericanBlueGrass),
        ],
    },
    Slide {
        seconds: 132,
        name: ("Драконы", "Dragon"),
        note: (
            "У обоих самцов широко раскрыты хвосты. Один веер красный с тёмным рисунком, другой синий.",
            "Both males spread broad tails. One fan is red with dark markings and the other is blue.",
        ),
        fish: &[
            ("Red Dragon", Strain::Zeke(ZekeLine::RedDragon)),
            ("Blue Dragon", Strain::BlueDragon),
        ],
    },
    Slide {
        seconds: 140,
        name: ("Мозаика", "Mosaic"),
        note: (
            "HM означает Halfmoon, «полумесяц». Сравните округлую кромку широкого веера HM с более прямой кромкой Delta.",
            "HM stands for Halfmoon. Compare the rounded edge of the broad HM fan with the straighter edge on a Delta.",
        ),
        fish: &[
            ("Red Mosaic HM", Strain::RedMosaicHalfmoon),
            ("Red Mosaic Delta", Strain::Zeke(ZekeLine::ChiliMosaic)),
            ("White Mosaic Delta", Strain::WhiteMosaic),
            ("Yellow Tiger Mosaic HM", Strain::YellowTigerMosaicHalfmoon),
            ("Ivory Mosaic HM", Strain::IvoryMosaicHalfmoon),
        ],
    },
    Slide {
        seconds: 148,
        name: ("Московские", "Moscow"),
        note: (
            "На таблице видно, как цвет бока продолжается на спинном и хвостовом плавниках. Красный экземпляр подписан Wild Red.",
            "The flank colour carries into the dorsal and tail. The red specimen is captioned Wild Red.",
        ),
        fish: &[
            ("Blue Moscow", Strain::MoscowBlue),
            ("Purple Moscow", Strain::Zeke(ZekeLine::MoscowPurple)),
            ("Wild Red", Strain::RedMoscow),
            ("Black Moscow", Strain::MoscowBlack),
            ("Green Moscow", Strain::Zeke(ZekeLine::MoscowGreen)),
            (
                "Albino Blue Moscow",
                Strain::Zeke(ZekeLine::AlbinoBlueMoscow),
            ),
        ],
    },
    Slide {
        seconds: 152,
        name: ("Тукседо", "Tuxedo / Half Black"),
        note: (
            "HB означает Half Black, «получёрная». За светлой передней частью корпуса виден тёмный участок перед хвостом. Сам хвост бывает разного цвета.",
            "HB stands for Half Black. Look for a dark patch on the rear body behind the lighter front. Tail colour varies.",
        ),
        fish: &[
            ("HB Blue", Strain::HalfBlackBlue),
            ("HB Red", Strain::BerlinHalfBlackRed),
            ("HB Red Rose", Strain::Zeke(ZekeLine::HalfBlackRedRose)),
            ("HB White", Strain::HalfBlackWhite),
            ("HB Yellow", Strain::Zeke(ZekeLine::HalfBlackYellow)),
            ("HB Black", Strain::Zeke(ZekeLine::HalfBlackBlack)),
        ],
    },
    Slide {
        seconds: 160,
        name: ("Одноцветные альбиносы", "Solid albinos"),
        note: (
            "Для сравнения показаны четыре окраса рыб с красноватыми глазами, от голубого топаза до сплошного красного.",
            "Four colours are illustrated on fish with reddish eyes, from blue topaz to solid red.",
        ),
        fish: &[
            ("Albino Blue Topaz", Strain::Zeke(ZekeLine::AlbinoBlueTopaz)),
            ("Albino Full White", Strain::Zeke(ZekeLine::AlbinoFullWhite)),
            ("Albino Full Platinum", Strain::PlatinumAlbino),
            ("Albino Full Red", Strain::FullRedAlbino),
        ],
    },
    Slide {
        seconds: 168,
        name: ("Редкие в подборке", "Rare Guppies in the video"),
        note: (
            "У классической панды светлая передняя часть и тёмный хвост. У второго варианта белый корпус и светлое пятно на тёмном хвосте.",
            "The classic panda has a pale front and dark tail. The second form has a white body and a pale spot on the dark tail.",
        ),
        fish: &[
            ("King Koi", Strain::KingKoi),
            ("Blue Koi", Strain::BlueKoi),
            ("White Moscow", Strain::Zeke(ZekeLine::MoscowWhite)),
            ("Snow White", Strain::SnowWhite),
            ("Panda (Old Vers)", Strain::Zeke(ZekeLine::ClassicPanda)),
            ("Panda (New Vers)", Strain::PandaWhiteFront),
        ],
    },
    Slide {
        seconds: 176,
        name: ("Другие окрасы", "Any Other Color"),
        note: (
            "Сравните рисунок веера у двух леопардов и цвет хвоста у двух японских голубых. Надписи сохранены в том виде, в каком они видны в кадре.",
            "Compare the fans of the two leopards, then the tails of the two Japanese Blue fish. The labels follow the on-screen captions.",
        ),
        fish: &[
            ("Full Gold", Strain::FullGold),
            ("Pingu Guppy", Strain::Zeke(ZekeLine::YellowPingu)),
            ("Singa BlueTail", Strain::SingaBlueTail),
            ("Japanese BlueTail", Strain::JapanBlueTail),
            (
                "Japanese Blue RedTail",
                Strain::Zeke(ZekeLine::AlbinoJapanBlueRedTail),
            ),
            ("Tuxedo Leopard", Strain::TuxedoLeopard),
            ("Leopard Halfmoon", Strain::LeopardHalfmoon),
            ("Tuxedo Koi", Strain::TuxedoKoi),
            ("Albino Koi", Strain::RedKoiAlbino),
            ("Short Koi Guppy", Strain::ShortKoi),
            ("Santa Claus", Strain::SantaClaus),
            ("Galaxy BlueTail", Strain::BlueGalaxy),
            ("Phoenix", Strain::GoldBlackPhoenix),
        ],
    },
    Slide {
        seconds: 184,
        name: ("Кобра и змеиная кожа", "Cobra / Snakeskin"),
        note: (
            "У Snakeskin RedTail мелкая сетка заметна на серебристом боку, а хвост почти одноцветный. У белых кобр рисунок продолжается на светлом веере.",
            "Snakeskin RedTail has fine reticulation on a silvery flank and a mostly solid tail. The white cobras carry markings across their pale fans.",
        ),
        fish: &[
            ("Snakeskin RedTail", Strain::RedTailSnakeskin),
            ("Yellow King Cobra", Strain::YellowKingCobra),
            ("Metal White Cobra", Strain::MetalWhiteCobra),
            ("Galaxy White Cobra", Strain::GalaxyWhiteCobra),
            ("Albino Cobra RedTail", Strain::AlbinoRedKingCobra),
            ("Tiger King Cobra", Strain::TigerKingCobra),
            ("Snakeskin BlueTail", Strain::BlueTailSnakeskin),
        ],
    },
    Slide {
        seconds: 196,
        name: ("Кружево и филигрань", "Lace / Filigree"),
        note: (
            "Смотрите на тонкие линии между лучами хвоста и на сеточку вдоль бока. Цвет головы у металлических форм может отличаться от цвета плавников.",
            "Look for fine lines between the tail rays and reticulation along the flank. Metallic forms can have a head colour distinct from their fins.",
        ),
        fish: &[
            ("Yellow Lace", Strain::GoldenLace),
            ("Metal Yellow Lace", Strain::Zeke(ZekeLine::MetalYellowLace)),
            ("Red Lace", Strain::RedLace),
            ("Albino Red Lace", Strain::Zeke(ZekeLine::AlbinoRedLace)),
            ("Metal Red Lace", Strain::Zeke(ZekeLine::MetalRedLace)),
            ("Albino Yellow Lace", Strain::AlbinoYellowLace),
            ("Albino Metal Yellow Lace", Strain::AlbinoYellowMetalLace),
            ("Metal Gold Black Lace", Strain::MetalGoldBlackLace),
            ("Metal Blue Lace", Strain::Zeke(ZekeLine::MetalBlueLace)),
            ("Black Lace", Strain::Zeke(ZekeLine::BlackLace)),
            (
                "Metal Black Lace",
                Strain::Zeke(ZekeLine::MetalBlackLaceDark),
            ),
            ("Gold Black Lace", Strain::GoldBlackLace),
            (
                "Metal Black Lace (New Vers)",
                Strain::Zeke(ZekeLine::MetalBlackLace),
            ),
            ("Blue Lace", Strain::BlueLace),
        ],
    },
];
