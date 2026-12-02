use super::*;
use guppy_garden::lineage::GenotypeSpec;
use guppy_garden::localization::{Language, with_language};
use rand::{SeedableRng, rngs::StdRng};

fn expanded_text(language: Language, mut draw: impl FnMut(&mut Ui)) -> String {
    with_language(language, || {
        let ctx = egui::Context::default();
        ctx.memory_mut(|memory| memory.set_everything_is_visible(true));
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
fn inspector_hides_fsh_export_for_standard_and_editor_fish() {
    let mut session = LineSession::load(None, false);
    let standard = session.book.family().pair[0];
    let genome = session.book.fish(standard).unwrap().genome;
    let designed = session.book.create_founder("Editor fish", genome).unwrap();
    for id in [standard, designed] {
        let text = expanded_text(Language::Russian, |ui| session.inspector(ui, id, 0.));
        assert!(text.contains("Вид сбоку"));
        assert!(!text.contains("Экспорт рыбы (.fsh)"), "fish {id}");
    }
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
