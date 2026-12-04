use super::*;
use crate::lines_ui::records::background_sources;
use guppy_garden::localization::text as tr;

impl SelectionTable {
    pub(super) fn comparison(
        &mut self,
        ui: &mut Ui,
        book: &BreedingRoom,
        t: f32,
    ) -> Option<Action> {
        if self.compared == [None, None] {
            small(
                ui,
                tr("Нажмите «Сравнить» у двух рыб, чтобы увидеть их признаки и генотипы рядом."),
            );
            return None;
        }
        let mut action = None;
        crate::appearance::control_row(ui, |ui| {
            ui.strong(tr("Сравнение рыб"));
            if self.compared.iter().all(Option::is_some) {
                small(ui, tr("При следующем выборе заменить"));
                ui.selectable_value(&mut self.next_slot, 0, tr("Первую"));
                ui.selectable_value(&mut self.next_slot, 1, tr("Вторую"));
            }
            if ui.small_button(tr("Очистить сравнение")).clicked() {
                self.compared = [None, None];
                self.next_slot = 0;
            }
        });
        if self.compared == [None, None] {
            return None;
        }
        let subjects = self
            .compared
            .map(|id| id.and_then(|id| book.fish(id).map(|fish| (id, fish, fish.look()))));
        let measurements = std::array::from_fn(|slot| {
            subjects[slot].map(|(id, fish, look)| {
                let measured = cached_adult_measurements(
                    ui,
                    ("selection-comparison-measurements", slot),
                    fish.sex,
                    look,
                );
                (id, fish, measured)
            })
        });
        let mut remove = None;
        ui.columns(2, |cols| {
            let width = cols
                .iter()
                .map(|ui| ui.available_width())
                .fold(250., f32::min)
                .max(1.);
            let view = vec2(width, width * 0.46);
            let size = subjects
                .iter()
                .flatten()
                .fold(width * 0.46, |s, (_, fish, look)| {
                    s.min(fish_art::line_portrait_limit(fish.sex, *look, view))
                });
            for (i, (ui, subject)) in cols.iter_mut().zip(subjects).enumerate() {
                let Some((id, fish, look)) = subject else {
                    small(ui, tr("Выберите ещё одну рыбу в результатах."));
                    continue;
                };
                ui.push_id(("compare-title", i), |ui| {
                    ui.strong(format!("{} · {}", i + 1, book.name(id)));
                    small(ui, fish.sex.label());
                    thumbnail(ui, fish, look, t, width, size);
                    ui.horizontal_wrapped(|ui| {
                        if ui.small_button(tr("Осмотр")).clicked() {
                            action = Some(Action::Inspect(id));
                        }
                        if book.family().pair.contains(&id) {
                            ui.colored_label(crate::appearance::accent(ui), tr("В паре"));
                        } else if ui.small_button(tr("Выбрать в пару")).clicked() {
                            action = Some(Action::Select(id));
                        }
                        if ui.small_button(tr("Убрать")).clicked() {
                            remove = Some(id);
                        }
                    });
                });
            }
        });
        comparison_row(
            ui,
            tr("Видимые признаки"),
            measurements,
            |ui, _, _, look| {
                for (caption, [r, g, b]) in [
                    (
                        guppy_garden::localized_format!(
                            "Корпус · {}",
                            "Body · {}",
                            look.body_colour_label()
                        ),
                        look.visible_body_colour(),
                    ),
                    (
                        guppy_garden::localized_format!(
                            "Хвост · {}",
                            "Tail · {}",
                            look.tail_colour_label()
                        ),
                        look.visible_tail_colour(),
                    ),
                ] {
                    ui.horizontal_wrapped(|ui| {
                        let (rect, _) = ui.allocate_exact_size(vec2(16., 11.), egui::Sense::hover());
                        let painter = ui.painter();
                        painter.rect_filled(
                            rect.expand(1.),
                            3.,
                            ui.visuals().widgets.noninteractive.bg_stroke.color,
                        );
                        painter.rect_filled(rect, 2., egui::Color32::from_rgb(r, g, b));
                        ui.label(caption);
                    });
                }
                let marks: Vec<_> = MARKS
                    .iter()
                    .filter(|(bit, _)| look.ornaments & bit != 0)
                    .map(|(_, label)| tr(label))
                    .collect();
                if marks.is_empty() {
                    ui.label(tr("Без покровного рисунка"));
                } else {
                    ui.label(marks.join(", "));
                }
                ui.label(if look.blond {
                    tr("Светлый фон blond")
                } else {
                    tr("Обычный фон по локусу blond")
                });
                small(
                    ui,
                    &guppy_garden::localized_format!(
                        "{} · хвост {}% корпуса · раскрытие {}° · прочность {}/100",
                        "{} · tail {}% of body length · opening {}° · strength {}/100",
                        look.tail_form.label(),
                        look.tail_length,
                        look.tail_angle,
                        look.tail_quality
                    ),
                );
            },
        );
        comparison_row(
            ui,
            tr("Телосложение и спинной плавник"),
            measurements,
            |ui, _, _, look| {
                ui.label(guppy_garden::localized_format!(
                    "Корпус {} мм · высота {}% длины",
                    "Body {} mm · depth {}% of length",
                    look.body_length_mm,
                    look.body_depth_pct
                ));
                small(
                    ui,
                    &guppy_garden::localized_format!(
                        "Спинной · длина {}%, высота {}% корпуса",
                        "Dorsal fin · length {}%, height {}% of body length",
                        look.dorsal_length_pct,
                        look.dorsal_height_pct
                    ),
                );
            },
        );
        comparison_row(ui, tr("Генотип"), subjects, |ui, _, fish, _| {
            ui.label(match fish.genome.blond_locus().dose() {
                0 => tr("+/+ · без аллеля blond"),
                1 => tr("+/b · скрытый носитель blond"),
                _ => tr("b/b · светлый фенотип blond"),
            });
            ui.monospace(fish.genome.background_formula_with_estimates());
            if let Some(name) = fish.genome.background_name() {
                small(
                    ui,
                    &guppy_garden::localized_format!(
                        "Фон по таблице · {name}",
                        "Base color in table · {name}"
                    ),
                );
            }
            if fish.genome.has_estimated_background() {
                small(ui, guppy_garden::localization::pick(
                    "* Копия оценена по внешности",
                    "* Copy estimated from appearance",
                ));
            }
            background_sources::show(ui, fish);
        });
        ui.collapsing(
            tr("Хромосомы и наследуемые признаки"),
            |ui| {
                ui.columns(2, |cols| {
                    for (ui, subject) in cols.iter_mut().zip(subjects) {
                        if let Some((_, fish, _)) = subject {
                            ui.label(fish.genome.genotype_description(fish.sex));
                        }
                    }
                });
                small(ui, tr("В записи генотипа ? означает неизвестную копию."));
            },
        );
        let standard = self.filter.standard;
        if let Some(form) = standard {
            comparison_row(
                ui,
                tr("Выбранный выставочный класс"),
                measurements,
                |ui, _, _, look| {
                    let grade = field_guide::standard_match(form, look);
                    ui.label(form.label());
                    ui.label(if !grade.matches_form {
                        tr("Другой контур")
                    } else if grade.meets_known_limits {
                        tr("Контур и применимые условия соблюдены")
                    } else {
                        tr("Контур совпадает, есть отклонение")
                    });
                    if grade.specified_ideals > 0 {
                        small(
                            ui,
                            &guppy_garden::localized_format!(
                                "Численные идеалы · {} из {}",
                                "Ideal measurements · {} of {}",
                                grade.ideal_dimensions,
                                grade.specified_ideals
                            ),
                        );
                    }
                },
            );
            ui.collapsing(
                tr("Сопоставить промеры с эталоном"),
                |ui| {
                    ui.columns(2, |cols| {
                        for (ui, subject) in cols.iter_mut().zip(measurements) {
                            if let Some((id, _, look)) = subject {
                                ui.push_id(id, |ui| {
                                    let mm = f32::from(look.body_length_mm);
                                    field_guide::standard_comparison(ui, form, look, mm);
                                });
                            }
                        }
                    });
                },
            );
        }
        if let Some(id) = remove {
            self.compare(id);
        }
        action
    }
}

fn comparison_row(
    ui: &mut Ui,
    title: &str,
    subjects: [Option<(FishId, Specimen, Appearance)>; 2],
    mut draw: impl FnMut(&mut Ui, FishId, Specimen, Appearance),
) {
    ui.separator();
    ui.strong(title);
    ui.columns(2, |cols| {
        for (ui, subject) in cols.iter_mut().zip(subjects) {
            if let Some((id, fish, look)) = subject {
                draw(ui, id, fish, look);
            }
        }
    });
}
