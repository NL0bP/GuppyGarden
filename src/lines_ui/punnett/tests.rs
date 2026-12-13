use super::{square::*, *};
use crate::lines_ui::egui;
use guppy_garden::{
    Sex,
    breeding_room::{Origin, Study},
    lineage::Strain,
};
use rand::{SeedableRng, rngs::StdRng};

#[test]
fn a_two_by_two_desktop_square_gives_each_genotype_a_full_cell() {
    use guppy_garden::lineage::GenotypeSpec;
    let mut dam = GenotypeSpec::from_strain(Strain::Wild, Sex::Dam);
    let mut sire = GenotypeSpec::from_strain(Strain::Wild, Sex::Sire);
    dam.blond = [false, true];
    sire.blond = [false, true];
    let square = Square::cross(Marker::Blond, dam, sire).unwrap();
    let ctx = egui::Context::default();
    let paint = || {
        ctx.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1176., 820.),
                )),
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| matrix(ui, &square, Marker::Blond));
            },
        )
    };
    let _ = paint();
    let output = paint();
    let at = |s: &str| {
        output
            .shapes
            .iter()
            .find_map(|e| match &e.shape {
                egui::Shape::Text(t) if t.galley.text() == s => Some(t.pos),
                _ => None,
            })
            .expect("genotype in its own cell")
    };
    assert!(at("b/b").x - at("+/+").x > 200., "desktop cell widths");
    assert!(at("b/b").y - at("+/+").y >= 71., "desktop cell heights");
}

fn frame(
    ctx: &egui::Context,
    session: &mut LineSession,
    events: Vec<egui::Event>,
) -> egui::FullOutput {
    ctx.run(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1100., 2600.),
            )),
            events,
            ..Default::default()
        },
        |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| session.punnett(ui));
        },
    )
}

fn labels(session: &mut LineSession) -> Vec<String> {
    frame(&egui::Context::default(), session, vec![])
        .shapes
        .into_iter()
        .filter_map(|entry| match entry.shape {
            egui::Shape::Text(t) => Some(t.galley.text().to_owned()),
            _ => None,
        })
        .collect()
}

fn click(ctx: &egui::Context, session: &mut LineSession, label: &str) {
    let frame_before = frame(ctx, session, vec![]);
    let at = frame_before
        .shapes
        .iter()
        .find_map(|entry| match &entry.shape {
            egui::Shape::Text(t) if t.galley.text() == label => Some(t.pos + t.galley.size() * 0.5),
            _ => None,
        })
        .unwrap_or_else(|| panic!("undrawn control {label}"));
    for pressed in [true, false] {
        frame(
            ctx,
            session,
            vec![
                egui::Event::PointerMoved(at),
                egui::Event::PointerButton {
                    pos: at,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                },
            ],
        );
    }
}

#[test]
fn a_picker_click_uses_the_selected_brood_and_counts_its_real_children() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let ctx = egui::Context::default();
    ctx.style_mut(|style| style.spacing.combo_height = 360.);
    let mut session = LineSession::load(None, false);
    for sex in [Sex::Dam, Sex::Sire] {
        let id = session.book.introduce(Origin::Stock(Strain::Blond), sex);
        session.book.select(id).unwrap();
    }
    let index = session
        .book
        .cross_with_count(18, &mut StdRng::seed_from_u64(816))
        .unwrap();
    let source = source_name(&session.book, None);
    let actual = source_name(&session.book, Some(index));
    click(&ctx, &mut session, &source);
    click(&ctx, &mut session, &actual);
    assert_eq!(session.punnett_view.litter, Some(index));
    let litter = &session.book.broods[index];
    let counted = observations(&session.book, litter, Marker::Blond);
    assert_eq!(counted.genotypes[&(Group::All, "b/b".into())], 18);
    assert_eq!(
        counted.phenotypes[&(Group::All, "Светлый blond".into())],
        18
    );
    click(&ctx, &mut session, Marker::Blond.label());
    click(&ctx, &mut session, Marker::Var.label());
    assert_eq!(session.punnett_view.marker, Marker::Var);
    let litter = &session.book.broods[index];
    let daughters = litter
        .ids()
        .filter(|&i| session.book.fish(i).unwrap().sex == Sex::Dam)
        .count() as u32;
    let sons = 18 - daughters;
    assert!(daughters > 0 && sons > 0);
    let counts = observations(&session.book, litter, Marker::Var);
    assert_eq!(
        counts.phenotypes[&(Group::Daughters, "Однотонный по Var".into())],
        daughters
    );
    assert_eq!(
        counts.phenotypes[&(Group::Sons, "Однотонный по Var".into())],
        sons
    );
    let drawn = labels(&mut session);
    assert!(drawn.contains(&format!("Дочери · {daughters}")));
    assert!(drawn.contains(&format!("Сыновья · {sons}")));
    assert!(drawn.contains(&daughters.to_string()) && drawn.contains(&sons.to_string()));
}

#[test]
fn the_full_two_column_brood_table_fits_a_phone_after_resizing() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let ctx = egui::Context::default();
    ctx.set_fonts(crate::game_fonts());
    ctx.style_mut(|s| {
        s.spacing.item_spacing = egui::vec2(10., 7.);
        s.spacing.button_padding = egui::vec2(12., 7.);
    });
    let mut session = LineSession::load(None, false);
    let index = session
        .book
        .cross_with_count(120, &mut StdRng::seed_from_u64(13))
        .unwrap();
    session.tab = crate::lines_ui::Tab::Mendel;
    session.punnett_view.select_litter(index);
    let mut render = |width| {
        ctx.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(width, 844.),
                )),
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default()
                    .frame(egui::Frame::new().inner_margin(18))
                    .show(ctx, |ui| session.show(ui, 0.));
            },
        )
    };
    let _ = render(1176.);
    let _ = render(390.);
    let phone = render(390.);
    let header_y = phone
        .shapes
        .iter()
        .find_map(|entry| match &entry.shape {
            egui::Shape::Text(t) if t.galley.text() == "Гаметы" => Some(t.pos.y + 3.),
            _ => None,
        })
        .expect("top of the Punnett square");
    let headers = phone
        .shapes
        .iter()
        .filter_map(|entry| match &entry.shape {
            egui::Shape::Rect(r)
                if r.stroke.color == grid::BORDER && r.rect.y_range().contains(header_y) =>
            {
                Some(r.rect)
            }
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(headers.len(), 3, "corner and both paternal gametes");
    assert!(
        headers.iter().all(|r| r.right() <= 390. - 18.),
        "headers extend past the page margin: {headers:?}"
    );
}

#[test]
fn a_four_column_square_scrolls_to_its_last_gamete_on_a_phone() {
    use guppy_garden::lineage::GenotypeSpec;
    let mut dam = GenotypeSpec::from_strain(Strain::SilverA, Sex::Dam);
    dam.background[1] = [Some(false), Some(true)];
    dam.background[2] = [Some(false), Some(true)];
    let mut sire = dam;
    sire.set_sex(Sex::Sire);
    let square = Square::cross(Marker::GE, dam, sire).unwrap();
    let ctx = egui::Context::default();
    let render = |time, events| {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(390., 900.),
            )),
            time: Some(time),
            events,
            ..Default::default()
        };
        ctx.run(input, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                matrix(ui, &square, Marker::GE);
                assert!(
                    ui.min_rect().right() <= 390.,
                    "a wide cross must not widen the page"
                );
            });
        })
    };
    let visible = |out: &egui::FullOutput| {
        out.shapes.iter().any(|entry| match &entry.shape {
            egui::Shape::Text(t) if t.galley.text() == "gg ee" => {
                entry.clip_rect.contains(t.pos + t.galley.size() * 0.5)
            }
            _ => false,
        })
    };
    let _ = render(0., vec![]);
    assert!(!visible(&render(0.1, vec![])));
    let move_pointer = egui::Event::PointerMoved(egui::pos2(160., 155.));
    let move_right = egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(-500., 0.),
        modifiers: Default::default(),
    };
    let _ = render(0.2, vec![move_pointer, move_right]);
    for n in 1..10 {
        if visible(&render(0.2 + f64::from(n) * 0.05, vec![])) {
            return;
        }
    }
    panic!("the rightmost offspring genotype is unreachable");
}

#[test]
fn a_selected_litters_facts_survive_switching_the_current_pair_and_unknown_father() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let mut session = LineSession::load(None, false);
    let mut rng = StdRng::seed_from_u64(0x71a41);
    session.book.open_study(Study::Colombia);
    let unknown = session.book.cross(&mut rng).unwrap();
    let n = session.book.broods[unknown].count;
    session.book.open_study(Study::VarTail);
    let dam = session.book.family().pair[0];
    let extra = session
        .book
        .introduce(Origin::Stock(Strain::Variegated), Sex::Sire);
    session.book.set_group(extra).unwrap();
    let group = session.book.cross(&mut rng).unwrap();
    session.punnett_view.select_litter(unknown);
    let text = labels(&mut session).join("\n");
    assert!(text.contains("Отец неизвестен"));
    assert!(text.contains(&format!("Фактическое потомство · {n}")));
    session.punnett_view.select_litter(group);
    session.punnett_view.marker = Marker::Var;
    let text = labels(&mut session).join("\n");
    assert!(text.contains("Возможный отец 1"));
    assert!(text.contains("Возможный отец 2"));
    assert!(text.contains(&session.book.name(dam)));
    assert!(text.contains("Дочери") && text.contains("Сыновья"));
    assert_eq!(text.matches("Фактическое потомство").count(), 1);
}

fn use_founder(
    session: &mut LineSession,
    name: &str,
    spec: guppy_garden::lineage::GenotypeSpec,
) -> u32 {
    let id = session
        .book
        .create_founder(name, spec.build().unwrap())
        .unwrap();
    session.book.select(id).unwrap();
    id
}

fn live_text(ctx: &egui::Context, session: &mut LineSession) -> String {
    let _ = frame(ctx, session, vec![]);
    frame(ctx, session, vec![])
        .shapes
        .iter()
        .filter_map(|entry| match &entry.shape {
            egui::Shape::Text(t) => Some(t.galley.text()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn clicking_a_blond_carrier_cell_explains_its_parents_and_the_three_matching_paths() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    use guppy_garden::lineage::GenotypeSpec;
    let mut session = LineSession::load(None, false);
    let ctx = egui::Context::default();
    for (sex, name) in [(Sex::Dam, "A"), (Sex::Sire, "B")] {
        let mut spec = GenotypeSpec::from_strain(Strain::Wild, sex);
        spec.blond = [false, true];
        use_founder(&mut session, name, spec);
    }
    click(&ctx, &mut session, "+/b");
    let shown = live_text(&ctx, &mut session);
    for expected in [
        "Разбор клетки",
        "матери — + (50%)",
        "отца — b (50%)",
        "Строка 1 и столбец 2",
        "50% × 50% = 25% от всего потомства",
        "Генотип — +/b",
        "50% от всего потомства",
        "Фенотип — Без blond",
        "75% от всего потомства",
    ] {
        assert!(shown.contains(expected), "missing {expected} in {shown}");
    }
    click(&ctx, &mut session, "К решётке");
    assert!(!live_text(&ctx, &mut session).contains("Разбор клетки"));
}

#[test]
fn rare_var_cell_uses_the_selected_candidate_and_separates_sons_from_all_fry_in_english() {
    use guppy_garden::{
        lineage::GenotypeSpec,
        localization::{Language, with_language},
    };
    with_language(Language::English, || {
        let ctx = egui::Context::default();
        let mut session = LineSession::load(None, false);
        let dam = GenotypeSpec::from_strain(Strain::Wild, Sex::Dam);
        use_founder(&mut session, "Mother A", dam);
        let sire = GenotypeSpec::from_strain(Strain::Wild, Sex::Sire);
        use_founder(&mut session, "Father A", sire);
        let mut rare = sire;
        rare.var = [true, false];
        let other = session
            .book
            .create_founder("Father B", rare.build().unwrap())
            .unwrap();
        session.book.set_group(other).unwrap();
        session.punnett_view.marker = Marker::Var;
        click(&ctx, &mut session, "X(Var+) / Y(Var)");
        let shown = live_text(&ctx, &mut session);
        for expected in [
            "How this cell works",
            "Mother A",
            "Father B",
            "mother contributes X(Var+) (100%)",
            "father contributes Y(Var) (0.95%)",
            "Row 1 and column 4",
            "50% × 0.95% = 0.475% of all fry",
            "Genotype — X(Var+) / Y(Var)",
            "Phenotype — Variegated tail",
            "0.95% of sons",
            "1.9% of sons",
            "50% of all fry",
        ] {
            assert!(shown.contains(expected), "missing {expected} in {shown}");
        }
        assert_eq!(shown.matches("How this cell works").count(), 1);
        assert!(shown.contains("same gamete"));
        click(&ctx, &mut session, "Back to grid");
        click(&ctx, &mut session, "X(Var+) / X(Var)");
        let daughter = live_text(&ctx, &mut session);
        assert!(daughter.contains("50% × 49.05% = 24.525% of all fry"));
        assert!(daughter.contains("49.05% of daughters"));
        assert!(daughter.contains("98.1% of daughters"));
    });
}

#[test]
fn changing_a_brood_locus_or_pair_clears_its_open_cell() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let ctx = egui::Context::default();
    let mut session = LineSession::load(None, false);
    let brood = session
        .book
        .cross_with_count(6, &mut StdRng::seed_from_u64(41))
        .unwrap();
    click(&ctx, &mut session, "+/+");
    assert!(live_text(&ctx, &mut session).contains("Разбор клетки"));
    session.punnett_view.select_litter(brood);
    assert!(!live_text(&ctx, &mut session).contains("Разбор клетки"));
    click(&ctx, &mut session, "+/+");
    assert!(live_text(&ctx, &mut session).contains("Разбор клетки"));
    let [dam, original] = session.book.family().pair;
    let other = session
        .book
        .introduce(Origin::Stock(Strain::Variegated), Sex::Sire);
    session.book.select(other).unwrap();
    let bookmarked_pair = format!(
        "{} × {}",
        session.book.name(dam),
        session.book.name(original)
    );
    assert!(live_text(&ctx, &mut session).contains(&bookmarked_pair));
    session.punnett_view.marker = Marker::Var;
    assert!(!live_text(&ctx, &mut session).contains("Разбор клетки"));
    session.punnett_view.select_current();
    session.punnett_view.marker = Marker::Blond;
    click(&ctx, &mut session, "+/+");
    assert!(live_text(&ctx, &mut session).contains("Разбор клетки"));
    let new_sire = session
        .book
        .introduce(Origin::Stock(Strain::Blond), Sex::Sire);
    session.book.select(new_sire).unwrap();
    assert!(!live_text(&ctx, &mut session).contains("Разбор клетки"));
    click(&ctx, &mut session, "+/b");
    assert!(live_text(&ctx, &mut session).contains("Разбор клетки"));
    session.book.open_study(Study::Colombia);
    let unknown = live_text(&ctx, &mut session);
    assert!(unknown.contains("Отец неизвестен"));
    assert!(!unknown.contains("Разбор клетки"));
}

#[test]
fn a_known_locus_with_an_unrecorded_background_does_not_predict_a_visible_color() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    use guppy_garden::lineage::GenotypeSpec;
    let mut session = LineSession::load(None, false);
    for (sex, name) in [(Sex::Dam, "A"), (Sex::Sire, "B")] {
        let mut spec = GenotypeSpec::from_strain(Strain::Wild, sex);
        spec.background = [[None; 2]; 4];
        spec.background[1] = [Some(false), Some(false)];
        use_founder(&mut session, name, spec);
    }
    session.punnett_view.marker = Marker::G;
    let ctx = egui::Context::default();
    click(&ctx, &mut session, "GG");
    let shown = live_text(&ctx, &mut session);
    assert!(shown.contains("Генотип — GG"));
    assert!(shown.contains("Полный фон не определён"));
    assert!(shown.contains("У родителей есть неизвестные копии фона"));
    assert!(!shown.contains("с таким фенотипом"));
}

#[test]
fn the_moscow_square_distinguishes_unselected_loci_from_unknown_copies() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let mut session = LineSession::load(None, false);
    session.book.open_study(Study::MoscowCross);
    session.punnett_view.marker = Marker::M;
    let ctx = egui::Context::default();
    let shown = live_text(&ctx, &mut session);
    assert!(shown.contains("Другие фоновые локусы расщепляются"), "{shown}");
    assert!(!shown.contains("Полный фон не определён"), "{shown}");

    click(&ctx, &mut session, "MM");
    let cell = live_text(&ctx, &mut session);
    assert!(cell.contains("Генотип — MM"), "{cell}");
    assert!(cell.contains("смотрите в прогнозе пары"), "{cell}");
    assert!(!cell.contains("Данных модели недостаточно"), "{cell}");

    let brood = session.book.cross_with_count(6, &mut StdRng::seed_from_u64(42)).unwrap();
    session.punnett_view.select_litter(brood);
    let shown = live_text(&ctx, &mut session);
    let (_, observations) = shown.split_once("Фактическое потомство").unwrap();
    assert!(observations.contains("Фон по таблице Сторожева"), "{observations}");
    assert!(!observations.contains("Фенотипы"), "{observations}");
}

#[test]
fn the_punnett_predictions_explain_estimates_used_by_the_selected_locus() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    use guppy_garden::{
        lineage::GenotypeSpec,
        localization::{Language, with_language},
    };
    let mut session = LineSession::load(None, false);
    let mut a = GenotypeSpec::from_strain(Strain::PearlGrey, Sex::Dam);
    a.background = [[Some(true); 2]; 4];
    a.background[1] = [Some(false), Some(true)];
    use_founder(&mut session, "A", a);
    use_founder(
        &mut session,
        "B",
        GenotypeSpec::from_strain(Strain::BackgroundClear, Sex::Sire),
    );
    let ctx = egui::Context::default();
    let warning = "Прогноз использует копии фона, оценённые по внешности (*)";

    session.punnett_view.marker = Marker::M;
    assert!(!live_text(&ctx, &mut session).contains(warning));
    session.punnett_view.marker = Marker::G;
    let shown = live_text(&ctx, &mut session);
    assert!(shown.contains(warning), "{shown}");

    let compact = ctx.run(egui::RawInput::default(), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| session.current_pair_prediction(ui));
    });
    assert!(compact.shapes.iter().any(|entry| match &entry.shape {
        egui::Shape::Text(t) => t.galley.text().contains(warning),
        _ => false,
    }));

    with_language(Language::English, || {
        click(&ctx, &mut session, "Gg");
        let shown = live_text(&ctx, &mut session);
        let (_, modal) = shown.split_once("How this cell works").unwrap();
        let warning = "This forecast uses base-color copies estimated from appearance (*)";
        assert!(modal.contains(warning), "{modal}");
    });

    session.punnett_view.marker = Marker::Blond;
    assert!(!live_text(&ctx, &mut session).contains(warning));
}

#[test]
fn swiping_the_phone_grid_and_tapping_its_last_column_opens_a_readable_cell() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    use guppy_garden::lineage::GenotypeSpec;
    let mut session = LineSession::load(None, false);
    for (sex, name) in [(Sex::Dam, "A"), (Sex::Sire, "B")] {
        let mut spec = GenotypeSpec::from_strain(Strain::SilverA, sex);
        spec.background[1] = [Some(false), Some(true)];
        spec.background[2] = [Some(false), Some(true)];
        use_founder(&mut session, name, spec);
    }
    session.punnett_view.marker = Marker::GE;
    let ctx = egui::Context::default();
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(390., 720.));
    let mut time = 0.;
    let mut render = |events| {
        time += 0.05;
        ctx.run(
            egui::RawInput {
                screen_rect: Some(screen),
                time: Some(time),
                events,
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| session.punnett(ui));
            },
        )
    };
    let visible_position = |out: &egui::FullOutput, label: &str, row_y: Option<f32>| {
        out.shapes.iter().find_map(|entry| {
            let egui::Shape::Text(t) = &entry.shape else {
                return None;
            };
            let center = t.pos + t.galley.size() * 0.5;
            (t.galley.text() == label
                && entry.clip_rect.contains(center)
                && row_y.is_none_or(|y| (y - center.y).abs() < 4.))
            .then_some(center)
        })
    };
    let finger = |phase: egui::TouchPhase, pos| {
        let mut events = vec![
            egui::Event::Touch {
                device_id: egui::TouchDeviceId(1),
                id: egui::TouchId(1),
                phase,
                pos,
                force: None,
            },
            egui::Event::PointerMoved(pos),
        ];
        if matches!(phase, egui::TouchPhase::Start | egui::TouchPhase::End) {
            events.push(egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: phase == egui::TouchPhase::Start,
                modifiers: Default::default(),
            });
        }
        if phase == egui::TouchPhase::End {
            events.push(egui::Event::PointerGone);
        }
        events
    };
    let _ = render(vec![]);
    let before = render(vec![]);
    let first_row_y = visible_position(&before, "GG EE", None).unwrap().y;
    assert!(visible_position(&before, "Gg Ee", Some(first_row_y)).is_none());
    let _ = render(finger(
        egui::TouchPhase::Start,
        egui::pos2(345., first_row_y),
    ));
    for x in [306., 240., 175., 108., 42.] {
        let _ = render(finger(egui::TouchPhase::Move, egui::pos2(x, first_row_y)));
    }
    let _ = render(finger(egui::TouchPhase::End, egui::pos2(42., first_row_y)));
    for _ in 0..8 {
        let _ = render(vec![]);
    }
    let scrolled = render(vec![]);
    assert!(
        visible_position(&scrolled, "Разбор клетки", None).is_none(),
        "a swipe opened a cell"
    );
    let last = visible_position(&scrolled, "Gg Ee", Some(first_row_y)).expect("rightmost cell");
    let _ = render(finger(egui::TouchPhase::Start, last));
    let _ = render(finger(egui::TouchPhase::End, last));
    let _ = render(vec![]);
    let open = render(vec![]);
    for label in [
        "Разбор клетки",
        "Строка 1 и столбец 4 дают 25% × 25% = 6,25% от всего потомства.",
        "К решётке",
    ] {
        let text = open
            .shapes
            .iter()
            .find_map(|entry| match &entry.shape {
                egui::Shape::Text(t) if t.galley.text() == label => Some((entry.clip_rect, t)),
                _ => None,
            })
            .unwrap_or_else(|| panic!("missing {label}"));
        let bounds = egui::Rect::from_min_size(text.1.pos, text.1.galley.size());
        assert!(
            screen.contains_rect(bounds) && text.0.contains_rect(bounds),
            "clipped {label}"
        );
    }
}
