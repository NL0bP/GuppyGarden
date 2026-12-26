use super::*;
use egui::{Context, Event, FullOutput, Pos2, Rect, Shape};
use guppy_garden::{breeding_room::FishFile, localization::with_language};

fn frame(
    ctx: &Context,
    session: &mut LineSession,
    size: egui::Vec2,
    events: Vec<Event>,
) -> FullOutput {
    with_language(Language::Russian, || {
        ctx.run(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                events,
                ..Default::default()
            },
            |ctx| {
                crate::app::set_line_fish_mode(ctx, true);
                egui::CentralPanel::default().show(ctx, |ui| session.show(ui, 0.));
            },
        )
    })
}

fn point(out: &FullOutput, label: &str) -> Pos2 {
    let mut visible = Vec::new();
    for s in &out.shapes {
        if let Shape::Text(t) = &s.shape {
            let p = t.pos + t.galley.size() * 0.5;
            if s.clip_rect.contains(p) {
                visible.push(t.galley.text());
                if t.galley.text() == label {
                    return p;
                }
            }
        }
    }
    panic!("Missing {label:?} in {visible:?}");
}

fn open(sex: Sex) -> (Context, LineSession) {
    let ctx = Context::default();
    ctx.set_fonts(crate::game_fonts());
    crate::app::set_line_fish_mode(&ctx, true);
    let mut session = LineSession::load(None, false);
    session.open_tab(Tab::Guide);
    session.model = Some(Box::new(AtlasEditor::new(
        &session.catalogue,
        Strain::BackgroundGrey,
        sex,
    )));
    session.model.as_mut().unwrap().initial_photo = false;
    (ctx, session)
}

fn photo_center(controls: &FullOutput, size: egui::Vec2) -> Pos2 {
    let center = controls
        .shapes
        .iter()
        .find_map(|s| match &s.shape {
            Shape::Mesh(m)
                if m.vertices.len() == 4
                    && m.calc_bounds().center().x > size.x * 0.6
                    && m.calc_bounds().height() > 70. =>
            {
                Some(m.calc_bounds().center())
            }
            _ => None,
        })
        .unwrap();
    center
}

fn click(ctx: &Context, session: &mut LineSession, size: egui::Vec2, p: Pos2) {
    for pressed in [true, false] {
        frame(
            ctx,
            session,
            size,
            vec![
                Event::PointerMoved(p),
                Event::PointerButton {
                    pos: p,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                },
            ],
        );
    }
}

#[test]
#[cfg(not(target_arch = "wasm32"))]
fn atlas_editor_opens_current_reference_and_persists_only_one_model() {
    let dir = tempfile::tempdir().unwrap();
    let slot = dir.path().join("lines.json");
    let load = || {
        let mut session = LineSession::load(Some(slot.clone()), true);
        session.open_start_page();
        session
    };
    let ctx = Context::default();
    ctx.set_fonts(crate::game_fonts());
    let size = vec2(1366., 768.);
    let press = |session: &mut LineSession, label: &str| {
        let p = point(&frame(&ctx, session, size, vec![]), label);
        click(&ctx, session, size, p);
    };
    let mut session = load();
    let (strain, sex) = session.guide.edit_target().unwrap();
    let original = session.catalogue.spec(strain, sex);
    let nursery = serde_json::to_vec(&session.book).unwrap();
    frame(&ctx, &mut session, size, vec![]);
    press(&mut session, "Редактировать модель");
    frame(&ctx, &mut session, size, vec![]);
    let editor = session.model.as_mut().unwrap();
    assert_eq!(editor.target(), (strain, sex));
    assert!(editor.studio.photo.is_some());
    editor
        .spec
        .set_region_color(ColorRegion::Tail, [23, 222, 119]);
    let draft = editor.spec;
    press(&mut session, "К атласу");
    press(&mut session, "Остаться");
    press(&mut session, "Сохранить модель");
    assert_eq!(serde_json::to_vec(&session.book).unwrap(), nursery);
    assert!(!slot.exists());
    assert!(dir.path().join("atlas-models.json").is_file());
    drop(session);
    let mut session = load();
    assert_eq!(session.catalogue.spec(strain, sex), draft);
    assert!(session.catalogue.models.get(strain, Sex::Dam).is_none());
    session.catalogue.enter(|| {
        assert_eq!(
            crate::atlas_models::stock(strain, sex),
            draft.build().unwrap().appearance(sex)
        );
    });
    frame(&ctx, &mut session, size, vec![]);
    press(&mut session, "Редактировать модель");
    press(&mut session, "Исходная модель");
    press(&mut session, "Сохранить модель");
    press(&mut session, "К атласу");
    assert!(session.model.is_none());
    assert_eq!(session.guide.edit_target(), Some((strain, sex)));
    assert_eq!(load().catalogue.spec(strain, sex), original);
}

#[test]
fn studio_fits_real_profiles_and_retains_rendered_genome_after_export() {
    for sex in [Sex::Dam, Sex::Sire] {
        let (ctx, mut session) = open(sex);
        let size = vec2(1366., 768.);
        let nursery = serde_json::to_vec(&session.book).unwrap();
        let original = session.model.as_ref().unwrap().spec;
        let press = |session: &mut LineSession, label: &str| {
            let p = point(&frame(&ctx, session, size, vec![]), label);
            click(&ctx, session, size, p);
        };
        session.model.as_mut().unwrap().studio.photo = Some(Photo::new(&ctx, photo::example(sex), &original));
        assert_eq!(session.model.as_ref().unwrap().spec, original);
        press(&mut session, "Взять пропорции");
        assert_ne!(session.model.as_ref().unwrap().spec, original);
        let fitted = session.model.as_ref().unwrap().spec;
        press(&mut session, "Взять цвета");
        let draft = session.model.as_ref().unwrap().spec;
        let genome = draft.build().unwrap();
        let look = genome.appearance(sex);
        for region in [ColorRegion::Tail, ColorRegion::Dorsal] {
            let [r, g, b] = look.region_color(region);
            assert!(r > 100 && r > g && r > b, "{sex:?} {region:?}: {r} {g} {b}");
        }
        let [mouth,joint,..] = super::super::silhouette::detect(&photo::example(sex)).unwrap();
        let anchors = [mouth,joint].map(Pos2::from);
        let preview = fish_art::studio_portrait(sex, look, anchors);
        press(&mut session, "Отменить");
        assert_eq!(session.model.as_ref().unwrap().spec, fitted);
        press(&mut session, "Повторить");
        assert_eq!(session.model.as_ref().unwrap().spec, draft);
        press(&mut session, "Сохранить модель");
        assert!(session.tab == Tab::Guide);
        assert_eq!(
            session.catalogue.models.get(Strain::BackgroundGrey, sex),
            Some(draft)
        );
        assert_eq!(serde_json::to_vec(&session.book).unwrap(), nursery);
        press(&mut session, "К атласу");
        assert!(session.model.is_none());
        session.add(Origin::Stock(Strain::BackgroundGrey), sex);
        let id = session.book.family().pair[sex.slot()];
        let bytes = session.book.export_fsh(id).unwrap().encode().unwrap();
        let FishFile::Fsh(file) = FishFile::decode(&bytes).unwrap() else {
            panic!()
        };
        assert_eq!(file.genome(), genome);
        assert_eq!(session.book.fish(id).unwrap().look(), look);
        let mut nursery = guppy_garden::breeding_room::BreedingRoom::default();
        let imported = nursery.import_fsh(&file).unwrap();
        let imported_look = nursery.fish(imported).unwrap().look();
        assert_eq!(fish_art::studio_portrait(sex, imported_look, anchors), preview);
        if let Some(dir) = std::env::var_os("GUPPY_VOLUME_AUDIT_DIR") {
            std::fs::write(
                std::path::PathBuf::from(dir).join(format!("studio-{sex:?}.fsh")),
                bytes,
            )
            .unwrap();
        }
    }
}

#[test]
fn cobalt_outline_uses_the_photograph_even_with_a_saved_tail() {
    let (ctx, mut session) = open(Sex::Sire);
    let size = vec2(1907., 910.);
    let mut editor = AtlasEditor::new(&session.catalogue, Strain::CobaltSail, Sex::Sire);
    editor.initial_photo = false;
    editor.spec.set_fin_contour(4, Some([[0, 0], [-1450, 800], [-1720, 0], [-1450, -800]]));
    editor.spec.set_fin_ray(4, 4, Some([[0, 0], [-3500, 0]]));
    editor.spec.set_adult_measure(M::Peduncle, 1400);
    let saved = editor.spec;
    session.model = Some(Box::new(editor));
    let press = |session: &mut LineSession, label: &str| {
        let p = point(&frame(&ctx, session, size, vec![]), label);
        click(&ctx, session, size, p);
    };
    press(&mut session, "Образец");
    press(&mut session, "Контур");
    let out = frame(&ctx, &mut session, size, vec![]);
    let rect = out.shapes.iter().find_map(|s| match &s.shape {
        Shape::Mesh(m) if m.vertices.len() == 4 && m.calc_bounds().center().x > size.x * 0.6
            && m.calc_bounds().height() > 100. => Some(m.calc_bounds()),
        _ => None,
    }).unwrap();
    let points: Vec<_> = out.shapes.iter().filter_map(|s| match &s.shape {
        Shape::Circle(c) if c.stroke.width == 2. && s.clip_rect.contains(rect.center()) => {
            assert!(rect.contains(c.center));
            Some((c.center - rect.min) * (404. / rect.width()))
        }
        _ => None,
    }).collect();
    assert_eq!(points.len(), 28);
    for (id, x, y) in [(0, 337., 127.), (1, 161., 120.), (4, 108., 20.),
                       (5, 135., 189.), (8, 57., 106.), (9, 188., 22.)] {
        assert!((points[id] - vec2(x, y)).length() < 1., "{id}: {:?}", points[id]);
    }
    assert_eq!(session.model.as_ref().unwrap().spec, saved);
    press(&mut session, "Образец");
    press(&mut session, "Контур");
    press(&mut session, "Взять пропорции");
    let fitted = session.model.as_ref().unwrap().spec;
    let look = fitted.build().unwrap().appearance(Sex::Sire);
    assert_eq!(look.fin_ray(4, 4), None);
    let axis = points[0] - points[1];
    for (index, ids) in [(4, [1, 4, 8, 5]), (3, [6, 7, 9, 10])] {
        let fin = fish_art::fin_landmarks(&look, index).unwrap();
        for (p, id) in fin.into_iter().zip(ids) {
            assert!((points[1] + axis * p.x + axis.rot90() * p.y - points[id]).length() < 0.2);
        }
    }
    press(&mut session, "Отменить");
    assert_eq!(session.model.as_ref().unwrap().spec, saved);
}

#[test]
fn studio_samples_a_spot_without_repainting_the_body() {
    let (ctx, mut session) = open(Sex::Sire);
    let size = vec2(1280., 720.);
    let photo = Photo::new(
        &ctx,
        image::RgbImage::from_pixel(120, 60, image::Rgb([13, 228, 190])),
        &session.model.as_ref().unwrap().spec,
    );
    session.model.as_mut().unwrap().studio.photo = Some(photo);
    session.model.as_mut().unwrap().studio.panel = Panel::Body;
    let original = session.model.as_ref().unwrap().spec;
    let tabs = frame(&ctx, &mut session, size, vec![]);
    click(&ctx, &mut session, size, point(&tabs, "Пятна"));
    let controls = frame(&ctx, &mut session, size, vec![]);
    let center = photo_center(&controls, size);
    let preview = with_language(Language::Russian, || ctx.run(egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
        modifiers: egui::Modifiers::SHIFT,
        events: vec![Event::PointerMoved(center)],
        ..Default::default()
    }, |ctx| {
        crate::app::set_line_fish_mode(ctx, true);
        egui::CentralPanel::default().show(ctx, |ui| session.show(ui, 0.));
    }));
    point(&preview, "Новое пятно");
    point(&preview, "#0DE4BE");
    let editor = session.model.as_ref().unwrap();
    assert_eq!(editor.studio.photo.as_ref().unwrap().preview_colour, Some([13, 228, 190]));
    assert_eq!(editor.spec, original);
    assert!(editor.studio.undo.is_empty());
    assert!(ctx.data(|data| data.get_temp::<Vec<[u8; 3]>>(recent_colours_id())).is_none());
    frame(&ctx, &mut session, size, vec![]);
    assert_eq!(session.model.as_ref().unwrap().studio.photo.as_ref().unwrap().preview_colour, None);
    click(&ctx, &mut session, size, center);
    let mut expected = original;
    expected.set_spot(
        0,
        Some(DecorativeSpot {
            rgb: [13, 228, 190],
            ..new_spot()
        }),
    );
    assert_eq!(session.model.as_ref().unwrap().spec, expected);
    let controls = frame(&ctx, &mut session, size, vec![]);
    click(&ctx, &mut session, size, point(&controls, "Удалить пятно"));
    assert_eq!(session.model.as_ref().unwrap().spec, original);
}

#[test]
fn studio_keeps_photo_and_controls_in_the_viewport() {
    for size in [vec2(1080., 720.), vec2(1366., 768.), vec2(1920., 1080.)] {
        let (ctx, mut session) = open(Sex::Sire);
        session.model.as_mut().unwrap().studio.photo =
            Some(Photo::new(&ctx, photo::example(Sex::Sire), &session.model.as_ref().unwrap().spec));
        for (panel, label) in [
            (Panel::All, "Пятно на боку"),
            (Panel::Body, "Ширина головы, %"),
            (Panel::Fins, "Раскрытие брюшных, %"),
            (Panel::Colour, "Брюшные плавники"),
            (Panel::Pattern, "Пятно на боку"),
            (Panel::Spots, "Добавить пятно"),
        ] {
            if panel == Panel::All && size.x < 1200. {
                continue;
            }
            session.model.as_mut().unwrap().studio.panel = panel;
            let out = frame(&ctx, &mut session, size, vec![]);
            for control in ["Сохранить модель", "Взять пропорции", "Сверху", label]
            {
                let p = point(&out, control);
                assert!(p.x < size.x && p.y < size.y, "{control} {size:?} {p:?}");
            }
        }
    }
}

#[test]
fn atlas_ray_controls_isolate_rotate_and_undo_without_moving_the_base() {
    let (ctx, mut session) = open(Sex::Sire);
    let mut editor = AtlasEditor::new(&session.catalogue, Strain::CobaltSail, Sex::Sire);
    editor.initial_photo = false;
    // The All panel also has a Tail button for the colour sampler.
    editor.studio.panel = Panel::Body;
    let original = editor.spec;
    session.model = Some(Box::new(editor));
    let size = vec2(1366., 768.);
    let press = |session: &mut LineSession, label: &str| {
        let p = point(&frame(&ctx, session, size, vec![]), label);
        click(&ctx, session, size, p);
    };
    for label in ["Образец", "Контур", "Все точки", "Хвост", "Лучи", "Крупно", "Один луч"] {
        press(&mut session, label);
    }
    let endpoints = |out: &FullOutput, size: egui::Vec2| {
        let rings = out.shapes.iter().filter_map(|s| match &s.shape {
            Shape::Circle(c) if c.stroke.width == 2. && c.center.x > size.x * 0.5 => Some(c.center),
            _ => None,
        }).collect::<Vec<_>>();
        assert_eq!(rings.len(), 2);
        [rings[0], rings[1]]
    };
    for viewport in [vec2(1080., 720.), vec2(1920., 1080.), size] {
        let out = frame(&ctx, &mut session, viewport, vec![]);
        for label in ["Вписать", "Один луч", "Угол", "Сбросить луч", "Сохранить модель"] {
            let at = point(&out, label);
            assert!(Rect::from_min_size(Pos2::ZERO, viewport).contains(at));
        }
    }
    let before = frame(&ctx, &mut session, size, vec![]);
    let [base, tip] = endpoints(&before, size);
    let label = point(&before, "Угол");
    let start = before.shapes.iter().find_map(|s| match &s.shape {
        Shape::Text(t) if t.galley.text().ends_with('°') => {
            let p = t.pos + t.galley.size() * 0.5;
            (p.x > label.x && (p.y - label.y).abs() < 5.).then_some(p)
        }
        _ => None,
    }).unwrap();
    let pointer = |pos, pressed| Event::PointerButton {
        pos, button: egui::PointerButton::Primary, pressed, modifiers: Default::default(),
    };
    assert_eq!(session.model.as_ref().unwrap().spec, original);
    let stop = start + vec2(30., 0.);
    frame(&ctx, &mut session, size, vec![Event::PointerMoved(start), pointer(start, true)]);
    frame(&ctx, &mut session, size, vec![Event::PointerMoved(stop)]);
    frame(&ctx, &mut session, size, vec![pointer(stop, false)]);
    let after = frame(&ctx, &mut session, size, vec![]);
    let [fixed, rotated] = endpoints(&after, size);
    assert!(base.distance(fixed) < 1.);
    assert!(tip.distance(rotated) > 5.);
    assert!((base.distance(tip) - fixed.distance(rotated)).abs() < 1.);
    let edited = session.model.as_ref().unwrap().spec;
    assert_ne!(original, edited);
    press(&mut session, "Отменить");
    assert_eq!(session.model.as_ref().unwrap().spec, original);
    press(&mut session, "Повторить");
    assert_eq!(session.model.as_ref().unwrap().spec, edited);
    press(&mut session, "Вписать");
    assert_eq!(session.model.as_ref().unwrap().spec, edited);
}

#[test]
fn studio_edits_and_resets_individual_body_points_with_history() {
    let (ctx, mut session) = open(Sex::Dam);
    let original = session.model.as_ref().unwrap().spec;
    let look = original.build().unwrap().appearance(original.sex);
    let natural = crate::fish_art::body_landmarks(original.sex, look);
    let size = vec2(1080., 720.);
    let press = |session: &mut LineSession, label: &str| {
        let p = point(&frame(&ctx, session, size, vec![]), label);
        click(&ctx, session, size, p);
    };
    let photo = Photo::new(&ctx, photo::example(original.sex), &original);
    session.model.as_mut().unwrap().studio.photo = Some(photo);
    for label in ["Все точки", "Голова и тело"] {
        press(&mut session, label);
    }

    let out = frame(&ctx, &mut session, size, vec![]);
    let belly = out.shapes.iter().filter_map(|s| match &s.shape {
        Shape::Path(p) if p.closed && p.points.len() == 4 && p.stroke.width == 1.5 =>
            Some(Rect::from_points(&p.points).center()),
        _ => None,
    }).nth(13).unwrap();
    click(&ctx, &mut session, size, belly);
    point(&frame(&ctx, &mut session, size, vec![]), "Живот · 5");
    assert_eq!(session.model.as_ref().unwrap().spec, original);

    let enter_offset = |session: &mut LineSession, axis: &str, value: &str| {
        let out = frame(&ctx, session, size, vec![]);
        let label = point(&out, axis);
        let field = out.shapes.iter().filter_map(|s| match &s.shape {
            Shape::Text(t) if t.galley.text() == "0.0%" => {
                let p = t.pos + t.galley.size() * 0.5;
                (p.x > label.x && (p.y - label.y).abs() < 5.).then_some(p)
            }
            _ => None,
        }).min_by(|a, b| a.x.total_cmp(&b.x)).unwrap();
        click(&ctx, session, size, field);
        frame(&ctx, session, size, vec![Event::Text(value.to_owned())]);
        frame(&ctx, session, size, vec![Event::Key {
            key: egui::Key::Enter, physical_key: None, pressed: true, repeat: false,
            modifiers: Default::default(),
        }]);
    };
    let knots = |session: &LineSession| {
        let spec = &session.model.as_ref().unwrap().spec;
        spec.build().unwrap().appearance(spec.sex).body_contour
    };
    enter_offset(&mut session, "Y", "-3.4");
    let mut expected = natural;
    expected[1][4][1] -= 34;
    assert_eq!(knots(&session), Some(expected));

    press(&mut session, "Живот · 5");
    press(&mut session, "Спина · 5");
    enter_offset(&mut session, "X", "5.2");
    expected[0][4][0] += 52;
    assert_eq!(knots(&session), Some(expected));

    press(&mut session, "Сбросить точку");
    let mut partly_reset = expected;
    partly_reset[0][4] = natural[0][4];
    assert_eq!(knots(&session), Some(partly_reset));
    press(&mut session, "Отменить");
    assert_eq!(knots(&session), Some(expected));
    press(&mut session, "Повторить");
    assert_eq!(knots(&session), Some(partly_reset));

    press(&mut session, "Спина · 5");
    press(&mut session, "Живот · 5");
    press(&mut session, "Сбросить точку");
    assert_eq!(knots(&session), None);
}

#[test]
fn keyboard_history_restores_the_model_and_leaves_text_editing_alone() {
    let ctx = Context::default();
    let mut studio = Studio::default();
    let original = GenotypeSpec::from_strain(Strain::BackgroundGrey, Sex::Sire);
    let mut draft = original;
    draft.set_adult_measure(M::BodyDepth, 43);
    let edited = draft;
    studio.undo.push((original, None));
    let command = egui::Modifiers { ctrl: true, command: true, ..Default::default() };
    let mut text = String::from("43");
    let mut run = |key: Option<egui::Key>, shift, focus_text| {
        let modifiers = egui::Modifiers { shift, ..command };
        let _ = ctx.run(egui::RawInput {
            modifiers,
            events: key.map(|key| Event::Key {
                key, physical_key: None, pressed: true, repeat: false, modifiers,
            }).into_iter().collect(),
            ..Default::default()
        }, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let response = ui.text_edit_singleline(&mut text);
                if focus_text { response.request_focus(); }
                studio.history(ui, &mut draft);
            });
        });
        draft
    };
    run(None, false, false);
    assert_eq!(run(Some(egui::Key::Z), false, false), original);
    assert_eq!(run(Some(egui::Key::Y), false, false), edited);
    assert_eq!(run(Some(egui::Key::Z), false, false), original);
    assert_eq!(run(Some(egui::Key::Z), true, false), edited);
    run(None, false, true);
    assert_eq!(run(Some(egui::Key::Z), false, true), edited);
}

#[test]
fn comparing_saved_model_preserves_draft_and_history() {
    let (ctx, mut session) = open(Sex::Sire);
    let size = egui::vec2(1440., 900.);
    let editor = session.model.as_mut().unwrap();
    let saved = editor.spec;
    editor.spec.set_adult_measure(M::BodyDepth, 43);
    let draft = editor.spec;
    editor.studio.undo.push((saved, None));
    let out = frame(&ctx, &mut session, size, vec![]);
    let pos = point(&out, "Сравнить");
    let mut saved_scale = 0.;
    for pressed in [true, false] {
        frame(&ctx, &mut session, size, vec![
            Event::PointerMoved(pos),
            Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            },
        ]);
        let editor = session.model.as_ref().unwrap();
        assert_eq!(editor.studio.compare_saved, pressed);
        let appearance = |model: GenotypeSpec| model.build().unwrap().appearance(Sex::Sire);
        let (fish, scale) = editor.studio.portrait(
            Sex::Sire, appearance(draft), Some(appearance(saved)), size,
        );
        let expected = if pressed { saved } else { draft };
        assert_eq!(fish.dimension(M::BodyDepth), appearance(expected).dimension(M::BodyDepth));
        if pressed {
            saved_scale = scale;
        } else {
            assert_eq!(scale, saved_scale);
        }
        assert_eq!(editor.spec, draft);
        assert_eq!(editor.studio.undo.len(), 1);
    }
}

#[test]
fn compare_key_tracks_hold_and_ignores_copy() {
    let (ctx, mut session) = open(Sex::Sire);
    let size = egui::vec2(1440., 900.);
    let editor = session.model.as_mut().unwrap();
    editor.spec.set_adult_measure(M::BodyDepth, 43);
    let draft = editor.spec;
    let copy = egui::Modifiers { ctrl: true, command: true, ..Default::default() };
    for (pressed, modifiers, expected) in [
        (true, egui::Modifiers::NONE, true),
        (false, egui::Modifiers::NONE, false),
        (true, copy, false),
    ] {
        with_language(Language::Russian, || {
            ctx.run(egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                modifiers,
                events: vec![Event::Key {
                    key: egui::Key::C,
                    physical_key: None,
                    pressed,
                    repeat: false,
                    modifiers,
                }],
                ..Default::default()
            }, |ctx| {
                crate::app::set_line_fish_mode(ctx, true);
                egui::CentralPanel::default().show(ctx, |ui| session.show(ui, 0.));
            })
        });
        let editor = session.model.as_ref().unwrap();
        assert_eq!(editor.studio.compare_saved, expected);
        assert_eq!(editor.spec, draft);
    }
}

#[test]
fn double_click_restores_one_saved_measure_and_undo_restores_draft() {
    let (ctx, mut session) = open(Sex::Sire);
    let size = vec2(1440., 900.);
    let editor = session.model.as_mut().unwrap();
    editor.studio.panel = Panel::Body;
    let original = displayed_measure(&editor.spec, M::BodyDepth);
    editor.spec.set_adult_measure(M::BodyDepth, 43);
    editor.spec.set_adult_measure(M::HeadWidth, 39);
    let draft = editor.spec;
    let out = frame(&ctx, &mut session, size, vec![]);
    let pos = point(&out, "Высота корпуса, %");
    click(&ctx, &mut session, size, pos);
    assert_eq!(session.model.as_ref().unwrap().spec, draft);
    click(&ctx, &mut session, size, pos);
    let editor = session.model.as_ref().unwrap();
    assert_eq!(displayed_measure(&editor.spec, M::BodyDepth), original);
    assert_eq!(displayed_measure(&editor.spec, M::HeadWidth), displayed_measure(&draft, M::HeadWidth));
    let out = frame(&ctx, &mut session, size, vec![]);
    click(&ctx, &mut session, size, point(&out, "Отменить"));
    assert_eq!(session.model.as_ref().unwrap().spec, draft);
}

#[test]
fn saved_colour_swatch_restores_only_that_region_and_supports_undo() {
    let (ctx, mut session) = open(Sex::Sire);
    let size = vec2(1440., 900.);
    let editor = session.model.as_mut().unwrap();
    editor.studio.panel = Panel::Colour;
    let mut expected = editor.spec;
    expected.set_adult_measure(M::BodyDepth, 43);
    editor.spec = expected;
    editor.spec.set_region_color(ColorRegion::Tail, [17, 91, 220]);
    let draft = editor.spec;
    let out = frame(&ctx, &mut session, size, vec![]);
    click(&ctx, &mut session, size, point(&out, "↶"));
    assert_eq!(session.model.as_ref().unwrap().spec, expected);
    let out = frame(&ctx, &mut session, size, vec![]);
    click(&ctx, &mut session, size, point(&out, "Отменить"));
    assert_eq!(session.model.as_ref().unwrap().spec, draft);
}

#[test]
fn duplicate_spot_uses_free_slot_and_undo_preserves_existing_pattern() {
    let (ctx, mut session) = open(Sex::Sire);
    let size = vec2(1440., 900.);
    let editor = session.model.as_mut().unwrap();
    editor.studio.panel = Panel::Spots;
    let spot = DecorativeSpot { center: [95, 31], rgb: [45, 70, 90], ..new_spot() };
    editor.spec.set_spot(0, Some(spot));
    editor.spec.set_spot(2, Some(DecorativeSpot { center: [80, 31], ..spot }));
    let original = editor.spec;
    let out = frame(&ctx, &mut session, size, vec![]);
    click(&ctx, &mut session, size, point(&out, "Дублировать"));
    let editor = session.model.as_ref().unwrap();
    assert_eq!(editor.studio.spot, 1);
    let mut expected = original;
    expected.set_spot(1, Some(DecorativeSpot { center: [65, 31], ..spot }));
    assert_eq!(editor.spec, expected);
    let out = frame(&ctx, &mut session, size, vec![]);
    click(&ctx, &mut session, size, point(&out, "Отменить"));
    assert_eq!(session.model.as_ref().unwrap().spec, original);
}

#[test]
fn duplicate_spot_never_overwrites_a_full_pattern() {
    let mut spec = GenotypeSpec::from_strain(Strain::BackgroundGrey, Sex::Sire);
    for slot in 0..6 {
        spec.set_spot(slot, Some(new_spot()));
    }
    let look = spec.build().unwrap().appearance(Sex::Sire);
    assert_eq!(duplicate_spot(&look, new_spot()), None);
}

#[test]
fn spot_isolation_only_changes_the_draft_portrait() {
    let (ctx, mut session) = open(Sex::Sire);
    let size = vec2(1440., 900.);
    let editor = session.model.as_mut().unwrap();
    editor.studio.panel = Panel::Spots;
    editor.spec.set_spot(0, Some(new_spot()));
    editor.spec.set_spot(1, Some(DecorativeSpot { center: [70, 50], ..new_spot() }));
    let draft = editor.spec;
    let look = draft.build().unwrap().appearance(Sex::Sire);
    let out = frame(&ctx, &mut session, size, vec![]);
    click(&ctx, &mut session, size, point(&out, "Только выбранное"));
    let out = frame(&ctx, &mut session, size, vec![]);
    click(&ctx, &mut session, size, point(&out, "2 •"));
    let editor = session.model.as_mut().unwrap();
    let portrait = editor.studio.portrait(Sex::Sire, look, None, size).0;
    assert_eq!(portrait.spots[0], None);
    assert_eq!(portrait.spots[1], look.spots[1]);
    assert_eq!(editor.spec, draft);
    assert!(editor.studio.undo.is_empty());
    editor.studio.compare_saved = true;
    assert_eq!(editor.studio.portrait(Sex::Sire, look, Some(look), size).0.spots, look.spots);
    editor.studio.compare_saved = false;
    editor.studio.panel = Panel::Body;
    assert_eq!(editor.studio.portrait(Sex::Sire, look, None, size).0.spots, look.spots);
}

#[test]
fn restore_spot_preserves_other_edits_and_supports_undo() {
    let (ctx, mut session) = open(Sex::Sire);
    let size = vec2(1440., 900.);
    let editor = session.model.as_mut().unwrap();
    editor.studio.panel = Panel::Spots;
    editor.spec.set_spot(1, Some(new_spot()));
    let expected = editor.spec;
    editor.spec.set_spot(0, Some(new_spot()));
    let draft = editor.spec;
    let out = frame(&ctx, &mut session, size, vec![]);
    click(&ctx, &mut session, size, point(&out, "Вернуть пятно"));
    assert_eq!(session.model.as_ref().unwrap().spec, expected);
    let out = frame(&ctx, &mut session, size, vec![]);
    click(&ctx, &mut session, size, point(&out, "Отменить"));
    assert_eq!(session.model.as_ref().unwrap().spec, draft);
}

#[test]
fn restore_deleted_spot_recovers_saved_properties() {
    let mut saved = GenotypeSpec::from_strain(Strain::BackgroundGrey, Sex::Sire);
    saved.set_spot(3, Some(DecorativeSpot { center: [27, 73], rgb: [13, 55, 96], ..new_spot() }));
    let mut draft = saved;
    draft.set_spot(3, None);
    assert!(draft.spot_changed(3, &saved));
    draft.restore_spot(3, &saved);
    assert_eq!(draft, saved);
}

#[test]
fn copy_colour_from_another_spot_preserves_shape_and_supports_undo() {
    let (ctx, mut session) = open(Sex::Sire);
    let size = vec2(1440., 900.);
    let editor = session.model.as_mut().unwrap();
    editor.studio.panel = Panel::Spots;
    let source = DecorativeSpot { rgb: [13, 88, 217], center: [22, 68], ..new_spot() };
    editor.spec.set_spot(0, Some(new_spot()));
    editor.spec.set_spot(1, Some(source));
    let original = editor.spec;
    let out = frame(&ctx, &mut session, size, vec![]);
    click(&ctx, &mut session, size, point(&out, "Взять цвет"));
    let out = frame(&ctx, &mut session, size, vec![]);
    click(&ctx, &mut session, size, point(&out, "Пятно 2"));
    let mut expected = original;
    expected.set_spot(0, Some(DecorativeSpot { rgb: source.rgb, ..new_spot() }));
    assert_eq!(session.model.as_ref().unwrap().spec, expected);
    let out = frame(&ctx, &mut session, size, vec![]);
    click(&ctx, &mut session, size, point(&out, "Отменить"));
    assert_eq!(session.model.as_ref().unwrap().spec, original);
}

#[test]
fn hex_colour_accepts_exact_rgb_and_rejects_incomplete_or_invalid_codes() {
    assert_eq!(parse_hex_colour(" #0aB3ff "), Some([10, 179, 255]));
    assert_eq!(parse_hex_colour("123456"), Some([18, 52, 86]));
    for invalid in ["", "#123", "12345678", "+12345", "zzzzzz", "цвет", "##123456"] {
        assert_eq!(parse_hex_colour(invalid), None);
    }
}

#[test]
fn hex_colour_menu_applies_only_on_confirmation() {
    let (ctx, mut session) = open(Sex::Sire);
    let size = vec2(1440., 900.);
    let editor = session.model.as_mut().unwrap();
    editor.studio.panel = Panel::Spots;
    editor.spec.set_spot(0, Some(new_spot()));
    let initial = editor.spec;
    let out = frame(&ctx, &mut session, size, vec![]);
    click(&ctx, &mut session, size, point(&out, "Взять цвет"));
    let out = frame(&ctx, &mut session, size, vec![]);
    point(&out, "#14181D");
    let key = |key, modifiers| Event::Key {
        key, physical_key: None, pressed: true, repeat: false, modifiers,
    };
    let command = egui::Modifiers { ctrl: true, command: true, ..Default::default() };
    let out = frame(&ctx, &mut session, size, vec![
        key(egui::Key::A, command), Event::Text("#0aB3ff".into()),
    ]);
    point(&out, "#0aB3ff");
    assert_eq!(session.model.as_ref().unwrap().spec, initial);
    frame(&ctx, &mut session, size, vec![key(egui::Key::Enter, Default::default())]);
    let mut expected = initial;
    expected.set_spot(0, Some(DecorativeSpot { rgb: [10, 179, 255], ..new_spot() }));
    assert_eq!(session.model.as_ref().unwrap().spec, expected);
}

#[test]
fn recent_colours_are_unique_bounded_and_available_on_another_fish() {
    let (ctx, mut session) = open(Sex::Sire);
    let size = vec2(1440., 900.);
    let _ = ctx.run(Default::default(), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            for n in 0..10 {
                remember_colour(ui, [n, 77, 120]);
            }
            remember_colour(ui, [4, 77, 120]);
        });
    });
    let recent = ctx.data(|data| data.get_temp::<Vec<[u8; 3]>>(recent_colours_id())).unwrap();
    assert_eq!(recent.len(), 8);
    assert_eq!(recent[0], [4, 77, 120]);
    assert_eq!(recent[7], [2, 77, 120]);
    let mut editor = AtlasEditor::new(&session.catalogue, Strain::ScarletFan, Sex::Dam);
    editor.initial_photo = false;
    editor.studio.panel = Panel::Spots;
    editor.spec.set_spot(0, Some(new_spot()));
    let mut expected = editor.spec;
    session.model = Some(Box::new(editor));
    let out = frame(&ctx, &mut session, size, vec![]);
    click(&ctx, &mut session, size, point(&out, "Взять цвет"));
    let out = frame(&ctx, &mut session, size, vec![]);
    let heading = point(&out, "Недавние цвета");
    let swatch = out.shapes.iter().find_map(|s| match &s.shape {
        Shape::Rect(r) if r.rect.size() == vec2(20., 20.)
            && r.rect.top() > heading.y && r.rect.top() < heading.y + 30. => Some(r.rect.center()),
        _ => None,
    }).unwrap();
    click(&ctx, &mut session, size, swatch);
    expected.set_spot(0, Some(DecorativeSpot { rgb: recent[0], ..new_spot() }));
    assert_eq!(session.model.as_ref().unwrap().spec, expected);
}

#[test]
fn pinning_a_colour_survives_recent_history_and_does_not_edit_the_fish() {
    let (ctx, mut session) = open(Sex::Sire);
    let size = vec2(1440., 900.);
    let editor = session.model.as_mut().unwrap();
    editor.studio.panel = Panel::Spots;
    editor.spec.set_spot(0, Some(new_spot()));
    let initial = editor.spec;
    let out = frame(&ctx, &mut session, size, vec![]);
    click(&ctx, &mut session, size, point(&out, "Взять цвет"));
    let out = frame(&ctx, &mut session, size, vec![]);
    click(&ctx, &mut session, size, point(&out, "Закрепить"));
    let _ = ctx.run(Default::default(), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            for n in 0..10 {
                remember_colour(ui, [n, 77, 120]);
            }
        });
    });
    let pinned = ctx.data(|data| data.get_temp::<[Option<[u8; 3]>; 8]>(pinned_colours_id())).unwrap();
    assert_eq!(pinned[0], Some(new_spot().rgb));
    let out = frame(&ctx, &mut session, size, vec![]);
    click(&ctx, &mut session, size, point(&out, "Взять цвет"));
    let out = frame(&ctx, &mut session, size, vec![]);
    point(&out, "Закреплённые цвета");
    click(&ctx, &mut session, size, point(&out, "Открепить"));
    let editor = session.model.as_ref().unwrap();
    assert_eq!(editor.spec, initial);
    assert!(editor.studio.undo.is_empty());
    assert!(ctx.data(|data| data.get_temp::<[Option<[u8; 3]>; 8]>(pinned_colours_id())).unwrap().iter().all(Option::is_none));
}

#[test]
fn palette_transfer_round_trips_and_merges_without_overwriting_existing_colours() {
    let colours = [[0, 0, 0], [10, 179, 255], [255, 204, 34]];
    let code = palette_code(&colours);
    assert_eq!(code, "#000000 #0AB3FF #FFCC22");
    assert_eq!(merge_palette(&[], &code).unwrap(), colours);
    assert_eq!(merge_palette(&colours[..1], "000000\n0ab3ff #ffcc22").unwrap(), colours);
    assert!(merge_palette(&colours, "#123456 invalid").is_err());
    let full: Vec<_> = (0..8).map(|n| [n, 0, 0]).collect();
    assert!(merge_palette(&full, "#000000 #123456").is_err());
    assert_eq!(merge_palette(&full, "#000000").unwrap(), full);
}

#[test]
fn manage_full_palette_replaces_and_removes_without_recolouring_the_fish() {
    let (ctx, mut session) = open(Sex::Sire);
    let size = vec2(1440., 900.);
    let editor = session.model.as_mut().unwrap();
    editor.studio.panel = Panel::Spots;
    editor.spec.set_spot(0, Some(new_spot()));
    let initial = editor.spec;
    let slots: [Option<[u8; 3]>; 8] = std::array::from_fn(|i| Some([i as u8, 77, 120]));
    ctx.data_mut(|data| data.insert_temp(pinned_colours_id(), slots));
    let press = |session: &mut LineSession, label: &str| {
        let out = frame(&ctx, session, size, vec![]);
        click(&ctx, session, size, point(&out, label));
    };
    press(&mut session, "Взять цвет");
    press(&mut session, "Управление палитрой");
    press(&mut session, "Заменить");
    let palette = || ctx.data(|data| data.get_temp::<[Option<[u8; 3]>; 8]>(pinned_colours_id())).unwrap();
    assert_eq!(palette()[0], Some(new_spot().rgb));
    assert_eq!(palette()[1..], slots[1..]);
    press(&mut session, "Убрать");
    assert_eq!(palette()[..7], slots[1..]);
    assert_eq!(palette()[7], None);
    assert_eq!(session.model.as_ref().unwrap().spec, initial);
    assert!(session.model.as_ref().unwrap().studio.undo.is_empty());
}

#[test]
fn all_fins_colour_is_one_undoable_change_and_preserves_body_and_spots() {
    let (ctx, mut session) = open(Sex::Sire);
    let size = vec2(1440., 900.);
    let editor = session.model.as_mut().unwrap();
    editor.studio.panel = Panel::Colour;
    let spot = DecorativeSpot { rgb: [13, 88, 217], ..new_spot() };
    editor.spec.set_spot(0, Some(spot));
    let initial = editor.spec;
    let out = frame(&ctx, &mut session, size, vec![]);
    click(&ctx, &mut session, size, point(&out, "Все плавники"));
    let out = frame(&ctx, &mut session, size, vec![]);
    click(&ctx, &mut session, size, point(&out, "Пятно 1"));
    let mut expected = initial;
    for region in FIN_REGIONS {
        expected.set_region_color(region, spot.rgb);
    }
    let editor = session.model.as_ref().unwrap();
    assert_eq!(editor.spec, expected);
    assert_eq!(editor.studio.undo.len(), 1);
    let out = frame(&ctx, &mut session, size, vec![]);
    click(&ctx, &mut session, size, point(&out, "Отменить"));
    assert_eq!(session.model.as_ref().unwrap().spec, initial);
}

#[test]
fn restoring_fin_colours_keeps_body_and_spot_edits_and_can_be_undone() {
    let (ctx, mut session) = open(Sex::Sire);
    let size = vec2(1440., 900.);
    let editor = session.model.as_mut().unwrap();
    editor.studio.panel = Panel::Colour;
    editor.spec.set_region_color(ColorRegion::Body, [11, 42, 75]);
    editor.spec.set_spot(0, Some(new_spot()));
    let expected = editor.spec;
    for region in FIN_REGIONS {
        editor.spec.set_region_color(region, [120, 55, 10]);
    }
    let draft = editor.spec;
    let out = frame(&ctx, &mut session, size, vec![]);
    click(&ctx, &mut session, size, point(&out, "Вернуть цвета плавников"));
    assert_eq!(session.model.as_ref().unwrap().spec, expected);
    let out = frame(&ctx, &mut session, size, vec![]);
    click(&ctx, &mut session, size, point(&out, "Отменить"));
    assert_eq!(session.model.as_ref().unwrap().spec, draft);
}

#[test]
fn fin_selection_limits_the_group_colour_to_checked_fins() {
    let (ctx, mut session) = open(Sex::Sire);
    let size = vec2(1440., 900.);
    let editor = session.model.as_mut().unwrap();
    editor.studio.panel = Panel::Colour;
    let spot = DecorativeSpot { rgb: [13, 88, 217], ..new_spot() };
    editor.spec.set_spot(0, Some(spot));
    let initial = editor.spec;
    let out = frame(&ctx, &mut session, size, vec![]);
    click(&ctx, &mut session, size, point(&out, "Все плавники"));
    for label in ["Анальный плавник", "Грудные плавники", "Брюшные плавники"] {
        let out = frame(&ctx, &mut session, size, vec![]);
        let pos = out.shapes.iter()
            .skip_while(|s| !matches!(&s.shape, Shape::Text(t) if t.galley.text() == "Окрасить"))
            .find_map(|s| match &s.shape {
            Shape::Text(t) if t.galley.text() == label => Some(t.pos + t.galley.size() * 0.5),
            _ => None,
        }).unwrap();
        click(&ctx, &mut session, size, pos);
    }
    let out = frame(&ctx, &mut session, size, vec![]);
    click(&ctx, &mut session, size, point(&out, "Пятно 1"));
    let mut expected = initial;
    expected.set_region_color(ColorRegion::Tail, spot.rgb);
    expected.set_region_color(ColorRegion::Dorsal, spot.rgb);
    assert_eq!(session.model.as_ref().unwrap().spec, expected);
}

#[test]
fn photo_sampler_colours_checked_fins_in_one_edit() {
    let (ctx, mut session) = open(Sex::Sire);
    let size = vec2(1440., 900.);
    let editor = session.model.as_mut().unwrap();
    editor.studio.panel = Panel::Colour;
    let initial = editor.spec;
    let colour = [13, 228, 190];
    editor.studio.photo = Some(Photo::new(
        &ctx, image::RgbImage::from_pixel(120, 60, image::Rgb(colour)), &initial,
    ));
    let out = frame(&ctx, &mut session, size, vec![]);
    click(&ctx, &mut session, size, point(&out, "Все плавники"));
    let out = frame(&ctx, &mut session, size, vec![]);
    let checkbox = out.shapes.iter()
        .skip_while(|s| !matches!(&s.shape, Shape::Text(t) if t.galley.text() == "Окрасить"))
        .find_map(|s| match &s.shape {
            Shape::Text(t) if t.galley.text() == "Хвост" => Some(t.pos + t.galley.size() * 0.5),
            _ => None,
        }).unwrap();
    click(&ctx, &mut session, size, checkbox);
    let out = frame(&ctx, &mut session, size, vec![]);
    click(&ctx, &mut session, size, point(&out, "Взять с фото"));
    let out = frame(&ctx, &mut session, size, vec![]);
    point(&out, "Плавники · 4/5");
    assert_eq!(session.model.as_ref().unwrap().spec, initial);
    click(&ctx, &mut session, size, photo_center(&out, size));
    let mut expected = initial;
    for region in &FIN_REGIONS[1..] {
        expected.set_region_color(*region, colour);
    }
    let editor = session.model.as_ref().unwrap();
    assert_eq!(editor.spec, expected);
    assert_eq!(editor.studio.undo.len(), 1);
}

#[test]
fn sampler_group_can_be_changed_in_the_target_menu() {
    let (ctx, mut session) = open(Sex::Sire);
    let size = vec2(1440., 900.);
    let editor = session.model.as_mut().unwrap();
    editor.studio.panel = Panel::Colour;
    let initial = editor.spec;
    let mut photo = Photo::new(&ctx, photo::example(Sex::Sire), &initial);
    photo.mode = Mode::Sampler;
    editor.studio.photo = Some(photo);
    let out = frame(&ctx, &mut session, size, vec![]);
    click(&ctx, &mut session, size, point(&out, "Корпус"));
    let out = frame(&ctx, &mut session, size, vec![]);
    click(&ctx, &mut session, size, point(&out, "Группа плавников"));
    let out = frame(&ctx, &mut session, size, vec![]);
    point(&out, "Плавники · 5/5");
    let checkbox = out.shapes.iter()
        .skip_while(|s| !matches!(&s.shape, Shape::Text(t) if t.galley.text() == "Группа плавников"))
        .find_map(|s| match &s.shape {
            Shape::Text(t) if t.galley.text() == "Хвост" => Some(t.pos + t.galley.size() * 0.5),
            _ => None,
        }).unwrap();
    click(&ctx, &mut session, size, checkbox);
    let out = frame(&ctx, &mut session, size, vec![]);
    point(&out, "Плавники · 4/5");
    let editor = session.model.as_ref().unwrap();
    assert_eq!(editor.studio.sample_fins, Some([false, true, true, true, true]));
    assert_eq!(editor.spec, initial);
    assert!(editor.studio.undo.is_empty());
}

#[test]
fn sampler_readout_compares_current_and_hovered_colours_without_applying_them() {
    let (ctx, mut session) = open(Sex::Sire);
    let size = vec2(1440., 900.);
    let editor = session.model.as_mut().unwrap();
    editor.studio.panel = Panel::Colour;
    editor.spec.set_region_color(ColorRegion::Body, [10, 179, 255]);
    let initial = editor.spec;
    let mut photo = Photo::new(
        &ctx, image::RgbImage::from_pixel(120, 60, image::Rgb([13, 228, 190])), &initial,
    );
    photo.mode = Mode::Sampler;
    editor.studio.photo = Some(photo);
    let out = frame(&ctx, &mut session, size, vec![]);
    let center = photo_center(&out, size);
    let out = frame(&ctx, &mut session, size, vec![Event::PointerMoved(center)]);
    point(&out, "#0AB3FF");
    point(&out, "#0DE4BE");
    let editor = session.model.as_mut().unwrap();
    assert!(editor.studio.photo.as_ref().unwrap().preview_colour.is_none());
    editor.studio.sample_fins = Some([true, true, false, false, false]);
    editor.spec.set_region_color(ColorRegion::Tail, [20, 33, 99]);
    editor.spec.set_region_color(ColorRegion::Dorsal, [95, 78, 40]);
    let draft = editor.spec;
    let out = frame(&ctx, &mut session, size, vec![]);
    point(&out, "Разные цвета");
    assert_eq!(session.model.as_ref().unwrap().spec, draft);
    assert!(session.model.as_ref().unwrap().studio.undo.is_empty());
}

#[test]
fn sampler_pins_hovered_colour_without_editing_the_model_or_replacing_full_palette() {
    let (ctx, mut session) = open(Sex::Sire);
    let size = vec2(1440., 900.);
    let editor = session.model.as_mut().unwrap();
    editor.studio.panel = Panel::Colour;
    let initial = editor.spec;
    let colour = [13, 228, 190];
    let mut photo = Photo::new(
        &ctx, image::RgbImage::from_pixel(120, 60, image::Rgb(colour)), &initial,
    );
    photo.mode = Mode::Sampler;
    editor.studio.photo = Some(photo);
    let out = frame(&ctx, &mut session, size, vec![]);
    let center = photo_center(&out, size);
    let out = frame(&ctx, &mut session, size, vec![Event::PointerMoved(center)]);
    point(&out, "P · Закрепить");
    let pin = || Event::Key {
        key: egui::Key::P, physical_key: None, pressed: true, repeat: false,
        modifiers: Default::default(),
    };
    let out = frame(&ctx, &mut session, size, vec![pin()]);
    point(&out, "Закреплён");
    frame(&ctx, &mut session, size, vec![pin()]);
    let palette = || ctx.data(|data| data.get_temp::<[Option<[u8; 3]>; 8]>(pinned_colours_id())).unwrap();
    assert_eq!(palette()[0], Some(colour));
    assert!(palette()[1..].iter().all(Option::is_none));
    let full = std::array::from_fn::<_, 8, _>(|i| Some([i as u8, 50, 80]));
    ctx.data_mut(|data| data.insert_temp(pinned_colours_id(), full));
    let out = frame(&ctx, &mut session, size, vec![pin()]);
    point(&out, "Палитра заполнена");
    assert_eq!(palette(), full);
    let editor = session.model.as_ref().unwrap();
    assert_eq!(editor.spec, initial);
    assert!(editor.studio.undo.is_empty());
    assert!(ctx.data(|data| data.get_temp::<Vec<[u8; 3]>>(recent_colours_id())).is_none());
}
