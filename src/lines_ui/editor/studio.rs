use super::{photo::{Mode, Photo}, *};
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

type Change = (GenotypeSpec, Option<photo::GuideState>);

#[derive(Default)]
pub(super) struct Studio {
    panel: Panel,
    photo: Option<Photo>,
    sample: bool,
    previous_photo: Option<Photo>,
    error: Option<&'static str>,
    region: Option<ColorRegion>,
    sample_fins: Option<[bool; 5]>,
    angle: InspectionAngle,
    animate: bool,
    compare_lengths: bool,
    compare_saved: bool,
    spot: usize,
    isolate_spot: bool,
    undo: Vec<Change>,
    redo: Vec<Change>,
    dragging: bool,
}

impl Studio {
    fn exchange(&mut self, spec: &mut GenotypeSpec, (saved, state): Change) -> Change {
        let current = (std::mem::replace(spec, saved), self.photo.as_ref().map(Photo::state));
        if let (Some(photo), Some(state)) = (&mut self.photo, state) {
            photo.restore(state);
        }
        current
    }

    fn history(&mut self, ui: &mut Ui, spec: &mut GenotypeSpec) {
        // Text fields keep their own undo stack; a live point drag stays one action.
        let shortcuts = !ui.ctx().wants_keyboard_input()
            && !ui.input(|i| i.pointer.primary_down());
        let (undo_key, redo_key) = if shortcuts {
            ui.input_mut(|i| {
                let redo = i.consume_shortcut(&egui::KeyboardShortcut::new(
                    egui::Modifiers::COMMAND | egui::Modifiers::SHIFT, egui::Key::Z,
                )) || i.consume_shortcut(&egui::KeyboardShortcut::new(
                    egui::Modifiers::COMMAND, egui::Key::Y,
                ));
                let undo = i.consume_shortcut(&egui::KeyboardShortcut::new(
                    egui::Modifiers::COMMAND, egui::Key::Z,
                ));
                (undo, redo)
            })
        } else {
            (false, false)
        };
        let undo = ui
            .add_enabled(
                !self.undo.is_empty(),
                egui::Button::new(pick("Отменить", "Undo")),
            )
            .on_hover_text("Ctrl+Z")
            .clicked();
        if (undo || undo_key) && let Some(old) = self.undo.pop() {
            let current = self.exchange(spec, old);
            self.redo.push(current);
        }
        let redo = ui
            .add_enabled(
                !self.redo.is_empty(),
                egui::Button::new(pick("Повторить", "Redo")),
            )
            .on_hover_text("Ctrl+Y / Ctrl+Shift+Z")
            .clicked();
        if (redo || redo_key) && let Some(next) = self.redo.pop() {
            let current = self.exchange(spec, next);
            self.undo.push(current);
        }
    }

    fn side(&self) -> InspectionAngle {
        if self.photo.as_ref().is_some_and(Photo::faces_left) {
            InspectionAngle::LEFT
        } else {
            Default::default()
        }
    }

    fn show_sample(&mut self, ctx: &egui::Context, guide: &field_guide::GuidePage,
                   strain: Strain, spec: &GenotypeSpec) {
        if !self.sample {
            self.previous_photo = self.photo.take();
            self.photo = guide.model_photo(strain, spec.sex).map(|image| Photo::new(ctx, image, spec));
            self.sample = true;
        }
        if let Some(photo) = &mut self.photo {
            photo.mode = Mode::Original;
            self.angle = self.side();
        }
        self.error = None;
    }

    fn source(&mut self, ui: &mut Ui, spec: &mut GenotypeSpec,
              guide: &field_guide::GuidePage, strain: Strain) {
        let result = photo_io::pick_photo(ui);
        if ui
            .selectable_label(self.sample && self.photo.as_ref().is_none_or(|p| p.mode == Mode::Original),
                              pick("Образец", "Example"))
            .on_hover_text(pick(
                "Исходное фото выбранной линии и пола из атласа без разметки",
                "Original atlas photo for this strain and sex without landmarks",
            ))
            .clicked()
        {
            self.show_sample(ui.ctx(), guide, strain, spec);
        }
        match result {
            Some(Ok(image)) => {
                let photo = Photo::new(ui.ctx(), image, spec);
                self.photo = Some(photo);
                self.sample = false;
                self.previous_photo = None;
                self.angle = self.side();
                self.error = None;
            }
            Some(Err(message)) => self.error = Some(message),
            None => {}
        }
        if self.sample && self.previous_photo.is_some()
            && ui.button(pick("К прежнему фото", "Previous photo")).clicked()
        {
            self.photo = self.previous_photo.take();
            self.sample = false;
            self.angle = self.side();
            self.error = None;
        }
        if (self.photo.is_some() || self.sample) && ui.button(pick("Убрать", "Clear")).clicked() {
            self.photo = None;
            self.previous_photo = None;
            self.sample = false;
            self.error = None;
            self.angle = self.side();
        }
        if let Some(photo) = &mut self.photo {
            ui.separator();
            if !self.sample {
                ui.selectable_value(&mut photo.mode, Mode::Original, pick("Фото", "Photo"));
            }
            if ui.selectable_value(&mut photo.mode, Mode::Outline, pick("Контур", "Outline")).clicked() {
                photo.hide_guides = false;
            }
            ui.selectable_value(&mut photo.mode, Mode::Sampler, pick("Пипетка", "Sampler"));
            if photo.mode == Mode::Original {
                return;
            }
            photo.view_controls(ui);
            if photo.mode == Mode::Sampler {
                photo.sampler_controls(ui);
            }
            if photo.mode == Mode::Outline {
                photo.parts(ui, spec);
                if ui.button(pick("Отразить точки", "Flip points")).clicked() {
                    photo.reflect_guides();
                }
            } else if self.panel == Panel::Spots {
                ui.label(format!("{} {}", pick("Пятно", "Spot"), self.spot + 1));
            } else {
                let region = self.region.get_or_insert(ColorRegion::Body);
                let label = if let Some(selected) = self.sample_fins {
                    let count = selected.into_iter().filter(|&active| active).count();
                    guppy_garden::localized_format!("Плавники · {count}/5", "Fins · {count}/5")
                } else {
                    region.label().to_owned()
                };
                egui::ComboBox::from_id_salt("sample-region")
                    .height(420.)
                    .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
                    .selected_text(label)
                    .show_ui(ui, |ui| {
                        for r in ColorRegion::ALL {
                            if ui.selectable_label(self.sample_fins.is_none() && *region == r, r.label()).clicked() {
                                *region = r;
                                self.sample_fins = None;
                                ui.close();
                            }
                        }
                        ui.separator();
                        if ui.selectable_label(
                            self.sample_fins.is_some(),
                            pick("Группа плавников", "Fin group"),
                        ).clicked() {
                            self.sample_fins.get_or_insert([true; 5]);
                        }
                        let mut selected = self.sample_fins.unwrap_or([true; 5]);
                        let before = selected;
                        fin_checkboxes(ui, &mut selected);
                        if selected != before {
                            self.sample_fins = Some(selected);
                        }
                        if !selected.iter().any(|&active| active) {
                            ui.weak(pick("Выберите хотя бы один плавник.", "Select at least one fin."));
                        }
                    });
            }
            let hint = if photo.measured_sample() {
                pick(
                    "Перенести разметку фото. Для выбранных плавников контур и лучи будут заменены. Действие можно отменить.",
                    "Fit the photo guides. This replaces the selected fins’ outlines and rays. You can undo it.",
                )
            } else {
                pick(
                    "Перенести выбранную часть. «Все точки» переносит высоту корпуса, отмеченные промеры и все пять контуров плавников.",
                    "Apply the selected part. All points applies body depth, adjusted measurements and all five fin outlines.",
                )
            };
            if ui
                .button(pick("Взять пропорции", "Fit shape"))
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
            if photo.mode == Mode::Outline && ui
                .button(pick("Взять цвета", "Sample colours"))
                .on_hover_text(pick(
                    "Взять оттенок внутри выбранного контура. «Все точки» переносит цвета головы, тела и пяти плавников.",
                    "Sample inside the selected outline. All points samples the head, body and all five fins.",
                ))
                .clicked()
            {
                photo.palette(spec);
            }
        } else if !self.sample {
            ui.weak(pick(
                "Перетащите фото одной рыбки в профиль · PNG / JPEG",
                "Drop a side photo of one fish · PNG / JPEG",
            ));
        }
    }

    fn portrait(
        &self,
        sex: Sex,
        draft: Appearance,
        saved: Option<Appearance>,
        view: egui::Vec2,
    ) -> (Appearance, f32) {
        let fit = |fish| fish_art::line_portrait_limit(sex, fish, view * 0.94);
        let mut scale = fit(draft);
        let mut fish = draft;
        if let Some(saved) = saved {
            scale = scale.min(fit(saved));
            if self.compare_saved {
                fish = saved;
            }
        }
        if self.panel == Panel::Spots && self.isolate_spot
            && !(self.compare_saved && saved.is_some())
            && let Some(selected) = fish.spots[self.spot]
        {
            fish.spots.fill(None);
            fish.spots[self.spot] = Some(selected);
        }
        // Fit a 71 mm adult so length edits visibly scale the specimen.
        if self.compare_lengths {
            scale *= f32::from(fish.dimension(M::BodyLength)) / 71.;
        }
        (fish, scale)
    }

    fn sample_readout(&self, ui: &mut Ui, look: Appearance, sampled: [u8; 3]) {
        let mut slots = ui.data(|data| data.get_temp::<[Option<[u8; 3]>; 8]>(pinned_colours_id()))
            .unwrap_or_default();
        if !slots.contains(&Some(sampled))
            && let Some(slot) = slots.iter_mut().find(|slot| slot.is_none())
            && !ui.ctx().wants_keyboard_input()
            && ui.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::P))
        {
            *slot = Some(sampled);
            ui.data_mut(|data| data.insert_temp(pinned_colours_id(), slots));
        }
        let current = if self.panel == Panel::Spots {
            look.spots[self.spot].map(|spot| spot.rgb)
        } else if let Some(selected) = self.sample_fins {
            let mut colours = FIN_REGIONS.into_iter().zip(selected)
                .filter(|&(_, active)| active)
                .map(|(region, _)| look.region_color(region));
            colours.next().filter(|&first| colours.all(|rgb| rgb == first))
        } else {
            Some(look.region_color(self.region.unwrap_or(ColorRegion::Body)))
        };
        let swatch = |ui: &mut Ui, [r, g, b]: [u8; 3]| {
            let (rect, _) = ui.allocate_exact_size(vec2(16., 16.), egui::Sense::hover());
            ui.painter().rect_filled(rect, 3., egui::Color32::from_rgb(r, g, b));
            ui.painter().rect_stroke(rect, 3., ui.visuals().widgets.inactive.bg_stroke, egui::StrokeKind::Inside);
            ui.monospace(format!("#{r:02X}{g:02X}{b:02X}"));
        };
        crate::appearance::control_row(ui, |ui| {
            if let Some(rgb) = current {
                swatch(ui, rgb);
            } else if self.panel == Panel::Spots {
                ui.label(pick("Новое пятно", "New spot"));
            } else if self.sample_fins == Some([false; 5]) {
                ui.label(pick("Выберите плавники", "Select fins"));
                return;
            } else {
                ui.label(pick("Разные цвета", "Mixed colours"));
            }
            ui.label("→");
            swatch(ui, sampled);
            let status = if slots.contains(&Some(sampled)) {
                pick("Закреплён", "Pinned")
            } else if slots.iter().all(Option::is_some) {
                pick("Палитра заполнена", "Palette full")
            } else {
                pick("P · Закрепить", "P · Pin")
            };
            ui.weak(status);
        });
    }

    fn sampled_model(&self, mut spec: GenotypeSpec, look: Appearance, rgb: [u8; 3]) -> GenotypeSpec {
        if self.panel == Panel::Spots {
            let spot = look.spots[self.spot].unwrap_or_else(new_spot);
            spec.set_spot(self.spot, Some(DecorativeSpot { rgb, ..spot }));
        } else if let Some(selected) = self.sample_fins {
            colour_fins(&mut spec, look, selected, rgb);
        } else {
            spec.set_region_color(self.region.unwrap_or(ColorRegion::Body), rgb);
        }
        spec
    }

    fn preview(
        &mut self,
        ui: &mut Ui,
        look: Appearance,
        saved: Option<Appearance>,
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
            let portrait_center = rect.center();
            let portrait_view = view;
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
            let mut picked = None;
            if let Some(photo) = &mut self.photo {
                picked = photo.draw(ui, rect, spec);
                if photo.mode == Mode::Outline {
                    crate::appearance::control_row(ui, |ui| {
                        ui.toggle_value(&mut photo.hide_guides, pick("Без разметки", "Hide guides"))
                            .on_hover_text(pick(
                                "Скрыть или вернуть линии и точки, сохранив масштаб фото.",
                                "Hide or show the lines and points at the same photo scale.",
                            ));
                        if photo.body_controls(ui, spec)
                            || photo.ray_controls(ui, spec)
                            || photo.inclination(ui, spec)
                        {
                            return;
                        }
                        let hint = if photo.hide_guides {
                            pick("Нажмите ещё раз, чтобы вернуть точки.", "Click again to restore the guides.")
                        } else {
                            photo.hint()
                        };
                        ui.add(egui::Label::new(egui::RichText::new(hint).size(13.).weak()).truncate());
                    });
                } else if let Some(rgb) = photo.hover_colour {
                    self.sample_readout(ui, look, rgb);
                } else {
                    small(ui, photo.hint());
                }
            } else if self.sample {
                let painter = ui.painter_at(rect);
                painter.rect_filled(rect, 6., egui::Color32::from_rgb(6, 23, 29));
                painter.text(rect.center(), egui::Align2::CENTER_CENTER,
                    pick("Для этой линии и пола нет снимка в атласе.\nМожно открыть своё фото.",
                         "No atlas photo for this strain and sex.\nYou can open your own photo."),
                    egui::TextStyle::Body.resolve(ui.style()), ui.visuals().text_color());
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
                    self.portrait(sex, reference, None, view).1,
                    time,
                );
                small(
                    ui,
                    &format!("{} · {}", tr("Стандарт выставки"), standard.label()),
                );
            }
            if let Some(rgb) = picked {
                let sampled = self.sampled_model(*spec, look, rgb);
                if sampled != *spec {
                    *spec = sampled;
                    remember_colour(ui, rgb);
                }
            }
            let preview = self.photo.as_ref()
                .and_then(|photo| photo.preview_colour)
                .and_then(|rgb| self.sampled_model(*spec, look, rgb).build().ok())
                .map_or(look, |genome| genome.appearance(sex));
            let (portrait, scale) = self.portrait(sex, preview, saved, portrait_view);
            fish_art::inspect_line(
                &painter,
                sex,
                portrait,
                portrait_center,
                scale,
                fish_art::BroodAge::ADULT,
                self.angle,
                time,
            );
            if self.compare_saved && saved.is_some() {
                painter.text(
                    painter.clip_rect().left_top() + vec2(10., 8.),
                    egui::Align2::LEFT_TOP,
                    pick("Сохранённая модель", "Saved model"),
                    egui::FontId::proportional(15.),
                    egui::Color32::WHITE,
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
                .is_some_and(|target| target == self.target())
            && let Some(image) = guide.edit_photo()
        {
            let photo = Photo::new(ui.ctx(), image, &self.spec);
            self.studio.sample = photo.measured_sample();
            self.studio.photo = Some(photo);
            self.studio.angle = self.studio.side();
        }
        let (strain, sex) = self.target();
        let original = GenotypeSpec::from_strain(strain, sex);
        let saved = catalogue.spec(strain, sex);
        let mut action = None;
        let mut save = false;
        let mut restore = false;
        let mut align = false;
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
            if self.spec.build().is_ok_and(|g| g.appearance(sex).fin_contours[..4].iter().any(Option::is_some)) {
                align = ui.button(pick("Крепление плавников", "Align fin bases"))
                    .on_hover_text(pick(
                        "Сдвинуть размеченные плавники к телу с учётом пола и промеров. Форма, размер и хвост сохранятся.",
                        "Move traced fins to their anatomical positions for this sex and body. Keep their shape, size and tail.",
                    )).clicked();
            }
            if !catalogue.models.is_persistent() && catalogue.models.load_error().is_none() {
                ui.weak(pick("Только на этот сеанс", "This session only"));
            }
            let compare_key = !ui.ctx().wants_keyboard_input()
                && ui.input(|input| {
                    input.focused && input.modifiers.is_none() && input.key_down(egui::Key::C)
                });
            let compare_button = ui
                .add_enabled(self.spec != saved, egui::Button::new(pick("Сравнить", "Compare")))
                .on_hover_text(pick(
                    "Удерживайте кнопку или клавишу C, чтобы увидеть сохранённую модель.",
                    "Hold the button or the C key to see the saved model.",
                ))
                .is_pointer_button_down_on();
            self.studio.compare_saved = self.spec != saved && (compare_button || compare_key);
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
                    if self.studio.sample {
                        next.initial_photo = false;
                        next.studio.panel = self.studio.panel;
                        next.studio.show_sample(ui.ctx(), guide, target, &next.spec);
                    } else if target == strain {
                        next.studio.photo = self.studio.photo.take();
                        if let Some(photo) = &mut next.studio.photo {
                            photo.prepare_fins(ui.ctx(), &next.spec);
                        }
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
        let guides = studio.photo.as_ref().map(Photo::state);
        if restore {
            *spec = original;
            if let Some(photo) = &mut studio.photo {
                photo.prepare_fins(ui.ctx(), spec);
            }
        }
        if align && let Ok(genome) = spec.build() {
            let look = genome.appearance(sex);
            for (index, base) in fish_art::fin_sockets(ui.ctx(), sex, look).into_iter().enumerate() {
                photo::move_contour(spec, index, base);
            }
            if let Some(photo) = &mut studio.photo {
                photo.load_fins(spec, Some(&look));
            }
        }
        crate::appearance::control_row(ui, |ui| studio.source(ui, spec, guide, strain));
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
        let saved_look = if *spec != saved {
            saved.build().ok().map(|genome| genome.appearance(sex))
        } else {
            None
        };
        studio.preview(ui, look, saved_look, spec, self.standard, height, t);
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
                    studio.isolate_spot = false;
                    if let Some(photo) = studio.photo.as_mut()
                        && photo.mode != Mode::Original
                    {
                        photo.mode = if matches!(panel, Panel::Colour | Panel::Spots) {
                            Mode::Sampler
                        } else {
                            Mode::Outline
                        };
                    }
                }
            }
        });
        small(
            ui,
            &guppy_garden::localized_format!(
                "Корпус {} мм · высота {}%    Хвост {}% · {}°    Спинной {} × {}%    Анальный {}% · грудные {}% · брюшные {}%",
                "Body {} mm · depth {}%    Tail {}% · {}°    Dorsal {} × {}%    Anal {}% · pectoral {}% · pelvic {}%",
                look.dimension(M::BodyLength),
                look.dimension(M::BodyDepth),
                look.dimension(M::TailLength),
                look.dimension(M::TailAngle),
                look.dimension(M::DorsalLength),
                look.dimension(M::DorsalHeight),
                look.dimension(M::AnalScale),
                look.dimension(M::PectoralScale),
                look.dimension(M::PelvicScale)
            ),
        );
        let before_settings = *spec;
        // Keep the specimen, reference, tabs and save action fixed even at high UI zoom.
        egui::ScrollArea::vertical()
            .id_salt(("fish-settings", current as u8))
            .auto_shrink([false, false])
            .show(ui, |ui| match current {
                Panel::All => {
                    ui.columns(3, |cols| {
                        sliders(
                            &mut cols[0],
                            spec, saved_look,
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
                        sliders(&mut cols[1], spec, saved_look, FIN_MEASURES);
                        cols[2].strong(pick("Окраска", "Colours"));
                        for region in ColorRegion::ALL {
                            region_colour(&mut cols[2], spec, look, studio, region, saved_look.map(|fish| (&saved, fish)));
                        }
                    });
                    ui.separator();
                    markings::controls(ui, spec);
                }
                Panel::Body => ui.columns(2, |cols| {
                    sliders(
                        &mut cols[0],
                        spec, saved_look,
                        &[M::BodyLength, M::BodyDepth, M::BodyWidth, M::Peduncle],
                    );
                    sliders(
                        &mut cols[1],
                        spec, saved_look,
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
                Panel::Fins => fins(ui, spec, look, saved_look),
                Panel::Colour => colours(ui, spec, look, studio, saved_look.map(|fish| (&saved, fish))),
                Panel::Pattern => markings::controls(ui, spec),
                Panel::Spots => spots(ui, spec, look, studio, &saved),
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
                        look.dimension(M::BodyLength) as f32,
                    );
                }
            });
        if *spec != before_settings {
            photo::body::rescale(spec, &look);
            if let Some(photo) = &mut studio.photo {
                photo.load_fins(spec, Some(&look));
            }
        }
        let down = ui.input(|i| i.pointer.primary_down());
        if *spec != before {
            self.message.clear();
            if !studio.dragging {
                if studio.undo.len() == 48 {
                    studio.undo.remove(0);
                }
                studio.undo.push((before, guides));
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

fn duplicate_spot(look: &Appearance, mut spot: DecorativeSpot) -> Option<(usize, DecorativeSpot)> {
    let slot = look.spots.iter().position(Option::is_none)?;
    let start = i16::from(spot.center[0]);
    // Prefer a regular spacing and reverse direction near the edge.
    for distance in (15..=100).step_by(15) {
        for x in [start + distance, start - distance] {
            if !(0..=100).contains(&x) {
                continue;
            }
            spot.center[0] = x as u8;
            if !look.spots.iter().flatten().any(|other| {
                other.region == spot.region && other.center == spot.center
            }) {
                return Some((slot, spot));
            }
        }
    }
    None
}

fn spots(
    ui: &mut Ui,
    spec: &mut GenotypeSpec,
    look: Appearance,
    studio: &mut Studio,
    saved: &GenotypeSpec,
) {
    let index = &mut studio.spot;
    crate::appearance::control_row(ui, |ui| {
        ui.strong(pick("Пятно", "Spot"));
        for (i, spot) in look.spots.iter().enumerate() {
            let label = if spot.is_some() {
                format!("{} •", i + 1)
            } else {
                (i + 1).to_string()
            };
            let mut text = egui::RichText::new(label);
            if spec.spot_changed(i, saved) {
                text = text.strong().color(ui.visuals().hyperlink_color);
            }
            let response = ui.selectable_value(index, i, text);
            if let Some(spot) = spot {
                let [r, g, b] = spot.rgb;
                let [x, y] = spot.center;
                response.on_hover_text(format!(
                    "{} · {}%, {}% · #{r:02X}{g:02X}{b:02X}", spot.region.label(), x, y
                ));
            }
        }
        if let Some(spot) = look.spots[*index] {
            ui.toggle_value(&mut studio.isolate_spot, pick("Только выбранное", "Selected only"))
                .on_hover_text(pick(
                    "Временно скрыть остальные декоративные пятна на портрете.",
                    "Temporarily hide the other decorative spots in the portrait.",
                ));
            let copy = duplicate_spot(&look, spot);
            if ui.add_enabled(copy.is_some(), egui::Button::new(pick("Дублировать", "Duplicate")))
                .on_disabled_hover_text(pick("Все шесть мест заняты.", "All six slots are in use."))
                .clicked()
                && let Some((slot, duplicate)) = copy
                && spec.set_spot(slot, Some(duplicate))
            {
                *index = slot;
            }
            if ui.button(pick("Удалить пятно", "Remove spot")).clicked() {
                spec.set_spot(*index, None);
            }
        } else if ui.button(pick("Добавить пятно", "Add spot")).clicked() {
            spec.set_spot(*index, Some(new_spot()));
        }
        if spec.spot_changed(*index, saved)
            && ui.button(pick("Вернуть пятно", "Restore spot"))
                .on_hover_text(pick(
                    "Вернуть сохранённый вид этого пятна. Новое пятно будет удалено.",
                    "Restore this spot as saved. A newly added spot will be removed.",
                ))
                .clicked()
        {
            spec.restore_spot(*index, saved);
        }
    });
    let Some(mut spot) = look.spots[*index] else {
        studio.isolate_spot = false;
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
        if let Some(colour) = colour_menu(ui, look, ColourTarget::Single(spot.rgb), pick("Взять цвет", "Copy colour")) {
            spot.rgb = colour;
        }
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
            col.horizontal(|ui| {
                let label = [pick("Радиус по длине", "Length radius"),
                    pick("Радиус по высоте", "Height radius")][i];
                dimension_control(ui, &mut spot.radii[i], 1, 100, u16::MAX);
                ui.label(label);
            });
        }
    });
    if spot != initial {
        spec.set_spot(*index, Some(spot));
        if spot.rgb != initial.rgb {
            remember_colour(ui, spot.rgb);
        }
    }
}

// Keep the scale fixed during a drag so the pointer can travel past the last tick.
fn dimension_control(ui: &mut Ui, value: &mut u16, min: u16, track: u16, max: u16) -> bool {
    let before = *value;
    let slider = ui.add(
        egui::Slider::new(value, min..=track)
            .show_value(false)
            .clamping(egui::SliderClamping::Never),
    );
    if slider.dragged() && track < max {
        if let Some(pos) = slider.interact_pointer_pos() {
            let beyond = pos.x - slider.rect.right();
            if beyond > 0. {
                let extra = beyond * f32::from(track - min) / slider.rect.width().max(1.);
                *value = track.saturating_add(extra.round() as u16).min(max);
            }
        }
    }
    let number = ui.add(egui::DragValue::new(value).range(min..=max));
    if track < max {
        number.on_hover_text(pick(
            "Введите число или потяните ползунок за правый край шкалы.",
            "Type a number or drag the slider past the right edge.",
        ));
    }
    *value != before
}

fn sliders(ui: &mut Ui, spec: &mut GenotypeSpec, saved_look: Option<Appearance>, measures: &[M]) {
    for &measure in measures {
        ui.push_id(measure as u8, |ui| {
            let mut value = displayed_measure(spec, measure);
            let min = u16::from(measure == M::BodyLength);
            let max = if measure == M::TailAngle { 180 } else { u16::MAX };
            // The track covers common proportions. The number remains editable beyond it.
            let track = if measure == M::TailAngle { 180 } else { u16::from(*measure.range().end()) };
            ui.horizontal(|ui| {
                let width = ui.available_width();
                let label = measure.label();
                let saved = saved_look.map(|fish| fish.dimension(measure))
                    .filter(|&original| original != value);
                let mut text = egui::RichText::new(label);
                if saved.is_some() {
                    text = text.strong().color(ui.visuals().hyperlink_color);
                }
                let response = ui.add_sized(
                    vec2((width * 0.49).min(210.), ui.spacing().interact_size.y),
                    egui::Label::new(text).halign(egui::Align::Min).truncate()
                        .sense(egui::Sense::click()),
                );
                if let Some(original) = saved {
                    let hint = guppy_garden::localized_format!(
                        "{} · Сохранено: {}. Дважды щёлкните, чтобы вернуть значение.",
                        "{} · Saved: {}. Double-click to restore.",
                        label, original
                    );
                    if response.on_hover_cursor(egui::CursorIcon::PointingHand)
                        .on_hover_text(hint).double_clicked()
                    {
                        set_displayed_measure(spec, measure, original);
                        value = original;
                    }
                } else {
                    response.on_hover_text(label);
                }
                ui.spacing_mut().slider_width = (ui.available_width() - 62.).max(40.);
                if dimension_control(ui, &mut value, min, track, max) {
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
            .selected_text(if look.fin_contours[4].is_some() { pick("По точкам", "Traced") } else { look.tail_form.label() })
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
            .selected_text(if look.fin_contours[3].is_some() { pick("По точкам", "Traced") } else { look.dorsal_form.label() })
            .show_ui(ui, |ui| {
                for &form in DorsalForm::ALL {
                    if dorsal_form_option(ui, look.dorsal_form, form) {
                        spec.set_dorsal_form(form);
                    }
                }
            });
    });
}

fn fins(ui: &mut Ui, spec: &mut GenotypeSpec, look: Appearance, saved_look: Option<Appearance>) {
    ui.columns(2, |cols| {
        fin_forms(&mut cols[0], spec, look);
        sliders(&mut cols[0], spec, saved_look, &FIN_MEASURES[..4]);
        sliders(&mut cols[1], spec, saved_look, &FIN_MEASURES[4..]);
    });
}

fn parse_hex_colour(text: &str) -> Option<[u8; 3]> {
    let text = text.trim();
    let digits = text.strip_prefix('#').unwrap_or(text);
    if digits.len() != 6 || !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    let value = u32::from_str_radix(digits, 16).ok()?;
    let [_, r, g, b] = value.to_be_bytes();
    Some([r, g, b])
}

fn recent_colours_id() -> egui::Id {
    egui::Id::new("atlas-recent-colours")
}

fn remember_colour(ui: &Ui, colour: [u8; 3]) {
    ui.data_mut(|data| {
        let recent = data.get_temp_mut_or_default::<Vec<[u8; 3]>>(recent_colours_id());
        recent.retain(|&item| item != colour);
        recent.insert(0, colour);
        recent.truncate(8);
    });
}

use crate::appearance::pinned_colours_id;

fn colour_swatches(ui: &mut Ui, title: &str, colours: &[[u8; 3]], selected: &mut Option<[u8; 3]>) {
    if colours.is_empty() {
        return;
    }
    ui.label(title);
    ui.horizontal(|ui| {
        for &[r, g, b] in colours {
            let (rect, response) = ui.allocate_exact_size(vec2(20., 20.), egui::Sense::click());
            let stroke = ui.style().interact(&response).fg_stroke;
            ui.painter().rect_filled(rect, 3., egui::Color32::from_rgb(r, g, b));
            ui.painter().rect_stroke(rect, 3., stroke, egui::StrokeKind::Inside);
            if response.on_hover_text(format!("#{r:02X}{g:02X}{b:02X}")).clicked() {
                *selected = Some([r, g, b]);
                ui.close();
            }
        }
    });
    ui.separator();
}

fn palette_code(colours: &[[u8; 3]]) -> String {
    colours.iter().map(|[r, g, b]| format!("#{r:02X}{g:02X}{b:02X}"))
        .collect::<Vec<_>>().join(" ")
}

fn merge_palette(pinned: &[[u8; 3]], text: &str) -> Result<Vec<[u8; 3]>, &'static str> {
    let mut result = pinned.to_vec();
    for token in text.split_whitespace() {
        let colour = parse_hex_colour(token)
            .ok_or_else(|| pick("Проверьте HEX-коды.", "Check the hex codes."))?;
        if !result.contains(&colour) {
            if result.len() == 8 {
                return Err(pick("В палитре только восемь мест.", "The palette holds eight colours."));
            }
            result.push(colour);
        }
    }
    Ok(result)
}

fn manage_palette(ui: &mut Ui, pinned: &mut Vec<[u8; 3]>, current: [u8; 3]) {
    if pinned.is_empty() {
        return;
    }
    ui.collapsing(pick("Управление палитрой", "Manage palette"), |ui| {
        let can_replace = !pinned.contains(&current);
        let mut remove = None;
        for (index, colour) in pinned.iter_mut().enumerate() {
            ui.push_id(index, |ui| {
                ui.horizontal(|ui| {
                    let [r, g, b] = *colour;
                    let (rect, _) = ui.allocate_exact_size(vec2(16., 16.), egui::Sense::hover());
                    ui.painter().rect_filled(rect, 3., egui::Color32::from_rgb(r, g, b));
                    ui.monospace(format!("#{r:02X}{g:02X}{b:02X}"));
                    if ui.add_enabled(can_replace, egui::Button::new(pick("Заменить", "Replace")))
                        .on_hover_text(pick("Заменить текущим цветом рыбки.", "Replace with the current fish colour."))
                        .clicked()
                    {
                        *colour = current;
                    }
                    if ui.button(pick("Убрать", "Remove")).clicked() {
                        remove = Some(index);
                    }
                });
            });
        }
        if let Some(index) = remove {
            pinned.remove(index);
        }
    });
}

fn transfer_palette(ui: &mut Ui, pinned: &mut Vec<[u8; 3]>) {
    ui.collapsing(pick("Перенос палитры", "Transfer palette"), |ui| {
        let id = ui.id().with("palette-text");
        let mut text = ui.data_mut(|data| data.get_temp::<String>(id)).unwrap_or_default();
        if ui.add_enabled(!pinned.is_empty(), egui::Button::new(pick("Копировать палитру", "Copy palette"))).clicked() {
            ui.ctx().copy_text(palette_code(pinned));
        }
        ui.add(egui::TextEdit::multiline(&mut text)
            .desired_width(210.)
            .desired_rows(2)
            .hint_text("#0AB3FF #FFCC22"));
        if !text.trim().is_empty() {
            match merge_palette(pinned, &text) {
                Ok(merged) => {
                    if ui.add_enabled(merged != *pinned, egui::Button::new(pick("Добавить цвета", "Add colours"))).clicked() {
                        *pinned = merged;
                        text.clear();
                    }
                }
                Err(message) => {
                    ui.colored_label(ui.visuals().error_fg_color, message);
                }
            }
        }
        ui.data_mut(|data| data.insert_temp(id, text));
    });
}

enum ColourTarget<'a> {
    Single([u8; 3]),
    Fins {
        selected: &'a mut [bool; 5],
        sample: Option<&'a mut bool>,
    },
}

fn colour_menu(ui: &mut Ui, look: Appearance, target: ColourTarget<'_>, label: &str) -> Option<[u8; 3]> {
    let current = match target {
        ColourTarget::Single(rgb) => Some(rgb),
        ColourTarget::Fins { .. } => None,
    };
    let mut selected = None;
    let input_id = ui.next_auto_id().with("hex-colour");
    let button = ui.button(label);
    let menu = egui::Popup::menu(&button)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| {
        if let ColourTarget::Fins { selected: fins, sample } = target {
            let id = input_id.with("fin-selection");
            *fins = ui.data(|data| data.get_temp(id)).unwrap_or([true; 5]);
            ui.label(pick("Окрасить", "Colour"));
            fin_checkboxes(ui, fins);
            ui.data_mut(|data| data.insert_temp(id, *fins));
            ui.separator();
            if !fins.iter().any(|&active| active) {
                ui.label(pick("Выберите хотя бы один плавник.", "Select at least one fin."));
                return;
            }
            if let Some(sample) = sample && ui.button(pick("Взять с фото", "Sample from photo")).clicked() {
                *sample = true;
                ui.close();
                return;
            }
        }
        let [r, g, b] = current.unwrap_or(look.region_color(ColorRegion::Tail));
        let previous = ui.data_mut(|data| data.get_temp::<String>(input_id));
        let opening = previous.is_none();
        let mut code = previous
            .unwrap_or_else(|| format!("#{r:02X}{g:02X}{b:02X}"));
        ui.horizontal(|ui| {
            let input = ui.add(egui::TextEdit::singleline(&mut code)
                .id(input_id)
                .desired_width(90.)
                .hint_text("#RRGGBB"));
            if opening {
                input.request_focus();
            }
            let parsed = parse_hex_colour(&code);
            if let Some([r, g, b]) = parsed {
                let (rect, _) = ui.allocate_exact_size(vec2(16., 16.), egui::Sense::hover());
                ui.painter().rect_filled(rect, 3., egui::Color32::from_rgb(r, g, b));
            }
            let enter = input.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            if (ui.add_enabled(parsed.is_some(), egui::Button::new(pick("Применить", "Apply"))).clicked()
                || enter) && let Some(colour) = parsed
            {
                selected = Some(colour);
                ui.close();
            }
            if parsed.is_none() {
                ui.label("#RRGGBB");
            }
        });
        ui.data_mut(|data| data.insert_temp(input_id, code));
        ui.separator();
        let slots = ui.data(|data| data.get_temp::<[Option<[u8; 3]>; 8]>(pinned_colours_id()))
            .unwrap_or_default();
        let mut pinned: Vec<_> = slots.into_iter().flatten().collect();
        if let Some(rgb) = current {
            let current_pin = pinned.iter().position(|&colour| colour == rgb);
            let label = if current_pin.is_some() {
                pick("Открепить", "Unpin")
            } else {
                pick("Закрепить", "Pin")
            };
            if ui.add_enabled(current_pin.is_some() || pinned.len() < 8, egui::Button::new(label))
                .on_hover_text(pick(
                    "Текущий цвет рыбки · до восьми оттенков в палитре.",
                    "Current fish colour · up to eight shades in the palette.",
                ))
                .on_disabled_hover_text(pick(
                    "В «Управлении палитрой» замените или уберите один из восьми цветов.",
                    "Replace or remove one of the eight colours in Manage palette.",
                ))
                .clicked()
            {
                if let Some(index) = current_pin {
                    pinned.remove(index);
                } else {
                    pinned.push(rgb);
                }
            }
            manage_palette(ui, &mut pinned, rgb);
        }
        transfer_palette(ui, &mut pinned);
        let updated: [Option<[u8; 3]>; 8] = std::array::from_fn(|i| pinned.get(i).copied());
        if updated != slots {
            ui.data_mut(|data| data.insert_temp(pinned_colours_id(), updated));
        }
        colour_swatches(ui, pick("Закреплённые цвета", "Pinned colours"), &pinned, &mut selected);
        let recent = ui.data_mut(|data| data.get_temp::<Vec<[u8; 3]>>(recent_colours_id()))
            .unwrap_or_default();
        colour_swatches(ui, pick("Недавние цвета", "Recent colours"), &recent, &mut selected);
        let mut choose = |name: &str, colour: [u8; 3]| {
            let [r, g, b] = colour;
            let response = ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(vec2(16., 16.), egui::Sense::hover());
                ui.painter().rect_filled(rect, 3., egui::Color32::from_rgb(r, g, b));
                ui.add_enabled(current != Some(colour), egui::Button::new(name))
                    .on_hover_text(format!("#{r:02X}{g:02X}{b:02X}"))
            }).inner;
            if response.clicked() {
                selected = Some(colour);
                ui.close();
            }
        };
        for region in ColorRegion::ALL {
            choose(region.label(), look.region_color(region));
        }
        for (index, spot) in look.spots.iter().enumerate() {
            if let Some(spot) = spot {
                choose(&format!("{} {}", pick("Пятно", "Spot"), index + 1), spot.rgb);
            }
        }
    });
    if menu.is_none() {
        ui.data_mut(|data| {
            data.remove::<String>(input_id);
            data.remove::<[bool; 5]>(input_id.with("fin-selection"));
        });
    }
    button.on_hover_text(pick(
        "Введите HEX-код или выберите цвет другого участка рыбки.",
        "Enter a hex code or copy the colour of another part of the fish.",
    ));
    selected
}

fn region_colour(
    ui: &mut Ui,
    spec: &mut GenotypeSpec,
    look: Appearance,
    studio: &mut Studio,
    region: ColorRegion,
    saved: Option<(&GenotypeSpec, Appearance)>,
) {
    let mut rgb = look.region_color(region);
    ui.horizontal(|ui| {
        if ui.color_edit_button_srgb(&mut rgb).changed() {
            spec.set_region_color(region, rgb);
            remember_colour(ui, rgb);
        }
        if let Some(photo) = &mut studio.photo {
            if ui
                .selectable_label(
                    photo.mode == Mode::Sampler && studio.sample_fins.is_none()
                        && studio.region.unwrap_or(ColorRegion::Body) == region,
                    region.label(),
                )
                .clicked()
            {
                studio.region = Some(region);
                studio.sample_fins = None;
                photo.mode = Mode::Sampler;
            }
        } else {
            ui.label(region.label());
        }
        if let Some((original, fish)) = saved && spec.region_color_changed(region, original) {
            let [r, g, b] = fish.region_color(region);
            let colour = egui::Color32::from_rgb(r, g, b);
            let hint = guppy_garden::localized_format!(
                "Вернуть сохранённый цвет · #{:02X}{:02X}{:02X}",
                "Restore saved colour · #{:02X}{:02X}{:02X}",
                r, g, b
            );
            let button = egui::Button::new("↶").fill(colour)
                .stroke(ui.visuals().widgets.inactive.bg_stroke);
            if ui.add(button).on_hover_text(hint).clicked() {
                spec.restore_region_color(region, original);
                rgb = fish.region_color(region);
            }
        }
        let code = format!("#{:02X}{:02X}{:02X}", rgb[0], rgb[1], rgb[2]);
        if let Some(colour) = colour_menu(ui, look, ColourTarget::Single(rgb), &code) && colour != rgb {
            rgb = colour;
            spec.set_region_color(region, rgb);
            remember_colour(ui, rgb);
        }
    });
}

const FIN_REGIONS: [ColorRegion; 5] = [
    ColorRegion::Tail,
    ColorRegion::Dorsal,
    ColorRegion::Anal,
    ColorRegion::Pectoral,
    ColorRegion::Pelvic,
];

fn fin_checkboxes(ui: &mut Ui, selected: &mut [bool; 5]) {
    for (index, region) in FIN_REGIONS.into_iter().enumerate() {
        ui.checkbox(&mut selected[index], region.label());
    }
}

fn colour_fins(spec: &mut GenotypeSpec, look: Appearance, selected: [bool; 5], colour: [u8; 3]) {
    for (region, active) in FIN_REGIONS.into_iter().zip(selected) {
        if active && look.region_color(region) != colour {
            spec.set_region_color(region, colour);
        }
    }
}

fn colours(
    ui: &mut Ui,
    spec: &mut GenotypeSpec,
    look: Appearance,
    studio: &mut Studio,
    saved: Option<(&GenotypeSpec, Appearance)>,
) {
    ui.columns(2, |cols| {
        for (i, region) in ColorRegion::ALL.into_iter().enumerate() {
            region_colour(&mut cols[i / 4], spec, look, studio, region, saved);
        }
        cols[1].horizontal(|ui| {
            let mut selected = [true; 5];
            let mut sample = false;
            let target = ColourTarget::Fins {
                selected: &mut selected,
                sample: studio.photo.is_some().then_some(&mut sample),
            };
            if let Some(colour) = colour_menu(ui, look, target, pick("Все плавники", "All fins")) {
                colour_fins(spec, look, selected, colour);
                remember_colour(ui, colour);
            }
            if sample && let Some(photo) = &mut studio.photo {
                studio.sample_fins = Some(selected);
                photo.mode = Mode::Sampler;
            }
            if let Some((original, _)) = saved
                && FIN_REGIONS.iter().any(|&region| spec.region_color_changed(region, original))
                && ui.button(pick("Вернуть цвета плавников", "Restore fin colours"))
                    .on_hover_text(pick(
                        "Вернуть сохранённую окраску хвоста и остальных плавников.",
                        "Restore the saved colours of the tail and all other fins.",
                    ))
                    .clicked()
            {
                for region in FIN_REGIONS {
                    spec.restore_region_color(region, original);
                }
            }
        });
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
