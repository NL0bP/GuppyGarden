use super::*;
use fish_art::BroodAge;
use guppy_garden::lineage::{Appearance, MALINKA};
use guppy_garden::localization::pick;
#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests;

#[derive(Default)]
pub(super) struct BroodView {
    pub age: BroodAge,
    pub marked_only: bool,
    pub variation_only: bool,
    pub birth_variation_only: bool,
    pub inspection_sex: Option<Sex>,
    pub cull_confirmation: bool,
}

impl BroodView {
    pub(super) fn filters_variation(&self) -> bool {
        self.age.is_adult() && self.variation_only
    }
}

#[derive(Default)]
pub(super) struct BroodViews {
    views: std::collections::HashMap<usize, BroodView>,
    pub(super) inspection: Option<(Tab, usize, FishId)>,
}

impl BroodViews {
    pub(super) fn age(&self, index: usize) -> BroodAge {
        self.views.get(&index).map(|view| view.age).unwrap_or_default()
    }

    pub(super) fn view_mut(&mut self, index: usize) -> &mut BroodView {
        self.views.entry(index).or_default()
    }
}

pub(super) fn age_caption(age: BroodAge) -> String {
    match age {
        BroodAge::NEWBORN => pick("Новорождённые", "Newborns").into(),
        BroodAge::ADULT => pick("Взрослые", "Adults").into(),
        _ => {
            guppy_garden::localized_format!("Молодь · неделя {}", "Juveniles · week {}", age.week())
        }
    }
}

pub(super) fn sex_label(age: BroodAge, sex: Sex) -> &'static str {
    if age.sex_visible() {
        sex.label()
    } else {
        pick("Пол пока не виден", "Sex not yet visible")
    }
}

pub(super) fn stage_notes(age: BroodAge, look: Appearance) -> &'static str {
    match age.week() {
        0 => pick(
            "У малька крупный глаз, полупрозрачный хвост и короткие плавники.",
            "The fry has a large eye, a translucent tail and short fins.",
        ),
        1..=4 => pick(
            "Корпус удлиняется. На хвосте ещё нет взрослого рисунка.",
            "The body is growing longer. The adult tail pattern has yet to appear.",
        ),
        5..=8 if look.ornaments & MALINKA != 0 => pick(
            "На хвосте начинают проступать малиновые точки. Сдвиньте ползунок, чтобы проследить их окраску.",
            "Faint raspberry spots are appearing on the tail. Move the slider to follow their color.",
        ),
        9.. if look.ornaments & MALINKA != 0 => pick(
            "Малиновые точки на хвосте становятся ярче и отчётливее.",
            "The raspberry spots on the tail grow brighter and more distinct.",
        ),
        _ => pick(
            "Плавники растут, а окраска и рисунок этой рыбы постепенно проявляются.",
            "The fins are growing and this fish’s colors and markings are developing.",
        ),
    }
}

impl LineSession {
    pub(super) fn growth_controls(&mut self, ui: &mut Ui, index: usize) -> BroodAge {
        let age = &mut self.growth_views.view_mut(index).age;
        crate::appearance::control_row(ui, |ui| {
            ui.strong(pick("Возраст выводка", "Brood age"));
            let mut week = age.week();
            let response = ui.add(egui::Slider::new(&mut week, 0..=BroodAge::ADULT.week()).show_value(false));
            if response.changed() {
                *age = BroodAge::at_week(week);
            }
            response.on_hover_text(pick(
                "Игровая шкала роста одной и той же рыбы. Сроки созревания гуппи различаются.",
                "An illustrative growth timeline for the same fish. Guppies vary in when they mature.",
            ));
            if *age != BroodAge::NEWBORN && !age.is_adult() {
                small(ui, &guppy_garden::localized_format!("Неделя {}", "Week {}", age.week()));
            }
        });
        ui.horizontal_wrapped(|ui| {
            for (stage, label) in [
                (BroodAge::NEWBORN, pick("Новорождённые", "Newborns")),
                (BroodAge::JUVENILE, pick("Молодь", "Juveniles")),
                (BroodAge::ADULT, pick("Взрослые", "Adults")),
            ] {
                let selected = if stage == BroodAge::JUVENILE {
                    *age != BroodAge::NEWBORN && !age.is_adult()
                } else {
                    *age == stage
                };
                if ui.selectable_label(selected, label).clicked() {
                    *age = stage;
                }
            }
        });
        crate::media::fish_keeping_tips::growth_reference(ui);
        *age
    }

    pub(super) fn growth_mark(&mut self, ui: &mut Ui, id: FishId, mut marked: bool) {
        if ui
            .checkbox(&mut marked, pick("Метка", "Mark"))
            .on_hover_text(pick(
                "Отметить эту особь, чтобы найти её в том же выводке на любом этапе роста.",
                "Mark this individual to find it again in the same brood at any age.",
            ))
            .changed()
        {
            self.book.set_marked(id, marked);
            self.store();
        }
    }
}

pub(super) fn underbelly(ui: &mut Ui, age: BroodAge, sex: Sex, look: Appearance, t: f32) {
    ui.strong(pick(
        "Анальный плавник · вид сбоку",
        "Anal fin · side detail",
    ));
    let width = ui.available_width().min(350.);
    let (rect, _) = ui.allocate_exact_size(
        vec2(width, (width * 0.38).clamp(78., 126.)),
        egui::Sense::hover(),
    );
    let painter = ui.painter_at(rect);
    aquarium::preview_water(&painter, rect);
    fish_art::underbelly(&painter, sex, look, rect, t, age);
    ui.label(if !age.sex_visible() {
        pick("У мальков обоих полов плавник короткий. Пол по его форме пока трудно различить.",
             "Young fry of both sexes have a short anal fin. Its shape does not yet clearly indicate sex.")
    } else if sex == Sex::Sire {
        pick("У самца средние лучи удлиняются и образуют узкий, направленный назад гоноподий.",
             "In a male the central rays lengthen into a narrow, backward-pointing gonopodium.")
    } else {
        pick("У самки лучи расходятся веером и поддерживают широкую перепонку анального плавника.",
             "In a female the rays fan out and support the broad membrane of the anal fin.")
    });
}
