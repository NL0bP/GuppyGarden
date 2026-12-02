use crate::{aquarium, egui, fish_art::DietPortraits, small};
use egui::{Ui, vec2};
use guppy_garden::{localization::pick, localized_format};

// Relative pigment in this teaching model. One simulated week moves one step
// towards the level supported by the current ration, including after a switch.
const RICH: u8 = 12;
const START: u8 = RICH / 2;

#[derive(Clone, Copy, PartialEq)]
enum Ration {
    Low,
    High,
}

impl Ration {
    fn feed_week(self, pigment: u8) -> u8 {
        match self {
            Self::Low => pigment.saturating_sub(1),
            Self::High => (pigment + 1).min(RICH),
        }
    }
}

pub(super) struct Trial {
    week: u32,
    rations: [Ration; 2],
    pigment: [u8; 2],
    portraits: DietPortraits,
}

impl Default for Trial {
    fn default() -> Self {
        Self {
            week: 0,
            rations: [Ration::Low, Ration::High],
            pigment: [START; 2],
            portraits: DietPortraits::default(),
        }
    }
}

pub(super) fn title() -> &'static str {
    pick(
        "Откуда берётся оранжевый цвет?",
        "Where does orange colour come from?",
    )
}

pub(super) fn description() -> &'static str {
    pick(
        "Один самец, два рациона. Сравните оранжевые пятна на его боку через несколько недель.",
        "One male, two diets. Compare the orange spots on his flank after several weeks.",
    )
}

impl Trial {
    pub(super) fn show(&mut self, ui: &mut Ui, time: f32) {
        ui.label(pick(
            "В обоих аквариумах показан один и тот же взрослый самец. Возраст, освещение и размер порций одинаковы. Выберите, сколько каротиноидов будет в каждом рационе.",
            "Both tanks show the same adult male at the same age, in the same light, with equal portions of food. Choose how much carotenoid pigment each diet supplies.",
        ));
        ui.horizontal_wrapped(|ui| {
            if ui.button(pick("Ещё неделя", "Advance one week")).clicked() {
                self.week = self.week.saturating_add(1);
                for (pigment, ration) in self.pigment.iter_mut().zip(self.rations) {
                    *pigment = ration.feed_week(*pigment);
                }
            }
            if ui.button(pick("С начала", "Start over")).clicked() {
                self.week = 0;
                self.pigment = [START; 2];
            }
            ui.strong(localized_format!("Неделя {}", "Week {}", self.week));
        });
        if ui.available_width() >= 520. {
            ui.columns(2, |columns| {
                self.tank(&mut columns[0], 0, time);
                self.tank(&mut columns[1], 1, time);
            });
        } else {
            self.tank(ui, 0, time);
            self.tank(ui, 1, time);
        }
        ui.label(match self.pigment[0].cmp(&self.pigment[1]) {
            std::cmp::Ordering::Equal => pick(
                "Оранжевые пятна в обоих аквариумах одинаково насыщены.",
                "The orange spots are equally intense in both tanks.",
            ),
            std::cmp::Ordering::Less => pick(
                "В аквариуме Б оранжевые пятна насыщеннее. Сравните крупное пятно за жаберной крышкой.",
                "The orange spots are more intense in tank B. Compare the large spot behind the gill cover.",
            ),
            std::cmp::Ordering::Greater => pick(
                "В аквариуме А оранжевые пятна насыщеннее. Сравните крупное пятно за жаберной крышкой.",
                "The orange spots are more intense in tank A. Compare the large spot behind the gill cover.",
            ),
        });
        ui.separator();
        ui.label(pick(
            "Гены влияют на расположение пятен. Их оранжевый оттенок складывается из каротиноидов, поступающих с пищей, и красных птеридинов, которые рыба вырабатывает сама.",
            "Genes influence where the spots form. Their orange colour combines carotenoids from food and red pteridines that the fish makes itself.",
        ));
        small(
            ui,
            pick(
                "Артемия, которую вы даёте щелчком по воде, тоже содержит каротиноиды. Их количество зависит от того, чем питались рачки. Каждый шаг в этом опыте моделирует неделю регулярного кормления.",
                "The brine shrimp you feed by clicking the water also contain carotenoids. How much they carry depends on what they ate. Each step in this experiment models a week of regular feeding.",
            ),
        );
    }

    fn tank(&mut self, ui: &mut Ui, index: usize, time: f32) {
        ui.group(|ui| {
            ui.strong(if index == 0 {
                pick("Аквариум А", "Tank A")
            } else {
                pick("Аквариум Б", "Tank B")
            });
            let width = ui.available_width();
            let size = vec2(width, (width * 0.43).clamp(88., 220.));
            let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
            let painter = ui.painter_at(rect);
            aquarium::water(&painter, rect, time);
            let amount = (u16::from(self.pigment[index]) * 255 / u16::from(RICH)) as u8;
            self.portraits.paint(&painter, rect, time, amount);
            crate::appearance::control_row(ui, |ui| {
                ui.label(pick("Каротиноиды в корме", "Dietary carotenoids"));
                ui.selectable_value(&mut self.rations[index], Ration::Low, pick("Мало", "Low"));
                ui.selectable_value(
                    &mut self.rations[index],
                    Ration::High,
                    pick("Много", "High"),
                );
            });
        });
    }
}
