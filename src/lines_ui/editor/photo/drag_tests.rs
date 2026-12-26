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
fn gallery_guides_stay_on_their_own_crop_and_fit_in_both_directions() {
    use Strain::*;
    let page = crate::field_guide::GuidePage::default();
    for strain in [
        MoscowBlue,
        YellowPearl,
        Marlboro,
        Flamenco,
        GreenDelta,
        PearlLemon,
        PearlGold,
        PearlGrey,
        Carnation,
        ScarletFan,
        CobaltSail,
        SpottedTurquoise,
        AmberDorsalZebra,
        ShortfinTangerine,
    ] {
        let sex = if strain == MoscowBlue {
            Sex::Dam
        } else {
            Sex::Sire
        };
        let ctx = Context::default();
        let mut spec = GenotypeSpec::from_strain(strain, sex);
        let frame = page.model_photo(strain, sex).unwrap();
        let rim = frame.landmarks.unwrap().tail_rim;
        let mut photo = Photo::new(&ctx, frame, &spec);
        let area = Rect::from_min_size(Pos2::ZERO, photo.texture.size_vec2());
        assert!(photo.measured_sample());
        assert!(photo.points.iter().all(|p| area.contains(*p)), "{strain:?}");
        let out = draw_frame(&ctx, &mut photo, &mut spec, vec![]);
        crate::fish_art::studio_guides(&ctx, out, &format!("{strain:?}"));
        let points = photo.points;
        let before = spec.build().unwrap().appearance(sex);
        spec.set_region_color(ColorRegion::Tail, [25, 30, 190]);
        photo.load_fins(&spec, Some(&before));
        assert_eq!(photo.points, points);
        photo.fit(&mut spec);
        let look = spec.build().unwrap().appearance(sex);
        let (axis, up) = axes(points[0], points[1]);
        if let Some(rim) = rim {
            photo.group = 2;
            photo.edit_rays = true;
            let guides = photo.ray_guides(sex, &look).unwrap();
            for (i, [x, y]) in [0, 1, 2, 3, 5, 6, 7, 8].into_iter().zip(rim) {
                let tip = pos2(x.into(), y.into());
                assert!(
                    guides.points[i][1].distance(tip) < 0.4,
                    "{strain:?} ray {i}"
                );
            }
        }
        for (fin, ids) in FIN_POINTS.iter().enumerate() {
            let fitted = crate::fish_art::fin_landmarks(&look, fin).unwrap();
            for (&id, offset) in ids.iter().zip(fitted) {
                let p = points[1] + axis * offset.x + up * offset.y;
                assert!(p.distance(points[id]) < 0.4, "{strain:?} point {id}");
            }
        }
    }
}

#[test]
fn editing_one_sample_fin_does_not_replace_other_fins_or_restore_an_old_guide() {
    let ctx = Context::default();
    let page = crate::field_guide::GuidePage::default();
    let mut spec = GenotypeSpec::from_strain(Strain::CobaltSail, Sex::Sire);
    for i in [3, 4] {
        spec.set_fin_contour(i, Some([[0, 0], [-500, 300], [-650, 0], [-500, -300]]));
        spec.set_fin_ray(i, 2, Some([[0, 0], [50, 550]]));
    }
    let mut photo = Photo::new(
        &ctx,
        page.model_photo(Strain::CobaltSail, spec.sex).unwrap(),
        &spec,
    );
    let before = spec.build().unwrap().appearance(spec.sex);
    let points = photo.points;
    spec.set_region_color(ColorRegion::Tail, [77, 95, 155]);
    photo.load_fins(&spec, Some(&before));
    assert_eq!(photo.points, points);
    assert!(photo.move_landmark(&mut spec, 9, None, vec2(0., -60.)));
    let after = spec.build().unwrap().appearance(spec.sex);
    assert_ne!(before.fin_contours[3], after.fin_contours[3]);
    assert_eq!(before.fin_contours[4], after.fin_contours[4]);
    assert_eq!(before.fin_rays[4], after.fin_rays[4]);
    let shifted = photo.points;
    assert!(shifted[9].y < 0.);
    spec.set_adult_measure(VisualMeasure::DorsalHeight, 120);
    photo.load_fins(&spec, Some(&after));
    assert_ne!(photo.points[9], shifted[9]);
    for i in FIN_POINTS[4] {
        assert_eq!(photo.points[i], points[i]);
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
    // All fifteen bases and tips are on screen. The selected pair is painted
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
        assert_eq!(rings.len(), 30);
        [rings[28], rings[29]]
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
                    assert!((0..15).all(|ray| ray == 4 || look.fin_ray(fin, ray).is_none()));
                }
            }
            assert_eq!(outcomes[0], outcomes[1], "{sex:?} group {group}");
        }
    }
}

#[test]
fn fine_tuning_a_new_ray_preserves_neighbouring_handles_and_the_opposite_end() {
    let page = crate::field_guide::GuidePage::default();
    let ctx = Context::default();
    for mirror in [false, true] {
        for group in [2, 3] {
            let mut spec = GenotypeSpec::from_strain(Strain::CobaltSail, Sex::Sire);
            let image = page.model_photo(Strain::CobaltSail, spec.sex).unwrap();
            let mut photo = Photo::new(&ctx, image, &spec);
            photo.group = group;
            photo.edit_rays = true;
            if mirror {
                photo.reflect_guides();
            }
            let fin = photo.selected_fin().unwrap();
            if group == 3 {
                photo.fit(&mut spec);
                spec.set_fin_ray(fin, 0, Some([[14, -18], [62, 20]]));
                spec.set_fin_ray(fin, 7, Some([[10, 4], [-8, 24]]));
            }
            let look = photo.guide_look(spec.build().unwrap().appearance(spec.sex));
            let (axis, up) = axes(photo.points[0], photo.points[1]);
            let delta = axis * 0.012 - up * 0.005;
            let unit = axis.length() / 1000.;
            for slot in 9..15 {
                let mut draft = spec;
                let state = photo.state();
                photo.selected_ray = slot;
                let before = photo.ray_guides(spec.sex, &look).unwrap();
                let tip = before.points[slot][1];
                let target = before.nearest(tip, slot, 1., Rect::EVERYTHING).unwrap();
                let mut remainder = egui::Vec2::ZERO;
                assert!(photo.move_ray(&mut draft, &look, target, delta, &mut remainder));
                let fitted = draft.build().unwrap().appearance(spec.sex);
                let after = photo.ray_guides(spec.sex, &fitted).unwrap();
                for (i, pair) in before.points.iter().enumerate() {
                    for (end, &p) in pair.iter().enumerate() {
                        let expected = if i == slot && end == 1 { p + delta } else { p };
                        let distance = after.points[i][end].distance(expected);
                        assert!(
                            distance < unit,
                            "fin {fin}, slot {slot}, {i}/{end}: {distance}"
                        );
                    }
                }
                photo.restore(state);
            }
        }
    }
}

#[test]
fn dragging_the_last_extra_ray_across_zero_does_not_restore_the_old_curve() {
    let mut spec = GenotypeSpec::from_strain(Strain::ScarletFan, Sex::Sire);
    let mut photo = Photo::new(&Context::default(), example(spec.sex), &spec);
    photo.group = 3;
    photo.edit_rays = true;
    photo.fit(&mut spec);
    spec.set_fin_contour(3, None);
    photo.fit_fin(&mut spec, 3);
    spec.set_fin_ray(3, 0, Some([[0, 0], [100, 0]]));
    let axis = photo.points[0] - photo.points[1];
    let before = spec.build().unwrap().appearance(spec.sex);
    let guides = photo.ray_guides(spec.sex, &before).unwrap();
    let start = guides.points[9][1];
    let point = guides.nearest(start, 9, 1., Rect::EVERYTHING).unwrap();
    let mut remainder = egui::Vec2::ZERO;
    for step in 1..=53 {
        let look = spec.build().unwrap().appearance(spec.sex);
        photo.move_ray(&mut spec, &look, point, -axis / 1000., &mut remainder);
        let look = spec.build().unwrap().appearance(spec.sex);
        let after = photo.ray_guides(spec.sex, &look).unwrap();
        let expected = start - axis * (step as f32 / 1000.);
        assert!(after.points[9][1].distance(expected) < axis.length() * 0.00101);
    }
}

#[test]
fn zoom_at_cursor_pan_and_edge_drag_use_one_photo_transform() {
    let ctx = Context::default();
    let mut spec = GenotypeSpec::from_strain(Strain::ScarletFan, Sex::Sire);
    let initial = spec;
    let mut photo = Photo::new(&ctx, example(spec.sex), &spec);
    let area = Rect::from_min_size(pos2(100., 100.), vec2(760., 400.));
    let anchor = frame(&ctx, &mut photo, &mut spec, vec![]);
    let wheel = |delta| egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: vec2(0., delta),
        modifiers: Default::default(),
    };
    let zoomed = frame(
        &ctx,
        &mut photo,
        &mut spec,
        vec![Event::PointerMoved(anchor), wheel(180.)],
    );
    let Camera::Manual(view) = photo.camera else {
        panic!("no zoom")
    };
    assert!(anchor.distance(zoomed) < 0.01);
    let right = |pos, pressed| Event::PointerButton {
        pos,
        button: egui::PointerButton::Secondary,
        pressed,
        modifiers: Default::default(),
    };
    let pan = vec2(34., 48.);
    frame(&ctx, &mut photo, &mut spec, vec![right(anchor, true)]);
    frame(
        &ctx,
        &mut photo,
        &mut spec,
        vec![Event::PointerMoved(anchor + pan)],
    );
    let start = frame(
        &ctx,
        &mut photo,
        &mut spec,
        vec![right(anchor + pan, false)],
    );
    assert!(start.distance(anchor + pan) < 0.01);
    assert_eq!(spec, initial);
    let before = photo.points[9];
    let end = start - vec2(0., 850.);
    let at = frame(
        &ctx,
        &mut photo,
        &mut spec,
        vec![
            button(start, true),
            Event::PointerMoved(end),
            button(end, false),
        ],
    );
    let Camera::Manual(next) = photo.camera else {
        panic!("lost close-up")
    };
    assert_eq!(view.scale, next.scale);
    assert!(area.contains(at));
    assert!(photo.points[9].y < 0.);
    assert!((photo.points[9] - before - (end - start) / view.scale).length() < 0.01);
    let edited = spec;
    frame(
        &ctx,
        &mut photo,
        &mut spec,
        vec![Event::PointerMoved(at), wheel(-1500.)],
    );
    assert!(matches!(photo.camera, Camera::Fit));
    assert_eq!(spec, edited);
}

#[test]
fn focused_fins_show_all_their_rays_in_rim_order() {
    use crate::fish_art::ray_layout::{ORDER, POSITIONS, number, phase};
    for (i, slot) in ORDER.into_iter().enumerate() {
        assert_eq!(number(slot), i + 1);
        assert_eq!(phase(POSITIONS[slot]), (i + 1) as f32);
    }
    let area = Rect::from_min_size(pos2(100., 100.), vec2(760., 400.));
    let page = crate::field_guide::GuidePage::default();
    for (strain, sex, group) in [
        (Strain::CobaltSail, Sex::Sire, 2),
        (Strain::MoscowBlue, Sex::Dam, 2),
        (Strain::ScarletFan, Sex::Sire, 3),
    ] {
        let ctx = Context::default();
        let mut spec = GenotypeSpec::from_strain(strain, sex);
        let original = spec;
        let mut photo = Photo::new(&ctx, page.model_photo(strain, sex).unwrap(), &spec);
        photo.group = group;
        photo.edit_rays = true;
        photo.camera = Camera::FocusPart;
        let out = draw_frame(&ctx, &mut photo, &mut spec, vec![]);
        let Camera::Manual(view) = photo.camera else {
            panic!("no close-up")
        };
        let look = photo.guide_look(spec.build().unwrap().appearance(sex));
        let guides = photo.ray_guides(sex, &look).unwrap();
        let hidden = guides.points[4][1];
        let outside = Rect::from_min_size(hidden + vec2(0.5, 0.), vec2(1., 1.));
        assert!(
            guides
                .nearest(outside.center(), 4, view.scale, outside)
                .is_none()
        );
        for p in guides.points.into_iter().flatten() {
            assert!(area.shrink(8.).contains(view.project(area, p)));
        }
        assert_eq!(original, spec);
        crate::fish_art::studio_guides(&ctx, out, &format!("{strain:?}-rays"));
        // A numeric length change can move a tip a long way off screen.
        photo.fit(&mut spec);
        let fin = photo.selected_fin().unwrap();
        spec.set_fin_ray(fin, 4, Some([[0, 0], [3000, 5000]]));
        photo.reveal_ray = true;
        photo.solo_ray = true;
        let out = draw_frame(&ctx, &mut photo, &mut spec, vec![]);
        let mut rings = 0;
        for shape in out.shapes {
            if let Shape::Circle(c) = shape.shape
                && c.stroke.width > 0.
            {
                assert!(area.shrink(8.).contains(c.center));
                rings += 1;
            }
        }
        assert_eq!(rings, 2);
    }
}

#[test]
fn dragging_the_belly_knot_changes_only_its_profile_section() {
    for sex in [Sex::Dam, Sex::Sire] {
        let ctx = Context::default();
        let mut spec = GenotypeSpec::from_strain(Strain::ScarletFan, sex);
        let mut photo = Photo::new(&ctx, example(sex), &spec);
        photo.group = 1;
        let look = spec.build().unwrap().appearance(sex);
        let original = crate::fish_art::body_landmarks(sex, look);
        let diamond = |out: &egui::FullOutput| {
            let knobs: Vec<_> = out.shapes.iter().filter_map(|s| match &s.shape {
                Shape::Path(p) if p.closed && p.points.len() == 4 && p.stroke.width == 1.5 =>
                    Some(Rect::from_points(&p.points).center()),
                _ => None,
            }).collect();
            assert_eq!(knobs.len(), 18);
            knobs[13]
        };
        let start = diamond(&draw_frame(&ctx, &mut photo, &mut spec, vec![]));
        let finish = start + vec2(0., 22.);
        draw_frame(&ctx, &mut photo, &mut spec, vec![button(start, true), button(finish, false)]);
        let edited = spec.build().unwrap().appearance(sex);
        let knots = edited.body_contour.unwrap();
        assert_eq!(knots[0], original[0]);
        for i in 0..9 {
            if i == 4 {
                assert!(knots[1][i][1] < original[1][i][1]);
            } else {
                assert_eq!(knots[1][i], original[1][i]);
            }
        }
        let anchors = [photo.points[0], photo.points[1]];
        assert_ne!(
            crate::fish_art::studio_portrait(sex, look, anchors),
            crate::fish_art::studio_portrait(sex, edited, anchors),
        );
    }
}

#[test]
fn dragging_the_ray_bend_keeps_both_endpoints_in_place() {
    for sex in [Sex::Dam, Sex::Sire] {
        let ctx = Context::default();
        let mut spec = GenotypeSpec::from_strain(Strain::ScarletFan, sex);
        let mut photo = Photo::new(&ctx, example(sex), &spec);
        photo.group = 2;
        photo.fit_fin(&mut spec, 4);
        photo.edit_rays = true;
        photo.solo_ray = true;
        let before = spec.build().unwrap().appearance(sex);
        let out = draw_frame(&ctx, &mut photo, &mut spec, vec![]);
        let start = out.shapes.iter().find_map(|s| match &s.shape {
            Shape::Path(p) if p.closed && p.points.len() == 4 && p.stroke.width == 2. =>
                Some(Rect::from_points(&p.points).center()),
            _ => None,
        }).expect("bend handle");
        let finish = start + vec2(10., -24.);
        draw_frame(&ctx, &mut photo, &mut spec, vec![button(start, true), button(finish, false)]);
        let after = spec.build().unwrap().appearance(sex);
        assert!(after.fin_ray_bend(4, photo.selected_ray).is_some());
        assert_eq!(before.fin_contours, after.fin_contours);
        assert_eq!(before.fin_rays, after.fin_rays);

        let [root, mouth] = [photo.points[1], photo.points[0]];
        let (axis, up) = axes(mouth, root);
        let points = FIN_POINTS[4].map(|i| photo.points[i].to_vec2());
        let surface = |look| FinSurface::new(points, 4, sex, [axis, up], look);
        let (a, b) = (surface(&before), surface(&after));
        let ray = photo.selected_ray;
        assert_eq!(a.handles(), b.handles());
        assert!((a.midpoints()[ray] - b.midpoints()[ray]).length() > 10.);
        assert_ne!(
            crate::fish_art::studio_portrait(sex, before, [mouth, root]),
            crate::fish_art::studio_portrait(sex, after, [mouth, root]),
        );
    }
}

#[test]
fn focus_point_centres_the_landmark_and_preserves_a_closer_zoom() {
    let ctx = Context::default();
    let mut spec = GenotypeSpec::from_strain(Strain::ScarletFan, Sex::Sire);
    let initial = spec;
    let mut photo = Photo::new(&ctx, example(spec.sex), &spec);
    photo.group = 1;
    let look = spec.build().unwrap().appearance(spec.sex);
    let profile = photo.profile(look, spec.sex);
    let (point, at) = profile.positions().nth(13).unwrap();
    photo.selected_body = Some(point);
    photo.focus_point(at);
    draw_frame(&ctx, &mut photo, &mut spec, vec![]);
    let Camera::Manual(view) = photo.camera else { panic!("expected close-up") };
    assert_eq!(view.focus, at);
    let closer = view.scale * 2.;
    photo.camera = Camera::Manual(View { focus: Pos2::ZERO, scale: closer });
    photo.focus_point(at);
    draw_frame(&ctx, &mut photo, &mut spec, vec![]);
    let Camera::Manual(view) = photo.camera else { panic!("expected close-up") };
    assert_eq!(view.focus, at);
    assert_eq!(view.scale, closer);
    assert_eq!(spec, initial);
}

#[test]
fn focus_ray_frames_the_full_bend_without_editing_the_fish() {
    let ctx = Context::default();
    let mut spec = GenotypeSpec::from_strain(Strain::ScarletFan, Sex::Sire);
    let mut photo = Photo::new(&ctx, example(spec.sex), &spec);
    photo.group = 2;
    photo.edit_rays = true;
    photo.selected_ray = 4;
    photo.fit(&mut spec);
    spec.set_fin_ray_bend(4, 4, Some([500, 900]));
    let original = spec;
    let look = photo.guide_look(spec.build().unwrap().appearance(spec.sex));
    let guides = photo.ray_guides(spec.sex, &look).unwrap();
    let bounds = guides.ray_bounds(4);
    photo.camera = Camera::FocusRay(bounds);
    photo.solo_ray = true;
    let out = draw_frame(&ctx, &mut photo, &mut spec, vec![]);
    let Camera::Manual(view) = photo.camera else { panic!("expected close-up") };
    let area = Rect::from_min_size(pos2(100., 100.), vec2(760., 400.));
    for point in bounds.into_iter().chain(guides.points[4]) {
        assert!(area.shrink(15.).contains(view.project(area, point)));
    }
    let bend = out.shapes.iter().find_map(|s| match &s.shape {
        Shape::Path(p) if p.closed && p.points.len() == 4 && p.stroke.width == 2. =>
            Some(Rect::from_points(&p.points).center()),
        _ => None,
    }).expect("bend handle");
    assert!(area.shrink(15.).contains(bend));
    assert!(view.focus.distance(bounds[0].lerp(bounds[1], 0.5)) < 0.01);
    assert_eq!(spec, original);
}

#[test]
fn arrow_keys_cycle_rays_in_rim_order_and_respect_text_focus() {
    use crate::fish_art::ray_layout::ORDER;
    let ctx = Context::default();
    let mut spec = GenotypeSpec::from_strain(Strain::ScarletFan, Sex::Sire);
    let initial = spec;
    let mut photo = Photo::new(&ctx, example(spec.sex), &spec);
    photo.group = 2;
    photo.edit_rays = true;
    photo.selected_ray = ORDER[0];
    let mut text = String::new();
    for (key, focus, expected) in [
        (egui::Key::ArrowLeft, false, ORDER[ORDER.len() - 1]),
        (egui::Key::ArrowRight, false, ORDER[0]),
        (egui::Key::ArrowRight, false, ORDER[1]),
        (egui::Key::ArrowRight, true, ORDER[1]),
    ] {
        let _ = ctx.run(RawInput {
            events: vec![Event::Key {
                key, physical_key: None, pressed: true, repeat: false,
                modifiers: Default::default(),
            }],
            ..Default::default()
        }, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                if focus {
                    ui.text_edit_singleline(&mut text).request_focus();
                }
                photo.ray_controls(ui, &mut spec);
            });
        });
        assert_eq!(photo.selected_ray, expected);
        assert_eq!(spec, initial);
    }
}

#[test]
fn ray_selector_marks_endpoint_and_bend_edits_until_reset() {
    use crate::fish_art::ray_layout::ORDER;
    let ctx = Context::default();
    let mut spec = GenotypeSpec::from_strain(Strain::ScarletFan, Sex::Sire);
    let mut photo = Photo::new(&ctx, example(spec.sex), &spec);
    photo.group = 2;
    photo.edit_rays = true;
    photo.fit_fin(&mut spec, 4);
    spec.set_fin_ray(4, ORDER[0], Some([[0, 0], [20, 10]]));
    spec.set_fin_ray_bend(4, ORDER[1], Some([5, 15]));
    for edited in [true, false] {
        let out = ctx.run(RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1600., 700.))),
            ..Default::default()
        }, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                ui.horizontal(|ui| photo.ray_controls(ui, &mut spec));
            });
        });
        for number in [1, 2] {
            let label = if edited { format!("{number} •") } else { number.to_string() };
            assert!(out.shapes.iter().any(|s| matches!(&s.shape, Shape::Text(t) if t.galley.text() == label)));
        }
        spec.set_fin_ray(4, ORDER[0], None);
        spec.set_fin_ray_bend(4, ORDER[1], None);
    }
}

#[test]
fn sampler_uses_selected_patch_size_and_clips_at_photo_edges() {
    let ctx = Context::default();
    let mut spec = GenotypeSpec::from_strain(Strain::ScarletFan, Sex::Sire);
    let dark = [20, 40, 60];
    let light = [230, 215, 200];
    let mut image = RgbImage::from_pixel(21, 21, image::Rgb(dark));
    for y in 9..=11 {
        for x in 9..=11 {
            image.put_pixel(x, y, image::Rgb(light));
        }
    }
    image.put_pixel(10, 10, image::Rgb([255; 3]));
    let mut photo = Photo::new(&ctx, image, &spec);
    photo.mode = Mode::Sampler;
    assert_eq!(photo.sample_radius, 1);
    let area = Rect::from_min_size(pos2(100., 100.), vec2(760., 400.));
    let center = area.center();
    for (radius, expected) in [(0, [255; 3]), (1, light), (3, dark)] {
        photo.sample_radius = radius;
        draw_frame(&ctx, &mut photo, &mut spec, vec![Event::PointerMoved(center)]);
        draw_frame(&ctx, &mut photo, &mut spec, vec![button(center, true)]);
        let mut picked = None;
        let _ = ctx.run(RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(960., 600.))),
            events: vec![button(center, false)],
            ..Default::default()
        }, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                picked = photo.draw(ui, area, &mut spec);
            });
        });
        assert_eq!(picked, Some(expected));
    }
    assert_eq!(photo.sample(Pos2::ZERO, 3), dark);
}
