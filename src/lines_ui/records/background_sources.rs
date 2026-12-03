use bevy_egui::egui::Ui;
use guppy_garden::{
    Sex,
    breeding_room::{Birth, Origin, Specimen},
    lineage::Strain,
    localization::pick,
};

const KHOO: &str = "https://dl.ndl.go.jp/view/prepareDownload?contentNo=1&itemId=info%3Andljp%2Fpid%2F10862369#page=3";
const STOROZHEV: &str = "visual-review/background-table.png";

pub(in crate::lines_ui) fn show(ui: &mut Ui, fish: Specimen) {
    let Birth::Founder(Origin::Stock(strain)) = fish.birth else {
        return;
    };
    if !fish.genome.has_estimated_background() {
        return;
    }
    let source_shows_female = strain == Strain::Wild && fish.sex == Sex::Dam;
    let (credit, url) = match strain {
        Strain::PearlLemon => (
            pick("Зайцев, фото 22 · OT-175", "Zaytsev, photo 22 · OT-175"),
            "visual-review/atlas-103/profiles/009-sire.webp",
        ),
        Strain::PearlGold => (
            pick("Зайцев, фото 23 · OT-176", "Zaytsev, photo 23 · OT-176"),
            "visual-review/atlas-103/profiles/010-sire.webp",
        ),
        Strain::PearlGrey => (
            pick("Зайцев, фото 24 · OT-177", "Zaytsev, photo 24 · OT-177"),
            "visual-review/atlas-103/profiles/011-sire.webp",
        ),
        Strain::Wild => (
            if source_shows_female {
                pick(
                    "Khoo и соавт., рис. 1D · OT-218",
                    "Khoo et al., fig. 1D · OT-218",
                )
            } else {
                pick(
                    "Khoo и соавт., рис. 1C · OT-218",
                    "Khoo et al., fig. 1C · OT-218",
                )
            },
            KHOO,
        ),
        Strain::WildDoubleSword => (
            pick(
                "Лаборатория ГУППИ, 5:05 · OT-162",
                "Guppy Laboratory, 5:05 · OT-162",
            ),
            "visual-review/atlas-103/sources/056-sire.webp",
        ),
        Strain::WildLowerSword => (
            pick(
                "Лаборатория ГУППИ, 5:13 · OT-163",
                "Guppy Laboratory, 5:13 · OT-163",
            ),
            "visual-review/atlas-103/sources/057-sire.webp",
        ),
        _ => return,
    };
    let view = if source_shows_female {
        pick("самка сбоку", "female, side view")
    } else {
        pick("самец сбоку", "male, side view")
    };
    if fish.sex == Sex::Dam && !source_shows_female {
        ui.weak(pick(
            "Однозначного снимка самки этой линии нет.",
            "No identifiable female photo is available for this line.",
        ));
    }
    crate::media::reference(ui, url, &format!("{credit} · {view}"));
    crate::media::reference(
        ui,
        STOROZHEV,
        pick(
            "Сторожев, итоговая таблица 1 · 16 сочетаний",
            "Storozhev, final table 1 · 16 combinations",
        ),
    );
}
