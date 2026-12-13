use super::*;
use guppy_garden::breeding_room::FshExchange;
use guppy_garden::breeding_room::{FishFile, RoeExchange};
use guppy_garden::lineage::GenotypeSpec;
use guppy_garden::localization::{Language, with_language};
use rand::{SeedableRng, rngs::StdRng};

#[test]
fn appearance_editor_preserves_heterozygous_genome_without_edits() {
    let mut session = LineSession::load(None, false);
    let id = session.book.family().pair[0];
    let before = session.book.fish(id).unwrap().genome;
    session.edit_specimen(id);
    let ctx = egui::Context::default();
    ctx.set_fonts(crate::game_fonts());
    let frame = ctx.run(Default::default(), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| session.genotype_editor(ui, 0.));
    });
    assert!(!frame.shapes.iter().any(|s| matches!(&s.shape, egui::Shape::Text(t)
        if matches!(t.galley.text(), "Сохранить модель" | "Save model" | "Открыть фото" | "Open photo"))));
    assert_eq!(session.editor.spec.build().unwrap(), before);
}

#[test]
fn appearance_editor_shows_live_description_measurements_and_standard_comparison() {
    let mut session = LineSession::load(None, false);
    let mut editor = super::editor::AtlasEditor::new(&session.catalogue, Strain::BackgroundGrey, Sex::Dam);
    let text = with_language(Language::Russian, || labels(|ui| { editor.show_studio(ui, 0., &mut session.catalogue, &session.guide); }));
    assert!(
        text.iter()
            .any(|line| line.contains("·") && (line.contains("мм") || line.contains("mm")))
    );
    assert!(
        text.iter()
            .any(|line| line.contains("Сравнение с выставочным стандартом"))
    );
}

#[test]
fn appearance_editor_shows_standard_reference_for_every_visual_measure() {
    let mut session = LineSession::load(None, false);
    let mut editor = super::editor::AtlasEditor::new(&session.catalogue, Strain::BackgroundGrey, Sex::Dam);
    editor.standard = TailForm::Fan;
    let text = with_language(Language::Russian, || {
        labels(|ui| { editor.show_studio(ui, 0., &mut session.catalogue, &session.guide); })
    });
    assert!(
        text.iter().any(|line| line.contains("Сравнение с выставочным стандартом")),
        "{text:?}"
    );
    assert!(text.iter().any(|line| line.contains("Длина корпуса")), "{text:?}");
    assert!(text.iter().any(|line| line.contains("Длина хвоста")), "{text:?}");
    assert!(text.iter().any(|line| line.contains("Угол хвоста")), "{text:?}");
    assert!(text.iter().any(|line| line.contains("Высота спинного")), "{text:?}");
    assert!(text.iter().any(|line| line.contains("Длина спинного")), "{text:?}");
    assert!(text.iter().any(|line| line.contains("Анальный плавник")), "{text:?}");
    assert!(text.iter().any(|line| line.contains("Грудные плавники")), "{text:?}");
    assert!(text.iter().any(|line| line.contains("Брюшные плавники")), "{text:?}");
    assert!(text.iter().any(|line| line.contains("Веерохвостая")), "{text:?}");
}

#[test]
fn appearance_editor_saves_a_breedable_founder_with_edited_genome() {
    let mut session = LineSession::load(None, false);
    session
        .editor
        .spec
        .set_visual_measure(guppy_garden::lineage::VisualMeasure::AnalScale, 140)
        .unwrap();
    let id = session.save_editor_founder().unwrap();
    let fish = session.book.fish(id).unwrap();
    assert_eq!(
        fish.genome
            .genotype()
            .visual_measure(guppy_garden::lineage::VisualMeasure::AnalScale),
        [140, 140]
    );
    assert!(session.book.family().pair.contains(&id));
    assert!(
        session
            .book
            .cross_with_count(1, &mut StdRng::seed_from_u64(121))
            .is_ok()
    );
}

#[test]
fn appearance_editor_slider_refreshes_measurements_and_standard_values() {
    let mut session = LineSession::load(None, false);
    let mut editor = super::editor::AtlasEditor::new(&session.catalogue, Strain::BackgroundGrey, Sex::Dam);
    let measure = guppy_garden::lineage::VisualMeasure::TailLength;
    editor.standard = TailForm::Fan;
    editor.spec.set_tail_form(TailForm::Fan);
    super::editor::set_displayed_measure(&mut editor.spec, measure, 25);
    let before = with_language(Language::English, || {
        labels(|ui| { editor.show_studio(ui, 0., &mut session.catalogue, &session.guide); })
    });
    super::editor::set_displayed_measure(&mut editor.spec, measure, 80);
    assert_eq!(super::editor::displayed_measure(&editor.spec, measure), 80);
    let after = with_language(Language::English, || {
        labels(|ui| { editor.show_studio(ui, 0., &mut session.catalogue, &session.guide); })
    });
    assert_ne!(before, after);
    assert!(after.iter().any(|line| line.contains("80")), "{after:?}");
    assert!(
        after
            .iter()
            .any(|line| line.contains("Compared") || line.contains("standard"))
    );
}

#[test]
fn designed_founder_fsh_roundtrip_preserves_visual_genome() {
    let mut room = BreedingRoom::default();
    let mut spec = GenotypeSpec::from_strain(Strain::Wild, Sex::Dam);
    spec.set_visual_measure(guppy_garden::lineage::VisualMeasure::AnalScale, 175).unwrap();
    spec.set_body_color([180, 220, 150]);
    let genome = spec.build().unwrap();
    let id = room.create_founder("Editor fish", genome).unwrap();
    let bytes = room.export_fsh(id).unwrap().encode().unwrap();
    assert!(bytes.starts_with(b"GGFSH 7\n"));
    let FishFile::Fsh(file) = FishFile::decode(&bytes).unwrap() else { panic!("expected FSH") };
    assert_eq!(file.genome(), genome);
    assert_eq!(file.genome().appearance(Sex::Dam).anal_scale_pct, 175);
}

#[test]
fn roe_roundtrip_preserves_inherited_visual_measures() {
    let mut source = BreedingRoom::default();
    source.set_nursery_owner("Marina").unwrap();
    let mut dam_spec = GenotypeSpec::from_strain(Strain::Wild, Sex::Dam);
    dam_spec.set_visual_measure(guppy_garden::lineage::VisualMeasure::AnalScale, 70).unwrap();
    let mut sire_spec = GenotypeSpec::from_strain(Strain::Wild, Sex::Sire);
    sire_spec.set_visual_measure(guppy_garden::lineage::VisualMeasure::AnalScale, 160).unwrap();
    let dam = source.create_founder("Edited dam", dam_spec.build().unwrap()).unwrap();
    let sire = source.create_founder("Edited sire", sire_spec.build().unwrap()).unwrap();
    source.select(dam).unwrap();
    source.select(sire).unwrap();
    let brood = source.cross_with_count(8, &mut StdRng::seed_from_u64(512)).unwrap();
    let original = source.broods[brood].ids().map(|id| source.fish(id).unwrap().genome).collect::<Vec<_>>();
    let bytes = source.export_roe(brood, false).unwrap().encode().unwrap();
    assert!(bytes.starts_with(b"GGROE 5\n"));
    let decoded = RoeExchange::decode(&bytes).unwrap();
    let mut receiver = BreedingRoom::default();
    let ids = receiver.import_roe(decoded).unwrap();
    let restored = ids.map(|id| receiver.fish(id).unwrap().genome).collect::<Vec<_>>();
    assert_eq!(restored, original);
    assert!(restored.iter().all(|genome| genome.valid()));
}

#[test]
fn old_fsh_and_roe_versions_default_new_fin_scales() {
    let genome = BreedingRoom::default().fish(BreedingRoom::default().family().pair[0]).unwrap().genome;
    let mut fsh = serde_json::to_value(FshExchange::new("Legacy", genome, None).unwrap()).unwrap();
    let morphology = fsh["genome"]["morphology"].as_object_mut().unwrap();
    morphology.remove("anal_scale");
    morphology.remove("pectoral_scale");
    morphology.remove("pelvic_scale");
    let mut fsh_bytes = b"GGFSH 3\n".to_vec();
    fsh_bytes.extend(serde_json::to_vec(&fsh).unwrap());
    let FishFile::Fsh(legacy_fsh) = FishFile::decode(&fsh_bytes).unwrap() else { panic!("expected legacy FSH") };
    assert_eq!(legacy_fsh.genome().appearance(Sex::Dam).pelvic_scale_pct, 100);

    let mut room = BreedingRoom::default();
    room.set_nursery_owner("Marina").unwrap();
    let brood = room.cross_with_count(1, &mut StdRng::seed_from_u64(8)).unwrap();
    let bytes = room.export_roe(brood, false).unwrap().encode().unwrap();
    let mut roe: serde_json::Value = serde_json::from_slice(&bytes[b"GGROE 5\n".len()..]).unwrap();
    for fry in roe["fry"].as_array_mut().unwrap() {
        let morphology = fry["morphology"].as_object_mut().unwrap();
        morphology.remove("anal_scale");
        morphology.remove("pectoral_scale");
        morphology.remove("pelvic_scale");
    }
    let mut legacy_roe = b"GGROE 4\n".to_vec();
    legacy_roe.extend(serde_json::to_vec(&roe).unwrap());
    let mut receiver = BreedingRoom::default();
    let ids = receiver.import_roe(RoeExchange::decode(&legacy_roe).unwrap()).unwrap();
    assert!(ids.into_iter().all(|id| receiver.fish(id).unwrap().genome.appearance(Sex::Dam).anal_scale_pct == 100));
}

#[test]
fn returning_to_a_birth_variant_restores_pair_brood_and_keeps_the_new_pair() {
    let mut session = LineSession::load(None, false);
    let parents = session
        .book
        .cross_with_count(24, &mut StdRng::seed_from_u64(0))
        .unwrap();
    let source = session.book.broods[parents].first + 5;
    assert!(session.book.birth_variation(source).is_some());
    session.book.select(source).unwrap();
    let brood = session
        .book
        .cross_with_count(4, &mut StdRng::seed_from_u64(42))
        .unwrap();
    let offspring = session.book.broods[brood].first;
    let offspring_sex = session.book.fish(offspring).unwrap().sex;

    session.open_tab(Tab::PairBrood);
    session.focus = Some(source);
    session.open_variant_offspring(source, offspring);
    assert_eq!(session.variant_return_source(offspring), Some(source));
    assert_eq!(session.variant_return_source(source), None);

    session.select(offspring);
    assert!(matches!(session.tab, Tab::Brood));
    assert_eq!(session.shown_brood, Some(brood));
    let new_pair = session.book.family().pair;
    assert_eq!(new_pair[offspring_sex.slot()], offspring);

    session.return_to_birth_variant(offspring);
    assert_eq!(session.focus, Some(source));
    assert!(matches!(session.tab, Tab::PairBrood));
    assert_eq!(session.book.family().pair, new_pair);
    assert!(session.variant_return.is_none());
    assert!(session.brood_aquarium.is_none());
}

#[cfg(all(
    feature = "variation-preview",
    debug_assertions,
    not(target_arch = "wasm32")
))]
#[test]
fn preview_cross_has_more_variants_with_no_save_or_export_controls() {
    let mut session = LineSession::load(None, false);
    session.open_start_page();
    session.enable_variation_preview();
    assert!(matches!(session.tab, Tab::Tank));
    session.litter_size = Some(120);
    let index = session
        .cross_selected(&mut StdRng::seed_from_u64(42))
        .unwrap();
    let changes_in = |book: &BreedingRoom, index: usize| {
        book.broods[index]
            .ids()
            .filter(|&id| {
                let genome = book.fish(id).unwrap().genome;
                !serde_json::to_value(genome).unwrap()["selection"]["fin_variation"].is_null()
            })
            .count()
    };
    assert!((45..=75).contains(&changes_in(&session.book, index)));
    let mut regular = BreedingRoom::default();
    let regular_index = regular
        .cross_with_count(120, &mut StdRng::seed_from_u64(42))
        .unwrap();
    assert!(changes_in(&regular, regular_index) < 10);
    assert!(session.book.has_inherited_patterns());
    assert!(session.book.valid());
    assert!(session.file.is_none());

    let id = session.book.broods[index].ids().next().unwrap();
    assert!(session.book.can_export_fsh(id));
    let ctx = egui::Context::default();
    let output = ctx.run(Default::default(), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            session.fsh_export(ui, id);
            session.roe_export(ui, index, 0);
        });
    });
    assert!(
        !output
            .shapes
            .iter()
            .any(|shape| matches!(shape.shape, egui::Shape::Text(_)))
    );
}

#[test]
fn roe_export_allows_entering_the_first_owner_name() {
    let mut session = LineSession::load(None, true);
    let ctx = egui::Context::default();
    ctx.set_fonts(crate::game_fonts());
    ctx.style_mut(|style| style.animation_time = 0.0);

    let frame = |session: &mut LineSession, events| {
        ctx.run(
            egui::RawInput {
                events,
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| session.roe_export(ui, 0, 0));
            },
        )
    };
    let click = |session: &mut LineSession, label: &str| {
        let output = frame(session, Vec::new());
        let pos = output
            .shapes
            .iter()
            .find_map(|item| match &item.shape {
                egui::Shape::Text(text) if text.galley.text() == label => {
                    Some(text.pos + text.galley.size() / 2.)
                }
                _ => None,
            })
            .unwrap_or_else(|| panic!("expected control {label}"));
        for pressed in [true, false] {
            frame(
                session,
                vec![
                    egui::Event::PointerMoved(pos),
                    egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: Default::default(),
                    },
                ],
            );
        }
    };

    with_language(Language::English, || {
        click(&mut session, "Export roe (.roe)");
        click(&mut session, "Name or nickname");
        frame(&mut session, vec![egui::Event::Text("Marina".into())]);
        click(&mut session, "Save name");
        assert_eq!(session.book.nursery_owner(), Some("Marina"));
        let output = frame(&mut session, Vec::new());
        assert!(output.shapes.iter().any(|item| {
            matches!(&item.shape, egui::Shape::Text(text) if text.galley.text() == "Sender name")
        }));
    });
}

#[test]
fn fish_files_open_original_roe_in_preview_only() {
    let mut session = LineSession::load(None, true);
    let mut bytes = vec![0_u8; 1548];
    bytes[0] = 0x20;
    for (field, byte) in bytes[4..].iter_mut().zip(b"MAXINE MAXIS") {
        *field = byte.rotate_left(4);
    }
    let stock = session.book.stock.len();
    with_language(Language::English, || {
        session.preview_roe(&bytes);
        let text = labels(|ui| session.roe_controls(ui));
        assert!(
            text.iter().any(|label| label.contains("MAXINE MAXIS")),
            "{text:?}"
        );
        session.confirm_roe();
        assert_eq!(session.book.stock.len(), stock);
    });
}

#[test]
fn fish_files_open_a_native_fish_by_drop_and_save_it_after_confirmation() {
    let directory = tempfile::tempdir().unwrap();
    let slot = directory.path().join("lines.json");
    let mut session = LineSession::load(Some(slot.clone()), true);
    let source = BreedingRoom::default();
    let genome = source.fish(source.family().pair[1]).unwrap().genome;
    let bytes = FshExchange::new("Milk White", genome, None)
        .unwrap()
        .encode()
        .unwrap();
    let path = directory.path().join("milk-white.fish");
    std::fs::write(&path, bytes).unwrap();
    let stock = session.book.stock.len();

    with_language(Language::English, || {
        let text = labels_with_input(
            egui::RawInput {
                dropped_files: vec![egui::DroppedFile {
                    path: Some(path),
                    ..Default::default()
                }],
                ..Default::default()
            },
            |ui| session.roe_controls(ui),
        );
        assert!(
            text.iter()
                .any(|label| label.contains("Guppy Garden fish · Milk White")),
            "{text:?}"
        );
        assert_eq!(session.book.stock.len(), stock);
        assert!(!slot.exists());

        session.confirm_roe();
        let id = (stock + 1) as FishId;
        assert_eq!(session.focus, Some(id));
        session.confirm_roe();
        let (reopened, _) = storage::load_lines(&slot).unwrap();
        assert_eq!(reopened.stock.len(), stock + 1);
        assert_eq!(reopened.fish(id).unwrap().genome, genome);
        assert!(reopened.is_fsh_import(id));
        let text = labels(|ui| session.roe_controls(ui));
        assert!(text.iter().any(|label| label == "Received guppies"));
        assert_eq!(reopened.name(id), format!("Milk White №{id}"));
        let text = labels(|ui| session.inspector(ui, id, 0.));
        assert!(
            text.iter()
                .any(|label| label.contains("Imported from a .fsh file"))
        );
        assert!(!text.iter().any(|label| label == "Export fish (.fsh)"));
    });
}

#[test]
fn fish_files_revert_a_native_import_when_the_nursery_cannot_be_saved() {
    let directory = tempfile::tempdir().unwrap();
    let slot = directory.path().join("lines.json");
    let mut session = LineSession::load(Some(slot.clone()), true);
    std::fs::create_dir(&slot).unwrap();
    let before = serde_json::to_value(&session.book).unwrap();
    let genome = session
        .book
        .fish(session.book.family().pair[1])
        .unwrap()
        .genome;
    let bytes = FshExchange::new("Milk White", genome, None)
        .unwrap()
        .encode()
        .unwrap();

    with_language(Language::English, || {
        session.preview_roe(&bytes);
        session.confirm_roe();
        assert_eq!(serde_json::to_value(&session.book).unwrap(), before);
        assert!(session.focus.is_none());
        assert!(session.feedback.contains("Load or save error"));
        std::fs::remove_dir(&slot).unwrap();
        session.confirm_roe();
        let (reopened, _) = storage::load_lines(&slot).unwrap();
        assert_eq!(reopened.stock.len(), session.book.stock.len());
        assert!(session.focus.is_some());
    });
}

#[test]
fn roe_import_can_be_retried_after_a_save_failure() {
    let directory = tempfile::tempdir().unwrap();
    let slot = directory.path().join("lines.json");
    let mut session = LineSession::load(Some(slot.clone()), true);
    std::fs::create_dir(&slot).unwrap();
    let mut source = BreedingRoom::default();
    source.set_nursery_owner("Marina").unwrap();
    let brood = source
        .cross_with_count(2, &mut StdRng::seed_from_u64(42))
        .unwrap();
    let bytes = source.export_roe(brood, false).unwrap().encode().unwrap();
    let original_stock = session.book.stock.len();

    with_language(Language::English, || {
        session.preview_roe(&bytes);
        session.confirm_roe();
        assert_eq!(
            session.book.stock.len(),
            original_stock,
            "a failed save must roll back the imported fry"
        );
        assert!(session.book.roe_imports().is_empty());
        assert!(session.feedback.contains("Load or save error"));
        let text = labels(|ui| session.roe_controls(ui));
        assert!(text.iter().any(|label| label.contains("Marina")));
        assert!(text.iter().any(|label| label == "Add to nursery"));

        std::fs::remove_dir(&slot).unwrap();
        session.confirm_roe();
        assert!(session.feedback.contains("Fry added: 2"));
        session.confirm_roe();

        let (reopened, _) = storage::load_lines(&slot).unwrap();
        assert_eq!(session.book.stock.len(), original_stock + 2);
        assert_eq!(reopened.stock.len(), original_stock + 2);
        assert_eq!(reopened.roe_imports().len(), 1);
        let received = &reopened.roe_imports()[0];
        let first = original_stock as FishId + 1;
        assert_eq!(received.ids(), first..first + 2);
        assert_eq!(received.owner(), "Marina");
    });
}

#[test]
#[ignore = "requires original El-Fish files next to Guppy Garden"]
fn fish_files_open_real_legacy_and_native_files_through_the_same_control() {
    let source = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../ElFish/FISH");
    let directory = tempfile::tempdir().unwrap();
    let legacy_fsh = directory.path().join("POLAR.fish");
    std::fs::copy(source.join("POLAR.FSH"), &legacy_fsh).unwrap();
    let mut session = LineSession::load(None, true);
    let stock = session.book.stock.len();
    let ctx = egui::Context::default();
    ctx.set_fonts(crate::game_fonts());

    let open = |session: &mut LineSession, path| {
        ctx.run(
            egui::RawInput {
                dropped_files: vec![egui::DroppedFile {
                    path: Some(path),
                    ..Default::default()
                }],
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| session.roe_controls(ui));
            },
        )
    };
    let has_label = |frame: &egui::FullOutput, label: &str| {
        frame.shapes.iter().any(|item| {
        matches!(&item.shape, egui::Shape::Text(text) if text.galley.text().contains(label))
    })
    };
    with_language(Language::English, || {
        let frame = open(&mut session, legacy_fsh);
        assert!(has_label(&frame, "POLAR · 162 × 73"));
        assert!(
            frame
                .textures_delta
                .set
                .iter()
                .any(|(_, update)| update.image.size() == [162, 73])
        );
        assert!(!has_label(&frame, "Add to nursery"));

        let frame = open(&mut session, source.join("POLAR.ROE"));
        assert!(has_label(&frame, "MAXINE MAXIS"));
        assert!(!has_label(&frame, "Add to nursery"));
        assert_eq!(session.book.stock.len(), stock);

        let mut book = BreedingRoom::default();
        book.set_nursery_owner("Marina").unwrap();
        let brood = book
            .cross_with_count(3, &mut StdRng::seed_from_u64(42))
            .unwrap();
        let id = book.broods[brood].first;
        let genome = book.fish(id).unwrap().genome;
        let path = directory.path().join("guppy.fsh");
        std::fs::write(&path, book.export_fsh(id).unwrap().encode().unwrap()).unwrap();
        assert!(has_label(&open(&mut session, path), "Add to nursery"));
        session.confirm_roe();
        assert_eq!(session.book.stock.len(), stock + 1);
        assert_eq!(
            session.book.fish((stock + 1) as FishId).unwrap().genome,
            genome
        );

        let path = directory.path().join("brood.roe");
        std::fs::write(
            &path,
            book.export_roe(brood, false).unwrap().encode().unwrap(),
        )
        .unwrap();
        assert!(has_label(&open(&mut session, path), "Marina"));
        session.confirm_roe();
        assert_eq!(session.book.stock.len(), stock + 4);
    });
}

#[test]
fn roe_preview_requires_confirmation_and_preserves_source_in_saved_nursery() {
    let directory = tempfile::tempdir().unwrap();
    let slot = directory.path().join("lines.json");
    let mut session = LineSession::load(Some(slot.clone()), true);
    let mut source = BreedingRoom::default();
    let mut rng = StdRng::seed_from_u64(42);
    let index = source.cross_with_count(3, &mut rng).unwrap();
    source.set_nursery_owner("Marina").unwrap();
    let bytes = source.export_roe(index, false).unwrap().encode().unwrap();
    let original_stock = session.book.stock.len();

    with_language(Language::English, || {
        session.preview_roe(&bytes);
        let text = labels(|ui| session.roe_controls(ui));
        assert!(
            text.iter().any(|label| label.contains("Marina")),
            "{text:?}"
        );
        assert!(
            !text.iter().any(|label| matches!(
                label.as_str(),
                "Nursery owner's name" | "Sender name" | "Name or nickname"
            )),
            "{text:?}"
        );
        assert_eq!(session.book.nursery_owner(), None);
        assert_eq!(session.book.stock.len(), original_stock);
        assert!(!slot.exists());

        session.confirm_roe();
        session.confirm_roe();
        let (reopened, _) = storage::load_lines(&slot).unwrap();
        assert_eq!(reopened.stock.len(), original_stock + 3);
        assert_eq!(reopened.nursery_owner(), None);
        let id = (original_stock + 1) as FishId;
        assert_eq!(reopened.roe_source(id).unwrap().owner(), "Marina");
        let text = labels(|ui| session.inspector(ui, id, 0.));
        assert!(
            text.iter().any(|label| label.contains("Marina")),
            "{text:?}"
        );
        assert!(!text.iter().any(|label| label == "Export fish (.fsh)"));

        session.preview_roe(&[0; 1548]);
        session.confirm_roe();
        assert_eq!(session.book.stock.len(), original_stock + 3);
        let text = labels(|ui| session.roe_controls(ui));
        assert!(text.iter().any(|label| label.contains("original El-Fish")));
    });
}

fn labels(draw: impl FnOnce(&mut Ui)) -> Vec<String> {
    labels_with_input(egui::RawInput::default(), draw)
}

fn labels_with_input(input: egui::RawInput, draw: impl FnOnce(&mut Ui)) -> Vec<String> {
    let ctx = egui::Context::default();
    ctx.set_fonts(crate::game_fonts());
    let mut draw = Some(draw);
    let frame = ctx.run(input, |ctx| {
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
        assert!(
            text.iter()
                .any(|line| line == "Open the table for this pair")
        );
        assert!(text.iter().all(|line| !line.contains("blond")));
    });
}
