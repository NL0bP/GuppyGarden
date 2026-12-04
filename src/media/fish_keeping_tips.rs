use crate::egui;
use guppy_garden::{
    lineage::{Strain, ZekeLine},
    localization::pick,
};

const STRAINS: &str = "RfRtAVxRL4Q";
const GROWTH: &str = "XH0UZIStjOM";

fn chapter(ui: &mut egui::Ui, series: &str, second: u16, title: &str) {
    let label = format!("{title} · {}:{:02}", second / 60, second % 60);
    super::clip(ui, series, second, &label, title);
}

pub(crate) struct AtlasEntry {
    pub(crate) stock: Strain,
    second: u16,
    name: &'static str,
    cue: (&'static str, &'static str),
}

pub(crate) const ATLAS: &[AtlasEntry] = &[
    AtlasEntry {
        stock: Strain::BlueGrass,
        second: 405,
        name: "Blue Grass",
        cue: (
            "Сравните тёплый оттенок корпуса и крап на голубых плавниках.",
            "Compare the warm body tone and the speckling on the blue fins.",
        ),
    },
    AtlasEntry {
        stock: Strain::FullGoldRibbon,
        second: 316,
        name: "916 Full Gold Ribbon",
        cue: (
            "Сравните длину и форму нижних плавников.",
            "Compare the length and shape of the lower fins.",
        ),
    },
    AtlasEntry {
        stock: Strain::Zeke(ZekeLine::SwallowPlatinum),
        second: 59,
        name: "Albino Platinum Snow Tuxedo Swallow",
        cue: (
            "Это сходная форма. Сравните лучи, выступающие за край хвоста.",
            "This is a similar form. Compare the rays that extend beyond the tail edge.",
        ),
    },
    AtlasEntry {
        stock: Strain::RedTailDumbo,
        second: 200,
        name: "Albino Big White Ear Red Tail",
        cue: (
            "У этой похожей формы сравните грудные плавники и красный хвост.",
            "Compare the pectoral fins and red tail on this similar form.",
        ),
    },
];

impl AtlasEntry {
    pub(crate) fn show(&self, ui: &mut egui::Ui) {
        let name = self.name;
        chapter(ui, STRAINS, self.second, &format!("Fish Keeping Tips · {name}"));
        ui.weak(pick(self.cue.0, self.cue.1));
    }
}

pub(crate) fn atlas_reference(ui: &mut egui::Ui, stock: Strain) {
    if let Some(entry) = ATLAS.iter().find(|entry| entry.stock == stock) {
        entry.show(ui);
    }
}

pub(crate) fn growth_reference(ui: &mut egui::Ui) {
    crate::appearance::collapsing_wrapped(ui, growth_title(), growth_chapters);
}

pub(crate) fn growth_title() -> &'static str {
    pick("Как растут гуппи в аквариуме", "How guppies grow in a tank")
}

pub(crate) fn growth_chapters(ui: &mut egui::Ui) {
    ui.label(pick(
        "В ролике Fish Keeping Tips показаны разные группы рыб. Сравните пропорции тела и плавников на разных стадиях. Сроки роста отдельных рыб могут различаться.",
        "Fish Keeping Tips shows different groups of fish. Compare body and fin proportions at each stage. Individual fish may develop at different rates.",
    ));
    ui.horizontal_wrapped(|ui| {
        for (second, label) in [
            (62, pick("Мальки", "Fry")),
            (194, pick("Подросшие мальки", "Growing fry")),
            (266, pick("Молодь", "Young guppies")),
            (326, pick("Взрослые", "Adults")),
        ] {
            chapter(ui, GROWTH, second, label);
        }
    });
}
