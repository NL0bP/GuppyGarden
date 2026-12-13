use super::{GuidePage, Topic, standard_row, take_line, video_strains::preview_pair};
use bevy_egui::egui;
use guppy_garden::{
    lineage::{Strain, TailForm},
    localization::pick,
};

type Text = [&'static str; 2];
fn read(text: Text) -> &'static str {
    pick(text[0], text[1])
}

struct Reading {
    title: Text,
    detail: Text,
    file: &'static str,
    stock: Option<Strain>,
    form: Option<TailForm>,
}

const BULLETIN: &str = "newsletter-6.html";
const WGCV: &str = "wgcv-2024.html";
const MAGAZINES: &[Reading] = &[
    Reading {
        title: [
            "GCO-GB Newsletter № 1 · 2012",
            "GCO-GB Newsletter No. 1 · 2012",
        ],
        detail: [
            "Как вырастить гуппи до выставочного размера. Клуб предлагает записывать возраст и размеры рыб одной линии по мере роста. На фотографии справа внизу видна форма хвоста у двух красно-оранжевых гуппи.",
            "Raising guppies to show size. The club suggests recording the size of fish from the same strain as they grow. The lower-right photograph shows the tail outlines of two orange-red guppies.",
        ],
        file: "newsletter-1.html",
        stock: None,
        form: Some(TailForm::Fan),
    },
    Reading {
        title: [
            "GCO-GB Newsletter № 6 · 2013",
            "GCO-GB Newsletter No. 6 · 2013",
        ],
        detail: [
            "Фоторепортаж из Кеттеринга и обложка International Guppy Fachjournal 2/2013 с подписью Albino Vollrot. Откройте красного альбиноса в игре и сравните, как окрас корпуса продолжается на хвосте.",
            "The Kettering report includes the cover of International Guppy Fachjournal 2/2013 featuring Albino Vollrot. Open the game’s Full Red Albino and compare how the colour continues onto the tail.",
        ],
        file: BULLETIN,
        stock: Some(Strain::FullRedAlbino),
        form: None,
    },
    Reading {
        title: [
            "Tropical Fish Hobbyist · разведение гуппи",
            "Tropical Fish Hobbyist · breeding guppies",
        ],
        detail: [
            "Статья Back to the Basics: Breeding Guppies сопоставляет диких и селекционных гуппи и описывает лиру, дельту, мечи и круглый хвост. Удобно сравнить силуэт самки и самца дикого типа перед выбором декоративной формы.",
            "Back to the Basics: Breeding Guppies compares wild and fancy guppies and discusses lyre, delta, sword and round tails. Compare the wild female and male before choosing a fancy form.",
        ],
        file: "breeding-guppies.html",
        stock: Some(Strain::Wild),
        form: Some(TailForm::Lyre),
    },
    Reading {
        title: [
            "Akvárium Magazin · чемпионы Европы 2024",
            "Akvárium Magazin · European champions of 2024",
        ],
        detail: [
            "В интервью от 30 июля 2025 года Золтан Дари и Иштван Тома рассказывают о выставочной селекции. В Троо Тома победил с круглохвостыми и триангелями. Его трио триангелей получило Best of Show.",
            "In the 30 July 2025 interview, Zoltán Dari and István Toma discuss their show breeding. In Trôo, Toma won the round-tail and delta classes. His delta trio also took Best of Show.",
        ],
        file: "european-champions.html",
        stock: None,
        form: Some(TailForm::Triangle),
    },
];
const SHOWS: &[Reading] = &[
    Reading {
        title: ["WGCV-2024 · итоги", "WGCV-2024 · results"],
        detail: [
            "Первое место в общем зачёте занял Xiaogui Ping из Малайзии. В карточке есть десятка Best in Show, места по классам и эпизоды с участниками. Открывайте рыбку по имени заводчика и смотрите фрагмент с исходными титрами без интернета.",
            "Xiaogui Ping of Malaysia took first place overall. Explore the Best in Show top ten, class placings and show entries. Select an entry by breeder and watch the clip with its original captions offline.",
        ],
        file: WGCV,
        stock: None,
        form: None,
    },
    Reading {
        title: [
            "Кеттеринг · Великобритания · 2013",
            "Kettering · Great Britain · 2013",
        ],
        detail: [
            "На выставке Fancy Guppies UK и IKGH лучший экземпляр короткохвостой группы итальянца Кристиана Салоньи стал лучшим на всей выставке. Клубный отчёт показывает зал и судейскую команду.",
            "Cristian Salogni of Italy won the short-tail section and Best in Show at the Fancy Guppies UK and IKGH show. The club report includes photographs of the hall and judging team.",
        ],
        file: BULLETIN,
        stock: None,
        form: None,
    },
    Reading {
        title: [
            "Зимний онлайн-чемпионат IKGH · 2024/25",
            "IKGH Online Winter Championship · 2024/25",
        ],
        detail: [
            "В широкохвостой группе Манфред Амманн выиграл среди трио (170,67), Малкольм Кларк — среди пар (374,67). В протоколе отдельные таблицы для форматов и групп хвостов. Сравнивайте результаты внутри одной таблицы.",
            "In broad tails, Manfred Ammann won the trios (170.67) and Malcolm Clarke won the pairs (374.67). The results separate entry format and tail group. Compare scores within the same table.",
        ],
        file: "winter-champions.html",
        stock: None,
        form: Some(TailForm::Fan),
    },
    Reading {
        title: [
            "Чикаго · выставка IFGA · 2025",
            "Chicago · IFGA show · 2025",
        ],
        detail: [
            "Клуб Чикаго объявил 74 конкурсных класса. Судейство прошло 26 апреля по стандартам IFGA. В протоколах ассоциации можно изучить число заявок и места в каждом классе.",
            "The Chicago club announced a 74-class show. Judging took place on 26 April under IFGA standards. The association’s results list the entry counts and placings by class.",
        ],
        file: "chicago-show.html",
        stock: None,
        form: None,
    },
];

pub(super) fn title() -> &'static str {
    pick("Журналы и выставки", "Magazines and shows")
}

fn selected(page: &GuidePage) -> &'static Reading {
    let (list, index) = if page.show_reports {
        (SHOWS, page.readings[1])
    } else {
        (MAGAZINES, page.readings[0])
    };
    &list[index]
}

pub(super) fn editor_stock(page: &GuidePage) -> Option<Strain> {
    selected(page).stock
}

pub(super) fn aquarium_models(page: &GuidePage) -> (String, Option<Strain>, Option<TailForm>) {
    let item = selected(page);
    (read(item.title).to_owned(), item.stock, item.form)
}

pub(super) fn show(ui: &mut egui::Ui, controls: &mut egui::Ui, page: &mut GuidePage) -> Option<super::BreederChoice> {
    controls.vertical(|ui| {
        ui.selectable_value(&mut page.show_reports, false, pick("Журналы", "Magazines"));
        ui.selectable_value(
            &mut page.show_reports,
            true,
            pick("Соревнования", "Competitions"),
        );
    });
    let (list, index) = if page.show_reports {
        (SHOWS, &mut page.readings[1])
    } else {
        (MAGAZINES, &mut page.readings[0])
    };
    super::panels::picker(controls, "publication", index, list.len(), |i| read(list[i].title));
    let item = &list[*index];
    ui.separator();
    ui.label(read(item.detail));
    let (file, action) = if item.file == WGCV {
        (
            pick(WGCV, "wgcv-2024.html?lang=en"),
            pick("Открыть итоги и фрагменты", "Open results and clips"),
        )
    } else {
        (item.file, pick("Открыть публикацию", "Open publication"))
    };
    crate::media::publication(ui, file, action, read(item.title));
    if item.file == "chicago-show.html" {
        crate::media::publication(ui, "ifga-results.html", pick("Протоколы IFGA · сезон 2025", "IFGA results · 2025 season"), "IFGA · 2025");
    }
    if let Some(form) = item.form {
        if ui
            .button(guppy_garden::localized_format!(
                "Сравнить с формой в атласе · {}",
                "Compare with atlas outline · {}",
                form.label()
            ))
            .clicked()
        {
            page.standard = standard_row(form);
            page.topic = Topic::Standards;
        }
    }
    let stock = item.stock?;
    ui.strong(guppy_garden::localized_format!(
        "Игровой пример · {}",
        "In-game example · {}",
        stock.label()
    ));
    preview_pair(ui, stock);
    take_line(ui, stock)
}

impl GuidePage {
    pub(crate) fn show_exhibit_pair(
        &self,
        ui: &mut egui::Ui,
        room: &guppy_garden::breeding_room::BreedingRoom,
    ) {
        if self.topic != Topic::ShowLibrary || !self.show_reports {
            return;
        }
        crate::appearance::collapsing_wrapped(ui, pick("Осмотреть свою пару перед выставкой","Inspect your pair before a show"), |ui| {
            ui.label(pick("Сравните контур хвоста и распределение окраса у производителей текущей семьи. Здесь показаны измерения вашей пары; официальные места приведены в протоколе выставки.","Compare the tail outlines and colour distribution of your current family’s breeders. The figures below describe your pair. Official placings appear in the show results."));
            ui.columns(2, |cols| {
                for (col, id) in cols.iter_mut().zip(room.family().pair) {
                    if let Some(fish) = room.fish(id) {
                        let look = fish.look();
                        col.strong(room.name(id));
                        super::video_strains::portrait(col, fish.sex, look, 175.);
                        col.label(look.tail_form.label());
                        col.label(guppy_garden::localized_format!("Длина хвоста · {}% корпуса. Раскрытие · {}°.","Tail length · {}% of body. Spread · {}°.",look.tail_length,look.tail_angle));
                    }
                }
            });
        });
    }
}
