use super::*;
use egui::{Event, FullOutput, PointerButton, Pos2, Rect, vec2};
use guppy_garden::{
    Sex,
    lineage::{Genome, TailForm},
};

fn frame(
    ctx: &egui::Context,
    events: Vec<Event>,
    mut draw: impl FnMut(&mut egui::Ui),
) -> FullOutput {
    if ctx.cumulative_pass_nr() == 0 {
        ctx.set_fonts(crate::game_fonts());
    }
    ctx.run(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1080., 1150.))),
            events,
            ..Default::default()
        },
        |ctx| {
            egui::CentralPanel::default().show(ctx, &mut draw);
        },
    )
}

fn visible_text_point(output: &FullOutput, matches: impl Fn(&str) -> bool) -> Option<Pos2> {
    output.shapes.iter().find_map(|entry| {
        let egui::Shape::Text(text) = &entry.shape else {
            return None;
        };
        let point = text.pos + text.galley.size() * 0.5;
        (matches(text.galley.text()) && entry.clip_rect.contains(point)).then_some(point)
    })
}

fn click_frames(
    ctx: &egui::Context,
    text: &str,
    mut draw: impl FnMut(&mut egui::Ui),
) -> [FullOutput; 2] {
    let output = frame(ctx, Vec::new(), &mut draw);
    let point = visible_text_point(&output, |label| label == text)
        .unwrap_or_else(|| panic!("action not visible: {text}"));
    [true, false].map(|pressed| {
        frame(
            ctx,
            vec![
                Event::PointerMoved(point),
                Event::PointerButton {
                    pos: point,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                },
            ],
            &mut draw,
        )
    })
}

fn click(ctx: &egui::Context, text: &str, draw: impl FnMut(&mut egui::Ui)) -> FullOutput {
    let [_, released] = click_frames(ctx, text, draw);
    released
}

fn scroll_to_text(
    ctx: &egui::Context,
    text: &str,
    mut draw: impl FnMut(&mut egui::Ui),
) -> FullOutput {
    let mut output = frame(ctx, Vec::new(), &mut draw);
    for _ in 0..4 {
        if visible_text_point(&output, |label| label.contains(text)).is_some() {
            return output;
        }
        frame(
            ctx,
            vec![
                Event::PointerMoved(Pos2::new(540., 440.)),
                Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Page,
                    delta: vec2(0., -0.75),
                    modifiers: Default::default(),
                },
            ],
            &mut draw,
        );
        // Egui applies the wheel delta over several frames.
        for _ in 0..18 {
            output = frame(ctx, Vec::new(), &mut draw);
        }
    }
    assert!(visible_text_point(&output, |label| label.contains(text)).is_some(), "text not visible after scrolling: {text}");
    output
}

fn finish_school_change(
    ctx: &egui::Context,
    time: &std::cell::Cell<f32>,
    mut draw: impl FnMut(&mut egui::Ui),
) -> FullOutput {
    let phase = crate::fish_art::AQUARIUM_GROUP_TRANSITION_SECONDS + 0.01;
    time.set(time.get() + phase);
    frame(ctx, vec![Event::PointerMoved(Pos2::new(540., 16.))], &mut draw);
    time.set(time.get() + phase);
    frame(ctx, Vec::new(), &mut draw)
}

fn has_text(output: &FullOutput, part: &str) -> bool {
    output
        .shapes
        .iter()
        .any(|entry| matches!(&entry.shape, egui::Shape::Text(t) if t.galley.text().contains(part)))
}

fn has_visible_text(output: &FullOutput, part: &str) -> bool {
    output.shapes.iter().any(|entry| {
        matches!(&entry.shape, egui::Shape::Text(text)
            if text.galley.text().contains(part)
                && entry.clip_rect.contains(text.pos + text.galley.size() * 0.5))
    })
}

fn aquarium_textures(ctx: &egui::Context, output: &FullOutput) -> std::collections::BTreeSet<egui::TextureId> {
    aquarium_mesh_textures(ctx, output)
}

#[test]
fn workshop_compares_juveniles_using_the_skin_for_the_age_in_the_footage() {
    use crate::fish_art::BroodAge;
    let skin = |ctx: &egui::Context, output: FullOutput| {
        let manager = ctx.tex_manager();
        let textures = manager.read();
        output.textures_delta.set.into_iter().find_map(|(id, delta)| {
            if textures.meta(id)?.name != "guppy lineage" { return None; }
            let egui::ImageData::Color(image) = delta.image;
            Some(image)
        }).expect("workshop model skin")
    };
    for (index, stock, week, second) in [(0, Strain::WorkshopPurpleDragon, 8, 311), (2, Strain::WorkshopAlbinoRedRose, 5, 1153)] {
        let ctx = egui::Context::default();
        let actual = skin(&ctx, frame(&ctx, vec![], |ui| {
            ui.columns(2, |cols| {
                let [main, controls] = cols else { unreachable!() };
                let mut selected = index;
                workshop::show(main, controls, &mut selected, &mut 0);
            });
        }));
        let expected = |age| {
            let ctx = egui::Context::default();
            let look = Genome::founder(stock, Sex::Sire).appearance(Sex::Sire);
            skin(&ctx, frame(&ctx, vec![], |ui| {
                ui.columns(2, |cols| {
                    let shot = video_reference::Reference::shot("QjwrDgZNge0", second);
                    video_reference::compare(&mut cols[0], shot, |ui, height| {
                        video_strains::portrait_at_age(ui, Sex::Sire, look, height, age);
                    });
                });
            }))
        };
        assert!(actual.pixels == expected(BroodAge::at_week(week)).pixels, "{stock:?} week {week}");
        assert!(actual.pixels != expected(BroodAge::ADULT).pixels, "{stock:?}: adult in juvenile comparison");
    }
}

fn aquarium_mesh_textures<T: FromIterator<egui::TextureId>>(ctx: &egui::Context, output: &FullOutput) -> T {
    let manager = ctx.tex_manager();
    let textures = manager.read();
    output
        .shapes
        .iter()
        .filter_map(|entry| {
            let egui::Shape::Mesh(mesh) = &entry.shape else {
                return None;
            };
            // The portraits below the aquarium do not share its clip rectangle.
            (entry.clip_rect.contains(Pos2::new(540., 440.))
                && textures.meta(mesh.texture_id)?.name == "guppy lineage")
                .then_some(mesh.texture_id)
        })
        .collect()
}

#[test]
fn each_atlas_section_draws_one_localized_fullscreen_action() {
    use guppy_garden::localization::{Language, with_language};
    use Topic::*;

    let book = guppy_garden::breeding_room::BreedingRoom::default();
    let topics = [
        Photos, VideoStrains, AquaParadise, MoscowCollection, ShortsCharts, DatGuppy, Zeke,
        FishUa, FishKeepingTips, Workshop, ShowLibrary, Popular, RegionalNames, Pedigrees,
        Standards, Sources,
    ];
    for (language, label) in [
        (Language::Russian, "Во весь экран"),
        (Language::English, "Fullscreen aquarium"),
    ] {
        with_language(language, || {
            let ctx = egui::Context::default();
            let mut page = GuidePage::default();
            for topic in topics {
                page.topic = topic;
                let output = frame(&ctx, vec![], |ui| {
                    show(ui, &mut page, &book);
                });
                let visible = output.shapes.iter().filter(|entry| {
                    matches!(&entry.shape, egui::Shape::Text(text)
                        if text.galley.text() == label && entry.clip_rect.contains(text.pos))
                });
                assert_eq!(visible.count(), 1, "section must show one {label:?} button");
            }
        });
    }
}

#[test]
fn moscow_aquarium_changes_fish_on_the_frame_that_selects_a_strain() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let ctx = egui::Context::default();
    let book = guppy_garden::breeding_room::BreedingRoom::default();
    let mut page = GuidePage {
        topic: Topic::MoscowCollection,
        panels: crate::panels::Panels::expanded_for_tests(),
        ..Default::default()
    };
    let mut draw = |ui: &mut egui::Ui| {
        show(ui, &mut page, &book);
    };
    let berlin = aquarium_textures(&ctx, &frame(&ctx, Vec::new(), &mut draw));
    assert_eq!(berlin.len(), 2);

    let after_arrow = click(&ctx, "→", &mut draw);
    assert!(has_text(&after_arrow, "4 / 17"));
    let red = aquarium_textures(&ctx, &after_arrow);
    assert_eq!(red.len(), 2);
    assert!(berlin.is_disjoint(&red), "the arrow should change both fish appearances");

    click(&ctx, "Красный альбинос", &mut draw);
    let after_dropdown = click(&ctx, "Получёрные красные (берлинцы)", &mut draw);
    assert!(has_text(&after_dropdown, "3 / 17"));
    assert_eq!(aquarium_textures(&ctx, &after_dropdown), berlin);
}

#[test]
fn fullscreen_atlas_browses_one_strain_at_a_time_and_can_mix_filtered_fish() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let ctx = egui::Context::default();
    let book = guppy_garden::breeding_room::BreedingRoom::default();
    let mut page = GuidePage {
        topic: Topic::MoscowCollection,
        panels: crate::panels::Panels::expanded_for_tests(),
        ..Default::default()
    };
    let mut draw_atlas = |ui: &mut egui::Ui| {
        show(ui, &mut page, &book);
    };
    let atlas = frame(&ctx, Vec::new(), &mut draw_atlas);
    assert!(!has_text(&atlas, "Заставка"), "the Atlas should have one aquarium entry point");
    click(&ctx, "Во весь экран", &mut draw_atlas);
    let index = page.take_moscow_aquarium_request().unwrap();
    let mut settings = crate::storage::ScreensaverSettings::default();
    page.open_moscow_aquarium(index, &book, 0.);
    let mut history = crate::navigation::History::default();
    let time = std::cell::Cell::new(0.);
    let mut draw = |ui: &mut egui::Ui| {
        page.show_moscow_aquarium(ui, &book, &mut settings, time.get(), &mut history);
    };

    let initial = frame(&ctx, Vec::new(), &mut draw);
    let first_group = aquarium_textures(&ctx, &initial);
    assert_eq!(first_group.len(), 2, "fullscreen should show one strain in both sexes");
    assert!(has_text(&initial, Strain::MoscowBlue.label()));
    assert!(has_text(&initial, "Рыб в аквариуме"));
    assert!(has_text(&initial, "Запустить заставку"));
    assert!(!initial.shapes.iter().any(|entry| {
        matches!(&entry.shape, egui::Shape::Text(text) if text.galley.text() == "Заставка")
    }));
    assert!(!has_text(&initial, "Остановить заставку"));

    click(&ctx, Strain::MoscowBlue.label(), &mut draw);
    click(&ctx, Strain::YellowPearl.label(), &mut draw);
    let second_group = finish_school_change(&ctx, &time, &mut draw);
    assert!(has_text(&second_group, Strain::YellowPearl.label()));
    let second_strain = aquarium_textures(&ctx, &second_group);
    assert_eq!(second_strain.len(), 2);
    assert_ne!(second_strain, first_group);

    click(&ctx, "Весь каталог", &mut draw);
    click(&ctx, "Красная черноголовка", &mut draw);
    let single_line = finish_school_change(&ctx, &time, &mut draw);
    assert_eq!(aquarium_textures(&ctx, &single_line).len(), 2);

    click(&ctx, "Красная черноголовка", &mut draw);
    click(&ctx, "Весь каталог", &mut draw);
    assert!(has_text(&finish_school_change(&ctx, &time, &mut draw), Strain::YellowPearl.label()));

    click(&ctx, "Только самцы", &mut draw);
    let males = aquarium_textures(&ctx, &finish_school_change(&ctx, &time, &mut draw));
    assert_eq!(males.len(), 1);
    assert!(males.is_subset(&second_strain));

    click(&ctx, "Только самки", &mut draw);
    let females = aquarium_textures(&ctx, &finish_school_change(&ctx, &time, &mut draw));
    assert_eq!(females.len(), 1);
    assert!(females.is_subset(&second_strain) && females.is_disjoint(&males));

    click(&ctx, "Случайный набор", &mut draw);
    let mixed = finish_school_change(&ctx, &time, &mut draw);
    assert!(aquarium_textures(&ctx, &mixed).len() > 2);
    assert!(has_text(&mixed, "Другой набор"));
    click(&ctx, "Запустить заставку", &mut draw);
    let running = frame(&ctx, Vec::new(), &mut draw);
    assert!(has_text(&running, "Остановить заставку"));
    assert!(has_text(&running, "Применить настройки"));
    assert!(has_text(&running, "Рыб в аквариуме"));

    click(&ctx, "Применить настройки", &mut draw);
    click(&ctx, "Остановить заставку", &mut draw);
    let stopped = frame(&ctx, Vec::new(), &mut draw);
    assert!(has_text(&stopped, "Запустить заставку"));
    assert!(has_text(&stopped, "Рыб в аквариуме"));
    assert!(!has_text(&stopped, "Остановить заставку"));
    assert!(!has_text(&stopped, "Применить настройки"));
    assert_eq!(settings.atlas_sex, crate::storage::AtlasSex::Females);
    assert!(settings.atlas_mixed);
}

#[test]
fn fullscreen_atlas_aligns_controls_within_each_toolbar_row() {
    use guppy_garden::localization::{Language, with_language};

    with_language(Language::Russian, || {
        let ctx = egui::Context::default();
        crate::appearance::configure(&ctx);
        ctx.set_pixels_per_point(1.25);
        let book = guppy_garden::breeding_room::BreedingRoom::default();
        let mut page = GuidePage {
            topic: Topic::MoscowCollection,
            panels: crate::panels::Panels::expanded_for_tests(),
            ..Default::default()
        };
        click(&ctx, "Во весь экран", |ui| {
            show(ui, &mut page, &book);
        });
        let index = page.take_moscow_aquarium_request().unwrap();
        page.open_moscow_aquarium(index, &book, 0.);
        let mut settings = crate::storage::ScreensaverSettings::default();
        let mut history = crate::navigation::History::default();
        let output = frame(&ctx, Vec::new(), |ui| {
            page.show_moscow_aquarium(ui, &book, &mut settings, 0., &mut history);
        });
        let text: Vec<_> = output
            .shapes
            .iter()
            .filter_map(|entry| {
                let egui::Shape::Text(text) = &entry.shape else {
                    return None;
                };
                // Wrapping labels include the preceding widgets' width as leading space.
                let x = text.visual_bounding_rect().center().x;
                let y = text.pos.y + text.galley.size().y * 0.5;
                Some((text.galley.text(), Pos2::new(x, y)))
            })
            .collect();
        let center = |label: &str| {
            text.iter()
                .find(|(value, _)| *value == label)
                .unwrap_or_else(|| panic!("control not drawn: {label}"))
                .1
        };
        let picker = |selection: Pos2| {
            let nearest = |description: &str, predicate: &dyn Fn(&str, Pos2) -> bool| {
                text.iter()
                    .filter(|(label, position)| predicate(label, *position))
                    .min_by(|(_, a), (_, b)| {
                        (a.y - selection.y).abs().total_cmp(&(b.y - selection.y).abs())
                    })
                    .unwrap_or_else(|| {
                        panic!("picker control not drawn: {description} near {selection:?}; {text:?}")
                    })
                    .1
            };
            let previous = nearest("previous", &|label, pos| label == "←" && pos.x < selection.x);
            let next = nearest("next", &|label, pos| label == "→" && pos.x > selection.x);
            let counter = nearest("counter", &|label, pos| {
                pos.x > next.x
                    && label.split_once(" / ").is_some_and(|(index, count)| {
                        index.parse::<usize>().is_ok() && count.parse::<usize>().is_ok()
                    })
            });
            [previous, selection, next, counter]
        };
        let background = text
            .iter()
            .find(|(label, _)| label.starts_with("Фон №"))
            .expect("background picker not drawn")
            .1;
        let backdrop_row = picker(background);
        let strain_row = picker(center(Strain::MoscowBlue.label()));
        let fish_count_row = [center("Рыб в аквариуме"), center("24")];
        let timer_row = [
            center("Менять фон каждые"),
            center("30 с"),
            center("Менять рыб каждые"),
            center("60 с"),
            center("Запустить заставку"),
        ];
        let mut misaligned = Vec::new();
        for (row, centers) in [
            ("background picker", backdrop_row.as_slice()),
            ("strain picker", strain_row.as_slice()),
            ("fish count", fish_count_row.as_slice()),
            ("screensaver timers", timer_row.as_slice()),
        ] {
            let min = centers.iter().map(|pos| pos.y).fold(f32::INFINITY, f32::min);
            let max = centers.iter().map(|pos| pos.y).fold(f32::NEG_INFINITY, f32::max);
            let pixels = (max - min) * output.pixels_per_point;
            if pixels > 1.01 {
                misaligned.push(format!("{row}: {pixels:.2}px ({centers:?})"));
            }
        }
        assert!(
            misaligned.is_empty(),
            "toolbar elements must share a vertical center: {}",
            misaligned.join(", ")
        );
    });
}

#[test]
fn fullscreen_atlas_can_jump_between_saved_broods_and_builtin_strains() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let ctx = egui::Context::default();
    let mut book = guppy_garden::breeding_room::BreedingRoom::default();
    book.cross_with_count(2, &mut rand::rng()).unwrap();
    let mut page = GuidePage {
        topic: Topic::MoscowCollection,
        panels: crate::panels::Panels::expanded_for_tests(),
        ..Default::default()
    };
    click(&ctx, "Во весь экран", |ui| {
        show(ui, &mut page, &book);
    });
    let index = page.take_moscow_aquarium_request().unwrap();
    page.open_moscow_aquarium(index, &book, 0.);
    let mut settings = crate::storage::ScreensaverSettings::default();
    let mut history = crate::navigation::History::default();
    let mut draw = |ui: &mut egui::Ui| {
        page.show_moscow_aquarium(ui, &book, &mut settings, 0., &mut history);
    };

    click(&ctx, "К моим выводкам", &mut draw);
    let brood = frame(&ctx, Vec::new(), &mut draw);
    assert!(has_text(&brood, "Выводок №1"));
    assert!(!aquarium_textures(&ctx, &brood).is_empty());

    click(&ctx, "К линиям Атласа", &mut draw);
    let atlas = frame(&ctx, Vec::new(), &mut draw);
    assert!(has_text(&atlas, Strain::MoscowBlue.label()));
    assert_eq!(aquarium_textures(&ctx, &atlas).len(), 2);
}

#[test]
fn fullscreen_atlas_can_set_the_fish_count_to_120() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let ctx = egui::Context::default();
    let book = guppy_garden::breeding_room::BreedingRoom::default();
    let mut page = GuidePage {
        topic: Topic::MoscowCollection,
        panels: crate::panels::Panels::expanded_for_tests(),
        ..Default::default()
    };
    click(&ctx, "Во весь экран", |ui| {
        show(ui, &mut page, &book);
    });
    let index = page.take_moscow_aquarium_request().unwrap();
    page.open_moscow_aquarium(index, &book, 0.);
    let mut settings = crate::storage::ScreensaverSettings::default();
    let mut history = crate::navigation::History::default();
    let time = std::cell::Cell::new(0.);
    let selected_count = std::cell::Cell::new(settings.atlas_fish_count);
    let mut draw = |ui: &mut egui::Ui| {
        page.show_moscow_aquarium(ui, &book, &mut settings, time.get(), &mut history);
        selected_count.set(settings.atlas_fish_count);
    };
    let count = |output: &FullOutput| aquarium_mesh_textures::<Vec<_>>(&ctx, output).len();
    let initial = frame(&ctx, Vec::new(), &mut draw);
    assert_eq!(count(&initial), 24);
    assert!(has_text(&initial, "Рыб в аквариуме"));
    click(&ctx, "24", &mut draw);
    for now in [3., 3.125, 3.25] {
        time.set(now);
        let editing = frame(&ctx, vec![Event::PointerMoved(Pos2::new(540., 440.))], &mut draw);
        assert!(has_text(&editing, "Рыб в аквариуме"));
    }
    frame(&ctx, vec![Event::Text("120".into())], &mut draw);
    frame(&ctx, vec![Event::Key {
        key: egui::Key::Enter,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Default::default(),
    }], &mut draw);
    frame(&ctx, Vec::new(), &mut draw);
    assert_eq!(selected_count.get(), 120, "Enter commits the selected fish count");
    assert_eq!(count(&finish_school_change(&ctx, &time, &mut draw)), 120);
}

#[test]
fn fullscreen_atlas_toolbar_hides_and_reveals_its_settings() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let ctx = egui::Context::default();
    let book = guppy_garden::breeding_room::BreedingRoom::default();
    let mut page = GuidePage::default();
    page.open_moscow_aquarium(0, &book, 0.);
    let mut settings = crate::storage::ScreensaverSettings::default();
    let mut history = crate::navigation::History::default();
    let time = std::cell::Cell::new(0.);
    let mut draw = |ui: &mut egui::Ui| {
        page.show_moscow_aquarium(ui, &book, &mut settings, time.get(), &mut history);
    };

    let initial = frame(&ctx, vec![Event::PointerMoved(Pos2::new(540., 440.))], &mut draw);
    assert!(has_text(&initial, "Вернуться в атлас"));
    for now in [3., 3.125] {
        time.set(now);
        frame(&ctx, Vec::new(), &mut draw);
    }
    time.set(3.25);
    let hidden = frame(&ctx, Vec::new(), &mut draw);
    assert!(!has_text(&hidden, "Вернуться в атлас"));
    assert!(!has_text(&hidden, "Рыб в аквариуме"));

    time.set(3.375);
    frame(&ctx, vec![Event::PointerMoved(Pos2::new(540., 16.))], &mut draw);
    time.set(3.5);
    frame(&ctx, Vec::new(), &mut draw);
    time.set(3.625);
    let revealed = frame(&ctx, Vec::new(), &mut draw);
    assert!(has_text(&revealed, "Вернуться в атлас"));
    assert!(has_text(&revealed, "Рыб в аквариуме"));
    assert!(has_text(&revealed, "Запустить заставку"));
}

#[test]
fn atlas_tip_follows_the_active_tab_in_both_languages() {
    use guppy_garden::localization::{Language, with_language};

    for (language, aquarium_tip, aquarium_answer, atlas_tab, photo_tip, photo_answer) in [
        (
            Language::Russian,
            "Подсказка · Как пользоваться аквариумом линии?",
            "В аквариуме плавают рыбки выбранной линии.",
            "Фотоатлас",
            "Подсказка · Как найти и рассмотреть снимок?",
            "Выберите альбом в поле",
        ),
        (
            Language::English,
            "Tip · How do I use the strain aquarium?",
            "The aquarium shows fish of the selected strain.",
            "Photo atlas",
            "Tip · How do I find and inspect a photo?",
            "Choose an album in Section.",
        ),
    ] {
        with_language(language, || {
            let ctx = egui::Context::default();
            let book = guppy_garden::breeding_room::BreedingRoom::default();
            let mut page = GuidePage { topic: Topic::MoscowCollection, panels: crate::panels::Panels::expanded_for_tests(), ..Default::default() };
            let mut draw = |ui: &mut egui::Ui| { show(ui, &mut page, &book); };
            let aquarium = frame(&ctx, Vec::new(), &mut draw);
            assert!(has_text(&aquarium, aquarium_tip));
            assert!(!has_text(&aquarium, photo_tip));
            assert!(!has_text(&aquarium, aquarium_answer));

            click(&ctx, aquarium_tip, &mut draw);
            let opened = frame(&ctx, Vec::new(), &mut draw);
            assert!(has_text(&opened, aquarium_answer));

            click(&ctx, atlas_tab, &mut draw);
            let photos = scroll_to_text(&ctx, photo_tip, &mut draw);
            assert!(!has_text(&photos, aquarium_tip));
            assert!(!has_text(&photos, aquarium_answer));
            assert!(!has_text(&photos, photo_answer));
        });
    }
}

#[test]
fn atlas_portraits_keep_the_endler_smaller_at_the_same_zoom() {
    let sex = Sex::Sire;
    let endler = Genome::founder(Strain::Endler, sex).appearance(sex);
    let red_endler = Genome::founder(Strain::RedEndler, sex).appearance(sex);
    assert!((19..=20).contains(&endler.body_length_mm));
    assert!((19..=20).contains(&red_endler.body_length_mm));

    let width = |body_length_mm| {
        let out = frame(&egui::Context::default(), Vec::new(), |ui| {
            video_strains::portrait(
                ui,
                sex,
                Appearance { body_length_mm, ..endler },
                320.,
            );
        });
        out.shapes.iter().rev().find_map(|shape| match &shape.shape {
            egui::Shape::Mesh(mesh) => Some(mesh.calc_bounds().width()),
            _ => None,
        }).unwrap()
    };
    let ratio = width(endler.body_length_mm) / width(28);
    assert!((ratio - f32::from(endler.body_length_mm) / 28.).abs() < 0.03, "{ratio}");
}

#[test]
fn numbered_picker_stops_at_each_end_and_counts_only_listed_items() {
    let ctx = egui::Context::default();
    let entries = ["Red", "Blue"];
    let mut index = 0;
    let mut draw = |ui: &mut egui::Ui| {
        crate::navigation::picker(ui, "matching-fish", &mut index, entries.len(), |i| entries[i]);
    };
    click(&ctx, "←", &mut draw);
    assert!(has_text(&frame(&ctx, vec![], &mut draw), "1 / 2"));
    click(&ctx, "→", &mut draw);
    click(&ctx, "→", &mut draw);
    let last = frame(&ctx, vec![], &mut draw);
    assert!(has_text(&last, "2 / 2") && has_text(&last, "Blue"));
    click(&ctx, "←", &mut draw);
    assert_eq!(index, 0);
    index = 1;
    let only = frame(&ctx, vec![], |ui| {
        crate::navigation::picker(ui, "matching-fish", &mut index, 1, |_| "Red");
    });
    assert!(has_text(&only, "1 / 1"));
    let empty = frame(&ctx, vec![], |ui| {
        crate::navigation::pager(ui, &mut index, 0, |_, _| panic!("empty picker"));
    });
    assert!(!has_text(&empty, "→"));
}

#[test]
fn gulfstream_photo_actions_select_the_correct_founders_and_skip_the_daughter() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let ctx = egui::Context::default();
    let book = guppy_garden::breeding_room::BreedingRoom::default();
    let mut page = GuidePage { panels: crate::panels::Panels::expanded_for_tests(), ..Default::default() };
    let mut received = None;
    let mut draw = |ui: &mut egui::Ui| {
        if let Some(stock) = show(ui, &mut page, &book) {
            received = Some(stock);
        }
    };
    scroll_to_text(&ctx, "Взять самку", &mut draw);
    click(&ctx, "Взять самку", &mut draw);
    assert_eq!(received.take(), Some((Strain::MoscowBlue, Sex::Dam)));
    click(&ctx, "→", |ui| {
        show(ui, &mut page, &book);
    });
    let mut draw = |ui: &mut egui::Ui| {
        if let Some(stock) = show(ui, &mut page, &book) {
            received = Some(stock);
        }
    };
    scroll_to_text(&ctx, "Взять самца", &mut draw);
    click(&ctx, "Взять самца", &mut draw);
    assert_eq!(received.take(), Some((Strain::YellowPearl, Sex::Sire)));
    click(&ctx, "→", |ui| {
        show(ui, &mut page, &book);
    });
    let daughter = scroll_to_text(&ctx, "Самка первого поколения", |ui| {
        show(ui, &mut page, &book);
    });
    assert!(!has_text(&daughter, "Взять самку"));
    assert!(!has_text(&daughter, "Взять самца"));
}

#[test]
fn fish_keeping_tips_opens_stock_cards_and_keeps_growth_as_a_reference() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let ctx = egui::Context::default();
    let book = guppy_garden::breeding_room::BreedingRoom::default();
    let mut page = GuidePage {
        topic: Topic::FishKeepingTips,
        panels: crate::panels::Panels::expanded_for_tests(),
        ..Default::default()
    };
    let catalogue = scroll_to_text(&ctx, "Fish Keeping Tips · Blue Grass · 6:45", |ui| {
        assert!(show(ui, &mut page, &book).is_none());
    });
    assert!(has_visible_text(&catalogue, "Взять самку") && has_visible_text(&catalogue, "Взять самца"));

    page.fish_keeping_tips = crate::media::fish_keeping_tips::ATLAS.len();
    let growth = scroll_to_text(&ctx, "Мальки · 1:02", |ui| {
        assert!(show(ui, &mut page, &book).is_none());
    });
    assert!(has_visible_text(&growth, "Мальки · 1:02"));
    let adults = scroll_to_text(&ctx, "Взрослые · 5:26", |ui| {
        assert!(show(ui, &mut page, &book).is_none());
    });
    assert!(has_visible_text(&adults, "Взрослые · 5:26"));
    assert!(!has_text(&growth, "Взять самку") && !has_text(&growth, "Взять самца"));
}

#[test]
fn each_pedigree_import_button_returns_the_identified_stock() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    use Strain::*;
    let book = guppy_garden::breeding_room::BreedingRoom::default();
    let mut page = GuidePage {
        topic: Topic::Pedigrees,
        ..Default::default()
    };
    let expected: &[(Study, &[Strain])] = &[
        (Study::Gulfstream, &[MoscowBlue, YellowPearl, Marlboro]),
        (Study::FlamencoDelta, &[Flamenco, GreenDelta]),
        (Study::SplitDelta, &[BlueTopaz, BluePlatinum, GreenDelta]),
        (Study::CarpetSelection, &[Carpet, CarpetFixed, BroadFan]),
        (Study::PearlOnBodies, &[PearlLemon, PearlGold, PearlGrey]),
        (Study::MoscowCross, &[MoscowBlack, HalfBlackWhite]),
        (Study::DorsalSpot, &[Wild, Blond, Maculatus]),
        (Study::VarTail, &[Wild, Variegated]),
        (Study::RedSpots, &[MoscowVeil, Malinka]),
        (
            Study::SilverCross,
            &[SilverA, SilverB, BackgroundGrey, BackgroundClear],
        ),
    ];
    for &(study, stocks) in expected {
        let ctx = egui::Context::default();
        page.case = pedigrees::CASES
            .iter()
            .position(|case| case.study == study)
            .unwrap();
        for &strain in stocks {
            let mut received = None;
            let mut draw = |ui: &mut egui::Ui| {
                if let Some(stock) = show(ui, &mut page, &book) {
                    received = Some(stock);
                }
            };
            let action = format!("Взять самца · {}", strain.label());
            scroll_to_text(&ctx, &action, &mut draw);
            click(&ctx, &action, &mut draw);
            assert_eq!(received, Some((strain, Sex::Sire)));
        }
    }
}

#[test]
fn inspecting_another_standard_preserves_the_real_shape_and_uses_this_fishs_body_length() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let ctx = egui::Context::default();
    let fish = Appearance {
        tail_length: 80,
        tail_angle: 80,
        tail_edge: 0,
        ..Genome::form_founder(TailForm::Triangle, Sex::Sire).appearance(Sex::Sire)
    };
    let mut draw = |ui: &mut egui::Ui| standard_inspector(ui, fish, 25., -10);
    let first = frame(&ctx, Vec::new(), &mut draw);
    assert!(has_text(&first, "20,0 мм"));
    assert!(has_text(&first, "минимум 12,5 мм"));
    assert!(has_text(&first, "2,5 мм перед основанием хвоста (10% корпуса)"));
    assert!(has_text(&first, "Контур рыбы · Триангель"));
    click(&ctx, "12. Триангель", &mut draw);
    click(&ctx, "13. Веерохвостые", &mut draw);
    let second = frame(&ctx, Vec::new(), &mut draw);
    assert!(has_text(&second, "Контур рыбы · Триангель"));
    assert!(has_text(&second, "прямая · отличается от ориентира"));
    assert!(has_text(&second, "75°"));
}

#[test]
fn standard_inspector_compares_the_dorsal_tip_with_the_fishs_own_tail_in_both_languages() {
    use guppy_garden::localization::{Language, with_language};

    let fish = Appearance {
        tail_length: 60,
        ..Genome::form_founder(TailForm::Fan, Sex::Sire).appearance(Sex::Sire)
    };
    for (language, position, comparison) in [
        (
            Language::Russian,
            "4,5 мм за основанием хвоста (15% корпуса)",
            "До конца первой трети хвоста не хватает 1,5 мм.",
        ),
        (
            Language::English,
            "4.5 mm beyond the tail base (15% of body length)",
            "The tip falls 1.5 mm short of the end of the first third of the tail.",
        ),
    ] {
        with_language(language, || {
            let ctx = egui::Context::default();
            let output = frame(&ctx, Vec::new(), |ui| standard_inspector(ui, fish, 30., 15));
            assert!(has_text(&output, position), "{position}");
            assert!(has_text(&output, comparison), "{comparison}");
        });
    }
}

#[test]
fn atlas_standard_shows_the_original_outline_and_draws_the_game_reference() {
    let ctx = egui::Context::default();
    let mut page = GuidePage {
        topic: Topic::Standards,
        standard: standard_row(TailForm::Fan),
        ..Default::default()
    };
    let output = frame(&ctx, Vec::new(), |ui| {
        ui.columns(2, |columns| {
            let (body, controls) = columns.split_at_mut(1);
            assert!(show_topic(&mut body[0], &mut controls[0], &mut page).is_none());
        });
    });
    let textures = ctx.tex_manager();
    let textures = textures.read();
    for name in ["guppy-standards-2007", "guppy lineage"] {
        assert!(
            output.textures_delta.set.iter().any(|(id, _)| {
                textures.meta(*id).is_some_and(|texture| texture.name == name)
            }),
            "{name}"
        );
    }
}

#[test]
fn a_breeder_can_filter_real_founders_by_shape_and_only_published_limits() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    use TailForm::*;
    for &form in TailForm::ALL {
        let male = Genome::form_founder(form, Sex::Sire).appearance(Sex::Sire);
        let assessment = standard_match(form, male);
        assert!(
            assessment.matches_form && assessment.meets_known_limits,
            "{form:?}"
        );
        assert_eq!(
            assessment.ideal_dimensions, assessment.specified_ideals,
            "{form:?}"
        );
        assert!(standard_hint(form).contains("корпус"));
    }
    let female = Genome::form_founder(Triangle, Sex::Dam).appearance(Sex::Dam);
    let assessment = standard_match(Triangle, female);
    assert!(assessment.matches_form && assessment.meets_known_limits);
    assert_eq!(
        (assessment.ideal_dimensions, assessment.specified_ideals),
        (0, 2)
    );
    let sword = Appearance {
        tail_length: 60,
        tail_angle: 100,
        tail_edge: 1,
        ..Genome::form_founder(LowerSword, Sex::Sire).appearance(Sex::Sire)
    };
    let sword_result = standard_match(LowerSword, sword);
    assert!(sword_result.matches_form && sword_result.meets_known_limits);
    assert_eq!(
        (sword_result.ideal_dimensions, sword_result.specified_ideals),
        (0, 1)
    );
    let fan_result = standard_match(Fan, sword);
    assert!(!fan_result.matches_form);
    assert!(fan_result.meets_known_limits);
    assert!(
        !standard_match(
            LowerSword,
            Appearance {
                tail_length: 59,
                ..sword
            }
        )
        .meets_known_limits
    );
}

#[test]
fn a_class_with_only_a_length_ideal_can_pass_without_reaching_it() {
    use TailForm::*;
    let fan = Genome::form_founder(AcuteFan, Sex::Sire).appearance(Sex::Sire);
    for (length, angle, edge, passes, ideals) in [
        (30, 30, 0, true, 0),
        (99, 55, 0, true, 0),
        (100, 45, 0, true, 2),
        (100, 29, 0, false, 1),
        (100, 56, 0, false, 1),
        (100, 45, -1, false, 2),
    ] {
        let result = standard_match(
            AcuteFan,
            Appearance {
                tail_length: length,
                tail_angle: angle,
                tail_edge: edge,
                ..fan
            },
        );
        assert_eq!(result.meets_known_limits, passes);
        assert_eq!(
            (result.ideal_dimensions, result.specified_ideals),
            (ideals, 2)
        );
    }
    let flag = Genome::form_founder(Flag, Sex::Sire).appearance(Sex::Sire);
    for (length, pass) in [(59, false), (60, true), (80, true), (81, false)] {
        let result = standard_match(
            Flag,
            Appearance {
                tail_length: length,
                ..flag
            },
        );
        assert_eq!(result.meets_known_limits, pass);
        assert_eq!((result.ideal_dimensions, result.specified_ideals), (0, 0));
    }
}

#[test]
fn the_workbench_displays_the_comparison_for_its_requested_target() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let ctx = egui::Context::default();
    let fish = Appearance {
        body_length_mm: 25,
        body_depth_pct: 32,
        dorsal_length_pct: 48,
        dorsal_height_pct: 20,
        ..Genome::form_founder(TailForm::Triangle, Sex::Sire).appearance(Sex::Sire)
    };
    let output = frame(&ctx, Vec::new(), |ui| {
        standard_comparison(ui, TailForm::Fan, fish, f32::from(fish.body_length_mm))
    });
    assert!(has_text(&output, "Контур рыбы · Триангель"));
    assert!(has_text(&output, "Веерохвостые"));
    assert!(has_text(&output, "минимум 12,5 мм"));
    assert!(has_text(&output, "Идеальные размеры · 1 из 2"));
    assert!(has_text(&output, "Высота корпуса · 8,0 мм (32% корпуса)"));
    assert!(has_text(
        &output,
        "Спинной плавник · длина 12,0 мм (48% корпуса), высота 5,0 мм (20% корпуса)"
    ));
}

#[test]
fn an_archive_photo_identifies_the_book_and_the_page_without_opening_an_external_file() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let ctx = egui::Context::default();
    let book = guppy_garden::breeding_room::BreedingRoom::default();
    let mut page = GuidePage {
        topic: Topic::Sources,
        ..Default::default()
    };
    let mut draw = |ui: &mut egui::Ui| {
        show(ui, &mut page, &book);
    };
    let action = "Посмотреть вилочную гуппи и гвоздику";
    scroll_to_text(&ctx, action, &mut draw);
    let [pressed, released] = click_frames(&ctx, action, &mut draw);
    let photo = scroll_to_text(&ctx, "с. 7, верхний кадр", &mut draw);
    assert!(has_text(&photo, "Вилочная гуппи"));
    assert!(has_text(&photo, "с. 7, верхний кадр"));
    assert!(has_text(&photo, "guppi_i_drugie_zhivorodyashie.rar"));
    assert!(
        [&pressed, &released, &photo].into_iter().all(|output| {
            output.platform_output.commands.iter().all(|cmd| {
                !matches!(cmd, egui::OutputCommand::OpenUrl(_))
            })
        })
    );
}
