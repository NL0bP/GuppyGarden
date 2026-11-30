use super::{
    video_reference::{self, Reference},
    video_strains, workshop_update14,
};
use crate::{egui::Ui, fish_art::BroodAge};
use guppy_garden::{Sex, breeding_room::Study, localization::pick};

const SOURCE: &str = "wXwLZqe6E_E";
const C15: &str = "C15";
const C7: &str = "C7";
const C10: &str = "C10";

pub(super) fn title() -> &'static str {
    pick("Еженедельный отчёт №10", "Weekly Update #10")
}

pub(super) fn show(ui: &mut Ui, controls: &mut Ui, selected: &mut usize) {
    let chapters = [
        pick("Аквариумы на 3 галлона · 0:15", "3-gallon tanks · 0:15"),
        pick("C15 · 7 недель · 5:11", "C15 · Week 7 · 5:11"),
        pick("C7 · первые F2 · 9:51", "C7 · Early F2 · 9:51"),
        pick("C10 · разброс признаков · 19:20", "C10 · Variation · 19:20"),
        pick("Подготовка большого аквариума · 26:52", "Setting up the grow-out tank · 26:52"),
    ];
    super::panels::picker(controls, SOURCE, selected, chapters.len(), |i| chapters[i]);

    match *selected {
        0 => small_tanks(ui),
        1 => {
            cross_notes(ui, Study::WorkshopCross15);
            video_reference::compare(ui, Reference::shot(SOURCE, 403), |ui, height| {
                let example = workshop_update14::c15_example();
                ui.columns(2, |columns| {
                    for (column, (week, age_label)) in columns.iter_mut().zip([
                        (7, pick("7 недель", "7 weeks")),
                        (11, pick("11 недель", "11 weeks")),
                    ]) {
                        column.weak(age_label);
                        video_strains::portrait_at_age(
                            column,
                            Sex::Sire,
                            example.appearance(Sex::Sire),
                            height,
                            BroodAge::at_week(week),
                        );
                    }
                });
            });
            ui.weak(pick(
                "Справа один игровой самец F1 в двух возрастах. Размер и насыщенность окраса меняются по игровой шкале роста.",
                "The two portraits show the same game F1 male at different ages. Size and colour intensity follow the game’s growth scale.",
            ));
        }
        2 => {
            cross_notes(ui, Study::WorkshopCross7);
            Reference::shot(SOURCE, 923).paint(ui, 265.);
        }
        3 => {
            cross_notes(ui, Study::WorkshopCross10);
            Reference::shot(SOURCE, 1386).paint(ui, 265.);
        }
        _ => grow_out_tank(ui),
    }
}

pub(super) fn related(ui: &mut Ui, study: Study) {
    let code = match study {
        Study::WorkshopCross15 => C15,
        Study::WorkshopCross7 => C7,
        Study::WorkshopCross10 => C10,
        _ => return,
    };
    ui.push_id((SOURCE, code), |ui| {
        ui.collapsing(
            pick("Ранние наблюдения · отчёт №10", "Earlier footage · Weekly Update #10"),
            |ui| cross_notes(ui, study),
        );
    });
}

fn small_tanks(ui: &mut Ui) {
    ui.label(pick(
        "Автор показывает, как держит небольшие группы раздельно в аквариумах по 3 американских галлона (≈11,4 л). Видны молодь C15 и C10, поколение F2 и возвратная ветвь C12. Маркировка помогает связать каждую группу с её родителями.",
        "The breeder keeps small groups separate in 3-US-gallon tanks (about 11.4 litres). The tour shows C15 and C10 juveniles, plus the C12 F2 and backcross groups. Tank labels help track each group’s parents.",
    ));
    ui.label(pick(
        "У фиолетового дракона фонарик подчёркивает отлив у основания ещё красного хвоста. В возвратной ветви C11 к Vienna автор хочет получить округлый хвост и спинной плавник в форме параллелограмма.",
        "A flashlight brings out a purple sheen at the base of the Purple Dragon’s still-red tail. For the C11 backcross to Vienna, the breeder is aiming for a rounded tail and a parallelogram-shaped dorsal fin.",
    ));
    ui.horizontal_wrapped(|ui| {
        clip(ui, 0, "Введение · 0:00", "Introduction · 0:00");
        clip(ui, 15, "Аквариумы · 0:15", "Tank tour · 0:15");
        clip(ui, 55, "Возвратная ветвь C12 · 0:55", "C12 backcross · 0:55");
        clip(ui, 110, "Фиолетовый дракон · 1:50", "Purple Dragon · 1:50");
        clip(ui, 171, "Возврат C11 к Vienna · 2:51", "C11 backcross to Vienna · 2:51");
    });
    Reference::shot(SOURCE, 15).paint(ui, 265.);
}

fn cross_notes(ui: &mut Ui, study: Study) {
    match study {
        Study::WorkshopCross15 => {
            ui.label(pick(
                "C15 — самка Silverado Blue × самец El Tigre. В семь недель гибриды F1 выглядят крупнее чистых El Tigre, которые примерно на неделю моложе. По наблюдению автора, El Tigre созревают раньше. У гибридов виден тёмный участок ближе к хвосту и сине-зелёный отлив, который меняется при повороте.",
                "C15 pairs a Silverado Blue female with an El Tigre male. At seven weeks, the F1 hybrids look larger than pure El Tigre fish about a week younger. The breeder observes that El Tigre mature sooner. The hybrids show a dark patch near the tail and a blue-green sheen that shifts as they turn.",
            ));
            ui.label(pick(
                "В этом выпуске автор планирует получить F2 и вернуть дочерей F1 к El Tigre. В отчёте №14, на 11-й неделе, лучше видны зелёный отлив и прозрачный округлый край хвоста. При сравнении кадров учитывайте освещение и ракурс.",
                "In this episode the breeder plans an F2 and a backcross of F1 daughters to El Tigre. At week 11 in Update #14, the green sheen and clear rounded tail edge are easier to see. Lighting and viewing angle affect both observations.",
            ));
            ui.horizontal_wrapped(|ui| {
                clip(ui, 311, "C15 в 7 недель · 5:11", "C15 at 7 weeks · 5:11");
                clip(ui, 403, "Тёмный участок корпуса · 6:43", "Dark body patch · 6:43");
                clip(ui, 568, "Отлив при повороте · 9:28", "Sheen as fish turn · 9:28");
                workshop_update14::c15_comparison_clip(ui);
            });
        }
        Study::WorkshopCross7 => {
            ui.label(pick(
                "C7 — самка Yellow Tiger Half Moon × самец Yellow Saddleback. Автор отмечает, что название Half Moon плохо описывает хвосты показанных самцов. У выбранных самок хвосты шире и округлее. У F1 видны тёмное «седло», оранжевые и чёрные пятна. В ранней F2 одна рыбка уже напоминает Saddleback, у других проступают пятна и отдельные участки пигмента.",
                "C7 pairs a Yellow Tiger Half Moon female with a Yellow Saddleback male. The breeder finds that the Half Moon name poorly describes the males shown. His selected females had wider, rounder tails. F1 fish show a dark saddle and orange and black spots. In early F2, one juvenile already resembles a Saddleback and others show spots or patches of pigment.",
            ));
            ui.label(pick(
                "Автор собирается дорастить F2, прежде чем выбирать хвост и рисунок. Долю признаков по этим кадрам оценить нельзя.",
                "The breeder plans to grow out F2 before selecting for tail shape and pattern. The footage does not establish trait frequencies.",
            ));
            ui.horizontal_wrapped(|ui| {
                clip(ui, 591, "Обзор C7 · 9:51", "C7 overview · 9:51");
                clip(ui, 686, "Жёлтые рыбы · 11:26", "Yellow fish · 11:26");
                clip(ui, 776, "Рисунок F1 · 12:56", "F1 markings · 12:56");
                clip(ui, 923, "Молодь F2 · 15:23", "F2 juveniles · 15:23");
            });
        }
        Study::WorkshopCross10 => {
            ui.label(pick(
                "C10 — самка Silverado Blue × самец C7 F1. В родословной три исходные линии: Silverado Blue, Yellow Tiger Half Moon и Yellow Saddleback. У рыб F1 различаются пятна в передней части корпуса, степень затемнения сзади, окраска хвоста и заметность голубого отлива.",
                "C10 pairs a Silverado Blue female with a C7 F1 male. Its three founder lines are Silverado Blue, Yellow Tiger Half Moon and Yellow Saddleback. The F1 fish vary in forebody spotting, dark colour toward the tail, tail colour and the strength of the blue sheen.",
            ));
            ui.label(pick(
                "В отчёте №10 заводчик хочет дорастить больше рыб. Направление Blue Caps обсуждается позднее, в отчёте №13.",
                "In Update #10, the breeder wants to grow out more fish. He discusses the Blue Caps direction later, in Update #13.",
            ));
            ui.horizontal_wrapped(|ui| {
                clip(ui, 1160, "Обзор C10 · 19:20", "C10 overview · 19:20");
                clip(ui, 1255, "Сравнение молоди · 20:55", "Comparing juveniles · 20:55");
                clip(ui, 1386, "Хвосты и голубой отлив · 23:06", "Tails and blue sheen · 23:06");
            });
        }
        _ => {}
    }
}

fn grow_out_tank(ui: &mut Ui) {
    ui.label(pick(
        "В конце выпуска автор показывает начало обустройства 40-галлонного аквариума для подращивания C7 и C10. В нём видны губчатые фильтры и отдельные горшки. Автор планирует высадить криптокорины из культуры тканей. Продолжение показано в отчёте №11, в карточке «40-галлонный травник Guppy Workshop».",
        "At the end, the breeder shows the initial setup of a 40-gallon grow-out tank for C7 and C10. It has sponge filters and individual pots, with tissue-cultured Cryptocoryne planned. Update #11 continues the tour in the 40-gallon Guppy Workshop planted tank card.",
    ));
    ui.horizontal_wrapped(|ui| {
        clip(ui, 1612, "Аквариум для подращивания · 26:52", "Grow-out tank · 26:52");
        clip(ui, 1664, "Горшки и фильтры · 27:44", "Pots and filters · 27:44");
    });
    Reference::shot(SOURCE, 1664).paint(ui, 265.);
}

fn clip(ui: &mut Ui, second: u16, ru: &'static str, en: &'static str) {
    crate::media::clip(ui, SOURCE, second, pick(ru, en), "Guppy Workshop");
}
