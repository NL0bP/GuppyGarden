use super::*;
use guppy_garden::lineage::GenotypeSpec;
use guppy_garden::localization::{Language, with_language};
use rand::{SeedableRng, rngs::StdRng};

fn labels(draw: impl FnOnce(&mut Ui)) -> Vec<String> {
    let ctx = egui::Context::default();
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
