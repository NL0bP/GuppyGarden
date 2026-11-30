use super::*;
use guppy_garden::lineage::GenotypeSpec;
use guppy_garden::localization::{Language, with_language};
use rand::{SeedableRng, rngs::StdRng};

fn labels(draw: impl FnOnce(&mut Ui)) -> Vec<String> {
    let ctx = egui::Context::default();
    ctx.set_fonts(crate::game_fonts());
    let mut draw = Some(draw);
    let frame = ctx.run(egui::RawInput::default(), |ctx| {
        egui::CentralPanel::default().show(ctx, draw.take().unwrap());
    });
    frame
        .shapes
        .into_iter()
        .filter_map(|s| match s.shape {
            egui::Shape::Text(t) => Some(t.galley.text().to_owned()),
            _ => None,
        })
        .collect()
}

#[test]
fn breeding_workbench_only_shows_the_current_pairs_latest_brood() {
    let mut session = LineSession::load(None, true);
    let mut rng = StdRng::seed_from_u64(71);

    for sex in [Sex::Dam, Sex::Sire] {
        session.add(Origin::Stock(Strain::Endler), sex);
    }
    let endler_pair = session.book.family().pair;
    session.book.cross_with_count(4, &mut rng).unwrap();
    let latest_endler_brood = session.book.cross_with_count(5, &mut rng).unwrap();

    with_language(Language::English, || {
        let no_brood = |session: &mut LineSession| {
            let text = labels(|ui| session.tank_details(ui, Study::Gulfstream, 0.));
            assert!(
                text.iter()
                    .any(|label| label.starts_with("This pair has no broods yet."))
            );
            assert!(
                text.iter().all(|label| !label.starts_with("Brood #")),
                "{text:?}"
            );
        };
        let berlin = Origin::Stock(Strain::BerlinHalfBlackRed);
        session.add(berlin, Sex::Dam);
        let berlin_dam = session.book.family().pair[0];
        no_brood(&mut session);
        session.select(endler_pair[0]);
        session.add(berlin, Sex::Sire);
        no_brood(&mut session);
        session.select(berlin_dam);
        let berlin_pair = session.book.family().pair;
        no_brood(&mut session);

        let berlin_brood = session.book.cross_with_count(6, &mut rng).unwrap();
        let text = labels(|ui| session.tank_details(ui, Study::Gulfstream, 0.));
        assert!(text.contains(&format!("Brood #{}", berlin_brood + 1)));

        let family = session.book.active;
        session.open_family_journal(family, berlin_brood);
        session.open_tab(Tab::Tank);
        for id in endler_pair {
            session.select(id);
        }
        let text = labels(|ui| session.tank_details(ui, Study::Gulfstream, 0.));
        assert!(text.contains(&format!("Brood #{}", latest_endler_brood + 1)));
        assert!(!text.contains(&format!("Brood #{}", berlin_brood + 1)));

        session.open_tab(Tab::PairBrood);
        let text = labels(|ui| session.contents(ui, 0.));
        assert!(text.contains(&format!("Brood #{}", latest_endler_brood + 1)));
        assert!(!text.contains(&format!("Brood #{}", berlin_brood + 1)));

        let fry = session.book.broods[latest_endler_brood].first;
        session.select(fry);
        assert!(session.book.family().pair.contains(&fry));
        let text = labels(|ui| session.contents(ui, 0.));
        assert!(text.contains(&format!("Brood #{}", latest_endler_brood + 1)));
        session.open_tab(Tab::Tank);
        no_brood(&mut session);
        for id in endler_pair {
            session.select(id);
        }

        session.open_family_journal(family, berlin_brood);
        let text = labels(|ui| session.show_records(ui, 0.));
        assert!(text.contains(&format!("Brood #{}", berlin_brood + 1)));
        assert_eq!(session.book.family().pair, endler_pair);

        for id in berlin_pair {
            session.select(id);
        }
        session.open_family_journal(family, latest_endler_brood);
        let text = labels(|ui| session.show_records(ui, 0.));
        assert!(text.contains(&format!("Brood #{}", latest_endler_brood + 1)));
        assert_eq!(session.book.family().pair, berlin_pair);
    });
}

#[test]
fn pair_tip_reads_the_planned_father_and_explains_uncertain_parentage() {
    let mut session = LineSession::load(None, true);
    let mut founder = |name, sex, blond| {
        let mut genes = GenotypeSpec::from_strain(Strain::Wild, sex);
        genes.blond = blond;
        let id = session
            .book
            .create_founder(name, genes.build().unwrap())
            .unwrap();
        session.book.select(id).unwrap();
        id
    };
    founder("Dam", Sex::Dam, [false, true]);
    let current = founder("Current sire", Sex::Sire, [false, false]);
    let previous = founder("Earlier sire", Sex::Sire, [true, true]);
    session
        .book
        .cross_with_count(6, &mut StdRng::seed_from_u64(129))
        .unwrap();
    session.book.select(current).unwrap();
    session.book.set_stored().unwrap();
    with_language(Language::English, || {
        let saved = serde_json::to_value(&session.book).unwrap();
        let text = labels(|ui| session.pair_example(ui));
        let line = text.iter().find(|s| s.contains("Each fry")).unwrap();
        assert!(line.contains("Earlier sire") && line.contains("0% chance of +/+"));
        assert!(line.contains("50% chance of carrying") && line.contains("50% chance of a blond"));
        assert_eq!(serde_json::to_value(&session.book).unwrap(), saved);
        session.book.set_group(previous).unwrap();
        let text = labels(|ui| session.pair_example(ui));
        assert!(
            text.iter()
                .any(|s| s.contains("two") && s.contains("father")),
            "{text:?}"
        );
        assert!(text.iter().all(|s| !s.contains('%')));
    });
}

#[test]
fn parent_forecast_switches_language_without_changing_the_pair() {
    let mut session = LineSession::load(None, true);
    session.book.open_study(Study::DorsalSpot);
    let pair = session.book.family().pair;
    for lang in [Language::Russian, Language::English, Language::Russian] {
        with_language(lang, || {
            let [dam, sire] = pair.map(|id| session.book.fish(id).unwrap().genome);
            let expected = forecast(dam, sire);
            let text = labels(|ui| session.mating(ui));
            assert!(
                !expected.is_empty() && expected.iter().all(|line| text.contains(line)),
                "{text:?}"
            );
        });
    }
}

#[test]
fn parent_tip_offers_the_pair_table_when_blond_does_not_segregate() {
    let mut session = LineSession::load(None, true);
    session.book.open_study(Study::WorkshopCross1);
    with_language(Language::English, || {
        let text = labels(|ui| session.pair_example(ui));
        assert!(text.iter().any(|line| line == "Open the table for this pair"));
        assert!(text.iter().all(|line| !line.contains("blond")));
    });
}
