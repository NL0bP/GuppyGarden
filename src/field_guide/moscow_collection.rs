use super::{Strain, video_strains};
use crate::{
    aquarium::{Backdrop, full_water, prepare_background},
    fish_art::{Artemia, BroodAge, BroodRoute, brood_routes, brood_swim_at_age},
    storage::ScreensaverSettings,
};
use bevy_egui::egui::{self, Ui, vec2};
use guppy_garden::{
    Sex,
    lineage::{Appearance, Genome},
    localization::{pick, text as tr},
};
use rand::{SeedableRng, rngs::SmallRng};

const SOURCE: &str = "hsfeVR3uhVk";
const TANK_SIZE: usize = 24;
const BACKDROP_PRELOAD_SECONDS: f32 = 3.0;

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
    fullscreen_request: Option<bool>,
    previous_backdrop: Option<Backdrop>,
    fullscreen: Option<MoscowAquarium>,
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
            fullscreen_request: None,
            previous_backdrop: None,
            fullscreen: None,
        }
    }
}

impl Page {
    pub(super) fn show(&mut self, ui: &mut egui::Ui, controls: &mut egui::Ui) -> Option<super::BreederChoice> {
        let time = ui.input(|i| i.time) as f32;
        ui.horizontal_wrapped(|ui| {
            ui.strong(pick("Аквариум берлинцев", "Berlin guppy tank"));
            if ui.button(pick("Во весь экран", "Fullscreen aquarium")).clicked() {
                self.fullscreen_request = Some(false);
            }
            if ui.button(tr("Заставка")).clicked() {
                self.fullscreen_request = Some(true);
            }
            crate::media::clip(ui, SOURCE, 140, pick("Общий план в ролике · 2:20", "Wide shot in the video · 2:20"), title());
        });
        // The scroll area's available height follows its viewport, even after scrolling.
        // Keep the strain reference below the aquarium.
        let size = vec2(ui.available_width(), ui.available_height().max(140.));
        let (rect, response) = ui.allocate_exact_size(
            size,
            egui::Sense::click(),
        );
        if ui.is_rect_visible(rect) {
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
            let (levels, scenery) = full_water(&painter, rect, time, Backdrop::FIRST);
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
                scenery,
                BroodAge::ADULT,
            );
        }
        ui.separator();
        controls.label(pick("Линия из ролика", "Strain from the video"));
        super::panels::picker(controls, "moscow-lines", &mut self.selected, LINES.len(), |i| LINES[i].name());
        let e = &LINES[self.selected];
        video_strains::entry(
            ui,
            (e.strain, e.seconds, e.description[0], e.description[1]),
            SOURCE,
        )
    }

    pub(super) fn take_fullscreen_request(&mut self) -> Option<(usize, bool)> {
        self.fullscreen_request
            .take()
            .map(|screensaver| (self.selected, screensaver))
    }

    pub(super) fn fullscreen_open(&self) -> bool {
        self.fullscreen.is_some()
    }

    pub(super) fn opened_fullscreen_index(&self) -> Option<usize> {
        self.fullscreen.as_ref().map(|view| view.opened_index)
    }

    pub(super) fn open_fullscreen(
        &mut self,
        index: usize,
        settings: ScreensaverSettings,
        start_screensaver: bool,
        time: f32,
    ) {
        let mut rng = rand::rng();
        let backdrop = Backdrop::choose(self.previous_backdrop, &mut rng);
        let mut view = MoscowAquarium::new(index, backdrop, time);
        if start_screensaver {
            view.start(settings, time);
        }
        self.fullscreen = Some(view);
    }

    pub(super) fn close_fullscreen(&mut self) {
        if let Some(view) = &self.fullscreen {
            self.previous_backdrop = Some(view.backdrop);
        }
        self.fullscreen = None;
    }

    pub(super) fn compressor_playing(&self) -> bool {
        self.fullscreen
            .as_ref()
            .and_then(|view| view.playback.as_ref())
            .is_some_and(|playback| playback.settings.compressor_sound)
    }

    pub(super) fn show_fullscreen(
        &mut self,
        ui: &mut Ui,
        settings: &mut ScreensaverSettings,
        time: f32,
        history: &mut crate::navigation::History,
    ) -> (bool, bool) {
        let Some(view) = &mut self.fullscreen else {
            return (false, false);
        };
        let result = view.show(ui, settings, time, history);
        self.previous_backdrop = Some(view.backdrop);
        if result.0 {
            self.fullscreen = None;
        }
        result
    }
}

struct Playback {
    settings: ScreensaverSettings,
    next_background: f32,
    next_line: f32,
}

impl Playback {
    fn new(settings: ScreensaverSettings, time: f32) -> Self {
        Self {
            settings,
            next_background: time + settings.background_seconds as f32,
            next_line: time + settings.brood_seconds as f32,
        }
    }
}

struct MoscowAquarium {
    opened_index: usize,
    index: usize,
    backdrop: Backdrop,
    pending_backdrop: Option<(Backdrop, f32)>,
    fish: Vec<(Sex, Appearance)>,
    routes: Vec<BroodRoute>,
    artemia: Artemia,
    settings_open: bool,
    playback: Option<Playback>,
    panel: crate::aquarium::ToolbarSlide,
}

impl MoscowAquarium {
    fn new(index: usize, backdrop: Backdrop, time: f32) -> Self {
        let index = index.min(LINES.len() - 1);
        let mut view = Self {
            opened_index: index,
            index,
            backdrop,
            pending_backdrop: None,
            fish: Vec::new(),
            routes: Vec::new(),
            artemia: Artemia::default(),
            settings_open: false,
            playback: None,
            panel: crate::aquarium::ToolbarSlide::new(time),
        };
        view.show_line(index, time);
        view
    }

    fn show_line(&mut self, index: usize, time: f32) {
        self.index = index.min(LINES.len() - 1);
        self.fish = (0..TANK_SIZE)
            .map(|i| {
                let sex = if i % 3 == 1 { Sex::Dam } else { Sex::Sire };
                (
                    sex,
                    Genome::founder(LINES[self.index].strain, sex).appearance(sex),
                )
            })
            .collect();
        let mut rng = rand::rng();
        self.routes = brood_routes(TANK_SIZE, time, &mut rng);
        for (i, route) in self.routes.iter_mut().enumerate() {
            match i % 6 {
                0..=2 => route.prefer_height(0.15),
                3 => route.prefer_height(0.84),
                _ => {}
            }
        }
        self.artemia = Artemia::default();
    }

    fn start(&mut self, settings: ScreensaverSettings, time: f32) {
        self.settings_open = false;
        self.playback = Some(Playback::new(settings.normalized(), time));
    }

    fn advance(&mut self, time: f32) {
        if let Some(playback) = &self.playback
            && self.pending_backdrop.is_none()
            && time + BACKDROP_PRELOAD_SECONDS >= playback.next_background
        {
            self.pending_backdrop = Some((self.backdrop.next(), playback.next_background));
        }
        let change_line = self
            .playback
            .as_ref()
            .is_some_and(|playback| time >= playback.next_line);
        if change_line && let Some(playback) = &mut self.playback {
            playback.next_line = time + playback.settings.brood_seconds as f32;
        }
        if change_line {
            self.show_line((self.index + 1) % LINES.len(), time);
        }
    }

    fn show(
        &mut self,
        ui: &mut Ui,
        settings: &mut ScreensaverSettings,
        time: f32,
        history: &mut crate::navigation::History,
    ) -> (bool, bool) {
        if ui.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            return (true, false);
        }
        self.advance(time);
        let (available, response) =
            ui.allocate_exact_size(ui.available_size(), egui::Sense::click());
        if !available.is_positive() {
            return (false, false);
        }
        let painter = ui.painter_at(available);
        if let Some((backdrop, switch_at)) = self.pending_backdrop {
            let ready = prepare_background(&painter, available, backdrop);
            if ready && time >= switch_at {
                self.backdrop = backdrop;
                self.pending_backdrop = None;
                if let Some(playback) = &mut self.playback {
                    playback.next_background = time + playback.settings.background_seconds as f32;
                }
            }
        }
        let (levels, scenery) = full_water(&painter, available, time, self.backdrop);
        brood_swim_at_age(
            &painter,
            available,
            levels,
            self.fish.iter().copied(),
            &mut self.routes,
            &mut self.artemia,
            time,
            scenery,
            BroodAge::ADULT,
        );
        let pointer = ui.input(|input| {
            input.pointer.hover_pos().or_else(|| {
                if input.pointer.any_pressed() {
                    input.pointer.interact_pos()
                } else {
                    None
                }
            })
        });
        let click = crate::tank_click(&response);
        let editing = self.settings_open || egui::Popup::is_any_open(ui.ctx());
        let Some(offset) = self.panel.offset(available, pointer, editing, time) else {
            if let Some(point) = click {
                self.artemia.scatter(available, point);
            }
            return (false, false);
        };
        let ((close, save), panel_rect) = ui
            .scope_builder(
                egui::UiBuilder::new().max_rect(available.shrink(10.).translate(vec2(0., offset))),
                |ui| {
                    let panel = egui::Frame::new()
                        .fill(crate::BG.gamma_multiply(0.88))
                        .corner_radius(6)
                        .inner_margin(egui::Margin::symmetric(8, 6))
                        .show(ui, |ui| self.toolbar(ui, settings, time, history));
                    (panel.inner, panel.response.rect)
                },
            )
            .inner;
        self.panel.height = panel_rect.height();
        if let Some(point) = click
            && !panel_rect.contains(point)
        {
            self.artemia.scatter(available, point);
        }
        (close, save)
    }

    fn toolbar(
        &mut self,
        ui: &mut Ui,
        settings: &mut ScreensaverSettings,
        time: f32,
        history: &mut crate::navigation::History,
    ) -> (bool, bool) {
        let close = history.header(ui, |ui| {
            let close = ui.button(tr("Вернуться в атлас")).clicked();
            ui.strong(title());
            ui.strong(LINES[self.index].name());
            if self.playback.is_some() {
                crate::small(ui, &guppy_garden::localized_format!(
                    "Линия {} из {} · фон {} из {}",
                    "Line {} of {} · background {} of {}",
                    self.index + 1,
                    LINES.len(),
                    self.backdrop.number(),
                    Backdrop::COUNT
                ));
                if ui.button(tr("Остановить заставку")).clicked() {
                    self.playback = None;
                    self.pending_backdrop = None;
                    self.settings_open = false;
                }
            }
            if ui.button(tr("Заставка")).clicked() {
                self.settings_open = !self.settings_open;
            }
            close
        });
        let mut selected_backdrop = self
            .pending_backdrop
            .map_or(self.backdrop, |(backdrop, _)| backdrop);
        if selected_backdrop.picker(ui) {
            self.pending_backdrop = Some((selected_backdrop, time));
            if let Some(playback) = &mut self.playback {
                playback.next_background = time + playback.settings.background_seconds as f32;
            }
        }
        let mut index = self.index;
        crate::navigation::picker(ui, "moscow-fullscreen-line", &mut index, LINES.len(), |i| LINES[i].name());
        if index != self.index {
            self.show_line(index, time);
            if let Some(playback) = &mut self.playback {
                playback.next_line = time + playback.settings.brood_seconds as f32;
            }
        }
        let mut save = false;
        if self.settings_open {
            ui.horizontal_wrapped(|ui| {
                ui.label(tr("Менять фон каждые"));
                ui.add(egui::DragValue::new(&mut settings.background_seconds)
                    .range(ScreensaverSettings::SECONDS).suffix(pick(" с", " s")));
                ui.label(tr("Менять линию каждые"));
                ui.add(egui::DragValue::new(&mut settings.brood_seconds)
                    .range(ScreensaverSettings::SECONDS).suffix(pick(" с", " s")));
                #[cfg(target_arch = "wasm32")]
                ui.checkbox(&mut settings.compressor_sound, tr("Звук компрессора"));
                let action = if self.playback.is_some() {
                    tr("Применить настройки")
                } else {
                    tr("Запустить заставку")
                };
                if ui.button(action).clicked() {
                    *settings = settings.normalized();
                    self.start(*settings, time);
                    save = true;
                }
            });
        }
        (close, save)
    }
}
