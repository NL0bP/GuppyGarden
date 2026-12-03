use super::{
    BreedingRoom, Group, SelectedCell, Square, Ui, egui, percent,
    background_estimate_notice,
    square::{BackgroundLimit, Gamete, Marker, Outcome},
};
use guppy_garden::localized_format;
use guppy_garden::localization::pick;
use std::collections::BTreeMap;

// A homozygous parent can have two entries carrying the same allele.
fn gamete_weights(options: &[Gamete], selected: Gamete) -> (u32, u32) {
    let total = options.iter().map(|g| g.weight).sum();
    let matching = options
        .iter()
        .filter(|g| g.same_alleles(selected))
        .map(|g| g.weight)
        .sum();
    (matching, total)
}

fn all_matching(classes: &BTreeMap<(Group, String), u32>, result: &str) -> u32 {
    classes
        .iter()
        .filter(|((_, label), _)| label == result)
        .map(|(_, weight)| weight)
        .sum()
}

fn offspring(ui: &mut Ui, marker: Marker, square: &Square, child: &Outcome, weight: u32) {
    let counts = &square.distribution;
    let genotype = all_matching(&counts.genotypes, &child.genotype);
    ui.label(localized_format!(
        "Генотип — {}. Все клетки с таким генотипом вместе дают {} от всего потомства.",
        "Genotype — {}. All cells with this genotype add up to {} of all fry.",
        child.genotype,
        percent(genotype, square.total)
    ));
    if let Some(limit) = child.background_limit {
        ui.label(&child.phenotype);
        ui.weak(match limit {
            BackgroundLimit::UnknownCopies => pick(
                "У родителей есть неизвестные копии фона. Для оценки вероятности конкретного окраса нужны обе копии каждого локуса.",
                "The parents have unknown base-color copies. Estimating the probability of a specific base color requires both copies at each locus.",
            ),
            BackgroundLimit::OtherLociSegregate => pick(
                "Выбранные локусы дают генотип этой клетки. Остальные расщепляются. Полные формулы смотрите в прогнозе пары.",
                "The selected loci determine the genotype shown in this cell. The other loci segregate. The pair forecast shows the complete formulas.",
            ),
            BackgroundLimit::UnnamedHeterozygote => pick(
                "В этой формуле есть локусы с разными копиями. Таблица Сторожева даёт названия для четырёх пар одинаковых копий.",
                "This formula contains a locus with two different copies. Storozhev's table names backgrounds with matching copies at all four loci.",
            ),
        });
        return;
    }
    let phenotype = all_matching(&counts.phenotypes, &child.phenotype);
    let share = percent(phenotype, square.total);
    ui.label(if marker.loci().is_empty() {
        localized_format!(
            "Фенотип — {}. Во всей решётке клетки с таким фенотипом вместе дают {share} от всего потомства.",
            "Phenotype — {}. Across the whole grid, cells with this phenotype add up to {share} of all fry.",
            child.phenotype
        )
    } else {
        localized_format!(
            "Фон по таблице — {}. Во всей решётке клетки с таким названием фона вместе дают {share} от всего потомства.",
            "Base color in the table — {}. Across the whole grid, cells with this base-color name add up to {share} of all fry.",
            child.phenotype
        )
    });
    if child.group == Group::All {
        return;
    }
    let group_total = counts.totals[child.group as usize];
    let in_group = percent(weight, group_total);
    let matching = counts.phenotypes[&(child.group, child.phenotype.clone())];
    let phenotype_in_group = percent(matching, group_total);
    ui.label(if child.group == Group::Daughters {
        localized_format!(
            "Эта клетка даёт дочь. На неё приходится {in_group} дочерей. Все клетки с таким фенотипом вместе дают {phenotype_in_group} дочерей.",
            "This cell gives a daughter and accounts for {in_group} of daughters. All cells with this phenotype together account for {phenotype_in_group} of daughters."
        )
    } else {
        localized_format!(
            "Эта клетка даёт сына. На неё приходится {in_group} сыновей. Все клетки с таким фенотипом вместе дают {phenotype_in_group} сыновей.",
            "This cell gives a son and accounts for {in_group} of sons. All cells with this phenotype together account for {phenotype_in_group} of sons."
        )
    });
}

pub(super) fn show(ui: &mut Ui, square: &Square, book: &BreedingRoom, cell: SelectedCell) -> bool {
    let Some(child) = square.cells.get(cell.index) else {
        return true;
    };
    let marker = cell.source.marker;
    let row = cell.index / square.paternal.len() + 1;
    let column = cell.index % square.paternal.len() + 1;
    let mother = square.maternal[row - 1];
    let father = square.paternal[column - 1];
    let (same_maternal, maternal_total) = gamete_weights(&square.maternal, mother);
    let (same_paternal, paternal_total) = gamete_weights(&square.paternal, father);
    let weight = mother.weight * father.weight;
    let viewport = ui.ctx().content_rect().size();
    let dialog = egui::Modal::new(ui.id().with("cell-explanation")).show(ui.ctx(), |ui| {
        ui.set_width((viewport.x - 40.).clamp(1., 470.));
        egui::ScrollArea::vertical()
            .max_height((viewport.y - 80.).max(1.))
            .show(ui, |ui| {
                ui.heading(localized_format!("Разбор клетки", "How this cell works"));
                ui.weak(format!(
                    "{} × {} · {}",
                    book.name(cell.source.dam),
                    book.name(cell.sire),
                    marker.label()
                ));
                background_estimate_notice(ui, square);
                ui.label(localized_format!(
                    "Гамета матери — {} ({}), гамета отца — {} ({}).",
                    "The mother contributes {} ({}), and the father contributes {} ({}).",
                    mother.label(marker), percent(same_maternal, maternal_total),
                    father.label(marker), percent(same_paternal, paternal_total)
                ));
                if same_maternal > mother.weight || same_paternal > father.weight {
                    ui.weak(localized_format!(
                        "Если у родителя две одинаковые копии, таблица показывает каждую отдельно. Поэтому один результат может занимать несколько клеток.",
                        "A parent with two identical copies can contribute the same gamete either way. The grid shows the two copies separately, so several cells can give the same result."
                    ));
                }
                ui.label(localized_format!(
                    "Строка {row} и столбец {column} дают {} × {} = {} от всего потомства.",
                    "Row {row} and column {column} give {} × {} = {} of all fry.",
                    percent(mother.weight, maternal_total), percent(father.weight, paternal_total),
                    percent(weight, square.total)
                ));
                offspring(ui, marker, square, child, weight);
            });
        ui.button(localized_format!("К решётке", "Back to grid")).clicked()
    });
    dialog.inner || dialog.should_close()
}
