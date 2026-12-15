use super::{photo::Photo, *};
use VisualMeasure as M;
use fish_art::InspectionAngle;
use guppy_garden::lineage::DecorativeSpot;
use guppy_garden::localization::pick;
#[cfg(test)]
mod tests;

#[derive(Default, Copy, Clone, PartialEq, Eq)]
enum Panel {
    #[default]
    All,
    Body,
    Fins,
    Colour,
    Pattern,
    Spots,
    Standard,
}

#[derive(Default)]
pub(super) struct Studio {
    panel: Panel,
    photo: Option<Photo>,
    error: Option<&'static str>,
    region: Option<ColorRegion>,
    angle: InspectionAngle,
    animate: bool,
    compare_lengths: bool,
    spot: usize,
    undo: Vec<GenotypeSpec>,
    redo: Vec<GenotypeSpec>,
    dragging: bool,
}

impl Studio {
    fn history(&mut self, ui: &mut Ui, spec: &mut GenotypeSpec) {
        if ui
            .add_enabled(
                !self.undo.is_empty(),
                egui::Button::new(pick("Отменить", "Undo")),
            )
            .clicked()
            && let Some(old) = self.undo.pop()
        {
            self.redo.push(std::mem::replace(spec, old));
        }
        if ui
            .add_enabled(
                !self.redo.is_empty(),
                egui::Button::new(pick("Повторить", "Redo")),
            )
            .clicked()
            && let Some(next) = self.redo.pop()
        {
            self.undo.push(std::mem::replace(spec, next));
        }
    }

    fn side(&self) -> InspectionAngle {
        if self.photo.as_ref().is_some_and(Photo::faces_left) {
            InspectionAngle::LEFT
        } else {
            Default::default()
        }
    }

    fn source(&mut self, ui: &mut Ui, spec: &mut GenotypeSpec) {
        let mut result = photo_io::pick_photo(ui);
        if ui
            .button(pick("Образец", "Example"))
            .on_hover_text(pick(
                "Встроенное фото выбранного пола",
                "Bundled photo for the selected sex",
            ))
            .clicked()
        {
            result = Some(Ok(photo::example(spec.sex)));
        }
        match result {
            Some(Ok(image)) => {
                self.photo = Some(Photo::new(ui.ctx(), image));
                self.angle = self.side();
                self.error = None;
            }
            Some(Err(message)) => self.error = Some(message),
            None => {}
        }
        if self.photo.is_some() && ui.button(pick("Убрать", "Clear")).clicked() {
            self.photo = None;
            self.error = None;
            self.angle = self.side();
        }
        if let Some(photo) = &mut self.photo {
            ui.separator();
            ui.selectable_value(&mut photo.guides, true, pick("Контур", "Outline"));
            ui.selectable_value(&mut photo.guides, false, pick("Пипетка", "Sampler"));
            if photo.guides {
                if ui.button(pick("Отразить точки", "Flip points")).clicked() {
                    photo.reflect_guides();
                }
            } else if self.panel == Panel::Spots {
                ui.label(format!("{} {}", pick("Пятно", "Spot"), self.spot + 1));
            } else {
                let region = self.region.get_or_insert(ColorRegion::Body);
                egui::ComboBox::from_id_salt("sample-region")
                    .selected_text(region.label())
                    .show_ui(ui, |ui| {
                        for r in ColorRegion::ALL {
                            ui.selectable_value(region, r, r.label());
                        }
                    });
            }
            let hint = pick(
                "Высота тела, форма, длина и угол хвоста, форма, высота и длина спинного плавника. Проверьте точки на фото в профиль.",
                "Body depth, tail shape, length and angle, dorsal shape, height and length. Check the points on a side photo.",
            );
            if ui
                .add_enabled(
                    photo.valid(),
                    egui::Button::new(pick("Взять пропорции", "Fit shape")),
                )
                .on_hover_text(hint)
                .clicked()
            {
                photo.fit(spec);
                self.angle = if photo.faces_left() {
                    InspectionAngle::LEFT
                } else {
                    Default::default()
                };
            }
            if ui
                .add_enabled(
                    photo.valid(),
                    egui::Button::new(pick("Взять цвета", "Sample colours")),
                )
                .on_hover_text(pick(
                    "Голова, корпус, хвост и спинной плавник по точкам на фото.",
                    "Head, body, tail and dorsal from the marked photo.",
                ))
                .clicked()
            {
                photo.palette(spec);
            }
        } else {
            ui.weak(pick(
                "Перетащите фото одной рыбки в профиль · PNG / JPEG",
                "Drop a side photo of one fish · PNG / JPEG",
            ));
        }
    }

    fn preview(
        &mut self,
        ui: &mut Ui,
        look: Appearance,
        spec: &mut GenotypeSpec,
        standard: TailForm,
        height: f32,
        t: f32,
    ) {
        let sex = spec.sex;
        let time = if self.animate { t } else { 0. };
        ui.columns(2, |cols| {
            let ui = &mut cols[0];
            let view = vec2(ui.available_width(), height);
            let (rect, response) = ui.allocate_exact_size(view, egui::Sense::drag());
            if response.dragged() {
                self.angle.drag(response.drag_delta());
            }
            response
                .on_hover_cursor(egui::CursorIcon::Grab)
                .on_hover_text(pick("Потяните, чтобы повернуть", "Drag to rotate"));
            let painter = ui.painter_at(rect);
            aquarium::observation_water(&painter, rect, time);
            let size = |fish: Appearance, compare_lengths: bool| {
                let fit = fish_art::line_portrait_limit(sex, fish, view * 0.94);
                // Fit a 71 mm adult with this shape so length edits visibly
                // scale the specimen instead of zooming it back to full size.
                if compare_lengths {
                    fit * f32::from(fish.body_length_mm) / 71.
                } else {
                    fit
                }
            };
            fish_art::inspect_line(
                &painter,
                sex,
                look,
                rect.center(),
                size(look, self.compare_lengths),
                fish_art::BroodAge::ADULT,
                self.angle,
                time,
            );
            crate::appearance::control_row(ui, |ui| {
                if ui.button(pick("Сбоку", "Side")).clicked() {
                    self.angle = self.side();
                }
                if ui.button(pick("Спереди", "Front")).clicked() {
                    self.angle = InspectionAngle::FRONT;
                }
                if ui.button(pick("Сверху", "Top")).clicked() {
                    self.angle = InspectionAngle::TOP;
                }
                if ui.button(pick("Снизу", "Bottom")).clicked() {
                    self.angle = InspectionAngle::BOTTOM;
                }
                if ui.button("180°").clicked() {
                    self.angle.turn_around();
                }
                ui.toggle_value(&mut self.animate, pick("Плыть", "Swim"));
                ui.toggle_value(&mut self.compare_lengths, pick("Длина", "Length"))
                    .on_hover_text(pick(
                        "Показать изменение длины в масштабе до 71 мм. Выключите для увеличения.",
                        "Scale by body length up to 71 mm. Turn off to zoom to fit.",
                    ));
            });
            let ui = &mut cols[1];
            let view = vec2(ui.available_width(), height);
            let (rect, _) = ui.allocate_exact_size(view, egui::Sense::hover());
            if let Some(photo) = &mut self.photo {
                if let Some(rgb) = photo.draw(ui, rect) {
                    if self.panel == Panel::Spots {
                        let spot = look.spots[self.spot].unwrap_or_else(new_spot);
                        spec.set_spot(self.spot, Some(DecorativeSpot { rgb, ..spot }));
                    } else {
                        spec.set_region_color(self.region.unwrap_or(ColorRegion::Body), rgb);
                    }
                }
                small(ui, photo.hint());
            } else {
                let mut reference = GenotypeSpec::from_strain(Strain::BackgroundGrey, sex);
                reference.set_tail_form(standard);
                let reference = reference.build().unwrap().appearance(sex);
                let painter = ui.painter_at(rect);
                aquarium::observation_water(&painter, rect, time);
                fish_art::line_portrait(
                    &painter,
                    sex,
                    reference,
                    rect.center(),
                    size(reference, self.compare_lengths),
                    time,
                );
                small(
                    ui,
                    &format!("{} · {}", tr("Стандарт выставки"), standard.label()),
                );
            }
        });
    }
}

#[derive(Clone, Copy)]
enum Action {
    Close,
    Switch(Strain, Sex),
}

pub(crate) struct AtlasEditor {
    strain: Strain,
    pub(crate) spec: GenotypeSpec,
    pub(crate) standard: TailForm,
    studio: Studio,
    initial_photo: bool,
    pending: Option<Action>,
    message: String,
}

impl AtlasEditor {
    pub(crate) fn new(
        catalogue: &crate::atlas_models::Catalogue,
        strain: Strain,
        sex: Sex,
    ) -> Self {
        let spec = catalogue.spec(strain, sex);
        let standard = spec
            .build()
            .expect("validated catalogue model")
            .appearance(sex)
            .tail_form;
        Self {
            strain,
            spec,
            standard,
            studio: Default::default(),
            initial_photo: true,
            pending: None,
            message: String::new(),
        }
    }

    pub(crate) fn target(&self) -> (Strain, Sex) {
        (self.strain, self.spec.sex)
    }

    pub(crate) fn confirm_navigation(&mut self, target: Option<(Strain, Sex)>) {
        self.pending = Some(match target {
            Some((strain, sex)) => Action::Switch(strain, sex),
            None => Action::Close,
        });
    }

    pub(crate) fn show_studio(
        &mut self,
        ui: &mut Ui,
        t: f32,
        catalogue: &mut crate::atlas_models::Catalogue,
        guide: &field_guide::GuidePage,
    ) -> bool {
        crate::appearance::studio_type(ui);
        // The game theme has taller toolbar buttons than egui's defaults.
        // Keep the editor rows compact even when that toolbar is pinned.
        ui.spacing_mut().item_spacing = vec2(6., 3.);
        ui.spacing_mut().button_padding = vec2(6., 2.);
        ui.spacing_mut().interact_size.y = 23.;
        if std::mem::take(&mut self.initial_photo)
            && guide
                .edit_target()
                .is_some_and(|(strain, _)| strain == self.strain)
            && let Some(image) = guide.edit_photo()
        {
            self.studio.photo = Some(Photo::new(ui.ctx(), image));
            self.studio.angle = self.studio.side();
        }
        let (strain, sex) = self.target();
        let original = GenotypeSpec::from_strain(strain, sex);
        let saved = catalogue.spec(strain, sex);
        let mut action = None;
        let mut save = false;
        let mut restore = false;
        crate::appearance::control_row(ui, |ui| {
            if ui.button(pick("К атласу", "Back to atlas")).clicked() {
                action = Some(Action::Close);
            }
            ui.strong(pick("Игровая модель", "Game model"));
            let mut selected = strain;
            egui::ComboBox::from_id_salt("atlas-editor-strain")
                .width(230.)
                .truncate()
                .selected_text(strain.label())
                .show_ui(ui, |ui| {
                    super::super::records::strain_options(ui, &mut selected);
                })
                .response
                .on_hover_text(strain.label());
            if selected != strain {
                action = Some(Action::Switch(selected, sex));
            }
            for option in [Sex::Dam, Sex::Sire] {
                if ui.selectable_label(option == sex, option.label()).clicked() && option != sex {
                    action = Some(Action::Switch(strain, option));
                }
            }
        });
        crate::appearance::control_row(ui, |ui| {
            let previous = self.spec;
            self.studio.history(ui, &mut self.spec);
            if self.spec != previous {
                self.message.clear();
                self.pending = None;
            }
            restore = ui
                .add_enabled(
                    self.spec != original,
                    egui::Button::new(pick("Исходная модель", "Original model")),
                )
                .on_hover_text(pick(
                    "Восстановить в черновике. Для сброса правок нажмите «Сохранить модель».",
                    "Restore the original draft. Save the model to clear the override.",
                ))
                .clicked();
            save = ui
                .add_enabled(
                    self.spec != saved && catalogue.models.load_error().is_none(),
                    egui::Button::new(pick("Сохранить модель", "Save model")),
                )
                .clicked();
            if !catalogue.models.is_persistent() && catalogue.models.load_error().is_none() {
                ui.weak(pick("Только на этот сеанс", "This session only"));
            }
            if self.spec != saved {
                ui.weak(pick("Есть изменения", "Unsaved changes"));
            } else if !self.message.is_empty() {
                ui.label(&self.message);
            }
        });
        if let Some(error) = catalogue.models.load_error() {
            ui.colored_label(ui.visuals().error_fg_color, error);
        }
        if save {
            let update = (self.spec != original).then_some(self.spec);
            match catalogue.write(strain, sex, update) {
                Ok(()) => {
                    self.pending = None;
                    self.message = if !catalogue.models.is_persistent() {
                        pick("Применено", "Applied")
                    } else if update.is_some() {
                        pick("Модель сохранена", "Model saved")
                    } else {
                        pick("Исходная модель восстановлена", "Original model restored")
                    }
                    .into();
                }
                Err(e) => {
                    self.message = format!("{} · {e}", pick("Не удалось сохранить", "Save failed"))
                }
            }
        }
        if !self.message.is_empty() && self.spec != catalogue.spec(strain, sex) {
            ui.colored_label(ui.visuals().error_fg_color, &self.message);
        }
        if self.spec != saved && action.is_some() {
            self.pending = action.take();
        }
        if let Some(next) = self.pending {
            crate::appearance::control_row(ui, |ui| {
                ui.label(pick(
                    "Отбросить несохранённые изменения?",
                    "Discard unsaved changes?",
                ));
                if ui.button(pick("Отбросить", "Discard")).clicked() {
                    action = Some(next);
                }
                if ui.button(pick("Остаться", "Stay")).clicked() {
                    self.pending = None;
                }
            });
        }
        if let Some(action) = action {
            match action {
                Action::Close => return true,
                Action::Switch(target, sex) => {
                    let mut next = Self::new(catalogue, target, sex);
                    if target == strain {
                        next.studio.photo = self.studio.photo.take();
                        next.initial_photo = false;
                        next.studio.angle = next.studio.side();
                        next.studio.panel = self.studio.panel;
                    }
                    *self = next;
                    ui.ctx().request_repaint();
                    return false;
                }
            }
        }
        let studio = &mut self.studio;
        let spec = &mut self.spec;
        let before = *spec;
        if restore {
            *spec = original;
        }
        crate::appearance::control_row(ui, |ui| studio.source(ui, spec));
        if let Some(error) = studio.error {
            ui.colored_label(ui.visuals().error_fg_color, error);
        }
        let Ok(genome) = spec.build() else {
            ui.label(tr("Проверьте сочетание половых хромосом."));
            return false;
        };
        let look = genome.appearance(spec.sex);
        let row = crate::appearance::control_row_height(ui) + ui.spacing().item_spacing.y;
        let wide = ui.available_width() >= 1170. && ui.available_height() >= 19. * row + 130.;
        let current = if !wide && studio.panel == Panel::All {
            Panel::Body
        } else {
            studio.panel
        };
        let reserve = match current {
            Panel::All => 19. * row + 26.,
            Panel::Fins | Panel::Pattern => 9. * row + 38.,
            _ => 7. * row + 38.,
        };
        let height = (ui.available_height() - reserve)
            .clamp(100., (ui.available_width() * 0.30).clamp(150., 390.));
        studio.preview(ui, look, spec, self.standard, height, t);
        ui.separator();
        crate::appearance::control_row(ui, |ui| {
            for (panel, label) in [
                (Panel::All, pick("Все", "All")),
                (Panel::Body, pick("Тело и голова", "Body and head")),
                (Panel::Fins, pick("Плавники", "Fins")),
                (Panel::Colour, pick("Окраска", "Colours")),
                (Panel::Pattern, pick("Узоры", "Patterns")),
                (Panel::Spots, pick("Пятна", "Spots")),
                (
                    Panel::Standard,
                    pick(
                        "Сравнение с выставочным стандартом",
                        "Compare with show standard",
                    ),
                ),
            ] {
                if !wide && panel == Panel::All {
                    continue;
                }
                if ui.selectable_label(current == panel, label).clicked() {
                    studio.panel = panel;
                    if let Some(photo) = studio.photo.as_mut() {
                        photo.guides = !matches!(panel, Panel::Colour | Panel::Spots);
                    }
                }
            }
        });
        small(
            ui,
            &guppy_garden::localized_format!(
                "Корпус {} мм · высота {}%    Хвост {}% · {}°    Спинной {} × {}%    Анальный {}% · грудные {}% · брюшные {}%",
                "Body {} mm · depth {}%    Tail {}% · {}°    Dorsal {} × {}%    Anal {}% · pectoral {}% · pelvic {}%",
                look.body_length_mm,
                look.body_depth_pct,
                look.tail_length,
                look.tail_angle,
                look.dorsal_length_pct,
                look.dorsal_height_pct,
                look.anal_scale_pct,
                look.pectoral_scale_pct,
                look.pelvic_scale_pct
            ),
        );
        // Keep the specimen, reference, tabs and save action fixed even at high UI zoom.
        egui::ScrollArea::vertical()
            .id_salt(("fish-settings", current as u8))
            .auto_shrink([false, false])
            .show(ui, |ui| match current {
                Panel::All => {
                    ui.columns(3, |cols| {
                        sliders(
                            &mut cols[0],
                            spec,
                            &[
                                M::BodyLength,
                                M::BodyDepth,
                                M::BodyWidth,
                                M::Peduncle,
                                M::HeadLength,
                                M::HeadDepth,
                                M::HeadWidth,
                            ],
                        );
                        fin_forms(&mut cols[0], spec, look);
                        sliders(&mut cols[1], spec, FIN_MEASURES);
                        cols[2].strong(pick("Окраска", "Colours"));
                        for region in ColorRegion::ALL {
                            region_colour(&mut cols[2], spec, look, studio, region);
                        }
                    });
                    ui.separator();
                    markings::controls(ui, spec);
                }
                Panel::Body => ui.columns(2, |cols| {
                    sliders(
                        &mut cols[0],
                        spec,
                        &[M::BodyLength, M::BodyDepth, M::BodyWidth, M::Peduncle],
                    );
                    sliders(
                        &mut cols[1],
                        spec,
                        &[M::HeadLength, M::HeadDepth, M::HeadWidth],
                    );
                    small(
                        &mut cols[1],
                        pick(
                            "Для проверки ширины выберите вид сверху.",
                            "Check width in the top view.",
                        ),
                    );
                }),
                Panel::Fins => fins(ui, spec, look),
                Panel::Colour => colours(ui, spec, look, studio),
                Panel::Pattern => markings::controls(ui, spec),
                Panel::Spots => spots(ui, spec, look, &mut studio.spot),
                Panel::Standard => {
                    crate::appearance::control_row(ui, |ui| {
                        ui.label(tr("Стандарт выставки"));
                        egui::ComboBox::from_id_salt("appearance-standard")
                            .selected_text(self.standard.label())
                            .show_ui(ui, |ui| {
                                for &form in TailForm::ALL {
                                    ui.selectable_value(&mut self.standard, form, form.label());
                                }
                            });
                    });
                    field_guide::standard_comparison(
                        ui,
                        self.standard,
                        look,
                        look.body_length_mm as f32,
                    );
                }
            });
        let down = ui.input(|i| i.pointer.primary_down());
        if *spec != before {
            self.message.clear();
            if !studio.dragging {
                if studio.undo.len() == 48 {
                    studio.undo.remove(0);
                }
                studio.undo.push(before);
                studio.redo.clear();
            }
            studio.dragging = down;
            ui.ctx().request_repaint();
        }
        if !down {
            studio.dragging = false;
        }
        false
    }
}

fn new_spot() -> DecorativeSpot {
    DecorativeSpot {
        region: ColorRegion::Body,
        center: [50, 50],
        radii: [6, 14],
        rgb: [20, 24, 29],
    }
}

fn spots(ui: &mut Ui, spec: &mut GenotypeSpec, look: Appearance, index: &mut usize) {
    crate::appearance::control_row(ui, |ui| {
        ui.strong(pick("Пятно", "Spot"));
        for (i, spot) in look.spots.iter().enumerate() {
            let label = if spot.is_some() {
                format!("{} •", i + 1)
            } else {
                (i + 1).to_string()
            };
            ui.selectable_value(index, i, label);
        }
        if look.spots[*index].is_some() {
            if ui.button(pick("Удалить пятно", "Remove spot")).clicked() {
                spec.set_spot(*index, None);
            }
        } else if ui.button(pick("Добавить пятно", "Add spot")).clicked() {
            spec.set_spot(*index, Some(new_spot()));
        }
    });
    let Some(mut spot) = look.spots[*index] else {
        small(
            ui,
            pick(
                "Добавьте пятно или возьмите его цвет пипеткой с фотографии.",
                "Add a spot or sample its colour from the photograph.",
            ),
        );
        return;
    };
    let initial = spot;
    crate::appearance::control_row(ui, |ui| {
        ui.color_edit_button_srgb(&mut spot.rgb);
        for region in ColorRegion::ALL {
            ui.selectable_value(&mut spot.region, region, region.label());
        }
    });
    if spot.region == ColorRegion::Head && initial.region != spot.region && spot.center == [50, 50]
    {
        spot.center = [23, 45];
    }
    ui.columns(2, |cols| {
        for (i, col) in cols.iter_mut().enumerate() {
            col.spacing_mut().slider_width = (col.available_width() * 0.5).clamp(65., 280.);
            col.add(
                egui::Slider::new(&mut spot.center[i], 0..=100)
                    .text([pick("Вдоль", "Along"), pick("Поперёк", "Across")][i]),
            );
            col.add(egui::Slider::new(&mut spot.radii[i], 1..=60).text(
                [
                    pick("Радиус по длине", "Length radius"),
                    pick("Радиус по высоте", "Height radius"),
                ][i],
            ));
        }
    });
    if spot != initial {
        spec.set_spot(*index, Some(spot));
    }
}

fn sliders(ui: &mut Ui, spec: &mut GenotypeSpec, measures: &[M]) {
    for &measure in measures {
        ui.push_id(measure as u8, |ui| {
            let mut value = displayed_measure(spec, measure);
            let range = displayed_range(spec, measure);
            ui.horizontal(|ui| {
                let width = ui.available_width();
                let label = measure.label();
                ui.add_sized(
                    vec2((width * 0.49).min(210.), ui.spacing().interact_size.y),
                    egui::Label::new(label).halign(egui::Align::Min).truncate(),
                )
                .on_hover_text(label);
                ui.spacing_mut().slider_width = (ui.available_width() - 62.).max(40.);
                if ui
                    .add(egui::Slider::new(&mut value, range).clamping(egui::SliderClamping::Edits))
                    .changed()
                {
                    set_displayed_measure(spec, measure, value);
                }
            });
        });
    }
}

const FIN_MEASURES: &[M] = &[
    M::TailLength,
    M::TailAngle,
    M::DorsalHeight,
    M::DorsalLength,
    M::AnalScale,
    M::AnalSpread,
    M::PectoralScale,
    M::PectoralSpread,
    M::PelvicScale,
    M::PelvicSpread,
];

fn fin_forms(ui: &mut Ui, spec: &mut GenotypeSpec, look: Appearance) {
    ui.horizontal(|ui| {
        ui.label(tr("Форма хвоста"));
        egui::ComboBox::from_id_salt("appearance-tail-form")
            .width(ui.available_width().min(250.))
            .truncate()
            .selected_text(look.tail_form.label())
            .show_ui(ui, |ui| {
                for &form in TailForm::ALL {
                    if ui
                        .selectable_label(look.tail_form == form, form.label())
                        .clicked()
                    {
                        spec.set_tail_form(form);
                    }
                }
            });
    });
    ui.horizontal(|ui| {
        ui.label(pick("Спинной", "Dorsal"));
        egui::ComboBox::from_id_salt("appearance-dorsal-form")
            .width(ui.available_width().min(250.))
            .truncate()
            .selected_text(look.dorsal_form.label())
            .show_ui(ui, |ui| {
                for &form in DorsalForm::ALL {
                    if dorsal_form_option(ui, look.dorsal_form, form) {
                        spec.set_dorsal_form(form);
                    }
                }
            });
    });
}

fn fins(ui: &mut Ui, spec: &mut GenotypeSpec, look: Appearance) {
    ui.columns(2, |cols| {
        fin_forms(&mut cols[0], spec, look);
        sliders(&mut cols[0], spec, &FIN_MEASURES[..4]);
        sliders(&mut cols[1], spec, &FIN_MEASURES[4..]);
    });
}

fn region_colour(
    ui: &mut Ui,
    spec: &mut GenotypeSpec,
    look: Appearance,
    studio: &mut Studio,
    region: ColorRegion,
) {
    let mut rgb = look.region_color(region);
    ui.horizontal(|ui| {
        if ui.color_edit_button_srgb(&mut rgb).changed() {
            spec.set_region_color(region, rgb);
        }
        if let Some(photo) = &mut studio.photo {
            if ui
                .selectable_label(
                    !photo.guides && studio.region.unwrap_or(ColorRegion::Body) == region,
                    region.label(),
                )
                .clicked()
            {
                studio.region = Some(region);
                photo.guides = false;
            }
        } else {
            ui.label(region.label());
        }
        ui.weak(format!("#{:02X}{:02X}{:02X}", rgb[0], rgb[1], rgb[2]));
    });
}

fn colours(ui: &mut Ui, spec: &mut GenotypeSpec, look: Appearance, studio: &mut Studio) {
    ui.columns(2, |cols| {
        for (i, region) in ColorRegion::ALL.into_iter().enumerate() {
            region_colour(&mut cols[i / 4], spec, look, studio, region);
        }
        if studio.photo.is_some() {
            small(
                &mut cols[1],
                pick(
                    "Выберите область и укажите её цвет на фото.",
                    "Select a region and sample it from the photo.",
                ),
            );
        }
    });
}
