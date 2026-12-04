use super::{take_line, video_reference::{self, Reference}, video_strains};
use crate::egui::Ui;
use guppy_garden::{
    Sex,
    breeding_room::Study,
    lineage::{Appearance, BLUE_CAP, Genome, MOSAIC, Strain, TIGER_BANDS},
    localization::pick,
};
use rand::{SeedableRng, rngs::SmallRng};
use std::sync::LazyLock;

const SOURCE: &str = "8975MdHATX4";
const TIGER: Strain = Strain::YellowTigerMosaicHalfmoon;
const SADDLEBACK: Strain = Strain::WorkshopYellowSaddleback;
const SILVERADO: Strain = Strain::WorkshopSilveradoBlue;

pub(super) fn show(ui: &mut Ui, study: Study) -> Option<super::BreederChoice> {
    cross_notes(ui, study);
    let founders: &[(Strain, Sex)] = if study == Study::WorkshopCross7 {
        Reference::shot(SOURCE, 307).paint(ui, 232.);
        &[(TIGER, Sex::Dam), (SADDLEBACK, Sex::Sire)]
    } else {
        video_reference::compare(ui, Reference::shot(SOURCE, 1332), |ui, height| {
            let (blue, patterned) = c10_examples();
            for (look, title) in [
                (blue, pick("Самец с синим отливом", "Male with a blue sheen")),
                (patterned, pick("Самец с рисунком", "Patterned male")),
            ] {
                if let Some(look) = look {
                    ui.strong(title);
                    video_strains::portrait(ui, Sex::Sire, look, height * 0.45);
                }
            }
        });
        &[(TIGER, Sex::Dam), (SADDLEBACK, Sex::Sire), (SILVERADO, Sex::Dam)]
    };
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

pub(super) fn c10_examples() -> (Option<Appearance>, Option<Appearance>) {
    static EXAMPLES: LazyLock<(Option<Appearance>, Option<Appearance>)> =
        LazyLock::new(calculate_c10_examples);
    *EXAMPLES
}

fn calculate_c10_examples() -> (Option<Appearance>, Option<Appearance>) {
    let mut rng = SmallRng::seed_from_u64(1332);
    let c7 = Genome::offspring(
        Genome::founder(TIGER, Sex::Dam),
        Genome::founder(SADDLEBACK, Sex::Sire),
        Sex::Sire,
        &mut rng,
    );
    let silverado = Genome::founder(SILVERADO, Sex::Dam);
    let mut blue = None;
    let mut patterned = None;
    for _ in 0..64 {
        let son = Genome::offspring(silverado, c7, Sex::Sire, &mut rng).appearance(Sex::Sire);
        if son.ornaments & BLUE_CAP != 0 {
            blue.get_or_insert(son);
        } else if son.ornaments & (MOSAIC | TIGER_BANDS) != 0 {
            patterned.get_or_insert(son);
        }
        if blue.is_some() && patterned.is_some() {
            break;
        }
    }
    (blue, patterned)
}

pub(crate) fn cross_notes(ui: &mut Ui, study: Study) {
    if study == Study::WorkshopCross7 {
        ui.label(pick(
            "C7 начался с самки Yellow Tiger Half Moon и самца Yellow Saddleback. Для F2 автор сравнил около 15 самцов из ранних выводков. У молодых рыб встречаются округлые и лировидные хвосты. На хвостовом стебле он различает светлую поперечную отметину тигра, пятна и седловидную полосу.",
            "C7 began with a Yellow Tiger Half Moon female and a Yellow Saddleback male. The breeder compared about 15 F2 males from early broods. The juvenile tails include rounded and lyre shapes. He distinguishes the tiger’s pale bar, spots and a saddleback band near the tail base.",
        ));
        ui.horizontal_wrapped(|ui| {
            clip(ui, 9, "Вступление · 0:09", "Introduction · 0:09");
            clip(ui, 82, "Выводки C7 F2 · 1:22", "C7 F2 broods · 1:22");
            clip(ui, 307, "Формы хвоста · 5:07", "Tail shapes · 5:07");
            clip(ui, 373, "Рисунок корпуса · 6:13", "Body pattern · 6:13");
            clip(ui, 593, "Исходный жёлтый тигр · 9:53", "Original Yellow Tiger · 9:53");
            clip(ui, 681, "Самцы C7 F1 · 11:21", "C7 F1 males · 11:21");
            clip(ui, 772, "Возврат к тигру · 12:52", "Backcross to Yellow Tiger · 12:52");
        });
        ui.label(pick(
            "Изначально автор рассматривал F3 от отобранных F2. В конце он предпочёл вернуть сохранившихся самцов F1 к самкам исходной линии жёлтого тигра, чтобы перенести рисунок и сохранить хвост тигра. В игре доступны обе ветви, а размеры реальных выводков приведены для сравнения.",
            "The breeder first considered F3 from selected F2 fish. He ultimately favoured mating the remaining F1 males to Yellow Tiger females to retain the tiger tail while introducing the pattern. Both branches are playable. The reported brood sizes are included for reference.",
        ));
    } else {
        ui.label(pick(
            "C10 — первое поколение от самки Silverado Blue и самца C7 F1. Это три исходные линии в одной родословной. Автор отобрал группу с ярким синим отливом над спиной, тёмной полосой от середины корпуса к хвосту и оранжевым пятном на боку. Вторая группа отличалась рисунком корпуса и жёлтыми пёстрыми хвостами.",
            "C10 is the first generation from a Silverado Blue female and a C7 F1 male. Its pedigree contains three founder lines. The breeder selected a group with a bright blue sheen over the back, a dark band running from midbody into the tail and an orange flank spot. A second group showed distinct body markings and mottled yellow tails.",
        ));
        ui.horizontal_wrapped(|ui| {
            clip(ui, 884, "Молодь C10 · 14:44", "C10 juveniles · 14:44");
            clip(ui, 936, "Родословная C10 · 15:36", "C10 pedigree · 15:36");
            clip(ui, 1104, "Синий отлив · 18:24", "Blue sheen · 18:24");
            clip(ui, 1133, "Полоса на хвосте · 18:53", "Band into the tail · 18:53");
            clip(ui, 1223, "Сравнение двух групп · 20:23", "Comparing two groups · 20:23");
            clip(ui, 1332, "Возможный синий окрас лба · 22:12", "Possible blue forehead · 22:12");
            clip(ui, 1379, "План возврата · 22:59", "Backcross plan · 22:59");
            clip(ui, 1474, "Пары для F2 · 24:34", "Suggested F2 pairs · 24:34");
        });
        ui.label(pick(
            "Blue Caps — возможное направление отбора. Автор заметил слабый синий оттенок на лбу у отдельных рыб и обсуждал вариант с кои. Закрепление окраса и потомство предложенных пар в выпуске ещё не показаны. В игре синий отлив зависит от унаследованных вариантов рисунка и цвета. Пары для F2 становятся доступны, когда в выводке есть соответствующие самец и самка.",
            "Blue Caps are a possible selection direction. The breeder saw a faint blue forehead on some fish and discussed trying a koi cross. The episode gives no results for fixing the colour or for the proposed pairs. In the game the blue sheen depends on inherited coat variants. F2 pair presets become available when the brood contains the relevant male and a female.",
        ));
    }
    ui.weak(pick(
        "Окраска и наследование в игре приближены по кадрам и служат для сравнения ветвей.",
        "Game colours and inheritance approximate the footage and let you compare the branches.",
    ));
    super::workshop_update10::related(ui, study);
}

fn clip(ui: &mut Ui, second: u16, ru: &'static str, en: &'static str) {
    crate::media::clip(ui, SOURCE, second, pick(ru, en), "Guppy Workshop");
}
