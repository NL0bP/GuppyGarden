use super::*;
use guppy_garden::localization::{Language, with_language};
use bevy_egui::egui::{
    self, Context, Event, FullOutput, PointerButton, Pos2, RawInput, Rect, pos2, vec2,
};

fn frame(ctx: &Context, manual: &mut Manual, width: f32, events: Vec<Event>) -> FullOutput {
    ctx.style_mut(|s| {
        s.spacing.item_spacing = vec2(10., 7.);
        s.spacing.button_padding = vec2(12., 7.);
    });
    ctx.run(
        RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(width, 740.))),
            events,
            ..Default::default()
        },
        |ctx| {
            egui::CentralPanel::default()
                .frame(egui::Frame::new().inner_margin(18))
                .show(ctx, |ui| manual.show(ui, &mut Default::default()));
        },
    )
}

fn text_positions<'a>(frame: &'a FullOutput, value: &'a str) -> impl Iterator<Item = Pos2> + 'a {
    frame.shapes.iter().filter_map(move |s| match &s.shape {
        egui::Shape::Text(t) if t.galley.text() == value => {
            let center = t.pos + t.galley.size() * 0.5;
            s.clip_rect.contains(center).then_some(center)
        }
        _ => None,
    })
}

fn text_at(frame: &FullOutput, value: &str) -> Option<Pos2> {
    text_positions(frame, value).next()
}

fn click(ctx: &Context, manual: &mut Manual, width: f32, value: &str) {
    let output = frame(ctx, manual, width, Vec::new());
    let at = if matches!(value, "←" | "→") {
        // The chapter pager is below the screen history arrows.
        text_positions(&output, value).max_by(|a, b| a.y.total_cmp(&b.y))
    } else {
        text_at(&output, value)
    }
    .unwrap_or_else(|| panic!("нет кнопки {value}"));
    for pressed in [true, false] {
        frame(
            ctx,
            manual,
            width,
            vec![
                Event::PointerMoved(at),
                Event::PointerButton {
                    pos: at,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
        );
    }
}

#[test]
fn beginners_can_open_the_genetics_lesson_directly_on_a_phone_in_either_language() {
    for (locale, name) in [(Language::Russian, "Генетика с нуля"), (Language::English, "Genetics from scratch")] {
        with_language(locale, || {
            let ctx = Context::default();
            let mut manual = Manual::default();
            manual.open(Topic::Start);
            click(&ctx, &mut manual, 390., name);
            assert_eq!(manual.topic.key(), "basics");
            assert!(!manual.mobile_contents);
        });
    }
}

#[test]
fn every_context_has_one_readable_chapter_in_the_standalone_manual() {
    let chapters = chapters();
    assert_eq!(chapters.len(), Topic::ALL.len());
    for kind in Topic::ALL {
        assert_eq!(
            chapters
                .iter()
                .filter(|c| c.topic == kind && !c.title.is_empty() && !c.blocks.is_empty())
                .count(),
            1
        );
    }
    assert_eq!(chapters.last().unwrap().topic, Topic::Glossary);
}

#[test]
fn searching_chapter_text_matches_russian_variants_and_finds_a_relevant_passage() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let hits = search("НОСИТЕЛЬ");
    assert!(
        hits.iter()
            .any(|h| h.topic == Topic::Blond && h.block.is_some())
    );
    for q in ["решётка", "РЕШЕТКА"] {
        assert!(search(q).iter().any(|h| h.topic == Topic::Mendel));
    }
    assert!(search("F1").iter().any(|h| h.topic == Topic::Start));
    assert!(
        search("носитель самец")
            .iter()
            .any(|h| h.topic == Topic::Blond)
    );
    assert!(search("несуществующаяводоросль").is_empty());
    let hits = search("GUPPY_GARDEN_DATA_DIR");
    let hit = hits.iter().find(|hit| hit.topic == Topic::Saving).unwrap();
    assert!(hit.preview.contains("GUPPY_GARDEN_DATA_DIR"));
    assert!(hit.preview.chars().count() < 120);
}

#[test]
fn narrow_contents_followed_by_next_previous_and_close_work_without_losing_the_page() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let ctx = Context::default();
    let mut manual = Manual::default();
    assert!(!manual.is_open());
    manual.open(Topic::Genotype);
    let initial = frame(&ctx, &mut manual, 390., Vec::new());
    assert!(text_at(&initial, "Оглавление").is_some());
    click(&ctx, &mut manual, 390., "Оглавление");
    let heading = chapters()
        .iter()
        .find(|c| c.topic == Topic::Breeding)
        .unwrap()
        .title;
    click(&ctx, &mut manual, 390., heading);
    assert_eq!(manual.topic, Topic::Breeding);
    click(&ctx, &mut manual, 390., "→");
    assert_eq!(manual.topic, Topic::Genotype);
    click(&ctx, &mut manual, 390., "←");
    assert_eq!(manual.topic, Topic::Breeding);
    click(&ctx, &mut manual, 390., "Закрыть справку");
    assert!(!manual.is_open());
    manual.open(Topic::Saving);
    assert_eq!(manual.topic, Topic::Saving);
    manual.close();
    assert!(!manual.is_open());
}

#[test]
fn long_russian_text_wraps_inside_the_mobile_viewport_and_the_wide_layout_has_contents() {
    let ctx = Context::default();
    let mut manual = Manual::default();
    manual.open(Topic::Mendel);
    let narrow = frame(&ctx, &mut manual, 390., vec![]);
    assert!(
        narrow
            .shapes
            .iter()
            .filter_map(|shape| match &shape.shape {
                egui::Shape::Text(t) if t.pos.y < 730. && t.pos.y > 0. => Some(t),
                _ => None,
            })
            .all(|t| t.pos.x + t.galley.size().x <= 391.)
    );
    let wide = frame(
        &ctx,
        &mut manual,
        1100.,
        vec![Event::PointerMoved(pos2(2., 2.))],
    );
    let first = chapters().first().unwrap().title;
    assert!(
        text_at(&wide, first).is_some(),
        "desktop contents must stay visible beside the active chapter"
    );
}

#[test]
fn typed_search_opens_the_matching_passage_and_clearing_it_restores_all_topics() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let ctx = Context::default();
    ctx.style_mut(|s| s.scroll_animation = egui::style::ScrollAnimation::none());
    let mut manual = Manual::default();
    manual.open(Topic::Start);
    click(&ctx, &mut manual, 390., "Поиск по справке");
    frame(
        &ctx,
        &mut manual,
        390.,
        vec![Event::Text("возвратное".into())],
    );
    let glossary = chapter_for(Topic::Glossary);
    click(&ctx, &mut manual, 390., glossary.title);
    assert_eq!(manual.topic, Topic::Glossary);
    let passage = &glossary.blocks[manual.passage.expect("matched paragraph")];
    assert!(passage.text.contains("возвратное"));
    frame(&ctx, &mut manual, 390., vec![]);
    let displayed = frame(&ctx, &mut manual, 390., vec![]);
    let on_screen = displayed.shapes.iter().any(|s| match &s.shape {
        egui::Shape::Text(t) if t.galley.text().contains("возвратное") => {
            s.clip_rect.contains(t.pos + t.galley.size() * 0.5)
        }
        _ => false,
    });
    assert!(
        on_screen,
        "the matching glossary entry should be in the article viewport"
    );
    click(&ctx, &mut manual, 390., "Очистить");
    assert!(manual.query.is_empty());
    assert_eq!(manual.results.len(), Topic::ALL.len());
    click(&ctx, &mut manual, 390., chapter_for(Topic::Start).title);
    assert_eq!(manual.topic, Topic::Start);
}
