use super::{Strain, video_strains};
use crate::{
    aquarium::{Backdrop, BackdropTransition, full_water, prepare_background},
    fish_art::{Artemia, BroodAge, BroodRoute, BroodSkin, brood_routes, brood_swim_at_age},
    storage::{AtlasSex, ScreensaverSettings},
};
use bevy_egui::egui::{self, Ui, vec2};
use guppy_garden::{
    Sex,
    breeding_room::BreedingRoom,
    lineage::{Appearance, Genome},
    localization::{pick, text as tr},
};
use rand::{SeedableRng, rngs::SmallRng};
use std::sync::LazyLock;

mod catalogue;
use catalogue::{Catalogue, fill_strain};

const SOURCE: &str = "hsfeVR3uhVk";
const TANK_SIZE: usize = ScreensaverSettings::DEFAULT_ATLAS_FISH_COUNT as usize;
pub(super) const CATALOGUE: usize = LINES.len();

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
pub(super) fn model_photo(strain: Strain) -> Option<image::RgbImage> {
    let line = LINES.iter().find(|line| line.strain == strain)?;
    super::video_reference::Reference::shot(SOURCE, line.seconds).editor_photo()
}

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
    // Keep only factory appearances in the process-wide cache.
    let looks = LOOKS[index].map(|(sex, default)| {
        (sex, crate::atlas_models::custom(LINES[index].strain, sex).unwrap_or(default))
    });
    (0..TANK_SIZE).map(move |i| looks[usize::from(i % 3 == 1)])
}

pub(super) fn title() -> &'static str {
    pick("Московские гуппи · 2023", "Moscow Guppies · 2023")
}

pub(super) struct Page {
    selected: usize,
    routes: Vec<BroodRoute>,
    artemia: Artemia,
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
            previous_backdrop: None,
            fullscreen: None,
        }
    }
}

impl Page {
    pub(super) fn editor_source(&self) -> (Strain, super::video_reference::Reference<'static>) {
        let line = &LINES[self.selected];
        (line.strain, super::video_reference::Reference::shot(SOURCE, line.seconds))
    }

    pub(super) fn show(&mut self, ui: &mut egui::Ui, controls: &mut egui::Ui) -> Option<super::BreederChoice> {
        controls.label(pick("Линия из ролика", "Strain from the video"));
        super::panels::picker(controls, "moscow-lines", &mut self.selected, LINES.len(), |i| LINES[i].name());
        let time = ui.input(|i| i.time) as f32;
        crate::appearance::control_row(ui, |ui| {
            ui.strong(pick("Аквариум линии", "Strain aquarium"));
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

    pub(super) fn fullscreen_open(&self) -> bool {
        self.fullscreen.is_some()
    }

    pub(super) fn opened_fullscreen_index(&self) -> Option<usize> {
        self.fullscreen.as_ref().map(|view| view.opened_index)
    }

    pub(super) fn open_fullscreen(&mut self, index: usize, book: &BreedingRoom, time: f32) {
        self.fullscreen = Some(self.fullscreen_view(index, book, time));
    }

    pub(super) fn start_fullscreen(&mut self, book: &BreedingRoom, settings: ScreensaverSettings, time: f32) {
        let mut view = self.fullscreen_view(CATALOGUE, book, time);
        view.start(book, settings, time);
        view.panel = crate::aquarium::ToolbarSlide::hidden(time);
        self.fullscreen = Some(view);
    }

    fn fullscreen_view(&self, index: usize, book: &BreedingRoom, time: f32) -> MoscowAquarium {
        let mut rng = rand::rng();
        let backdrop = Backdrop::choose(self.previous_backdrop, &mut rng);
        MoscowAquarium::new(index, book, backdrop, time)
    }

    pub(super) fn close_fullscreen(&mut self) {
        if let Some(view) = &self.fullscreen {
            self.previous_backdrop = Some(view.backdrop.current());
        }
        self.fullscreen = None;
    }

    #[cfg(target_arch = "wasm32")]
    pub(super) fn compressor_playing(&self) -> bool {
        self.fullscreen
            .as_ref()
            .and_then(|view| view.playback.as_ref())
            .is_some_and(|playback| playback.settings.compressor_sound)
    }

    pub(super) fn show_fullscreen(
        &mut self,
        ui: &mut Ui,
        book: &BreedingRoom,
        settings: &mut ScreensaverSettings,
        time: f32,
        history: &mut crate::navigation::History,
    ) -> (bool, bool) {
        let Some(view) = &mut self.fullscreen else {
            return (false, false);
        };
        let result = view.show(ui, book, settings, time, history);
        self.previous_backdrop = Some(view.backdrop.current());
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
    catalogue: Catalogue,
    fish: Vec<(Sex, Appearance)>,
    atlas_sex: AtlasSex,
    atlas_mixed: bool,
    backdrop: BackdropTransition,
    routes: Vec<BroodRoute>,
    fish_transition: Option<FishTransition>,
    queued_fish: Option<(usize, usize, bool)>,
    population_synced: bool,
    artemia: Artemia,
    editing_settings: bool,
    playback: Option<Playback>,
    panel: crate::aquarium::ToolbarSlide,
}

#[derive(Clone, Copy)]
enum FishTransition {
    FadingOut { started_at: f32, target: (usize, usize) },
    FadingIn { started_at: f32 },
}

impl MoscowAquarium {
    fn new(index: usize, book: &BreedingRoom, backdrop: Backdrop, time: f32) -> Self {
        let index = index.min(CATALOGUE);
        let mut view = Self {
            opened_index: index,
            index,
            group: 0,
            catalogue: Catalogue::new(book),
            fish: Vec::with_capacity(TANK_SIZE),
            atlas_sex: AtlasSex::Both,
            atlas_mixed: false,
            backdrop: BackdropTransition::new(backdrop),
            routes: Vec::new(),
            fish_transition: None,
            queued_fish: None,
            population_synced: false,
            artemia: Artemia::default(),
            editing_settings: false,
            playback: None,
            panel: crate::aquarium::ToolbarSlide::new(time),
        };
        view.show_fish(book, index, 0, time);
        view
    }

    fn group_count(&self) -> usize {
        self.catalogue.len()
    }

    fn show_fish(&mut self, book: &BreedingRoom, index: usize, group: usize, time: f32) {
        self.index = index;
        self.group = group;
        let mut rng = rand::rng();
        if index == CATALOGUE {
            self.catalogue.fill(book, group, self.atlas_mixed, &mut rng, &mut self.fish);
        } else {
            fill_strain(LINES[index].strain, self.atlas_sex, self.catalogue.fish_count(), &mut self.fish);
        }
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

    fn requested_fish(&self) -> (usize, usize) {
        match self.fish_transition {
            Some(FishTransition::FadingOut { target, .. }) => target,
            Some(FishTransition::FadingIn { .. }) => self
                .queued_fish
                .map_or((self.index, self.group), |(index, group, _)| (index, group)),
            None => (self.index, self.group),
        }
    }

    fn request_fish(
        &mut self,
        book: &BreedingRoom,
        index: usize,
        group: usize,
        time: f32,
        force: bool,
    ) {
        let target = (index, group);
        match self.fish_transition {
            Some(FishTransition::FadingOut { started_at, .. }) => {
                self.fish_transition = Some(FishTransition::FadingOut { started_at, target });
                return;
            }
            Some(FishTransition::FadingIn { .. }) => {
                self.queued_fish = (force || target != (self.index, self.group))
                    .then_some((index, group, force));
                return;
            }
            None => {}
        }
        if !force && target == (self.index, self.group) {
            return;
        }
        if self.routes.is_empty() {
            self.show_fish(book, index, group, time);
            self.begin_arrival(time);
            return;
        }
        for route in &mut self.routes {
            route.begin_fade_out(time, crate::fish_art::AQUARIUM_GROUP_TRANSITION_SECONDS);
        }
        self.fish_transition = Some(FishTransition::FadingOut { started_at: time, target });
    }

    fn begin_arrival(&mut self, time: f32) {
        if self.routes.is_empty() {
            self.fish_transition = None;
            return;
        }
        for route in &mut self.routes {
            route.begin_fade_in(time, crate::fish_art::AQUARIUM_GROUP_TRANSITION_SECONDS);
        }
        self.fish_transition = Some(FishTransition::FadingIn { started_at: time });
    }

    fn advance_fish_transition(&mut self, book: &BreedingRoom, time: f32) {
        let Some(transition) = self.fish_transition else {
            return;
        };
        let duration = crate::fish_art::AQUARIUM_GROUP_TRANSITION_SECONDS;
        match transition {
            FishTransition::FadingOut { started_at, target } if time >= started_at + duration => {
                self.show_fish(book, target.0, target.1, time);
                self.queued_fish = None;
                self.begin_arrival(time);
            }
            FishTransition::FadingIn { started_at } if time >= started_at + duration => {
                for route in &mut self.routes {
                    route.finish_arrival();
                }
                self.fish_transition = None;
                if let Some((index, group, force)) = self.queued_fish.take() {
                    self.request_fish(book, index, group, time, force);
                }
            }
            _ => {}
        }
    }

    fn start(&mut self, book: &BreedingRoom, settings: ScreensaverSettings, time: f32) {
        self.update_population(book, settings, time);
        if self.playback.is_none() && self.index != CATALOGUE {
            self.request_fish(book, CATALOGUE, self.group, time, false);
        }
        self.playback = Some(Playback::new(settings.normalized(), time));
    }

    fn update_population(&mut self, book: &BreedingRoom, settings: ScreensaverSettings, time: f32) {
        let animate_change = self.population_synced;
        self.population_synced = true;
        let count = settings.normalized().atlas_fish_count as usize;
        let population_changed = self.atlas_sex != settings.atlas_sex || self.catalogue.fish_count() != count;
        if !population_changed && self.atlas_mixed == settings.atlas_mixed {
            return;
        }
        let enable_mix = settings.atlas_mixed && !self.atlas_mixed;
        let group = if population_changed {
            self.catalogue.set_population(book, settings.atlas_sex, count, self.group)
        } else {
            self.group
        };
        self.atlas_sex = settings.atlas_sex;
        self.atlas_mixed = settings.atlas_mixed;
        let index = if enable_mix { CATALOGUE } else { self.index };
        if animate_change {
            self.request_fish(book, index, group, time, true);
        } else {
            self.show_fish(book, index, group, time);
        }
        if let Some(playback) = &mut self.playback {
            playback.next_group = time + playback.settings.brood_seconds as f32;
        }
    }

    fn advance(&mut self, book: &BreedingRoom, time: f32) {
        self.advance_fish_transition(book, time);
        let next_group = self.playback.as_ref().filter(|playback| time >= playback.next_group)
            .map(|playback| playback.settings.brood_seconds as f32);
        if let Some(seconds) = next_group {
            if let Some(playback) = &mut self.playback {
                playback.next_group = time + seconds;
            }
            self.request_fish(book, CATALOGUE, (self.group + 1) % self.group_count(), time, false);
        }
    }

    fn show(
        &mut self,
        ui: &mut Ui,
        book: &BreedingRoom,
        settings: &mut ScreensaverSettings,
        time: f32,
        history: &mut crate::navigation::History,
    ) -> (bool, bool) {
        if ui.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            return (true, false);
        }
        self.update_population(book, *settings, time);
        self.advance(book, time);
        let (available, response) =
            ui.allocate_exact_size(ui.available_size(), egui::Sense::click());
        if !available.is_positive() {
            return (false, false);
        }
        let painter = ui.painter_at(available);
        let automatic_at = self.playback.as_ref().map(|playback| playback.next_background);
        if self.backdrop.advance(time, automatic_at, |backdrop| prepare_background(&painter, available, backdrop))
            && let Some(playback) = &mut self.playback
        {
            playback.next_background = time + playback.settings.background_seconds as f32;
        }
        let (levels, scenery) = full_water(&painter, available, time, self.backdrop.visible());
        let dim = self.backdrop.dim(time);
        if dim > 0. {
            painter.rect_filled(
                available,
                0.,
                egui::Color32::from_black_alpha((dim * 255.).round() as u8),
            );
        }
        // Keep the different textures of mixed tanks and saved broods in the cache.
        let brood = self.catalogue.first_brood_group().is_some_and(|first| self.group >= first);
        let skin = if self.index == CATALOGUE && (self.atlas_mixed || brood) {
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
        let editing = self.editing_settings || egui::Popup::is_any_open(ui.ctx());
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
                        .show(ui, |ui| self.toolbar(ui, book, settings, time, history));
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
        book: &BreedingRoom,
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
                    self.backdrop.current().number(),
                    Backdrop::COUNT
                ));
                if ui.button(tr("Остановить заставку")).clicked() {
                    self.playback = None;
                    self.backdrop.cancel();
                }
            }
            close
        });
        if self.backdrop.picker(ui) && let Some(playback) = &mut self.playback {
            playback.next_background = time + playback.settings.background_seconds as f32;
        }
        let (selected_index, selected_group) = self.requested_fish();
        let mut index = selected_index;
        let mut group = selected_group;
        if self.atlas_mixed {
            if ui.button(pick("Другой набор", "Another mix")).clicked() {
                group = (group + 1) % self.group_count();
            }
        } else {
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
                    self.catalogue.label(book, i)
                });
            }
            if let Some(first_brood) = self.catalogue.first_brood_group() {
                let browsing_broods = index == CATALOGUE && group >= first_brood;
                let jump = if browsing_broods {
                    pick("К линиям Атласа", "Go to Atlas strains")
                } else {
                    pick("К моим выводкам", "Go to my broods")
                };
                if ui.button(jump).clicked() {
                    index = CATALOGUE;
                    group = if browsing_broods { 0 } else { first_brood };
                }
            }
        }
        if index != selected_index || group != selected_group {
            self.request_fish(book, index, group, time, false);
            if let Some(playback) = &mut self.playback {
                playback.next_group = time + playback.settings.brood_seconds as f32;
            }
        }
        let mut save = false;
        let mut editing_settings = false;
        crate::appearance::control_row(ui, |ui| {
            let old_sex = settings.atlas_sex;
            let mut males = old_sex == AtlasSex::Males;
            if ui.checkbox(&mut males, pick("Только самцы", "Males only")).changed() {
                settings.atlas_sex = if males { AtlasSex::Males } else { AtlasSex::Both };
            }
            let mut females = settings.atlas_sex == AtlasSex::Females;
            if ui.checkbox(&mut females, pick("Только самки", "Females only")).changed() {
                settings.atlas_sex = if females { AtlasSex::Females } else { AtlasSex::Both };
            }
            let mix_changed = ui.checkbox(&mut settings.atlas_mixed, pick("Случайный набор", "Random mix")).changed();
            let count_label = ui.label(pick("Рыб в аквариуме", "Fish in the aquarium"));
            let count = ui.add(
                egui::DragValue::new(&mut settings.atlas_fish_count)
                    .range(ScreensaverSettings::ATLAS_FISH_COUNT)
                    .speed(1.)
                    .update_while_editing(false),
            ).labelled_by(count_label.id);
            editing_settings = count.has_focus() || count.dragged();
            if old_sex != settings.atlas_sex || mix_changed || count.changed() {
                self.update_population(book, *settings, time);
                ui.ctx().request_repaint();
            }
        });
        crate::appearance::control_row(ui, |ui| {
            ui.label(tr("Менять фон каждые"));
            let background = ui.add(egui::DragValue::new(&mut settings.background_seconds)
                .range(ScreensaverSettings::SECONDS).suffix(pick(" с", " s")));
            ui.label(pick("Менять рыб каждые", "Change fish every"));
            let fish = ui.add(egui::DragValue::new(&mut settings.brood_seconds)
                .range(ScreensaverSettings::SECONDS).suffix(pick(" с", " s")));
            editing_settings |= [background, fish].iter().any(|field| field.has_focus() || field.dragged());
            #[cfg(target_arch = "wasm32")]
            ui.checkbox(&mut settings.compressor_sound, pick("Звук воды", "Water sound"));
            let action = if self.playback.is_some() {
                tr("Применить настройки")
            } else {
                tr("Запустить заставку")
            };
            if ui.button(action).clicked() {
                *settings = settings.normalized();
                self.start(book, *settings, time);
                save = true;
            }
        });
        self.editing_settings = editing_settings;
        (close, save)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn atlas_editor_tracks_the_selected_moscow_line_and_its_still() {
        let mut page = Page::default();
        let (_, before) = page.editor_source();
        page.selected = 0;
        let (stock, after) = page.editor_source();
        assert_eq!(stock, Strain::MoscowFiligree);
        assert!(after.editor_photo().unwrap() != before.editor_photo().unwrap());
    }

    #[test]
    fn atlas_models_update_the_line_and_catalogue_without_sticking_in_the_tank_cache() {
        let strain = LINES[0].strain;
        let group = Strain::ALL.iter().position(|&s| s == strain).unwrap();
        let original: Vec<_> = tank_fish(0).collect();
        let mut spec = Genome::founder(strain, Sex::Sire).genotype();
        spec.set_body_color([79, 205, 178]);
        let edited = spec.build().unwrap().appearance(Sex::Sire);
        assert_ne!(original[0].1, edited);

        let mut models = crate::atlas_models::Catalogue::load(None, false);
        models.write(strain, Sex::Sire, Some(spec)).unwrap();
        models.enter(|| {
            let expected: Vec<_> = original.iter().map(|&(sex, look)| {
                (sex, if sex == Sex::Sire { edited } else { look })
            }).collect();
            assert_eq!(tank_fish(0).collect::<Vec<_>>(), expected);
            let book = BreedingRoom::default();
            let mut view = MoscowAquarium::new(0, &book, Backdrop::FIRST, 0.);
            assert_eq!(view.fish, expected);
            view.show_fish(&book, CATALOGUE, group, 1.);
            assert_eq!(view.fish, expected);
        });
        assert_eq!(tank_fish(0).collect::<Vec<_>>(), original);
    }

    #[test]
    fn direct_screensaver_start_plays_the_catalogue_with_the_saved_options() {
        let book = BreedingRoom::default();
        let mut page = Page::default();
        let settings = ScreensaverSettings {
            background_seconds: 15,
            brood_seconds: 20,
            atlas_fish_count: 48,
            atlas_sex: AtlasSex::Males,
            compressor_sound: false,
            ..Default::default()
        };

        page.start_fullscreen(&book, settings, 3.);
        let view = page.fullscreen.as_mut().unwrap();
        let playback = view.playback.as_ref().unwrap();
        assert_eq!(view.index, CATALOGUE);
        assert_eq!(view.fish.len(), 48);
        assert!(view.fish.iter().all(|(sex, _)| *sex == Sex::Sire));
        assert!(!playback.settings.compressor_sound);
        assert_eq!(playback.next_background, 18.);
        assert_eq!(playback.next_group, 23.);
    }

    #[test]
    fn screensaver_visits_the_whole_catalogue_before_wrapping() {
        let book = BreedingRoom::default();
        let mut view = MoscowAquarium::new(CATALOGUE, &book, Backdrop::FIRST, 0.);
        let settings = ScreensaverSettings::default();
        let interval = settings.brood_seconds as f32;
        view.start(&book, settings, 0.);

        assert_eq!(view.group_count(), Strain::ALL.len());
        let first = view.fish.clone();
        for (group, &strain) in Strain::ALL.iter().enumerate() {
            let switch_at = group as f32 * interval;
            view.advance(&book, switch_at);
            view.advance(&book, switch_at + crate::fish_art::AQUARIUM_GROUP_TRANSITION_SECONDS);
            view.advance(&book, switch_at + 2. * crate::fish_art::AQUARIUM_GROUP_TRANSITION_SECONDS);
            assert_eq!(view.group, group);
            assert_eq!(view.fish.len(), TANK_SIZE);
            assert_eq!(view.routes.len(), TANK_SIZE);
            let female = Genome::founder(strain, Sex::Dam).appearance(Sex::Dam);
            let male = Genome::founder(strain, Sex::Sire).appearance(Sex::Sire);
            assert!(view.fish.iter().all(|&(sex, look)| look == [female, male][sex.slot()]));
        }
        let switch_at = view.group_count() as f32 * interval;
        view.advance(&book, switch_at);
        view.advance(&book, switch_at + crate::fish_art::AQUARIUM_GROUP_TRANSITION_SECONDS);
        view.advance(&book, switch_at + 2. * crate::fish_art::AQUARIUM_GROUP_TRANSITION_SECONDS);
        assert_eq!(view.group, 0);
        assert_eq!(view.fish, first);
    }

    #[test]
    fn screensaver_starts_and_resumes_the_catalogue_from_a_video_strain() {
        let book = BreedingRoom::default();
        let mut view = MoscowAquarium::new(0, &book, Backdrop::FIRST, 0.);
        let settings = ScreensaverSettings::default();
        view.start(&book, settings, 0.);
        view.advance(&book, crate::fish_art::AQUARIUM_GROUP_TRANSITION_SECONDS);
        view.advance(&book, 2. * crate::fish_art::AQUARIUM_GROUP_TRANSITION_SECONDS);
        assert_eq!(view.index, CATALOGUE);
        assert_eq!(view.fish[0], (Sex::Sire, Genome::founder(Strain::ALL[0], Sex::Sire).appearance(Sex::Sire)));

        view.show_fish(&book, 0, 0, 1.);
        let switch_at = settings.brood_seconds as f32;
        view.advance(&book, switch_at);
        view.advance(&book, switch_at + crate::fish_art::AQUARIUM_GROUP_TRANSITION_SECONDS);
        view.advance(&book, switch_at + 2. * crate::fish_art::AQUARIUM_GROUP_TRANSITION_SECONDS);
        assert_eq!(view.index, CATALOGUE);
        assert_eq!(view.group, 1);
    }

    #[test]
    fn a_120_fish_mixed_tank_keeps_its_skins_cached_at_high_pixel_density() {
        let book = BreedingRoom::default();
        let mut view = MoscowAquarium::new(CATALOGUE, &book, Backdrop::FIRST, 0.);
        let mut settings = ScreensaverSettings {
            atlas_mixed: true,
            atlas_sex: AtlasSex::Males,
            atlas_fish_count: 120,
            ..Default::default()
        };
        view.start(&book, settings, 0.);
        assert_eq!(view.fish.len(), 120);
        let sex = Sex::Sire;
        let look = Genome::founder(Strain::BerlinHalfBlackRed, sex).appearance(sex);
        for (i, fish) in view.fish.iter_mut().enumerate() {
            *fish = (sex, Appearance { body: [80 + i as u8, 70, 90], ..look });
        }

        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(8.);
        let mut history = crate::navigation::History::default();
        let mut frame = || {
            ctx.run(egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(1600., 1000.))),
                ..Default::default()
            }, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    view.show(ui, &book, &mut settings, 0., &mut history);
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
    fn screensaver_visits_every_saved_fry_after_the_builtin_strains() {
        let mut book = BreedingRoom::default();
        let mut rng = SmallRng::seed_from_u64(2023);
        let earlier = book.cross_with_count(25, &mut rng).unwrap();
        let latest = book.cross_with_count(3, &mut rng).unwrap();
        book.branch("Новая семья").unwrap();
        let branch = book.cross_with_count(2, &mut rng).unwrap();
        let mut view = MoscowAquarium::new(CATALOGUE, &book, Backdrop::FIRST, 0.);
        let first = Strain::ALL.len();
        assert_eq!(view.group_count(), first + 4);
        let settings = ScreensaverSettings::default();
        view.show_fish(&book, CATALOGUE, first - 1, 0.);
        view.start(&book, settings, 0.);

        let batch = book.broods[earlier].first;
        for (page, (ids, expected_group)) in [
            (batch..batch + 24, first),
            (batch + 24..batch + 25, first + 1),
            (book.broods[latest].ids(), first + 2),
            (book.broods[branch].ids(), first + 3),
        ].into_iter().enumerate() {
            let switch_at = (page + 1) as f32 * settings.brood_seconds as f32;
            view.advance(&book, switch_at);
            view.advance(&book, switch_at + crate::fish_art::AQUARIUM_GROUP_TRANSITION_SECONDS);
            view.advance(&book, switch_at + 2. * crate::fish_art::AQUARIUM_GROUP_TRANSITION_SECONDS);
            assert_eq!(view.group, expected_group);
            let expected: Vec<_> = ids.map(|id| {
                let fish = book.fish(id).unwrap();
                (fish.sex, fish.look())
            }).collect();
            assert_eq!(view.fish, expected);
        }
        let switch_at = 5. * settings.brood_seconds as f32;
        view.advance(&book, switch_at);
        view.advance(&book, switch_at + crate::fish_art::AQUARIUM_GROUP_TRANSITION_SECONDS);
        view.advance(&book, switch_at + 2. * crate::fish_art::AQUARIUM_GROUP_TRANSITION_SECONDS);
        assert_eq!(view.group, 0);
    }
}
