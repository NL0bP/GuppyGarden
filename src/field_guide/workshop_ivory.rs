use super::{
    take_line, video_reference::{self, Reference}, video_strains,
};
use crate::egui::Ui;
use guppy_garden::{
    Sex,
    lineage::{Appearance, Genome, Strain},
    localization::pick,
};
use rand::{SeedableRng, rngs::SmallRng};

const SOURCE: &str = "AMq0gEHqmo8";
const DAM: Strain = Strain::WorkshopIvoryPurpleMosaic;
const SIRE: Strain = Strain::WorkshopBlueMetalSnakeskin;

pub(super) fn title() -> &'static str {
    pick("Мозаика айвори × металлическая змеиная кожа", "Ivory Mosaic × Metal Snakeskin")
}

pub(super) fn show(ui: &mut Ui) -> Option<super::BreederChoice> {
    cross_notes(ui);
    video_reference::compare(ui, Reference::shot(SOURCE, 546), |ui, height| {
        ui.strong(pick("Пример самца F1", "Example F1 male"));
        video_strains::portrait(ui, Sex::Sire, aquarium_example(), height);
    });
    ui.separator();
    ui.strong(pick("Исходная пара", "Starting pair"));
    let mut offer = None;
    ui.columns(2, |columns| {
        for (ui, (strain, sex)) in columns.iter_mut().zip([(DAM, Sex::Dam), (SIRE, Sex::Sire)]) {
            ui.strong(strain.label());
            video_strains::preview_fish(ui, strain, sex, 155.);
            offer = take_line(ui, strain).or(offer);
        }
    });
    offer
}

pub(super) fn aquarium_example() -> Appearance {
    let mut rng = SmallRng::seed_from_u64(546);
    Genome::offspring(
        Genome::founder(DAM, Sex::Dam),
        Genome::founder(SIRE, Sex::Sire),
        Sex::Sire,
        &mut rng,
    )
    .appearance(Sex::Sire)
}

pub(crate) fn cross_notes(ui: &mut Ui) {
    ui.label(pick(
        "Исходная пара. К самкам пурпурной мозаики айвори автор подобрал светло-синего самца. У самца блестит передняя часть корпуса, за ней виден сетчатый рисунок, а хвост преимущественно синий.",
        "Starting pair. The breeder chose a light blue male for the Ivory Purple Mosaic females. The male has a metallic forebody, a reticulated pattern farther back and a mostly blue tail.",
    ));
    ui.horizontal_wrapped(|ui| {
        clip(ui, 26, "Металлическая линия · 0:26", "Metal line · 0:26");
        clip(ui, 225, "Пурпурная мозаика айвори · 3:45", "Ivory Purple Mosaic · 3:45");
        clip(ui, 318, "Исходная пара · 5:18", "Starting pair · 5:18");
    });
    ui.label(pick(
        "Первый выводок F1. Автор насчитал пять самцов и немного больше самок. У показанных взрослых самцов светлые хвосты с тонким тёмным узором, оливковая отметина на боку и тёмная зона у основания хвоста. На голове металлический блеск слабее, чем у отца. Частоты этих признаков по следующим выводкам автор не приводит.",
        "First F1 brood. The breeder counted five males and slightly more females. The adult males shown have pale tails with fine dark markings, an olive patch on the flank and a dark area at the tail base. Their heads show less metallic sheen than the sire's. The breeder gives no frequencies for these traits in later broods.",
    ));
    ui.horizontal_wrapped(|ui| {
        clip(ui, 423, "Молодь F1 · 7:03", "F1 juveniles · 7:03");
        clip(ui, 486, "Взрослые самцы F1 · 8:06", "Adult F1 males · 8:06");
        clip(ui, 546, "Сравнение с родителями · 9:06", "Comparison with parents · 9:06");
    });
    ui.label(pick(
        "Возвратные пары. Самок F1 подсадили к светло-синему самцу металлической линии, а самцов F1 — к самкам исходной линии айвори. В выпуске показаны постановки пар. Их потомство и F2 автор ещё не показывал.",
        "Backcrosses. F1 females were paired with a light blue male from the metal line. F1 males were paired with females from the original Ivory line. The episode shows the pairings. Backcross offspring and F2 had yet to be shown.",
    ));
    ui.horizontal_wrapped(|ui| {
        clip(ui, 735, "Дочери F1 × металлический самец · 12:15", "F1 daughters × metal male · 12:15");
        clip(ui, 773, "Самки айвори × сыновья F1 · 12:53", "Ivory females × F1 sons · 12:53");
    });
    ui.weak(pick(
        "Игра передаёт варианты декоративного окраса от обоих родителей. Сочетание вариантов этих двух линий даёт светлый узорчатый хвост и менее выраженный металлический окрас. Это приближение по кадрам. Объяснения автора про Y-хромосому и айвори остаются гипотезами для этого скрещивания.",
        "The game passes on coat variants from both parents. Combining variants from these two lines gives a pale patterned tail and a less pronounced metallic coat. This is an approximation based on the footage. The breeder's Y-chromosome and Ivory explanations remain hypotheses for this cross.",
    ));
}

fn clip(ui: &mut Ui, second: u16, ru: &'static str, en: &'static str) {
    crate::media::clip(ui, SOURCE, second, pick(ru, en), "Guppy Workshop");
}
