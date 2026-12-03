use super::video_reference::{self, Reference};
use super::{take_line, video_strains};
use crate::{egui::Ui, fish_art::BroodAge};
use guppy_garden::{
    Sex,
    breeding_room::Study,
    lineage::{Genome, Strain},
    localization::{pick, text as tr},
};

const SERIES: &str = "QjwrDgZNge0";
const PUBLISHER: &str = "Guppy Workshop";

pub(super) fn title() -> &'static str {
    "Guppy Workshop"
}

pub(super) fn show(ui: &mut Ui, controls: &mut Ui, selected: &mut usize, report10: &mut usize) -> Option<super::BreederChoice> {
    let entries = [
        pick("Фиолетовый дракон", "Purple Dragon"),
        pick("Скрещивание №12", "Cross 12"),
        pick("Красная роза альбинос", "Albino Red Rose"),
        super::workshop_ivory::title(),
        tr(Study::WorkshopCross7.label()),
        tr(Study::WorkshopCross10.label()),
        tr(Study::WorkshopCross11.label()),
        tr(Study::WorkshopCross16.label()),
        tr(Study::WorkshopCross15.label()),
        tr(Study::WorkshopDragonParentage.label()),
        super::workshop_update11::vacation_title(),
        super::workshop_update11::planted_title(),
        super::workshop_update10::title(),
        tr(Study::WorkshopCross1.label()),
    ];
    super::panels::picker(controls, SERIES, selected, entries.len(), |i| entries[i]);
    ui.heading(entries[*selected]);
    match *selected {
        0 => {
            ui.label(pick(
                "Автор сравнивает три группы молоди от двух самок. У одного молодого самца спинной плавник темнеет до фиолетового, пока на хвосте ещё заметен оранжевый. У других рыб рисунок корпуса проявляется иначе. По этому выпуску взрослый окрас всей группы ещё неизвестен.",
                "The breeder compares three groups of juveniles from two females. One young male’s dorsal fin is darkening toward purple while the tail still shows orange. Other fish are developing different body markings. The group’s eventual adult appearance was still unknown in this episode.",
            ));
            ui.horizontal_wrapped(|ui| {
                clip(ui, 80, "Сравнение выводков · 1:20", "Brood comparison · 1:20");
                clip(ui, 286, "Окрас спинного плавника · 4:46", "Dorsal fin colour · 4:46");
                clip(ui, 311, "Оранжевый хвост · 5:11", "Orange tail · 5:11");
            });
            let strain = Strain::WorkshopPurpleDragon;
            video_reference::compare(ui, Reference::shot(SERIES, 311), |ui, height| {
                ui.weak(pick("Молодой самец, около восьми недель", "Young male, about eight weeks old"));
                let look = Genome::founder(strain, Sex::Sire).appearance(Sex::Sire);
                video_strains::portrait_at_age(ui, Sex::Sire, look, height, BroodAge::at_week(8));
            });
            take_line(ui, strain)
        }
        1 => {
            cross_notes(ui);
            Reference::shot(SERIES, 922).paint(ui, 225.);
            ui.weak(pick(
                "На кадре показаны потомки. Ниже — игровые модели исходных линий. Готовый опыт находится в меню «Опыты».",
                "The still shows offspring. The game models below depict the founder stocks. The preset cross is in Experiments.",
            ));
            let mut offer = None;
            ui.columns(2, |columns| {
                for (ui, (strain, sex)) in columns.iter_mut().zip([
                    (Strain::WorkshopMagnoliaTiger, Sex::Dam),
                    (Strain::WorkshopSilveradoBlue, Sex::Sire),
                ]) {
                    ui.strong(strain.label());
                    video_strains::preview_fish(ui, strain, sex, 160.);
                    offer = take_line(ui, strain).or(offer);
                }
            });
            offer
        }
        2 => {
            ui.label(pick(
                "В кадре молодь из первых двух выводков, примерно пять недель. Видны светлые корпуса и хвосты разной насыщенности, от почти прозрачных до оранжевых. По окраске хвоста автор только предварительно различает пол в этой группе.",
                "These fish are from the first two broods and are about five weeks old. They have pale bodies and tails ranging from nearly clear to orange. The breeder uses tail colour as a tentative clue to sex in this group.",
            ));
            ui.horizontal_wrapped(|ui| {
                clip(ui, 1065, "Начало наблюдения · 17:45", "Fry segment · 17:45");
                clip(ui, 1080, "Хвосты молоди · 18:00", "Juvenile tails · 18:00");
                clip(ui, 1153, "Сравнение окраса · 19:13", "Colour comparison · 19:13");
            });
            let strain = Strain::WorkshopAlbinoRedRose;
            video_reference::compare(ui, Reference::shot(SERIES, 1153), |ui, height| {
                ui.weak(pick("Пятая неделя по игровой шкале роста", "Week five on the game’s growth scale"));
                let look = Genome::founder(strain, Sex::Sire).appearance(Sex::Sire);
                video_strains::portrait_at_age(ui, Sex::Sire, look, height, BroodAge::at_week(5));
            });
            take_line(ui, strain)
        }
        3 => super::workshop_ivory::show(ui),
        4 => super::workshop_update13::show(ui, Study::WorkshopCross7),
        5 => super::workshop_update13::show(ui, Study::WorkshopCross10),
        6 => super::workshop_update14::show(ui, Study::WorkshopCross11),
        7 => super::workshop_update14::show(ui, Study::WorkshopCross16),
        8 => super::workshop_update14::show(ui, Study::WorkshopCross15),
        9 => super::workshop_update11::show_parentage(ui),
        10 => {
            super::workshop_update11::show_vacation(ui);
            None
        }
        11 => {
            super::workshop_update11::show_planted(ui);
            None
        }
        12 => {
            super::workshop_update10::show(ui, controls, report10);
            None
        }
        _ => super::workshop_cross1::show(ui),
    }
}

pub(crate) fn cross_notes(ui: &mut Ui) {
    ui.label(pick(
        "В выпуске жёлтая тигровая Магнолия скрещена с синим Сильверадо. Автор показывает широкие хвосты F1, группу F2 и возвратную ветвь. Его цель — сохранить синюю окраску и варианты рисунка хвоста без получёрного участка корпуса.",
        "In the episode, Yellow Magnolia Tiger was crossed with Silverado Blue. The breeder shows the broad tails in F1, the F2 group and a backcross. His goal is to retain the blue colour and tail pattern options without the half-black body patch.",
    ));
    ui.horizontal_wrapped(|ui| {
        clip(ui, 410, "Исходное скрещивание · 6:50", "Original cross · 6:50");
        clip(ui, 468, "F2 и возвратная ветвь · 7:48", "F2 and backcross · 7:48");
        clip(ui, 922, "Повторный отбор · 15:22", "Second selection · 15:22");
        clip(ui, 995, "Синий отлив · 16:35", "Blue sheen · 16:35");
    });
    ui.label(pick(
        "В 15:22, через две недели после первого отбора, видны два самца с голубыми боками и тёмными хвостами с жёлтым кольцом. Автор оставляет более яркого. В другой группе он выбирает самца с синим отливом, который заметнее при повороте.",
        "At 15:22, two weeks after the first selection, two males show blue flanks and dark tails with a yellow ring. The breeder keeps the brighter fish. In the other group, he chooses a male whose blue sheen is easier to see as it turns.",
    ));
    ui.weak(pick(
        "В игре возвратная пара — сын F1 и исходная самка Магнолии. Из ролика известен порядок отбора, а полные генотипы родителей не приведены. Для синей окраски и рисунка игра использует свою модель наследования.",
        "In the game, the backcross pairs an F1 son with the original Magnolia female. The episode documents the selection process and gives no complete founder genotypes. The game uses its own model for the blue colour and pattern.",
    ));
}

fn clip(ui: &mut Ui, second: u16, ru: &'static str, en: &'static str) {
    crate::media::clip(ui, SERIES, second, pick(ru, en), PUBLISHER);
}
