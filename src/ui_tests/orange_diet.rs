use super::*;

fn fish_meshes(frame: &FullOutput) -> Vec<&egui::Mesh> {
    frame
        .shapes
        .iter()
        .filter_map(|entry| match &entry.shape {
            egui::Shape::Mesh(mesh) if mesh.vertices.len() > 300 => Some(mesh.as_ref()),
            _ => None,
        })
        .collect()
}

fn visible(frame: &FullOutput, label: &str) -> bool {
    frame
        .shapes
        .iter()
        .any(|entry| matches!(&entry.shape, egui::Shape::Text(t) if t.galley.text() == label))
}

#[test]
fn orange_diet_compares_only_after_weeks_of_feeding_and_keeps_the_pedigree() {
    for (language, trials, title, next, rich, poor, stronger_a, reset, back) in [
        (
            Language::Russian,
            "Опыты",
            "Откуда берётся оранжевый цвет?",
            "Ещё неделя",
            "Много",
            "Мало",
            "В аквариуме А оранжевые пятна насыщеннее",
            "С начала",
            "Опыт blond",
        ),
        (
            Language::English,
            "Experiments",
            "Where does orange colour come from?",
            "Advance one week",
            "High",
            "Low",
            "more intense in tank A",
            "Start over",
            "Blond experiment",
        ),
    ] {
        let ctx = egui::Context::default();
        let mut game = Nursery::open_in(None);
        game.language = language;
        let pedigree = serde_json::to_value(&game.lines.book).unwrap();
        let click = |game: &mut Nursery, label| click_with(&ctx, game, label, render_app);
        let tanks = |game: &mut Nursery| {
            let frame = app_frame(&ctx, game, Vec::new(), render_app);
            let meshes = fish_meshes(&frame);
            assert_eq!(meshes.len(), 2, "both aquariums show a textured specimen");
            [meshes[0].texture_id, meshes[1].texture_id]
        };

        click(&mut game, trials);
        open_test_panel(&ctx, &mut game, &trials.to_uppercase());
        assert!(visible(
            &app_frame(&ctx, &mut game, Vec::new(), render_app),
            title
        ));
        click(&mut game, title);
        let start = tanks(&mut game);
        assert_eq!(start[0], start[1], "both fish start with identical pigment");
        click(&mut game, next);
        let week_one = tanks(&mut game);
        assert_ne!(week_one[0], week_one[1]);
        click(&mut game, rich);
        assert_eq!(
            week_one,
            tanks(&mut game),
            "choosing food cannot recolour the fish immediately"
        );
        for _ in 0..8 {
            click(&mut game, next);
        }
        let same_diet = tanks(&mut game);
        assert_eq!(
            same_diet[0], same_diet[1],
            "matching diets converge after several weeks"
        );
        click(&mut game, reset);
        let restarted = tanks(&mut game);
        assert_eq!(restarted[0], restarted[1]);
        click(&mut game, next);
        let control = tanks(&mut game);
        assert_eq!(
            control[0], control[1],
            "both selected rations survive restarting at week zero"
        );
        click_occurrence(&ctx, &mut game, poor, 1, render_app);
        click(&mut game, next);
        let frame = app_frame(&ctx, &mut game, Vec::new(), render_app);
        assert!(
            frame.shapes.iter().any(|entry| {
                matches!(&entry.shape, egui::Shape::Text(t) if t.galley.text().contains(stronger_a))
            }),
            "changing the second ration leaves the first male on the rich diet"
        );
        choose_experiment(&ctx, &mut game, back);
        assert!(visible(
            &app_frame(&ctx, &mut game, Vec::new(), render_app),
            title
        ));
        assert_eq!(serde_json::to_value(&game.lines.book).unwrap(), pedigree);
    }
}

#[test]
fn orange_diet_lights_and_poses_match_side_by_side_and_on_a_phone() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let ctx = egui::Context::default();
    let mut game = Nursery::open_in(None);
    choose_experiment(&ctx, &mut game, "Откуда берётся оранжевый цвет?");
    click_with(&ctx, &mut game, "Ещё неделя", render_app);
    for width in [1240., 1080., 390.] {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(width, 900.))),
            ..Default::default()
        };
        let frame = ctx.run(input, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| render_app(ui, &mut game, 3.8));
        });
        let fishes = fish_meshes(&frame);
        assert_eq!(fishes.len(), 2);
        let (a, b) = (fishes[0], fishes[1]);
        assert_ne!(a.texture_id, b.texture_id);
        assert_eq!(a.vertices.len(), b.vertices.len());
        assert_eq!(a.indices, b.indices);
        let offset = b.calc_bounds().center() - a.calc_bounds().center();
        if width < 400. {
            assert!(offset.y > 100. && offset.x.abs() < 1.);
        } else {
            assert!(offset.x > 200. && offset.y.abs() < 1.);
            let span = a.calc_bounds().width();
            assert!(
                (155.0..=330.).contains(&span),
                "the spots need a detailed desktop view, got {span} px"
            );
        }
        for entry in &frame.shapes {
            if let egui::Shape::Mesh(mesh) = &entry.shape
                && mesh.vertices.len() > 300
            {
                assert!(
                    entry.clip_rect.contains_rect(mesh.calc_bounds()),
                    "fish must fit inside the glass"
                );
            }
        }
        for (left, right) in a.vertices.iter().zip(&b.vertices) {
            assert_eq!((left.uv, left.color), (right.uv, right.color));
            assert!((right.pos - left.pos - offset).length() < 1.);
        }
    }
}
