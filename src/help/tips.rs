use super::{Kind, Location, Topic, chapter_for, content};
use bevy_egui::egui::collapsing_header::{CollapsingState, paint_default_icon};
use bevy_egui::egui::{Button, Id, Label, RichText, Ui};
use guppy_garden::localization::text as tr;

pub(crate) fn blond_inheritance(copies: usize) -> &'static str {
    tr(match copies {
        0 => {
            "+/+ · Обе копии обычные. Каждый малёк получит от этой рыбы +. Вероятность передачи b равна 0%."
        }
        1 => {
            "Одна копия b · По признаку blond рыба выглядит как +/+. Это носитель. Вероятность передать b каждому мальку равна 50%."
        }
        2 => {
            "b/b · У рыбы светлый фон blond. Вероятность передать b равна 100%. Для светлого малька вторая копия b должна прийти от партнёра."
        }
        _ => unreachable!("a diploid locus has two copies"),
    })
}

#[derive(Clone, Copy)]
pub(crate) enum Tip {
    Parents,
    Brood,
    Mating,
    Genotype,
    Selection,
    Mendel,
    Standards,
    Families,
    Journal,
    Trials,
    Photos,
    VideoStrains,
    PopularGuppies,
    StrainNames,
    MoscowCollection,
    AquaParadise,
    ShortsCharts,
    DatGuppy,
    Zeke,
    FishUa,
    FishKeepingTips,
    Workshop,
    ShowLibrary,
    Pedigrees,
    TailForms,
    Archive,
    Blond,
    BlondSelection,
    BlondFixed,
    BlueGrass,
}

impl Tip {
    fn source(self) -> (Topic, &'static str) {
        match self {
            Self::Parents => (Topic::Breeding, "parents"),
            Self::Brood => (Topic::Breeding, "brood"),
            Self::Mating => (Topic::Families, "mating"),
            Self::Genotype => (Topic::Genotype, "genotype"),
            Self::Selection => (Topic::Selection, "selection"),
            Self::Mendel => (Topic::Mendel, "mendel"),
            Self::Standards => (Topic::Standards, "standards"),
            Self::Families => (Topic::Families, "families"),
            Self::Journal => (Topic::Families, "journal"),
            Self::Trials => (Topic::Start, "trials"),
            Self::Photos => (Topic::Atlas, "atlas"),
            Self::VideoStrains => (Topic::Atlas, "video-strains"),
            Self::PopularGuppies => (Topic::Atlas, "popular-guppies"),
            Self::StrainNames => (Topic::Atlas, "strain-names"),
            Self::MoscowCollection => (Topic::Atlas, "moscow-collection"),
            Self::AquaParadise => (Topic::Atlas, "aqua-paradise"),
            Self::ShortsCharts => (Topic::Atlas, "shorts-charts"),
            Self::DatGuppy => (Topic::Atlas, "dat-guppy"),
            Self::Zeke => (Topic::Atlas, "zeke"),
            Self::FishUa => (Topic::Atlas, "fish-ua"),
            Self::FishKeepingTips => (Topic::Atlas, "fish-keeping-tips"),
            Self::Workshop => (Topic::Atlas, "workshop"),
            Self::ShowLibrary => (Topic::Atlas, "show-library"),
            Self::Pedigrees => (Topic::Atlas, "pedigrees"),
            Self::TailForms => (Topic::Atlas, "tail-forms"),
            Self::Archive => (Topic::Atlas, "archive"),
            Self::Blond => (Topic::Blond, "blond"),
            Self::BlondSelection => (Topic::Blond, "blond-selection"),
            Self::BlondFixed => (Topic::Blond, "blond-fixed"),
            Self::BlueGrass => (Topic::BlueGrass, "blue-grass"),
        }
    }

    pub(crate) fn show(self, ui: &mut Ui) {
        self.show_with(ui, |_| {});
    }

    pub(crate) fn show_with(self, ui: &mut Ui, example: impl FnOnce(&mut Ui)) {
        let (topic, key) = self.source();
        let Some((question, answer)) = section(chapter_for(topic), key) else {
            return;
        };
        let title = format!("{} · {question}", tr("Подсказка"));
        let id = ui.make_persistent_id(("breeding-tip", key));
        let mut state = CollapsingState::load_with_default_open(ui.ctx(), id, false);
        let header = ui.horizontal(|ui| {
            state.show_toggle_button(ui, paint_default_icon);
            if ui
                .add(
                    Button::new(RichText::new(title).color(crate::appearance::accent(ui)))
                        .frame(false)
                        .wrap(),
                )
                .clicked()
            {
                state.toggle(ui);
            }
        });
        state.show_body_indented(&header.response, ui, |ui| {
            ui.set_max_width(ui.available_width().min(740.));
            for block in answer {
                let text = match block.kind {
                    Kind::Bullet => format!("•  {}", block.text),
                    _ => block.text.to_owned(),
                };
                ui.add(Label::new(text).wrap());
            }
            example(ui);
            let (destination, label) = match self {
                Self::Parents => (
                    Location { topic: Topic::Basics, section: None },
                    chapter_for(Topic::Basics).title,
                ),
                _ => (
                    Location { topic, section: Some(key) },
                    tr("Подробнее в справке"),
                ),
            };
            if ui.link(label).clicked() {
                ui.data_mut(|data| data.insert_temp(Id::new("help-from-tip"), destination));
                ui.ctx().request_repaint();
            }
        });
    }
}

pub(super) fn requested_location(ui: &Ui) -> Option<Location> {
    ui.data_mut(|data| data.remove_temp(Id::new("help-from-tip")))
}

fn section<'a>(
    chapter: &'a content::Chapter,
    key: &str,
) -> Option<(&'static str, &'a [content::Block])> {
    let index = chapter.blocks.iter().position(|b| b.tip_key == Some(key))?;
    let rest = &chapter.blocks[index + 1..];
    let end = rest
        .iter()
        .position(|b| matches!(b.kind, Kind::Heading))
        .unwrap_or(rest.len());
    Some((chapter.blocks[index].text, &rest[..end]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy_egui::egui::{CentralPanel, Context, Pos2, RawInput, Rect, Shape, vec2};
    use guppy_garden::localization::{Language, with_language};

    const TIPS: [Tip; 29] = [
        Tip::Parents,
        Tip::Brood,
        Tip::Mating,
        Tip::Genotype,
        Tip::Selection,
        Tip::Mendel,
        Tip::Standards,
        Tip::Families,
        Tip::Journal,
        Tip::Trials,
        Tip::Photos,
        Tip::VideoStrains,
        Tip::PopularGuppies,
        Tip::StrainNames,
        Tip::MoscowCollection,
        Tip::AquaParadise,
        Tip::ShortsCharts,
        Tip::DatGuppy,
        Tip::Zeke,
        Tip::FishUa,
        Tip::Workshop,
        Tip::ShowLibrary,
        Tip::Pedigrees,
        Tip::TailForms,
        Tip::Archive,
        Tip::Blond,
        Tip::BlondSelection,
        Tip::BlondFixed,
        Tip::BlueGrass,
    ];

    #[test]
    fn every_question_has_one_answer_in_its_chapter_in_each_language() {
        for lang in [Language::Russian, Language::English] {
            with_language(lang, || {
                for tip in TIPS {
                    let (topic, key) = tip.source();
                    let chapter = chapter_for(topic);
                    assert_eq!(
                        chapter
                            .blocks
                            .iter()
                            .filter(|b| b.tip_key == Some(key))
                            .count(),
                        1,
                        "{key}"
                    );
                    let (question, answer) = section(chapter, key).unwrap();
                    assert!(question.ends_with('?') && !answer.is_empty(), "{key}");
                    assert!(
                        answer
                            .iter()
                            .all(|b| b.tip_key.is_none() && !b.text.is_empty()),
                        "{key}"
                    );
                }
                for (copies, odds) in ["0%", "50%", "100%"].into_iter().enumerate() {
                    let explanation = blond_inheritance(copies);
                    assert!(explanation.contains(odds));
                    assert_eq!(explanation.contains("рыб"), lang == Language::Russian);
                }
            });
        }
    }

    #[test]
    fn all_tip_questions_wrap_within_a_small_phone_in_both_languages() {
        for lang in [Language::Russian, Language::English] {
            with_language(lang, || {
                let ctx = Context::default();
                let out = ctx.run(
                    RawInput {
                        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(320., 1200.))),
                        ..Default::default()
                    },
                    |ctx| {
                        CentralPanel::default().show(ctx, |ui| {
                            for tip in TIPS {
                                tip.show(ui);
                            }
                        });
                    },
                );
                let labels: Vec<_> = out
                    .shapes
                    .iter()
                    .filter_map(|s| match &s.shape {
                        Shape::Text(t) if t.galley.text().starts_with(tr("Подсказка")) => {
                            Some(t)
                        }
                        _ => None,
                    })
                    .collect();
                assert_eq!(labels.len(), TIPS.len());
                for t in labels {
                    assert!(t.pos.x + t.galley.size().x <= 320., "{}", t.galley.text());
                }
            });
        }
    }
}
