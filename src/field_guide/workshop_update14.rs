use super::{take_line, video_reference::{self, Reference}, video_strains};
use crate::{egui::Ui, fish_art::BroodAge};
use guppy_garden::{
    Sex,
    breeding_room::Study,
    lineage::{Appearance, Genome, Strain, ZekeLine},
    localization::pick,
};
use rand::{SeedableRng, rngs::SmallRng};

const SOURCE: &str = "sZvZs10aE28";
const C15_ADULT_CLIP: u16 = 1005;
const DRAGON: Strain = Strain::Zeke(ZekeLine::RedDragon);
const VIENNA: Strain = Strain::WorkshopViennaRoundtail;
const TIGER: Strain = Strain::YellowTigerMosaicHalfmoon;
const SADDLEBACK: Strain = Strain::WorkshopYellowSaddleback;
const SILVERADO: Strain = Strain::WorkshopSilveradoBlue;
const EL_TIGRE: Strain = Strain::WorkshopElTigre;

pub(super) fn show(ui: &mut Ui, study: Study) -> Option<super::BreederChoice> {
    cross_notes(ui, study);
    let (second, age, title, founders, second_sire): (_, _, _, &[(Strain, Sex)], _) = match study {
        Study::WorkshopCross11 => (
            409,
            BroodAge::ADULT,
            pick("Игровой потомок BC1", "Game BC1 offspring"),
            &[(DRAGON, Sex::Dam), (VIENNA, Sex::Sire)],
            Some(VIENNA),
        ),
        Study::WorkshopCross16 => (
            906,
            BroodAge::ADULT,
            pick("Игровой самец C16 во взрослом окрасе", "Game C16 male in adult colours"),
            &[(TIGER, Sex::Dam), (SADDLEBACK, Sex::Sire), (VIENNA, Sex::Sire)],
            Some(VIENNA),
        ),
        Study::WorkshopCross15 => (
            C15_ADULT_CLIP,
            BroodAge::at_week(11),
            pick("Игровой самец F1 на 11-й неделе", "Game F1 male at week 11"),
            &[(SILVERADO, Sex::Dam), (EL_TIGRE, Sex::Sire)],
            None,
        ),
        _ => return None,
    };
    let example = if let Some(line) = second_sire {
        let mut rng = SmallRng::seed_from_u64(u64::from(second));
        let dam = Genome::founder(founders[0].0, Sex::Dam);
        let sire = Genome::founder(founders[1].0, Sex::Sire);
        let daughter = Genome::offspring(dam, sire, Sex::Dam, &mut rng);
        Genome::offspring(daughter, Genome::founder(line, Sex::Sire), Sex::Sire, &mut rng)
    } else {
        c15_example()
    };
    video_reference::compare(ui, Reference::shot(SOURCE, second), |ui, height| {
        ui.weak(title);
        video_strains::portrait_at_age(ui, Sex::Sire, example.appearance(Sex::Sire), height, age);
    });
    ui.separator();
    ui.strong(pick("Исходные линии", "Founder stocks"));
    let mut offer = None;
    ui.columns(founders.len(), |columns| {
        for (ui, &(strain, sex)) in columns.iter_mut().zip(founders) {
            ui.strong(strain.label());
            video_strains::preview_fish(ui, strain, sex, 155.);
            offer = take_line(ui, strain).or(offer);
        }
    });
    offer
}

pub(super) fn c15_example() -> Genome {
    let mut rng = SmallRng::seed_from_u64(u64::from(C15_ADULT_CLIP));
    Genome::offspring(
        Genome::founder(SILVERADO, Sex::Dam),
        Genome::founder(EL_TIGRE, Sex::Sire),
        Sex::Sire,
        &mut rng,
    )
}

pub(super) fn aquarium_example(study: Study) -> Option<(Appearance, BroodAge)> {
    let (second, age, founders, second_sire) = match study {
        Study::WorkshopCross11 => (409, BroodAge::ADULT, [DRAGON, VIENNA], Some(VIENNA)),
        Study::WorkshopCross16 => (
            906,
            BroodAge::ADULT,
            [TIGER, SADDLEBACK],
            Some(VIENNA),
        ),
        Study::WorkshopCross15 => {
            return Some((
                c15_example().appearance(Sex::Sire),
                BroodAge::at_week(11),
            ));
        }
        _ => return None,
    };
    let mut rng = SmallRng::seed_from_u64(second);
    let daughter = Genome::offspring(
        Genome::founder(founders[0], Sex::Dam),
        Genome::founder(founders[1], Sex::Sire),
        Sex::Dam,
        &mut rng,
    );
    let offspring = Genome::offspring(
        daughter,
        Genome::founder(second_sire?, Sex::Sire),
        Sex::Sire,
        &mut rng,
    );
    Some((offspring.appearance(Sex::Sire), age))
}

pub(super) fn c15_comparison_clip(ui: &mut Ui) {
    clip(ui, C15_ADULT_CLIP, "Отчёт №14 · 11 недель · 16:45", "Update #14 · 11 weeks · 16:45");
}

pub(crate) fn cross_notes(ui: &mut Ui, study: Study) {
    match study {
        Study::WorkshopCross11 => {
            ui.label(pick(
                "Первое скрещивание — самка красного дракона и самец Vienna. От дочерей F1 заводчик получил возвратное поколение BC1. В первом выводке BC1 было четыре малька. С 6:49 показаны рыбы этой ветви. У самцов различаются форма хвоста и яркость пятен, у самок встречаются прозрачные и красноватые хвосты.",
                "The original cross used a Red Dragon female and a Vienna male. F1 daughters produced the first backcross generation, BC1. Its first brood had four fry. The group appears from 6:49. Males vary in tail shape and markings, and females can have clear or reddish tails.",
            ));
            ui.horizontal_wrapped(|ui| {
                clip(ui, 170, "Исходная Vienna · 2:50", "Original Vienna · 2:50");
                clip(ui, 257, "Самки F1 · 4:17", "F1 females · 4:17");
                clip(ui, 317, "Первая семья BC1 · 5:17", "First BC1 family · 5:17");
                clip(ui, 409, "Группа BC1 · 6:49", "BC1 group · 6:49");
                clip(ui, 455, "Самец со светлым хвостом · 7:35", "Male with a pale tail · 7:35");
                clip(ui, 685, "Отбор в BC1 · 11:25", "Selection within BC1 · 11:25");
                clip(ui, 763, "Второй возврат к Vienna · 12:43", "Second backcross to Vienna · 12:43");
            });
            ui.weak(pick(
                "В игре самца Vienna можно взять для обоих возвратов. Кнопка «Брат × сестра BC1» даёт пару из одной возвратной ветви. Число мальков и сообщённые трудности с размножением игра не воспроизводит.",
                "The game uses a Vienna male for both backcrosses. BC1 brother × sister selects siblings from the same backcross branch. The game does not reproduce the reported brood sizes or breeding difficulties.",
            ));
        }
        Study::WorkshopCross16 => {
            ui.label(pick(
                "C7 — потомство самки жёлтого тигра и самца жёлтого Saddleback. Дочь C7 скрестили с самцом Vienna, получив трёхлинейную ветвь C16. В выпуске показаны первые небольшие выводки. Автор замечает ярко-жёлтые участки у ранней молоди, а форму взрослого хвоста предлагает оценить позже.",
                "C7 came from a Yellow Tiger female and a Yellow Saddleback male. A C7 daughter was crossed to a Vienna male, giving the three-way C16 cross. The episode shows the first small broods. The breeder notices bright yellow in young fish and plans to assess the adult tail shape later.",
            ));
            ui.horizontal_wrapped(|ui| {
                clip(ui, 810, "Родители C16 · 13:30", "C16 parents · 13:30");
                clip(ui, 906, "Жёлтый окрас и плавники · 15:06", "Yellow colour and fins · 15:06");
            });
            ui.weak(pick(
                "В игре мать для C16 выбирается из полученного выводка C7. В её карточке можно проследить оба скрещивания. Игровой взрослый окрас рассчитывается из доступных признаков.",
                "The game selects the C16 mother from the C7 brood you produce. Her card lets you trace both crosses. Adult game colours are calculated from the traits in the model.",
            ));
        }
        Study::WorkshopCross15 => {
            ui.label(pick(
                "Для C15 заводчик взял самку Silverado Blue и самца El Tigre. У самцов F1 в 11 недель заметен зелёный отлив. При повороте видна прозрачная округлая часть хвоста, которая почти сливается с фоном.",
                "For C15 the breeder used a Silverado Blue female and an El Tigre male. At 11 weeks the F1 males show a green sheen. A clear, rounded part of the tail becomes visible as they turn.",
            ));
            ui.horizontal_wrapped(|ui| {
                clip(ui, 976, "Обзор F1 · 16:16", "F1 overview · 16:16");
                clip(ui, C15_ADULT_CLIP, "Зелёный отлив F1 · 16:45", "Green sheen in F1 · 16:45");
                clip(ui, 1208, "Отбор F1 · 20:08", "F1 selection · 20:08");
                clip(ui, 1400, "Возврат к El Tigre · 23:20", "Backcross to El Tigre · 23:20");
                clip(ui, 1515, "Рассказ о первых мальках · 25:15", "First fry reported · 25:15");
            });
            ui.label(pick(
                "К моменту съёмки от дочерей F1 и самцов El Tigre уже были мальки. Возврат сына F1 к самке Silverado Blue и сравнение с F2 оставались в плане. В игре можно попробовать все три пары и сравнить их выводки.",
                "F1 daughters paired with El Tigre males had already produced fry. Backcrossing an F1 son to a Silverado Blue female and comparing the result with F2 were still planned. The game lets you try all three pairs and compare their broods.",
            ));
        }
        _ => return,
    }
    ui.weak(pick(
        "Исходные окрасы и пропорции приближены по кадрам. Наследование использует учебную модель Guppy Garden.",
        "Founder colours and proportions are approximated from footage. Inheritance uses the Guppy Garden teaching model.",
    ));
    if study == Study::WorkshopCross15 {
        super::workshop_update10::related(ui, study);
    }
}

fn clip(ui: &mut Ui, second: u16, ru: &'static str, en: &'static str) {
    crate::media::clip(ui, SOURCE, second, pick(ru, en), "Guppy Workshop");
}
