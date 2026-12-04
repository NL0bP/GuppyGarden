use super::*;
use guppy_garden::lineage::{BodyMeasure, ColorRegion, DorsalForm, GenotypeSpec, VisualMeasure};
use guppy_garden::localization::text as tr;

pub(super) struct Editor {
    pub(super) spec: GenotypeSpec,
    strain: Strain,
    name: String,
    copied: Option<FishId>,
    pub(super) standard: TailForm,
    mode: EditorMode,
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum EditorMode {
    #[default]
    Appearance,
    Genotype,
}

impl Default for Editor {
    fn default() -> Self {
        let strain = Strain::BackgroundGrey;
        Self {
            spec: GenotypeSpec::from_strain(strain, Sex::Dam),
            strain,
            name: tr("Моя линия").into(),
            copied: None,
            standard: TailForm::Round,
            mode: EditorMode::Appearance,
        }
    }
}

impl LineSession {
    pub(super) fn edit_specimen(&mut self, id: FishId) {
        if let Some(fish) = self.book.fish(id) {
            self.editor.spec = fish.genome.genotype();
            self.editor.copied = Some(id);
            self.editor.name = guppy_garden::localized_format!("Линия от №{id}", "Line from #{id}");
            self.editor.standard = fish.look().tail_form;
            self.tab = Tab::Selection;
            self.editing = true;
            self.focus = None;
            self.feedback.clear();
        }
    }

    pub(super) fn genotype_editor(&mut self, ui: &mut Ui, t: f32) {
        ui.heading(tr("Редактор внешности рыбки"));
        ui.horizontal(|ui| {
            ui.selectable_value(
                &mut self.editor.mode,
                EditorMode::Appearance,
                tr("Внешность"),
            );
            ui.selectable_value(&mut self.editor.mode, EditorMode::Genotype, tr("Генотип"));
        });
        if self.editor.mode == EditorMode::Appearance {
            self.appearance_editor(ui, t);
            return;
        }
        ui.heading(tr("Генотип и фенотип основателя"));
        crate::help::Tip::Genotype.show(ui);
        small(
            ui,
            tr(
                "Меняйте аллели и смотрите, как они проявляются у взрослой рыбы. Сохранённому основателю можно сразу подобрать партнёра.",
            ),
        );
        crate::appearance::control_row(ui, |ui| {
            ui.label(tr("Шаблон"));
            egui::ComboBox::from_id_salt("designer-strain")
                .selected_text(self.editor.strain.label())
                .show_ui(ui, |ui| {
                    super::records::strain_options(ui, &mut self.editor.strain);
                });
            if ui
                .button(tr("Загрузить линию"))
                .on_hover_text(tr(
                    "Взять гены и внешний вид выбранной линии для черновика.",
                ))
                .clicked()
            {
                self.editor.spec =
                    GenotypeSpec::from_strain(self.editor.strain, self.editor.spec.sex);
                self.editor.copied = None;
            }
            if ui.button(tr("Взять только оформление"))
                .on_hover_text(tr("Скопировать покров, форму и телосложение. Выбранные аллели blond, фона и половых хромосом сохраняются."))
                .clicked() {
                self.editor.spec.use_strain_appearance(self.editor.strain);
                self.editor.copied = None;
            }
            let pair = self.book.family().pair;
            if ui.button(tr("Копия самки из пары")).clicked() {
                self.edit_specimen(pair[0]);
            }
            if ui.button(tr("Копия самца из пары")).clicked() {
                self.edit_specimen(pair[1]);
            }
        });
        if let Some(id) = self.editor.copied {
            small(
                ui,
                &guppy_garden::localized_format!(
                    "Основа редактирования · {}",
                    "Editing from · {}",
                    self.book.name(id)
                ),
            );
        }
        let design = &mut self.editor;
        let wide = ui.available_width() >= 740.;
        if wide {
            ui.columns(2, |cols| {
                controls(&mut cols[0], &mut design.spec);
                portrait(&mut cols[1], design, t);
            });
        } else {
            controls(ui, &mut design.spec);
            portrait(ui, design, t);
        }
        crate::appearance::control_row(ui, |ui| {
            ui.label(tr("Имя"));
            ui.add(
                egui::TextEdit::singleline(&mut self.editor.name)
                    .char_limit(48)
                    .desired_width(175.),
            );
            if ui
                .button(tr("Создать и поставить в пару"))
                .on_hover_text(tr(
                    "Добавить отдельного основателя с новым номером и выбрать его для скрещивания.",
                ))
                .clicked()
            {
                let result = self
                    .editor
                    .spec
                    .build()
                    .and_then(|genome| self.book.create_founder(&self.editor.name, genome));
                match result {
                    Ok(id) => {
                        self.select(id);
                        self.tab = Tab::Tank;
                        self.focus = None;
                    }
                    Err(e) => self.feedback = e.into(),
                }
            }
        });
    }

    fn appearance_editor(&mut self, ui: &mut Ui, t: f32) {
        crate::appearance::control_row(ui, |ui| {
            ui.label(tr("Пол"));
            for (sex, title) in [(Sex::Dam, tr("Самка")), (Sex::Sire, tr("Самец"))] {
                if ui
                    .selectable_label(self.editor.spec.sex == sex, title)
                    .clicked()
                {
                    self.editor.spec.set_sex(sex);
                }
            }
            ui.label(tr("Шаблон рисунка"));
            egui::ComboBox::from_id_salt("appearance-editor-strain")
                .selected_text(self.editor.strain.label())
                .show_ui(ui, |ui| {
                    super::records::strain_options(ui, &mut self.editor.strain)
                });
            if ui.button(tr("Применить шаблон")).clicked() {
                self.editor.spec.use_strain_appearance(self.editor.strain);
            }
        });
        ui.label(RichText::new(tr("Размеры и форма")).strong());
        let measures = [
            VisualMeasure::BodyLength,
            VisualMeasure::BodyDepth,
            VisualMeasure::TailLength,
            VisualMeasure::TailAngle,
            VisualMeasure::DorsalHeight,
            VisualMeasure::DorsalLength,
            VisualMeasure::AnalScale,
            VisualMeasure::PectoralScale,
            VisualMeasure::PelvicScale,
        ];
        ui.columns(2, |columns| {
            for (index, measure) in measures.into_iter().enumerate() {
                let ui = &mut columns[index % 2];
                let mut value = displayed_measure(&self.editor.spec, measure);
                let range = displayed_range(&self.editor.spec, measure);
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        if ui.add(egui::Slider::new(&mut value, range).text(measure.label())).changed() {
                            set_displayed_measure(&mut self.editor.spec, measure, value);
                        }
                        let reference = crate::field_guide::standard_measure_reference(self.editor.standard, measure);
                        ui.add(egui::Label::new(RichText::new(reference).weak()).wrap());
                    });
                });
            }
        });
        ui.label(RichText::new(tr("Цвета по областям")).strong());
        let current_look = self
            .editor
            .spec
            .build()
            .ok()
            .map(|genome| genome.appearance(self.editor.spec.sex));
        ui.columns(2, |columns| {
            for (index, region) in ColorRegion::ALL.into_iter().enumerate() {
                let column = &mut columns[index % 2];
                let mut color = current_look
                    .map(|look| look.region_color(region))
                    .unwrap_or([170, 170, 170]);
                column.horizontal(|ui| {
                    ui.label(region.label());
                    if ui.color_edit_button_srgb(&mut color).changed() {
                        self.editor.spec.set_region_color(region, color);
                    }
                });
            }
        });
        ui.horizontal(|ui| {
            ui.label(tr("Форма хвоста"));
            let current = self.editor.spec.build().ok().map(|g| g.appearance(self.editor.spec.sex).tail_form).unwrap_or(TailForm::Round);
            egui::ComboBox::from_id_salt("appearance-tail-form")
                .selected_text(current.label())
                .show_ui(ui, |ui| {
                    for &form in TailForm::ALL {
                        if ui.selectable_label(current == form, form.label()).clicked() {
                            self.editor.spec.set_tail_form(form);
                        }
                    }
                });
            ui.label(tr("Форма спинного плавника"));
            let dorsal = self
                .editor
                .spec
                .build()
                .ok()
                .map(|g| g.appearance(self.editor.spec.sex).dorsal_form)
                .unwrap_or(DorsalForm::Natural);
            egui::ComboBox::from_id_salt("appearance-dorsal-form")
                .selected_text(dorsal.label())
                .show_ui(ui, |ui| {
                    for &form in DorsalForm::ALL {
                        if ui.selectable_label(dorsal == form, form.label()).clicked() {
                            self.editor.spec.set_dorsal_form(form);
                        }
                    }
                });
            ui.label(tr("Стандарт выставки"));
            egui::ComboBox::from_id_salt("appearance-standard")
                .selected_text(self.editor.standard.label())
                .show_ui(ui, |ui| {
                    for &form in TailForm::ALL {
                        ui.selectable_value(&mut self.editor.standard, form, form.label());
                    }
                });
        });
        portrait(ui, &mut self.editor, t);
        crate::appearance::control_row(ui, |ui| {
            ui.label(tr("Имя"));
            ui.add(
                egui::TextEdit::singleline(&mut self.editor.name)
                    .char_limit(48)
                    .desired_width(175.),
            );
            if ui.button(tr("Создать и поставить в пару")).clicked() {
                match self.save_editor_founder() {
                    Ok(_) => {}
                    Err(e) => self.feedback = e.into(),
                }
            }
        });
    }

    pub(super) fn save_editor_founder(&mut self) -> Result<FishId, &'static str> {
        let genome = self.editor.spec.build()?;
        let id = self.book.create_founder(&self.editor.name, genome)?;
        self.select(id);
        self.tab = Tab::Tank;
        self.focus = None;
        Ok(id)
    }
}

pub(super) fn displayed_measure(spec: &GenotypeSpec, measure: VisualMeasure) -> u8 {
    let Ok(genome) = spec.build() else { return spec.visual_measure(measure)[0] };
    let look = genome.appearance(spec.sex);
    match measure {
        VisualMeasure::BodyLength => look.body_length_mm,
        VisualMeasure::BodyDepth => look.body_depth_pct,
        VisualMeasure::DorsalHeight => look.dorsal_height_pct,
        VisualMeasure::DorsalLength => look.dorsal_length_pct,
        VisualMeasure::TailLength => look.tail_length,
        VisualMeasure::TailAngle => look.tail_angle,
        VisualMeasure::AnalScale => look.anal_scale_pct,
        VisualMeasure::PectoralScale => look.pectoral_scale_pct,
        VisualMeasure::PelvicScale => look.pelvic_scale_pct,
    }
}

fn displayed_at(spec: &GenotypeSpec, measure: VisualMeasure, allele: u8) -> u8 {
    let mut candidate = *spec;
    if candidate.set_visual_measure(measure, allele).is_ok() {
        displayed_measure(&candidate, measure)
    } else {
        allele
    }
}

fn displayed_range(spec: &GenotypeSpec, measure: VisualMeasure) -> std::ops::RangeInclusive<u8> {
    let range = measure.range();
    let first = displayed_at(spec, measure, *range.start());
    let last = displayed_at(spec, measure, *range.end());
    first.min(last)..=first.max(last)
}

pub(super) fn set_displayed_measure(spec: &mut GenotypeSpec, measure: VisualMeasure, target: u8) {
    let range = measure.range();
    let mut best = (*range.start(), u8::MAX);
    for allele in range {
        let visible = displayed_at(spec, measure, allele);
        let distance = visible.abs_diff(target);
        if distance < best.1 {
            best = (allele, distance);
            if distance == 0 { break; }
        }
    }
    let _ = spec.set_visual_measure(measure, best.0);
}

fn controls(ui: &mut Ui, spec: &mut GenotypeSpec) {
    crate::appearance::control_row(ui, |ui| {
        ui.label(tr("Пол"));
        for (sex, title) in [(Sex::Dam, tr("Самка XX")), (Sex::Sire, tr("Самец XY"))] {
            if ui.selectable_label(spec.sex == sex, title).clicked() {
                spec.set_sex(sex);
            }
        }
    });
    ui.label(RichText::new(tr("Светлый фон blond")).strong());
    ui.horizontal_wrapped(|ui| {
        for (pair, label) in [
            ([false, false], "+/+"),
            ([false, true], "+/b"),
            ([true, false], "b/+"),
            ([true, true], "b/b"),
        ] {
            ui.selectable_value(&mut spec.blond, pair, label);
        }
    });
    small(
        ui,
        crate::help::blond_inheritance(usize::from(spec.blond[0]) + usize::from(spec.blond[1])),
    );
    ui.label(RichText::new(tr("Альбинизм")).strong());
    ui.horizontal_wrapped(|ui| {
        for (copies, label) in [
            ([false, false], "A/A"),
            ([false, true], "A/a"),
            ([true, false], "a/A"),
            ([true, true], "a/a"),
        ] {
            ui.selectable_value(&mut spec.albino, copies, label);
        }
    });
    small(
        ui,
        tr(
            "Красные глаза появляются при двух копиях a. Рыба A/a выглядит обычно и может передать a потомству.",
        ),
    );
    ui.label(RichText::new(tr("Лютино")).strong());
    ui.horizontal_wrapped(|ui| {
        for (copies, label) in [
            ([false, false], "L/L"),
            ([false, true], "L/l"),
            ([true, false], "l/L"),
            ([true, true], "l/l"),
        ] {
            ui.selectable_value(&mut spec.lutino, copies, label);
        }
    });
    small(
        ui,
        tr(
            "Две копии l дают винно-красные глаза. Если у рыбы также a/a, в игре видны светло-красные глаза альбиноса.",
        ),
    );
    ui.strong("Asian Blau (R/r)");
    ui.horizontal_wrapped(|ui| {
        for (copies, label) in [
            ([false, false], "RR"),
            ([false, true], "Rr"),
            ([true, false], "rR"),
            ([true, true], "rr"),
        ] {
            ui.selectable_value(&mut spec.asian_blau, copies, label);
        }
        if let Some(colour) = spec.grass_colour() {
            small(ui, colour.label());
        }
    });
    small(
        ui,
        tr(
            "Для окраски Grass включите Gra на X. Две копии r скрывают крап, и рыба по-прежнему может передать Gra потомству.",
        ),
    );
    ui.label(RichText::new(tr("Фон по Сторожеву")).strong());
    small(
        ui,
        tr("Две копии каждого локуса идут от матери и от отца. Знак ? означает неизвестную копию."),
    );
    egui::Grid::new("designer-background")
        .spacing(vec2(7., 3.))
        .show(ui, |ui| {
            ui.label(tr("Локус"));
            ui.label(tr("От матери"));
            ui.label(tr("От отца"));
            ui.end_row();
            for (i, gene) in ['M', 'G', 'E', 'X'].into_iter().enumerate() {
                ui.label(if gene == 'X' {
                    tr("X фона").to_owned()
                } else {
                    gene.to_string()
                });
                for (copy, allele) in spec.background[i].iter_mut().enumerate() {
                    let text = |value: Option<bool>| match value {
                        None => "?".into(),
                        Some(false) => gene.to_string(),
                        Some(true) => gene.to_ascii_lowercase().to_string(),
                    };
                    egui::ComboBox::from_id_salt(("designer-allele", i, copy))
                        .width(42.)
                        .selected_text(text(*allele))
                        .show_ui(ui, |ui| {
                            for value in [Some(false), Some(true), None] {
                                ui.selectable_value(allele, value, text(value));
                            }
                        });
                }
                ui.end_row();
            }
        });
    ui.label(RichText::new(tr("Половые хромосомы")).strong());
    egui::Grid::new("designer-sex")
        .spacing(vec2(12., 3.))
        .show(ui, |ui| {
            ui.label(tr("Фактор"));
            ui.label(tr("X матери"))
                .on_hover_text(tr("Копия, которую эта рыба получила от своей матери."));
            ui.label(if spec.sex == Sex::Dam {
                tr("X отца")
            } else {
                tr("Y отца")
            })
            .on_hover_text(tr("От отца дочь получает X, а сын получает Y."));
            ui.end_row();
            ui.label(tr("Хвост Var"));
            for (i, v) in spec.var.iter_mut().enumerate() {
                ui.push_id(("var", i), |ui| ui.checkbox(v, ""));
            }
            ui.end_row();
            ui.label(tr("Малинка"));
            ui.push_id("malinka-x", |ui| ui.checkbox(&mut spec.malinka[0], ""));
            if spec.sex == Sex::Dam {
                ui.push_id("malinka-xx", |ui| ui.checkbox(&mut spec.malinka[1], ""));
            } else {
                ui.label("—");
            }
            ui.end_row();
            ui.label(tr("Рисунок Grass (Gra)"));
            ui.push_id("grass-x", |ui| ui.checkbox(&mut spec.grass[0], ""));
            if spec.sex == Sex::Dam {
                ui.push_id("grass-xx", |ui| ui.checkbox(&mut spec.grass[1], ""));
            } else {
                ui.label("—");
            }
            ui.end_row();
            ui.label(guppy_garden::localization::pick(
                "Получёрный рисунок C1 (Hb)",
                "C1 half-black (Hb)",
            ));
            ui.push_id("rose-hb-x", |ui| {
                ui.checkbox(&mut spec.rose_half_black[0], "")
            });
            if spec.sex == Sex::Dam {
                ui.push_id("rose-hb-xx", |ui| {
                    ui.checkbox(&mut spec.rose_half_black[1], "")
                });
            } else {
                ui.label("—");
            }
            ui.end_row();
            if spec.sex == Sex::Sire {
                ui.label(tr("Пятно maculatus"));
                ui.label("—");
                ui.checkbox(&mut spec.maculatus, "");
                ui.end_row();
                ui.label(guppy_garden::localization::pick(
                    "Отлив Сильверадо C1 (Sr)",
                    "C1 Silverado sheen (Sr)",
                ));
                ui.label("—");
                ui.checkbox(&mut spec.silverado_red, "");
                ui.end_row();
            }
        });
    crate::appearance::collapsing_wrapped(
        ui,
        tr("Телосложение и спинной плавник"),
        |ui| {
            small(
                ui,
                tr(
                    "Два наследуемых значения на промер. У самок и самцов они проявляются по-разному. Проценты даны от длины корпуса.",
                ),
            );
            egui::Grid::new("designer-measures").show(ui, |ui| {
                ui.label(tr("Промер"));
                ui.label(tr("Копия 1"));
                ui.label(tr("Копия 2"));
                ui.end_row();
                for measure in BodyMeasure::ALL {
                    let mut alleles = spec.body_alleles(measure);
                    ui.label(measure.label());
                    let a = ui
                        .add(egui::DragValue::new(&mut alleles[0]).range(measure.range()))
                        .changed();
                    let b = ui
                        .add(egui::DragValue::new(&mut alleles[1]).range(measure.range()))
                        .changed();
                    if a || b {
                        let _ = spec.set_body_alleles(measure, alleles);
                    }
                    ui.end_row();
                }
            });
        },
    );
}

fn portrait(ui: &mut Ui, design: &mut Editor, t: f32) {
    let Ok(genome) = design.spec.build() else {
        ui.label(tr("Проверьте сочетание половых хромосом."));
        return;
    };
    let sex = design.spec.sex;
    let look = genome.appearance(sex);
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(
        vec2(width, (width * 0.40).clamp(130., 230.)),
        egui::Sense::hover(),
    );
    let p = ui.painter_at(rect);
    aquarium::observation_water(&p, rect, t);
    fish_art::line_portrait(
        &p,
        sex,
        look,
        rect.center(),
        (width * 0.33).min(rect.height() * 0.8),
        t,
    );
    ui.strong(if look.blond {
        tr("Светлый фон blond")
    } else {
        tr("Обычный фон по локусу blond")
    });
    ui.label(look.description());
    ui.label(genome.genotype_description(sex));
    small(
        ui,
        &guppy_garden::localized_format!(
            "Корпус {} мм · высота {}%. Хвост {}% · угол {}°. Спинной плавник · высота {}%, длина {}%. Анальный {}, грудные {}, брюшные {}%.",
            "Body {} mm · depth {}%. Tail {}% · angle {}°. Dorsal fin · height {}%, length {}%. Anal {}, pectoral {}, pelvic {}%.",
            look.body_length_mm,
            look.body_depth_pct,
            look.tail_length,
            look.tail_angle,
            look.dorsal_height_pct,
            look.dorsal_length_pct,
            look.anal_scale_pct,
            look.pectoral_scale_pct,
            look.pelvic_scale_pct
        ),
    );
    ui.strong(tr("Сравнение с выставочным стандартом"));
    field_guide::standard_comparison(ui, design.standard, look, f32::from(look.body_length_mm));
}
