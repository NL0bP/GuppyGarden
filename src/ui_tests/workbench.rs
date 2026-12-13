use super::*;
use crate::experiments::Practice;
use egui::FontId;
use guppy_garden::breeding_room::Birth;
use rand::{SeedableRng, rngs::StdRng};

#[test]
fn beginner_pair_tip_links_to_the_lesson_and_the_same_pairs_table_in_both_languages() {
    use guppy_garden::lineage::{GenotypeSpec, Strain};

    for (lang, toggle, lesson, close, square, chance) in [
        (Language::Russian, "Подсказка · Как получить первый выводок?", "Генетика с нуля", "Закрыть справку",
         "Разобрать blond для этой пары", "шанс получить +/+"),
        (Language::English, "Tip · How do I get my first brood?", "Genetics from scratch", "Close help",
         "Explore blond for this pair", "chance of +/+"),
    ] {
        let ctx = egui::Context::default();
        ctx.style_mut(|style| style.animation_time = 0.);
        let mut game = Nursery::open_in(None);
        game.lines.open_tab(crate::lines_ui::Tab::Tank);
        game.language = lang;
        let book = &mut game.lines.book;
        let mut dam = GenotypeSpec::from_strain(Strain::Wild, Sex::Dam);
        dam.blond = [false, true];
        let dam = book.create_founder("Test dam", dam.build().unwrap()).unwrap();
        book.select(dam).unwrap();
        let saved = serde_json::to_value(&game.lines.book).unwrap();
        let click = |game: &mut Nursery, label| click_with(&ctx, game, label, render_app);
        let visible = |game: &mut Nursery, part: &str| scroll_to_text(&ctx, game, |s| s.contains(part));
        let initial = scroll_to_action(&ctx, &mut game, toggle, 0, render_app);
        assert!(!visible_text(&initial, |s| s.contains(chance)));
        click(&mut game, toggle);
        assert!(visible(&mut game, chance));
        click(&mut game, lesson);
        assert!(visible(&mut game, lesson) && game.help.is_open());
        click(&mut game, close);
        assert!(visible(&mut game, chance));
        click(&mut game, square);
        assert_eq!(game.lines.help_topic(), help::Topic::Mendel);
        assert_eq!(serde_json::to_value(&game.lines.book).unwrap(), saved);
    }
}

#[test]
fn birth_scene_plays_after_cross_and_replays_the_selected_record_without_breeding_again() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let ctx = egui::Context::default();
    let mut game = Nursery::open_in(None);
    game.lines.open_tab(crate::lines_ui::Tab::Tank);
    let click = |game: &mut Nursery, label| click_with(&ctx, game, label, render_app);
    let visible = |game: &mut Nursery, label: &str| {
        app_frame(&ctx, game, Vec::new(), render_app)
            .shapes
            .iter()
            .any(|s| matches!(&s.shape, egui::Shape::Text(t) if t.galley.text() == label))
    };
    click(&mut game, "Скрестить пару");
    let count = game.lines.book.broods[0].count;
    assert!(visible(&mut game, &format!("Родилось 0 из {count}")));
    click(&mut game, "Пропустить показ");
    assert!(!visible(&mut game, "Пропустить показ"));
    click(&mut game, "Скрестить пару");
    click(&mut game, "Журнал");
    open_test_panel(&ctx, &mut game, "ВЫВОДКИ");
    click_pager(&ctx, &mut game, "←");
    let saved = serde_json::to_value(&game.lines.book).unwrap();
    click(&mut game, "Повторить рождение");
    assert!(visible(&mut game, "Рождение мальков · выводок №1"));
    assert!(visible(&mut game, &format!("Родилось 0 из {count}")));
    click(&mut game, "Пропустить показ");
    assert_eq!(saved, serde_json::to_value(&game.lines.book).unwrap());
}

#[test]
fn blond_birth_finishes_in_english_and_can_be_replayed_without_changing_the_brood() {
    let ctx = egui::Context::default();
    let mut game = Nursery::open_in(None);
    game.language = Language::English;
    choose_experiment(&ctx, &mut game, "Blond experiment");
    let click = |game: &mut Nursery, label| click_with(&ctx, game, label, render_app);
    let visible = |out: &FullOutput, label| {
        out.shapes
            .iter()
            .any(|s| matches!(&s.shape, egui::Shape::Text(t) if t.galley.text() == label))
    };
    click(&mut game, "Cross this pair");
    let saved = game.experiments.blond.garden.brood.clone();
    let start = app_frame(&ctx, &mut game, Vec::new(), render_app);
    assert!(visible(&start, "0 of 6 born") && visible(&start, "Skip scene"));
    let finished = app_frame(&ctx, &mut game, Vec::new(), |ui, game, _| {
        render_app(ui, game, 90.)
    });
    assert!(!visible(&finished, "Skip scene"));
    click(&mut game, "Replay birth");
    let replay = app_frame(&ctx, &mut game, Vec::new(), render_app);
    assert!(visible(&replay, "Birth of the fry · brood #1"));
    assert_eq!(game.experiments.blond.garden.brood_count(), 1);
    assert_eq!(game.experiments.blond.garden.brood, saved);
}

#[test]
fn full_screen_keeps_the_journal_brood_and_returns_to_the_same_record() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let dir = tempfile::tempdir().unwrap();
    let ctx = egui::Context::default();
    let mut game = Nursery::open_in(Some(dir.path()));
    let mut rng = StdRng::seed_from_u64(13);
    for count in [120, 6] {
        game.lines.book.cross_with_count(count, &mut rng).unwrap();
    }
    let click = |game: &mut Nursery, label| click_with(&ctx, game, label, render_app);
    click(&mut game, "Журнал");
    open_test_panel(&ctx, &mut game, "ВЫВОДКИ");
    click_pager(&ctx, &mut game, "←");
    click(&mut game, "Аквариум на весь экран");
    let output = app_frame(&ctx, &mut game, Vec::new(), render_app);
    assert!(output.shapes.iter().any(
        |entry| matches!(&entry.shape, egui::Shape::Text(t) if t.galley.text() == "Выводок №1 · 120 рыб")
    ));
    assert!(
        !output.shapes.iter().any(
            |entry| matches!(&entry.shape, egui::Shape::Text(t) if t.galley.text() == "Журнал")
        )
    );
    let (fish, photo) = {
        let textures = ctx.tex_manager();
        let textures = textures.read();
        let mut fish = 0;
        let mut photo = None;
        for entry in &output.shapes {
            let egui::Shape::Mesh(mesh) = &entry.shape else {
                continue;
            };
            match textures.meta(mesh.texture_id).map(|meta| meta.name.as_str()) {
                Some("guppy lineage") => fish += 1,
                Some("planted-aquarium" | "fullscreen aquarium" | "adaptive aquarium") => {
                    photo = Some((mesh, entry.clip_rect));
                }
                _ => {}
            }
        }
        (fish, photo)
    };
    assert_eq!(fish, 120);
    let (photo, clip) = photo.expect("aquarium background");
    let area = photo.calc_bounds().intersect(clip);
    assert!(area.width() > 1050. && area.height() > 730., "{area:?}");
    let mut uv_bounds = egui::Rect::NOTHING;
    for vertex in &photo.vertices {
        uv_bounds.extend_with(vertex.uv);
    }
    // The full aquarium can use a cropped JPEG. Allow its mesh to extend beyond
    // texture space, with the display clip exposing the intended portion.
    assert!(uv_bounds.contains(egui::pos2(0.1, 0.1)), "{uv_bounds:?}");
    assert!(uv_bounds.contains(egui::pos2(0.9, 0.9)), "{uv_bounds:?}");
    app_frame(
        &ctx,
        &mut game,
        vec![Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        }],
        render_app,
    );
    let output = app_frame(&ctx, &mut game, Vec::new(), render_app);
    assert!(output.shapes.iter().any(
        |entry| matches!(&entry.shape, egui::Shape::Text(t) if t.galley.text() == "1 / 2")
    ));
}

#[test]
fn comparing_a_mothers_weeks_opens_her_recorded_brood_without_breeding_again() {
    let ctx = egui::Context::default();
    ctx.style_mut(|style| style.animation_time = 0.);
    let mut game = Nursery::open_in(None);
    game.lines.open_tab(crate::lines_ui::Tab::Tank);
    game.language = Language::English;
    let press = |game: &mut Nursery, label| click_with(&ctx, game, label, render_app);
    let visible = |game: &mut Nursery, label: &str| scroll_to_text(&ctx, game, |s| s == label);
    press(&mut game, "Before birth");
    assert!(visible(&mut game, "This female has no recorded broods yet."));
    press(&mut game, "Before birth");
    press(&mut game, "Cross this pair");
    press(&mut game, "Skip scene");
    let saved = serde_json::to_value(&game.lines.book).unwrap();
    press(&mut game, "Before birth");
    assert!(visible(&mut game, "First observation") && visible(&mut game, "Week 4"));
    press(&mut game, "Open brood #1");
    assert!(visible(&mut game, "Brood #1"));
    assert_eq!(serde_json::to_value(&game.lines.book).unwrap(), saved);
}

#[test]
fn compact_brood_portraits_use_most_of_the_available_card_width() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let dir = tempfile::tempdir().unwrap();
    let ctx = egui::Context::default();
    let mut game = Nursery::open_in(Some(dir.path()));
    game.lines.open_tab(crate::lines_ui::Tab::Tank);
    game.lines
        .book
        .cross_with_count(24, &mut StdRng::seed_from_u64(41))
        .unwrap();
    click_with(&ctx, &mut game, "Весь выводок", render_app);
    let output = app_frame(&ctx, &mut game, Vec::new(), render_app);
    let widest = output
        .shapes
        .iter()
        .filter_map(|entry| match &entry.shape {
            egui::Shape::Mesh(m) if m.vertices.len() > 100 => {
                Some(m.calc_bounds().width() / entry.clip_rect.width())
            }
            _ => None,
        })
        .fold(0., f32::max);
    assert!(
        widest > 0.85,
        "widest preview fills {:.0}% of the card",
        widest * 100.
    );
}

#[test]
fn the_actual_ui_font_contains_the_symbols_in_genetic_formulas_and_family_charts() {
    let ctx = egui::Context::default();
    ctx.set_fonts(game_fonts());
    let _ = ctx.run(RawInput::default(), |ctx| {
        ctx.fonts_mut(|fonts| {
            for c in "Мать ↓ Отец → Var⁺ b/b × − °".chars() {
                assert!(
                    fonts.has_glyph(&FontId::proportional(15.), c),
                    "missing glyph {c:?}"
                );
            }
        });
    });
}

#[test]
fn open_help_from_the_nursery_and_return_with_escape_without_changing_either_family() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let dir = tempfile::tempdir().unwrap();
    let mut game = Nursery::open_in(Some(dir.path()));
    let ctx = egui::Context::default();
    let first = game.lines.book.family().pair;
    click_with(&ctx, &mut game, "Помощь", render_app);
    assert!(game.help.is_open());
    let event = |key| Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Default::default(),
    };
    app_frame(&ctx, &mut game, vec![event(egui::Key::Escape)], render_app);
    assert!(!game.help.is_open());
    assert_eq!(game.lines.book.family().pair, first);
    choose_experiment(&ctx, &mut game, "Опыт blond");
    app_frame(&ctx, &mut game, vec![event(egui::Key::F1)], render_app);
    assert!(game.help.is_open());
    assert!(game.page == Page::Experiments(Some(Practice::Blond)));
}

fn inspect_dam(ctx: &egui::Context, game: &mut Nursery) {
    inspect_parent(ctx, game, Sex::Dam);
}

fn inspect_parent(ctx: &egui::Context, game: &mut Nursery, sex: Sex) {
    let id = game.lines.book.family().pair[sex.slot()];
    let name = game.lines.book.name(id);
    let dam = game.lines.book.family().pair[Sex::Dam.slot()];
    let caption = format!("{} · {}", Sex::Dam.label(), game.lines.book.name(dam));
    let output = scroll_to_action(ctx, game, &caption, 0, render_app);
    let caption_center = output.shapes.iter().find_map(|entry| match &entry.shape {
        egui::Shape::Text(text) if text.galley.text() == caption => {
            let center = text.pos + egui::emath::Rot2::from_angle(text.angle) * (text.galley.size() * 0.5);
            entry.clip_rect.contains(center).then_some(center)
        }
        _ => None,
    }).unwrap_or_else(|| panic!("parent caption is not visible after scrolling: {caption}"));
    let stage = output.shapes.iter().find_map(|entry| match &entry.shape {
        egui::Shape::Rect(rect)
            if rect.fill == egui::Color32::from_black_alpha(103)
                && rect.rect.intersect(entry.clip_rect).contains(caption_center) =>
        {
            Some(rect.rect.intersect(entry.clip_rect))
        }
        _ => None,
    }).unwrap_or_else(|| panic!("no portrait stage contains visible caption {caption:?} at {caption_center:?}"));
    let fraction = if sex == Sex::Dam { 0.25 } else { 0.75 };
    let point = Pos2::new(stage.left() + stage.width() * fraction, stage.center().y);
    frame(ctx, game, vec![Event::PointerMoved(point)]);
    click_at(ctx, game, point, render_app);
    let inspected = frame(ctx, game, Vec::new());
    assert_eq!(
        game.lines.help_topic(), help::Topic::Standards,
        "click at {point:?} did not open the inspector, stage {stage:?}, caption {caption:?}"
    );
    assert!(visible_text(&inspected, |s| s == name), "inspector heading must name {name}");
}

#[test]
fn blender_surface_profiles_switch_without_editing_the_male() {
    let ctx = egui::Context::default();
    let mut game = Nursery::open_in(None);
    game.lines.open_tab(crate::lines_ui::Tab::Tank);
    let id = game.lines.book.family().pair[Sex::Sire.slot()];
    let genome = game.lines.book.fish(id).unwrap().genome.clone();
    inspect_parent(&ctx, &mut game, Sex::Sire);
    for (label, active) in [("Try fan", true), ("Try delta", true), ("Try delta", false)] {
        click_with(&ctx, &mut game, label, render_app);
        let out = app_frame(&ctx, &mut game, Vec::new(), render_app);
        assert_eq!(visible_text(&out, |s| s.contains("Measurements and genetics")), active);
        assert_eq!(game.lines.book.fish(id).unwrap().genome, genome);
    }
}

#[test]
fn inspection_turns_the_same_fish_to_show_both_sides() {
    let ctx = egui::Context::default();
    let mut game = Nursery::open_in(None);
    game.lines.open_tab(crate::lines_ui::Tab::Tank);
    let press = |game: &mut Nursery, label| click_with(&ctx, game, label, render_app);
    let faces_right = |game: &mut Nursery| {
        let output = app_frame(&ctx, game, Vec::new(), render_app);
        let fish = output
            .shapes
            .iter()
            .find_map(|entry| match &entry.shape {
                egui::Shape::Mesh(mesh) if mesh.vertices.len() > 100 => Some(mesh),
                _ => None,
            })
            .expect("inspection fish mesh");
        let by_texture_x =
            |a: &&egui::epaint::Vertex, b: &&egui::epaint::Vertex| a.uv.x.total_cmp(&b.uv.x);
        let head = fish.vertices.iter().max_by(by_texture_x).unwrap().pos.x;
        let tail = fish.vertices.iter().min_by(by_texture_x).unwrap().pos.x;
        head > tail
    };
    inspect_dam(&ctx, &mut game);
    game.language = Language::Russian;
    let initial_direction = faces_right(&mut game);
    press(&mut game, "Развернуть на 180°");
    assert_ne!(faces_right(&mut game), initial_direction);
    press(&mut game, "Развернуть на 180°");
    assert_eq!(faces_right(&mut game), initial_direction);
    press(&mut game, "Спереди");
    press(&mut game, "Сверху");
    press(&mut game, "Снизу");
    press(&mut game, "Вид сбоку");
    game.language = Language::English;
    press(&mut game, "Turn 180°");
    assert_ne!(faces_right(&mut game), initial_direction);
    press(&mut game, "Side view");
    assert_eq!(faces_right(&mut game), initial_direction);
}

#[test]
fn editing_a_parent_creates_a_named_founder_and_its_visible_phenotype_without_mutating_ancestry() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let dir = tempfile::tempdir().unwrap();
    let ctx = egui::Context::default();
    let mut game = Nursery::open_in(Some(dir.path()));
    game.lines.open_tab(crate::lines_ui::Tab::Tank);
    let press = |game: &mut Nursery, label: &str| click_with(&ctx, game, label, render_app);
    let id = game.lines.book.family().pair[0];
    let original = game.lines.book.fish(id).unwrap().genome;
    inspect_dam(&ctx, &mut game);
    press(&mut game, "Взять генотип за основу");
    let blond = original.genotype().blond;
    let current = match blond {
        [false, false] => "+/+",
        [false, true] => "+/b",
        [true, false] => "b/+",
        [true, true] => panic!("expected a non-blond dam"),
    };
    press(&mut game, current);
    frame(&ctx, &mut game, vec![]);
    press(&mut game, "b/b");
    let preview = app_frame(&ctx, &mut game, Vec::new(), render_app);
    assert!(
        preview.shapes.iter().any(
            |s| matches!(&s.shape,egui::Shape::Text(t) if t.galley.text()=="Светлый фон blond")
        )
    );
    press(&mut game, "Создать и поставить в пару");
    let new_id = game.lines.book.family().pair[0];
    let new = game.lines.book.fish(new_id).unwrap();
    assert_ne!(id, new_id);
    assert!(new.look().blond);
    assert_eq!(new.birth, Birth::Designed);
    assert!(game.lines.book.name(new_id).contains("Линия от"));
    assert_eq!(game.lines.book.fish(id).unwrap().genome, original);
    assert!(game.lines.book.valid());
    drop(game);
    let restored = Nursery::open_in(Some(dir.path()));
    assert_eq!(restored.lines.book.family().pair[0], new_id);
    assert_eq!(restored.lines.book.fish(new_id).unwrap().look(), new.look());
}

#[test]
fn brood_overview_reaches_the_last_of_48_fish_and_opens_that_litters_mendel_table() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let dir = tempfile::tempdir().unwrap();
    let mut game = Nursery::open_in(Some(dir.path()));
    game.lines.open_tab(crate::lines_ui::Tab::Tank);
    let ctx = egui::Context::default();
    let i = game
        .lines
        .book
        .cross_with_count(48, &mut StdRng::seed_from_u64(74))
        .unwrap();
    let final_fish = game.lines.book.broods[i].ids().next_back().unwrap();
    let render = |ctx: &egui::Context, game: &mut Nursery, events| {
        if ctx.cumulative_pass_nr() == 0 {
            ctx.set_fonts(game_fonts());
        }
        ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(1600., 1900.))),
                events,
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| render_app(ui, game, 0.));
            },
        )
    };
    let click = |game: &mut Nursery, label: &str| {
        let shapes = render(&ctx, game, Vec::new()).shapes;
        let pos = shapes
            .iter()
            .find_map(|s| match &s.shape {
                egui::Shape::Text(t) if t.galley.text() == label => {
                    Some(t.pos + t.galley.size() * 0.5)
                }
                _ => None,
            })
            .unwrap_or_else(|| panic!("Missing control {label}"));
        for pressed in [true, false] {
            render(
                &ctx,
                game,
                vec![
                    Event::PointerMoved(pos),
                    Event::PointerButton {
                        pos,
                        button: PointerButton::Primary,
                        pressed,
                        modifiers: Default::default(),
                    },
                ],
            );
        }
    };
    click(&mut game, "Весь выводок");
    let output = render(&ctx, &mut game, Vec::new());
    let count = output
        .shapes
        .iter()
        .filter(
            |s| matches!(&s.shape,egui::Shape::Text(t) if t.galley.text().starts_with("Гуппи №")),
        )
        .count();
    assert_eq!(count, 48);
    let name = game.lines.book.name(final_fish);
    click(&mut game, &name);
    click(&mut game, "Оставить в пару");
    assert!(game.lines.book.family().pair.contains(&final_fish));
    click(&mut game, "Закрыть осмотр");
    click(&mut game, "Таблица для выводка");
    let output = render(&ctx, &mut game, Vec::new());
    assert!(output.shapes.iter().any(
        |s| matches!(&s.shape,egui::Shape::Text(t) if t.galley.text().contains("Выводок №1"))
    ));
}
#[test]
fn help_opens_the_presentation_and_can_switch_the_game_to_english() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let ctx = egui::Context::default();
    let mut game = Nursery::open_in(None);
    let original = game.lines.book.family().pair;
    click_with(&ctx, &mut game, "Помощь", render_app);
    let output = app_frame(&ctx, &mut game, Vec::new(), render_app);
    assert!(output.shapes.iter().any(
        |s| matches!(&s.shape,egui::Shape::Text(t) if t.galley.text()=="Открыть презентацию")
    ));
    click_with(&ctx, &mut game, "English", render_app);
    let output = app_frame(&ctx, &mut game, Vec::new(), render_app);
    assert!(
        output.shapes.iter().any(
            |s| matches!(&s.shape,egui::Shape::Text(t) if t.galley.text()=="Open presentation")
        )
    );
    click_with(&ctx, &mut game, "Open presentation", render_app);
    assert!(game.help.requested_presentation);
    click_with(&ctx, &mut game, "Close help", render_app);
    let output = app_frame(&ctx, &mut game, Vec::new(), render_app);
    assert!(
        output
            .shapes
            .iter()
            .any(|s| matches!(&s.shape,egui::Shape::Text(t) if t.galley.text()=="Strain aquarium"))
    );
    assert_eq!(game.lines.book.family().pair, original);
    let output = open_test_toolbar(&ctx, &mut game, render_app);
    let labels = ["RU", "EN", "←", "→"].map(|label| {
        action_point(&output, label, 0).expect("language and history controls on the main screen")
    });
    assert!(labels.windows(2).all(|w| w[0].x < w[1].x && (w[0].y - w[1].y).abs() < 6.));
    let build = option_env!("GUPPY_GARDEN_BUILD")
        .map_or_else(|| format!("Version {}", env!("CARGO_PKG_VERSION")), |n| format!("Build {n}"));
    let build_position = output.shapes.iter().find_map(|item| match &item.shape {
        egui::Shape::Text(text) if text.galley.text() == build => {
            Some(text.pos + text.galley.size() * 0.5)
        }
        _ => None,
    }).expect("build label in the main screen");
    assert!(build_position.y > labels[2].y && build_position.y > labels[3].y);
    assert!((labels[2].x..labels[3].x + 35.).contains(&build_position.x), "{labels:?}, {build_position:?}");
    click_with(&ctx, &mut game, "RU", render_app);
    assert_eq!(game.language, guppy_garden::localization::Language::Russian);
}

#[test]
fn direct_screensaver_start_opens_the_atlas_without_controls_and_escape_returns() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let ctx = egui::Context::default();
    let mut game = Nursery::open_in(None);
    assert!(!game.lines.fullscreen_aquarium_open());

    game.lines.start_atlas_screensaver();
    assert!(game.lines.fullscreen_aquarium_open());
    let first = labels(&ctx, &mut game);
    assert!(!first.iter().any(|label| label == "Во весь экран" || label == "Вернуться в атлас"));

    frame(&ctx, &mut game, vec![Event::Key {
        key: egui::Key::Escape,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }]);
    assert!(!game.lines.fullscreen_aquarium_open());
    assert!(labels(&ctx, &mut game).iter().any(|label| label == "Во весь экран"));
}

#[test]
fn atlas_editor_opens_from_the_main_toolbar_and_protects_the_draft_on_back() {
    let ctx = egui::Context::default();
    crate::appearance::configure(&ctx);
    ctx.style_mut(|style| style.animation_time = 0.);
    let mut game = Nursery::open_in(None);
    game.language = Language::Russian;
    let initial = game.lines.location();
    click_label(&ctx, &mut game, "Редактировать модель");
    let editing = game.lines.location();
    assert!(editing != initial);
    click_label(&ctx, &mut game, "Плавники");
    let controls = frame(&ctx, &mut game, vec![]);
    for label in ["Раскрытие брюшных, %", "Длина спинного, %"] {
        assert!(controls.shapes.iter().any(|entry| {
            matches!(&entry.shape, egui::Shape::Text(t)
                if t.galley.text() == label && entry.clip_rect.contains_rect(
                    egui::Rect::from_min_size(t.pos, t.galley.size())))
        }), "clipped fin control {label}");
    }
    click_label(&ctx, &mut game, "Взять цвета");
    assert!(labels(&ctx, &mut game).iter().any(|label| label == "Есть изменения"));
    click_history_arrow(&ctx, &mut game, "←");
    click_label(&ctx, &mut game, "Остаться");
    assert!(game.lines.location() == editing);
    click_label(&ctx, &mut game, "Сохранить модель");
    click_label(&ctx, &mut game, "К атласу");
    assert!(game.lines.location() == initial);
}

#[test]
fn atlas_fullscreen_returns_to_the_section_it_was_opened_from() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let ctx = egui::Context::default();
    let mut game = Nursery::open_in(None);
    open_test_panel(&ctx, &mut game, "РАЗДЕЛЫ АТЛАСА");
    click_label(&ctx, &mut game, "Популярные гуппи");
    let popular = game.lines.location();

    click_label(&ctx, &mut game, "Во весь экран");
    assert!(game.lines.fullscreen_aquarium_open());
    click_label(&ctx, &mut game, "Вернуться в атлас");
    assert!(!game.lines.fullscreen_aquarium_open());
    assert!(game.lines.location() == popular);

    click_label(&ctx, &mut game, "←");
    assert!(game.lines.fullscreen_aquarium_open());
    frame(&ctx, &mut game, vec![Event::Key {
        key: egui::Key::Escape,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }]);
    assert!(!game.lines.fullscreen_aquarium_open());
    assert!(game.lines.location() == popular);
}

#[test]
fn screen_history_restores_atlas_tabs_and_replaces_the_forward_path_after_a_new_visit() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let ctx = egui::Context::default();
    let mut game = Nursery::open_in(None);
    let press = |game: &mut Nursery, label| click_with(&ctx, game, label, render_app);
    let history = |game: &mut Nursery, label: &str| click_history_arrow(&ctx, game, label);
    press(&mut game, "Атлас");
    let atlas = game.lines.location();
    open_test_panel(&ctx, &mut game, "РАЗДЕЛЫ АТЛАСА");
    press(&mut game, "Популярные гуппи");
    let popular = game.lines.location();
    assert!(popular != atlas);
    assert!(scroll_to_text(&ctx, &mut game, |text| text.contains("Компактный Poecilia wingei")));
    press(&mut game, "Названия пород");
    let names = game.lines.location();
    assert!(names != popular);
    assert!(scroll_to_text(&ctx, &mut game, |text| text.contains("Названия сопоставлены по ролику")));
    history(&mut game, "←");
    assert!(game.lines.location() == popular);
    assert!(scroll_to_text(&ctx, &mut game, |text| text.contains("Компактный Poecilia wingei")));
    history(&mut game, "→");
    assert!(game.lines.location() == names);
    assert!(scroll_to_text(&ctx, &mut game, |text| text.contains("Названия сопоставлены по ролику")));

    history(&mut game, "←");
    assert!(game.lines.location() == popular);
    assert!(scroll_to_text(&ctx, &mut game, |text| text.contains("Компактный Poecilia wingei")));
    press(&mut game, "Журнал");
    assert!(game.lines.tab_selected(crate::lines_ui::Tab::Journal));
    let journal = game.lines.location();
    assert!(scroll_to_text(&ctx, &mut game, |text| text.starts_with("Журнал ·")));
    history(&mut game, "→");
    assert!(game.lines.location() == journal);
    assert!(scroll_to_text(&ctx, &mut game, |text| text.starts_with("Журнал ·")));
}

#[test]
fn blond_is_listed_with_the_other_experiments_and_uses_the_shared_navigation() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let ctx = egui::Context::default();
    let mut game = Nursery::open_in(None);
    let press = |game: &mut Nursery, text| click_with(&ctx, game, text, render_app);
    let shows = |game: &mut Nursery, text: &str| {
        app_frame(&ctx, game, Vec::new(), render_app).shapes.iter().any(
            |s| matches!(&s.shape, egui::Shape::Text(t) if t.galley.text() == text),
        )
    };
    assert!(!shows(&mut game, "Опыт blond"));
    press(&mut game, "Опыты");
    assert!(shows(&mut game, "Опыт blond"));
    assert!(panel_handle(&frame(&ctx, &mut game, Vec::new()), "ОПЫТЫ"));
    open_test_panel(&ctx, &mut game, "ОПЫТЫ");
    assert!(shows(&mut game, "Откуда берётся оранжевый цвет?"));
    assert!(shows(&mut game, "Скрестить пару"));
    assert!(shows(&mut game, "Атлас"));
    let families = game.lines.book.families.len();
    press(&mut game, "Селекция Голубой травы");
    assert!(shows(&mut game, "Исходная пара"));
    assert_eq!(game.lines.book.families.len(), families);
    press(&mut game, "Атлас");
    press(&mut game, "Опыты");
    assert!(shows(&mut game, "Начать опыт"));
    press(&mut game, "Начать опыт");
    assert!(game.page == Page::Lines);
    assert_eq!(game.lines.book.families.len(), families + 1);
}

#[test]
fn desktop_toolbar_starts_open_and_keeps_its_manual_state_during_navigation() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let ctx = egui::Context::default();
    let mut game = Nursery::open_in(None);
    let menu_visible = |output: FullOutput| output.shapes.iter().any(|entry| {
        matches!(&entry.shape, egui::Shape::Text(text)
            if text.galley.text() == "Guppy Garden" && entry.clip_rect.contains(text.pos))
    });

    let move_to = |game: &mut Nursery, point| {
        frame(&ctx, game, vec![Event::PointerMoved(point)]);
        for _ in 0..14 {
            frame(&ctx, game, Vec::new());
        }
        frame(&ctx, game, Vec::new())
    };
    assert!(menu_visible(move_to(&mut game, Pos2::new(540., 400.))));
    click_label(&ctx, &mut game, "^");
    assert!(!menu_visible(move_to(&mut game, Pos2::new(540., 400.))));
    assert!(menu_visible(move_to(&mut game, Pos2::new(540., 2.))));
    assert!(menu_visible(move_to(&mut game, Pos2::new(75., 80.))));
    assert!(!menu_visible(move_to(&mut game, Pos2::new(540., 400.))));

    click_label(&ctx, &mut game, "∨");
    assert!(menu_visible(move_to(&mut game, Pos2::new(540., 400.))));
    click_label(&ctx, &mut game, "Семьи");
    assert!(game.lines.tab_selected(crate::lines_ui::Tab::Families));
    assert!(menu_visible(move_to(&mut game, Pos2::new(540., 400.))));
    click_label(&ctx, &mut game, "^");
    assert!(!menu_visible(move_to(&mut game, Pos2::new(540., 400.))));
}

#[test]
fn compact_toolbar_keeps_its_collapse_button_on_the_brand_row() {
    for width in [390., 1300.] {
        let ctx = egui::Context::default();
        ctx.set_fonts(game_fonts());
        appearance::configure(&ctx);
        let mut game = Nursery::open_in(None);
        let render = || RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(width, 900.))),
            ..Default::default()
        };
        let draw = |ctx: &egui::Context, game: &mut Nursery| {
            egui::CentralPanel::default()
                .frame(egui::Frame::new().inner_margin(18))
                .show(ctx, |ui| render_app(ui, game, 0.));
        };
        let _ = ctx.run(render(), |ctx| draw(ctx, &mut game));
        let output = ctx.run(render(), |ctx| draw(ctx, &mut game));
        let brand = action_point(&output, "Guppy Garden", 0).unwrap();
        let collapse = action_point(&output, "^", 0).unwrap();
        assert!(brand.y < 60., "{width}: header starts too far down at {brand:?}");
        assert!(collapse.x > brand.x && (collapse.y - brand.y).abs() < 16.,
            "{width}: the arrow must be on the brand row, {collapse:?} vs {brand:?}");
    }
}

#[test]
fn main_toolbar_aligns_the_logo_and_tab_buttons() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    for width in [1000., 1500.] {
        let ctx = egui::Context::default();
        ctx.set_fonts(game_fonts());
        appearance::configure(&ctx);
        ctx.set_pixels_per_point(1.25);
        let mut game = Nursery::open_in(None);
        let mut frame = || ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(width, 900.))),
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default().frame(egui::Frame::new().inner_margin(18))
                    .show(ctx, |ui| render_app(ui, &mut game, 0.));
            },
        );
        frame();
        let output = frame();
        let logo = action_point(&output, "G", 0).expect("Guppy Garden logo");
        let brand = action_point(&output, "Guppy Garden", 0).unwrap();
        let subtitle = action_point(&output, "Селекционная студия", 0).unwrap();
        for label in ["Селекция", "Атлас", "Опыты", "Семьи", "Журнал"] {
            let point = action_point(&output, label, 0).unwrap();
            let offset = (point.y - logo.y).abs() * output.pixels_per_point;
            assert!(offset <= 1.01, "{label} at {width}: {offset:.2}px, logo {logo:?}, brand {brand:?}, subtitle {subtitle:?}, tab {point:?}");
        }
    }
}

#[test]
fn wide_toolbar_stays_above_the_atlas_tip_when_pinned_or_hovered() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let ctx = egui::Context::default();
    ctx.set_fonts(game_fonts());
    appearance::configure(&ctx);
    let mut game = Nursery::open_in(None);
    let render = |game: &mut Nursery, events| {
        ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(1500., 900.))),
                events,
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default()
                    .frame(egui::Frame::new().inner_margin(18))
                    .show(ctx, |ui| render_app(ui, game, 0.));
            },
        )
    };
    let build = with_language(game.language, navigation::build_label);
    let assert_header_above_tip = |output: &FullOutput| {
        let close = action_point(output, "^", 0).unwrap();
        let number = action_point(output, &build, 0).unwrap();
        let tip = action_point(output, "Подсказка · Как пользоваться аквариумом линии?", 0).unwrap();
        assert!((close.x - 750.).abs() < 2. && close.y < 55.);
        assert!(tip.y > number.y + 12., "{tip:?}, {number:?}");
        close
    };
    render(&mut game, Vec::new());
    let close = assert_header_above_tip(&render(&mut game, Vec::new()));
    for pressed in [true, false] {
        render(&mut game, vec![Event::PointerMoved(close), Event::PointerButton {
            pos: close,
            button: PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        }]);
    }
    for _ in 0..14 {
        render(&mut game, Vec::new());
    }
    let collapsed = render(&mut game, Vec::new());
    let open = action_point(&collapsed, "∨", 0).unwrap();
    let tip = action_point(&collapsed, "Подсказка · Как пользоваться аквариумом линии?", 0).unwrap();
    assert!((open.x - 750.).abs() < 2. && open.y < tip.y, "{open:?}, {tip:?}");

    render(&mut game, vec![Event::PointerMoved(Pos2::new(750., 2.))]);
    for _ in 0..14 {
        render(&mut game, Vec::new());
    }
    assert_header_above_tip(&render(&mut game, Vec::new()));
}

#[test]
fn each_main_screen_starts_with_named_collapsed_panels() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let ctx = egui::Context::default();
    let mut game = Nursery::open_in(None);
    for (section, left, right) in [
        ("Атлас", "РАЗДЕЛЫ АТЛАСА", "ВАРИАНТЫ"),
        ("Селекция", "НАВИГАЦИЯ", "ПРИЗНАКИ"),
        ("Опыты", "ОПЫТЫ", "МАТЕРИАЛЫ ОПЫТА"),
        ("Семьи", "СЕМЬИ И ВЕТВИ", "ДЕЙСТВИЯ С СЕМЬЁЙ"),
        ("Журнал", "ВЫВОДКИ", "О ВЫВОДКЕ"),
    ] {
        click_label(&ctx, &mut game, section);
        let output = frame(&ctx, &mut game, Vec::new());
        assert!(panel_handle(&output, left), "{section}: {left}");
        assert!(panel_handle(&output, right), "{section}: {right}");
    }
}

#[test]
fn screen_history_returns_to_blond_offspring_without_repeating_the_cross() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let ctx = egui::Context::default();
    let mut game = Nursery::open_in(None);
    let press = |game: &mut Nursery, label| click_with(&ctx, game, label, render_app);
    choose_experiment(&ctx, &mut game, "Опыт blond");
    press(&mut game, "Скрестить пару");
    press(&mut game, "Все потомки");
    assert!(game.experiments.blond.location.all_offspring);
    press(&mut game, "←");
    assert!(!game.experiments.blond.location.all_offspring);
    press(&mut game, "←");
    assert!(game.page == Page::Lines);
    press(&mut game, "→");
    press(&mut game, "→");
    assert!(game.experiments.blond.location.all_offspring);
    assert_eq!(game.experiments.blond.garden.brood_count(), 1);
}

#[test]
fn reset_progress_clears_all_game_saves_only_after_confirmation() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let dir = tempfile::tempdir().unwrap();
    let lines = dir.path().join("lines.json");
    let blond = storage::file_in(dir.path(), ColorModel::Blond);
    let classic = storage::file_in(dir.path(), ColorModel::Classic);
    let other = dir.path().join("notes.txt");
    let mut rng = rand::rng();
    let mut room = guppy_garden::breeding_room::BreedingRoom::default();
    room.branch("Test branch").unwrap();
    room.cross(&mut rng).unwrap();
    let settings = storage::ScreensaverSettings {
        background_seconds: 5,
        brood_seconds: 7,
        compressor_sound: false,
        ..Default::default()
    };
    storage::save_lines(&lines, &room, settings).unwrap();
    let mut experiment = Garden::new();
    experiment.spawn_brood(&mut rng);
    storage::save(&blond, &experiment).unwrap();
    std::fs::write(&classic, storage::LEGACY_SAMPLE).unwrap();
    std::fs::write(&other, b"notes").unwrap();
    let paths = [&lines, &blond, &classic];
    let read_saves = || paths.map(|path| std::fs::read(path).unwrap());
    let original = read_saves();

    let ctx = egui::Context::default();
    let mut game = Nursery::open_in(Some(dir.path()));
    game.language = Language::English;
    click_label(&ctx, &mut game, "Journal");
    click_label(&ctx, &mut game, "Start a new nursery");
    assert_eq!(read_saves(), original);
    click_label(&ctx, &mut game, "Cancel");
    assert_eq!(read_saves(), original);
    assert_eq!(game.lines.book.broods.len(), 1);

    click_label(&ctx, &mut game, "Start a new nursery");
    click_label(&ctx, &mut game, "Clear progress and start over");
    click_label(&ctx, &mut game, "←");
    assert!(game.page == Page::Lines);
    assert_eq!(game.language, Language::English);
    assert_eq!(game.lines.book.families.len(), 1);
    assert!(game.lines.book.broods.is_empty());
    assert_eq!(game.experiments.blond.garden.brood_count(), 0);
    assert!(!game.experiments.has_classic());
    assert!(!lines.exists() && !classic.exists());
    assert_eq!(std::fs::read(&other).unwrap(), b"notes");

    drop(game);
    let mut reopened = Nursery::open_in(Some(dir.path()));
    click_label(&ctx, &mut reopened, "Селекция");
    assert!(reopened.lines.tab_selected(crate::lines_ui::Tab::Tank));
    assert!(reopened.lines.book.broods.is_empty());
    assert_eq!(reopened.experiments.blond.garden.brood_count(), 0);
    click_label(&ctx, &mut reopened, "Скрестить пару");
    let (room, settings) = storage::load_lines(&lines).unwrap();
    assert_eq!(room.broods.len(), 1);
    assert_eq!(settings, storage::ScreensaverSettings::default());
}

#[test]
fn reset_progress_requires_the_write_lock_and_resumes_after_a_storage_error() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let dir = tempfile::tempdir().unwrap();
    let lines = dir.path().join("lines.json");
    let blond = storage::file_in(dir.path(), ColorModel::Blond);
    let mut experiment = Garden::new();
    experiment.spawn_brood(&mut rand::rng());
    storage::save(&blond, &experiment).unwrap();
    std::fs::create_dir(&lines).unwrap();

    let mut game = Nursery::open_in(Some(dir.path()));
    let mut read_only = Nursery::open_in(Some(dir.path()));
    let read_only_ctx = egui::Context::default();
    click_label(&read_only_ctx, &mut read_only, "Начать заново");
    assert!(
        !labels(&read_only_ctx, &mut read_only)
            .iter()
            .any(|text| text == "Очистить и начать заново")
    );
    assert!(!dir.path().join("reset.pending").exists());
    drop(read_only);

    let ctx = egui::Context::default();
    click_label(&ctx, &mut game, "Начать заново");
    click_label(&ctx, &mut game, "Очистить и начать заново");
    assert!(dir.path().join("reset.pending").is_file());
    assert_eq!(
        storage::load(&blond, ColorModel::Blond).unwrap().brood_count(),
        1
    );
    assert_eq!(game.experiments.blond.garden.brood_count(), 0);
    let read_only = Nursery::open_in(Some(dir.path()));
    assert_eq!(read_only.experiments.blond.garden.brood_count(), 0);
    drop(read_only);
    drop(game);

    std::fs::remove_dir(&lines).unwrap();
    let recovered = Nursery::open_in(Some(dir.path()));
    assert!(recovered.page == Page::Lines);
    assert_eq!(recovered.experiments.blond.garden.brood_count(), 0);
    assert_eq!(
        storage::load(&blond, ColorModel::Blond).unwrap().brood_count(),
        0
    );
    assert!(!dir.path().join("reset.pending").exists());
}
