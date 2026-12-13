use super::*;
use crate::{app::Page, experiments::stock::features};
use egui::{Event, FullOutput, PointerButton, Pos2, RawInput, Rect};
use guppy_garden::{BodyColor, ColorModel, Garden, Sex, localization::Language};
mod orange_diet;
mod workbench;

#[test]
fn startup_opens_the_moscow_atlas_with_or_without_an_existing_nursery() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let ctx = egui::Context::default();
    let temp = tempfile::tempdir().unwrap();
    let mut nursery = Nursery::open_in(Some(temp.path()));
    assert!(nursery.page == Page::Lines);
    assert!(labels(&ctx, &mut nursery).iter().any(|s| s == "Аквариум линии"));
    nursery.lines.book.cross(&mut rand::rng()).unwrap();
    nursery.lines.store();
    choose_experiment(&ctx, &mut nursery, "Опыт blond");
    click_label(&ctx, &mut nursery, "Скрестить пару");
    let before = nursery.experiments.blond.garden.stock.clone();
    drop(nursery);

    let path = temp.path().join("lines.json");
    let mut old_save: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    old_save["open"] = false.into();
    let saved = serde_json::to_vec(&old_save).unwrap();
    std::fs::write(&path, &saved).unwrap();

    let mut reopened = Nursery::open_in(Some(temp.path()));
    assert!(reopened.page == Page::Lines);
    assert!(labels(&ctx, &mut reopened).iter().any(|s| s == "Аквариум линии"));
    assert_eq!(std::fs::read(&path).unwrap(), saved);
    assert_eq!(reopened.experiments.blond.garden.stock, before);
    assert_eq!(reopened.lines.book.broods.len(), 1);
    click_label(&ctx, &mut reopened, "Селекция");
    assert!(reopened.lines.tab_selected(crate::lines_ui::Tab::Tank));
    assert!(labels(&ctx, &mut reopened).iter().any(|s| s == "Скрестить пару"));
}

#[test]
fn damaged_line_room_and_read_only_tabs_preserve_existing_files() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("lines.json");
    std::fs::write(&path, b"broken").unwrap();
    let mut game = Nursery::open_in(Some(dir.path()));
    game.lines.book.cross(&mut rand::rng()).unwrap();
    game.lines.store();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "broken");
    assert!(game.lines.notice.contains("Ошибка"));
    drop(game);
    let dir = tempfile::tempdir().unwrap();
    let first = Nursery::open_in(Some(dir.path()));
    let mut second = Nursery::open_in(Some(dir.path()));
    second.lines.book.cross(&mut rand::rng()).unwrap();
    second.lines.store();
    drop(first);
    drop(second);
    assert!(
        Nursery::open_in(Some(dir.path()))
            .lines
            .book
            .broods
            .is_empty()
    );
}

#[test]
fn the_blond_experiment_can_move_its_actual_fry_into_the_shared_breeding_room() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let dir = tempfile::tempdir().unwrap();
    let ctx = egui::Context::default();
    let mut nursery = Nursery::open_in(Some(dir.path()));
    choose_experiment(&ctx, &mut nursery, "Опыт blond");
    click_label(&ctx, &mut nursery, "Скрестить пару");
    let original = nursery.experiments.blond.garden.brood.clone();
    click_label(&ctx, &mut nursery, "Перенести семью в селекцию линий");
    assert!(nursery.page == Page::Lines);
    let room = &nursery.lines.book;
    assert_eq!(room.family().display_name(), "Семья из опыта blond");
    let imported = &room.broods[0];
    assert_eq!(imported.count as usize, original.len());
    for (id, old) in imported.ids().zip(original) {
        let retained = room.fish(id).unwrap();
        assert_eq!(retained.sex, old.sex);
        assert_eq!(retained.genome.blond_locus(), old.genes.color);
    }
    assert!(room.valid());
    drop(nursery);
    let restored = Nursery::open_in(Some(dir.path()));
    assert!(restored.page == Page::Lines && restored.lines.book.valid());
    assert_eq!(restored.experiments.blond.garden.brood_count(), 1);
}

#[test]
fn photo_can_supply_either_parent_and_delta_branches_keep_the_same_chosen_son() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    use guppy_garden::{
        breeding_room::{Origin, Study},
        lineage::Strain,
    };
    use rand::{SeedableRng, rngs::StdRng};
    let dir = tempfile::tempdir().unwrap();
    let ctx = egui::Context::default();
    let mut nursery = Nursery::open_in(Some(dir.path()));
    let action = |nursery: &mut Nursery, label: &str| click_with(&ctx, nursery, label, render_app);
    action(&mut nursery, "Атлас");
    open_test_panel(&ctx, &mut nursery, "РАЗДЕЛЫ АТЛАСА");
    action(&mut nursery, "Фотоатлас");
    open_test_panel(&ctx, &mut nursery, "ВАРИАНТЫ");
    click_pager(&ctx, &mut nursery, "→");
    let family_before = nursery.lines.book.active;
    let sire_before = nursery.lines.book.family().pair[1];
    action(&mut nursery, "Взять самку");
    let room = &nursery.lines.book;
    assert_eq!(room.active, family_before);
    assert_eq!(room.family().pair[1], sire_before);
    assert!(nursery.lines.tab_selected(crate::lines_ui::Tab::Tank));
    assert_eq!(
        Some(room.family().pair[0]),
        room.founders(Origin::Stock(Strain::YellowPearl), Sex::Dam)
    );
    action(&mut nursery, "Опыты");
    open_test_panel(&ctx, &mut nursery, "ОПЫТЫ");
    action(&mut nursery, "Найти опыт");
    frame(&ctx, &mut nursery, vec![Event::Text("синие".into())]);
    action(&mut nursery, "Две синие ветви");
    action(&mut nursery, "Начать опыт");
    let original = nursery.lines.book.active;
    assert_eq!(nursery.lines.book.family().study, Study::SplitDelta);
    let mut rng = StdRng::seed_from_u64(3232);
    let first = nursery.lines.book.cross(&mut rng).unwrap();
    let son = nursery.lines.book.broods[first]
        .ids()
        .find(|&id| nursery.lines.book.fish(id).unwrap().sex == Sex::Sire)
        .unwrap();
    nursery.lines.book.select(son).unwrap();
    action(&mut nursery, "Ветвь с Зелёной Дельтой");
    let green = nursery.lines.book.active;
    let first_dam = nursery.lines.book.family().pair[0];
    action(&mut nursery, "Скрестить пару");
    action(&mut nursery, "Пропустить показ");
    action(&mut nursery, "Ветвь с Синей Платиной");
    let blue = nursery.lines.book.active;
    assert_ne!(blue, green);
    assert_ne!(nursery.lines.book.family().pair[0], first_dam);
    assert_eq!(nursery.lines.book.family().pair[1], son);
    assert_eq!(nursery.lines.book.family().branch_of, Some(original));
    action(&mut nursery, "Ветвь с Зелёной Дельтой");
    assert_eq!(nursery.lines.book.active, green);
    assert_eq!(nursery.lines.book.family().pair, [first_dam, son]);
    assert!(nursery.lines.book.valid());
}

#[test]
fn arowana_photo_album_compares_the_selected_sire_and_supplies_either_breeder() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    use guppy_garden::{breeding_room::Origin, lineage::Strain};
    use Strain::{AmberDorsalZebra, CobaltSail, ScarletFan, ShortfinTangerine, SpottedTurquoise};

    for (language, atlas, sections, photos, variants, current, album, credit, male, action, sex) in [
        (Language::Russian, "Атлас", "РАЗДЕЛЫ АТЛАСА", "Фотоатлас", "ВАРИАНТЫ", "Гольфстрим",
         "Плавники гуппи · Arowanafishfarm", "Кадр Arowanafishfarm", "Игровой самец", "Взять самца", Sex::Sire),
        (Language::English, "Atlas", "ATLAS SECTIONS", "Photo atlas", "VARIANTS", "Gulf Stream",
         "Guppy fins · Arowanafishfarm", "Still by Arowanafishfarm", "In-game male", "Use female", Sex::Dam),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let ctx = egui::Context::default();
        let mut game = Nursery::open_in(Some(dir.path()));
        if language == Language::English {
            click_label(&ctx, &mut game, "EN");
        }
        click_label(&ctx, &mut game, atlas);
        open_test_panel(&ctx, &mut game, sections);
        click_label(&ctx, &mut game, photos);
        open_test_panel(&ctx, &mut game, variants);
        click_label(&ctx, &mut game, current);
        click_label(&ctx, &mut game, album);
        let first = scroll_to_action(&ctx, &mut game, credit, 0, render_app);
        let photo_heading = action_point(&first, credit, 0).unwrap();
        let model_heading = action_point(&first, male, 0).unwrap();
        assert!(photo_heading.x < model_heading.x && (photo_heading.y - model_heading.y).abs() < 4.);
        let first_strain = with_language(language, || ScarletFan.label());
        assert!(action_point(&scroll_to_action(&ctx, &mut game, first_strain, 0, render_app), first_strain, 0).is_some());
        let stock = if sex == Sex::Dam {
            for strain in [CobaltSail, SpottedTurquoise, AmberDorsalZebra, ShortfinTangerine] {
                click_pager(&ctx, &mut game, "→");
                let expected = with_language(language, || strain.label());
                assert!(action_point(&scroll_to_action(&ctx, &mut game, expected, 0, render_app), expected, 0).is_some());
            }
            let caption = "does not identify its sex";
            let caption_visible = |output: &FullOutput| {
                output.shapes.iter().any(|entry| {
                    matches!(&entry.shape, egui::Shape::Text(text)
                        if text.galley.text().contains(caption)
                            && visible_text_point(text, entry.clip_rect).is_some())
                })
            };
            let output = scroll_content_until(&ctx, &mut game, render_app, caption_visible);
            assert!(caption_visible(&output));
            ShortfinTangerine
        } else {
            ScarletFan
        };
        let family = game.lines.book.active;
        let original_pair = game.lines.book.family().pair;
        click_label(&ctx, &mut game, action);
        let room = &game.lines.book;
        assert!(game.lines.tab_selected(crate::lines_ui::Tab::Tank));
        assert_eq!(room.active, family);
        assert_eq!(Some(room.family().pair[sex.slot()]), room.founders(Origin::Stock(stock), sex));
        assert_eq!(room.family().pair[1 - sex.slot()], original_pair[1 - sex.slot()]);
    }
}

#[test]
fn line_room_controls_breed_two_generations_and_reopen_the_original_daughter_from_the_register() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let dir = tempfile::tempdir().unwrap();
    let mut nursery = Nursery::open_in(Some(dir.path()));
    nursery.lines.open_tab(crate::lines_ui::Tab::Tank);
    let ctx = egui::Context::default();
    let action = |nursery: &mut Nursery, label: &str| click_with(&ctx, nursery, label, render_app);
    let initial = nursery.lines.book.family().pair;
    for _ in 0..12 {
        action(&mut nursery, "Скрестить пару");
        if nursery
            .lines
            .book
            .broods
            .last()
            .unwrap()
            .ids()
            .any(|id| nursery.lines.book.fish(id).unwrap().sex == Sex::Dam)
        {
            break;
        }
    }
    action(&mut nursery, "Дочь F1 × Мальборо");
    let daughter = nursery.lines.book.family().pair[0];
    let dad = nursery.lines.book.family().pair[1];
    assert_ne!(initial[0], daughter);
    assert_eq!(
        nursery.lines.book.birth(daughter).unwrap().father,
        guppy_garden::breeding_room::Parentage::Known(initial[1])
    );
    action(&mut nursery, "Скрестить пару");
    let litter = nursery.lines.book.broods.last().unwrap();
    assert_eq!(litter.dam, daughter);
    assert_eq!(
        litter.father,
        guppy_garden::breeding_room::Parentage::Known(dad)
    );
    let fry = nursery.lines.book.name(litter.first);
    action(&mut nursery, "Журнал");
    action(&mut nursery, &fry);
    let name = nursery.lines.book.name(daughter);
    action(&mut nursery, &name);
    let frame = app_frame(&ctx, &mut nursery, Vec::new(), render_app);
    assert!(frame.shapes.iter().any(|s|matches!(&s.shape,egui::Shape::Text(t) if t.galley.text()==nursery.lines.book.name(initial[0]))));
    drop(nursery);
    let restored = Nursery::open_in(Some(dir.path()));
    assert_eq!(restored.lines.book.family().pair, [daughter, dad]);
    assert_eq!(restored.lines.book.broods.last().unwrap().dam, daughter);
}

fn frame(ctx: &egui::Context, nursery: &mut Nursery, events: Vec<Event>) -> FullOutput {
    app_frame(ctx, nursery, events, render_app)
}

fn app_frame(
    ctx: &egui::Context,
    nursery: &mut Nursery,
    events: Vec<Event>,
    render: fn(&mut egui::Ui, &mut Nursery, f32),
) -> FullOutput {
    if ctx.cumulative_pass_nr() == 0 {
        ctx.set_fonts(game_fonts());
    }
    let input = RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(1080., 820.))),
        events,
        ..Default::default()
    };
    ctx.run(input, |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| render(ui, nursery, 0.));
    })
}

fn click_label(ctx: &egui::Context, nursery: &mut Nursery, label: &str) {
    click_with(ctx, nursery, label, render_app);
}

fn choose_experiment(ctx: &egui::Context, nursery: &mut Nursery, name: &str) {
    let catalogue = with_language(nursery.language, || tr("Опыты"));
    click_label(ctx, nursery, catalogue);
    open_test_panel(ctx, nursery, &catalogue.to_uppercase());
    if !labels(ctx, nursery).iter().any(|label| label == name) {
        frame(ctx, nursery, vec![
            Event::PointerMoved(Pos2::new(100., 240.)),
            Event::MouseWheel {
                unit: egui::MouseWheelUnit::Page,
                delta: egui::vec2(0., 2.),
                modifiers: Default::default(),
            },
        ]);
    }
    click_label(ctx, nursery, name);
}

fn open_test_panel(ctx: &egui::Context, nursery: &mut Nursery, label: &str) {
    if panel_handle(&frame(ctx, nursery, Vec::new()), label) {
        click_label(ctx, nursery, label);
    }
}

fn panel_handle(frame: &FullOutput, label: &str) -> bool {
    frame.shapes.iter().any(|item| {
        matches!(&item.shape, egui::Shape::Text(text) if text.angle != 0. && text.galley.text() == label)
    })
}

fn click_with(
    ctx: &egui::Context,
    nursery: &mut Nursery,
    label: &str,
    render: fn(&mut egui::Ui, &mut Nursery, f32),
) {
    click_occurrence(ctx, nursery, label, 0, render);
}

fn click_occurrence(
    ctx: &egui::Context,
    nursery: &mut Nursery,
    label: &str,
    occurrence: usize,
    render: fn(&mut egui::Ui, &mut Nursery, f32),
) {
    let in_settings = matches!(label, "Помощь" | "Help" | "Начать заново" | "Start a new nursery");
    let toolbar_action = in_settings || matches!(label,
        "Атлас" | "Atlas" | "Селекция" | "Breeding" | "Опыты" | "Experiments" |
        "Семьи" | "Families" | "Журнал" | "Journal" | "RU" | "EN" |
        "←" | "→"
    );
    let mut output;
    if toolbar_action {
        output = open_test_toolbar(ctx, nursery, render);
        if in_settings && action_point(&output, label, occurrence).is_none()
            && let Some(point) = action_point(&output, "···", 0)
        {
            click_at(ctx, nursery, point, render);
            output = app_frame(ctx, nursery, Vec::new(), render);
        }
    } else {
        output = scroll_to_action(ctx, nursery, label, occurrence, render);
    }
    let point = action_point(&output, label, occurrence)
        .unwrap_or_else(|| panic!("no visible action labeled {label:?} (occurrence {occurrence})"));
    click_at(ctx, nursery, point, render);
    if toolbar_action {
        finish_toolbar_animation(ctx, nursery, render);
    }
}

fn click_history_arrow(
    ctx: &egui::Context,
    nursery: &mut Nursery,
    arrow: &str,
) {
    assert!(matches!(arrow, "←" | "→"));
    let output = open_test_toolbar(ctx, nursery, render_app);
    let point = output.shapes.iter().find_map(|entry| match &entry.shape {
        egui::Shape::LineSegment { points: [start, end], stroke }
            if stroke.width == 1.75 && start.y == end.y
                && ((arrow == "←" && end.x - start.x == -28.)
                    || (arrow == "→" && end.x - start.x == 28.)) =>
        {
            let center = *start + (*end - *start) * 0.5;
            entry.clip_rect.contains(center).then_some(center)
        }
        _ => None,
    }).unwrap_or_else(|| panic!("toolbar history arrow {arrow} is not visible"));
    click_at(ctx, nursery, point, render_app);
    finish_toolbar_animation(ctx, nursery, render_app);
}

fn open_test_toolbar(
    ctx: &egui::Context,
    nursery: &mut Nursery,
    render: fn(&mut egui::Ui, &mut Nursery, f32),
) -> FullOutput {
    let output = app_frame(ctx, nursery, Vec::new(), render);
    if let Some(point) = action_point(&output, "∨", 0) {
        click_at(ctx, nursery, point, render);
        finish_toolbar_animation(ctx, nursery, render);
    }
    app_frame(ctx, nursery, Vec::new(), render)
}

fn finish_toolbar_animation(
    ctx: &egui::Context,
    nursery: &mut Nursery,
    render: fn(&mut egui::Ui, &mut Nursery, f32),
) {
    for _ in 0..14 {
        app_frame(ctx, nursery, Vec::new(), render);
    }
}

fn scroll_to_action(
    ctx: &egui::Context,
    nursery: &mut Nursery,
    label: &str,
    occurrence: usize,
    render: fn(&mut egui::Ui, &mut Nursery, f32),
) -> FullOutput {
    scroll_content_until(ctx, nursery, render, |output| {
        action_point(output, label, occurrence).is_some()
    })
}

fn scroll_content_until(
    ctx: &egui::Context,
    nursery: &mut Nursery,
    render: fn(&mut egui::Ui, &mut Nursery, f32),
    visible: impl Fn(&FullOutput) -> bool,
) -> FullOutput {
    let mut output = app_frame(ctx, nursery, Vec::new(), render);
    if visible(&output) {
        return output;
    }
    let pointer = ctx.content_rect().center();
    for delta in [-320., 320.] {
        for _ in 0..10 {
            app_frame(ctx, nursery, vec![
                Event::PointerMoved(pointer),
                Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: egui::vec2(0., delta),
                    modifiers: Default::default(),
                },
            ], render);
            for _ in 0..5 {
                output = app_frame(ctx, nursery, Vec::new(), render);
            }
            if visible(&output) {
                return output;
            }
        }
    }
    output
}

fn visible_text_point(text: &egui::epaint::TextShape, clip_rect: Rect) -> Option<Pos2> {
    let center = text.pos + egui::emath::Rot2::from_angle(text.angle) * (text.galley.size() * 0.5);
    clip_rect.contains(center).then_some(center)
}

fn visible_text(output: &FullOutput, matches: impl Fn(&str) -> bool) -> bool {
    output.shapes.iter().any(|entry| {
        matches!(&entry.shape, egui::Shape::Text(text)
            if matches(text.galley.text()) && visible_text_point(text, entry.clip_rect).is_some())
    })
}

fn scroll_to_text(ctx: &egui::Context, nursery: &mut Nursery, matches: impl Fn(&str) -> bool) -> bool {
    let visible = |output: &FullOutput| visible_text(output, &matches);
    let output = scroll_content_until(ctx, nursery, render_app, visible);
    visible(&output)
}

fn action_point(output: &FullOutput, label: &str, occurrence: usize) -> Option<Pos2> {
    let find = |arrow_only: bool| output
        .shapes
        .iter()
        .filter_map(|entry| match &entry.shape {
            egui::Shape::Text(t) if !arrow_only && t.galley.text() == label => {
                visible_text_point(t, entry.clip_rect)
            }
            egui::Shape::LineSegment { points: [start, end], stroke }
                if arrow_only && stroke.width == 1.75 && start.y == end.y
                    && ((label == "←" && end.x - start.x == -28.)
                        || (label == "→" && end.x - start.x == 28.)) =>
            {
                let center = *start + (*end - *start) * 0.5;
                entry.clip_rect.contains(center).then_some(center)
            }
            _ => None,
        })
        .nth(occurrence);
    if matches!(label, "←" | "→") && let Some(point) = find(true) {
        return Some(point);
    }
    find(false)
}

fn click_pager(ctx: &egui::Context, nursery: &mut Nursery, arrow: &str) {
    let pager_point = |output: &FullOutput| {
        output.shapes.iter().find_map(|item| match &item.shape {
            egui::Shape::Text(text) if text.galley.text() == arrow => {
                visible_text_point(text, item.clip_rect)
            }
            _ => None,
        })
    };
    let output = scroll_content_until(ctx, nursery, render_app, |output| pager_point(output).is_some());
    let point = pager_point(&output).expect("page arrow is visible");
    click_at(ctx, nursery, point, render_app);
}

fn click_at(
    ctx: &egui::Context,
    nursery: &mut Nursery,
    point: Pos2,
    render: fn(&mut egui::Ui, &mut Nursery, f32),
) {
    for pressed in [true, false] {
        app_frame(
            ctx,
            nursery,
            vec![
                Event::PointerMoved(point),
                Event::PointerButton {
                    pos: point,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                },
            ],
            render,
        );
    }
}

#[test]
fn click_breed_choose_fry_and_breed_again() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let ctx = egui::Context::default();
    let dir = tempfile::tempdir().unwrap();
    let path = storage::file_in(dir.path(), ColorModel::Blond);
    let mut nursery = Nursery::open_in(Some(dir.path()));
    choose_experiment(&ctx, &mut nursery, "Опыт blond");
    click_label(&ctx, &mut nursery, "Скрестить пару");
    assert_eq!(nursery.experiments.blond.garden.brood.len(), 6);
    let fish = nursery.experiments.blond.garden.brood[0];
    click_label(&ctx, &mut nursery, &fish.name());
    assert_eq!(nursery.experiments.blond.garden.parent(fish.sex), fish);
    click_label(&ctx, &mut nursery, "Скрестить пару");
    let restored = storage::load(&path, ColorModel::Blond).unwrap();
    assert!(
        restored
            .brood
            .iter()
            .all(|f| f.parents.unwrap().contains(&fish.id) && f.generation == 2)
    );
    assert_eq!(restored.brood.len(), 6);
}

fn labels(ctx: &egui::Context, nursery: &mut Nursery) -> Vec<String> {
    frame(ctx, nursery, Vec::new())
        .shapes
        .into_iter()
        .filter_map(|entry| match entry.shape {
            egui::Shape::Text(t) => Some(t.galley.text().to_owned()),
            _ => None,
        })
        .collect()
}

#[test]
fn inspecting_each_parent_and_returning_keeps_the_pair_and_the_journal() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let ctx = egui::Context::default();
    let dir = tempfile::tempdir().unwrap();
    let mut nursery = Nursery::open_in(Some(dir.path()));
    choose_experiment(&ctx, &mut nursery, "Опыт blond");
    click_label(&ctx, &mut nursery, "Скрестить пару");
    let parents = nursery.experiments.blond.garden.pair;
    let brood = nursery.experiments.blond.garden.brood.clone();
    click_label(&ctx, &mut nursery, "Рассмотреть рыб");
    let options = labels(&ctx, &mut nursery);
    assert!(options.iter().any(|s| s == "Обе рыбы"));
    assert!(!options.iter().any(|s| s == "Скрестить пару"));
    for sex in [Sex::Dam, Sex::Sire] {
        let fish = nursery.experiments.blond.garden.parent(sex);
        click_label(
            &ctx,
            &mut nursery,
            &format!("{} · {}", sex.label(), fish.name()),
        );
        let expected = format!(
            "{} · {}",
            fish.name(),
            features(fish, nursery.experiments.blond.garden.model)
        );
        assert!(labels(&ctx, &mut nursery).contains(&expected));
    }
    for (line, notation) in [
        ("Чёрная московская", "HmHm(MMGgeexx)"),
        ("Получёрная белая", "MMGgEexx"),
    ] {
        click_label(&ctx, &mut nursery, line);
        assert!(
            labels(&ctx, &mut nursery)
                .iter()
                .any(|s| s.contains(notation))
        );
    }
    click_label(&ctx, &mut nursery, "К селекции");
    assert!(
        labels(&ctx, &mut nursery)
            .iter()
            .any(|s| s == "Скрестить пару")
    );
    assert_eq!(nursery.experiments.blond.garden.pair, parents);
    assert_eq!(nursery.experiments.blond.garden.brood, brood);
}

#[test]
fn opening_a_new_experiment_persists_its_founders_before_the_first_cross() {
    let dir = tempfile::tempdir().unwrap();
    let first = Nursery::open_in(Some(dir.path()));
    let path = storage::file_in(dir.path(), ColorModel::Blond);
    assert_eq!(
        storage::load(&path, ColorModel::Blond).unwrap().stock,
        first.experiments.blond.garden.stock
    );
    let founders = first.experiments.blond.garden.stock.clone();
    drop(first);
    assert_eq!(
        Nursery::open_in(Some(dir.path())).experiments.blond.garden.stock,
        founders
    );
}

#[test]
fn damaged_journal_is_preserved_when_the_session_breeds() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let ctx = egui::Context::default();
    let dir = tempfile::tempdir().unwrap();
    let path = storage::file_in(dir.path(), ColorModel::Blond);
    std::fs::write(&path, b"damaged journal").unwrap();
    let mut nursery = Nursery::open_in(Some(dir.path()));
    choose_experiment(&ctx, &mut nursery, "Опыт blond");
    click_label(&ctx, &mut nursery, "Скрестить пару");
    assert_eq!(nursery.experiments.blond.garden.brood_count(), 1);
    assert!(nursery.experiments.blond.message.contains("на один сеанс"));
    assert_eq!(std::fs::read(&path).unwrap(), b"damaged journal");
}

#[test]
fn switching_aquariums_preserves_an_in_memory_experiment_with_a_damaged_save() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let ctx = egui::Context::default();
    let dir = tempfile::tempdir().unwrap();
    let path = storage::file_in(dir.path(), ColorModel::Blond);
    std::fs::write(&path, b"damaged journal").unwrap();
    std::fs::write(
        storage::file_in(dir.path(), ColorModel::Classic),
        storage::LEGACY_SAMPLE,
    )
    .unwrap();
    let mut nursery = Nursery::open_in(Some(dir.path()));
    choose_experiment(&ctx, &mut nursery, "Опыт blond");
    click_label(&ctx, &mut nursery, "Скрестить пару");
    let brood = nursery.experiments.blond.garden.brood.clone();
    choose_experiment(&ctx, &mut nursery, "Старый аквариум");
    choose_experiment(&ctx, &mut nursery, "Опыт blond");
    assert_eq!(nursery.experiments.blond.garden.brood, brood);
    assert_eq!(std::fs::read(&path).unwrap(), b"damaged journal");
}

#[test]
fn a_second_open_window_cannot_overwrite_the_first_windows_journal() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let ctx = egui::Context::default();
    let dir = tempfile::tempdir().unwrap();
    let mut first = Nursery::open_in(Some(dir.path()));
    let mut second = Nursery::open_in(Some(dir.path()));
    choose_experiment(&ctx, &mut first, "Опыт blond");
    choose_experiment(&ctx, &mut second, "Опыт blond");
    click_label(&ctx, &mut first, "Скрестить пару");
    click_label(&ctx, &mut first, "Скрестить пару");
    click_label(&ctx, &mut second, "Скрестить пару");
    let path = storage::file_in(dir.path(), ColorModel::Blond);
    assert_eq!(
        storage::load(&path, ColorModel::Blond).unwrap().brood,
        first.experiments.blond.garden.brood
    );
    assert!(
        labels(&ctx, &mut second)
            .iter()
            .any(|s| s.contains("другом окне"))
    );
    drop(first);
    drop(second);
    let mut reopened = Nursery::open_in(Some(dir.path()));
    choose_experiment(&ctx, &mut reopened, "Опыт blond");
    click_label(&ctx, &mut reopened, "Скрестить пару");
    assert_eq!(
        storage::load(&path, ColorModel::Blond)
            .unwrap()
            .brood_count(),
        3
    );
}

#[test]
fn read_only_session_can_open_a_v1_save_without_creating_a_blond_save() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let ctx = egui::Context::default();
    let dir = tempfile::tempdir().unwrap();
    let classic = storage::file_in(dir.path(), ColorModel::Classic);
    std::fs::write(&classic, storage::LEGACY_SAMPLE).unwrap();
    let _writer = storage::lock_directory(dir.path()).unwrap();
    let mut nursery = Nursery::open_in(Some(dir.path()));
    choose_experiment(&ctx, &mut nursery, "Старый аквариум");
    click_label(&ctx, &mut nursery, "Скрестить пару");
    assert_eq!(nursery.experiments.classic().garden.model, ColorModel::Classic);
    choose_experiment(&ctx, &mut nursery, "Опыт blond");
    choose_experiment(&ctx, &mut nursery, "Старый аквариум");
    assert_eq!(nursery.experiments.classic().garden.brood_count(), 1);
    assert_eq!(
        std::fs::read_to_string(&classic).unwrap(),
        storage::LEGACY_SAMPLE
    );
    assert!(!storage::file_in(dir.path(), ColorModel::Blond).exists());
}

#[test]
fn selecting_two_light_fry_in_the_ui_records_a_true_breeding_pair_after_restart() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    use rand::{SeedableRng, rngs::StdRng};
    let ctx = egui::Context::default();
    let dir = tempfile::tempdir().unwrap();
    let path = storage::file_in(dir.path(), ColorModel::Blond);
    let mut rng = StdRng::seed_from_u64(42);
    let mut garden = Garden::blond(&mut rng);
    let carrier = *garden
        .stock
        .iter()
        .find(|f| f.sex == Sex::Sire && f.genes.color.dose() == 1)
        .unwrap();
    garden.select(&carrier);
    let [daughter, son] = (0..64)
        .find_map(|_| {
            garden.spawn_brood(&mut rng);
            let light = |sex| {
                garden
                    .brood
                    .iter()
                    .copied()
                    .find(|f| f.sex == sex && garden.model.color(f.genes) == BodyColor::Blond)
            };
            Some([light(Sex::Dam)?, light(Sex::Sire)?])
        })
        .unwrap();
    storage::save(&path, &garden).unwrap();
    let mut nursery = Nursery::open_in(Some(dir.path()));
    choose_experiment(&ctx, &mut nursery, "Опыт blond");
    assert!(
        labels(&ctx, &mut nursery)
            .iter()
            .any(|s| s == "Носительство подтверждено")
    );
    click_label(&ctx, &mut nursery, &daughter.name());
    assert_eq!(nursery.experiments.blond.garden.pair[Sex::Dam.slot()], daughter.id);
    click_label(&ctx, &mut nursery, &son.name());
    assert_eq!(nursery.experiments.blond.garden.pair, [daughter.id, son.id]);
    assert_eq!(nursery.experiments.blond.journal.fixed_at, None);
    click_label(&ctx, &mut nursery, "Скрестить пару");
    let expected_broods = garden.brood_count() + 1;
    let session = &nursery.experiments.blond;
    assert_eq!(session.garden.brood_count(), expected_broods, "the cross must add a brood");
    assert_eq!(session.journal.fixed_at, Some(expected_broods), "the cross must establish the blond line");
    assert_eq!(session.garden.brood[0].parents, Some([daughter.id, son.id]));
    assert!(session.garden.brood.iter().all(|fish| {
        session.garden.model.color(fish.genes) == BodyColor::Blond
    }));
    drop(nursery);
    let mut restored = Nursery::open_in(Some(dir.path()));
    choose_experiment(&ctx, &mut restored, "Опыт blond");
    assert!(restored.page == Page::Experiments(Some(crate::experiments::Practice::Blond)));
    assert_eq!(restored.language, Language::Russian);
    let session = &restored.experiments.blond;
    assert_eq!(session.garden.brood_count(), expected_broods);
    assert_eq!(session.journal.fixed_at, Some(expected_broods));
    assert_eq!(session.garden.pair, [daughter.id, son.id]);
    assert_eq!(session.garden.brood[0].parents, Some([daughter.id, son.id]));
    let initial_frame = frame(&ctx, &mut restored, Vec::new());
    let visible_labels: Vec<_> = initial_frame.shapes.iter().filter_map(|entry| {
        if let egui::Shape::Text(text) = &entry.shape {
            visible_text_point(text, entry.clip_rect).map(|_| text.galley.text())
        } else {
            None
        }
    }).collect();
    assert!(scroll_to_text(&ctx, &mut restored, |s| s == "Линия со светлым фоном"),
        "established line heading missing after reopening, first visible labels: {visible_labels:?}");
    assert!(scroll_to_text(&ctx, &mut restored, |s| s.contains("Светлый фон закреплён")));
    assert!(scroll_to_text(&ctx, &mut restored, |s| s == "Серых 0  ·  Светлых 6"));
}

#[test]
fn proof_links_to_the_actual_mother_even_when_the_sire_has_no_light_dam_test() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    use rand::{SeedableRng, rngs::StdRng};
    let ctx = egui::Context::default();
    let dir = tempfile::tempdir().unwrap();
    let mut rng = StdRng::seed_from_u64(27);
    let mut garden = Garden::blond(&mut rng);
    let founder = |dose| {
        *garden
            .stock
            .iter()
            .find(|f| f.sex == Sex::Sire && f.genes.color.dose() == dose)
            .unwrap()
    };
    let (ordinary, carrier) = (founder(0), founder(1));
    garden.select(&ordinary);
    let daughter = (0..20)
        .find_map(|_| {
            garden.spawn_brood(&mut rng);
            garden.brood.iter().copied().find(|f| f.sex == Sex::Dam)
        })
        .unwrap();
    garden.select(&daughter);
    garden.select(&carrier);
    let proof = (0..40)
        .find_map(|_| {
            garden.spawn_brood(&mut rng);
            garden
                .brood
                .iter()
                .any(|f| garden.model.color(f.genes) == BodyColor::Blond)
                .then(|| garden.brood_count())
        })
        .unwrap();
    garden.spawn_brood(&mut rng);
    storage::save(&storage::file_in(dir.path(), ColorModel::Blond), &garden).unwrap();
    let mut nursery = Nursery::open_in(Some(dir.path()));
    choose_experiment(&ctx, &mut nursery, "Опыт blond");
    let text = labels(&ctx, &mut nursery);
    assert!(
        text.iter()
            .any(|s| s == "Без аллеля blond по условию опыта")
    );
    assert!(
        text.iter()
            .any(|s| s == &format!("{} · со светлой самкой выводков пока нет", carrier.name()))
    );
    click_label(
        &ctx,
        &mut nursery,
        &format!("Выводок №{proof} · мать {}", daughter.name()),
    );
    assert_eq!(nursery.experiments.blond.shown_brood + 1, proof);
}

#[test]
fn journal_reopens_an_earlier_litter_and_uses_its_fry_for_a_new_cross() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let ctx = egui::Context::default();
    let dir = tempfile::tempdir().unwrap();
    let mut nursery = Nursery::open_in(Some(dir.path()));
    choose_experiment(&ctx, &mut nursery, "Опыт blond");
    let initial = labels(&ctx, &mut nursery);
    assert!(
        !initial
            .iter()
            .any(|s| s == "Прогноз потомства" || s == "Носительство подтверждено")
    );
    click_label(&ctx, &mut nursery, "Скрестить пару");
    let first = nursery.experiments.blond.garden.brood.clone();
    click_label(&ctx, &mut nursery, "Янтарь");
    click_label(&ctx, &mut nursery, "Риф  ·  пок. 0");
    click_label(&ctx, &mut nursery, "Скрестить пару");
    assert_eq!(nursery.experiments.blond.garden.brood[0].parents, Some([1, 4]));
    click_pager(&ctx, &mut nursery, "←");
    assert!(
        labels(&ctx, &mut nursery)
            .iter()
            .any(|s| s.contains("Лагуна × Янтарь"))
    );
    click_label(&ctx, &mut nursery, &first[0].name());
    click_label(&ctx, &mut nursery, "Скрестить пару");
    drop(nursery);
    let mut restored = Nursery::open_in(Some(dir.path()));
    choose_experiment(&ctx, &mut restored, "Опыт blond");
    assert_eq!(restored.experiments.blond.garden.brood_count(), 3);
    assert!(
        restored
            .experiments.blond
            .garden
            .brood
            .iter()
            .all(|f| f.parents.unwrap().contains(&first[0].id))
    );
    click_pager(&ctx, &mut restored, "←");
    click_pager(&ctx, &mut restored, "→");
    assert!(
        labels(&ctx, &mut restored)
            .iter()
            .any(|s| s.contains("3 / 3"))
    );
}

#[test]
fn existing_aquarium_is_accessible_and_does_not_change_when_playing_blond() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let ctx = egui::Context::default();
    let dir = tempfile::tempdir().unwrap();
    let classic = storage::file_in(dir.path(), ColorModel::Classic);
    std::fs::write(&classic, storage::LEGACY_SAMPLE).unwrap();
    let mut nursery = Nursery::open_in(Some(dir.path()));
    choose_experiment(&ctx, &mut nursery, "Опыт blond");
    click_label(&ctx, &mut nursery, "Скрестить пару");
    let offspring = nursery.experiments.blond.garden.brood.clone();
    assert_eq!(
        std::fs::read_to_string(&classic).unwrap(),
        storage::LEGACY_SAMPLE
    );
    choose_experiment(&ctx, &mut nursery, "Старый аквариум");
    assert_eq!(nursery.experiments.classic().garden.model, ColorModel::Classic);
    assert!(
        labels(&ctx, &mut nursery)
            .iter()
            .any(|s| s == "Прогноз потомства")
    );
    click_label(&ctx, &mut nursery, "Скрестить пару");
    choose_experiment(&ctx, &mut nursery, "Опыт blond");
    assert_eq!(nursery.experiments.blond.garden.model, ColorModel::Blond);
    assert_eq!(nursery.experiments.blond.garden.brood, offspring);
}
