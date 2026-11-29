use super::{
    take_line,
    video_reference::{self, Reference},
    video_strains,
};
use crate::egui::Ui;
use guppy_garden::{Sex, lineage::Strain, localization::pick};

const SOURCE: &str = "9A7o_MiVnZE";

pub(super) fn vacation_title() -> &'static str {
    pick("Перед отпуском · рыбная комната", "Before vacation · Fish room")
}

pub(super) fn planted_title() -> &'static str {
    pick("40-галлонный травник Guppy Workshop", "Guppy Workshop’s 40-gallon planted tank")
}

pub(super) fn show_vacation(ui: &mut Ui) {
    ui.label(pick(
        "Перед отъездом на неделю автор собирался просифонить дно и подменить не менее 20% воды в своих аквариумах. В рыбной комнате он рассчитывал на дневной свет из окон. Для трёх аквариумов с новыми растениями этажом ниже он планировал таймеры освещения.",
        "Before leaving for a week, the breeder planned to siphon debris and change at least 20% of the water in his tanks. The fish room had daylight from the windows. For the three tanks with new plants downstairs, he planned to use light timers.",
    ));
    ui.label(pick(
        "Отдельно он отметил только что родившихся мальков «Красная роза альбинос». На момент съёмки он ещё не знал, как они перенесут его отсутствие. Здесь описана подготовка конкретной рыбной комнаты автора.",
        "He singled out the newly born Albino Red Rose fry. At the time of filming he did not know how they would fare while he was away. This is a record of how he prepared his own fish room.",
    ));
    ui.horizontal_wrapped(|ui| {
        clip(ui, 0, "Вступление · 0:00", "Introduction · 0:00");
        clip(ui, 74, "Уборка и подмена · 1:14", "Cleaning and water change · 1:14");
        clip(ui, 124, "Мальки перед отъездом · 2:04", "Fry before departure · 2:04");
        clip(ui, 226, "Таймеры света · 3:46", "Lighting timers · 3:46");
    });
    Reference::shot(SOURCE, 74).paint(ui, 250.);
}

pub(crate) fn parentage_notes(ui: &mut Ui) {
    ui.label(pick(
        "В привозном трио были две самки и синий самец. У ранней молоди видны красно-оранжевые хвосты, местами контрастные грудные плавники и синеватый хвостовой стебель. По этим признакам автор рассматривает две версии. Мальки могли быть от синего самца или от более раннего, неустановленного самца.",
        "The imported trio had two females and a blue male. Early offspring show red-orange tails, with contrasting pectoral fins and bluish tail bases in some fish. The breeder considers two possibilities. The fry could be from the blue male or from an earlier, unidentified male.",
    ));
    ui.horizontal_wrapped(|ui| {
        clip(ui, 265, "Обсуждение отцовства · 4:25", "Parentage discussion · 4:25");
        clip(ui, 301, "Синий самец и две самки · 5:01", "Blue male and both females · 5:01");
        clip(ui, 347, "Молодь с красными хвостами · 5:47", "Red-tailed juveniles · 5:47");
        clip(ui, 434, "Второй выводок · 7:14", "Second brood · 7:14");
    });
    ui.label(pick(
        "После смены самцов автор собирался держать самок отдельно и записывать последующие помёты. Возможность использования сохранённой спермы оставляет отцовство ранних выводков открытым. Во время съёмки ещё не было установлено, какой самец дал каждый выводок.",
        "After changing the males, the breeder planned to keep the females separately and record subsequent broods. The possibility of stored sperm leaves early paternity open. At the time of filming, the sire of each brood had yet to be established.",
    ));
    ui.horizontal_wrapped(|ui| {
        clip(ui, 754, "Уточнение о сохранённой сперме · 12:34", "Stored sperm clarification · 12:34");
        clip(ui, 838, "Новые самцы · 13:58", "Replacement males · 13:58");
        clip(ui, 905, "План следующих выводков · 15:05", "Plans for later broods · 15:05");
    });
    ui.weak(pick(
        "В игре ранний краснохвостый самец — условная модель. Таблица сравнивает версии по заданным генотипам. Совпадение окраса с расчётом само по себе не устанавливает отцовство.",
        "The earlier red-tailed male is a hypothetical model. The table compares the alternatives using game genotypes. A matching colour alone does not establish paternity.",
    ));
}

pub(super) fn show_parentage(ui: &mut Ui) -> Option<Strain> {
    parentage_notes(ui);
    video_reference::compare(ui, Reference::shot(SOURCE, 301), |ui, height| {
        ui.columns(2, |columns| {
            video_strains::preview_fish(
                &mut columns[0], Strain::WorkshopDragonImport, Sex::Dam, height,
            );
            video_strains::preview_fish(
                &mut columns[1], Strain::WorkshopDragonTrioBlue, Sex::Sire, height,
            );
        });
    });
    ui.weak(pick(
        "В опыте «Кто отец? · Фиолетовый дракон» две самки записываются раздельно.",
        "In Who’s the sire? · Purple Dragon, the females have separate records.",
    ));
    ui.horizontal_wrapped(|ui| {
        let dam = take_line(ui, Strain::WorkshopDragonImport);
        let sire = take_line(ui, Strain::WorkshopDragonTrioBlue);
        dam.or(sire)
    }).inner
}

pub(super) fn show_planted(ui: &mut Ui) {
    ui.label(pick(
        "Для подращивания автор оборудовал длинный 40-галлонный аквариум. Растения стоят в отдельных подписанных горшках. Их можно вынуть, чтобы освободить место для уборки или вылова рыб. На записи видны губочные фильтры, освещение и отдельный высокий аквариум с таким же способом посадки.",
        "The breeder set up a long 40-gallon aquarium for growing fish out. Plants sit in individually labelled pots that can be removed to make space for cleaning or netting fish. The footage shows sponge filters, lighting and a separate tall tank using the same planting method.",
    ));
    ui.label(pick(
        "В длинном аквариуме автор собирался поставить таймер примерно на восемь часов. Это исходная запись перед отъездом. В конце выпуска он показывает также рыб C7 в другом аквариуме с горшками.",
        "He planned to set the timer on the long tank to about eight hours. This is his reference footage from before the trip. Near the end, he also shows C7 fish in another tank with potted plants.",
    ));
    ui.horizontal_wrapped(|ui| {
        clip(ui, 1010, "Большой травник · 16:50", "Large planted tank · 16:50");
        clip(ui, 1056, "Горшки, фильтр и свет · 17:36", "Pots, filter and light · 17:36");
        clip(ui, 1152, "Завершение обзора длинного аквариума · 19:12", "End of the long tank tour · 19:12");
        clip(ui, 1236, "Растения в высоком аквариуме · 20:36", "Plants in the tall tank · 20:36");
        clip(ui, 1450, "C7 среди растений · 24:10", "C7 swimming among plants · 24:10");
    });
    Reference::shot(SOURCE, 1056).paint(ui, 285.);
}

fn clip(ui: &mut Ui, second: u16, ru: &'static str, en: &'static str) {
    crate::media::clip(ui, SOURCE, second, pick(ru, en), "Guppy Workshop");
}
