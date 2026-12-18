use bevy_egui::egui;
use guppy_garden::{
    lineage::Strain,
    localization::{pick, text as tr},
};

const SOURCE: &str = "V_yGPiStv1M";
const MISSING: &str = "—";

struct Example {
    strain: Strain,
    second: u16,
    names: [&'static str; 3],
    detail: [&'static str; 2],
}

const fn example(
    strain: Strain,
    second: u16,
    names: [&'static str; 3],
    ru: &'static str,
    en: &'static str,
) -> Example {
    Example {
        strain,
        second,
        names,
        detail: [ru, en],
    }
}

// Columns are Europe, Russia and Asia. Shared terms are repeated only where
// the presenter describes common use. A dash marks a name absent from the video.
const EXAMPLES: [Example; 16] = {
    use Strain::*;
    [
        example(
            MoscowBlue,
            64,
            [
                "Moscow Blue Green",
                "Московские сине-зелёные",
                "Moscow Blue",
            ],
            "Автор показывает одну рыбу под тремя названиями. В игре это уже имеющаяся Московская синяя.",
            "The presenter shows the same fish under three names. The game uses its existing Moscow Blue.",
        ),
        example(
            FullRedAlbino,
            99,
            ["Full Red Albino", "Красный альбинос", "Full Red Albino"],
            "Оранжево-красные корпус и плавники, светлое брюшко и красные глаза.",
            "An orange-red body and fins, pale belly and red eyes.",
        ),
        example(
            SpanishMosaic,
            113,
            ["HB Red Mosaic", "Испанцы", "HB Old Fashion"],
            "Тёмная задняя половина корпуса и крупные пятна на оранжевом хвосте. HB означает Half Black.",
            "A dark rear body and large spots on the orange tail. HB stands for Half Black.",
        ),
        example(
            HalfBlackWhite,
            137,
            ["Half Black (HB)", "Получёрные", "Half Black (HB)"],
            "HB — название признака. В ролике его поясняют на белохвостой рыбе. В игре её представляет уже имеющаяся Получёрная белая.",
            "HB describes a trait. The video illustrates it with a white-tailed fish, represented by the existing Half Black White.",
        ),
        example(
            DumboRedMosaic,
            148,
            [
                "Dumbo Red Mosaic",
                "Красный дракон, слоновьи уши",
                "Dambo Red Mosaic Dragon",
            ],
            "Крупные тёмные грудные плавники и узорчатый оранжевый хвост. Dambo — написание на азиатской подписи в ролике.",
            "Large dark pectoral fins and a patterned orange tail. Dambo is the spelling in the Asian caption.",
        ),
        example(
            BlueEagle,
            170,
            [MISSING, "Синий орёл", MISSING],
            "В ролике приведено местное русское название. Светло-голубой корпус и тёмные лучи на широком хвосте.",
            "The video gives a local Russian name. This fish has a sky-blue body and dark rays on a broad tail.",
        ),
        example(
            SkyBlueAlbino,
            185,
            ["Sky Blue Albino"; 3],
            "Общее название из ролика. Небесно-голубые плавники, кремовый корпус и красные глаза.",
            "The shared name given in the video. Sky-blue fins, a cream body and red eyes.",
        ),
        example(
            YellowPlatinumAlbino,
            209,
            [MISSING; 3],
            "В ролике упомянуто название Yellow Platinum без привязки к региону. У показанного альбиноса жёлтые плавники.",
            "The video mentions Yellow Platinum without assigning it to a region. The albino shown has yellow fins.",
        ),
        example(
            PinkAlbino,
            219,
            [MISSING, "Розовый альбинос", MISSING],
            "Автор относит этот розоватый вариант с лилово-голубыми плавниками к группе Sky Blue Albino.",
            "The presenter places this pinkish variant with lilac-blue fins in the Sky Blue Albino group.",
        ),
        example(
            YellowCobraAlbino,
            226,
            [
                "Yellow Cobra Albino",
                "Жёлтая кобра альбинос",
                "Yellow Cobra Albino",
            ],
            "Название переводится одинаково. У рыбы красные глаза и мягкий светло-коричневый рисунок на жёлтом хвосте.",
            "The name translates directly. The fish has red eyes and a faint tan pattern on a yellow tail.",
        ),
        example(
            RedLutino,
            233,
            ["Lutino", "Лютино", "Lutino"],
            "В ролике показан красно-оранжевый лютино с винно-красными глазами. В игре это отдельный рецессивный признак l/l.",
            "The video shows a red-orange lutino with wine-red eyes. The game models it as a separate recessive trait, l/l.",
        ),
        example(
            MoscowFiligree,
            250,
            [
                "Red Lace Metal Head",
                "Московская филигрань-черноголовка",
                "Red Lace Metal Head",
            ],
            "Металлический блеск на голове и тонкое тёмное кружево на оранжевом хвосте.",
            "A metallic sheen on the head and fine dark lace on the orange tail.",
        ),
        example(
            GreenCobra,
            262,
            ["Green Cobra", "Зелёная кобра", "Green Cobra"],
            "Автор приводит это название как общее. В игре используется уже имеющаяся Зелёная кобра.",
            "The presenter gives this as a shared name. The game uses its existing Green Cobra.",
        ),
        example(
            GalaxyTigerShow,
            285,
            ["Galaxy Tiger Show"; 3],
            "Название пришло из Азии. Голубоватый корпус и контрастные тёмные полосы на жёлто-оранжевом хвосте.",
            "The name comes from Asia. A blue-toned body and bold dark bands on a yellow-orange tail.",
        ),
        example(
            WildDoubleSword,
            305,
            [
                "Wild Double Sword",
                "Дикий двойной меч",
                "Wild Double Sword",
            ],
            "Wild описывает дикий фенотип. Double Sword уточняет, что вытянуты оба края хвоста.",
            "Wild describes the wild-type look. Double Sword specifies that both edges of the tail are extended.",
        ),
        example(
            WildLowerSword,
            313,
            ["Wild Lower Sword", "Дикий нижний меч", "Wild Lower Sword"],
            "Wild описывает дикий фенотип. Lower Sword уточняет, что нижнее продолжение хвоста длиннее верхнего.",
            "Wild describes the wild-type look. Lower Sword specifies that the lower extension is longer.",
        ),
    ]
};

fn search_text(value: &str) -> String {
    value
        .to_lowercase()
        .replace('ё', "е")
        .replace(['-', '–', '—'], " ")
}

impl Example {
    fn matches(&self, query: &str) -> bool {
        self.names
            .iter()
            .copied()
            .chain([self.strain.label(), self.detail[0], self.detail[1]])
            .any(|name| search_text(name).contains(query))
    }
}

#[derive(Default)]
pub(super) struct Page {
    search: String,
    selected: usize,
}

pub(super) fn model_photo(strain: Strain) -> Option<image::RgbImage> {
    let selected = EXAMPLES.iter().position(|entry| entry.strain == strain)?;
    Page { selected, ..Default::default() }.reference().editor_photo()
}

impl Page {
    pub(super) fn reference(&self) -> super::video_reference::Reference<'static> {
        super::video_reference::Reference::shot(SOURCE, EXAMPLES[self.selected].second)
    }

    pub(super) fn aquarium_stock(&self) -> Strain {
        EXAMPLES[self.selected].strain
    }

    pub(super) fn aquarium_selection_is_visible(&self) -> bool {
        let query = search_text(self.search.trim());
        EXAMPLES[self.selected].matches(&query)
    }

    pub(super) fn show(&mut self, ui: &mut egui::Ui, controls: &mut egui::Ui) -> Option<super::BreederChoice> {
        ui.label(tr("Названия сопоставлены по ролику «Лаборатории ГУППИ». Прочерк означает, что отдельное название для региона в ролике не приведено."));
        controls.add(
            egui::TextEdit::singleline(&mut self.search)
                .hint_text(tr("Поиск породы или названия"))
                .desired_width(controls.available_width()),
        );
        let query = search_text(self.search.trim());
        let visible: Vec<_> = EXAMPLES
            .iter()
            .enumerate()
            .filter(|(_, sample)| query.is_empty() || sample.matches(&query))
            .collect();
        if visible.is_empty() {
            ui.label(tr("Совпадений нет."));
            return None;
        }
        let mut position = visible.iter().position(|(i, _)| *i == self.selected).unwrap_or(0);
        super::panels::picker(controls, "regional-example", &mut position, visible.len(), |i| visible[i].1.strain.label());
        self.selected = visible[position].0;
        if ui.available_width() >= 1060. {
            return ui
                .horizontal_top(|ui| {
                    let table_width = ui.available_width() * 0.62;
                    let column = egui::Layout::top_down(egui::Align::Min);
                    ui.allocate_ui_with_layout(egui::vec2(table_width, 421.), column, |ui| {
                        ui.set_width(table_width);
                        self.table(ui, &visible, 390.);
                    });
                    ui.separator();
                    let width = ui.available_width();
                    ui.allocate_ui_with_layout(egui::vec2(width, 0.), column, |ui| {
                        ui.set_width(width);
                        self.details(ui)
                    })
                    .inner
                })
                .inner;
        }
        if ui.available_width() >= 670. {
            self.table(ui, &visible, 182.);
        } else {
            let sample = &EXAMPLES[self.selected];
            for (region, name) in ["Европа", "Россия", "Азия"].into_iter().zip(sample.names)
            {
                ui.label(format!("{} · {name}", tr(region)));
            }
        }
        ui.separator();
        self.details(ui)
    }

    fn table(&mut self, ui: &mut egui::Ui, visible: &[(usize, &Example)], height: f32) {
        ui.columns(4, |cols| {
            for (ui, heading) in cols
                .iter_mut()
                .zip(["Игровая линия", "Европа", "Россия", "Азия"])
            {
                ui.strong(tr(heading));
            }
        });
        egui::ScrollArea::vertical()
            .id_salt("regional-names")
            .max_height(height)
            .show(ui, |ui| {
                for &(i, sample) in visible {
                    ui.columns(4, |cols| {
                        cols[0].selectable_value(&mut self.selected, i, sample.strain.label());
                        for (ui, name) in cols[1..].iter_mut().zip(sample.names) {
                            ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                                ui.add(egui::Label::new(name).wrap());
                            });
                        }
                    });
                }
            });
    }

    fn details(&self, ui: &mut egui::Ui) -> Option<super::BreederChoice> {
        let sample = &EXAMPLES[self.selected];
        ui.heading(sample.strain.label());
        ui.label(pick(sample.detail[0], sample.detail[1]));
        let seconds = sample.second;
        let timestamp = format!("{:02}:{:02}", seconds / 60, seconds % 60);
        crate::media::clip(ui, SOURCE, seconds, &format!("{} · {timestamp}", tr("Фрагмент ролика")), sample.strain.label());
        let picked = super::take_line(ui, sample.strain);
        super::video_reference::pair(ui, self.reference(), sample.strain);
        picked
    }
}
