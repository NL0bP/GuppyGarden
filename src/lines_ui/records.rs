use super::*;
use guppy_garden::lineage::{CARPET, MACULATUS, MALINKA, PEARL, VAR};
use guppy_garden::localization::{pick, text as tr};

mod advice;
#[cfg(test)]
mod tests;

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
        let brood = self.book.broods[index].clone();
        let age = self.growth_views.age(index);
        let daughters = brood
            .ids()
            .filter(|&id| self.book.fish(id).unwrap().sex == Sex::Dam)
            .count();
        let sons = usize::from(brood.count) - daughters;
        ui.horizontal_wrapped(|ui| {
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
                    brood.count
                )
            } else {
                guppy_garden::localized_format!("Всего мальков · {}", "Total fry · {}", brood.count)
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
        let age = self.growth_controls(ui, index);
        if age.is_adult() {
            crate::help::Tip::Brood.show_with(ui, |ui| {
                ui.separator();
                ui.strong(guppy_garden::localized_format!(
                    "В выводке №{}", "In brood #{}", index + 1
                ));
                advice::brood(ui, &self.book, &brood, daughters, sons);
            });
        } else {
            small(ui, pick("Для отбора в пару откройте стадию «Взрослые».", "Choose Adults to select fish for the breeding pair."));
        }
        let marked = brood.ids().filter(|&id| self.book.fish(id).unwrap().marked).count();
        let view = self.growth_views.view_mut(index);
        if marked == 0 {
            view.marked_only = false;
        } else {
            ui.checkbox(&mut view.marked_only, guppy_garden::localized_format!(
                "Только отмеченные · {marked}", "Marked only · {marked}"
            ));
        }
        let marked_only = view.marked_only;
        let ids: Vec<_> = brood.ids().filter(|&id| !marked_only || self.book.fish(id).unwrap().marked).collect();
        self.roe_export(ui, index, marked);
        let width = ui.available_width();
        let card_width = if self.compact { 142. } else { 235. };
        let columns = ((width / card_width) as usize).clamp(1, usize::from(brood.count));
        let fill_rows = self.tab == Tab::Journal;
        let row_count = ids.len().div_ceil(columns);
        let mut start = 0;
        for row_index in 0..row_count {
            let count = if fill_rows {
                ids.len() / row_count + usize::from(row_index < ids.len() % row_count)
            } else {
                (ids.len() - start).min(columns)
            };
            let row = &ids[start..start + count];
            start += count;
            ui.columns(if fill_rows { count } else { columns }, |cols| {
                for (ui, &id) in cols.iter_mut().zip(row) {
                    let fish = self.book.fish(id).unwrap();
                    let look = fish.look();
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
                            if response.on_hover_text(tr("Рассмотреть рыбу")).clicked()
                            {
                                self.focus = Some(id);
                            }
                            ui.horizontal_wrapped(|ui| {
                                if ui.small_button(self.book.name(id)).clicked() {
                                    self.focus = Some(id);
                                }
                                small(ui, growth::sex_label(age, fish.sex));
                            });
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

    pub(super) fn inspector(&mut self, ui: &mut Ui, id: FishId, t: f32) {
        let Some(fish) = self.book.fish(id) else {
            self.focus = None;
            return;
        };
        if ui.button(pick("Закрыть осмотр", "Close inspection")).clicked() {
            self.focus = None;
            return;
        }
        let mut selected = if self.tab == Tab::Selection {
            self.selection.browse_fish(ui, id)
        } else { None };
        if selected.is_none() && let Birth::Litter(i) = fish.birth {
            let brood = &self.book.broods[i];
            let mut position = (id - brood.first) as usize;
            crate::navigation::pager(ui, &mut position, usize::from(brood.count), |_, _| {});
            selected = Some(brood.first + position as FishId);
        }
        let id = selected.unwrap_or(id);
        self.focus = Some(id);
        let fish = self.book.fish(id).expect("browsed fish belongs to this room");
        let look = fish.look();
        let birth_index = if let Birth::Litter(i) = fish.birth { Some(i) } else { None };
        let age = birth_index.map(|i| self.growth_controls(ui, i)).unwrap_or_default();
        ui.horizontal_wrapped(|ui| {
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
        let mut angle = ui.ctx()
            .data(|data| data.get_temp::<(FishId, fish_art::InspectionAngle)>(key))
            .filter(|(last, _)| *last == id)
            .map_or_else(fish_art::InspectionAngle::default, |(_, angle)| angle);
        ui.horizontal_wrapped(|ui| {
            small(ui, pick("Перетащите рыбку для поворота", "Drag the fish to rotate it"));
            if ui.button(pick("Развернуть на 180°", "Turn 180°")).clicked() {
                angle.turn_around();
            }
            if ui.button(pick("Вид сбоку", "Side view")).clicked() {
                angle = Default::default();
            }
            self.fsh_export(ui, id);
        });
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
        let painter = ui.painter_at(rect);
        aquarium::observation_water(&painter, rect, t);
        fish_art::inspect_line(
            &painter,
            fish.sex,
            look,
            rect.center(),
            (w * 0.35).min(rect.height() * 0.90),
            age,
            angle,
        );
        let measured = age.appearance(look);
        if age.is_adult() {
            if let Some(colour) = fish.genome.grass_colour() {
                ui.strong(format!("{} · {}", colour.label(), colour.genotype()));
            }
            ui.label(look.description());
        } else {
            ui.label(growth::stage_notes(age, look));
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
        ui.collapsing(
            tr("Показать генотип этой рыбы"),
            |ui| {
                ui.label(fish.genome.genotype_description(fish.sex));
                ui.label(crate::help::blond_inheritance(fish.genome.blond_locus().dose()));
                advice::raspberry_inheritance(ui, fish);
            },
        );
        if age.is_adult() {
            ui.collapsing(tr("Сравнить с выставочным стандартом"), |ui| {
                let body_mm = f32::from(look.body_length_mm);
                small(ui, &guppy_garden::localized_format!(
                    "Расчётная длина корпуса взрослой рыбы · {body_mm} мм. Это игровой масштаб.",
                    "Estimated adult body length · {body_mm} mm at game scale."
                ));
                field_guide::standard_inspector(ui, look, body_mm);
            });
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
        ui.horizontal_wrapped(|ui| {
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
        actions.collapsing(pick("Родословная пары", "Pair pedigree"), |ui| {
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
        ui.collapsing(pick("Обмен рыбой и икрой", "Fish and roe exchange"), |ui| self.roe_controls(ui));
        ui.separator();
        ui.label(guppy_garden::localized_format!(
            "Новая ветвь от семьи «{}»",
            "New branch of “{}”",
            self.book.family().display_name()
        ));
        ui.horizontal_wrapped(|ui| {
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
                "№{} · {} мальков", "#{} · {} fry", index + 1, brood.count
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
            "Всего мальков · {}", "Total fry · {}", brood.count
        ));
        if self.growth_views.age(index).sex_visible() {
            let females = brood.ids().filter(|&id| {
                self.book.fish(id).is_some_and(|fish| fish.sex == Sex::Dam)
            }).count();
            let males = usize::from(brood.count) - females;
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
        ui.collapsing(tr("Итоги потомства этих родителей"),|ui|{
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
