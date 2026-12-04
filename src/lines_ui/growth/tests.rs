use super::*;
use egui::{Event, FullOutput, PointerButton, Pos2, RawInput, Rect};
use guppy_garden::localization::{Language, with_language};
use rand::{SeedableRng, rngs::StdRng};

fn frame(ctx: &egui::Context, session: &mut LineSession, events: Vec<Event>) -> FullOutput {
    frame_at(ctx, session, events, 0.)
}

fn frame_at(
    ctx: &egui::Context,
    session: &mut LineSession,
    events: Vec<Event>,
    time: f32,
) -> FullOutput {
    ctx.run(
        RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(980., 1280.))),
            events,
            ..Default::default()
        },
        |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                if session.brood_aquarium_open() {
                    session.show_brood_aquarium(ui, time, &mut Default::default());
                } else {
                    session.contents(ui, time);
                }
            });
        },
    )
}

#[test]
fn brood_growth_screensaver_reads_the_current_broods_own_age_after_every_switch() {
    let mut session = LineSession::load(None, false);
    let mut rng = StdRng::seed_from_u64(73);
    for _ in 0..3 {
        session.book.cross_with_count(4, &mut rng).unwrap();
    }
    session.tab = Tab::Brood;
    session.shown_brood = Some(2);
    session.screensaver.brood_seconds = 4;
    session.growth_views.view_mut(2).age = BroodAge::NEWBORN;
    session.growth_views.view_mut(0).age = BroodAge::JUVENILE;
    let ctx = egui::Context::default();
    with_language(Language::English, || {
        click(&ctx, &mut session, "Fullscreen aquarium");
        assert!(labels(&ctx, &mut session).iter().any(|s| s == "Newborns"));
        click(&ctx, &mut session, "Screensaver");
        click(&ctx, &mut session, "Start screensaver");
        for (time, expected) in [
            (0.6, "Newborns"),
            (1.3, "Juveniles · week 6"),
            (4., "Juveniles · week 6"),
            (4.6, "Juveniles · week 6"),
            (5.3, "Adults"),
            (8., "Adults"),
            (8.6, "Adults"),
            (9.3, "Newborns"),
        ] {
            let out = frame_at(
                &ctx,
                &mut session,
                vec![Event::PointerMoved(egui::pos2(38., 18.))],
                time,
            );
            assert!(
                out.shapes.iter().any(|s| matches!(&s.shape,
                egui::Shape::Text(t) if t.galley.text() == expected)),
                "at {time}: {expected}"
            );
        }
    });
}

fn click(ctx: &egui::Context, session: &mut LineSession, label: &str) {
    let point = frame(ctx, session, vec![])
        .shapes
        .iter()
        .find_map(|entry| match &entry.shape {
            egui::Shape::Text(text) if text.galley.text() == label => {
                Some(text.pos + text.galley.size() * 0.5)
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("missing control {label}"));
    click_point(ctx, session, point);
}

fn click_point(ctx: &egui::Context, session: &mut LineSession, point: Pos2) {
    for pressed in [true, false] {
        frame(
            ctx,
            session,
            vec![
                Event::PointerMoved(point),
                Event::PointerButton {
                    pos: point,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                },
            ],
        );
    }
}

fn labels(ctx: &egui::Context, session: &mut LineSession) -> Vec<String> {
    frame(ctx, session, vec![])
        .shapes
        .into_iter()
        .filter_map(|entry| match entry.shape {
            egui::Shape::Text(text) => Some(text.galley.text().to_owned()),
            _ => None,
        })
        .collect()
}

#[test]
fn brood_growth_keeps_identity_and_marks_from_legacy_brood_to_adult_selection() {
    let dir = tempfile::tempdir().unwrap();
    let slot = dir.path().join("lines.json");
    let mut room = BreedingRoom::default();
    let mut rng = StdRng::seed_from_u64(40);
    let index = room.cross_with_count(6, &mut rng).unwrap();
    let next = room.cross_with_count(6, &mut rng).unwrap();
    let id = room.broods[index].ids().next().unwrap();
    let fish = room.fish(id).unwrap();
    let pair = room.family().pair;
    storage::save_lines(&slot, &room, Default::default()).unwrap();
    let original = std::fs::read_to_string(&slot).unwrap();
    assert!(!original.contains("\"marked\""));
    let mut session = LineSession::load(Some(slot.clone()), true);
    session.tab = Tab::Brood;
    session.shown_brood = Some(index);
    let ctx = egui::Context::default();
    with_language(Language::English, || {
        let name = session.book.name(id);
        click(&ctx, &mut session, "Newborns");
        assert_eq!(session.growth_views.age(index), BroodAge::NEWBORN);
        assert_eq!(session.growth_views.age(next), BroodAge::ADULT);
        let newborn = labels(&ctx, &mut session);
        assert!(newborn.iter().any(|s| s == "Sex not yet visible"));
        assert!(!newborn.iter().any(|s| s == "Keep in pair"));
        click(&ctx, &mut session, &name);
        assert_eq!(session.focus, Some(id));
        assert!(
            labels(&ctx, &mut session)
                .iter()
                .any(|s| s == "Anal fin · side detail")
        );
        assert_eq!(std::fs::read_to_string(&slot).unwrap(), original);
        click(&ctx, &mut session, "Mark");
        let slider = frame(&ctx, &mut session, vec![])
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                egui::Shape::Text(t) if t.galley.text() == "Brood age" => {
                    let spacing = &ctx.style().spacing;
                    Some(
                        t.pos
                            + vec2(
                                t.galley.size().x
                                    + spacing.item_spacing.x
                                    + spacing.slider_width * 0.76,
                                t.galley.size().y * 0.5,
                            ),
                    )
                }
                _ => None,
            })
            .unwrap();
        click_point(&ctx, &mut session, slider);
        assert!((8..=10).contains(&session.growth_views.age(index).week()));
        click(&ctx, &mut session, "Juveniles");
        assert_eq!(session.growth_views.age(index), BroodAge::JUVENILE);
        click(&ctx, &mut session, "Close inspection");
        click(&ctx, &mut session, "Marked only · 1");
        let visible = labels(&ctx, &mut session);
        assert_eq!(
            visible.iter().filter(|s| s.starts_with("Guppy #")).count(),
            1
        );
        assert!(visible.contains(&name));
        click(&ctx, &mut session, "Fullscreen aquarium");
        assert!(session.brood_aquarium_open());
        assert!(
            labels(&ctx, &mut session)
                .iter()
                .any(|s| s == "Juveniles · week 6")
        );
        session.close_brood_aquarium();
        assert_eq!(session.book.family().pair, pair);
        assert_eq!(session.book.fish(id).unwrap().genome, fish.genome);
    });
    let mut reopened = LineSession::load(Some(slot), true);
    reopened.tab = Tab::Brood;
    reopened.shown_brood = Some(index);
    let recorded = reopened.book.fish(id).unwrap();
    assert!(recorded.marked && !recorded.kept);
    assert_eq!(recorded.genome, fish.genome);
    assert_eq!(recorded.birth, Birth::Litter(index));
    assert_eq!(reopened.growth_views.age(index), BroodAge::ADULT);
    with_language(Language::Russian, || {
        let name = reopened.book.name(id);
        click(&ctx, &mut reopened, &name);
        click(&ctx, &mut reopened, "Молодь");
        click(&ctx, &mut reopened, "Взрослые");
        click(&ctx, &mut reopened, "Оставить в пару");
        assert_eq!(reopened.book.family().pair[fish.sex.slot()], id);
        assert!(reopened.book.valid());
    });
}
