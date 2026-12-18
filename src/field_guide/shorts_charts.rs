mod ariyan;

use super::{take_line, video_reference::{self, Reference}};
use bevy_egui::egui;
use guppy_garden::{lineage::Strain, localization::pick};

struct Entry {
    stock: Strain,
    caption: &'static str,
    ru: &'static str,
    en: &'static str,
}

const fn entry(stock: Strain, caption: &'static str, ru: &'static str, en: &'static str) -> Entry {
    Entry {
        stock,
        caption,
        ru,
        en,
    }
}

use Strain::*;

const MOSAICS: &[Entry] = &[
    entry(
        PurpleMosaic,
        "Purple Mosaic",
        "Сиреневый веер с тёмными мозаичными ячейками.",
        "A lilac delta tail with dark mosaic cells.",
    ),
    entry(
        OrangeMosaic,
        "Orange Mosaic",
        "Оранжево-золотой хвост контрастирует с прохладным сине-серым боком.",
        "An orange-gold tail contrasts with the cool blue-grey flank.",
    ),
    entry(
        AlbinoMosaic,
        "Albino Mosaic",
        "Кремовый корпус, красноватые глаза и тёплый рисунок на бледной перепонке.",
        "A cream body, reddish eyes and warm markings on a pale membrane.",
    ),
    entry(
        WhiteMosaic,
        "White Mosaic",
        "Тёмный рисунок на белой перепонке. Глаз тёмный.",
        "Dark markings on white fin tissue, with a dark eye.",
    ),
    entry(
        JapanBlueMosaic,
        "Japan Blue Mosaic",
        "Металлически-голубой бок и голубой хвост с тёмным рисунком.",
        "A metallic blue flank and a pale blue tail with dark markings.",
    ),
    entry(
        PlatinumMosaic,
        "Platinum Mosaic",
        "Серебристый корпус с перламутровым отблеском и светлый мозаичный хвост.",
        "A pearly silver body and a light mosaic tail.",
    ),
    entry(
        RedMosaic,
        "Red Mosaic",
        "Красный рисунок переходит с корпуса на спинной и хвостовой плавники.",
        "Red colour continues from the body onto the dorsal and caudal fins.",
    ),
    entry(
        DumboMosaic,
        "Dumbo Mosaic",
        "Широкие грудные плавники и светлый хвост с тёмной мозаикой.",
        "Large pectoral fins and a pale tail carrying a dark mosaic.",
    ),
    entry(
        RibbonMosaic,
        "Ribbon Mosaic",
        "Под корпусом тянется длинный узкий плавник. На хвосте и спинном плавнике жёлто-оливковая мозаика.",
        "A long narrow fin trails beneath the body. The tail and dorsal show an olive-yellow mosaic.",
    ),
    entry(
        SwallowMosaic,
        "Swallow Mosaic",
        "Несколько лучей разной длины выступают за край мозаичного хвоста.",
        "Several unequal rays extend beyond the mosaic tail membrane.",
    ),
];

const CHART: &[Entry] = &[
    entry(
        SpanishMosaic,
        "Moscow Guppy",
        "Под общим названием Moscow нарисована рыба с тёмным боком и оранжевой мозаикой. Для сравнения взяты игровые «Испанцы».",
        "The general Moscow label accompanies a dark-sided fish with orange mosaic fins. Spanish Mosaic is the in-game visual match.",
    ),
    entry(
        FullRedAlbino,
        "Albino Full Red",
        "Красно-оранжевые корпус и плавники. Используется линия «Красный альбинос».",
        "Orange-red body and fins. This entry uses the Full Red Albino stock.",
    ),
    entry(
        MoscowBlue,
        "Blue Moscow",
        "Синяя московская. На рисунке виден тёмный узор на хвосте, которого у игровой исходной линии нет.",
        "Blue Moscow. The illustration has dark tail markings absent from the existing stock.",
    ),
    entry(
        HalfBlackWhite,
        "HB White",
        "HB означает получёрный окрас. На рисунке задняя половина выглядит белой. По подписи выбрана получёрная белая «Канада».",
        "HB means half-black. The illustration shows a pale rear body. The caption maps to the existing Half Black White stock.",
    ),
    entry(
        BlueEarDumbo,
        "Dumbo Ear Guppy",
        "Синие грудные плавники особенно заметны на фоне светлого хвоста в тёмных пятнах.",
        "Blue pectoral fins stand out against a pale, dark-spotted tail.",
    ),
    entry(
        KoiMosaic,
        "Koi Guppy",
        "Красная шапочка, светлая середина корпуса, красно-белый хвост с тёмной мозаикой.",
        "A red cap, pale midsection and a warm red tail with contrasting mosaic markings.",
    ),
    entry(
        Black,
        "Tuxedo Guppy",
        "У показанной рыбы светлая передняя часть и почти чёрные хвост и задняя половина корпуса.",
        "The pictured fish has a pale forebody and a nearly black tail and hindbody.",
    ),
    entry(
        GoldenCobra,
        "Snake Skin Guppy",
        "На жёлтом хвосте видна тёмная сетка. Игровой пример этого окраса — золотая кобра.",
        "Dark reticulation covers a yellow tail. Golden Cobra represents this look in the game.",
    ),
    entry(
        MetalBlack,
        "Metal Black Guppy",
        "Чернильный корпус со стальным отливом и тёмный широкий хвост.",
        "An inky body with a steel-blue sheen and a broad dark tail.",
    ),
    entry(
        SnowWhite,
        "Platinum Guppy",
        "Белый корпус, светлые плавники и тёмный глаз. Для селекции используется «Белый снег».",
        "A white body, pale fins and dark eye. Snow White is the breeding stock for this entry.",
    ),
    entry(
        RedLace,
        "Red Lace Guppy",
        "Мелкое красное кружево. Существующая игровая линия более золотиста, чем рисунок.",
        "Fine red lace markings. The existing stock is more golden than this drawing.",
    ),
    entry(
        LimeGrass,
        "Grass Guppy",
        "Жёлто-зелёный веер с тёмной россыпью. По рисунку нельзя установить схему наследования Blue Grass.",
        "A lime-green fan scattered with dark spots. This illustration does not establish the Blue Grass inheritance pattern.",
    ),
    entry(
        JapanBlueMosaic,
        "Japan Blue Guppy",
        "На рисунке у голубого самца узорчатый хвост. Эту рыбу представляет та же линия, что и Japan Blue Mosaic.",
        "The blue male has a patterned tail. This entry shares its stock with Japan Blue Mosaic.",
    ),
    entry(
        PurpleMosaic,
        "Purple Mosaic Guppy",
        "Фиолетовая мозаика представлена в обеих таблицах. Обе карточки ведут к одним производителям.",
        "Purple Mosaic appears on both charts. Either entry opens the same stock.",
    ),
    entry(
        BlackGoldBhb,
        "BHB Guppy",
        "Чёрный, белый и золотистый участки хвоста. BHB сохранено как подпись автора.",
        "Black, white and gold areas on the tail. BHB is the author’s label.",
    ),
    entry(
        Endler,
        "Endler Guppy",
        "Оранжевые и чёрные пятна на компактном корпусе. В игре используется имеющаяся линия Эндлера.",
        "Orange and black patches on a compact body. This entry uses the existing Endler stock.",
    ),
    entry(
        StarGalaxy,
        "Galaxy Guppy",
        "На тёмном корпусе и плавниках рассыпаны светлые точки.",
        "Pale star-like flecks cover a dark body and fins.",
    ),
    entry(
        BlueDragon,
        "Dragon Guppy",
        "Голубой корпус, чёрно-бирюзовый извилистый рисунок на веере.",
        "A blue body and a broad tail with winding dark and turquoise markings.",
    ),
    entry(
        RedRibbon,
        "Ribbon Guppy",
        "На иллюстрации видны удлинённые плавники и оранжевый хвост. Игровая рыба несёт ленточный признак.",
        "The illustration shows elongated fins and an orange tail. The game fish carries the ribbon trait.",
    ),
    entry(
        GoldTopSword,
        "Top Sword Guppy",
        "У рыбы на плакате длинный луч направлен вниз. Игровой экземпляр соответствует подписи Top Sword и имеет верхний меч.",
        "The illustrated ray points down. The game follows the Top Sword caption and extends the upper ray.",
    ),
];

const TOP_FIVE: [(Entry, u16); 5] = [
    (
        entry(
            RedMoscow,
            "Red Moscow",
            "Алый корпус, широкий однотонный веер и красный спинной плавник. Для скрещивания доступна московская алая.",
            "A scarlet body, broad solid-red fan and red dorsal fin. Use the existing Red Moscow stock for breeding.",
        ),
        2,
    ),
    (
        entry(
            BlueGrass,
            "Blue Grass",
            "У самца в ролике насыщенный голубой бок и тёмный крап на плавниках. У линии из опыта Blue Grass в игре более серебристый хвост и бронзовый бок.",
            "The male in the clip has a bright blue flank and dark flecks on the fins. The game's Blue Grass study stock has a more silvery tail and a bronze flank.",
        ),
        4,
    ),
    (
        entry(
            DragonHead,
            "Dragon Head",
            "На тёмном боку выделяются светлые чешуйки. Щека отливает серебром, на оранжевом хвосте видны ряды коротких тёмных штрихов.",
            "Pale scales stand out on a dark flank. The cheek flashes silver and rows of short dark dashes cross the orange tail.",
        ),
        5,
    ),
    (
        entry(
            MoscowBlack,
            "Full Black",
            "Корпус, хвост и спинной плавник почти чёрные. Full Black — подпись в ролике. Близкий по окрасу игровой пример — чёрная московская. Происхождение показанной рыбы автор не указывает.",
            "Body, tail and dorsal fin are almost black. The clip labels this fish Full Black. The existing Black Moscow stock is a visual match. The clip gives no pedigree.",
        ),
        7,
    ),
    (
        entry(
            ViennaEmerald,
            "Vienna Emerald",
            "Серебристо-зелёный бок и бирюзовое основание хвоста. По обе стороны веера лежат оранжевые участки с чёрными штрихами, а кончики лучей остаются светлыми.",
            "A silver-green flank and a turquoise tail base. Orange patches and black dashes mark both sides of the fan, with pale ray tips.",
        ),
        9,
    ),
];

const MOSAIC_URL: &str = "-FPw93qhC5Y";
const CHART_URL: &str = "klP2yg95bkY";
const TOP_FIVE_URL: &str = "fh8WeX0-9Ew";

#[derive(Default)]
pub(super) struct Page {
    chart: usize,
    selected: [usize; 4],
}

pub(super) fn title() -> &'static str {
    pick("Гуппи из Shorts", "Guppies from Shorts")
}

pub(super) fn model_photo(strain: Strain) -> Option<image::RgbImage> {
    let mut page = Page::default();
    for (chart, len) in [(2, TOP_FIVE.len()), (0, MOSAICS.len()), (1, CHART.len()), (3, ariyan::STRAINS.len())] {
        page.chart = chart;
        for i in 0..len {
            page.selected[chart] = i;
            if page.aquarium_stock() == strain {
                return page.editor_photo();
            }
        }
    }
    None
}

impl Page {
    pub(super) fn editor_photo(&self) -> Option<image::RgbImage> {
        let selection = self.selected[self.chart];
        if self.chart == 2 {
            return Reference::shot(TOP_FIVE_URL, TOP_FIVE[selection].1).editor_photo();
        }
        // Pixel bounds measured on the three embedded portrait posters.
        // Their labelled fish are arranged in catalogue order, left to right.
        let (source, x, y, w, h) = match self.chart {
            0 => {
                let edges = [4, 74, 143, 211, 281, 357];
                let col = selection % 5;
                (MOSAIC_URL, edges[col], [187, 347][selection / 5], edges[col + 1] - edges[col], 55)
            }
            1 => (CHART_URL, [7, 95, 183, 271][selection % 4],
                  [167, 240, 311, 381, 452][selection / 4], 85, 52),
            3 => (ariyan::SOURCE, (selection % 4) as u32 * 90,
                  [51, 142, 231, 321, 411, 501][selection / 4], 90, 65),
            _ => return None,
        };
        let image = Reference::chart(source, 0, None).editor_photo()?;
        Some(image::imageops::crop_imm(&image, x, y, w, h).to_image())
    }

    pub(super) fn aquarium_stock(&self) -> Strain {
        if self.chart == 2 {
            TOP_FIVE[self.selected[2]].0.stock
        } else {
            let entries = match self.chart {
                0 => MOSAICS,
                1 => CHART,
                3 => ariyan::STRAINS,
                _ => unreachable!(),
            };
            entries[self.selected[self.chart]].stock
        }
    }

    pub(super) fn show(&mut self, ui: &mut egui::Ui, controls: &mut egui::Ui) -> Option<super::BreederChoice> {
        controls.vertical(|ui| {
            ui.selectable_value(
                &mut self.chart,
                0,
                pick("Мозаики Whimzoo", "Whimzoo mosaics"),
            );
            ui.selectable_value(
                &mut self.chart,
                1,
                pick("Таблица из 20 гуппи", "20-guppy chart"),
            );
            ui.selectable_value(&mut self.chart, 2, pick("Топ-5 гуппи", "Top 5 guppies"));
            ui.selectable_value(&mut self.chart, 3, "Ariyan Aquatic World");
        });
        if self.chart == 2 {
            let selected = &mut self.selected[2];
            super::panels::picker(controls, "top-five", selected, TOP_FIVE.len(), |i| TOP_FIVE[i].0.caption);
            let (e, seconds) = &TOP_FIVE[*selected];
            ui.heading(e.stock.label());
            return super::video_strains::entry(
                ui,
                (e.stock, *seconds, e.ru, e.en),
                TOP_FIVE_URL,
            );
        }
        let (entries, url) = match self.chart {
            0 => (MOSAICS, MOSAIC_URL),
            1 => (CHART, CHART_URL),
            3 => (ariyan::STRAINS, ariyan::SOURCE),
            _ => unreachable!(),
        };
        let selected = &mut self.selected[self.chart];
        super::panels::picker(controls, "shorts-strain", selected, entries.len(), |i| entries[i].caption);
        let e = &entries[*selected];
        ui.heading(e.stock.label());
        ui.label(pick(e.ru, e.en));
        crate::media::clip(ui, url, 0, pick("Посмотреть исходную таблицу", "View the original chart"), e.caption);
        video_reference::pair(ui, Reference::chart(url, 0, None), e.stock);
        if self.chart == 3 {
            ui.weak(pick("Французская подпись взята с плаката. Игровая линия подобрана по внешности самца. Облик самки и наследование признаков смоделированы.", "The French label comes from the chart. The stock is matched to the male’s appearance. Female appearance and inheritance are modelled in the game."));
        } else {
            ui.weak(pick("В ролике показана иллюстрация самца. Самка и наследование признаков смоделированы для селекции в игре.","The chart illustrates the male. Female appearance and inheritance are modelled for breeding in the game."));
        }
        take_line(ui, e.stock)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use guppy_garden::{
        Sex,
        lineage::{Genome, GenotypeSpec},
    };

    #[test]
    fn atlas_editor_crops_the_selected_poster_cell_but_keeps_individual_shots() {
        let mut page = Page { chart: 0, selected: [9, 19, 4, 22] };
        for (index, dims) in [(76, 55), (85, 52), (360, 640), (90, 65)].into_iter().enumerate() {
            page.chart = index;
            assert_eq!(page.editor_photo().unwrap().dimensions(), dims);
        }
    }

    #[test]
    fn chart_captions_resolve_to_registered_editable_stocks_and_share_aliases() {
        assert_eq!((MOSAICS.len(), CHART.len()), (10, 20));
        assert_eq!(ariyan::STRAINS.len(), 23);
        for entry in MOSAICS
            .iter()
            .chain(CHART)
            .chain(ariyan::STRAINS)
            .chain(TOP_FIVE.iter().map(|(e, _)| e))
        {
            assert!(Strain::ALL.contains(&entry.stock), "{}", entry.caption);
            for sex in [Sex::Dam, Sex::Sire] {
                let genome = Genome::founder(entry.stock, sex);
                assert_eq!(
                    GenotypeSpec::from_strain(entry.stock, sex).build().unwrap(),
                    genome
                );
            }
        }
        assert_eq!(MOSAICS[0].stock, CHART[13].stock);
        assert_eq!(MOSAICS[4].stock, CHART[12].stock);
    }
}
