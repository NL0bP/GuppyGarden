use super::{BreedingRoom, FishId, LineSession, Litter, Parentage, Study, Ui, egui};
use guppy_garden::localization::text as tr;
use square::{Counts, Group, Marker, Square};

mod explanation;
mod grid;
mod square;
use grid::matrix;
#[cfg(test)]
mod tests;

#[derive(Default)]
pub(super) struct PunnettView {
    pub(super) litter: Option<usize>,
    marker: square::Marker,
    selected: Option<SelectedCell>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct PredictionSource {
    litter: Option<usize>,
    family: usize,
    dam: FishId,
    father: Option<Parentage>,
    marker: Marker,
}

#[derive(Clone, Copy)]
struct SelectedCell {
    source: PredictionSource,
    sire: FishId,
    index: usize,
}

impl PunnettView {
    pub(super) fn prefer_study(&mut self, study: Study) {
        if study == Study::BlueGrass {
            self.marker = Marker::AsianBlau;
        } else if study == Study::WorkshopCross1 {
            self.marker = Marker::WorkshopCross1;
        }
    }

    pub(super) fn select_litter(&mut self, index: usize) {
        self.litter = Some(index);
    }
    pub(super) fn select_current(&mut self) {
        self.litter = None;
    }
}

impl LineSession {
    pub(super) fn quick_forecasts(&mut self, ui: &mut Ui) {
        use guppy_garden::localization::pick;
        let Some(Parentage::Known(id)) = self.book.planned_father() else { return };
        let Some(dam) = self.book.fish(self.book.family().pair[0]) else { return };
        let Some(sire) = self.book.fish(id) else { return };
        let (dam, sire) = (dam.genome.genotype(), sire.genome.genotype());
        ui.add_space(4.);
        ui.colored_label(crate::appearance::accent(ui), crate::appearance::title(pick("БЫСТРЫЙ ПРОГНОЗ", "QUICK FORECAST"), 11.));
        let mut chosen = None;
        let columns = if ui.available_width() >= 680. { 4 } else if ui.available_width() >= 320. { 2 } else { 1 };
        for row in [Marker::Blond, Marker::Albino, Marker::Lutino, Marker::AsianBlau].chunks(columns) {
            ui.columns(row.len(), |cols| {
                for (ui, &marker) in cols.iter_mut().zip(row) {
                    let frame = crate::appearance::card(ui).show(ui, |ui| {
                        ui.take_available_width();
                        ui.set_min_height(75.);
                        ui.weak(crate::appearance::title(marker.label().to_uppercase(), 11.));
                        let parents = format!("{} × {}", square::classify(marker, &dam).genotype, square::classify(marker, &sire).genotype);
                        ui.label(crate::appearance::title(parents, 18.));
                        match Square::cross(marker, dam, sire) {
                            Ok(square) => { ui.colored_label(crate::appearance::accent(ui),
                                guppy_garden::localized_format!("Вариантов генотипа · {}", "Genotype outcomes · {}", square.distribution.genotypes.len())); }
                            Err(reason) => { ui.weak(reason); }
                        }
                    });
                    if ui.interact(frame.response.rect, ui.id().with(marker), egui::Sense::click())
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .on_hover_text(tr("Таблица Менделя")).clicked() { chosen = Some(marker); }
                }
            });
        }
        if let Some(marker) = chosen {
            self.open_tab(super::Tab::Mendel);
            self.punnett_view.select_current();
            self.punnett_view.marker = marker;
        }
    }

    pub(super) fn forecast_dashboard(&mut self, ui: &mut Ui) {
        use guppy_garden::localization::pick;
        crate::appearance::card(ui).show(ui, |ui| {
            ui.take_available_width();
            ui.label(crate::appearance::title(pick("ТАБЛИЦА МЕНДЕЛЯ · ПРОГНОЗ ВЫВОДКА", "PUNNETT SQUARE · BROOD FORECAST"), 13.));
            if ui.available_width() >= 755. {
                let width = ui.available_width();
                ui.horizontal_top(|ui| {
                    ui.allocate_ui_with_layout(egui::vec2(width * 0.48, 0.), egui::Layout::top_down(egui::Align::Min), |ui| {
                        ui.set_width(width * 0.48);
                        self.current_pair_prediction(ui);
                    });
                    ui.allocate_ui_with_layout(egui::vec2(width * 0.25, 0.), egui::Layout::top_down(egui::Align::Min), |ui| {
                        ui.set_width(width * 0.25);
                        let marker = self.punnett_view.marker;
                        let title = if marker.loci().is_empty() {
                            pick("ПРИЗНАКИ ВЫВОДКА", "BROOD TRAITS")
                        } else {
                            pick("ФОН ПО ТАБЛИЦЕ", "BASE COLOR FROM TABLE")
                        };
                        ui.weak(crate::appearance::title(title, 11.));
                        if let Some(Parentage::Known(sire)) = self.book.planned_father() {
                            let dam = self.book.family().pair[0];
                            if let (Some(d), Some(s)) = (self.book.fish(dam), self.book.fish(sire))
                                && let Ok(square) = Square::cross(marker, d.genome.genotype(), s.genome.genotype()) {
                                for ((group, label), weight) in &square.distribution.phenotypes {
                                    let share = percent(*weight, square.distribution.totals[*group as usize]);
                                    if marker.linked() { ui.weak(group.label()); }
                                    ui.label(format!("{label} · {share}"));
                                }
                            }
                        } else { ui.weak(pick("Выберите запись отца в таблице.", "Check the sire record in the square.")); }
                    });
                    ui.vertical(|ui| {
                        ui.set_width((width * 0.27 - 2. * ui.spacing().item_spacing.x).max(1.));
                        self.breeding_controls(ui);
                    });
                });
            } else {
                self.current_pair_prediction(ui);
                self.breeding_controls(ui);
            }
        });
    }

    pub(super) fn current_pair_prediction(&mut self, ui: &mut Ui) {
        let book = &self.book;
        let view = &mut self.punnett_view;
        let mut open_full = false;
        let mut choice = None;
        ui.vertical(|ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {

                egui::ComboBox::from_id_salt("workbench-locus")
                    .width(ui.available_width().clamp(80., 270.))
                    .truncate()
                    .selected_text(view.marker.label())
                    .show_ui(ui, |ui| {
                        for marker in Marker::ALL {
                            ui.selectable_value(&mut view.marker, marker, marker.label());
                        }
                    });
                open_full = ui.button(guppy_garden::localization::pick(
                    "Подробный прогноз", "Full forecast"
                )).clicked();
            });
            let source = PredictionSource {
                litter: None,
                family: book.active,
                dam: book.family().pair[0],
                father: book.planned_father(),
                marker: view.marker,
            };
            match source.father {
                Some(Parentage::Known(sire)) => choice = compact_prediction(ui, book, source, sire),
                Some(Parentage::Candidates(ids)) => {
                    ui.weak(tr("В выводке возможны два отца. Каждый расчёт показывает результат при указанном отце."));
                    for sire in ids {
                        ui.push_id(sire, |ui| {
                            crate::appearance::collapsing_wrapped(ui, book.name(sire), |ui| {
                                if let Some(cell) = compact_prediction(ui, book, source, sire) {
                                    choice = Some(cell);
                                }
                            });
                        });
                    }
                }
                _ => { ui.weak(tr("Отец неизвестен. Для родительской таблицы нужны гаметы обоих производителей.")); }
            }
        });
        if open_full || choice.is_some() {
            self.open_tab(super::Tab::Mendel);
            self.punnett_view.select_current();
            self.punnett_view.selected = choice;
        }
    }

    pub(super) fn punnett(&mut self, ui: &mut Ui) {
        let book = &self.book;
        let view = &mut self.punnett_view;
        ui.heading(tr("Решётка Пеннета"));
        crate::help::Tip::Mendel.show(ui);
        if view.litter.is_some_and(|i| i >= book.broods.len()) {
            view.select_current();
        }
        ui.label(tr("Рассчитать для"));
        let count = book.broods.len();
        let mut position = view.litter.map_or(0, |i| count - i);
        let source_at = |pos| (pos > 0).then(|| count - pos);
        crate::navigation::picker(ui, "punnett-litter", &mut position, count + 1, |pos| source_name(book, source_at(pos)));
        view.litter = source_at(position);
        ui.label(tr("Признак или локус"));
        let mut locus = Marker::ALL.iter().position(|&marker| marker == view.marker).unwrap();
        crate::navigation::picker(ui, "punnett-locus", &mut locus, Marker::ALL.len(), |i| Marker::ALL[i].label());
        view.marker = Marker::ALL[locus];
        let marker = view.marker;
        let litter = view.litter.and_then(|i| book.broods.get(i));
        let dam = litter.map_or_else(|| book.family().pair[0], |l| l.dam);
        let father = litter.map_or_else(|| book.planned_father(), |l| Some(l.father));
        let source = PredictionSource {
            litter: view.litter,
            family: litter.map_or(book.active, |l| l.family),
            dam,
            father,
            marker,
        };
        if view.selected.is_some_and(|cell| cell.source != source) {
            view.selected = None;
        }
        ui.label(guppy_garden::localized_format!(
            "Мать · {}",
            "Mother · {}",
            book.name(dam)
        ));
        match marker {
            Marker::Var => {
                ui.weak(guppy_garden::localized_format!("Var обозначает пёстрый вариант, Var+ — исходный. Различные копии на отцовских X и Y могут обменяться. В модели линии Khoo частота рекомбинации {}.", "Var means variegated and Var+ means original. Different copies on paternal X and Y can recombine. In the Khoo model, the recombination rate is {}.",percent(guppy_garden::lineage::VAR_RECOMBINANTS_PER_THOUSAND,1000)));
            }
            Marker::Malinka => {
                ui.weak(tr("Сын получает X от матери и Y от отца. Дочь получает по одной X от каждого родителя. В изученной семье рисунок виден у самцов."));
            }
            Marker::WorkshopCross1 => {
                ui.weak(guppy_garden::localization::pick(
                    "Учебная гипотеза C1. Hb на X даёт затемнение корпуса, Sr на Y даёт отлив сыновьям. Сила затемнения меняется. Альбинизм скрывает затемнение. В реальной выборке F2 заводчик отнёс к получёрным 4 из 9 самцов.",
                    "C1 teaching hypothesis. Hb on X darkens the body, while Sr on Y adds sheen in sons. Darkness varies and albinism masks it. In the real F2 sample the breeder classified 4 of 9 males as half-black.",
                ));
            }
            Marker::Maculatus => {
                ui.weak(tr("Фактор пятна на Y передаётся сыну. Рецессивный фон b/b скрывает пятно. В таблицу включены X/Y и обе родительские копии blond."));
                let carries_albino = |id| {
                    book.fish(id).is_some_and(|fish| fish.genome.genotype().albino.contains(&true))
                };
                let sire_carries_albino = match father {
                    Some(Parentage::Known(id)) => carries_albino(id),
                    Some(Parentage::Candidates(ids)) => ids.into_iter().any(carries_albino),
                    _ => false,
                };
                if carries_albino(dam) || sire_carries_albino {
                    ui.weak(tr("Альбинизм a/a также скрывает пятно. В заголовке гаметы дополнительно показана копия a, если она передана."));
                }
            }
            Marker::Blond => {
                ui.weak(tr(
                    "Каждый родитель передаёт одну копию. Для светлого фона нужны две копии b.",
                ));
            }
            Marker::Albino => {
                ui.weak(tr("Красные глаза появляются при двух копиях a. Рыба A/a выглядит обычно и может передать a потомству."));
            }
            Marker::Lutino => {
                ui.weak(tr("Две копии l дают винно-красные глаза. Если у рыбы также a/a, в игре видны светло-красные глаза альбиноса."));
            }
            Marker::AsianBlau => {
                ui.weak(tr("По Asian Blau каждый родитель даёт R или r независимо от пола. У рыб с Gra сочетания RR, Rr и rr дают красную, голубую и гладкую синюю формы. Когда Gra может расщепляться, таблица показывает ещё и X/Y."));
            }
            _ => {
                ui.weak(tr("M, G, E и X — аутосомные фоновые локусы модели Сторожева. Для названия полного фона нужны все четыре. G и E в расчёте расходятся независимо."));
            }
        }
        match father {
            Some(Parentage::Known(sire)) => {
                prediction(ui, book, source, sire, None, &mut view.selected)
            }
            Some(Parentage::Candidates(candidates)) => {
                ui.label(tr("В выводке возможны два отца. Каждый расчёт показывает результат при указанном отце."));
                for (i, sire) in candidates.into_iter().enumerate() {
                    prediction(ui, book, source, sire, Some(i + 1), &mut view.selected);
                }
            }
            Some(Parentage::Unrecorded) | None => {
                ui.label(tr(
                    "Отец неизвестен. Для родительской таблицы нужны гаметы обоих производителей.",
                ));
            }
        }
        if let Some(litter) = litter {
            let counts = observations(book, litter, marker);
            ui.separator();
            ui.heading(guppy_garden::localized_format!(
                "Фактическое потомство · {}",
                "Observed offspring · {}",
                litter.count
            ));
            counts_ui(ui, &counts, marker, false);
        } else if let Some((i, _)) = book
            .family_broods(book.active)
            .rev()
            .find(|(_, l)| l.dam == dam && Some(l.father) == father)
        {
            if ui
                .button(guppy_garden::localized_format!(
                    "Открыть недавний выводок №{}",
                    "Open recent brood #{}",
                    i + 1
                ))
                .clicked()
            {
                view.select_litter(i);
            }
        } else if !book.broods.is_empty() {
            ui.weak(tr(
                "Для сравнения с фактическими числами выберите записанный выводок.",
            ));
        }
    }
}

fn compact_prediction(ui: &mut Ui, book: &BreedingRoom, source: PredictionSource, sire: FishId) -> Option<SelectedCell> {
    let [Some(mother), Some(father)] = [book.fish(source.dam), book.fish(sire)] else {
        ui.weak(tr("В записи отсутствуют данные производителя."));
        return None;
    };
    let marker = source.marker;
    match Square::cross(marker, mother.genome.genotype(), father.genome.genotype()) {
        Ok(square) => {
            background_estimate_notice(ui, &square);
            grid::compact_matrix(ui, &square, marker).map(|index| SelectedCell { source, sire, index })
        }
        Err(reason) => {
            ui.weak(reason);
            None
        }
    }
}

fn background_estimate_notice(ui: &mut Ui, square: &Square) {
    if square.uses_background_estimates {
        ui.weak(guppy_garden::localization::pick(
            "Прогноз использует копии фона, оценённые по внешности (*).",
            "This forecast uses base-color copies estimated from appearance (*).",
        ));
    }
}

fn source_name(book: &BreedingRoom, litter: Option<usize>) -> String {
    match litter {
        Some(i) => guppy_garden::localized_format!(
            "Выводок №{} · {}",
            "Brood #{} · {}",
            i + 1,
            book.families[book.broods[i].family].display_name()
        ),
        None => guppy_garden::localized_format!(
            "Текущая пара · {}",
            "Current pair · {}",
            book.family().display_name()
        ),
    }
}

fn observations(book: &BreedingRoom, litter: &Litter, marker: Marker) -> Counts {
    let mut counts = Counts::default();
    for id in litter.ids() {
        if let Some(fish) = book.fish(id) {
            counts.add(&square::classify(marker, &fish.genome.genotype()), 1);
        }
    }
    counts
}

fn prediction(
    ui: &mut Ui,
    book: &BreedingRoom,
    source: PredictionSource,
    sire: FishId,
    candidate: Option<usize>,
    selected: &mut Option<SelectedCell>,
) {
    let PredictionSource { dam, marker, .. } = source;
    ui.add_space(4.);
    let label = candidate.map_or_else(
        || tr("Отец").into(),
        |i| guppy_garden::localized_format!("Возможный отец {i}", "Possible father {i}"),
    );
    ui.strong(format!("{label} · {}", book.name(sire)));
    let (Some(mother), Some(father)) = (book.fish(dam), book.fish(sire)) else {
        ui.label(tr("В записи отсутствуют данные производителя."));
        return;
    };
    let square = match Square::cross(marker, mother.genome.genotype(), father.genome.genotype()) {
        Ok(square) => square,
        Err(reason) => {
            ui.label(reason);
            return;
        }
    };
    ui.push_id(
        (
            "punnett-candidate",
            source.litter,
            source.family,
            dam,
            sire,
            marker,
        ),
        |ui| {
            background_estimate_notice(ui, &square);
            if let Some(index) = matrix(ui, &square, marker) {
                *selected = Some(SelectedCell {
                    source,
                    sire,
                    index,
                });
            }
            if let Some(cell) = *selected
                && cell.sire == sire
                && explanation::show(ui, &square, book, cell)
            {
                *selected = None;
            }
            ui.strong(tr("Ожидаемые доли"));
            counts_ui(ui, &square.distribution, marker, true);
        },
    );
}

fn percent(weight: u32, total: u32) -> String {
    let scaled = weight * 100_000 / total;
    let remainder = scaled % 1000;
    if remainder == 0 {
        return format!("{}%", scaled / 1000);
    }
    let part = format!("{remainder:03}");
    guppy_garden::localized_format!(
        "{},{}%",
        "{}.{}%",
        scaled / 1000,
        part.trim_end_matches('0')
    )
}

fn counts_ui(ui: &mut Ui, counts: &Counts, marker: Marker, expected: bool) {
    let groups: &[Group] = if marker.linked() {
        &[Group::Daughters, Group::Sons]
    } else {
        &[Group::All]
    };
    for &group in groups {
        let n = counts.totals[group as usize];
        if marker.linked() {
            if expected {
                ui.strong(guppy_garden::localized_format!(
                    "{} · доли внутри пола",
                    "{} · proportions within sex",
                    group.label()
                ));
            } else {
                ui.strong(format!("{} · {n}", group.label()));
            }
        }
        if n == 0 {
            ui.weak(tr("В этом выводке таких рыб нет."));
            continue;
        }
        let trait_title = if marker.loci().is_empty() {
            tr("Фенотипы")
        } else {
            guppy_garden::localization::pick("Фон по таблице Сторожева", "Base color in Storozhev's table")
        };
        for (title, values) in [(tr("Генотипы"), &counts.genotypes), (trait_title, &counts.phenotypes)] {
            let classes = values.iter().filter(|((g, _), _)| *g == group);
            if expected {
                let labels = classes
                    .map(|((_, label), &count)| format!("{label} · {}", percent(count, n)))
                    .collect::<Vec<_>>();
                ui.label(format!("{title}     {}", labels.join("     ")));
            } else {
                ui.strong(title);
                ui.horizontal_wrapped(|ui| {
                    for ((_, label), &count) in classes {
                        let surface = if ui.visuals().dark_mode { grid::CELL } else { ui.visuals().faint_bg_color };
                        let stroke = if ui.visuals().dark_mode {
                            egui::Stroke::new(1_f32, grid::BORDER)
                        } else {
                            ui.visuals().window_stroke
                        };
                        egui::Frame::new()
                            .fill(surface)
                            .stroke(stroke)
                            .inner_margin(egui::Margin::symmetric(9, 5))
                            .corner_radius(3)
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new(count.to_string())
                                            .size(20.)
                                            .strong()
                                            .color(crate::appearance::accent(ui)),
                                    );
                                    ui.label(label);
                                });
                            });
                    }
                });
            }
        }
    }
}
