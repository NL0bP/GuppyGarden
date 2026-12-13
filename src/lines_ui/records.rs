use super::*;
use guppy_garden::breeding_room::BirthVariation;
use guppy_garden::lineage::{Appearance, CARPET, MACULATUS, MALINKA, PEARL, VAR};
use guppy_garden::localization::{pick, text as tr};

mod advice;
pub(super) mod background_sources;
mod birth_comparison;
mod birth_transmission;
#[cfg(test)]
mod tests;

#[derive(Default)]
pub(super) struct InspectionPlayback {
    elapsed: f32,
    started_at: f32,
    paused: bool,
}

impl InspectionPlayback {
    fn time(&self, now: f32) -> f32 {
        if self.paused {
            self.elapsed
        } else {
            self.elapsed + (now - self.started_at)
        }
    }

    fn toggle(&mut self, now: f32) {
        self.elapsed = self.time(now);
        self.started_at = now;
        self.paused = !self.paused;
    }
}

pub(super) fn strain_options(ui: &mut Ui, selected: &mut Strain) {
    for (video, heading) in [(true, tr("По видео")), (false, tr("Коллекция линий"))] {
        if !video {
            ui.separator();
        }
        let header = ui.strong(heading);
        if video {
            header.on_hover_text(tr(
                "Окраска и форма взяты с видео. Наследование этих признаков смоделировано для игры.",
            ));
        }
        for &strain in Strain::ALL.iter().filter(|s| s.is_video_line() == video) {
            ui.selectable_value(selected, strain, strain.label());
        }
    }
}

impl LineSession {
    pub(super) fn parent_record(&self, brood: &Litter) -> String {
        let mother = self.book.name(brood.dam);
        let father = match brood.father {
            Parentage::Known(id) => self.book.name(id),
            Parentage::Candidates([a, b]) => guppy_garden::localized_format!(
                "один из двух · {} / {}",
                "one of two · {} / {}",
                self.book.name(a),
                self.book.name(b)
            ),
            Parentage::Unrecorded => tr("отец неизвестен").into(),
        };
        let mode = if brood.stored {
            tr(" · повторный помёт")
        } else {
            ""
        };
        format!("{mother} × {father}{mode}")
    }

    pub(super) fn litter(&mut self, ui: &mut Ui, index: usize, t: f32) {
        self.growth_views.inspection = None;
        let brood = self.book.broods[index].clone();
        let remaining = brood.remaining_count();
        let age = self.growth_views.age(index);
        let daughters = brood
            .remaining_ids()
            .filter(|&id| self.book.fish(id).unwrap().sex == Sex::Dam)
            .count();
        let sons = remaining - daughters;
        crate::appearance::control_row(ui, |ui| {
            ui.label(
                RichText::new(guppy_garden::localized_format!(
                    "Выводок №{}",
                    "Brood #{}",
                    index + 1
                ))
                .size(21.)
                .strong(),
            );
            let count = if age.sex_visible() {
                guppy_garden::localized_format!(
                    "Всего {} · Самок {daughters} · Самцов {sons}",
                    "Total {} · Females {daughters} · Males {sons}",
                    remaining
                )
            } else {
                guppy_garden::localized_format!("Всего мальков · {remaining}", "Total fry · {remaining}")
            };
            small(ui, &count);
            if !matches!(self.tab, Tab::Brood | Tab::PairBrood)
                && ui.button(tr("Весь выводок")).clicked()
            {
                self.shown_brood = Some(index);
                self.tab = Tab::Brood;
            }
            if ui.button(tr("Повторить рождение")).clicked() {
                self.birth_player.play([BirthScene::lines(&self.book, index)]);
            }
            if self.tab != Tab::Tank {
                self.brood_aquarium_button(ui, index, t);
            }
            if self.tab != Tab::Journal && ui
                .button(tr("Таблица для выводка"))
                .on_hover_text(tr("Решётка Пеннета и фактическое потомство этих родителей"))
                .clicked()
            {
                self.open_brood_prediction(index);
            }
            ui.checkbox(&mut self.compact, tr("Компактно"));
        });
        if self.tab != Tab::Tank {
            let width = ui.available_width();
            self.birth_player.show(ui, vec2(width, (width * 0.225).clamp(152., 265.)), t);
        }
        if self.tab != Tab::Journal {
            ui.label(self.parent_record(&brood));
        }
        if remaining == 0 {
            ui.weak(pick("В этом выводке не осталось рыб.", "No fish remain in this brood."));
            return;
        }
        let age = self.growth_controls(ui, index);
        if age.is_adult() {
            crate::help::Tip::Brood.show_with(ui, |ui| {
                ui.separator();
                ui.strong(guppy_garden::localized_format!(
                    "В выводке №{}", "In brood #{}", index + 1
                ));
                if remaining != usize::from(brood.count) {
                    small(ui, pick("На момент рождения", "At birth"));
                }
                advice::brood(ui, &self.book, &brood);
            });
        } else {
            small(ui, pick("Для отбора в пару откройте стадию «Взрослые».", "Choose Adults to select fish for the breeding pair."));
        }
        let mut marked = 0;
        let mut removable = 0;
        let mut variations = 0;
        let mut birth_variations = 0;
        let mut cards = Vec::with_capacity(remaining);
        for id in brood.remaining_ids() {
            let fish = self.book.fish(id).unwrap();
            let look = age.is_adult().then(|| fish.look());
            let has_variation = look.is_some_and(Appearance::has_visible_variation);
            let has_birth_variation = self.book.birth_variation(id).is_some();
            marked += usize::from(fish.marked);
            removable += usize::from(fish.marked && !fish.kept);
            variations += usize::from(has_variation);
            birth_variations += usize::from(has_birth_variation);
            cards.push((id, fish, look, has_variation, has_birth_variation));
        }
        let view = self.growth_views.view_mut(index);
        let show_cull = self.tab == Tab::Journal && marked != 0;
        crate::appearance::control_row(ui, |ui| {
            if marked == 0 {
                view.marked_only = false;
            } else {
                ui.checkbox(&mut view.marked_only, guppy_garden::localized_format!(
                    "Только отмеченные · {marked}", "Marked only · {marked}"
                ));
            }
            if age.is_adult() {
                ui.checkbox(
                    &mut view.variation_only,
                    format!("{} · {variations}", pick("Только с особенностями", "Variations only")),
                );
            }
            if brood.records_birth_variations() {
                ui.checkbox(
                    &mut view.birth_variation_only,
                    guppy_garden::localized_format!(
                        "Только новые изменения · {birth_variations}",
                        "New changes only · {birth_variations}"
                    ),
                )
                .on_hover_text(pick(
                    "При обычном скрещивании шанс нового изменения — 2% на малька. Сравнивайте особенности на стадии «Взрослые».",
                    "In ordinary crosses, each fry has a 2% chance of a new change. Choose Adults to compare visible traits.",
                ));
            } else if self.tab == Tab::Journal {
                small(ui, pick(
                    "Для этого выводка нет записи изменений при рождении.",
                    "Changes at birth were not recorded for this brood.",
                ));
            }
            if show_cull && ui.add_enabled(removable != 0, egui::Button::new(
                guppy_garden::localized_format!(
                    "Удалить отмеченных · {removable}", "Remove marked · {removable}"
                )
            )).on_disabled_hover_text(pick(
                "Все отмеченные рыбы уже отобраны в пары.",
                "All marked fish have already been kept for breeding.",
            )).clicked() {
                view.cull_confirmation = true;
            }
        });
        let marked_only = view.marked_only;
        let variation_only = view.filters_variation();
        let birth_variation_only = brood.records_birth_variations() && view.birth_variation_only;
        if show_cull && view.cull_confirmation && self.confirm_culling(ui, index, removable) {
            return;
        }
        cards.retain(|(_, fish, _, has_variation, has_birth_variation)| {
            (!marked_only || fish.marked) && (!variation_only || *has_variation)
                && (!birth_variation_only || *has_birth_variation)
        });
        self.roe_export(ui, index, marked);
        if cards.is_empty() {
            ui.weak(if birth_variation_only && (marked_only || variation_only) {
                pick(
                    "Ни одна рыба с новым изменением не подходит под выбранные фильтры.",
                    "No fish with a new change match the selected filters.",
                )
            } else if birth_variation_only {
                pick(
                    "В этом выводке нет записанных изменений при рождении.",
                    "This brood has no recorded changes at birth.",
                )
            } else if marked_only && variation_only {
                pick(
                    "Среди отмеченных рыб нет рыб с особенностями.",
                    "None of the marked fish have visible variations.",
                )
            } else {
                pick(
                    "В этом выводке нет рыб с видимыми особенностями.",
                    "This brood has no fish with visible variations.",
                )
            });
            return;
        }
        let width = ui.available_width();
        let card_width = if self.compact { 142. } else { 235. };
        let columns = ((width / card_width) as usize).clamp(1, remaining);
        let fill_rows = self.tab == Tab::Journal;
        let row_count = cards.len().div_ceil(columns);
        let mut start = 0;
        for row_index in 0..row_count {
            let count = if fill_rows {
                cards.len() / row_count + usize::from(row_index < cards.len() % row_count)
            } else {
                (cards.len() - start).min(columns)
            };
            let row = &cards[start..start + count];
            start += count;
            ui.columns(if fill_rows { count } else { columns }, |cols| {
                for (ui, &(id, fish, look, has_variation, has_birth_variation)) in
                    cols.iter_mut().zip(row)
                {
                    let look = look.unwrap_or_else(|| fish.look());
                    egui::Frame::new()
                        .fill(ui.visuals().window_fill())
                        .stroke(if fish.marked { egui::Stroke::new(1_f32, crate::appearance::accent(ui)) } else { egui::Stroke::NONE })
                        .corner_radius(7)
                        .inner_margin(7)
                        .show(ui, |ui| {
                            let w = ui.available_width();
                            let height = if self.compact { 65. } else { 106. };
                            let (rect, response) =
                                ui.allocate_exact_size(vec2(w, height), egui::Sense::click());
                            if ui.is_rect_visible(rect) {
                                let painter = ui.painter_at(rect);
                                aquarium::preview_water(&painter, rect);
                                fish_art::line_portrait_at_age(
                                    &painter,
                                    fish.sex,
                                    look,
                                    rect.center(),
                                    (w * 0.48).min(height),
                                    t + id as f32 * 0.43,
                                    age,
                                );
                            }
                            let portrait_clicked = response.on_hover_text(tr("Рассмотреть рыбу")).clicked();
                            let name_clicked = ui.horizontal_wrapped(|ui| {
                                let clicked = ui.small_button(self.book.name(id)).clicked();
                                small(ui, growth::sex_label(age, fish.sex));
                                clicked
                            }).inner;
                            if portrait_clicked || name_clicked {
                                self.focus = Some(id);
                                self.growth_views.inspection = Some((self.tab, index, id));
                            }
                            small(
                                ui,
                                &if !age.is_adult() {
                                    let mm = age.appearance(look).body_length_mm;
                                    guppy_garden::localized_format!("Корпус · {mm} мм", "Body · {mm} mm")
                                } else if self.compact {
                                    guppy_garden::localized_format!(
                                        "{} мм · {}°",
                                        "{} mm · {}°",
                                        look.body_length_mm,
                                        look.tail_angle
                                    )
                                } else {
                                    guppy_garden::localized_format!(
                                        "{} · {}° · {} мм",
                                        "{} · {}° · {} mm",
                                        look.tail_form.label(),
                                        look.tail_angle,
                                        look.body_length_mm
                                    )
                                },
                            );
                            if has_variation {
                                ui.label(RichText::new(pick("Особенность", "Variation"))
                                    .small().strong().color(crate::appearance::accent(ui)))
                                    .on_hover_text(look.inherited_variation_labels().join("\n"));
                            }
                            if has_birth_variation {
                                ui.label(RichText::new(pick("Изменение при рождении", "Change at birth"))
                                    .small().strong().color(crate::appearance::accent(ui)));
                            }
                            self.growth_mark(ui, id, fish.marked);
                            if self.book.family().pair.contains(&id) {
                                ui.colored_label(crate::appearance::accent(ui), tr("В родительской паре"));
                            } else if age.is_adult() && ui
                                .small_button(if fish.kept {
                                    tr("Вернуть в пару")
                                } else {
                                    tr("Оставить в пару")
                                })
                                .clicked()
                            {
                                self.select(id);
                            }
                        });
                }
            });
        }
    }

    fn confirm_culling(&mut self, ui: &Ui, index: usize, count: usize) -> bool {
        let dialog = egui::Modal::new(egui::Id::new(("cull-fry", index))).show(ui.ctx(), |ui| {
            ui.set_width((ui.ctx().content_rect().width() - 40.).clamp(1., 410.));
            ui.heading(guppy_garden::localized_format!(
                "Удалить отмеченных мальков: {count}?", "Remove {count} marked fry?"
            ));
            ui.label(pick(
                "Рыбы исчезнут из выводка. Запись о рождении и рыбы, отобранные в пары, сохранятся.",
                "The fry will be removed from this brood. The birth record and fish kept for breeding will stay.",
            ));
            ui.horizontal_wrapped(|ui| {
                let cancel = ui.button(pick("Отмена", "Cancel")).clicked();
                let remove = ui.add(
                    egui::Button::new(pick("Удалить мальков", "Remove fry"))
                        .fill(egui::Color32::from_rgb(133, 46, 53)),
                ).clicked();
                (cancel, remove)
            }).inner
        });
        let (cancel, remove) = dialog.inner;
        if cancel || remove || dialog.should_close() {
            self.growth_views.view_mut(index).cull_confirmation = false;
        }
        if remove && self.book.cull_marked_fry(index) != 0 {
            self.store();
            return true;
        }
        false
    }

    fn browse_litter_fish(
        &mut self,
        ui: &mut Ui,
        index: usize,
        id: FishId,
        scoped_brood: Option<usize>,
    ) -> Option<(FishId, Option<Appearance>)> {
        let brood = &self.book.broods[index];
        let view = self.growth_views.view_mut(index);
        crate::appearance::control_row(ui, |ui| {
            let mut sex = None;
            if view.age.sex_visible() {
                for (choice, label) in [
                    (None, pick("Все", "All")),
                    (Some(Sex::Sire), pick("Только самцы", "Males only")),
                    (Some(Sex::Dam), pick("Только самки", "Females only")),
                ] {
                    ui.selectable_value(&mut view.inspection_sex, choice, label);
                }
                sex = view.inspection_sex;
            }
            let scoped = scoped_brood == Some(index);
            let marked_only = scoped && view.marked_only;
            let variation_only = scoped && view.filters_variation();
            let birth_variation_only = scoped && brood.records_birth_variations()
                && view.birth_variation_only;
            let mut candidates = Vec::new();
            for candidate in brood.remaining_ids() {
                let fish = self.book.fish(candidate).unwrap();
                // In the unfiltered-by-sex view, keep the open fish after changes to its mark or age.
                let keep_current = candidate == id && sex.is_none();
                if !keep_current && (sex.is_some_and(|sex| sex != fish.sex)
                    || (marked_only && !fish.marked)
                    || (birth_variation_only && self.book.birth_variation(candidate).is_none()))
                {
                    continue;
                }
                let look = variation_only.then(|| fish.look());
                if keep_current || look.is_none_or(Appearance::has_visible_variation) {
                    candidates.push((candidate, look));
                }
            }
            if candidates.is_empty() {
                ui.weak("0 / 0");
                ui.weak(pick("Нет рыб, подходящих под фильтры.", "No fish match the filters."));
                return None;
            }
            let mut position = candidates.binary_search_by_key(&id, |(id, _)| *id).unwrap_or(0);
            crate::navigation::pager_controls(ui, &mut position, candidates.len(), |_, _| {});
            Some(candidates[position])
        }).inner
    }

    pub(super) fn inspector(&mut self, ui: &mut Ui, id: FishId, t: f32) {
        let inspection = self.growth_views.inspection.take();
        let Some(fish) = self.book.fish(id).filter(|_| !self.book.is_culled(id)) else {
            self.clear_variant_return();
            self.focus = None;
            return;
        };
        let close = pick("Закрыть осмотр", "Close inspection");
        let close_clicked = if let Some(source) = self.variant_return_source(id) {
            let (close_clicked, return_clicked) = ui
                .horizontal_wrapped(|ui| {
                    let close_clicked = ui.button(close).clicked();
                    let return_clicked = ui
                        .button(pick("К рыбе с изменением", "Back to fish with change"))
                        .on_hover_text(self.book.name(source))
                        .clicked();
                    (close_clicked, return_clicked)
                })
                .inner;
            if return_clicked {
                self.return_to_birth_variant(id);
                return;
            }
            close_clicked
        } else {
            ui.button(close).clicked()
        };
        if close_clicked {
            self.clear_variant_return();
            self.focus = None;
            return;
        }
        let scoped_brood = inspection
            .filter(|&(tab, index, focused)| {
                self.tab == tab && id == focused && fish.birth == Birth::Litter(index)
            })
            .map(|(_, index, _)| index);
        let selected = if self.tab == Tab::Selection {
            self.selection.browse_fish(ui, id)
        } else { None };
        let (id, cached_look) = if let Some(selected) = selected {
            (selected, None)
        } else if let Birth::Litter(index) = fish.birth {
            let Some(browsed) = self.browse_litter_fish(ui, index, id, scoped_brood) else {
                self.growth_controls(ui, index);
                self.focus = Some(id);
                if scoped_brood.is_some() {
                    self.growth_views.inspection = Some((self.tab, index, id));
                }
                return;
            };
            browsed
        } else {
            (id, None)
        };
        self.focus = Some(id);
        let fish = self.book.fish(id).expect("browsed fish belongs to this room");
        let look = cached_look.unwrap_or_else(|| fish.look());
        let birth_index = if let Birth::Litter(i) = fish.birth { Some(i) } else { None };
        let age = birth_index.map(|i| self.growth_controls(ui, i)).unwrap_or_default();
        crate::appearance::control_row(ui, |ui| {
            ui.heading(self.book.name(id));
            small(ui, growth::sex_label(age, fish.sex));
            if birth_index.is_some() {
                self.growth_mark(ui, id, fish.marked);
            }
            match fish.generation {
                Some(0) => small(ui, tr("Основатель")),
                Some(g) => small(
                    ui,
                    &guppy_garden::localized_format!("Поколение {g}", "Generation {g}"),
                ),
                None => small(ui, tr("Поколение неизвестно")),
            }
            if look.show_reference {
                small(ui, pick("Выставочный облик", "Show reference"));
            }
        });
        self.fsh_picture(ui, id);
        if let Some(brood) = self.book.birth(id).cloned() {
            ui.label(RichText::new(tr("Родители")).strong());
            ui.horizontal_wrapped(|ui| {
                if ui.button(self.book.name(brood.dam)).clicked() {
                    self.focus = Some(brood.dam);
                }
                match brood.father {
                    Parentage::Known(f) => {
                        if ui.button(self.book.name(f)).clicked() {
                            self.focus = Some(f);
                        }
                    }
                    Parentage::Candidates(ids) => {
                        small(ui, tr("Возможные отцы"));
                        for f in ids {
                            if ui.button(self.book.name(f)).clicked() {
                                self.focus = Some(f);
                            }
                        }
                    }
                    Parentage::Unrecorded => small(ui, tr("Отец неизвестен")),
                }
            });
            if let Birth::Litter(i) = fish.birth {
                small(
                    ui,
                    &guppy_garden::localized_format!(
                        "Семья «{}» · выводок №{}",
                        "Family “{}” · brood #{}",
                        self.book.families[brood.family].display_name(),
                        i + 1
                    ),
                );
            }
        } else if let Birth::Founder(source) = fish.birth {
            small(
                ui,
                &guppy_garden::localized_format!("Источник · {}", "Source · {}", source.label()),
            );
        } else if self.book.is_fsh_import(id) {
            small(ui, pick("Загружена из файла .fsh.", "Imported from a .fsh file."));
        } else if fish.birth == Birth::Designed {
            small(ui, tr("Основатель создан в редакторе генотипа."));
        } else if let Some(source) = self.book.roe_source(id) {
            small(ui, &guppy_garden::localized_format!(
                "Питомник «{}» · семья «{}»",
                "Nursery “{}” · family “{}”",
                source.owner(), source.family()
            ));
        }
        let key = ui.id().with("fish-inspection-angle");
        let outline_key = key.with("outline");
        let can_fit = fish.sex == Sex::Sire && age.is_adult();
        let mut outline = ui.data(|d| d.get_temp::<(FishId, fish_art::Outline)>(outline_key))
            .filter(|(last, _)| can_fit && *last == id).map(|(_, form)| form);
        let mut angle = ui.ctx()
            .data(|data| data.get_temp::<(FishId, fish_art::InspectionAngle)>(key))
            .filter(|(last, _)| *last == id)
            .map_or_else(fish_art::InspectionAngle::default, |(_, angle)| angle);
        crate::appearance::control_row(ui, |ui| {
            small(ui, pick("Перетащите рыбку для поворота", "Drag the fish to rotate it"));
            if ui.button(pick("Развернуть на 180°", "Turn 180°")).clicked() {
                angle.turn_around();
            }
            if ui.button(pick("Вид сбоку", "Side view")).clicked() {
                angle = if outline.is_some() { fish_art::InspectionAngle::LEFT } else { Default::default() };
            }
            self.fsh_export(ui, id);
            for (label, view) in [
                (pick("Спереди", "Front"), fish_art::InspectionAngle::FRONT),
                (pick("Сверху", "Top"), fish_art::InspectionAngle::TOP),
                (pick("Снизу", "Bottom"), fish_art::InspectionAngle::BOTTOM),
            ] {
                if ui.button(label).clicked() {
                    angle = view;
                }
            }
            if can_fit {
                for (form, label) in [
                    (fish_art::Outline::Fan, pick("Примерить веер", "Try fan")),
                    (fish_art::Outline::Delta, pick("Примерить дельту", "Try delta")),
                ] {
                    if ui.selectable_label(outline == Some(form), label).clicked() {
                        outline = (outline != Some(form)).then_some(form);
                        angle = if outline.is_some() { fish_art::InspectionAngle::LEFT } else { Default::default() };
                    }
                }
            }
            let playback_label = if self.inspection_playback.paused {
                pick("Продолжить", "Resume")
            } else {
                pick("Пауза", "Pause")
            };
            if ui.button(playback_label).clicked() {
                self.inspection_playback.toggle(t);
                ui.ctx().request_repaint();
            }
        });
        self.birth_appearance_comparison(ui, id, fish.sex, look, age, t);
        if let Some(form) = outline {
            ui.data_mut(|d| d.insert_temp(outline_key, (id, form)));
            small(ui, pick("Примерка формы с окраской этого самца. Промеры и наследственность не меняются.",
                "Preview with this male’s colours. Measurements and genetics stay unchanged."));
        } else {
            ui.data_mut(|d| d.remove::<(FishId, fish_art::Outline)>(outline_key));
        }
        let birth_variation = self.book.birth_variation(id);
        if birth_variation.is_some() {
            self.birth_variation_transmission(ui, id);
        }
        let w = ui.available_width();
        let (rect, response) = ui.allocate_exact_size(
            vec2(w, (w * 0.32).clamp(180., 340.)),
            egui::Sense::drag(),
        );
        let response = response.on_hover_cursor(egui::CursorIcon::Grab);
        if response.dragged_by(egui::PointerButton::Primary) {
            angle.drag(response.drag_delta());
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
        }
        ui.ctx().data_mut(|data| data.insert_temp(key, (id, angle)));
        if ui.is_rect_visible(rect) {
            let painter = ui.painter_at(rect);
            aquarium::observation_water(&painter, rect, t);
            let time = self.inspection_playback.time(t);
            if let Some(form) = outline {
                fish_art::inspect_outline(&painter, look, rect.center(), angle, time, form);
            } else {
                fish_art::inspect_line(
                    &painter, fish.sex, look, rect.center(),
                    (w * 0.35).min(rect.height() * 0.90), age, angle, time,
                );
            }
            if !self.inspection_playback.paused {
                ui.ctx().request_repaint();
            }
        }
        let measurements_id = ui.id().with("inspection-measurements");
        let subject = (fish.sex, look, age);
        let measurements = ui.data_mut(|storage| {
            let cached: Option<((Sex, Appearance, fish_art::BroodAge), _)> =
                storage.get_temp(measurements_id);
            if let Some((previous, measurements)) = cached && previous == subject {
                return measurements;
            }
            let measurements = fish_art::inspection_measurements(fish.sex, look, age);
            storage.insert_temp(measurements_id, (subject, measurements));
            measurements
        });
        let measured = measurements.look;
        if age.is_adult() {
            if let Some(colour) = fish.genome.grass_colour() {
                ui.strong(format!("{} · {}", colour.label(), colour.genotype()));
            }
            ui.label(measured.description());
            let variations = look.inherited_variation_labels();
            if !variations.is_empty() {
                ui.strong(pick("Наследуемые особенности", "Inherited variations"));
                ui.label(variations.join(" · "));
            }
        } else {
            ui.label(growth::stage_notes(age, look));
        }
        if let Some(variation) = birth_variation {
            ui.strong(pick("Изменение при рождении", "Change at birth"));
            ui.label(match variation {
                BirthVariation::TailLength => pick(
                    "Изменился вариант гена, влияющего на длину хвостового плавника.",
                    "A gene variant affecting tail fin length changed.",
                ),
                BirthVariation::DorsalTint => pick(
                    "Изменился вариант гена, влияющего на оттенок спинного плавника.",
                    "A gene variant affecting dorsal fin tint changed.",
                ),
                BirthVariation::TailNotch => pick(
                    "Изменился вариант гена, влияющего на выемку на краю хвоста.",
                    "A gene variant affecting a notch in the tail edge changed.",
                ),
                BirthVariation::FlankSpot => pick(
                    "Изменился вариант гена, влияющего на пятно на боку.",
                    "A gene variant affecting a spot on the flank changed.",
                ),
            });
        }
        ui.label(guppy_garden::localized_format!(
            "Корпус {} мм · высота {}% его длины. Спинной плавник · высота {}%, длина {}%.",
            "Body {} mm · depth {}% of length. Dorsal fin · height {}%, length {}%.",
            measured.body_length_mm,
            measured.body_depth_pct,
            measured.dorsal_height_pct,
            measured.dorsal_length_pct
        ));
        if ui.button(tr("Взять генотип за основу")).clicked() {
            self.edit_specimen(id);
        }
        if age.is_adult() && !self.book.family().pair.contains(&id) && ui.button(tr("Оставить в пару")).clicked()
        {
            self.select(id);
        }
        growth::underbelly(ui, age, fish.sex, look, t);
        if age.is_adult() && fish.sex == Sex::Dam {
            self.maternal_observation(ui, id, t);
        }
        crate::appearance::collapsing_wrapped(ui, tr("Показать генотип этой рыбы"), |ui| {
                ui.label(fish.genome.genotype_description(fish.sex));
                background_sources::show(ui, fish);
                ui.label(crate::help::blond_inheritance(fish.genome.blond_locus().dose()));
                advice::raspberry_inheritance(ui, fish);
            });
        if age.is_adult() {
            crate::appearance::collapsing_wrapped(ui, tr("Сравнить с выставочным стандартом"), |ui| {
                let body_mm = f32::from(measured.body_length_mm);
                small(ui, &guppy_garden::localized_format!(
                    "Расчётная длина корпуса взрослой рыбы · {body_mm} мм. Это игровой масштаб.",
                    "Estimated adult body length · {body_mm} mm at game scale."
                ));
                field_guide::standard_inspector(ui, measured, body_mm, measurements.dorsal_tip_pct);
            });
        }
        if let Some(index) = scoped_brood && self.focus == Some(id) {
            self.growth_views.inspection = Some((self.tab, index, id));
        }
    }

    pub(super) fn show_records(&mut self, ui: &mut Ui, time: f32) {
        if !self.notice.is_empty() {
            ui.colored_label(ui.visuals().error_fg_color, &self.notice);
        }
        if !self.feedback.is_empty() {
            ui.colored_label(crate::appearance::accent(ui), tr(&self.feedback));
        }
        let journal = self.tab == Tab::Journal;
        let mut panels = if journal {
            std::mem::take(&mut self.journal_panels)
        } else {
            std::mem::take(&mut self.family_panels)
        };
        if journal {
            ui.push_id("journal-panels", |ui| panels.show(
                ui,
                [pick("Выводки", "Broods"), pick("О выводке", "Brood details")],
                self,
                Self::choose_journal_brood,
                |ui, details, session| session.journal_record(ui, details, time),
            ));
            self.journal_panels = panels;
        } else {
            ui.push_id("family-panels", |ui| panels.show(
                ui,
                [pick("Семьи и ветви", "Families and branches"), pick("Действия с семьёй", "Family actions")],
                self,
                Self::choose_family,
                |ui, actions, session| session.family_record(ui, actions, time),
            ));
            self.family_panels = panels;
        }
    }

    fn choose_family(ui: &mut Ui, session: &mut Self) -> bool {
        let active = session.book.active;
        let mut selected = active;
        for (index, family) in session.book.families.iter().enumerate() {
            let indent = if family.branch_of.is_some() { "↳ " } else { "" };
            let button = egui::Button::selectable(index == active, format!("{indent}{}", family.display_name()))
                .wrap().min_size(vec2(ui.available_width(), 31.));
            if ui.add(button).clicked() {
                selected = index;
            }
        }
        if selected == active {
            return false;
        }
        session.activate_record_family(selected, Tab::Families)
    }

    fn activate_record_family(&mut self, family: usize, tab: Tab) -> bool {
        if self.book.activate(family).is_err() {
            return false;
        }
        self.change_family();
        self.tab = tab;
        true
    }

    pub(crate) fn open_family_journal(&mut self, family: usize, brood: usize) {
        if self.book.broods.get(brood).is_some_and(|record| record.family == family)
            && self.activate_record_family(family, Tab::Journal)
        {
            self.shown_brood = Some(brood);
        }
    }

    fn family_record(&mut self, ui: &mut Ui, actions: &mut Ui, time: f32) {
        let family = self.book.family();
        ui.label(crate::appearance::title(family.display_name(), 25.));
        if let Some(parent) = family.branch_of {
            ui.weak(guppy_garden::localized_format!(
                "Ветвь семьи «{}»",
                "Branch of “{}”",
                self.book.families[parent].display_name()
            ));
        }
        let pair = family.pair;
        let recent: Vec<_> = self
            .book
            .family_broods(self.book.active)
            .rev()
            .take(5)
            .map(|(index, record)| (index, record.count, self.parent_record(record)))
            .collect();
        crate::appearance::control_row_with_min_height(ui, crate::appearance::PRIMARY_BUTTON_HEIGHT, |ui| {
            ui.heading(pick("Текущая пара", "Current pair"));
            if ui
                .add(crate::appearance::primary(ui, pick("Открыть пару", "Open pair")))
                .clicked()
            {
                self.open_tab(Tab::Tank);
            }
        });
        let names = pair.map(|id| self.book.name(id));
        if let [Some(dam), Some(sire)] = pair.map(|id| self.book.fish(id)) {
            let recent_height = if recent.is_empty() {
                76.
            } else {
                110. + recent.len().min(2) as f32 * 54.
            };
            let available = ui.available_height() - recent_height;
            let height = if ui.available_width() >= 410. {
                (available - 80.).max(155.)
            } else {
                (available * 0.38).clamp(120., 235.)
            };
            fish_art::pair_cards(ui, [(&names[0], dam.look()), (&names[1], sire.look())], height, time);
        }

        ui.separator();
        ui.heading(pick("Последние выводки", "Recent broods"));
        if recent.is_empty() {
            ui.weak(tr("У этой семьи пока нет выводков."));
        }
        for (index, count, parents) in recent {
            let title = guppy_garden::localized_format!("Выводок №{} · {count} мальков", "Brood #{} · {count} fry", index + 1);
            if ui.button(title).clicked() {
                self.open_family_journal(self.book.active, index);
            }
            ui.weak(parents);
        }
        if self.displayed().is_some() && ui.link(pick("Журнал семьи", "Family journal")).clicked() {
            self.open_tab(Tab::Journal);
        }

        crate::help::Tip::Families.show(actions);
        crate::appearance::collapsing_wrapped(actions, pick("Родословная пары", "Pair pedigree"), |ui| {
            kinship::show(ui, &self.book, pair);
            for (id, name) in pair.into_iter().zip(names) {
                if ui.link(name).clicked() {
                    self.focus = Some(id);
                }
            }
        });
        actions.separator();
        self.family_actions(actions);
    }

    fn family_actions(&mut self, ui: &mut Ui) {
        crate::appearance::collapsing_wrapped(ui, pick("Обмен рыбой и икрой", "Fish and roe exchange"), |ui| self.roe_controls(ui));
        ui.separator();
        ui.label(guppy_garden::localized_format!(
            "Новая ветвь от семьи «{}»",
            "New branch of “{}”",
            self.book.family().display_name()
        ));
        crate::appearance::control_row(ui, |ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.branch_name)
                    .hint_text(tr("Название ветви"))
                    .char_limit(48)
                    .desired_width(195.),
            );
            if ui.button(tr("Создать ветвь")).clicked() {
                let result = self.book.branch(&self.branch_name).map(|_| ());
                if self.update(result) {
                    self.branch_name.clear();
                    self.change_family();
                    self.tab = Tab::Families;
                }
            }
        });
        ui.separator();
        ui.strong(tr("Добавить производителя"));
        ui.horizontal_wrapped(|ui| {
            egui::ComboBox::from_id_salt("founder-strain")
                .width(ui.available_width())
                .truncate()
                .selected_text(self.strain.label())
                .show_ui(ui, |ui| {
                    strain_options(ui, &mut self.strain);
                });
            for (sex, label) in [
                (Sex::Dam, tr("Добавить самку")),
                (Sex::Sire, tr("Добавить самца")),
            ] {
                if ui.button(label).clicked() {
                    self.add(Origin::Stock(self.strain), sex);
                }
            }
        });
        ui.label(tr("Производитель с выставочной формой хвоста"));
        ui.horizontal_wrapped(|ui| {
            egui::ComboBox::from_id_salt("founder-form")
                .width(ui.available_width())
                .truncate()
                .selected_text(self.form.label())
                .show_ui(ui, |ui| {
                    for &form in TailForm::ALL {
                        ui.selectable_value(&mut self.form, form, form.label());
                    }
                });
            for (sex, label) in [
                (Sex::Dam, tr("Самка этой формы")),
                (Sex::Sire, tr("Самец этой формы")),
            ] {
                if ui.button(label).clicked() {
                    self.add(Origin::Form(self.form), sex);
                }
            }
        });
        small(ui, &field_guide::standard_hint(self.form));
    }

    pub(super) fn browse_family_broods(&mut self, ui: &mut Ui, current: usize) -> usize {
        let ids: Vec<_> = self
            .book
            .family_broods(self.book.active)
            .map(|(i, _)| i)
            .collect();
        let mut position = ids.binary_search(&current).unwrap();
        crate::navigation::pager(ui, &mut position, ids.len(), |_, _| {});
        let index = ids[position];
        if current != index {
            self.birth_player.stop();
        }
        self.shown_brood = Some(index);
        index
    }

    fn open_brood_prediction(&mut self, index: usize) {
        let family = self.book.broods[index].family;
        self.punnett_view.prefer_study(self.book.families[family].study);
        self.punnett_view.select_litter(index);
        self.tab = Tab::Mendel;
    }

    fn choose_journal_brood(ui: &mut Ui, session: &mut Self) -> bool {
        let active = session.book.active;
        let mut family = active;
        egui::ComboBox::from_id_salt("journal-family")
            .width(ui.available_width())
            .truncate()
            .selected_text(session.book.family().display_name())
            .show_ui(ui, |ui| {
                for (index, item) in session.book.families.iter().enumerate() {
                    ui.selectable_value(&mut family, index, item.display_name());
                }
            });
        let family_changed = family != active && session.activate_record_family(family, Tab::Journal);
        let Some(current) = session.displayed() else {
            ui.weak(tr("У этой семьи пока нет выводков."));
            return family_changed;
        };
        let offset = session.browse_family_broods(ui, current);
        let mut selected = offset;
        for (index, brood) in session.book.family_broods(session.book.active).rev() {
            let caption = guppy_garden::localized_format!(
                "№{} · {} мальков", "#{} · {} fry", index + 1, brood.remaining_count()
            );
            let button = egui::Button::selectable(index == offset, caption)
                .min_size(vec2(ui.available_width(), 31.));
            if ui.add(button).clicked() {
                selected = index;
            }
        }
        if selected != offset {
            session.birth_player.stop();
            session.shown_brood = Some(selected);
        }
        family_changed || selected != current
    }

    fn journal_record(&mut self, ui: &mut Ui, details: &mut Ui, time: f32) {
        ui.label(crate::appearance::title(guppy_garden::localized_format!(
            "Журнал · {}",
            "Journal · {}",
            self.book.family().display_name()
        ), 25.));
        crate::help::Tip::Journal.show(details);
        let Some(index) = self.displayed() else {
            ui.weak(tr("У этой семьи пока нет выводков."));
            if ui.button(pick("Открыть пару", "Open pair")).clicked() {
                self.open_tab(Tab::Tank);
            }
            return;
        };
        let brood = &self.book.broods[index];
        details.strong(pick("Родители", "Parents"));
        details.label(self.parent_record(brood));
        details.label(guppy_garden::localized_format!(
            "Родилось мальков · {}", "Fry born · {}", brood.count
        ));
        let remaining = brood.remaining_count();
        if remaining != usize::from(brood.count) {
            details.label(guppy_garden::localized_format!(
                "Осталось · {remaining}", "Remaining · {remaining}"
            ));
        }
        if self.growth_views.age(index).sex_visible() {
            let females = brood.remaining_ids().filter(|&id| {
                self.book.fish(id).is_some_and(|fish| fish.sex == Sex::Dam)
            }).count();
            let males = remaining - females;
            details.weak(guppy_garden::localized_format!(
                "Самок {females} · Самцов {males}",
                "Females {females} · Males {males}"
            ));
        }
        if details.button(tr("Таблица для выводка")).clicked() {
            self.open_brood_prediction(index);
            return;
        }
        self.journal_statistics(details, index);
        self.litter(ui, index, time);
    }

    fn journal_statistics(&self, ui: &mut Ui, index: usize) {
        crate::appearance::collapsing_wrapped(ui, tr("Итоги потомства этих родителей"), |ui|{
            let selected=&self.book.broods[index];
            let mut tally=[[0usize;7];2];
            let mut broods=0;
            for (_,b) in self.book.family_broods(self.book.active).filter(|(_,b)|b.dam==selected.dam && b.father==selected.father){
                broods+=1;
                for id in b.ids() {
                    let fish=self.book.fish(id).unwrap();let look=fish.look();let counts=&mut tally[fish.sex.slot()];
                    counts[0]+=1;counts[1]+=usize::from(look.blond);
                    for (j,mask) in [MACULATUS,MALINKA,VAR,CARPET,PEARL].into_iter().enumerate(){counts[j+2]+=usize::from(look.ornaments&mask!=0);}
                }
            }
            small(ui,&guppy_garden::localized_format!("Выводков от этих родителей в семье · {broods}", "Broods from these parents in this family · {broods}"));
            for sex in [Sex::Dam,Sex::Sire]{
                let [n,b,m,r,v,c,p]=tally[sex.slot()];
                ui.label(guppy_garden::localized_format!("{} · {n} особей. Светлый фон {b}, пятно maculatus {m}, малинка {r}, Var {v}, ковровые {c}, перламутр {p}.", "{} · {n} fish. Blond {b}, maculatus spot {m}, raspberry {r}, Var {v}, snakeskin {c}, pearl {p}.",sex.label()));
            }
        });
    }
}
