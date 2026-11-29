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
        for (title, values) in [
            (tr("Генотипы"), &counts.genotypes),
            (tr("Фенотипы"), &counts.phenotypes),
        ] {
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
                        egui::Frame::new()
                            .fill(grid::CELL)
                            .stroke(egui::Stroke::new(1_f32, grid::BORDER))
                            .inner_margin(egui::Margin::symmetric(9, 5))
                            .corner_radius(3)
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new(count.to_string())
                                            .size(20.)
                                            .strong()
                                            .color(grid::ACCENT),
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
