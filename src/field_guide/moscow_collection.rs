use super::{Strain, video_strains};
use crate::{
    aquarium::{Backdrop, full_water},
    fish_art::{Artemia, BroodAge, BroodRoute, brood_routes, brood_swim_at_age},
};
use bevy_egui::egui::{self, vec2};
use guppy_garden::{
    Sex,
    lineage::{Appearance, Genome},
    localization::pick,
};
use rand::{SeedableRng, rngs::SmallRng};

const SOURCE: &str = "hsfeVR3uhVk";
const TANK_SIZE: usize = 24;

struct Entry {
    strain: Strain,
    seconds: u16,
    names: [&'static str; 2],
    description: [&'static str; 2],
}

impl Entry {
    fn name(&self) -> &'static str {
        pick(self.names[0], self.names[1])
    }
}

const fn line(
    strain: Strain,
    seconds: u16,
    ru: &'static str,
    en: &'static str,
    description: [&'static str; 2],
) -> Entry {
    Entry {
        strain,
        seconds,
        names: [ru, en],
        description,
    }
}

// Names follow the breeder's title cards. Multiple names may point to the same
// stock elsewhere in the atlas. Each timestamp goes to the fish after the title.
const LINES: &[Entry] = {
    use Strain::*;
    &[
        line(
            MoscowFiligree,
            53,
            "Красная черноголовка",
            "Red Metal Lace",
            [
                "Передняя часть корпуса самца тёмная, на красно-оранжевом хвосте мелкое кружево. В коллекции это московская филигрань.",
                "The male has a dark forebody and fine lace on an orange-red tail. The collection calls this strain Moscow Filigree.",
            ],
        ),
        line(
            MoscowAlbino,
            101,
            "Московский альбинос",
            "Moscow Albino",
            [
                "Тёплый розовато-кремовый корпус. Сквозь розово-сиреневый веер просвечивают лучи.",
                "A warm pinkish cream body with visible rays in a translucent rose-lilac fan.",
            ],
        ),
        line(
            BerlinHalfBlackRed,
            128,
            "Получёрные красные (берлинцы)",
            "HB Red (Berlin)",
            [
                "У самца красные передняя часть корпуса и хвост, между ними тёмная зона. У самки корпус светлее, красный хвост короче. Эту линию видно и на общем плане.",
                "Red on the male’s forebody and tail frames a dark patch. The female has a lighter body and a shorter red tail. This is the strain in the wide shot.",
            ],
        ),
        line(
            FullRedAlbino,
            173,
            "Красный альбинос",
            "Full Red Albino",
            [
                "У самца красный окрас переходит с корпуса на широкий хвост. У самки хорошо видно светлое брюшко.",
                "The male’s red colour continues onto a broad tail. The female shows a pale belly.",
            ],
        ),
        line(
            Malachite,
            215,
            "Малахит",
            "Malachite",
            [
                "У самца тёмно-зелёный бок, бирюзовый отсвет на хвосте и неровная тёмная кайма.",
                "The male shows a deep green flank and a turquoise sheen on the tail, edged with a dark irregular border.",
            ],
        ),
        line(
            SkyRedAlbino,
            279,
            "Скай Ред Альбино",
            "Sky Red Albino",
            [
                "У красного веера виден холодный отсвет у кромки. Рядом с красным самцом видна светлая рыба с голубовато-лиловым хвостом.",
                "The red fan catches cool light at its edge. A pale fish with a blue-lilac tail swims alongside the red male.",
            ],
        ),
        line(
            SkyBlueAlbino,
            326,
            "Скай Блю Альбино",
            "Sky Blue Albino",
            [
                "На тёплом светлом корпусе особенно заметен голубой веер со светящимися лучами.",
                "A warm pale body sets off the blue fan and its luminous rays.",
            ],
        ),
        line(
            MoscowBlack,
            374,
            "Чёрная московская",
            "Black Moscow",
            [
                "На светлом фоне хорошо читаются сплошной тёмный корпус и широкий хвост нескольких самцов.",
                "Several males show a continuous dark silhouette and broad tails against a light background.",
            ],
        ),
        line(
            PlatinumAlbino,
            418,
            "Платина альбино",
            "Platinum Albino",
            [
                "Золотистая спина, светлая голова и молочный хвост. В проходящем свете плавники отливают зеленоватым.",
                "A golden back, pale head and milky tail. Transmitted light gives the fins a greenish sheen.",
            ],
        ),
        line(
            GalaxyTigerShow,
            474,
            "Тигры Галактика",
            "Galaxy Tiger Show",
            [
                "На раскрытом оранжево-жёлтом хвосте видны изогнутые тёмные полосы. К основанию хвоста они сходятся.",
                "Curved dark bands cross the yellow-orange fan and converge toward its base.",
            ],
        ),
        line(
            RedLace,
            503,
            "Красное кружево",
            "Red Lace",
            [
                "Светлая голова и золотистый бок самца переходят в оранжевый хвост с мелким рисунком.",
                "The male has a pale head and a golden flank leading into a finely patterned orange tail.",
            ],
        ),
        line(
            RedMoscow,
            550,
            "Московская алая",
            "Red Moscow",
            [
                "Насыщенный алый отлив у самца покрывает спину и продолжается на хвосте. У самки брюшко светлее.",
                "Scarlet covers the male’s back and continues onto the tail. The female has a paler belly.",
            ],
        ),
        line(
            RedKoiAlbino,
            598,
            "Красные кои альбино",
            "Red Koi Albino",
            [
                "Красная отметина на голове и яркий хвост разделены светлой полосой корпуса.",
                "A pale section of body separates the red cap from the bright tail.",
            ],
        ),
        line(
            DumboRedMosaic,
            644,
            "Красная мозаика «Большие уши»",
            "Red Mosaic Big Ear",
            [
                "Тёмные грудные плавники выделяются на светлом боку. У самца на красно-оранжевом хвосте видна мозаика. В коллекции это Дамбо.",
                "Dark pectoral fins stand out against a pale flank. The male has mosaic markings on his red-orange tail. This is the Dumbo strain in the collection.",
            ],
        ),
        line(
            MoscowBlue,
            678,
            "Московские сине-зелёные",
            "Moscow Blue-Green",
            [
                "Тёмный корпус отливает синим при развороте. Для селекции используется московская синяя из раздела названий пород.",
                "The dark body flashes blue as the fish turns. Breeding uses the Moscow Blue stock from the strain-name comparison.",
            ],
        ),
        line(
            HalfBlackWhite,
            710,
            "Канада",
            "HB White",
            [
                "Светлая передняя часть корпуса, тёмный хвостовой стебель и молочно-белый веер. В коллекции это получёрная белая.",
                "A pale forebody, dark peduncle and milk-white fan. The collection calls this Half Black White.",
            ],
        ),
        line(
            RedKoiBlond,
            747,
            "Красные кои",
            "Red Koi Blonde",
            [
                "Золотисто-светлая середина корпуса, оранжево-красные голова и хвост. Светлый фон blond задан по английскому титру.",
                "An orange-red head and tail frame a pale golden body. The game uses the blond background named in the English title.",
            ],
        ),
    ]
};

pub(super) fn title() -> &'static str {
    pick("Московские гуппи · 2023", "Moscow Guppies · 2023")
}

pub(super) struct Page {
    selected: usize,
    routes: Vec<BroodRoute>,
    artemia: Artemia,
}

impl Default for Page {
    fn default() -> Self {
        Self {
            selected: LINES
                .iter()
                .position(|e| e.strain == Strain::BerlinHalfBlackRed)
                .unwrap(),
            routes: Vec::new(),
            artemia: Artemia::default(),
        }
    }
}

impl Page {
    pub(super) fn show(&mut self, ui: &mut egui::Ui) -> Option<Strain> {
        ui.horizontal_wrapped(|ui| {
            ui.strong(pick("Аквариум берлинцев", "Berlin guppy tank"));
            crate::media::clip(ui, SOURCE, 140, pick("Общий план в ролике · 2:20", "Wide shot in the video · 2:20"), title());
        });
        let width = ui.available_width();
        let (rect, response) = ui.allocate_exact_size(
            vec2(width, (width * 0.42).clamp(210., 360.)),
            egui::Sense::click(),
        );
        if ui.is_rect_visible(rect) {
            let time = ui.input(|i| i.time) as f32;
            if self.routes.is_empty() {
                let mut rng = SmallRng::seed_from_u64(2023);
                self.routes = brood_routes(TANK_SIZE, time, &mut rng);
                for (i, route) in self.routes.iter_mut().enumerate() {
                    // Most stay high. A few cruise low or range through the middle.
                    match i % 6 {
                        0..=2 => route.prefer_height(0.15),
                        3 => route.prefer_height(0.84),
                        _ => {}
                    }
                }
            }
            let painter = ui.painter_at(rect);
            let levels = full_water(&painter, rect, time, Backdrop::FIRST);
            if let Some(point) = crate::tank_click(&response) {
                self.artemia.scatter(rect, point);
            }
            static LOOKS: std::sync::LazyLock<[(Sex, Appearance); 2]> =
                std::sync::LazyLock::new(|| {
                    [Sex::Sire, Sex::Dam].map(|sex| {
                        (
                            sex,
                            Genome::founder(Strain::BerlinHalfBlackRed, sex).appearance(sex),
                        )
                    })
                });
            brood_swim_at_age(
                &painter,
                rect,
                levels,
                (0..TANK_SIZE).map(|i| LOOKS[usize::from(i % 3 == 1)]),
                &mut self.routes,
                &mut self.artemia,
                time,
                Backdrop::FIRST,
                BroodAge::ADULT,
            );
        }
        ui.separator();
        ui.label(pick("Линия из ролика", "Strain from the video"));
        crate::navigation::picker(ui, "moscow-lines", &mut self.selected, LINES.len(), |i| LINES[i].name());
        let e = &LINES[self.selected];
        video_strains::entry(
            ui,
            (e.strain, e.seconds, e.description[0], e.description[1]),
            SOURCE,
        )
    }
}
