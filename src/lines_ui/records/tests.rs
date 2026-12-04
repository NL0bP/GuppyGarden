use super::*;
use guppy_garden::lineage::GenotypeSpec;
use guppy_garden::localization::{Language, with_language};
use rand::{SeedableRng, rngs::StdRng};

fn expanded_text(language: Language, draw: impl FnMut(&mut Ui)) -> String {
    rendered_text(language, true, draw)
}

fn rendered_text(language: Language, expanded: bool, mut draw: impl FnMut(&mut Ui)) -> String {
    with_language(language, || {
        let ctx = egui::Context::default();
        ctx.memory_mut(|memory| memory.set_everything_is_visible(expanded));
        let mut render = || {
            ctx.run(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1100., (Strain::ALL.len() as f32 * 32.).max(1900.)),
                    )),
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| draw(ui));
                },
            )
        };
        let _ = render();
        render()
            .shapes
            .into_iter()
            .filter_map(|entry| match entry.shape {
                egui::Shape::Text(t) => Some(t.galley.text().to_owned()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("\n")
    })
}

#[test]
fn journal_culling_requires_confirmation_and_keeps_the_birth_record() {
    with_language(Language::English, || {
        let ctx = egui::Context::default();
        ctx.set_fonts(crate::game_fonts());
        let mut session = LineSession::load(None, false);
        let index = session.book.cross_with_count(1, &mut StdRng::seed_from_u64(42)).unwrap();
        let id = session.book.broods[index].first;
        session.book.set_marked(id, true);
        session.open_tab(Tab::Journal);

        click_inspector_label(&ctx, &mut session, "Remove marked · 1");
        assert!(!session.book.is_culled(id));
        click_inspector_label(&ctx, &mut session, "Cancel");
        assert!(!session.book.is_culled(id));
        click_inspector_label(&ctx, &mut session, "Remove marked · 1");
        click_inspector_label(&ctx, &mut session, "Remove fry");

        assert!(session.book.is_culled(id));
        let output = inspector_frame(&ctx, &mut session, vec![]);
        assert!(text_position(&output, "No fish remain in this brood.").is_some());
        assert!(text_position(&output, "Replay birth").is_some());
        assert!(text_position(&output, &session.book.name(id)).is_none());
    });
}

#[test]
fn brood_inspection_arrows_browse_only_the_chosen_sex() {
    with_language(Language::English, || {
        let ctx = egui::Context::default();
        ctx.set_fonts(crate::game_fonts());
        let mut session = LineSession::load(None, false);
        let index = session.book.cross_with_count(3, &mut StdRng::seed_from_u64(42)).unwrap();
        let first = session.book.broods[index].first;
        for (offset, sex) in [Sex::Sire, Sex::Dam, Sex::Sire].into_iter().enumerate() {
            session.book.stock[first as usize - 1 + offset].sex = sex;
        }
        session.tab = Tab::Tank;
        session.focus = Some(first + 2);

        click_inspector_label(&ctx, &mut session, "Males only");
        assert_eq!(session.focus, Some(first + 2));
        assert!(text_position(&inspector_frame(&ctx, &mut session, vec![]), "2 / 2").is_some());
        click_inspector_label(&ctx, &mut session, "←");
        assert_eq!(session.focus, Some(first));
        click_inspector_label(&ctx, &mut session, "→");
        assert_eq!(session.focus, Some(first + 2));

        click_inspector_label(&ctx, &mut session, "Females only");
        assert_eq!(session.focus, Some(first + 1));
        assert!(text_position(&inspector_frame(&ctx, &mut session, vec![]), "1 / 1").is_some());

        click_inspector_label(&ctx, &mut session, "Newborns");
        let newborns = inspector_frame(&ctx, &mut session, vec![]);
        assert!(text_position(&newborns, "Males only").is_none());
        assert!(text_position(&newborns, "Females only").is_none());
        assert!(text_position(&newborns, "2 / 3").is_some());
        click_inspector_label(&ctx, &mut session, "Adults");
        assert!(text_position(&inspector_frame(&ctx, &mut session, vec![]), "1 / 1").is_some());
        click_inspector_label(&ctx, &mut session, "All");
        assert_eq!(session.focus, Some(first + 1));
        assert!(text_position(&inspector_frame(&ctx, &mut session, vec![]), "2 / 3").is_some());

        session.focus = Some(session.book.broods[index].dam);
        let founder = inspector_frame(&ctx, &mut session, vec![]);
        assert!(text_position(&founder, "Males only").is_none());
        assert!(text_position(&founder, "Females only").is_none());
    });
}

#[test]
fn brood_inspection_sex_filter_cannot_bypass_card_filters() {
    with_language(Language::English, || {
        let ctx = egui::Context::default();
        let mut session = LineSession::load(None, false);
        let index = session.book.cross_with_count(2, &mut StdRng::seed_from_u64(42)).unwrap();
        let first = session.book.broods[index].first;
        session.book.stock[first as usize - 1].sex = Sex::Sire;
        session.book.stock[first as usize].sex = Sex::Dam;
        session.book.set_marked(first, true);
        session.growth_views.view_mut(index).marked_only = true;
        session.tab = Tab::Journal;
        session.focus = Some(first);
        session.growth_views.inspection = Some((Tab::Journal, index, first));

        click_inspector_label(&ctx, &mut session, "Females only");
        let empty = inspector_frame(&ctx, &mut session, vec![]);
        assert!(text_position(&empty, "0 / 0").is_some());
        assert!(text_position(&empty, "No fish match the filters.").is_some());
        assert!(text_position(&empty, &session.book.name(first)).is_none());
        assert!(text_position(&empty, &session.book.name(first + 1)).is_none());

        click_inspector_label(&ctx, &mut session, "All");
        assert_eq!(session.focus, Some(first));
        assert!(text_position(&inspector_frame(&ctx, &mut session, vec![]), "1 / 1").is_some());
    });
}

#[test]
fn adult_brood_filters_intersect_and_pause_at_younger_ages() {
    let mut session = LineSession::load(None, false);
    session.tab = Tab::Journal;
    let index = session
        .book
        .cross_with_count(3, &mut StdRng::seed_from_u64(42))
        .unwrap();
    let first = session.book.broods[index].first;
    for (offset, flank) in [(0, 0), (1, 2), (2, 4)] {
        let fish = &mut session.book.stock[first as usize - 1 + offset];
        let mut genome = serde_json::to_value(fish.genome).unwrap();
        genome["selection"]["fin_variation"] = serde_json::json!({
            "tail_length": [0, 0], "dorsal_tint": [0, 0], "flank_spot": [flank, 0],
        });
        fish.genome = serde_json::from_value(genome).unwrap();
    }
    session.book.set_marked(first, true);
    session.book.set_marked(first + 2, true);
    let names = with_language(Language::English, || {
        [first, first + 1, first + 2].map(|id| session.book.name(id))
    });
    let adults = expanded_text(Language::English, |ui| session.litter(ui, index, 0.));
    assert!(adults.lines().any(|label| label == "Variations only · 2"));
    assert_eq!(
        adults.lines().filter(|label| *label == "Variation").count(),
        2
    );
    let view = session.growth_views.view_mut(index);
    view.variation_only = true;
    view.marked_only = true;
    let adults = expanded_text(Language::English, |ui| session.litter(ui, index, 0.));
    let visible = |text: &str| names.each_ref().map(|name| text.lines().any(|label| label == name));
    assert_eq!(visible(&adults), [false, false, true]);

    session.growth_views.view_mut(index).age = fish_art::BroodAge::JUVENILE;
    let juveniles = expanded_text(Language::English, |ui| session.litter(ui, index, 0.));
    assert_eq!(visible(&juveniles), [true, false, true]);
    assert!(!juveniles.lines().any(|label| label.starts_with("Variation")));

    session.growth_views.view_mut(index).age = fish_art::BroodAge::ADULT;
    let adults = expanded_text(Language::English, |ui| session.litter(ui, index, 0.));
    assert_eq!(visible(&adults), [false, false, true]);

    session.growth_views.inspection = Some((Tab::Journal, index, first + 2));
    let inspection = expanded_text(Language::English, |ui| session.inspector(ui, first + 2, 0.));
    assert!(inspection.lines().any(|label| label == "1 / 1"));
    assert!(inspection.lines().any(|label| label == "Inherited variations"));
    let ordinary = expanded_text(Language::English, |ui| session.inspector(ui, first, 0.));
    assert!(ordinary.lines().any(|label| label == "1 / 3"));
    assert!(!ordinary.lines().any(|label| label == "Inherited variations"));

    session.book.set_marked(first + 2, false);
    let empty = expanded_text(Language::English, |ui| session.litter(ui, index, 0.));
    assert_eq!(visible(&empty), [false, false, false]);
    assert!(empty.contains("None of the marked fish have visible variations."));
}

#[test]
fn newborn_brood_can_filter_and_inspect_changes_recorded_at_birth() {
    let mut session = LineSession::load(None, false);
    session.tab = Tab::Journal;
    let (index, changed, other) = (0..100)
        .find_map(|seed| {
            let index = session
                .book
                .cross_with_count(3, &mut StdRng::seed_from_u64(seed))
                .unwrap();
            let brood = &session.book.broods[index];
            let changed: Vec<_> = brood
                .ids()
                .filter(|&id| session.book.birth_variation(id).is_some())
                .collect();
            if changed.len() == 1 {
                let id = changed[0];
                Some((index, id, brood.ids().find(|&other| other != id).unwrap()))
            } else {
                None
            }
        })
        .expect("one seeded brood has exactly one recorded change");
    session.book.set_marked(changed, true);
    session.book.set_marked(other, true);
    let [changed_name, other_name] =
        with_language(Language::English, || [changed, other].map(|id| session.book.name(id)));
    let view = session.growth_views.view_mut(index);
    view.age = fish_art::BroodAge::NEWBORN;
    view.marked_only = true;
    view.birth_variation_only = true;

    let cards = expanded_text(Language::English, |ui| session.litter(ui, index, 0.));
    assert!(cards.lines().any(|label| label == "New changes only · 1"));
    assert!(cards.lines().any(|label| label == "Change at birth"));
    assert!(cards.lines().any(|label| label == changed_name));
    assert!(!cards.lines().any(|label| label == other_name));
    assert!(!cards.lines().any(|label| label.starts_with("Variations only")));
    let transmission = "Transmission to offspring";
    assert!(!cards.lines().any(|label| label == transmission));

    session.growth_views.inspection = Some((Tab::Journal, index, changed));
    let inspection = expanded_text(Language::English, |ui| session.inspector(ui, changed, 0.));
    assert!(inspection.lines().any(|label| label == "1 / 1"));
    assert!(inspection.lines().any(|label| label == "Change at birth"));
    let toggle = "Compare before and after the change";
    let chance = "Chance of passing on the recorded value · 50%";
    let no_offspring = "No direct offspring with eligible records yet.";
    for label in [
        toggle,
        "Original copy",
        "After the change",
        transmission,
        chance,
        no_offspring,
    ] {
        assert!(inspection.lines().any(|text| text == label), "{label}");
    }

    let collapsed = rendered_text(Language::English, false, |ui| {
        session.inspector(ui, changed, 0.);
    });
    assert!(collapsed.lines().any(|label| label == toggle));
    assert!(!collapsed.lines().any(|label| label == "Original copy"));
    assert!(collapsed.lines().any(|label| label == transmission));
    assert!(!collapsed.lines().any(|label| label == chance || label == no_offspring));

    let sibling = expanded_text(Language::English, |ui| session.inspector(ui, other, 0.));
    assert!(!sibling.lines().any(|label| label == toggle));
    assert!(!sibling.lines().any(|label| label == transmission));

    session.book.select(changed).unwrap();
    session
        .book
        .cross_with_count(6, &mut StdRng::seed_from_u64(202))
        .unwrap();
    let parent = expanded_text(Language::English, |ui| session.inspector(ui, changed, 0.));
    assert!(parent.lines().any(|label| label == "Inherited · 2 of 6"));
    assert!(!parent.lines().any(|label| label == no_offspring));
}

#[test]
fn current_pair_forecast_follows_the_selected_breeders() {
    let mut session = LineSession::load(None, false);
    let brood = session
        .book
        .cross_with_count(24, &mut StdRng::seed_from_u64(0))
        .unwrap();
    // At this seed, fry 5 has one paternal tail-length copy changed from 0 to 8.
    let changed = session.book.broods[brood].first + 5;
    assert!(
        session
            .book
            .appearance_before_birth_variation(changed)
            .is_some()
    );
    let original_pair = session.book.family().pair;
    session.book.select(changed).unwrap();
    let selected_pair = session.book.family().pair;

    let assert_forecast = |session: &mut LineSession, pair: [FishId; 2], odds: [u8; 3]| {
        let text = expanded_text(Language::English, |ui| session.inspector(ui, changed, 0.));
        let [dam, sire] = with_language(Language::English, || pair.map(|id| session.book.name(id)));
        for expected in [
            "Current pair forecast".to_owned(),
            format!("Mother · {dam}"),
            format!("Father · {sire}"),
            format!("0 copies · {}%", odds[0]),
            format!("1 copy · {}%", odds[1]),
            format!("2 copies · {}%", odds[2]),
        ] {
            assert!(
                text.lines().any(|label| label == expected),
                "missing {expected}"
            );
        }
    };

    assert_forecast(&mut session, selected_pair, [50, 50, 0]);
    let no_brood = "This pair has no recorded brood to compare yet.";
    let text = expanded_text(Language::English, |ui| session.inspector(ui, changed, 0.));
    assert!(text.lines().any(|label| label == no_brood));
    session
        .book
        .select(original_pair[session.book.fish(changed).unwrap().sex.slot()])
        .unwrap();
    assert_forecast(&mut session, original_pair, [100, 0, 0]);

    let candidate = session
        .book
        .introduce(Origin::Stock(Strain::Wild), Sex::Sire);
    session.book.set_group(candidate).unwrap();
    let text = expanded_text(Language::English, |ui| session.inspector(ui, changed, 0.));
    assert!(text.contains("The forecast requires one known sire."));
    assert!(!text.contains("0 copies ·"));
    assert!(!text.contains(no_brood));
}

#[test]
fn current_pair_forecast_shows_recorded_brood_counts_before_birth_changes() {
    let mut session = LineSession::load(None, false);
    let parents = session
        .book
        .cross_with_count(24, &mut StdRng::seed_from_u64(0))
        .unwrap();
    // Fry 5 has a recorded paternal tail-length change from 0 to 8.
    let changed = session.book.broods[parents].first + 5;
    session.book.select(changed).unwrap();
    let brood = session
        .book
        .cross_with_count(3, &mut StdRng::seed_from_u64(42))
        .unwrap();
    let first = session.book.broods[brood].first as usize - 1;
    let mut save = serde_json::to_value(&session.book).unwrap();
    for (offset, copies) in [[0, 8], [0, 0], [0, 0]].into_iter().enumerate() {
        save["stock"][first + offset]["genome"]["selection"]["fin_variation"] =
            serde_json::json!({"tail_length": copies, "dorsal_tint": [0, 0]});
    }
    save["broods"][brood]["birth_variations"] = serde_json::json!([
        {"offset": 1, "locus": "tail_length", "side": "paternal", "before": 8, "after": 0},
    ]);
    session.book = serde_json::from_value(save).unwrap();
    assert!(session.book.valid());

    let text = expanded_text(Language::English, |ui| session.inspector(ui, changed, 0.));
    for expected in [
        "Observed in brood #2 · 3 fry",
        "0 copies · 1",
        "1 copy · 2",
        "2 copies · 0",
    ] {
        assert!(
            text.lines().any(|label| label == expected),
            "missing {expected}"
        );
    }
    assert!(!text.contains("This pair has no recorded brood to compare yet."));
    assert!(text.contains("No fry in this brood currently have two copies."));
    assert!(!text.contains("Fry with two copies now"));
}

#[test]
fn current_pair_forecast_opens_fry_with_two_current_copies() {
    let mut session = LineSession::load(None, false);
    let parents = session
        .book
        .cross_with_count(24, &mut StdRng::seed_from_u64(0))
        .unwrap();
    // Fry 5 has a recorded paternal tail-length change from 0 to 8.
    let parent = session.book.broods[parents].first + 5;
    let other_parent = session.book.broods[parents]
        .ids()
        .find(|&id| {
            session.book.fish(id).unwrap().sex != session.book.fish(parent).unwrap().sex
                && session.book.birth_variation(id).is_none()
        })
        .unwrap();
    let mut save = serde_json::to_value(&session.book).unwrap();
    save["stock"][other_parent as usize - 1]["genome"]["selection"]["fin_variation"] =
        serde_json::json!({"tail_length": [0, 8], "dorsal_tint": [0, 0]});
    save["broods"][parents]["birth_variations"]
        .as_array_mut()
        .unwrap()
        .push(serde_json::json!({
            "offset": other_parent - session.book.broods[parents].first,
            "locus": "tail_length", "side": "paternal", "before": 0, "after": 8,
        }));
    session.book = serde_json::from_value(save).unwrap();
    session.book.select(parent).unwrap();
    session.book.select(other_parent).unwrap();
    let pair = session.book.family().pair;
    let brood = session
        .book
        .cross_with_count(3, &mut StdRng::seed_from_u64(42))
        .unwrap();
    let first = session.book.broods[brood].first;
    let mut save = serde_json::to_value(&session.book).unwrap();
    for (offset, copies) in [[0, 8], [8, 8], [8, 8]].into_iter().enumerate() {
        save["stock"][first as usize - 1 + offset]["genome"]["selection"]["fin_variation"] =
            serde_json::json!({"tail_length": copies, "dorsal_tint": [0, 0]});
    }
    save["broods"][brood]["birth_variations"] = serde_json::json!([
        {"offset": 0, "locus": "tail_length", "side": "maternal", "before": 8, "after": 0},
        {"offset": 1, "locus": "tail_length", "side": "maternal", "before": 0, "after": 8},
    ]);
    session.book = serde_json::from_value(save).unwrap();
    assert!(session.book.valid());
    session.tab = Tab::Journal;
    session.focus = Some(parent);

    with_language(Language::English, || {
        let [lost, gained, retained] =
            [first, first + 1, first + 2].map(|id| session.book.name(id));
        let saved_book = serde_json::to_value(&session.book).unwrap();
        let ctx = egui::Context::default();
        ctx.style_mut(|style| style.animation_time = 0.);
        let _ = inspector_frame(&ctx, &mut session, vec![]);
        click_inspector_label(&ctx, &mut session, "Transmission to offspring");
        click_inspector_label(&ctx, &mut session, "Current pair forecast");
        let forecast = inspector_frame(&ctx, &mut session, vec![]);
        let heading = "Fry with two copies now · 2";
        assert!(text_position(&forecast, "2 copies · 2").is_some());
        assert!(text_position(&forecast, heading).is_some());
        for name in [&lost, &gained, &retained] {
            assert!(text_position(&forecast, name).is_none());
        }

        click_inspector_label(&ctx, &mut session, heading);
        let expanded = inspector_frame(&ctx, &mut session, vec![]);
        assert!(text_position(&expanded, &lost).is_none());
        assert!(text_position(&expanded, &gained).is_some());
        assert!(text_position(&expanded, &retained).is_some());
        click_inspector_label(&ctx, &mut session, &retained);
        assert_eq!(session.focus, Some(first + 2));
        let opened = inspector_frame(&ctx, &mut session, vec![]);
        assert!(text_position(&opened, &retained).is_some());
        assert!(text_position(&opened, "Close inspection").is_some());
        click_inspector_label(&ctx, &mut session, "Back to fish with change");
        assert_eq!(session.focus, Some(parent));
        let returned = inspector_frame(&ctx, &mut session, vec![]);
        assert!(text_position(&returned, heading).is_some());
        assert!(text_position(&returned, &retained).is_some());
        assert_eq!(session.book.family().pair, pair);
        assert_eq!(serde_json::to_value(&session.book).unwrap(), saved_book);
    });
}

fn inspector_frame(
    ctx: &egui::Context,
    session: &mut LineSession,
    events: Vec<egui::Event>,
) -> egui::FullOutput {
    inspector_frame_at(ctx, session, events, 0.)
}

fn inspector_frame_at(
    ctx: &egui::Context,
    session: &mut LineSession,
    events: Vec<egui::Event>,
    time: f32,
) -> egui::FullOutput {
    ctx.run(
        egui::RawInput {
            events,
            ..Default::default()
        },
        |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                session.show(ui, time);
            });
        },
    )
}

fn text_position(out: &egui::FullOutput, label: &str) -> Option<egui::Pos2> {
    out.shapes.iter().find_map(|entry| match &entry.shape {
        egui::Shape::Text(t) if t.galley.text() == label => Some(t.pos + t.galley.size() * 0.5),
        _ => None,
    })
}

fn click_inspector_label(ctx: &egui::Context, session: &mut LineSession, label: &str) {
    click_inspector_label_at(ctx, session, label, 0.);
}

fn click_inspector_label_at(ctx: &egui::Context, session: &mut LineSession, label: &str, time: f32) {
    let pos = text_position(&inspector_frame_at(ctx, session, vec![], time), label)
        .unwrap_or_else(|| panic!("missing {label}"));
    for pressed in [true, false] {
        inspector_frame_at(
            ctx,
            session,
            vec![
                egui::Event::PointerMoved(pos),
                egui::Event::PointerButton {
                    pos,
                    pressed,
                    button: egui::PointerButton::Primary,
                    modifiers: Default::default(),
                },
            ],
            time,
        );
    }
}

fn inspection_fish(output: &egui::FullOutput) -> &egui::Mesh {
    output
        .shapes
        .iter()
        .find_map(|entry| match &entry.shape {
            egui::Shape::Mesh(mesh) if mesh.vertices.len() > 100 => Some(mesh.as_ref()),
            _ => None,
        })
        .expect("inspection fish mesh")
}

#[test]
fn yellow_pearl_inspection_shows_the_rendered_exhibition_proportions() {
    let mut session = LineSession::load(None, false);
    let id = session.book.introduce(Origin::Stock(Strain::YellowPearl), Sex::Sire);
    let text = expanded_text(Language::Russian, |ui| session.inspector(ui, id, 0.));

    for label in [
        "Выставочный облик",
        "серебристый корпус, лимонный хвост",
        "80% длины корпуса · 90°",
        "Корпус 28 мм",
        "Идеальные размеры · 2 из 2",
        "7,6 мм за основанием хвоста (27% корпуса)",
        "Кончик на уровне конца первой трети хвоста.",
    ] {
        assert!(text.contains(label), "missing {label:?}\n{text}");
    }
}

#[test]
fn inspection_aligns_the_hint_and_rotation_buttons() {
    with_language(Language::Russian, || {
        for scale in [1., 1.5] {
            let ctx = egui::Context::default();
            crate::appearance::configure(&ctx);
            ctx.set_pixels_per_point(scale);
            let mut session = LineSession::load(None, false);
            session.tab = Tab::Journal;
            session.focus = Some(session.book.family().pair[0]);

            let output = inspector_frame(&ctx, &mut session, vec![]);
            let hint = text_position(&output, "Перетащите рыбку для поворота").unwrap();
            for label in ["Развернуть на 180°", "Вид сбоку", "Пауза"] {
                let center = text_position(&output, label).unwrap();
                let offset = (center.y - hint.y).abs() * output.pixels_per_point;
                assert!(offset <= 1.01, "{label} at {scale}: {offset:.2}px");
            }
        }
    });
}

#[test]
fn inspection_animates_the_fish_at_rest() {
    let mut session = LineSession::load(None, false);
    session.tab = Tab::Journal;
    session.focus = Some(session.book.family().pair[0]);
    let ctx = egui::Context::default();
    let first = inspector_frame_at(&ctx, &mut session, vec![], 0.25);
    let second = inspector_frame_at(&ctx, &mut session, vec![], 0.75);
    assert!(
        inspection_fish(&first)
            .vertices
            .iter()
            .zip(&inspection_fish(&second).vertices)
            .any(|(before, after)| before.pos.distance(after.pos) > 0.01),
        "some of the fish's geometry should move with time"
    );
}

#[test]
fn inspection_pauses_the_fish_and_resumes_from_the_same_pose() {
    let mut session = LineSession::load(None, false);
    session.tab = Tab::Journal;
    session.focus = Some(session.book.family().pair[0]);
    let ctx = egui::Context::default();
    let frame = |session: &mut LineSession, time| inspector_frame_at(&ctx, session, vec![], time);
    let click = |session: &mut LineSession, label, time| click_inspector_label_at(&ctx, session, label, time);

    with_language(Language::Russian, || {
        let running = frame(&mut session, 0.25);
        click(&mut session, "Пауза", 0.25);
        let paused = frame(&mut session, 0.75);
        assert!(inspection_fish(&running) == inspection_fish(&paused), "pause changed the pose");

        click(&mut session, "Развернуть на 180°", 0.75);
        let turned = frame(&mut session, 1.25);
        assert!(inspection_fish(&paused) != inspection_fish(&turned), "rotation should work while paused");
        click(&mut session, "Вид сбоку", 1.25);
        let side = frame(&mut session, 1.75);
        assert!(inspection_fish(&paused) == inspection_fish(&side), "reset should keep the paused pose");

        click(&mut session, "Продолжить", 1.75);
        let resumed = frame(&mut session, 1.75);
        let moving = frame(&mut session, 2.25);
        assert!(inspection_fish(&side) == inspection_fish(&resumed), "resume jumped to another pose");
        assert!(inspection_fish(&resumed) != inspection_fish(&moving), "animation stayed paused");
    });
}

#[test]
fn transmission_filters_recipients_by_current_copies_and_opens_the_selected_fish() {
    let mut session = LineSession::load(None, false);
    let parents = session
        .book
        .cross_with_count(24, &mut StdRng::seed_from_u64(0))
        .unwrap();
    // At this seed, fry 5 has a paternal tail-length change from 0 to 8.
    let parent = session.book.broods[parents].first + 5;
    session.book.select(parent).unwrap();
    let brood = session
        .book
        .cross_with_count(4, &mut StdRng::seed_from_u64(42))
        .unwrap();
    let first = session.book.broods[brood].first;
    let first_index = first as usize - 1;
    let mut save = serde_json::to_value(&session.book).unwrap();
    for (offset, copies) in [[0, 8], [0, 0], [8, 8], [0, 0]].into_iter().enumerate() {
        save["stock"][first_index + offset]["genome"]["selection"]["fin_variation"] =
            serde_json::json!({"tail_length": copies, "dorsal_tint": [0, 0]});
    }
    let changed_copy =
        serde_json::json!({"offset": 1, "locus": "tail_length", "side": "paternal", "before": 8, "after": 0});
    save["broods"][brood]["birth_variations"] = serde_json::json!([
        changed_copy,
        {"offset": 2, "locus": "tail_length", "side": "maternal", "before": 0, "after": 8},
    ]);
    session.book = serde_json::from_value(save.clone()).unwrap();
    assert!(session.book.valid());
    session.tab = Tab::Journal;
    session.shown_brood = Some(parents);
    session.focus = Some(parent);
    let origin = session.location();

    with_language(Language::English, || {
        let [retained, changed, two_copies, other] =
            [first, first + 1, first + 2, first + 3].map(|id| session.book.name(id));
        let ctx = egui::Context::default();
        ctx.style_mut(|style| style.animation_time = 0.);
        let frame = |session: &mut LineSession| inspector_frame(&ctx, session, vec![]);
        let position = text_position;
        let click = |session: &mut LineSession, label| click_inspector_label(&ctx, session, label);

        let _ = frame(&mut session);
        click(&mut session, "Transmission to offspring");
        let summary = frame(&mut session);
        assert!(position(&summary, "Inherited · 3 of 4").is_some());
        assert!(position(&summary, &retained).is_none());
        click(&mut session, "Who inherited it");

        let recipients = frame(&mut session);
        let heading = format!(
            "Family “{}” · brood #{}",
            session.book.family().display_name(),
            brood + 1
        );
        let retained_y = position(&recipients, &retained).unwrap().y;
        let changed_y = position(&recipients, &changed).unwrap().y;
        assert!(position(&recipients, &heading).unwrap().y < retained_y && retained_y < changed_y);
        for (copies, name) in [(1, &retained), (0, &changed), (2, &two_copies)] {
            let value = format!("Current copies · {copies}");
            let label_y = position(&recipients, &value)
                .unwrap_or_else(|| panic!("missing {value}"))
                .y;
            let child_y = position(&recipients, name).unwrap().y;
            assert!((label_y - child_y).abs() <= 2.);
        }
        assert!(position(&recipients, "The inherited copy changed").is_some());
        assert!(position(&recipients, &other).is_none());
        click(&mut session, &changed);
        assert_eq!(session.focus, Some(first + 1));

        session.select(first + 1);
        let selected_pair = session.book.family().pair;
        assert!(selected_pair.contains(&(first + 1)));
        let close = "Close inspection";
        let back = "Back to fish with change";
        let offspring = frame(&mut session);
        assert_eq!(
            position(&offspring, close).unwrap().y,
            position(&offspring, back).expect("missing return after selecting offspring").y
        );
        click(&mut session, back);
        assert!(session.location() == origin);
        assert_eq!(session.book.family().pair, selected_pair);
        let returned = frame(&mut session);
        assert!(position(&returned, &changed).is_some());
        assert!(position(&returned, back).is_none());

        click(&mut session, "Two copies only");
        let filtered = frame(&mut session);
        for label in [&retained, &changed, &other] {
            assert!(position(&filtered, label).is_none());
        }
        assert!(position(&filtered, &heading).is_some());
        assert!(position(&filtered, "Inherited · 3 of 4").is_some());
        click(&mut session, &two_copies);
        assert_eq!(session.focus, Some(first + 2));

        click(&mut session, "←");
        assert_eq!(session.focus, Some(first + 1));
        assert!(position(&frame(&mut session), back).is_none());
        click(&mut session, "→");
        assert_eq!(session.focus, Some(first + 2));
        assert!(position(&frame(&mut session), back).is_none());

        session.focus = Some(parent);
        click(&mut session, &two_copies);
        assert!(position(&frame(&mut session), back).is_some());
        click(&mut session, close);
        assert_eq!(session.focus, None);
        session.focus = Some(first + 2);
        assert!(position(&frame(&mut session), back).is_none());

        session.focus = Some(parent);
        save["stock"][first_index + 2]["genome"]["selection"]["fin_variation"]["tail_length"] =
            serde_json::json!([0, 8]);
        save["broods"][brood]["birth_variations"] = serde_json::json!([changed_copy]);
        session.book = serde_json::from_value(save).unwrap();
        assert!(session.book.valid());
        let filtered = frame(&mut session);
        let empty = "No recipients currently have two copies.";
        assert!(position(&filtered, empty).is_some());
        assert!(position(&filtered, &heading).is_none());
        click(&mut session, "Two copies only");
        let recipients = frame(&mut session);
        assert!(position(&recipients, empty).is_none());
        assert!(position(&recipients, &two_copies).is_some());
    });
}

#[test]
fn inspector_places_fsh_export_after_the_side_view_control() {
    let mut session = LineSession::load(None, false);
    let brood = session
        .book
        .cross_with_count(2, &mut StdRng::seed_from_u64(42))
        .unwrap();
    let id = session.book.broods[brood].first;
    let ctx = egui::Context::default();
    ctx.set_fonts(crate::game_fonts());

    with_language(Language::Russian, || {
        let output = ctx.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1000., 800.),
                )),
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| session.inspector(ui, id, 0.));
            },
        );
        let position = |label| {
            output
                .shapes
                .iter()
                .find_map(|item| match &item.shape {
                    egui::Shape::Text(text) if text.galley.text() == label => Some(text.pos),
                    _ => None,
                })
                .unwrap_or_else(|| panic!("expected control {label}"))
        };
        let side_view = position("Вид сбоку");
        let export = position("Экспорт рыбы (.fsh)");
        assert!(
            export.x > side_view.x && (export.y - side_view.y).abs() <= 1.,
            "{export:?} vs {side_view:?}"
        );
    });
}

#[test]
fn inspector_offers_fsh_export_for_designed_founders_only() {
    let mut session = LineSession::load(None, false);
    let standard = session.book.family().pair[0];
    let genome = session.book.fish(standard).unwrap().genome;
    let designed = session.book.create_founder("Editor fish", genome).unwrap();
    let standard_text = expanded_text(Language::Russian, |ui| session.inspector(ui, standard, 0.));
    assert!(standard_text.contains("Вид сбоку"));
    assert!(!standard_text.contains("Экспорт рыбы (.fsh)"));
    let designed_text = expanded_text(Language::Russian, |ui| session.inspector(ui, designed, 0.));
    assert!(designed_text.contains("Экспорт рыбы (.fsh)"));
}

#[test]
fn fsh_export_availability_distinguishes_designed_bred_and_culled_fish() {
    let mut session = LineSession::load(None, false);
    let standard = session.book.family().pair[0];
    let genome = session.book.fish(standard).unwrap().genome;
    let designed = session.book.create_founder("Editor fish", genome).unwrap();
    assert!(!session.book.can_export_fsh(standard));
    assert!(session.book.can_export_fsh(designed));

    let brood = session.book.cross_with_count(2, &mut StdRng::seed_from_u64(42)).unwrap();
    let fry = session.book.broods[brood].first;
    assert!(session.book.can_export_fsh(fry));
    session.book.set_marked(fry, true);
    session.book.cull_marked_fry(brood);
    assert!(!session.book.can_export_fsh(fry));
}

#[test]
fn the_founder_and_editor_menu_lists_video_strains_first_in_both_languages() {
    for (language, section, old, first, last) in [
        (
            Language::Russian,
            "По видео",
            "Коллекция линий",
            "Кобальтовый парус",
            "Зебра с янтарным спинным",
        ),
        (
            Language::English,
            "From the videos",
            "Strain collection",
            "Cobalt Sail",
            "Amber Dorsal Zebra",
        ),
    ] {
        let mut selected = Strain::Wild;
        let labels = expanded_text(language, |ui| strain_options(ui, &mut selected));
        let [section, first, last, old] =
            [section, first, last, old].map(|s| labels.find(s).unwrap());
        assert!(section < first && first < last && last < old);
        assert_eq!(selected, Strain::Wild);
    }
}

#[test]
fn raspberry_tip_counts_the_selected_brood_after_switching_pair_and_family() {
    let mut session = LineSession::load(None, false);
    session.book.open_study(Study::RedSpots);
    let mut rng = StdRng::seed_from_u64(841);
    let first = session.book.cross_with_count(18, &mut rng).unwrap();
    let daughter = session.book.broods[first]
        .ids()
        .find(|&id| session.book.fish(id).unwrap().sex == Sex::Dam)
        .unwrap();
    let wild = session
        .book
        .introduce(Origin::Stock(Strain::Wild), Sex::Sire);
    session.book.select(daughter).unwrap();
    session.book.select(wild).unwrap();
    let second = session.book.cross_with_count(42, &mut rng).unwrap();
    session.book.open_study(Study::Gulfstream);

    for index in [first, second] {
        let fish: Vec<_> = session.book.broods[index]
            .ids()
            .map(|id| session.book.fish(id).unwrap())
            .collect();
        let daughters = fish.iter().filter(|f| f.sex == Sex::Dam).count();
        let sons = fish.len() - daughters;
        // The F1 sire gives X to each daughter. Only the F2 dam has the factor,
        // so F2 carriers and spotted sons are identifiable by their maternal X.
        let (carriers, spotted) = if index == first {
            (daughters, 0)
        } else {
            let inherited = |sex| {
                fish.iter()
                    .filter(|f| f.sex == sex && f.genome.genotype().malinka[0])
                    .count()
            };
            (inherited(Sex::Dam), inherited(Sex::Sire))
        };
        if index == second {
            assert!(carriers > 0 && carriers < daughters && spotted > 0 && spotted < sons);
        }
        for (language, daughters_line, sons_line) in [
            (
                Language::Russian,
                format!("Дочери с X-фактором малинки — {carriers} из {daughters}"),
                format!("Сыновья с малиновыми точками на хвосте — {spotted} из {sons}"),
            ),
            (
                Language::English,
                format!("Daughters with the raspberry factor on X — {carriers} of {daughters}"),
                format!("Sons with visible raspberry spots on their tails — {spotted} of {sons}"),
            ),
        ] {
            let text = expanded_text(language, |ui| session.litter(ui, index, 0.));
            assert!(text.contains(&daughters_line), "missing {daughters_line}");
            assert!(text.contains(&sons_line), "missing {sons_line}");
        }
    }
}

#[test]
fn a_single_fry_brood_with_no_raspberry_factor_does_not_offer_a_daughter_to_keep() {
    let mut session = LineSession::load(None, false);
    session.book.open_study(Study::RedSpots);
    let wild = session
        .book
        .introduce(Origin::Stock(Strain::Wild), Sex::Sire);
    session.book.select(wild).unwrap();
    let index = session
        .book
        .cross_with_count(1, &mut StdRng::seed_from_u64(55))
        .unwrap();
    for (language, empty, next_step) in [
        (
            Language::Russian,
            "рыб этого пола в выводке нет",
            "подберите самца с малиновыми точками",
        ),
        (
            Language::English,
            "no fish of this sex in the brood",
            "choose a male with raspberry spots",
        ),
    ] {
        let text = expanded_text(language, |ui| session.litter(ui, index, 0.));
        assert!(text.contains(empty) && text.contains(next_step));
    }
}

#[test]
fn dorsal_spot_tip_distinguishes_visible_and_masked_spots_from_an_absent_y_factor() {
    let mut session = LineSession::load(None, false);
    session.book.open_study(Study::DorsalSpot);
    let mut father = GenotypeSpec::from_strain(Strain::Maculatus, Sex::Sire);
    father.blond = [true; 2];
    let id = session
        .book
        .create_founder("mac", father.build().unwrap())
        .unwrap();
    session.book.select(id).unwrap();
    let mut rng = StdRng::seed_from_u64(48);
    let hidden_brood = session.book.cross_with_count(20, &mut rng).unwrap();
    let wild_dam = session
        .book
        .introduce(Origin::Stock(Strain::Wild), Sex::Dam);
    session.book.select(wild_dam).unwrap();
    let spotted_brood = session.book.cross_with_count(20, &mut rng).unwrap();
    let wild_sire = session
        .book
        .introduce(Origin::Stock(Strain::Wild), Sex::Sire);
    session.book.select(wild_sire).unwrap();
    let clear_brood = session.book.cross_with_count(20, &mut rng).unwrap();

    for index in [hidden_brood, spotted_brood, clear_brood] {
        let sons = session.book.broods[index]
            .ids()
            .filter(|&id| session.book.fish(id).unwrap().sex == Sex::Sire)
            .count();
        assert!(sons > 0 && sons < 20);
        let inherited = if index == clear_brood { 0 } else { sons };
        let visible = if index == spotted_brood { sons } else { 0 };
        let hidden = if index == hidden_brood { sons } else { 0 };
        for (language, y_factor, spot, masked) in [
            (
                Language::Russian,
                format!("Сыновья с Y-фактором maculatus — {inherited} из {sons}"),
                format!("с видимым пятном — {visible}"),
                format!("со скрытым из-за фона b/b — {hidden}"),
            ),
            (
                Language::English,
                format!("Sons with the maculatus factor on Y — {inherited} of {sons}"),
                format!("Visible spot — {visible}"),
                format!("Spot masked by b/b — {hidden}"),
            ),
        ] {
            let text = expanded_text(language, |ui| session.litter(ui, index, 0.));
            for expected in [y_factor, spot, masked] {
                assert!(text.contains(&expected), "missing {expected}");
            }
        }
    }
}

#[test]
fn var_tip_reports_visible_tails_separately_for_daughters_and_sons() {
    let mut session = LineSession::load(None, false);
    session.book.open_study(Study::VarTail);
    let dam = session
        .book
        .introduce(Origin::Stock(Strain::Wild), Sex::Dam);
    session.book.select(dam).unwrap();
    let mut father = GenotypeSpec::from_strain(Strain::Wild, Sex::Sire);
    father.var = [false, true];
    let id = session
        .book
        .create_founder("Var", father.build().unwrap())
        .unwrap();
    session.book.select(id).unwrap();
    let index = session
        .book
        .cross_with_count(30, &mut StdRng::seed_from_u64(81))
        .unwrap();
    let fish: Vec<_> = session.book.broods[index]
        .ids()
        .map(|id| session.book.fish(id).unwrap())
        .collect();
    for sex in [Sex::Dam, Sex::Sire] {
        let total = fish.iter().filter(|f| f.sex == sex).count();
        assert!(total > 0);
        // Only the sire has Var in this cross.
        let patterned = fish
            .iter()
            .filter(|f| f.sex == sex && f.genome.genotype().var[1])
            .count();
        for (language, expected) in [
            (
                Language::Russian,
                format!(
                    "{} с пёстрым хвостом — {patterned} из {total}",
                    if sex == Sex::Dam {
                        "Дочери"
                    } else {
                        "Сыновья"
                    }
                ),
            ),
            (
                Language::English,
                format!(
                    "{} with variegated tails — {patterned} of {total}",
                    if sex == Sex::Dam { "Daughters" } else { "Sons" }
                ),
            ),
        ] {
            let text = expanded_text(language, |ui| session.litter(ui, index, 0.));
            assert!(text.contains(&expected), "missing {expected}");
        }
    }
}

#[test]
fn ordinary_tip_reads_blond_counts_and_the_recorded_paternity() {
    let mut session = LineSession::load(None, false);
    let mut rng = StdRng::seed_from_u64(203);
    let clear = session.book.cross_with_count(7, &mut rng).unwrap();
    let sire = session
        .book
        .introduce(Origin::Stock(Strain::Blond), Sex::Sire);
    session.book.select(sire).unwrap();
    let carriers = session.book.cross_with_count(11, &mut rng).unwrap();
    let dam = session
        .book
        .introduce(Origin::Stock(Strain::Blond), Sex::Dam);
    session.book.select(dam).unwrap();
    let blond = session.book.cross_with_count(5, &mut rng).unwrap();
    session.book.open_study(Study::Colombia);
    let unknown = session.book.cross_with_count(3, &mut rng).unwrap();
    let candidate = session
        .book
        .introduce(Origin::Stock(Strain::Blond), Sex::Sire);
    session.book.set_group(candidate).unwrap();
    let group = session.book.cross_with_count(1, &mut rng).unwrap();

    for (language, known, unrecorded, possible) in [
        (
            Language::Russian,
            "прогнозом для родителей этого выводка",
            "генотип отца неизвестен",
            "для каждого из двух возможных отцов",
        ),
        (
            Language::English,
            "prediction for this brood’s parents",
            "father’s genotype is unknown",
            "for each of the two possible fathers",
        ),
    ] {
        for (index, counts, note) in [
            (clear, [7, 0, 0], known),
            (carriers, [0, 11, 0], known),
            (blond, [0, 0, 5], known),
            (unknown, [3, 0, 0], unrecorded),
        ] {
            let text = expanded_text(language, |ui| session.litter(ui, index, 0.));
            for (symbol, n) in ["+/+", "+/b", "b/b"].into_iter().zip(counts) {
                let expected = format!("({symbol}) — {n}");
                assert!(text.contains(&expected), "missing {expected}");
            }
            assert!(text.contains(note), "missing {note}");
        }
        let text = expanded_text(language, |ui| session.litter(ui, group, 0.));
        assert!(text.contains(possible), "missing {possible}");
    }
}

#[test]
fn inspector_explains_raspberry_copies_and_blond_inheritance_for_the_displayed_fish() {
    let mut session = LineSession::load(None, false);
    for (sex, malinka, blond, ru, en, blond_copies) in [
        (
            Sex::Dam,
            [false, true],
            [false, true],
            "одной из двух X",
            "one of her two X",
            1,
        ),
        (
            Sex::Dam,
            [true, true],
            [true, true],
            "обеих X",
            "both of her X",
            2,
        ),
        (
            Sex::Sire,
            [true, false],
            [false, false],
            "каждой дочери",
            "every daughter",
            0,
        ),
    ] {
        let mut genes = GenotypeSpec::from_strain(Strain::Wild, sex);
        genes.malinka = malinka;
        genes.blond = blond;
        let id = session
            .book
            .create_founder("test", genes.build().unwrap())
            .unwrap();
        for (language, inheritance) in [(Language::Russian, ru), (Language::English, en)] {
            let text = expanded_text(language, |ui| session.inspector(ui, id, 0.));
            assert!(text.contains(inheritance), "missing {inheritance}");
            let blond_reading =
                with_language(language, || crate::help::blond_inheritance(blond_copies));
            assert!(
                text.lines().any(|line| line == blond_reading),
                "missing {blond_reading}"
            );
        }
    }
}
