use super::*;
use egui::{Context, Event, RawInput, Shape};
use guppy_garden::lineage::Strain;

fn draw_frame(
    ctx: &Context,
    photo: &mut Photo,
    spec: &mut GenotypeSpec,
    events: Vec<Event>,
) -> egui::FullOutput {
    let area = Rect::from_min_size(pos2(100., 100.), vec2(760., 400.));
    ctx.run(
        RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(960., 600.))),
            events,
            ..Default::default()
        },
        |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                photo.draw(ui, area, spec);
            });
        },
    )
}

fn frame(ctx: &Context, photo: &mut Photo, spec: &mut GenotypeSpec, events: Vec<Event>) -> Pos2 {
    draw_frame(ctx, photo, spec, events)
        .shapes
        .iter()
        .filter_map(|s| match &s.shape {
            Shape::Circle(c) if c.stroke.width == 2. => Some(c.center),
            _ => None,
        })
        .nth(9)
        .expect("dorsal tip")
}

fn button(pos: Pos2, pressed: bool) -> Event {
    Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: Default::default(),
    }
}

#[test]
fn rapid_release_outside_the_panel_matches_normal_drag() {
    let mut outcomes = Vec::new();
    for frames in 1..=3 {
        let ctx = Context::default();
        let mut photo = Photo::new(
            &ctx,
            example(Sex::Sire),
            &GenotypeSpec::from_strain(Strain::ScarletFan, Sex::Sire),
        );
        let mut spec = GenotypeSpec::from_strain(Strain::ScarletFan, Sex::Sire);
        let before = spec;
        let start = frame(&ctx, &mut photo, &mut spec, vec![]);
        let end = pos2(start.x, 60.);
        let mut events = vec![Event::PointerMoved(start), button(start, true)];
        if frames >= 2 {
            frame(&ctx, &mut photo, &mut spec, std::mem::take(&mut events));
        }
        events.push(Event::PointerMoved(end));
        if frames == 3 {
            frame(&ctx, &mut photo, &mut spec, std::mem::take(&mut events));
        }
        events.push(button(end, false));
        frame(&ctx, &mut photo, &mut spec, events);
        assert!(photo.dragging.is_none());
        assert_ne!(before, spec);
        assert!(photo.points[9].y < 0.);
        outcomes.push(photo.points[9].y);
    }
    // A held frame at the edge can extend the ordinary drag a little more.
    assert_eq!(outcomes[0], outcomes[1]);
    assert!(outcomes[2] <= outcomes[1]);
}

#[test]
fn crossing_a_marker_with_an_external_press_does_not_move_it() {
    let ctx = Context::default();
    let mut photo = Photo::new(
        &ctx,
        example(Sex::Sire),
        &GenotypeSpec::from_strain(Strain::ScarletFan, Sex::Sire),
    );
    let mut spec = GenotypeSpec::from_strain(Strain::ScarletFan, Sex::Sire);
    let point = frame(&ctx, &mut photo, &mut spec, vec![]);
    let before = photo.points;
    let start = pos2(point.x, 30.);
    let end = pos2(point.x, 450.);
    frame(
        &ctx,
        &mut photo,
        &mut spec,
        vec![
            button(start, true),
            Event::PointerMoved(point),
            button(end, false),
        ],
    );
    assert_eq!(photo.points, before);
    assert!(photo.dragging.is_none());
}

#[test]
fn all_traced_fins_survive_cross_and_exchange() {
    use guppy_garden::breeding_room::{BreedingRoom, FishFile, RoeExchange};
    use rand::{SeedableRng, rngs::StdRng};
    let mut room = BreedingRoom::default();
    room.set_nursery_owner("Marina").unwrap();
    let mut photo = Photo::new(
        &Context::default(),
        example(Sex::Sire),
        &GenotypeSpec::from_strain(Strain::ScarletFan, Sex::Sire),
    );
    photo.points[9].y = -160.;
    let mut parents = vec![];
    for sex in [Sex::Dam, Sex::Sire] {
        let mut spec = GenotypeSpec::from_strain(Strain::ScarletFan, sex);
        photo.fit(&mut spec);
        let genome = spec.build().unwrap();
        let look = genome.appearance(sex);
        let root = photo.points[1];
        let (axis, up) = axes(photo.points[0], root);
        for (i, ids) in FIN_POINTS.iter().enumerate() {
            let points = crate::fish_art::fin_landmarks(&look, i).unwrap();
            for (&id, p) in ids.iter().zip(points) {
                assert!(
                    (root + axis * p.x + up * p.y).distance(photo.points[id]) < 0.44,
                    "{sex:?} point {id}"
                );
            }
        }
        let id = room.create_founder(&format!("{sex:?}"), genome).unwrap();
        parents.push(id);
        let bytes = room.export_fsh(id).unwrap().encode().unwrap();
        let FishFile::Fsh(file) = FishFile::decode(&bytes).unwrap() else {
            panic!()
        };
        assert_eq!(file.genome(), genome);
    }
    for id in parents {
        room.select(id).unwrap();
    }
    let brood = room
        .cross_with_count(8, &mut StdRng::seed_from_u64(512))
        .unwrap();
    let bytes = room.export_roe(brood, false).unwrap().encode().unwrap();
    let mut receiver = BreedingRoom::default();
    let ids = receiver
        .import_roe(RoeExchange::decode(&bytes).unwrap())
        .unwrap();
    for (a, b) in room.broods[brood].ids().zip(ids) {
        let genome = room.fish(a).unwrap().genome;
        assert_eq!(receiver.fish(b).unwrap().genome, genome);
        assert!(
            genome
                .appearance(Sex::Sire)
                .fin_contours
                .iter()
                .all(Option::is_some)
        );
    }
}

#[test]
fn dragging_both_ends_of_a_numbered_ray_handles_mirroring_and_zoom() {
    // All nine bases and tips are on screen. The selected pair is painted
    // last so it remains reachable when several sockets share a position.
    let handles = |output: &egui::FullOutput| {
        let rings: Vec<_> = output
            .shapes
            .iter()
            .filter_map(|s| match &s.shape {
                Shape::Circle(c) if c.stroke.width > 0. => Some(c.center),
                _ => None,
            })
            .collect();
        assert_eq!(rings.len(), 18);
        [rings[16], rings[17]]
    };
    for sex in [Sex::Dam, Sex::Sire] {
        let ctx = Context::default();
        for group in 2..=6 {
            let mut outcomes = Vec::new();
            for mirror in [false, true] {
                let mut spec = GenotypeSpec::from_strain(Strain::ScarletFan, sex);
                let mut photo = Photo::new(&ctx, example(sex), &spec);
                if mirror {
                    photo.reflect_guides();
                }
                photo.group = group;
                photo.edit_rays = true;
                photo.selected_ray = 4;
                let fin = photo.selected_fin().unwrap();
                let before = spec;
                let mut ends = handles(&draw_frame(&ctx, &mut photo, &mut spec, vec![]));
                let base = ends[0];
                draw_frame(
                    &ctx,
                    &mut photo,
                    &mut spec,
                    vec![button(base, true), button(base, false)],
                );
                assert_eq!(before, spec, "Selecting a ray must not fit the contour");
                let dx = if mirror { -37. } else { 37. };
                for end in [0, 1] {
                    let start = ends[end];
                    let finish = start
                        + if end == 0 {
                            vec2(dx, -28.)
                        } else {
                            vec2(dx, -900.)
                        };
                    let out = draw_frame(
                        &ctx,
                        &mut photo,
                        &mut spec,
                        vec![
                            Event::PointerMoved(start),
                            button(start, true),
                            Event::PointerMoved(finish),
                            button(finish, false),
                        ],
                    );
                    ends = handles(&out);
                    assert!(photo.dragging.is_none());
                    assert!(
                        Rect::from_min_size(pos2(100., 100.), vec2(760., 400.)).contains(ends[end])
                    );
                    let look = spec.build().unwrap().appearance(sex);
                    assert!(look.fin_contours[fin].is_some());
                    let offsets = look.fin_ray(fin, 4).unwrap();
                    assert_ne!(offsets[end], [0, 0]);
                    if end == 0 {
                        assert_eq!(offsets[1], [0, 0]);
                    } else {
                        assert!(photo.ray_guides(sex, &look).unwrap().points[4][1].y < 0.);
                        outcomes.push(offsets);
                    }
                    assert!((0..9).all(|ray| ray == 4 || look.fin_ray(fin, ray).is_none()));
                }
            }
            assert_eq!(outcomes[0], outcomes[1], "{sex:?} group {group}");
        }
    }
}
