use super::*;

impl LineSession {
    pub(super) fn birth_variation_transmission(&mut self, ui: &mut Ui, id: FishId) {
        egui::CollapsingHeader::new(pick("Передача потомству", "Transmission to offspring"))
            .id_salt(("birth-variation-transmission", id))
            .show(ui, |ui| {
                let Some(summary) = self.book.birth_variation_transmission(id) else {
                    return;
                };
                ui.label(guppy_garden::localized_format!(
                    "Шанс передать записанное значение · {}%",
                    "Chance of passing on the recorded value · {}%",
                    summary.chance_percent
                ));
                if summary.checked_offspring == 0 {
                    ui.weak(pick(
                        "Пока нет подходящих записей о прямых потомках.",
                        "No direct offspring with eligible records yet.",
                    ));
                } else {
                    ui.label(guppy_garden::localized_format!(
                        "Унаследовали · {} из {}",
                        "Inherited · {} of {}",
                        summary.inherited_offspring,
                        summary.checked_offspring
                    ));
                }
                small(
                    ui,
                    pick(
                        "Учитываются прямые потомки из выводков с записью изменений при рождении, где эта рыба — подтверждённый родитель. Сравнение берёт унаследованное значение до собственных изменений потомка. Облик зависит от сочетания копий.",
                        "This counts direct offspring from broods with birth-change records where this fish is a confirmed parent. The count uses the inherited value before each offspring's own changes at birth. Appearance depends on the combination of copies.",
                    ),
                );
                if summary.inherited_offspring > 0 {
                    egui::CollapsingHeader::new(pick("Кто унаследовал", "Who inherited it"))
                        .id_salt(("birth-variation-recipients", id))
                        .show(ui, |ui| self.birth_variation_recipients(ui, id));
                }
                egui::CollapsingHeader::new(pick(
                    "Прогноз для текущей пары",
                    "Current pair forecast",
                ))
                .id_salt(("birth-variation-pair-forecast", id))
                .show(ui, |ui| self.birth_variation_pair_forecast(ui, id));
            });
    }

    fn birth_variation_pair_forecast(&mut self, ui: &mut Ui, id: FishId) {
        let Some(forecast) = self.book.birth_variation_pair_forecast(id) else {
            ui.weak(pick(
                "Для прогноза нужен один известный отец.",
                "The forecast requires one known sire.",
            ));
            return;
        };
        ui.label(guppy_garden::localized_format!(
            "Мать · {}",
            "Mother · {}",
            self.book.name(forecast.dam)
        ));
        ui.label(guppy_garden::localized_format!(
            "Отец · {}",
            "Father · {}",
            self.book.name(forecast.sire)
        ));
        small(
            ui,
            pick(
                "Копии записанного варианта у каждого малька до новых изменений.",
                "Copies of the recorded variant per fry, before any new changes.",
            ),
        );
        let [zero, one, two] = forecast.copy_percent;
        ui.horizontal_wrapped(|ui| {
            ui.label(guppy_garden::localized_format!(
                "0 копий · {zero}%",
                "0 copies · {zero}%"
            ));
            ui.label(guppy_garden::localized_format!(
                "1 копия · {one}%",
                "1 copy · {one}%"
            ));
            ui.label(guppy_garden::localized_format!(
                "2 копии · {two}%",
                "2 copies · {two}%"
            ));
        });
        let Some(observation) = self.book.birth_variation_pair_observation(id) else {
            ui.weak(pick(
                "У этой пары пока нет выводка с записью для сравнения.",
                "This pair has no recorded brood to compare yet.",
            ));
            return;
        };
        let [zero, one, two] = observation.copy_counts;
        let total = zero + one + two;
        ui.strong(guppy_garden::localized_format!(
            "Фактически в выводке №{} · всего {total}",
            "Observed in brood #{} · {total} fry",
            observation.brood_index + 1
        ));
        ui.horizontal_wrapped(|ui| {
            ui.label(guppy_garden::localized_format!(
                "0 копий · {zero}",
                "0 copies · {zero}"
            ));
            ui.label(guppy_garden::localized_format!(
                "1 копия · {one}",
                "1 copy · {one}"
            ));
            ui.label(guppy_garden::localized_format!(
                "2 копии · {two}",
                "2 copies · {two}"
            ));
        });
        let count = observation.current_two_copy_ids.len();
        if count == 0 {
            ui.weak(pick(
                "Сейчас ни у одного малька в этом выводке нет двух копий.",
                "No fry in this brood currently have two copies.",
            ));
            return;
        }
        egui::CollapsingHeader::new(guppy_garden::localized_format!(
            "Мальки с двумя копиями сейчас · {count}",
            "Fry with two copies now · {count}"
        ))
        .id_salt((
            "birth-variation-brood-two-copies",
            id,
            observation.brood_index,
        ))
        .show(ui, |ui| {
            small(
                ui,
                pick(
                    "В списке учтены изменения при рождении.",
                    "This list reflects each fry’s genome after birth changes.",
                ),
            );
            ui.horizontal_wrapped(|ui| {
                for fry in observation.current_two_copy_ids {
                    if ui.button(self.book.name(fry)).clicked() {
                        self.open_variant_offspring(id, fry);
                    }
                }
            });
        });
    }

    fn birth_variation_recipients(&mut self, ui: &mut Ui, id: FishId) {
        let filter_id = ui.make_persistent_id(("birth-variation-two-copies", id));
        let mut two_copies_only = ui.data(|data| data.get_temp::<bool>(filter_id).unwrap_or(false));
        if ui
            .checkbox(
                &mut two_copies_only,
                pick("Только с двумя копиями", "Two copies only"),
            )
            .changed()
        {
            ui.data_mut(|data| data.insert_temp(filter_id, two_copies_only));
        }
        small(
            ui,
            pick(
                "С двумя копиями рыба всегда передаёт это значение до новых изменений у потомка.",
                "With two copies, the fish always passes on this value before any new changes in its offspring.",
            ),
        );
        let mut previous_brood = None;
        for recipient in self
            .book
            .birth_variation_recipients(id)
            .into_iter()
            .filter(|recipient| !two_copies_only || recipient.current_value_copies == 2)
        {
            if self.book.is_culled(recipient.id) {
                continue;
            }
            let index = recipient.brood_index;
            if previous_brood != Some(index) {
                let heading = match self
                    .book
                    .broods
                    .get(index)
                    .and_then(|brood| self.book.families.get(brood.family))
                {
                    Some(family) => guppy_garden::localized_format!(
                        "Семья «{}» · выводок №{}",
                        "Family “{}” · brood #{}",
                        family.display_name(),
                        index + 1
                    ),
                    None => guppy_garden::localized_format!("Выводок №{}", "Brood #{}", index + 1),
                };
                ui.strong(heading);
                previous_brood = Some(index);
            }
            ui.horizontal_wrapped(|ui| {
                if ui.button(self.book.name(recipient.id)).clicked() {
                    self.open_variant_offspring(id, recipient.id);
                }
                small(
                    ui,
                    &guppy_garden::localized_format!(
                        "Копий сейчас · {}",
                        "Current copies · {}",
                        recipient.current_value_copies
                    ),
                );
                if !recipient.same_copy_retained {
                    small(
                        ui,
                        pick("Полученная копия изменилась", "The inherited copy changed"),
                    );
                }
            });
        }
        if previous_brood.is_none() {
            ui.weak(if two_copies_only {
                pick(
                    "Пока ни у одного получателя нет двух копий.",
                    "No recipients currently have two copies.",
                )
            } else {
                pick("В выводках не осталось получателей этого варианта.", "No recipients of this variant remain in the broods.")
            });
        }
    }
}
