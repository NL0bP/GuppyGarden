use super::*;
use guppy_garden::{lineage::Appearance, localization::pick};

impl LineSession {
    pub(super) fn maternal_observation(&mut self, ui: &mut Ui, id: FishId, time: f32) {
        let Some(female) = self.book.fish(id).filter(|f| f.sex == Sex::Dam) else {
            return;
        };
        egui::CollapsingHeader::new(pick("Наблюдение перед родами", "Before birth"))
            .id_salt(("maternal-observation", id))
            .show(ui, |ui| {
                let recorded = self.shown_brood
                    .filter(|&i| self.book.broods.get(i).is_some_and(|b| b.dam == id))
                    .or_else(|| self.book.broods.iter().rposition(|b| b.dam == id));
                let mut open_brood = false;
                crate::appearance::control_row(ui, |ui| {
                    ui.strong(self.book.name(id));
                    if let Some(i) = recorded {
                        open_brood = ui.button(guppy_garden::localized_format!(
                            "Открыть выводок №{}", "Open brood #{}", i + 1
                        )).clicked();
                    } else {
                        small(ui, pick("В журнале у этой самки пока нет выводков.", "This female has no recorded broods yet."));
                    }
                });
                if let Some(i) = recorded {
                    let brood = &self.book.broods[i];
                    small(ui, &self.parent_record(brood));
                    if open_brood {
                        if brood.family != self.book.active {
                            let family = brood.family;
                            if self.book.activate(family).is_err() { return; }
                            self.change_family();
                        }
                        self.birth_player.stop();
                        self.focus = None;
                        self.shown_brood = Some(i);
                        self.tab = Tab::Brood;
                        return;
                    }
                }
                small(ui, pick(
                    "Сравните брюшко и пятно непосредственно перед анальным плавником. Шкала в игровых неделях показывает возможные изменения у этой самки.",
                    "Compare the belly and the spot just ahead of the anal fin. The scale in game weeks shows how this female could change.",
                ));
                ui.add(egui::Slider::new(&mut self.maternal_week, 0..=4)
                    .text(pick("Неделя наблюдения", "Observation week")));
                let look = female.look();
                let second = guppy_garden::localized_format!("Неделя {}", "Week {}", self.maternal_week);
                let panels = [
                    (0, pick("Начало наблюдения", "First observation")),
                    (self.maternal_week, second.as_str()),
                ];
                if ui.available_width() >= 530. {
                    ui.columns(2, |columns| {
                        for (column, (week, title)) in columns.iter_mut().zip(panels) {
                            portrait(column, look, week, title, time);
                        }
                    });
                } else {
                    for (week, title) in panels {
                        portrait(ui, look, week, title, time);
                    }
                }
                small(ui, pick(
                    "Тёмное пятно бывает и у самок, которые не ждут мальков. Следите за изменением всего контура брюшка. У светлой рыбы пятно может быть слабее.",
                    "A female can have a dark spot even when she is not carrying fry. Follow the belly outline over time. The spot can be faint on a light-bodied fish.",
                ));
            });
    }
}

fn portrait(ui: &mut Ui, look: Appearance, week: u8, title: &str, time: f32) {
    ui.label(title);
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(
        vec2(width, (width * 0.32).clamp(80., 158.)),
        egui::Sense::hover(),
    );
    if ui.is_rect_visible(rect) {
        let p = ui.painter_at(rect);
        aquarium::observation_water(&p, rect, time);
        let size = fish_art::line_portrait_limit(Sex::Dam, look, rect.size()) * 0.90;
        fish_art::maternal_portrait(&p, look, rect.center(), size, time * 0.38, week as f32);
    }
}
