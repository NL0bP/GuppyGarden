use super::{BreedingRoom, FishId, Ui, small};
use guppy_garden::{
    breeding_room::{AncestryCertainty, PairAncestry},
    localization::pick,
};

pub(super) fn show(ui: &mut Ui, book: &BreedingRoom, pair: [FishId; 2]) {
    let ancestry = book.pair_ancestry(pair[0], book.planned_father());
    let confirmed = ancestry
        .shared
        .iter()
        .filter(|ancestor| ancestor.certainty == AncestryCertainty::Confirmed)
        .count();
    let possible = ancestry.shared.len().saturating_sub(confirmed);
    let title = if confirmed > 0 || possible > 0 {
        guppy_garden::localized_format!(
            "Родословная пары · подтверждённых {} · возможных {}",
            "Pair pedigree · {} confirmed · {} possible",
            confirmed,
            possible
        )
    } else if ancestry.has_unrecorded_parentage || ancestry.has_possible_fathers {
        pick(
            "Родословная пары · есть неясные записи",
            "Pair pedigree · some parentage is uncertain",
        )
        .into()
    } else {
        pick(
            "Родословная пары · общих предков не найдено",
            "Pair pedigree · no shared ancestors found",
        )
        .into()
    };

    crate::appearance::collapsing_wrapped(ui, title, |ui| show_details(ui, book, &ancestry));
}

fn show_details(ui: &mut Ui, book: &BreedingRoom, ancestry: &PairAncestry) {
    if ancestry.shared.is_empty() {
        ui.label(if ancestry.has_unrecorded_parentage {
            pick(
                "В сохранённой родословной общие предки не найдены, но сведения об исходных предках неполные. Это не доказывает, что линии неродственны.",
                "No shared ancestors were found in the saved pedigree, but records for earlier founders are incomplete. This does not prove that the lines are unrelated.",
            )
        } else if ancestry.has_possible_fathers {
            pick(
                "Общие предки не найдены среди записанных вариантов отцов. Результат зависит от выбранной гипотезы отцовства.",
                "No common ancestor was found among the recorded sire candidates. The result depends on the paternity hypothesis.",
            )
        } else {
            pick(
                "У этих рыб нет общего предка в сохранённой родословной. Это не доказывает, что исходные линии биологически неродственны.",
                "These fish have no common ancestor in the saved pedigree. This does not prove their original stocks are biologically unrelated.",
            )
        });
    }

    for ancestor in ancestry.shared.iter().take(5) {
        let certainty = if ancestor.certainty == AncestryCertainty::Confirmed {
            pick("Общий предок", "Shared ancestor")
        } else {
            pick("Возможный общий предок", "Possible shared ancestor")
        };
        ui.horizontal_wrapped(|ui| {
            ui.colored_label(crate::appearance::accent(ui), certainty);
            small(ui, &book.name(ancestor.fish));
            small(
                ui,
                &guppy_garden::localized_format!(
                    "Самка · {} поколений · самец · {} поколений",
                    "Dam · {} generations · sire · {} generations",
                    ancestor.dam_generations,
                    ancestor.sire_generations
                ),
            );
        });
    }
    if ancestry.shared.len() > 5 {
        small(
            ui,
            &guppy_garden::localized_format!(
                "Ещё общих предков · {}",
                "More shared ancestors · {}",
                ancestry.shared.len() - 5
            ),
        );
    }
    if ancestry.has_possible_fathers {
        small(
            ui,
            pick(
                "Для этого спаривания или в родословной указано несколько возможных отцов; связи через них помечены как возможные.",
                "This mating or its pedigree contains multiple possible fathers; relationships through them are marked as possible.",
            ),
        );
    }
    if ancestry.has_unrecorded_parentage {
        small(
            ui,
            pick(
                "Некоторые родители не записаны, поэтому часть связей может быть скрыта.",
                "Some parents are unrecorded, so additional relationships may be hidden.",
            ),
        );
    }
    ui.weak(pick(
        "Проверка показывает только сохранённые связи родословной. Это не коэффициент инбридинга и не прогноз здоровья потомства.",
        "This check only shows relationships in the saved pedigree. It is not an inbreeding coefficient or a prediction of offspring health.",
    ));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{egui, lines_ui::LineSession};
    use egui::{Context, RawInput, Rect, Shape, pos2, vec2};
    use guppy_garden::localization::{Language, with_language};

    #[test]
    fn pair_pedigree_text_fits_a_narrow_family_panel_in_both_languages() {
        for (language, prefix) in [
            (Language::Russian, "Родословная пары"),
            (Language::English, "Pair pedigree"),
        ] {
            with_language(language, || {
                let ctx = Context::default();
                crate::appearance::configure(&ctx);
                ctx.memory_mut(|memory| memory.set_everything_is_visible(true));
                let session = LineSession::load(None, false);
                let output = ctx.run(
                    RawInput {
                        screen_rect: Some(Rect::from_min_size(pos2(0., 0.), vec2(280., 500.))),
                        ..Default::default()
                    },
                    |ctx| {
                        egui::CentralPanel::default().show(ctx, |ui| {
                            let bounds = Rect::from_min_size(pos2(0., 0.), vec2(210., 500.));
                            let mut panel = ui.new_child(egui::UiBuilder::new().max_rect(bounds));
                            show(&mut panel, &session.book, session.book.family().pair);
                        });
                    },
                );
                let headings: Vec<_> = output
                    .shapes
                    .iter()
                    .filter_map(|shape| match &shape.shape {
                        Shape::Text(text) if text.galley.text().starts_with(prefix) => {
                            Some(text.galley.size().x)
                        }
                        _ => None,
                    })
                    .collect();
                assert!(!headings.is_empty(), "pair-pedigree heading is visible");
                assert!(
                    headings.iter().all(|width| *width <= 210.),
                    "heading expands beyond the panel: {headings:?}"
                );
                for shape in &output.shapes {
                    if let Shape::Text(text) = &shape.shape {
                        assert!(
                            text.galley.size().x <= 210.,
                            "text {:?} expands to {} points",
                            text.galley.text(),
                            text.galley.size().x
                        );
                    }
                }
            });
        }
    }
}
