use bevy_egui::egui::{self, TextureHandle, Vec2, pos2, vec2};
use guppy_garden::localization::{pick, text as tr};
use guppy_garden::{
    Sex,
    breeding_room::Study,
    lineage::{Appearance, Strain, TailForm, VisualMeasure},
};

pub(super) type BreederChoice = (Strain, Sex);

mod archive;
mod dat_guppy;
mod fish_ua;
mod zeke;
mod shorts_charts;
mod show_library;
mod moscow_collection;
mod pedigrees;
mod photos;
mod panels;
mod regional_names;
mod standards;
mod selected_aquarium;
mod selected_models;
#[cfg(test)]
mod tests;
mod video_strains;
mod video_reference;
pub(super) mod workshop;
pub(super) mod workshop_cross1;
pub(super) mod workshop_ivory;
pub(super) mod workshop_update10;
pub(super) mod workshop_update11;
pub(super) mod workshop_update13;
pub(super) mod workshop_update14;
use standards::{STANDARDS, Standard};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) struct StandardMatch {
    pub(super) matches_form: bool,
    pub(super) meets_known_limits: bool,
    pub(super) ideal_dimensions: u8,
    pub(super) specified_ideals: u8,
}

fn standard_row(form: TailForm) -> usize {
    STANDARDS
        .iter()
        .position(|row| row.form == form)
        .expect("registered 2007 contour")
}

/// Numeric ideals concern caudal length and opening. A specified rear edge is a limit.
/// The body length in the standard's description has no eligibility threshold in this edition.
pub(super) fn standard_match(target: TailForm, look: Appearance) -> StandardMatch {
    use standards::Reading::{Above, Below, Different, Ideal};
    let standard = &STANDARDS[standard_row(target)];
    let length = standard.length_reading(look.tail_length);
    let opening = standard.opening_reading(look.tail_angle);
    StandardMatch {
        matches_form: target == look.tail_form,
        meets_known_limits: !matches!(length, Below | Above)
            && !matches!(opening, Below | Above)
            && standard.edge_reading(look.tail_edge) != Different,
        ideal_dimensions: u8::from(length == Ideal) + u8::from(opening == Ideal),
        specified_ideals: u8::from(standard.length.has_ideal())
            + u8::from(standard.opening.is_some_and(|range| range.has_ideal())),
    }
}

pub(super) fn standard_hint(target: TailForm) -> String {
    let row = &STANDARDS[standard_row(target)];
    let mut hint = guppy_garden::localized_format!(
        "Длина корпуса в описании стандарта · {} мм. Хвост в процентах корпуса · {}.",
        "Body length in the standard's description · {} mm. Tail as a share of body length · {}.",
        target.show_body_mm(),
        row.length.description("%")
    );
    if let Some(rule) = row.opening {
        hint.push_str(&guppy_garden::localized_format!(
            " Раскрытие · {}.",
            " Opening · {}.",
            rule.description("°")
        ));
    }
    if let Some(edge) = row.edge {
        hint.push_str(&guppy_garden::localized_format!(
            " Задняя кромка · {}.",
            " Rear edge · {}.",
            edge_name(edge)
        ));
    }
    hint
}

pub(super) fn standard_measure_reference(target: TailForm, measure: VisualMeasure) -> String {
    let standard = &STANDARDS[standard_row(target)];
    let reference = match measure {
        VisualMeasure::BodyLength => guppy_garden::localized_format!(
            "Длина корпуса · {} мм",
            "Body length · {} mm",
            target.show_body_mm()
        ),
        VisualMeasure::BodyDepth => guppy_garden::localized_format!(
            "Высота корпуса · в описании не указана",
            "Body depth · not specified in the description"
        ),
        VisualMeasure::TailLength => guppy_garden::localized_format!(
            "Длина хвоста · {}",
            "Tail length · {}",
            standard.length.description("%")
        ),
        VisualMeasure::TailAngle => standard.opening.map_or_else(
            || guppy_garden::localized_format!(
                "Угол раскрытия · числовая норма не указана",
                "Opening angle · no numeric value specified"
            ),
            |opening| {
                guppy_garden::localized_format!(
                    "Угол раскрытия · {}",
                    "Opening angle · {}",
                    opening.description("°")
                )
            },
        ),
        VisualMeasure::DorsalHeight => guppy_garden::localized_format!(
            "Высота спинного · {}",
            "Dorsal height · {}",
            tr(standard.dorsal)
        ),
        VisualMeasure::DorsalLength => guppy_garden::localized_format!(
            "Длина спинного · {}",
            "Dorsal length · {}",
            tr(standard.dorsal)
        ),
        VisualMeasure::AnalScale
        | VisualMeasure::PectoralScale
        | VisualMeasure::PelvicScale => guppy_garden::localized_format!(
            "В описании стандарта не указано",
            "Not specified in the standard description"
        ),
    };
    guppy_garden::localized_format!("Стандарт · {}", "Standard · {}", reference)
}

pub(super) fn standard_comparison(
    ui: &mut egui::Ui,
    target: TailForm,
    look: Appearance,
    body_mm: f32,
) {
    standard_comparison_with_tip(ui, target, look, body_mm, None);
}

fn standard_comparison_with_tip(
    ui: &mut egui::Ui,
    target: TailForm,
    look: Appearance,
    body_mm: f32,
    dorsal_tip_pct: Option<i16>,
) {
    crate::help::Tip::Standards.show(ui);
    let form = &STANDARDS[standard_row(target)];
    let result = standard_match(target, look);
    ui.strong(guppy_garden::localized_format!(
        "Контур рыбы · {}",
        "Fish outline · {}",
        look.tail_form.label()
    ));
    if result.matches_form {
        ui.label(guppy_garden::localized_format!(
            "Контур рыбы совпадает с классом «{}».",
            "The fish matches the “{}” outline.",
            tr(form.name)
        ));
    } else {
        ui.label(guppy_garden::localized_format!(
            "У выбранного класса другой контур · {}",
            "The selected class has a different outline · {}",
            tr(form.name)
        ));
    }
    ui.label(if result.meets_known_limits {
        pick(
            "Проверяемые границы хвоста и требования к кромке соблюдены.",
            "The checked tail limits and rear edge requirements are met.",
        )
    } else {
        pick(
            "Есть отклонение от границы хвоста или заданной кромки.",
            "A tail measurement or the rear edge differs from the standard.",
        )
    });
    if result.specified_ideals > 0 {
        ui.label(guppy_garden::localized_format!(
            "Идеальные размеры · {} из {}",
            "Ideal measurements · {} of {}",
            result.ideal_dimensions,
            result.specified_ideals
        ));
    }
    measured_traits(ui, form, look, body_mm);
    let dimension = |percent: u8| match standards::tail_mm(body_mm, percent) {
        Some(length) => guppy_garden::localized_format!(
            "{} ({}% корпуса)",
            "{} ({}% of body length)",
            mm(length),
            percent
        ),
        None => guppy_garden::localized_format!("{percent}% корпуса", "{percent}% of body length"),
    };
    ui.label(guppy_garden::localized_format!(
        "Высота корпуса · {}.",
        "Body depth · {}.",
        dimension(look.body_depth_pct)
    ));
    ui.label(guppy_garden::localized_format!(
        "Спинной плавник · длина {}, высота {}.",
        "Dorsal fin · length {}, height {}.",
        dimension(look.dorsal_length_pct),
        dimension(look.dorsal_height_pct)
    ));
    ui.label(format!("{} {}", tr("Форма спинного плавника ·"), look.dorsal_form.label()));
    ui.weak(format!("{} {}", tr("В описании стандарта ·"), tr(form.dorsal)));
    dorsal_tip_comparison(ui, target, look.tail_length, body_mm, dorsal_tip_pct);
    ui.weak(tr("Предварительный осмотр применим к обоим полам. Длины сравниваются в боковой проекции взрослой игровой рыбы."));
}

fn dorsal_tip_comparison(
    ui: &mut egui::Ui,
    target: TailForm,
    tail_length: u8,
    body_mm: f32,
    dorsal_tip_pct: Option<i16>,
) {
    use std::cmp::Ordering::{Equal, Greater, Less};

    let tail_base_reference = target == TailForm::Round;
    let goal = if tail_base_reference {
        pick("начала хвоста", "the tail base")
    } else {
        pick(
            "конца первой трети хвоста",
            "the end of the first third of the tail",
        )
    };
    let Some(tip_pct) = dorsal_tip_pct else {
        ui.weak(guppy_garden::localized_format!(
            "У эталона кончик спинного плавника доходит до {goal}.",
            "The reference dorsal tip reaches {goal}."
        ));
        return;
    };
    let has_body_length = body_mm.is_finite() && body_mm > 0.;
    let pct = tip_pct.unsigned_abs();
    let side = match tip_pct.cmp(&0) {
        Less => pick("перед основанием хвоста", "before the tail base"),
        Equal => pick("на уровне основания хвоста", "level with the tail base"),
        Greater => pick("за основанием хвоста", "beyond the tail base"),
    };
    let position = if pct == 0 {
        side.into()
    } else if has_body_length {
        guppy_garden::localized_format!(
            "{} {side} ({pct}% корпуса)",
            "{} {side} ({pct}% of body length)",
            mm(body_mm * f32::from(pct) / 100.)
        )
    } else {
        guppy_garden::localized_format!("{pct}% корпуса {side}", "{pct}% of body length {side}")
    };
    ui.label(guppy_garden::localized_format!(
        "Кончик спинного плавника · {position}.",
        "Dorsal tip · {position}."
    ));

    // Both positions use the same whole-percent resolution as the side-view measurement.
    let goal_pct = if tail_base_reference {
        0
    } else {
        (i32::from(tail_length) + 1) / 3
    };
    let difference = i32::from(tip_pct) - goal_pct;
    let delta_pct = difference.unsigned_abs() as f32;
    let distance = if has_body_length {
        mm(body_mm * delta_pct / 100.)
    } else {
        guppy_garden::localized_format!("{delta_pct:.1}% корпуса", "{delta_pct:.1}% of body length")
    };
    ui.weak(match difference.cmp(&0) {
        Less => guppy_garden::localized_format!(
            "До {goal} не хватает {distance}.",
            "The tip falls {distance} short of {goal}."
        ),
        Equal => guppy_garden::localized_format!(
            "Кончик на уровне {goal}.",
            "The tip is level with {goal}."
        ),
        Greater => guppy_garden::localized_format!(
            "Кончик доходит дальше {goal} на {distance}.",
            "The tip extends {distance} beyond {goal}."
        ),
    });
}

#[derive(Default, PartialEq, Eq, Clone, Copy)]
pub(super) enum Topic {
    #[default]
    Photos,
    VideoStrains,
    AquaParadise,
    MoscowCollection,
    ShortsCharts,
    DatGuppy,
    Zeke,
    FishUa,
    FishKeepingTips,
    Workshop,
    ShowLibrary,
    Popular,
    RegionalNames,
    Pedigrees,
    Standards,
    Sources,
}

impl Topic {
    fn tip(self) -> crate::help::Tip {
        use crate::help::Tip;
        match self {
            Self::Photos => Tip::Photos,
            Self::VideoStrains => Tip::VideoStrains,
            Self::Popular => Tip::PopularGuppies,
            Self::AquaParadise => Tip::AquaParadise,
            Self::MoscowCollection => Tip::MoscowCollection,
            Self::ShortsCharts => Tip::ShortsCharts,
            Self::DatGuppy => Tip::DatGuppy,
            Self::Zeke => Tip::Zeke,
            Self::FishUa => Tip::FishUa,
            Self::FishKeepingTips => Tip::FishKeepingTips,
            Self::Workshop => Tip::Workshop,
            Self::ShowLibrary => Tip::ShowLibrary,
            Self::RegionalNames => Tip::StrainNames,
            Self::Pedigrees => Tip::Pedigrees,
            Self::Standards => Tip::TailForms,
            Self::Sources => Tip::Archive,
        }
    }
}

#[derive(Default)]
pub(super) struct GuidePage {
    panels: crate::panels::Panels,
    pub(super) topic: Topic,
    case: usize,
    gallery: photos::Gallery,
    video_strain: usize,
    aqua_paradise: usize,
    moscow_collection: moscow_collection::Page,
    fullscreen_requested: bool,
    short_aquarium: crate::fish_art::ParentAquarium,
    replay_started: Option<f64>,
    popular: usize,
    shorts_charts: shorts_charts::Page,
    dat_guppy: dat_guppy::Page,
    zeke: zeke::Page,
    fish_ua: fish_ua::Page,
    fish_keeping_tips: usize,
    workshop_entry: usize,
    workshop_report10_entry: usize,
    show_reports: bool,
    readings: [usize; 2],
    regional_names: regional_names::Page,
    standard: usize,
    archive: usize,
    selected_aquarium: selected_aquarium::SelectedAquarium,
}

fn topics(ui: &mut egui::Ui, selection: &mut Topic) -> bool {
    let mut picked = false;
    for (topic, title) in [
            (Topic::Photos, tr("Фотоатлас")),
            (Topic::VideoStrains, tr("8 линий гуппи")),
            (Topic::Popular, tr("Популярные гуппи")),
            (Topic::AquaParadise, "Aqua Paradise"),
            (Topic::MoscowCollection, moscow_collection::title()),
            (Topic::ShortsCharts, shorts_charts::title()),
            (Topic::DatGuppy, dat_guppy::title()),
            (Topic::Zeke, zeke::title()),
            (Topic::FishUa, fish_ua::title()),
            (Topic::FishKeepingTips, "Fish Keeping Tips"),
            (Topic::Workshop, workshop::title()),
            (Topic::ShowLibrary, show_library::title()),
            (Topic::RegionalNames, tr("Названия пород")),
            (Topic::Pedigrees, tr("Родословные")),
            (Topic::Standards, tr("Выставочные формы")),
            (Topic::Sources, tr("Архив")),
        ] {
        let button = egui::Button::selectable(*selection == topic, title)
            .wrap()
            .min_size(vec2(ui.available_width(), 30.));
        if ui.add(button).clicked() {
            *selection = topic;
            picked = true;
        }
        }
    picked
}

pub(super) fn show(
    ui: &mut egui::Ui,
    page: &mut GuidePage,
    book: &guppy_garden::breeding_room::BreedingRoom,
) -> Option<BreederChoice> {
    use guppy_garden::localization::pick;
    let fullscreen_row = vec2(ui.available_width(), crate::appearance::control_row_height(ui));
    ui.allocate_ui_with_layout(fullscreen_row, egui::Layout::right_to_left(egui::Align::Center), |ui| {
        crate::appearance::studio_type(ui);
        if ui.button(pick("Во весь экран", "Fullscreen aquarium")).clicked() {
            page.fullscreen_requested = true;
        }
    });
    let mut panels = std::mem::take(&mut page.panels);
    let result = ui.push_id("atlas-panels", |ui| panels.show(
        ui,
        [pick("Разделы атласа", "Atlas sections"), pick("Варианты", "Variants")],
        page,
        |ui, page| topics(ui, &mut page.topic),
        |ui, controls, page| {
            if !matches!(page.topic, Topic::AquaParadise | Topic::MoscowCollection) {
                let selection = selected_models::for_page(page);
                let time = ui.input(|input| input.time) as f32;
                page.selected_aquarium.show(ui, selection, time);
            }
            let result = show_topic(ui, controls, page);
            if result.is_none() {
                page.show_exhibit_pair(ui, book);
            }
            result
        },
    )).inner;
    page.panels = panels;
    result
}

fn show_topic(ui: &mut egui::Ui, controls: &mut egui::Ui, page: &mut GuidePage) -> Option<BreederChoice> {
    page.topic.tip().show(ui);
    match page.topic {
        Topic::Photos => return page.gallery.show(ui, controls),
        Topic::VideoStrains => return video_strains::show(ui, controls, &mut page.video_strain),
        Topic::Popular => return video_strains::show_popular(ui, controls, &mut page.popular),
        Topic::AquaParadise => return video_strains::show_short(ui, controls, &mut page.aqua_paradise, &mut page.short_aquarium, &mut page.replay_started),
        Topic::ShortsCharts => return page.shorts_charts.show(ui, controls),
        Topic::DatGuppy => return page.dat_guppy.show(ui, controls),
        Topic::Zeke => return page.zeke.show(ui, controls),
        Topic::FishUa => return page.fish_ua.show(ui, controls),
        Topic::FishKeepingTips => return fish_keeping_tips(ui, controls, &mut page.fish_keeping_tips),
        Topic::Workshop => {
            return workshop::show(ui, controls, &mut page.workshop_entry, &mut page.workshop_report10_entry);
        }
        Topic::ShowLibrary => return show_library::show(ui, controls, page),
        Topic::MoscowCollection => return page.moscow_collection.show(ui, controls),
        Topic::RegionalNames => return page.regional_names.show(ui, controls),
        Topic::Pedigrees => return pedigrees(ui, controls, page),
        Topic::Standards => {
            controls.label(tr("Выставочный класс"));
            panels::picker(controls, "catalogue-standard", &mut page.standard, STANDARDS.len(), |i| format!("{}. {}", i + 1, tr(STANDARDS[i].name)));
            ui.add_space(6.);
            outline_and_reference(ui, page.standard);
            ui.strong(pick(
                "Игровой эталон формы · самец",
                "In-game reference · male",
            ));
            let form = STANDARDS[page.standard].form;
            let look = guppy_garden::breeding_room::Origin::Form(form).appearance(Sex::Sire);
            video_strains::portrait(ui, Sex::Sire, look, 185.);
        }
        Topic::Sources => {
            if let Some(album) = archive::show(ui, controls, &mut page.archive) {
                page.gallery.open(album, 0);
                page.topic = Topic::Photos;
            }
        }
    }
    None
}

fn fish_keeping_tips(ui: &mut egui::Ui, controls: &mut egui::Ui, selection: &mut usize) -> Option<BreederChoice> {
    use crate::media::fish_keeping_tips::{ATLAS, growth_chapters, growth_title};
    use guppy_garden::localization::pick;

    panels::picker(controls, "fish-keeping-tips", selection, ATLAS.len() + 1, |index| {
        ATLAS.get(index).map_or_else(growth_title, |entry| entry.stock.label())
    });
    if let Some(entry) = ATLAS.get(*selection) {
        ui.heading(entry.stock.label());
        entry.show(ui);
        ui.label(pick("Игровая модель", "Game model"));
        video_strains::preview_pair(ui, entry.stock);
        take_line(ui, entry.stock)
    } else {
        ui.heading(growth_title());
        growth_chapters(ui);
        None
    }
}

impl GuidePage {
    pub(super) fn take_moscow_aquarium_request(&mut self) -> Option<usize> {
        std::mem::take(&mut self.fullscreen_requested).then_some(moscow_collection::CATALOGUE)
    }

    pub(super) fn moscow_aquarium_open(&self) -> bool {
        self.moscow_collection.fullscreen_open()
    }

    pub(super) fn opened_moscow_aquarium(&self) -> Option<usize> {
        self.moscow_collection.opened_fullscreen_index()
    }

    pub(super) fn open_moscow_aquarium(
        &mut self,
        index: usize,
        book: &guppy_garden::breeding_room::BreedingRoom,
        time: f32,
    ) {
        self.moscow_collection.open_fullscreen(index, book, time);
    }

    pub(super) fn close_moscow_aquarium(&mut self) {
        self.moscow_collection.close_fullscreen();
    }

    pub(super) fn start_moscow_screensaver(
        &mut self,
        book: &guppy_garden::breeding_room::BreedingRoom,
        settings: crate::storage::ScreensaverSettings,
    ) {
        self.moscow_collection.start_fullscreen(book, settings, 0.);
    }

    pub(super) fn moscow_compressor_playing(&self) -> bool {
        self.moscow_collection.compressor_playing()
    }

    pub(super) fn show_moscow_aquarium(
        &mut self,
        ui: &mut egui::Ui,
        book: &guppy_garden::breeding_room::BreedingRoom,
        settings: &mut crate::storage::ScreensaverSettings,
        time: f32,
        history: &mut crate::navigation::History,
    ) -> (bool, bool) {
        self.moscow_collection
            .show_fullscreen(ui, book, settings, time, history)
    }
}

fn take_line(ui: &mut egui::Ui, strain: Strain) -> Option<BreederChoice> {
    breeder_buttons(ui, strain, false)
}

fn breeder_buttons(ui: &mut egui::Ui, strain: Strain, show_name: bool) -> Option<BreederChoice> {
    ui.horizontal_wrapped(|ui| {
        let mut choice = None;
        for (sex, action) in [(Sex::Dam, tr("Взять самку")), (Sex::Sire, tr("Взять самца"))] {
            let label = if show_name {
                format!("{action} · {}", strain.label()).into()
            } else {
                std::borrow::Cow::Borrowed(action)
            };
            if ui.button(label.as_ref()).clicked() {
                choice = Some((strain, sex));
            }
        }
        choice
    }).inner
}

fn pedigrees(ui: &mut egui::Ui, controls: &mut egui::Ui, page: &mut GuidePage) -> Option<BreederChoice> {
    use pedigrees::CASES;
    controls.label(tr("История"));
    panels::picker(controls, "pedigree", &mut page.case, CASES.len(), |i| tr(CASES[i].study.label()));
    let case = &CASES[page.case];
    ui.heading(tr(case.study.label()));
    for &observation in case.observations {
        ui.add_space(4.);
        ui.label(tr(observation));
    }
    ui.weak(tr(case.source));
    if case.study == Study::MoscowCross {
        use guppy_garden::localization::pick;
        ui.horizontal_wrapped(|ui| {
            for (second, title) in [(337, pick("Красная пара", "Red pair")), (524, pick("Подбор родителей", "Choosing parents")), (589, tr("Чёрная московская")), (613, tr("Получёрная белая")), (953, pick("Ожидание потомства", "Awaiting the brood"))] {
                crate::media::clip(ui, "WHAE2P4s5Yo", second, &format!("{title} · {}:{:02}", second / 60, second % 60), title);
            }
        });
    }
    if let Some(album) = case.album
        && ui.button(tr("Открыть снимки и схемы")).clicked()
    {
        page.gallery.open(album, 0);
        page.topic = Topic::Photos;
    }
    let mut chosen = None;
    if !case.stocks.is_empty() {
        ui.separator();
        ui.strong(tr("Производители для игрового скрещивания"));
        for &stock in case.stocks {
            chosen = breeder_buttons(ui, stock, true).or(chosen);
        }
    }
    if case.study == Study::SilverCross {
        ui.add_space(4.);
        ui.label(tr("Ещё два фона из таблицы Сторожева"));
        for stock in [Strain::BackgroundGrey, Strain::BackgroundClear] {
            chosen = breeder_buttons(ui, stock, true).or(chosen);
        }
        crate::appearance::collapsing_wrapped(ui, tr("Открыть таблицу 1 Сторожева"), |ui| {
                let table = crate::aquarium::texture(
                    ui.painter(),
                    "guppy-background-table",
                    include_bytes!("../docs/guppy-background-table.png"),
                );
                ui.add(image_crop(
                    &table,
                    [0, 0, 540, 720],
                    vec2(ui.available_width().min(540.), 720.),
                ));
            });
    }
    chosen
}

fn image_crop(
    texture: &TextureHandle,
    [x, y, w, h]: [u16; 4],
    limit: Vec2,
) -> egui::Image<'static> {
    let [tw, th] = texture.size().map(|v| v as f32);
    let (x, y) = (f32::from(x), f32::from(y));
    let size = vec2(f32::from(w), f32::from(h));
    let scale = (limit.x / size.x).min(limit.y / size.y).max(0.);
    let uv = egui::Rect::from_min_max(
        pos2((x + 0.5) / tw, (y + 0.5) / th),
        pos2((x + size.x - 0.5) / tw, (y + size.y - 0.5) / th),
    );
    egui::Image::new((texture.id(), size * scale)).uv(uv)
}

fn standard_picker(ui: &mut egui::Ui, id: &str, selected: &mut usize) {
    ui.label(tr("Выставочный класс"));
    crate::navigation::pager(ui, selected, STANDARDS.len(), |ui, selected| {
        egui::ComboBox::from_id_salt(id)
            .width(ui.available_width().clamp(120., 260.))
            .height(440.)
            .selected_text(format!(
                "{}. {}",
                *selected + 1,
                tr(STANDARDS[*selected].name)
            ))
            .show_ui(ui, |ui| {
                for (i, form) in STANDARDS.iter().enumerate() {
                    ui.selectable_value(selected, i, format!("{}. {}", i + 1, tr(form.name)));
                }
            })
            .response
            .on_hover_text(standard_hint(STANDARDS[*selected].form));
    });
}

fn edge_name(edge: i8) -> &'static str {
    match edge {
        -1 => tr("вогнутая"),
        0 => tr("прямая"),
        1 => tr("выпуклая"),
        _ => tr("не определена"),
    }
}

fn outline_and_reference(ui: &mut egui::Ui, index: usize) {
    let form = &STANDARDS[index];
    let sheet = crate::aquarium::texture(
        ui.painter(),
        "guppy-standards-2007",
        include_bytes!("../docs/guppy-tail-standards.png"),
    );
    let n = index as u16;
    let outline = [(n % 3) * 300, (n / 3) * 243 + 28, 300, 210];
    let describe = |ui: &mut egui::Ui| {
        ui.strong(tr(form.name));
        ui.label(guppy_garden::localized_format!(
            "Длина корпуса в описании стандарта · {} мм",
            "Body length in the standard's description · {} mm",
            form.form.show_body_mm()
        ));
        ui.label(guppy_garden::localized_format!(
            "Хвост в долях корпуса · {}",
            "Tail relative to body length · {}",
            form.length.description("%")
        ));
        if let Some(opening) = form.opening {
            ui.label(guppy_garden::localized_format!(
                "Раскрытие · {}",
                "Opening · {}",
                opening.description("°")
            ));
        }
        if let Some(edge) = form.edge {
            ui.label(guppy_garden::localized_format!(
                "Задняя кромка · {}",
                "Rear edge · {}",
                edge_name(edge)
            ));
        }
        ui.label(tr(form.silhouette));
        if index != 0 {
            ui.label(tr(
                "Ориентир для конца спинного плавника — первая треть хвоста.",
            ));
        }
    };
    if ui.available_width() >= 625. {
        ui.columns(2, |cols| {
            let width = cols[0].available_width().min(360.);
            cols[0].add(image_crop(&sheet, outline, vec2(width, 220.)));
            describe(&mut cols[1]);
        });
    } else {
        ui.add(image_crop(
            &sheet,
            outline,
            vec2(ui.available_width().min(300.), 170.),
        ));
        describe(ui);
    }
    ui.weak(guppy_garden::localized_format!("«Стандарты разведения высокопородистых гуппи в Российской Федерации», 2007. Строка {} и оригинальный контур.", "Standards for Breeding Fancy Guppies in the Russian Federation, 2007. Row {} and original outline.", index + 1));
}

fn mm(value: f32) -> String {
    let number = format!("{value:.1}");
    if guppy_garden::localization::language() == guppy_garden::localization::Language::English {
        format!("{number} mm")
    } else {
        format!("{} мм", number.replace('.', ","))
    }
}

fn measured_traits(ui: &mut egui::Ui, form: &Standard, look: Appearance, body_mm: f32) {
    if let Some(length_mm) = standards::tail_mm(body_mm, look.tail_length) {
        ui.label(guppy_garden::localized_format!(
            "Корпус рыбы · {}. В описании стандарта {} мм.",
            "Fish body length · {}. The standard's description lists {} mm.",
            mm(body_mm),
            form.form.show_body_mm()
        ));
        ui.label(guppy_garden::localized_format!(
            "Длина хвоста · {} ({}% корпуса) · {}",
            "Tail length · {} ({}% of body length) · {}",
            mm(length_mm),
            look.tail_length,
            form.length_reading(look.tail_length).label()
        ));
        ui.weak(guppy_garden::localized_format!(
            "Ориентиры при таком корпусе · {}",
            "Targets at this body length · {}",
            form.length
                .format_values(|percent| { mm(body_mm * f32::from(percent) / 100.) })
        ));
    } else {
        ui.label(guppy_garden::localized_format!(
            "Длина хвоста · {}% корпуса · {}",
            "Tail length · {}% of body length · {}",
            look.tail_length,
            form.length_reading(look.tail_length).label()
        ));
    }
    ui.weak(form.length.description("%"));
    if let Some(rule) = form.opening {
        ui.label(guppy_garden::localized_format!(
            "Раскрытие · {}° · {}",
            "Opening · {}° · {}",
            look.tail_angle,
            form.opening_reading(look.tail_angle).label()
        ));
        ui.weak(rule.description("°"));
    } else {
        ui.label(guppy_garden::localized_format!("Раскрытие хвоста рыбы · {}°. Числовой порог общего раскрытия для этого класса не указан.", "Tail opening · {}°. This class has no specified numeric opening limit.", look.tail_angle));
    }
    if let Some(edge) = form.edge {
        ui.label(guppy_garden::localized_format!(
            "Задняя кромка · {} · {}",
            "Rear edge · {} · {}",
            edge_name(look.tail_edge),
            form.edge_reading(look.tail_edge).label()
        ));
        ui.weak(guppy_garden::localized_format!(
            "Кромка эталона · {}",
            "Reference edge · {}",
            edge_name(edge)
        ));
    } else {
        ui.label(guppy_garden::localized_format!(
            "Задняя кромка рыбы · {}. В этой строке стандарта приведён общий силуэт хвоста.",
            "Fish rear edge · {}. This row describes the overall tail shape.",
            edge_name(look.tail_edge)
        ));
    }
}

pub(super) fn standard_inspector(
    ui: &mut egui::Ui,
    look: Appearance,
    body_mm: f32,
    dorsal_tip_pct: i16,
) {
    let observed = standard_row(look.tail_form);
    let key = ui.id().with("specimen-standard");
    let mut selected = ui.data(|d| d.get_temp::<usize>(key)).unwrap_or(observed);
    let previous = selected;
    standard_picker(ui, "specimen-reference", &mut selected);
    if previous != selected {
        ui.data_mut(|d| d.insert_temp(key, selected));
    }
    standard_comparison_with_tip(ui, STANDARDS[selected].form, look, body_mm, Some(dorsal_tip_pct));
    ui.add_space(5.);
    outline_and_reference(ui, selected);
    ui.weak(pick(
        "Форма спинного плавника описана словами и показана на схеме. В этой редакции балльная шкала вынесена в отдельный документ.",
        "The standard describes and illustrates the dorsal-fin shape. This edition lists the scoring scale in a separate document.",
    ));
}
