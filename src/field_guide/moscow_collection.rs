use super::{Strain, video_strains};
use crate::{
    aquarium::{Backdrop, full_water, prepare_background},
    fish_art::{Artemia, BroodAge, BroodRoute, BroodSkin, brood_routes, brood_swim_at_age},
    storage::ScreensaverSettings,
};
use bevy_egui::egui::{self, Ui, vec2};
use guppy_garden::{
    Sex,
    breeding_room::BreedingRoom,
    lineage::{Appearance, Genome},
    localization::{pick, text as tr},
};
use rand::{Rng, SeedableRng, rngs::SmallRng, seq::SliceRandom};
use std::sync::LazyLock;

const SOURCE: &str = "hsfeVR3uhVk";
const TANK_SIZE: usize = 24;
const CATALOGUE: usize = LINES.len();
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

fn tank_fish(index: usize) -> impl ExactSizeIterator<Item = (Sex, Appearance)> {
    static LOOKS: LazyLock<[[(Sex, Appearance); 2]; LINES.len()]> = LazyLock::new(|| {
        std::array::from_fn(|index| {
            let strain = LINES[index].strain;
            [Sex::Sire, Sex::Dam].map(|sex| (sex, Genome::founder(strain, sex).appearance(sex)))
        })
    });
    let looks = &LOOKS[index];
    (0..TANK_SIZE).map(move |i| looks[usize::from(i % 3 == 1)])
}

fn catalogue_fish(book: &BreedingRoom, rng: &mut impl Rng) -> Vec<(Sex, Appearance)> {
    let mut strains = Strain::ALL.to_vec();
    strains.shuffle(rng);
    let mut fish = Vec::with_capacity(strains.len() + book.families.len());
    fish.extend(strains.into_iter().enumerate().map(|(i, strain)| {
        let sex = if i % 3 == 1 { Sex::Dam } else { Sex::Sire };
        (sex, Genome::founder(strain, sex).appearance(sex))
    }));

    let mut latest = vec![None; book.families.len()];
    for litter in &book.broods {
        latest[litter.family] = Some(litter.first);
    }
    fish.extend(latest.into_iter().flatten().filter_map(|id| {
        book.fish(id).map(|fish| (fish.sex, fish.look()))
    }));
    fish
}

pub(super) fn title() -> &'static str {
    pick("Московские гуппи · 2023", "Moscow Guppies · 2023")
}

pub(super) struct Page {
    selected: usize,
    routes: Vec<BroodRoute>,
    artemia: Artemia,
    fullscreen_requested: bool,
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
            fullscreen_requested: false,
            previous_backdrop: None,
            fullscreen: None,
        }
    }
}

impl Page {
    pub(super) fn show(&mut self, ui: &mut egui::Ui, controls: &mut egui::Ui) -> Option<super::BreederChoice> {
        controls.label(pick("Линия из ролика", "Strain from the video"));
        super::panels::picker(controls, "moscow-lines", &mut self.selected, LINES.len(), |i| LINES[i].name());
        let time = ui.input(|i| i.time) as f32;
        ui.horizontal_wrapped(|ui| {
            ui.strong(pick("Аквариум линии", "Strain aquarium"));
            if ui.button(pick("Во весь экран", "Fullscreen aquarium")).clicked() {
                self.fullscreen_requested = true;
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
            brood_swim_at_age(
                &painter,
                rect,
                levels,
                tank_fish(self.selected),
                &mut self.routes,
                &mut self.artemia,
                time,
                scenery,
                BroodAge::ADULT,
                BroodSkin::Auto,
            );
        }
        ui.separator();
        let e = &LINES[self.selected];
        video_strains::entry(
            ui,
            (e.strain, e.seconds, e.description[0], e.description[1]),
            SOURCE,
        )
    }

    pub(super) fn take_fullscreen_request(&mut self) -> Option<usize> {
        std::mem::take(&mut self.fullscreen_requested).then_some(CATALOGUE)
    }

    pub(super) fn fullscreen_open(&self) -> bool {
        self.fullscreen.is_some()
    }

    pub(super) fn opened_fullscreen_index(&self) -> Option<usize> {
        self.fullscreen.as_ref().map(|view| view.opened_index)
    }

    pub(super) fn open_fullscreen(&mut self, index: usize, book: &BreedingRoom, time: f32) {
        let mut rng = rand::rng();
        let backdrop = Backdrop::choose(self.previous_backdrop, &mut rng);
        self.fullscreen = Some(MoscowAquarium::new(index, book, backdrop, time));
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
    next_group: f32,
}

impl Playback {
    fn new(settings: ScreensaverSettings, time: f32) -> Self {
        Self {
            settings,
            next_background: time + settings.background_seconds as f32,
            next_group: time + settings.brood_seconds as f32,
        }
    }
}

struct MoscowAquarium {
    opened_index: usize,
    index: usize,
    group: usize,
    catalogue: Vec<(Sex, Appearance)>,
    fish: Vec<(Sex, Appearance)>,
    backdrop: Backdrop,
    pending_backdrop: Option<(Backdrop, f32)>,
    routes: Vec<BroodRoute>,
    artemia: Artemia,
    settings_open: bool,
    playback: Option<Playback>,
    panel: crate::aquarium::ToolbarSlide,
}

impl MoscowAquarium {
    fn new(index: usize, book: &BreedingRoom, backdrop: Backdrop, time: f32) -> Self {
        let index = index.min(CATALOGUE);
        let mut view = Self {
            opened_index: index,
            index,
            group: 0,
            catalogue: catalogue_fish(book, &mut rand::rng()),
            fish: Vec::with_capacity(TANK_SIZE),
            backdrop,
            pending_backdrop: None,
            routes: Vec::new(),
            artemia: Artemia::default(),
            settings_open: false,
            playback: None,
            panel: crate::aquarium::ToolbarSlide::new(time),
        };
        view.show_fish(index, 0, time);
        view
    }

    fn group_count(&self) -> usize {
        self.catalogue.len().div_ceil(TANK_SIZE)
    }

    fn show_fish(&mut self, index: usize, group: usize, time: f32) {
        self.index = index;
        self.group = group;
        self.fish.clear();
        if index == CATALOGUE {
            let start = group * TANK_SIZE;
            let end = (start + TANK_SIZE).min(self.catalogue.len());
            self.fish.extend_from_slice(&self.catalogue[start..end]);
        } else {
            self.fish.extend(tank_fish(index));
        }
        let mut rng = rand::rng();
        self.routes = brood_routes(self.fish.len(), time, &mut rng);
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
        if self.playback.is_none() && self.index != CATALOGUE {
            self.show_fish(CATALOGUE, self.group, time);
        }
        self.settings_open = false;
        self.playback = Some(Playback::new(settings.normalized(), time));
    }

    fn advance(&mut self, time: f32) {
        let Some(playback) = &mut self.playback else {
            return;
        };
        if self.pending_backdrop.is_none()
            && time + BACKDROP_PRELOAD_SECONDS >= playback.next_background
        {
            self.pending_backdrop = Some((self.backdrop.next(), playback.next_background));
        }
        if time >= playback.next_group {
            playback.next_group = time + playback.settings.brood_seconds as f32;
            self.show_fish(CATALOGUE, (self.group + 1) % self.group_count(), time);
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
        // Keep all the different fish textures in the cache even on high-DPI screens.
        let skin = if self.index == CATALOGUE {
            BroodSkin::Compact
        } else {
            BroodSkin::Auto
        };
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
            skin,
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
            ui.strong(pick("Аквариум Атласа", "Atlas aquarium"));
            if self.playback.is_some() {
                crate::small(ui, &guppy_garden::localized_format!(
                    "Фон {} из {}",
                    "Background {} of {}",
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
        let mut group = self.group;
        let catalogue_label = pick("Весь каталог", "Entire catalogue");
        let label = LINES.get(index).map_or(catalogue_label, Entry::name);
        egui::ComboBox::from_id_salt("moscow-fullscreen-line")
            .width(ui.available_width().clamp(80., 318.))
            .height(360.)
            .truncate()
            .selected_text(label)
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut index, CATALOGUE, catalogue_label);
                for (i, line) in LINES.iter().enumerate() {
                    ui.selectable_value(&mut index, i, line.name());
                }
            });
        if index == CATALOGUE {
            crate::navigation::picker(ui, "moscow-fullscreen-group", &mut group, self.group_count(), |i| {
                guppy_garden::localized_format!("Группа {}", "Group {}", i + 1)
            });
        }
        if index != self.index || group != self.group {
            self.show_fish(index, group, time);
            if let Some(playback) = &mut self.playback {
                playback.next_group = time + playback.settings.brood_seconds as f32;
            }
        }
        let mut save = false;
        if self.settings_open {
            ui.horizontal_wrapped(|ui| {
                ui.label(tr("Менять фон каждые"));
                ui.add(egui::DragValue::new(&mut settings.background_seconds)
                    .range(ScreensaverSettings::SECONDS).suffix(pick(" с", " s")));
                ui.label(pick("Менять группу каждые", "Change group every"));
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn screensaver_visits_the_whole_catalogue_before_wrapping() {
        let book = BreedingRoom::default();
        let mut view = MoscowAquarium::new(CATALOGUE, &book, Backdrop::FIRST, 0.);
        let settings = ScreensaverSettings::default();
        let interval = settings.brood_seconds as f32;
        view.start(settings, 0.);

        let mut displayed = Vec::new();
        for group in 0..Strain::ALL.len().div_ceil(TANK_SIZE) {
            view.advance(group as f32 * interval);
            assert_eq!(view.group, group);
            assert_eq!(view.fish.len(), view.routes.len());
            assert!(view.fish.len() <= TANK_SIZE);
            displayed.extend_from_slice(&view.fish);
        }
        assert_eq!(displayed.len(), Strain::ALL.len());
        assert_eq!(displayed, view.catalogue);

        view.advance(view.group_count() as f32 * interval);
        assert_eq!(view.group, 0);
        assert_eq!(view.fish, view.catalogue[..TANK_SIZE]);
    }

    #[test]
    fn screensaver_starts_and_resumes_the_catalogue_from_a_video_strain() {
        let book = BreedingRoom::default();
        let mut view = MoscowAquarium::new(0, &book, Backdrop::FIRST, 0.);
        let settings = ScreensaverSettings::default();
        view.start(settings, 0.);
        assert_eq!(view.index, CATALOGUE);
        assert_eq!(view.fish, view.catalogue[..TANK_SIZE]);

        view.show_fish(0, 0, 1.);
        view.advance(settings.brood_seconds as f32);
        assert_eq!(view.index, CATALOGUE);
        assert_eq!(view.group, 1);
    }

    #[test]
    fn a_full_catalogue_group_keeps_its_skins_cached_at_high_pixel_density() {
        let book = BreedingRoom::default();
        let mut view = MoscowAquarium::new(CATALOGUE, &book, Backdrop::FIRST, 0.);
        let sex = Sex::Sire;
        let look = Genome::founder(Strain::BerlinHalfBlackRed, sex).appearance(sex);
        for (i, fish) in view.catalogue.iter_mut().take(TANK_SIZE).enumerate() {
            *fish = (sex, Appearance { body: [80 + i as u8, 70, 90], ..look });
        }
        view.show_fish(CATALOGUE, 0, 0.);

        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(8.);
        let mut settings = ScreensaverSettings::default();
        let mut history = crate::navigation::History::default();
        let mut frame = || {
            ctx.run(egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(1600., 1000.))),
                ..Default::default()
            }, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    view.show(ui, &mut settings, 0., &mut history);
                });
            })
        };

        let initial = frame();
        assert_eq!(initial.pixels_per_point, 8.);
        let next = frame();
        let manager = ctx.tex_manager();
        let textures = manager.read();
        assert!(next.textures_delta.set.iter().all(|(id, _)| {
            textures.meta(*id).is_none_or(|meta| meta.name != "guppy lineage")
        }), "drawing the same group should reuse its fish textures");
    }

    #[test]
    fn opening_the_catalogue_adds_one_fish_from_the_latest_litter_of_each_bred_family() {
        let mut book = BreedingRoom::default();
        let mut rng = SmallRng::seed_from_u64(2023);
        book.cross_with_count(1, &mut rng).unwrap();
        let newest = book.cross_with_count(2, &mut rng).unwrap();
        let original = book.fish(book.broods[newest].first).unwrap();
        book.branch("Новая семья").unwrap();
        let before = MoscowAquarium::new(CATALOGUE, &book, Backdrop::FIRST, 0.);
        assert_eq!(&before.catalogue[Strain::ALL.len()..], &[(original.sex, original.look())]);

        let latest = book.cross_with_count(1, &mut rng).unwrap();
        let descendant = book.fish(book.broods[latest].first).unwrap();
        let reopened = MoscowAquarium::new(CATALOGUE, &book, Backdrop::FIRST, 0.);
        assert_eq!(
            &reopened.catalogue[Strain::ALL.len()..],
            &[(original.sex, original.look()), (descendant.sex, descendant.look())]
        );
    }
}
