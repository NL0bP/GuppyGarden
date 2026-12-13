use super::*;
use guppy_garden::{breeding_room::Origin, lineage::Genome};
use rand::{SeedableRng, rngs::StdRng};

#[test]
fn background_estimate_sources_match_the_line_and_sex_in_the_comparison() {
    use guppy_garden::localization::{Language, with_language};

    let mut book = BreedingRoom::default();
    with_language(Language::English, || {
        for (strain, male_source, female_source) in [
            (Strain::PearlLemon, "photo 22 · OT-175", None),
            (Strain::PearlGold, "photo 23 · OT-176", None),
            (Strain::PearlGrey, "photo 24 · OT-177", None),
            (Strain::Wild, "fig. 1C · OT-218", Some("fig. 1D · OT-218")),
            (Strain::WildDoubleSword, "5:05 · OT-162", None),
            (Strain::WildLowerSword, "5:13 · OT-163", None),
        ] {
            let sire = book.introduce(Origin::Stock(strain), Sex::Sire);
            let dam = book.introduce(Origin::Stock(strain), Sex::Dam);
            let ctx = egui::Context::default();
            let output = estimate_comparison_frame(&ctx, &book, [sire, dam], Vec::new());
            let male = format!("{male_source} · male, side view");
            assert!(estimate_comparison_text(&output, &male).is_some(), "{strain:?}");
            if let Some(female_source) = female_source {
                let female = format!("{female_source} · female, side view");
                assert!(estimate_comparison_text(&output, &female).is_some(), "{strain:?}");
            } else {
                assert!(estimate_comparison_text(
                    &output,
                    "No identifiable female photo is available for this line.",
                ).is_some(), "{strain:?}");
            }
            assert!(estimate_comparison_text(
                &output,
                "Storozhev, final table 1 · 16 combinations",
            ).is_some(), "{strain:?}");
        }
    });
}

#[test]
fn background_estimate_sources_open_the_packaged_frame_and_exclude_descendants_and_imports() {
    use guppy_garden::localization::{Language, with_language};

    let mut book = BreedingRoom::default();
    let sire = book.introduce(Origin::Stock(Strain::WildDoubleSword), Sex::Sire);
    let dam = book.introduce(Origin::Stock(Strain::WildDoubleSword), Sex::Dam);
    book.select(sire).unwrap();
    book.select(dam).unwrap();
    let brood = book
        .cross_with_count(1, &mut StdRng::seed_from_u64(3))
        .unwrap();
    let child = book.broods[brood].first;
    let imported = book.import_fsh(&book.export_fsh(child).unwrap()).unwrap();
    with_language(Language::Russian, || {
        let ctx = egui::Context::default();
        let source_label = "5:05 · OT-162 · самец сбоку";
        for (label, url) in [
            (source_label, "https://nl0bp.github.io/GuppyGarden/visual-review/atlas-103/sources/056-sire.webp"),
            ("Сторожев, итоговая таблица 1", "https://nl0bp.github.io/GuppyGarden/visual-review/background-table.png"),
        ] {
            let founder_frame = estimate_comparison_frame(&ctx, &book, [sire, dam], Vec::new());
            let pos = estimate_comparison_text(&founder_frame, label)
                .expect("source beside founders' estimates");
            for pressed in [true, false] {
                let output = estimate_comparison_frame(
                    &ctx,
                    &book,
                    [sire, dam],
                    vec![
                        egui::Event::PointerMoved(pos),
                        egui::Event::PointerButton {
                            pos,
                            pressed,
                            button: egui::PointerButton::Primary,
                            modifiers: Default::default(),
                        },
                    ],
                );
                if !pressed {
                    assert!(output.platform_output.commands.iter().any(|command| matches!(
                        command,
                        egui::OutputCommand::OpenUrl(target) if target.url == url && target.new_tab
                    )), "{label}");
                }
            }
        }

        let output = estimate_comparison_frame(&ctx, &book, [child, imported], Vec::new());
        assert!(estimate_comparison_text(&output, "M*M* G*G* E*E* X*X*").is_some());
        assert!(estimate_comparison_text(&output, source_label).is_none());
        assert!(estimate_comparison_text(&output, "Сторожев, итоговая таблица 1").is_none());
    });
}

fn estimate_comparison_frame(
    ctx: &egui::Context,
    book: &BreedingRoom,
    subjects: [FishId; 2],
    events: Vec<egui::Event>,
) -> egui::FullOutput {
    let mut table = SelectionTable {
        compared: subjects.map(Some),
        ..Default::default()
    };
    ctx.run(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(1040., 1600.))),
            events,
            ..Default::default()
        },
        |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| table.comparison(ui, book, 0.));
        },
    )
}

fn estimate_comparison_text(output: &egui::FullOutput, expected: &str) -> Option<egui::Pos2> {
    output.shapes.iter().find_map(|item| match &item.shape {
        egui::Shape::Text(text) if text.galley.text().contains(expected) => {
            Some(text.pos + text.galley.size() * 0.5)
        }
        _ => None,
    })
}

#[test]
fn four_locus_queries_preserve_allele_case_and_treat_only_search_question_marks_as_wildcards() {
    for (query, observed, result) in [
        ("MM ?? Ee xx", "MM Gg Ee xx", true),
        ("MM??EeXX", "MM Gg Ee xx", false),
        ("mM ?? eE ??", "Mm Gg Ee Xx", true),
        ("M? ?? ?? ??", "?? GG Ee Xx", false),
        ("?m ?? ?? ??", "m? GG Ee Xx", true),
        ("MM GG EE YY", "MM GG EE XX", false),
        ("MM G", "MM GG EE XX", false),
        ("", "?? ?? ?? ??", true),
    ] {
        assert_eq!(
            filters::Formula::parse(query).matches(observed),
            result,
            "{query}: {observed}"
        );
    }
}

#[test]
fn offspring_formula_combines_loci_and_ignores_estimates_at_wildcards() {
    use guppy_garden::{
        lineage::GenotypeSpec,
        localization::{Language, with_language},
    };

    let mut carrier = GenotypeSpec::from_strain(Strain::BackgroundGrey, Sex::Dam);
    carrier.background = [[Some(false), Some(true)]; 4];
    let chance = |query: &str, first: &GenotypeSpec, second: &GenotypeSpec| {
        OffspringTarget::from_query(&Formula::parse(query))
            .unwrap()
            .chance(first, second)
    };
    with_language(Language::Russian, || {
        assert_eq!(chance("mm gg ee xx", &carrier, &carrier).label(), "0,390625%");
    });
    with_language(Language::English, || {
        assert_eq!(chance("m? gg ?? XX", &carrier, &carrier).label(), "4.6875%");
        let mut estimated = GenotypeSpec::from_strain(Strain::Wild, Sex::Dam);
        estimated.background[2] = [Some(true); 2];
        let mut unknown = carrier;
        unknown.background = [[None; 2]; 4];
        assert_eq!(chance("?? ?? e? ??", &estimated, &unknown).label(), "100%");
        assert_eq!(chance("?? ?? ?? ??", &estimated, &unknown).label(), "100%");
    });
}

#[test]
fn offspring_formula_ranks_candidates_and_recalculates_when_the_active_parent_changes() {
    use guppy_garden::{
        lineage::GenotypeSpec,
        localization::{Language, with_language},
    };

    fn founder(book: &mut BreedingRoom, name: &str, sex: Sex, locus: [Option<bool>; 2]) -> FishId {
        let mut genotype = GenotypeSpec::from_strain(Strain::BackgroundGrey, sex);
        genotype.background = [[None; 2]; 4];
        genotype.background[2] = locus;
        book.create_founder(name, genotype.build().unwrap()).unwrap()
    }

    let mut session = LineSession::load(None, false);
    let book = &mut session.book;
    let dam = founder(book, "Anna", Sex::Dam, [Some(true); 2]);
    let other_dam = founder(book, "Dora", Sex::Dam, [Some(false); 2]);
    let certain = founder(book, "Certain", Sex::Sire, [Some(true); 2]);
    let half = founder(book, "Half", Sex::Sire, [Some(false), Some(true)]);
    let impossible = founder(book, "Impossible", Sex::Sire, [Some(false); 2]);
    let unknown = founder(book, "Unknown", Sex::Sire, [None; 2]);
    let estimated = book.introduce(Origin::Stock(Strain::PearlLemon), Sex::Sire);
    book.select(dam).unwrap();
    session.selection.filter.sex = Some(Sex::Sire);

    let ctx = egui::Context::default();
    let frame = |session: &mut LineSession, events| {
        ctx.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    vec2(1040., 1800.),
                )),
                events,
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| session.selection_table(ui, 0.));
            },
        )
    };
    let has_text = |frame: &egui::FullOutput, expected: &str| {
        frame.shapes.iter().any(|item| matches!(
            &item.shape, egui::Shape::Text(text) if text.galley.text().contains(expected)
        ))
    };
    with_language(Language::English, || {
        let before = frame(&mut session, Vec::new());
        let pos = before
            .shapes
            .iter()
            .find_map(|item| match &item.shape {
                egui::Shape::Text(text) if text.galley.text() == "?? ?? ee ??" => {
                    Some(text.pos + text.galley.size() * 0.5)
                }
                _ => None,
            })
            .expect("the selection form has a separate offspring formula input");
        for pressed in [true, false] {
            frame(
                &mut session,
                vec![
                    egui::Event::PointerMoved(pos),
                    egui::Event::PointerButton {
                        pos,
                        pressed,
                        button: egui::PointerButton::Primary,
                        modifiers: Default::default(),
                    },
                ],
            );
        }
        let ranked = frame(&mut session, vec![egui::Event::Text("?? ?? ee ??".into())]);
        let ids = [certain, half, impossible, unknown, estimated];
        let ranked_candidates = |session: &LineSession| {
            session
                .selection
                .page_ids()
                .filter(|id| ids.contains(id))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            ranked_candidates(&session),
            [estimated, certain, half, impossible, unknown]
        );
        for expected in [
            "Offspring chance · 100%",
            "Offspring chance · 50%",
            "Offspring chance · 0%",
            "Unknown · unrecorded alleles",
            "uses estimated alleles",
            "With Anna",
        ] {
            assert!(has_text(&ranked, expected), "{expected}");
        }
        assert!(
            !session
                .selection
                .page_ids()
                .any(|id| id == dam || id == other_dam)
        );

        session.book.select(other_dam).unwrap();
        let reranked = frame(&mut session, Vec::new());
        assert_eq!(
            ranked_candidates(&session),
            [estimated, unknown, impossible, half, certain]
        );
        assert!(has_text(&reranked, "With Dora"));
        assert!(!has_text(&reranked, "Unknown · unrecorded alleles"));
        assert!(!has_text(&reranked, "Offspring chance · 100%"));
        assert!(!has_text(&reranked, "Offspring chance · 50%"));

        session.selection.filter.formula = "?? ?? Ee ??".into();
        frame(&mut session, Vec::new());
        assert_eq!(ranked_candidates(&session), [half]);
    });
}

#[test]
fn visible_blond_and_hidden_carriers_can_be_selected_separately_from_all_fry() {
    let mut book = BreedingRoom::default();
    let blond = book.introduce(Origin::Stock(Strain::Blond), Sex::Dam);
    let wild = book.introduce(Origin::Stock(Strain::Wild), Sex::Sire);
    book.select(blond).unwrap();
    book.select(wild).unwrap();
    let litter = book.cross(&mut StdRng::seed_from_u64(27)).unwrap();
    let born: Vec<_> = book.broods[litter].ids().collect();
    assert!(born.iter().all(|&id| !book.fish(id).unwrap().kept));
    let mut table = SelectionTable::default();
    table.filter.blond = Blond::Carrier;
    table.refresh(&book);
    assert_eq!(table.results, born);
    table.filter.blond = Blond::Visible;
    table.refresh(&book);
    assert_eq!(table.results, [blond]);
    table.filter.blond = Blond::Ordinary;
    table.refresh(&book);
    assert!(!table.results.contains(&blond) && born.iter().all(|id| table.results.contains(id)));
}

#[test]
fn visible_motifs_sex_form_thresholds_and_standard_are_applied_together() {
    let mut book = BreedingRoom::default();
    let sire = book.introduce(Origin::Stock(Strain::YellowPearl), Sex::Sire);
    book.introduce(Origin::Stock(Strain::YellowPearl), Sex::Dam);
    book.introduce(Origin::Stock(Strain::PearlGold), Sex::Sire);
    let look = book.fish(sire).unwrap().look();
    let mut table = SelectionTable {
        filter: Filters {
            sex: Some(Sex::Sire),
            marks: PEARL | GOLD_PEDUNCLE,
            form: Some(look.tail_form),
            angle: look.tail_angle,
            quality: look.tail_quality,
            ..Default::default()
        },
        ..Default::default()
    };
    table.refresh(&book);
    assert_eq!(table.results, [sire]);
    table.filter.angle += 1;
    table.refresh(&book);
    assert!(table.results.is_empty());
    table.filter.angle -= 1;
    table.filter.quality += 1;
    table.refresh(&book);
    assert!(table.results.is_empty());
    let triangle = book.introduce(Origin::Form(TailForm::Triangle), Sex::Sire);
    table.filter = Filters {
        standard: Some(TailForm::Triangle),
        grade: StandardFilter::Meets,
        ..Default::default()
    };
    table.refresh(&book);
    assert!(table.results.contains(&triangle) && !table.results.contains(&sire));
}

#[test]
fn newest_pages_cover_all_fish_across_families_and_reset_when_the_filter_changes() {
    let mut room = BreedingRoom::default();
    let mut table = SelectionTable::default();
    table.refresh(&room);
    let initial = room.stock.len();
    let mut rng = StdRng::seed_from_u64(54);
    for _ in 0..4 {
        room.cross(&mut rng).unwrap();
    }
    room.branch("Другая семья").unwrap();
    room.cross(&mut rng).unwrap();
    table.refresh(&room);
    let total = room.stock.len();
    assert!(total > initial + PAGE_SIZE);
    let top: Vec<_> = table.page_ids().collect();
    assert_eq!(top.len(), PAGE_SIZE);
    assert_eq!(top[0] as usize, total);
    table.page = 1;
    let second: Vec<_> = table.page_ids().collect();
    assert_eq!(second[0], top[0] - PAGE_SIZE as FishId);
    table.filter.sex = Some(Sex::Dam);
    table.refresh(&room);
    assert_eq!(table.page, 0);
    assert!(
        table
            .results
            .iter()
            .all(|&id| room.fish(id).unwrap().sex == Sex::Dam)
    );
}

#[test]
fn two_comparison_slots_survive_filtering_and_allow_an_explicit_replacement() {
    let mut table = SelectionTable::default();
    table.compare(1);
    table.compare(2);
    assert_eq!(table.compared, [Some(1), Some(2)]);
    table.next_slot = 0;
    table.compare(3);
    assert_eq!(table.compared, [Some(3), Some(2)]);
    table.filter.sex = Some(Sex::Dam);
    table.refresh(&BreedingRoom::default());
    assert_eq!(table.compared, [Some(3), Some(2)]);
    table.compare(2);
    assert_eq!(table.compared, [Some(3), None]);
}

#[test]
fn comparison_shows_the_tail_colours_expressed_by_each_background() {
    use guppy_garden::{
        lineage::GenotypeSpec,
        localization::{Language, with_language},
    };

    let mut room = BreedingRoom::default();
    let mut model = GenotypeSpec::from_strain(Strain::Marlboro, Sex::Sire);
    model.background = [[Some(false); 2]; 4];
    let red = room.create_founder("Red tail", model.build().unwrap()).unwrap();
    model.background = [
        [Some(true); 2],
        [Some(true); 2],
        [Some(false); 2],
        [Some(true); 2],
    ];
    let pink = room.create_founder("Pink tail", model.build().unwrap()).unwrap();

    let mut table = SelectionTable::default();
    table.compare(red);
    table.compare(pink);
    with_language(Language::Russian, || {
        let frame = egui::Context::default().run(Default::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                table.comparison(ui, &room, 0.);
            });
        });
        for expected in ["Хвост · красный", "Хвост · розовый"] {
            assert!(frame.shapes.iter().any(|item| matches!(
                &item.shape, egui::Shape::Text(text) if text.galley.text() == expected
            )), "{expected}");
        }
        for id in [red, pink] {
            let look = room.fish(id).unwrap().look();
            let [r, g, b] = look.cover_pigments.shade(look.fin);
            let expected = egui::Color32::from_rgb(r, g, b);
            assert!(frame.shapes.iter().any(|item| matches!(
                &item.shape, egui::Shape::Rect(rect) if rect.fill == expected
            )), "{expected:?}");
        }
    });
}

#[test]
fn selection_filters_use_the_same_adult_measurements_as_inspection() {
    use guppy_garden::localization::{Language, with_language};

    let mut room = BreedingRoom::default();
    let sex = Sex::Sire;
    let id = room
        .create_founder(
            "Photographed contour",
            Genome::founder(Strain::HalfBlackBlue, sex),
        )
        .unwrap();
    let fish = room.fish(id).unwrap();
    let nominal = fish.look();
    let measured = fish_art::inspection_measurements(sex, nominal, fish_art::BroodAge::ADULT).look;
    assert_ne!(nominal.dorsal_length_pct, measured.dorsal_length_pct);
    with_language(Language::English, || {
        let output = estimate_comparison_frame(
            &egui::Context::default(),
            &room,
            [id, room.family().pair[0]],
            Vec::new(),
        );
        let label = format!("Dorsal fin · length {}%", measured.dorsal_length_pct);
        assert!(estimate_comparison_text(&output, &label).is_some(), "{label}");
    });

    let length = measured.dorsal_length_pct;
    let mut table = SelectionTable {
        filter: Filters {
            sex: Some(sex),
            measurements: [None, None, None, Some((length, length))],
            ..Default::default()
        },
        ..Default::default()
    };
    table.refresh(&room);
    assert!(
        table.results.contains(&id),
        "inspected dorsal length {}%, nominal {}%",
        measured.dorsal_length_pct,
        nominal.dorsal_length_pct,
    );

    let nominal_length = nominal.dorsal_length_pct;
    table.filter.measurements[3] = Some((nominal_length, nominal_length));
    table.refresh(&room);
    assert!(!table.results.contains(&id));
}

#[test]
fn adult_body_and_dorsal_ranges_include_the_endpoints_and_combine_with_other_filters() {
    let room = BreedingRoom::default();
    let fish = room.fish(room.family().pair[0]).unwrap();
    let look = fish_art::inspection_measurements(fish.sex, fish.look(), fish_art::BroodAge::ADULT).look;
    let measured = [
        look.body_length_mm,
        look.body_depth_pct,
        look.dorsal_height_pct,
        look.dorsal_length_pct,
    ];
    let mut filter = Filters {
        sex: Some(fish.sex),
        measurements: measured.map(|v| Some((v, v))),
        ..Default::default()
    };
    assert!(filter.matches(fish, &filters::Formula::Any));
    for (i, v) in measured.into_iter().enumerate() {
        filter.measurements[i] = Some((v + 1, 100));
        assert!(
            !filter.matches(fish, &filters::Formula::Any),
            "lower limit of measure {i} ignored"
        );
        filter.measurements[i] = Some((0, v - 1));
        assert!(
            !filter.matches(fish, &filters::Formula::Any),
            "upper limit of measure {i} ignored"
        );
        filter.measurements[i] = Some((v, v));
    }
}

#[test]
fn result_buttons_compare_named_specimens_and_use_the_actual_selected_parent_and_inspector() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let mut session = LineSession::load(None, false);
    let first = session
        .book
        .introduce(Origin::Stock(Strain::MoscowBlack), Sex::Sire);
    let second = session
        .book
        .introduce(Origin::Stock(Strain::HalfBlackWhite), Sex::Dam);
    let ctx = egui::Context::default();
    let frame = |session: &mut LineSession, events: Vec<egui::Event>| {
        ctx.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    vec2(1040., 1500.),
                )),
                events,
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| session.selection_table(ui, 0.));
            },
        )
    };
    let click = |session: &mut LineSession, label: &str| {
        let out = frame(session, vec![]);
        let pos = out
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                egui::Shape::Text(t) if t.galley.text() == label => {
                    Some(t.pos + t.galley.size() * 0.5)
                }
                _ => None,
            })
            .unwrap_or_else(|| panic!("missing selection action {label}"));
        for pressed in [true, false] {
            frame(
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
            );
        }
    };
    click(&mut session, "Сравнить");
    click(&mut session, "Сравнить");
    assert_eq!(session.selection.compared, [Some(second), Some(first)]);
    let output = frame(&mut session, vec![]);
    let labels: Vec<_> = output
        .shapes
        .iter()
        .filter_map(|s| match &s.shape {
            egui::Shape::Text(t) => Some(t.galley.text()),
            _ => None,
        })
        .collect();
    assert!(labels.contains(&"Телосложение и спинной плавник") && labels.contains(&"Генотип"));
    click(&mut session, "Выбрать в пару");
    assert_eq!(session.book.family().pair[Sex::Dam.slot()], second);
    click(&mut session, "Осмотр");
    assert_eq!(session.focus, Some(second));
}
