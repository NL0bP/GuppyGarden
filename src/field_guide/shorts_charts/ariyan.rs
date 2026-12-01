use super::{Entry, entry};
use guppy_garden::lineage::Strain::*;

pub(super) const SOURCE: &str = "RnocMe9fyyg";

pub(super) const STRAINS: &[Entry] = &[
    entry(
        SmokyTurquoise,
        "Bleu turquoise",
        "Серебристо-бирюзовый бок, дымчатый полупрозрачный хвост и низкий светлый спинной плавник.",
        "A silver-turquoise flank, smoky translucent tail and low, pale dorsal fin.",
    ),
    entry(
        NeonBlue,
        "Bleu néon",
        "На фоне светлого кремового корпуса выделяется голубой хвост. Глаз тёмный.",
        "A powder-blue tail stands out against the pale cream body. The eye is dark.",
    ),
    entry(
        MoscowBlue,
        "Bleu moscou",
        "Тёмный сине-зелёный корпус и хвост цвета индиго. В игре доступна синяя московская.",
        "A dark blue-green body with an indigo tail. This card uses the existing Blue Moscow stock.",
    ),
    entry(
        RainbowFan,
        "Arc-en-ciel",
        "У основания веера виден голубой цвет, дальше по лучам появляется тёплый охристо-оранжевый оттенок.",
        "The fan is blue at its base, with warm orange-ochre along the outer rays.",
    ),
    entry(
        BerlinHalfBlackRed,
        "Tuxedo rouge sang",
        "На фото видны тёмная задняя половина корпуса и оранжево-красный хвост. По сочетанию этих признаков подобрана берлинская получёрная красная.",
        "A dark hindbody and an orange-red tail are visible in the photo. Berlin Half Black Red was chosen for this combination.",
    ),
    entry(
        ScarletFan,
        "Tuxedo rouge",
        "У самца на плакате серебристо-синий перед корпуса и короткий красно-оранжевый хвост. Для селекции доступен «Алый веер» с таким окрасом. Его крупные складчатые плавники можно сравнить со снимком Arowanafishfarm в Фотоатласе.",
        "The male on the chart has a silver-blue forebody and a short red-orange tail. Scarlet Fan stock shares this colour pattern. Its large, pleated fins can be compared with the Arowanafishfarm specimen in the Photo Atlas.",
    ),
    entry(
        BlackGoldBhb,
        "Tuxedo gold",
        "Тёмное хвостовое стебло отделяет светлый корпус от золотистого хвоста с полосами. По этому рисунку подобрана чёрно-золотая линия.",
        "A dark peduncle separates the pale body from a striped golden tail. The black-and-gold stock was chosen for this pattern.",
    ),
    entry(
        DragonTuxedo,
        "Tuxedo dragon",
        "За тёмной задней половиной корпуса раскрывается золотисто-оранжевый веер с тёмными поперечными полосами.",
        "A golden-orange fan with dark transverse bands opens behind the dark hindbody.",
    ),
    entry(
        YellowPearl,
        "Silver jaune",
        "Серебристый бок с лёгким сиреневым отливом и бледно-лимонный хвост. Близкий игровой окрас — жёлтый жемчуг.",
        "A silvery flank with a lilac sheen and a pale lemon tail. Yellow Pearl is the closest game stock.",
    ),
    entry(
        RedMoscow,
        "Rouge sang",
        "Корпус и плавники почти сплошь красно-оранжевые. Для селекции подобрана московская алая.",
        "The body and fins are almost solid orange-red. Red Moscow represents this colour in the breeding room.",
    ),
    entry(
        NeonRed,
        "Rouge néon",
        "Бок светлый, с розовым оттенком. Красно-оранжевый хвост ярче полупрозрачного красноватого спинного плавника.",
        "The flank is pale pink. The red-orange tail is brighter than the translucent reddish dorsal fin.",
    ),
    entry(
        Marlboro,
        "Rouge argent",
        "Металлически-серебристый бок переходит в красно-оранжевый веер. В игре такое сочетание есть у линии «Мальборо».",
        "A metallic silver flank contrasts with a red-orange fan. The existing Marlboro stock shares these colours.",
    ),
    entry(
        MetallicVioletNeon,
        "Néon violet métallique",
        "Сиреневый отблеск на передней части корпуса сочетается с медным оттенком хвоста и его тонким рисунком.",
        "A lilac sheen on the forebody gives way to a copper-toned tail with fine markings.",
    ),
    entry(
        VioletNeon,
        "Neon violet",
        "Светлый серебристо-голубой бок и тёмный фиолетово-синий веер.",
        "A pale silver-blue flank and a deep indigo-violet fan.",
    ),
    entry(
        FlameCobra,
        "Cobra flamme",
        "У основания хвоста виден золотисто-жёлтый цвет. Ближе к краю появляются красно-оранжевые участки.",
        "The tail is golden yellow at its base, with patches of red-orange towards the edge.",
    ),
    entry(
        GreenMosaic,
        "Mosaique vert",
        "На светлом жёлто-зелёном хвосте виден пятнистый рисунок. Корпус серебристый.",
        "A mottled pattern covers the pale yellow-green tail. The body is silvery.",
    ),
    entry(
        RedMosaic,
        "Mosaique rouge",
        "На фото у самца светлый бок и красно-оранжевый хвост с тёмными пятнами и полосами. Карточка ведёт к красной мозаике.",
        "The male has a pale flank and an orange-red tail with dark blotches and bands. This card opens Red Mosaic.",
    ),
    entry(
        GoldenCobra,
        "Cobra jaune doré",
        "Тёмный рисунок проступает на золотисто-жёлтом хвосте. Для скрещивания доступна золотая кобра.",
        "Dark markings cover the golden-yellow tail. This card uses Golden Cobra for breeding.",
    ),
    entry(
        GoldenDoubleSword,
        "Double épée doré",
        "Два заострённых луча обрамляют прозрачную середину хвоста. Корпус тёплого золотистого оттенка, спинной плавник светлый.",
        "Two pointed rays frame a translucent central tail membrane. The body is warm gold and the dorsal fin pale.",
    ),
    entry(
        GreenCobra,
        "Cobra vert",
        "На ярком жёлто-зелёном хвосте заметен сетчатый рисунок. Карточка ведёт к зелёной кобре.",
        "A net-like pattern is visible on the bright yellow-green tail. This card opens Green Cobra.",
    ),
    entry(
        RedCobra,
        "Cobra rouge",
        "Светлый бок и оранжево-красный хвост с тёмным сетчатым рисунком. Для селекции используется красная кобра.",
        "A pale flank and an orange-red tail with dark reticulation. Red Cobra supplies the breeding pair.",
    ),
    entry(
        BlackCobra,
        "Cobra noir",
        "На фоне светлого серебристого корпуса выделяется сине-чёрный веер. Тёмный рисунок едва заметен.",
        "A blue-black fan stands out against the light silver body. Its dark markings are subtle.",
    ),
    entry(
        LeopardCobra,
        "Cobra léopard",
        "Серебристо-бежевый бок и кремовый хвост с неровными тёмными поперечными полосами.",
        "A silver-beige flank and a cream tail broken up by irregular dark crossbands.",
    ),
];
