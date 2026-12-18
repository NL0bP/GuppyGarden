use bevy_egui::egui::{self, vec2};
use guppy_garden::{
    Sex,
    lineage::{Genome, Strain},
    localization::{pick, text as tr},
};

const SOURCE: &str = "O8d7w4lJSq0";
const POPULAR_SOURCE: &str = "G6lnOorAsa0";
type VideoStrain = (Strain, u16, &'static str, &'static str);

const STRAINS: [VideoStrain; 8] = [
    (
        Strain::RedBlond,
        23,
        "Светлое брюшко, красно-оранжевые хвост и спинка. В игре по названию линии задан фон blond b/b.",
        "A pale belly with a red-orange tail and back. The game assigns blond b/b based on the strain name.",
    ),
    (
        Strain::GreenCobra,
        78,
        "Зеленоватый бок с тёмной сеткой и жёлтый узорчатый хвост.",
        "A greenish flank with dark reticulation and a patterned yellow tail.",
    ),
    (
        Strain::BlueSapphire,
        140,
        "Голубой отлив на корпусе, сине-лиловый хвост с тёмной каймой.",
        "A blue sheen on the body and a violet-blue tail with dark edging.",
    ),
    (
        Strain::BlueScissortail,
        204,
        "Два удлинённых голубых луча образуют вилку на хвосте.",
        "Two elongated blue rays form a fork in the tail.",
    ),
    (
        Strain::SnowWhite,
        269,
        "Молочно-белый корпус и широкий белый хвост.",
        "A milky white body and a broad white tail.",
    ),
    (
        Strain::Black,
        333,
        "Почти чёрный хвост и задняя часть корпуса, передняя часть светлее.",
        "A nearly black tail and rear body with a lighter front.",
    ),
    (
        Strain::WhiteGhost,
        394,
        "Светлый корпус с тёплым отливом и тонкие полупрозрачные плавники.",
        "A warm-toned pale body with thin, translucent fins.",
    ),
    (
        Strain::RedCoral,
        456,
        "Холодный голубоватый корпус и короткий коралловый хвост.",
        "A cool blue-toned body with a short coral-red tail.",
    ),
];

const POPULAR: [VideoStrain; 7] = [
    (
        Strain::Endler,
        26,
        "Компактный Poecilia wingei. У самца оранжевые и чёрные пятна и короткая вилка на хвосте. Потомство от скрещивания с обычной гуппи отмечается как гибридное.",
        "A compact Poecilia wingei. The male has orange and black patches and a short forked tail. Crosses with common guppies produce offspring marked as hybrids.",
    ),
    (
        Strain::TuxedoKoi,
        42,
        "Оранжево-красная отметина на голове, светлая передняя часть корпуса, тёмная задняя и яркий хвост.",
        "An orange-red head marking, a pale front, a dark rear body, and a bright tail.",
    ),
    (
        Strain::BlueCobra,
        60,
        "Голубой корпус и синий хвост с тёмным сетчатым рисунком кобры.",
        "A blue body and a blue tail with the cobra's dark reticulated pattern.",
    ),
    (
        Strain::Carnation,
        82,
        "Рыба с синеватым корпусом и широким красно-оранжевым хвостом с тёмным рисунком.",
        "A bluish fish with a broad red-orange tail and dark markings.",
    ),
    (
        Strain::RedCobra,
        106,
        "Тёмный сетчатый рисунок на тёплом светлом корпусе и красно-оранжевом хвосте.",
        "Dark reticulation on a warm, pale body and a red-orange tail.",
    ),
    (
        Strain::GoldenCobra,
        106,
        "Золотистый корпус и жёлтый хвост с тёмным узором.",
        "A golden body and a yellow tail with dark markings.",
    ),
    (
        Strain::Albino,
        127,
        "Светлый корпус и красные глаза. Для проявления альбинизма нужны две копии a. Одна копия может передаваться скрыто.",
        "A pale body and red eyes. Albinism requires two copies of a. An unaffected carrier can pass on one copy.",
    ),
];

pub(super) fn aquarium_stock(selected: usize, popular: bool) -> Strain {
    if popular {
        POPULAR[selected].0
    } else {
        STRAINS[selected].0
    }
}

pub(super) fn show(ui: &mut egui::Ui, controls: &mut egui::Ui, selected: &mut usize) -> Option<super::BreederChoice> {
    gallery(ui, controls, selected, &STRAINS, SOURCE)
}

pub(super) fn show_popular(ui: &mut egui::Ui, controls: &mut egui::Ui, selected: &mut usize) -> Option<super::BreederChoice> {
    gallery(ui, controls, selected, &POPULAR, POPULAR_SOURCE)
}

const SHORT_SOURCE: &str = "tzCiwyTJ4H0";
const FOUR: [VideoStrain; 4] = [
    (
        Strain::GoldenLace,
        1,
        "Золотистый бок, жёлтый веер с просвечивающими лучами. В начале ролика рыба разворачивается у переднего стекла.",
        "A golden flank and a yellow fan with translucent rays. The fish turns near the front glass early in the clip.",
    ),
    (
        Strain::OrangeSnakeskin,
        3,
        "Оранжевый хвост с мелким тёмным рисунком. На боку видна сетка.",
        "Small dark markings cover the orange tail, with reticulation along the flank.",
    ),
    (
        Strain::IridescentBlue,
        4,
        "Синий отлив на тёмной спине и мелкий рисунок на широком голубоватом хвосте.",
        "A blue sheen crosses the dark back, with fine markings on a broad blue tail.",
    ),
    (
        Strain::SnowWhite,
        6,
        "Автор называет белую рыбу платиновой. Для скрещивания выбрана линия «Белый снег» с молочно-белыми плавниками.",
        "The author calls the white fish platinum. Use the Snow White strain with milky white fins for breeding.",
    ),
];

pub(super) fn short_stock(selected: usize) -> Strain {
    FOUR[selected].0
}

pub(super) fn model_photo(strain: Strain) -> Option<image::RgbImage> {
    for (source, entries) in [(SOURCE, &STRAINS[..]), (POPULAR_SOURCE, &POPULAR[..]), (SHORT_SOURCE, &FOUR[..])] {
        if let Some(&(_, second, ..)) = entries.iter().find(|entry| entry.0 == strain)
            && let Some(image) = shot(source, strain, second).and_then(|r| r.editor_photo())
        {
            return Some(image);
        }
    }
    None
}

pub(super) fn editor_reference(page: &super::GuidePage) -> Option<super::video_reference::Reference<'static>> {
    let (source, (strain, second, ..)) = match page.topic {
        super::Topic::VideoStrains => (SOURCE, STRAINS[page.video_strain]),
        super::Topic::Popular => (POPULAR_SOURCE, POPULAR[page.popular]),
        super::Topic::AquaParadise => (SHORT_SOURCE, FOUR[page.aqua_paradise]),
        _ => return None,
    };
    shot(source, strain, second)
}

fn shot(source: &'static str, strain: Strain, second: u16) -> Option<super::video_reference::Reference<'static>> {
    // This shared shot only shows golden cobras (see the notice in entry).
    if source == POPULAR_SOURCE && strain == Strain::RedCobra {
        return None;
    }
    Some(super::video_reference::Reference::shot(source, second))
}

pub(super) fn show_short(
    ui: &mut egui::Ui,
    controls: &mut egui::Ui,
    selected: &mut usize,
    aquarium: &mut crate::fish_art::ParentAquarium,
    replay_started: &mut Option<f64>,
) -> Option<super::BreederChoice> {
    let now = ui.input(|input| input.time);
    if replay_started.is_some_and(|start| now - start > 10.) {
        *replay_started = None;
    }
    let playing = replay_started.is_some();
    if ui.button(if playing {
        pick("Вернуться к свободному плаванию", "Return to free swimming")
    } else {
        pick("Повторить движение из ролика · 10 с", "Replay motion from the clip · 10 s")
    }).clicked() {
        *replay_started = if playing { None } else { Some(now) };
    }
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(
        vec2(width, (width * 0.33).clamp(205., 360.)),
        egui::Sense::click(),
    );
    if ui.is_rect_visible(rect) {
        let painter = ui.painter_at(rect);
        let time = ui.input(|input| input.time) as f32;
        crate::aquarium::water(&painter, rect, time);
        static RESIDENTS: std::sync::LazyLock<[(Sex, guppy_garden::lineage::Appearance); 4]> =
            std::sync::LazyLock::new(|| {
                FOUR.map(|(strain, ..)| {
                    (
                        Sex::Sire,
                        Genome::founder(strain, Sex::Sire).appearance(Sex::Sire),
                    )
                })
            });
        let residents = std::array::from_fn(|i| {
            let (sex, default) = RESIDENTS[i];
            (sex, crate::atlas_models::custom(FOUR[i].0, sex).unwrap_or(default))
        });
        let food = crate::tank_click(&response);
        if food.is_some() { *replay_started = None; }
        if let Some(start) = *replay_started {
            crate::fish_art::reference_swim(&painter, rect, &residents, (now - start) as f32);
        } else {
            aquarium.swim(&painter, rect, &[31, 53, 71, 89], residents.into_iter(), time);
            if let Some(point) = food { aquarium.artemia.scatter(rect, point); }
        }
    }
    gallery(
        ui,
        controls,
        selected,
        &FOUR,
        SHORT_SOURCE,
    )
}

fn gallery(
    ui: &mut egui::Ui,
    controls: &mut egui::Ui,
    selected: &mut usize,
    strains: &[VideoStrain],
    source: &str,
) -> Option<super::BreederChoice> {
    super::panels::picker(controls, source, selected, strains.len(), |i| strains[i].0.label());
    entry(ui, strains[*selected], source)
}

pub(super) fn entry(ui: &mut egui::Ui, (strain, seconds, ru, en): VideoStrain, source: &str) -> Option<super::BreederChoice> {
    ui.label(pick(ru, en));
    let timestamp = format!("{:02}:{:02}", seconds / 60, seconds % 60);
    crate::media::clip(ui, source, seconds, &format!("{} · {timestamp}", tr("Фрагмент ролика")), strain.label());
    crate::media::fish_keeping_tips::atlas_reference(ui, strain);
    if source == POPULAR_SOURCE && strain == Strain::RedCobra {
        ui.weak(pick("На кадре из общего эпизода показаны золотистые кобры.", "The still from this shared segment shows gold cobras."));
    }
    super::video_reference::pair(ui, super::video_reference::Reference::shot(source, seconds), strain);
    ui.weak(tr(
        "Окраска и форма взяты с видео. Наследование этих признаков смоделировано для игры.",
    ));
    super::take_line(ui, strain)
}

pub(super) fn preview_pair(ui: &mut egui::Ui, strain: Strain) {
    ui.columns(2, |columns| {
        for (ui, sex) in columns.iter_mut().zip([Sex::Dam, Sex::Sire]) {
            preview_fish(ui, strain, sex, 202.);
        }
    });
}

pub(super) fn preview_fish(ui: &mut egui::Ui, strain: Strain, sex: Sex, max_height: f32) {
    ui.strong(tr(if sex == Sex::Dam {
        "Самка"
    } else {
        "Самец"
    }));
    let look = crate::atlas_models::stock(strain, sex);
    portrait(ui, sex, look, max_height);
}

pub(super) fn portrait(ui: &mut egui::Ui, sex: Sex, look: guppy_garden::lineage::Appearance, max_height: f32) {
    portrait_at_age(ui, sex, look, max_height, crate::fish_art::BroodAge::ADULT);
}

pub(super) fn portrait_at_age(
    ui: &mut egui::Ui,
    sex: Sex,
    look: guppy_garden::lineage::Appearance,
    max_height: f32,
    age: crate::fish_art::BroodAge,
) {
    let width = ui.available_width();
    let size = vec2(width, (width * 0.52).clamp(80., max_height));
    let (response, painter) = ui.allocate_painter(size, egui::Sense::hover());
    if ui.is_rect_visible(response.rect) {
        crate::aquarium::preview_water(&painter, response.rect);
        // Equal cards use the same millimetre scale. The fit limit only reduces
        // that scale when the body or broad fins would go past the frame.
        let portrait_size = (size.x * 0.31)
            .min(size.y * 0.74)
            .min(crate::fish_art::line_portrait_limit(sex, look, size) * 0.90);
        crate::fish_art::line_portrait_at_age(
            &painter,
            sex,
            look,
            response.rect.center(),
            portrait_size,
            ui.input(|input| input.time) as f32,
            age,
        );
    }
}
