use crate::egui::Ui;
use guppy_garden::localization::pick;

const SOURCE: &str = "Wo1PMEbU8hw";

pub(super) fn show_source(ui: &mut Ui) {
    ui.label(pick(
        "Исходная флоридская пара. В первом выводке автор насчитал 3 мальков с искривлением позвоночника или отсутствующим хвостовым плавником из 7, во втором — 9 из 26. Итого 12 из 33, около 36%.",
        "Original Florida pair. The author reported a bent spine or missing tail fin in 3 of 7 fry in the first brood and 9 of 26 in the second. That is 12 of 33, about 36%.",
    ));
    ui.horizontal_wrapped(|ui| {
        clip(ui, 26, "Исходная линия · 0:26", "Original line · 0:26");
        clip(ui, 94, "Самец Florida PM · 1:34", "Florida PM male · 1:34");
        clip(ui, 140, "Самка Asia PF · 2:20", "Asia PF female · 2:20");
    });

    ui.label(pick(
        "Первое поколение. В двух выводках F1, суммарно около 50–60 рыб, автор не заметил этих деформаций. Это наблюдение одной пары. Чтобы установить причину исходных деформаций и оценить эффект ауткросса, потребовались бы повторные скрещивания и сравнение в одинаковых условиях.",
        "First generation. The author saw none of these deformities in two F1 broods totalling about 50–60 fish. This is an observation from one pair. Establishing the cause of the original deformities and measuring the effect of the outcross would require repeat crosses under comparable conditions.",
    ));
    ui.label(pick(
        "У дочерей автор оценил доли хвостов так: примерно 40% тёмно-синих или фиолетовых, 40% желтовато-голубых и 20% желтовато-голубых с крапом. У сыновей сохранился платиновый блеск. Примерно у половины автор отметил увеличенные грудные плавники. Среди хвостов были полумесяцы, мечи и несколько коронохвостов. Точные размеры групп по полу не приведены.",
        "The author estimated three tail groups in daughters: about 40% dark blue or purple, 40% yellowish blue and 20% speckled yellowish blue. Sons retained their platinum sheen. The author saw enlarged pectoral fins in about half of the males. Tails included halfmoons, swords and a few crowntails. Exact counts by sex were unavailable.",
    ));
    ui.horizontal_wrapped(|ui| {
        clip(ui, 218, "Самки F1 · 3:38", "F1 females · 3:38");
        clip(ui, 258, "Окрас и хвосты самцов F1 · 4:18", "F1 male colour and tails · 4:18");
        clip(ui, 310, "План на F2 · 5:10", "Plan for F2 · 5:10");
    });

    ui.label(pick(
        "Следующее поколение. Автор отобрал двух братьев и двух сестёр, похожих на родителей. Результаты F2 в этом выпуске ещё неизвестны. Два рецессивных фактора для грудных плавников — гипотеза автора.",
        "Next generation. The breeder selected two brothers and two sisters that resembled the parents. F2 results were still unknown in this episode. The two recessive factors for pectoral fins were the author’s hypothesis.",
    ));
    ui.weak(pick(
        "В игре самку Asia PF представляет «Мозаика Дамбо», а самца Florida PM — «Платиновая красная мозаика дамбо». Потомство наследует параметры этих игровых линий. Доли из ролика приведены для сравнения. Частота деформаций в этом опыте не моделируется.",
        "In the game, Dumbo Mosaic represents Asia PF and Dumbo Platinum Red Mosaic represents Florida PM. Their offspring inherit traits from these game stocks. The video percentages are reference observations. This experiment does not simulate deformity rates.",
    ));
}

fn clip(ui: &mut Ui, second: u16, russian: &'static str, english: &'static str) {
    crate::media::clip(ui, SOURCE, second, pick(russian, english), "Austin Guppies");
}
