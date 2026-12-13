use super::*;
use egui::{Event, FullOutput, PointerButton, Pos2, RawInput, Rect, TextureId};
use rand::{SeedableRng, rngs::StdRng};

struct BroodScreen {
    ctx: egui::Context,
    session: LineSession,
    history: crate::navigation::History,
    viewport: Rect,
}

impl BroodScreen {
    fn new() -> Self {
        let mut session = LineSession::load(None, false);
        let mut rng = StdRng::seed_from_u64(117);
        let brood = session.book.cross_with_count(6, &mut rng).unwrap();
        session.open_brood_aquarium(brood, 0.);
        session.brood_aquarium.as_mut().unwrap().backdrop =
            aquarium::BackdropTransition::new(aquarium::Backdrop::FIRST);
        let ctx = egui::Context::default();
        ctx.set_fonts(crate::game_fonts());
        Self {
            ctx,
            session,
            history: Default::default(),
            viewport: Rect::from_min_size(Pos2::ZERO, vec2(1366., 768.)),
        }
    }

    fn frame(&mut self, time: f32, events: Vec<Event>) -> FullOutput {
        self.ctx.run(
            RawInput {
                screen_rect: Some(self.viewport),
                time: Some(f64::from(time)),
                events,
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default()
                    .frame(egui::Frame::NONE)
                    .show(ctx, |ui| {
                        assert_eq!(ui.available_rect_before_wrap(), self.viewport);
                        self.session
                            .show_brood_aquarium(ui, time, &mut self.history);
                    });
            },
        )
    }

    fn background(&self, frame: &FullOutput) -> (TextureId, [usize; 2]) {
        let manager = self.ctx.tex_manager();
        let textures = manager.read();
        frame
            .shapes
            .iter()
            .find_map(|entry| {
                let egui::Shape::Mesh(mesh) = &entry.shape else {
                    return None;
                };
                if entry.clip_rect != self.viewport
                    || !mesh.calc_bounds().contains_rect(self.viewport.shrink(1.))
                {
                    return None;
                }
                let texture = textures.meta(mesh.texture_id)?;
                Some((mesh.texture_id, texture.size))
            })
            .expect("a background mesh should cover the full aquarium")
    }

    fn hold_next_background(&self) -> impl FnOnce() + use<> {
        aquarium::hold_test_variant(&self.ctx, aquarium::Backdrop::FIRST.next(), self.viewport)
    }
}

#[test]
fn backdrop_arrow_keeps_the_previous_fullscreen_texture_until_the_new_jpeg_is_ready() {
    let mut screen = BroodScreen::new();
    let initial = screen.frame(0., vec![]);
    let previous = screen.background(&initial);
    assert_eq!(previous.1, [1366, 768]);
    let finish_loading = screen.hold_next_background();

    // History has its own arrows above the backdrop picker.
    let next = initial
        .shapes
        .iter()
        .filter_map(|entry| match &entry.shape {
            egui::Shape::Text(text) if text.galley.text() == "→" => {
                Some(text.pos + text.galley.size() * 0.5)
            }
            _ => None,
        })
        .max_by(|a, b| a.y.total_cmp(&b.y))
        .expect("next backdrop button");
    for (time, pressed) in [(0.01, true), (0.02, false)] {
        let frame = screen.frame(
            time,
            vec![
                Event::PointerMoved(next),
                Event::PointerButton {
                    pos: next,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                },
            ],
        );
        assert_eq!(screen.background(&frame), previous);
    }
    for time in [0.03, 0.1, 0.5] {
        let frame = screen.frame(time, vec![]);
        assert_eq!(
            screen.background(&frame),
            previous,
            "the clicked backdrop is still loading at {time}s",
        );
    }

    finish_loading();
    let fade_out = screen.frame(0.6, vec![]);
    assert_eq!(screen.background(&fade_out), previous);
    let fade_in = screen.frame(0.96, vec![]);
    let current = screen.background(&fade_in);
    assert_eq!(current.1, [1366, 768]);
    assert_ne!(current.0, previous.0);
}

#[test]
fn screensaver_keeps_the_previous_fullscreen_texture_until_the_new_jpeg_is_ready() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let mut screen = BroodScreen::new();
    let finish_loading = screen.hold_next_background();
    screen.session.brood_aquarium.as_mut().unwrap().start(
        &screen.session.book,
        ScreensaverSettings {
            background_seconds: 1,
            ..Default::default()
        },
        0.,
    );
    let initial = screen.frame(0., vec![]);
    let previous = screen.background(&initial);
    assert_eq!(previous.1, [1366, 768]);

    assert!(
        initial.shapes.iter().any(|entry| {
            matches!(&entry.shape, egui::Shape::Text(text) if text.galley.text() == "Фон №1")
        }),
        "the picker should name the visible backdrop during automatic preloading"
    );

    for time in [1., 1.1, 1.5] {
        let frame = screen.frame(time, vec![]);
        assert_eq!(
            screen.background(&frame),
            previous,
            "the scheduled backdrop is still loading at {time}s",
        );
    }

    finish_loading();
    let fade_out = screen.frame(1.6, vec![]);
    assert_eq!(screen.background(&fade_out), previous);
    let fade_in = screen.frame(1.95, vec![]);
    let current = screen.background(&fade_in);
    assert_eq!(current.1, [1366, 768]);
    assert_ne!(current.0, previous.0);
}
