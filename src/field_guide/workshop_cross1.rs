use super::{
    take_line,
    video_reference::{self, Reference},
    video_strains,
};
use crate::egui::Ui;
use guppy_garden::{
    Sex,
    lineage::{Appearance, Genome, HALF_BLACK, Strain},
    localization::pick,
};
use rand::{SeedableRng, rngs::SmallRng};
use std::sync::OnceLock;

const F1_VIDEO: &str = "2uG90RMprcM";
const F2_VIDEO: &str = "W74JWKPhwew";
const FOLLOW_UP: &str = "pn4UIA79d_8";
const RED_ROSE: Strain = Strain::WorkshopHalfBlackRedRose;
const SILVERADO: Strain = Strain::WorkshopSilveradoRed;

pub(super) fn show(ui: &mut Ui) -> Option<super::BreederChoice> {
    cross_notes(ui);
    video_reference::compare(ui, Reference::shot(F2_VIDEO, 185), |ui, height| {
        ui.columns(2, |columns| {
            for (column, (look, label)) in columns.iter_mut().zip(f2_examples().iter().zip([
                pick("С затемнением Hb", "With Hb darkening"),
                pick("Без затемнения Hb", "Without Hb darkening"),
            ])) {
                if let Some(look) = look {
                    column.weak(label);
                    video_strains::portrait(column, Sex::Sire, *look, height);
                }
            }
        });
    });
    ui.separator();
    ui.strong(pick("Исходная пара", "Starting pair"));
    let mut offer = None;
    ui.columns(2, |columns| {
        for (column, (strain, sex)) in columns
            .iter_mut()
            .zip([(RED_ROSE, Sex::Dam), (SILVERADO, Sex::Sire)])
        {
            column.strong(strain.label());
            video_strains::preview_fish(column, strain, sex, 155.);
            offer = take_line(column, strain).or(offer);
        }
    });
    offer
}

pub(super) fn f2_examples() -> &'static [Option<Appearance>; 2] {
    static EXAMPLES: OnceLock<[Option<Appearance>; 2]> = OnceLock::new();
    EXAMPLES.get_or_init(|| {
        let mut rng = SmallRng::seed_from_u64(185);
        let dam = Genome::founder(RED_ROSE, Sex::Dam);
        let sire = Genome::founder(SILVERADO, Sex::Sire);
        let daughter = Genome::offspring(dam, sire, Sex::Dam, &mut rng);
        let son = Genome::offspring(dam, sire, Sex::Sire, &mut rng);
        let mut looks = [None; 2];
        for _ in 0..32 {
            let look = Genome::offspring(daughter, son, Sex::Sire, &mut rng).appearance(Sex::Sire);
            let slot = usize::from(look.ornaments & HALF_BLACK == 0);
            looks[slot].get_or_insert(look);
            if looks.iter().all(Option::is_some) {
                break;
            }
        }
        looks
    })
}

pub(crate) fn cross_notes(ui: &mut Ui) {
    ui.label(pick(
        "Самка получёрной красной розы × самец красного Сильверадо. У показанных самцов F1 видны светлая передняя часть корпуса, тёмная задняя половина и красно-оранжевые плавники.",
        "Half Black Red Rose female × Silverado Red male. The F1 males shown have a pale forebody, a dark rear half and red-orange fins.",
    ));
    ui.horizontal_wrapped(|ui| {
        clip(
            ui,
            F1_VIDEO,
            336,
            "Исходные линии · 5:36",
            "Founder lines · 5:36",
        );
        clip(
            ui,
            F1_VIDEO,
            603,
            "Сравнение F1 · 10:03",
            "F1 comparison · 10:03",
        );
        clip(ui, F1_VIDEO, 645, "Самцы F1 · 10:45", "F1 males · 10:45");
        clip(
            ui,
            F1_VIDEO,
            862,
            "Подбор родителей для F2 · 14:22",
            "Selecting F2 parents · 14:22",
        );
    });
    ui.label(pick(
        "Наблюдение заводчика. На групповом снимке девять самцов F2. Всех девятерых он отнёс к Сильверадо, а у четырёх отметил получёрный рисунок. У двух из этих четырёх затемнение было слабым.",
        "Breeder's observations. The group photo shows nine F2 males. The breeder classified all nine as Silverado and identified half-black markings on four. The darkening was weak in two of those four.",
    ));
    ui.horizontal_wrapped(|ui| {
        clip(
            ui,
            F2_VIDEO,
            57,
            "Происхождение группы F2 · 0:57",
            "Source of the F2 group · 0:57",
        );
        clip(
            ui,
            F2_VIDEO,
            185,
            "Девять самцов F2 · 3:05",
            "Nine F2 males · 3:05",
        );
        clip(
            ui,
            F2_VIDEO,
            238,
            "Выраженность окраса · 3:58",
            "Degree of darkening · 3:58",
        );
    });
    ui.label(pick(
        "Две ветви. Для возврата автор взял самца F2 с наиболее тёмным корпусом и самок красной розы из другой партии того же поставщика. С другим самцом F2 поставил F3. В игре возврат использует самку исходной линии из опыта.",
        "Two branches. For the backcross the breeder used the F2 male with the darkest body and Red Rose females from a new shipment from the same supplier. He set up F3 with a different F2 male. The game uses the original Red Rose stock for its backcross.",
    ));
    ui.horizontal_wrapped(|ui| {
        clip(
            ui,
            F2_VIDEO,
            513,
            "Возврат к красной розе · 8:33",
            "Backcross to Red Rose · 8:33",
        );
        clip(
            ui,
            F2_VIDEO,
            551,
            "Отдельная пара для F3 · 9:11",
            "Separate F3 pairing · 9:11",
        );
        clip(
            ui,
            FOLLOW_UP,
            127,
            "Происхождение самок для возврата · №7, 2:07",
            "Backcross female stock · Update #7, 2:07",
        );
    });
    ui.weak(pick(
        "В таблице Менделя C1 проверяет гипотезу о маркерах Hb на X и Sr на Y. Для стандартной пары F1 модель прогнозирует у сыновей F2 по 50% с Hb и без него. Числа 9 из 9 и 4 из 9 относятся к опубликованной группе.",
        "The C1 Punnett square tests a teaching hypothesis with Hb on X and Sr on Y. For the standard F1 pair it predicts half of F2 sons with Hb and half without it. The counts of 9 of 9 and 4 of 9 belong to the filmed sample.",
    ));
}

fn clip(ui: &mut Ui, source: &str, second: u16, ru: &'static str, en: &'static str) {
    crate::media::clip(ui, source, second, pick(ru, en), "Guppy Workshop");
}
