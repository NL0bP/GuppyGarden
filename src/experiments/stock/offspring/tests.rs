use crate::{Nursery, app::Page, egui, experiments::Practice, render_app};
use egui::{Event, FullOutput, Pos2, RawInput, Rect, vec2};

fn open_blond(path: &std::path::Path) -> Nursery {
    let mut game = Nursery::open_in(Some(path));
    game.page = Page::Experiments(Some(Practice::Blond));
    game
}

fn frame(ctx: &egui::Context, nursery: &mut Nursery, width: f32, events: Vec<Event>) -> FullOutput {
    if ctx.cumulative_pass_nr() == 0 {
        ctx.set_fonts(crate::game_fonts());
    }
    ctx.run(
        RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(width, 1050.))),
            events,
            ..Default::default()
        },
        |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| render_app(ui, nursery, 0.));
        },
    )
}

fn label(frame: &FullOutput, value: &str) -> Option<Pos2> {
    frame.shapes.iter().find_map(|entry| match &entry.shape {
        egui::Shape::Text(t) if t.galley.text() == value => Some(t.pos + t.galley.size() * 0.5),
        _ => None,
    })
}

fn click(ctx: &egui::Context, nursery: &mut Nursery, width: f32, name: &str) {
    let point = label(&frame(ctx, nursery, width, Vec::new()), name)
        .unwrap_or_else(|| panic!("missing action {name}"));
    for pressed in [true, false] {
        frame(
            ctx,
            nursery,
            width,
            vec![
                Event::PointerMoved(point),
                Event::PointerButton {
                    pos: point,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
        );
    }
}

#[test]
fn batch_keeps_four_source_litters_and_all_twenty_four_fry_can_be_selected_across_them() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let dir = tempfile::tempdir().unwrap();
    let ctx = egui::Context::default();
    let mut game = open_blond(dir.path());
    let pair = game.experiments.blond.garden.pair;
    click(&ctx, &mut game, 1080., "Получить 24 малька");
    assert_eq!(game.experiments.blond.garden.brood_count(), 4);
    let overview = frame(&ctx, &mut game, 1080., Vec::new());
    assert!(label(&overview, "Рождение мальков · выводок №1").is_some());
    assert!(label(&overview, "Родилось 0 из 6").is_some());
    for i in 0..4 {
        let brood = game.experiments.blond.garden.brood_at(i).unwrap();
        assert_eq!(brood.len(), 6);
        for fish in brood {
            assert_eq!(fish.parents, Some(pair));
            assert!(label(&overview, &fish.name()).is_some());
            assert!(
                label(
                    &overview,
                    &format!("{} · выводок №{}", fish.sex.label(), i + 1)
                )
                .is_some()
            );
        }
    }
    let earliest = game.experiments.blond.garden.brood_at(0).unwrap()[0];
    let latest = game.experiments.blond.garden.brood_at(3).unwrap()[5];
    click(&ctx, &mut game, 1080., &earliest.name());
    assert_eq!(game.experiments.blond.garden.parent(earliest.sex), earliest);
    assert_eq!(game.experiments.blond.shown_brood, 0);
    assert!(label(&frame(&ctx, &mut game, 1080., Vec::new()), "Скрестить пару").is_some());
    click(&ctx, &mut game, 1080., "Все потомки");
    click(&ctx, &mut game, 1080., &latest.name());
    assert_eq!(game.experiments.blond.garden.parent(latest.sex), latest);
    assert_eq!(game.experiments.blond.shown_brood, 3);
    drop(game);
    let restored = Nursery::open_in(Some(dir.path()));
    assert_eq!(restored.experiments.blond.garden.brood_count(), 4);
    assert!(
        restored.experiments.blond.garden.stock.contains(&earliest)
            && restored.experiments.blond.garden.stock.contains(&latest)
    );
}

#[test]
fn overview_reflows_the_same_population_at_phone_and_desktop_widths() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let dir = tempfile::tempdir().unwrap();
    let ctx = egui::Context::default();
    let mut game = open_blond(dir.path());
    click(&ctx, &mut game, 1080., "Получить 24 малька");
    let first = game.experiments.blond.garden.brood_at(0).unwrap();
    let labels = [first[0].name(), first[2].name(), first[4].name()];
    let wide = frame(&ctx, &mut game, 1080., Vec::new());
    let y = |view: &FullOutput, index: usize| label(view, &labels[index]).unwrap().y;
    assert!((y(&wide, 0) - y(&wide, 2)).abs() < 2.);
    let narrow = frame(&ctx, &mut game, 360., Vec::new());
    assert!(y(&narrow, 1) > y(&narrow, 0) + 30.);
    click(&ctx, &mut game, 360., "Вернуться к паре");
    assert!(label(&frame(&ctx, &mut game, 360., Vec::new()), "Скрестить пару").is_some());
}

#[test]
fn a_long_history_can_start_at_either_end_without_drawing_every_card() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let dir = tempfile::tempdir().unwrap();
    let ctx = egui::Context::default();
    let mut game = open_blond(dir.path());
    for _ in 0..40 {
        game.experiments.blond.breed();
    }
    let first = game.experiments.blond.garden.brood_at(0).unwrap()[0];
    let last = game.experiments.blond.garden.brood_at(39).unwrap()[5];
    click(&ctx, &mut game, 360., "Все потомки");
    let early = frame(&ctx, &mut game, 360., Vec::new());
    assert!(label(&early, &first.name()).is_some());
    assert!(label(&early, &last.name()).is_none());
    click(&ctx, &mut game, 360., "Сначала новые");
    let recent = frame(&ctx, &mut game, 360., Vec::new());
    assert!(label(&recent, &last.name()).is_some());
    assert!(label(&recent, &first.name()).is_none());
    click(&ctx, &mut game, 360., &last.name());
    assert_eq!(game.experiments.blond.shown_brood, 39);
    assert_eq!(game.experiments.blond.garden.parent(last.sex), last);
}
