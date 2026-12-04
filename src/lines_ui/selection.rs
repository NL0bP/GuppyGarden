use super::*;
use guppy_garden::localization::{pick, text as tr};
use guppy_garden::{
    breeding_room::Specimen,
    lineage::{
        ALBINO, Appearance, BOLD_RAYS, BodyMeasure, CARPET, COBRA, DARK_RIM, DUMBO,
        ENDLER_PATCHES, FIN_SPOTS, FINE_LACE, GOLD_PEDUNCLE, GrassColour, HALF_BLACK, KOI_CAP, LUTINO,
        MACULATUS, MALINKA, METAL_HEAD, MOSAIC, PEARL, SHEER_FINS, STREAKS, TIGER_BANDS,
        RED_FLANK, SHEER_BODY, VAR, WILD_PATCHES,
    },
};

mod comparison;
mod filters;
mod offspring;
#[cfg(test)]
mod tests;

use filters::{Blond, Filters, Formula, StandardFilter};
use offspring::OffspringTarget;

const PAGE_SIZE: usize = 8;
const MARKS: [(u32, &str); 25] = [
    (PEARL, "Перламутр"),
    (CARPET, "Ковровый хвост"),
    (VAR, "Пёстрый хвост Var"),
    (MALINKA, "Малинка"),
    (MACULATUS, "Спинное пятно maculatus"),
    (HALF_BLACK, "Получёрный корпус"),
    (GOLD_PEDUNCLE, "Золотистый стебель"),
    (STREAKS, "Штрихи на хвосте"),
    (FINE_LACE, "Мелкое кружево"),
    (FIN_SPOTS, "Пятнистые плавники"),
    (BOLD_RAYS, "Полосатые лучи"),
    (DARK_RIM, "Тёмная кайма"),
    (COBRA, "Сетчатый рисунок кобры"),
    (SHEER_FINS, "Полупрозрачные плавники"),
    (KOI_CAP, "Красная отметина кои"),
    (ENDLER_PATCHES, "Пятна Эндлера"),
    (ALBINO, "Альбинизм"),
    (LUTINO, "Лютино"),
    (DUMBO, "Грудные плавники Дамбо"),
    (MOSAIC, "Мозаика на плавниках"),
    (METAL_HEAD, "Металлическая голова"),
    (TIGER_BANDS, "Тигровые полосы"),
    (WILD_PATCHES, "Дикие пятна"),
    (SHEER_BODY, "Полупрозрачный корпус"),
    (RED_FLANK, "Красная полоса на боку"),
];

#[derive(Default)]
pub(super) struct SelectionTable {
    filter: Filters,
    applied: Option<Filters>,
    scanned: usize,
    culled: usize,
    ranked_against: Option<[FishId; 2]>,
    results: Vec<FishId>,
    page: usize,
    compared: [Option<FishId>; 2],
    next_slot: usize,
}

impl SelectionTable {
    pub(super) fn browse_fish(&mut self, ui: &mut Ui, id: FishId) -> Option<FishId> {
        let found = if self.ranked_against.is_some() {
            self.results.iter().position(|&candidate| candidate == id)?
        } else {
            self.results.binary_search(&id).ok()?
        };
        let count = self.results.len();
        let mut position = count - 1 - found;
        crate::navigation::pager(ui, &mut position, count, |_, _| {});
        self.page = position / PAGE_SIZE;
        Some(self.results[count - 1 - position])
    }

    fn refresh(&mut self, book: &BreedingRoom) {
        let offspring_query = Formula::parse(&self.filter.offspring_formula);
        let target = OffspringTarget::from_query(&offspring_query);
        let pair = target.as_ref().map(|_| book.family().pair);
        let culled = book.culled_count();
        if self.applied.as_ref() != Some(&self.filter)
            || book.stock.len() < self.scanned
            || self.culled != culled
            || self.ranked_against != pair
        {
            self.scanned = 0;
            self.results.clear();
            self.page = 0;
            self.applied = Some(self.filter.clone());
            self.culled = culled;
            self.ranked_against = pair;
        }
        for id in &mut self.compared {
            if id.is_some_and(|id| book.is_culled(id)) {
                *id = None;
            }
        }
        if self.scanned == book.stock.len() {
            return;
        }
        if matches!(offspring_query, Formula::Invalid) {
            self.scanned = book.stock.len();
            return;
        }
        let query = Formula::parse(&self.filter.formula);
        // A new litter or imported family appends specimens. Ordinary filters
        // depend on each specimen, and ranking also depends on the active pair.
        for (index, &fish) in book.stock[self.scanned..].iter().enumerate() {
            let id = (self.scanned + index + 1) as FishId;
            if !book.is_culled(id) && self.filter.matches(fish, &query) {
                self.results.push(id);
            }
        }
        self.scanned = book.stock.len();
        if let (Some(target), Some(pair)) = (target, pair) {
            let parents = pair.map(|id| book.fish(id).expect("active parent").genome.genotype());
            self.results.sort_by_cached_key(|&id| {
                let fish = book.fish(id).expect("registered specimen");
                let mate = &parents[1 - fish.sex.slot()];
                let chance = target.chance(&fish.genome.genotype(), mate);
                (chance.exact_weight, id)
            });
        }
    }
    fn compare(&mut self, id: FishId) {
        if let Some(slot) = self.compared.iter().position(|&s| s == Some(id)) {
            self.compared[slot] = None;
            self.next_slot = slot;
        } else {
            let slot = self
                .compared
                .iter()
                .position(Option::is_none)
                .unwrap_or(self.next_slot);
            self.compared[slot] = Some(id);
            self.next_slot = 1 - slot;
        }
    }
    fn page_ids(&self) -> impl Iterator<Item = FishId> + '_ {
        self.results
            .iter()
            .rev()
            .skip(self.page * PAGE_SIZE)
            .take(PAGE_SIZE)
            .copied()
    }

    fn filters(&mut self, ui: &mut Ui) {
        let panel = egui::Frame::new()
            .fill(ui.visuals().window_fill())
            .corner_radius(7)
            .inner_margin(9);
        panel.show(ui, |ui| {
            crate::appearance::control_row(ui, |ui| {
                ui.label(tr("Пол"));
                for (value, label) in [(None, tr("Все")), (Some(Sex::Dam), tr("Самки")), (Some(Sex::Sire), tr("Самцы"))] {
                    ui.selectable_value(&mut self.filter.sex, value, label);
                }
                ui.label("blond");
                egui::ComboBox::from_id_salt("selection-blond")
                    .selected_text(self.filter.blond.label())
                    .show_ui(ui, |ui| {
                        for value in Blond::ALL {
                            ui.selectable_value(&mut self.filter.blond, value, value.label());
                        }
                    });
                ui.label(tr("Окрас Grass"));
                let any_grass = tr("Любой окрас Grass");
                egui::ComboBox::from_id_salt("selection-grass")
                    .selected_text(self.filter.grass.map_or(any_grass, GrassColour::label))
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut self.filter.grass, None, any_grass);
                        for colour in GrassColour::ALL {
                            ui.selectable_value(&mut self.filter.grass, Some(colour), colour.label());
                        }
                    });
            });
            crate::appearance::control_row(ui, |ui| {
                ui.label(tr("Видимые отметины")).on_hover_text(tr("Здесь учитывается рисунок, который виден на взрослой рыбе. Носителя blond ищите в отдельном списке blond."));
                for &(bit, label) in &MARKS {
                    if ui.selectable_label(self.filter.marks & bit != 0, tr(label)).clicked() {
                        self.filter.marks ^= bit;
                    }
                }
            });
            if self.filter.marks.count_ones() > 1 {
                small(ui, tr("В результатах нужны все выбранные отметины."));
            }
            crate::appearance::control_row(ui, |ui| {
                ui.label(tr("Форма хвоста"));
                form_picker(ui, "observed-tail", &mut self.filter.form, tr("Любая"));
                ui.label(tr("Раскрытие от"));
                ui.add(egui::DragValue::new(&mut self.filter.angle).range(0..=120).suffix("°"));
                ui.label(tr("Прочность от"));
                ui.add(egui::DragValue::new(&mut self.filter.quality).range(0..=100).suffix("/100"));
            });
            formula_field(
                ui,
                tr("Формула M/G/E/X"),
                &mut self.filter.formula,
                "MM ?? Ee xx",
                tr("Четыре пары M, G, E, X. Регистр различает аллели. В поиске ? подходит к любой копии."),
            );
            formula_field(
                ui,
                pick("Формула потомка M/G/E/X", "Offspring formula M/G/E/X"),
                &mut self.filter.offspring_formula,
                "?? ?? ee ??",
                pick(
                    "Сортирует по шансу получить формулу с родителем противоположного пола из активной пары. Знак ? допускает любую копию.",
                    "Ranks candidates by the chance of this formula with the opposite-sex parent in the active pair. ? matches either allele.",
                ),
            );
            crate::appearance::collapsing_wrapped(ui, tr("Промеры корпуса и плавника"), |ui| {
                let dimensions = [
                    (tr("Длина корпуса"), tr(" мм"), 44),
                    (tr("Высота корпуса"), "%", 37),
                    (tr("Высота спинного плавника"), "%", *BodyMeasure::DorsalHeight.range().end()),
                    (tr("Длина спинного плавника"), "%", 100),
                ];
                for (range, (label, unit, normal_max)) in self.filter.measurements.iter_mut().zip(dimensions) {
                    crate::appearance::control_row(ui, |ui| {
                        let mut enabled = range.is_some();
                        if ui.checkbox(&mut enabled,tr(label)).changed() {
                            *range = enabled.then_some((0,normal_max));
                        }
                        if let Some((low,high)) = range {
                            ui.label(tr("от"));
                            ui.add(egui::DragValue::new(low).range(0..=*high).suffix(unit));
                            ui.label(tr("до"));
                            ui.add(egui::DragValue::new(high).range(*low..=100).suffix(unit));
                        }
                    });
                }
                small(ui,tr("Проценты даны от длины корпуса без хвоста."));
            });
            crate::appearance::control_row(ui, |ui| {
                ui.label(tr("Выставочный класс"));
                form_picker(ui, "chosen-standard", &mut self.filter.standard, tr("Без эталона"));
                if self.filter.standard.is_some() {
                    egui::ComboBox::from_id_salt("selection-threshold")
                        .selected_text(self.filter.grade.label())
                        .show_ui(ui, |ui| {
                            for value in StandardFilter::ALL {
                                ui.selectable_value(&mut self.filter.grade, value, value.label());
                            }
                        });
                }
                if self.filter != Filters::default() && ui.small_button(tr("Сбросить фильтры")).clicked() {
                    self.filter = Filters::default();
                }
            });
            if let Some(form) = self.filter.standard {
                small(ui, &field_guide::standard_hint(form));
            }
        });
    }

    fn results(&mut self, ui: &mut Ui, book: &BreedingRoom, t: f32) -> Option<Action> {
        let mut action = None;
        let pages = self.results.len().div_ceil(PAGE_SIZE);
        crate::appearance::control_row(ui, |ui| {
            ui.strong(guppy_garden::localized_format!(
                "Найдено {} из {}",
                "Found {} of {}",
                self.results.len(),
                book.stock.len() - self.culled
            ));
            crate::navigation::pager(ui, &mut self.page, pages, |_, _| {});
        });
        if self.results.is_empty() {
            small(ui, tr("По этим условиям рыб в питомнике нет."));
            return None;
        }
        let ids: Vec<_> = self.page_ids().collect();
        let target = OffspringTarget::from_query(&Formula::parse(&self.filter.offspring_formula));
        let pair = book.family().pair;
        let columns = if ui.available_width() >= 700. { 2 } else { 1 };
        for (row_index, row) in ids.chunks(columns).enumerate() {
            ui.columns(columns, |cols| {
                for (column, (ui, &id)) in cols.iter_mut().zip(row).enumerate() {
                    let fish = book.fish(id).expect("registered specimen");
                    let look = fish.look();
                    let measured = cached_adult_measurements(
                        ui,
                        ("selection-result-measurements", row_index * columns + column),
                        fish.sex,
                        look,
                    );
                    ui.push_id(id, |ui| {
                        egui::Frame::new()
                            .fill(ui.visuals().window_fill())
                            .corner_radius(6)
                            .inner_margin(7)
                            .show(ui, |ui| {
                                ui.horizontal_wrapped(|ui| {
                                    if ui.link(book.name(id)).clicked() {
                                        action = Some(Action::Inspect(id));
                                    }
                                    small(ui, fish.sex.label());
                                });
                                if let Some(target) = &target {
                                    let mate = pair[1 - fish.sex.slot()];
                                    let genotype =
                                        book.fish(mate).expect("active parent").genome.genotype();
                                    let chance =
                                        target.chance(&fish.genome.genotype(), &genotype).label();
                                    let name = book.name(mate);
                                    small(
                                        ui,
                                        &guppy_garden::localized_format!(
                                            "Шанс формулы потомка · {chance}",
                                            "Offspring chance · {chance}"
                                        ),
                                    );
                                    small(
                                        ui,
                                        &guppy_garden::localized_format!("В паре с {name}", "With {name}"),
                                    );
                                }
                                ui.horizontal(|ui| {
                                    thumbnail(
                                        ui,
                                        fish,
                                        look,
                                        t + (id % 17) as f32 * 0.35,
                                        83.,
                                        83. * 0.46,
                                    );
                                    ui.vertical(|ui| {
                                        small(ui, look.tail_form.label());
                                        small(
                                            ui,
                                            &guppy_garden::localized_format!(
                                                "{}° · длина {}% · прочность {}/100",
                                                "{}° · length {}% · strength {}/100",
                                                measured.tail_angle,
                                                measured.tail_length,
                                                look.tail_quality
                                            ),
                                        );
                                    });
                                });
                                ui.horizontal_wrapped(|ui| {
                                    let label = if self.compared.contains(&Some(id)) {
                                        tr("Убрать из сравнения")
                                    } else {
                                        tr("Сравнить")
                                    };
                                    if ui.small_button(label).clicked() {
                                        self.compare(id);
                                    }
                                    if book.family().pair.contains(&id) {
                                        ui.colored_label(crate::appearance::accent(ui), tr("В паре"));
                                    } else if ui.small_button(tr("Выбрать в пару")).clicked()
                                    {
                                        action = Some(Action::Select(id));
                                    }
                                });
                            });
                    });
                }
            });
            ui.add_space(3.);
        }
        action
    }
}

fn cached_adult_measurements(
    ui: &Ui,
    slot: (&'static str, usize),
    sex: Sex,
    look: Appearance,
) -> Appearance {
    let key = egui::Id::new(slot);
    let subject = (sex, look);
    ui.data_mut(|storage| {
        let cached: Option<((Sex, Appearance), Appearance)> = storage.get_temp(key);
        if let Some((previous, measured)) = cached && previous == subject {
            return measured;
        }
        let measured = fish_art::inspection_measurements(sex, look, fish_art::BroodAge::ADULT).look;
        storage.insert_temp(key, (subject, measured));
        measured
    })
}

#[derive(Clone, Copy)]
enum Action {
    Inspect(FishId),
    Select(FishId),
}

fn formula_field(ui: &mut Ui, label: &str, value: &mut String, hint: &str, help: &str) {
    crate::appearance::control_row(ui, |ui| {
        let label = ui.label(label);
        let query = egui::TextEdit::singleline(value)
            .hint_text(hint)
            .desired_width(127.)
            .char_limit(28);
        ui.add(query).labelled_by(label.id).on_hover_text(help);
        if matches!(Formula::parse(value), Formula::Invalid) {
            ui.colored_label(
                ui.visuals().error_fg_color,
                tr("Введите четыре пары в порядке M, G, E, X, например MM ?? Ee xx."),
            );
        }
    });
}

fn form_picker(ui: &mut Ui, key: &str, value: &mut Option<TailForm>, empty: &str) {
    egui::ComboBox::from_id_salt(key)
        .selected_text(value.map(TailForm::label).unwrap_or(empty))
        .show_ui(ui, |ui| {
            ui.selectable_value(value, None, empty);
            for &form in TailForm::ALL {
                ui.selectable_value(value, Some(form), form.label());
            }
        });
}

fn thumbnail(ui: &mut Ui, fish: Specimen, look: Appearance, t: f32, width: f32, size: f32) {
    let desired = width.min(ui.available_width()).max(1.);
    let (rect, _) = ui.allocate_exact_size(vec2(desired, desired * 0.46), egui::Sense::hover());
    if ui.is_rect_visible(rect) {
        fish_art::line_portrait(&ui.painter_at(rect), fish.sex, look, rect.center(), size, t);
    }
}

impl LineSession {
    pub(super) fn selection_table(&mut self, ui: &mut Ui, t: f32) {
        ui.heading(tr("Отбор производителей"));
        crate::help::Tip::Selection.show(ui);
        self.selection.filters(ui);
        self.selection.refresh(&self.book);
        ui.add_space(5.);
        let action = self.selection.comparison(ui, &self.book, t);
        ui.add_space(5.);
        let result = self.selection.results(ui, &self.book, t);
        match action.or(result) {
            Some(Action::Inspect(id)) => self.focus = Some(id),
            Some(Action::Select(id)) => self.select(id),
            None => {}
        }
    }
}
