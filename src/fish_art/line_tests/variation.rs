use super::*;
use crate::fish_art::{BroodAge, line_portrait_at_age};
use guppy_garden::breeding_room::{BirthVariation, BreedingRoom, FshExchange};
use rand::{SeedableRng, rngs::StdRng};

fn frame(genome: Genome, age: BroodAge) -> ColorImage {
    frame_for(genome.appearance(genome.sex()), genome.sex(), age)
}

fn frame_for(look: Appearance, sex: Sex, age: BroodAge) -> ColorImage {
    let rect = Rect::from_min_size(egui::Pos2::ZERO, vec2(340., 160.));
    let output = Context::default().run(Default::default(), |ctx| {
        let painter = ctx
            .layer_painter(egui::LayerId::background())
            .with_clip_rect(rect);
        line_portrait_at_age(&painter, sex, look, rect.center(), 125., 0., age);
    });
    rasterized(&output, [340, 160])
}

#[test]
fn a_recorded_tail_change_appears_in_adult_comparison_with_the_same_body_and_scale() {
    let mut room = BreedingRoom::default();
    let sire = room.fish(room.family().pair[1]).unwrap().genome;
    let mut genome = serde_json::to_value(sire).unwrap();
    genome["selection"]["fin_variation"] = serde_json::json!({
        "tail_length": [0, 0], "dorsal_tint": [0, 0],
        "tail_notch": [3, 3], "flank_spot": [4, 4],
    });
    let file =
        FshExchange::new("Test sire", serde_json::from_value(genome).unwrap(), None).unwrap();
    let sire_id = room.import_fsh(&file).unwrap();
    room.select(sire_id).unwrap();
    let brood = room
        .cross_with_count(6, &mut StdRng::seed_from_u64(9))
        .unwrap();
    let id = room.broods[brood].first + 1;
    assert_eq!(room.birth_variation(id), Some(BirthVariation::TailNotch));
    let fish = room.fish(id).unwrap();
    let before = room.appearance_before_birth_variation(id).unwrap();
    let after = fish.look();
    assert_eq!(before.flank_spot, after.flank_spot);
    assert_eq!(
        frame_for(before, fish.sex, BroodAge::NEWBORN),
        frame_for(after, fish.sex, BroodAge::NEWBORN),
    );

    let before = frame_for(before, fish.sex, BroodAge::ADULT);
    let after = frame_for(after, fish.sex, BroodAge::ADULT);
    let changed = before
        .pixels
        .iter()
        .zip(&after.pixels)
        .enumerate()
        .filter_map(|(i, (a, b))| (a != b).then_some(i % before.width()))
        .collect::<Vec<_>>();
    assert!(
        changed.len() > 25,
        "adult tail contrast: {} pixels",
        changed.len()
    );
    assert!(changed.into_iter().all(|x| x < before.width() / 2));
}

#[test]
fn inherited_fin_variation_is_visible_in_adult_geometry_and_pigment() {
    let base = Genome::founder(Strain::CobaltSail, Sex::Sire);
    let changed = |tail, tint| {
        let mut genome = serde_json::to_value(base).unwrap();
        genome["selection"]["fin_variation"] = serde_json::json!({
            "tail_length": [tail, 0], "dorsal_tint": [tint, 0],
        });
        serde_json::from_value::<Genome>(genome).unwrap()
    };
    let long_tail = changed(8, 0);
    let tinted = changed(0, 12);
    let newborn = frame(base, BroodAge::NEWBORN);
    assert_eq!(frame(long_tail, BroodAge::NEWBORN), newborn);
    assert_eq!(frame(tinted, BroodAge::NEWBORN), newborn);

    let adult = frame(base, BroodAge::ADULT);
    let silhouette = |img: &ColorImage| {
        (0..img.width())
            .find(|&x| (0..img.height()).any(|y| img[(x, y)].a() > 25))
            .unwrap()
    };
    assert!(silhouette(&frame(long_tail, BroodAge::ADULT)) + 2 < silhouette(&adult));
    let dorsal = frame(tinted, BroodAge::ADULT);
    assert!(
        adult
            .pixels
            .iter()
            .zip(&dorsal.pixels)
            .all(|(a, b)| a.a() == b.a())
    );
    let recoloured = adult
        .pixels
        .iter()
        .zip(&dorsal.pixels)
        .filter(|(a, b)| a != b)
        .count();
    assert!(recoloured > 100, "only {recoloured} recoloured pixels");
}

#[test]
fn flank_spot_recolors_only_the_flank_and_the_notch_changes_the_adult_silhouette() {
    let base = Genome::founder(Strain::CobaltSail, Sex::Sire);
    let variant = |tail, spot| {
        let mut genome = serde_json::to_value(base).unwrap();
        genome["selection"]["fin_variation"] = serde_json::json!({
            "tail_length": [0, 0], "dorsal_tint": [0, 0],
            "tail_notch": [tail, 0], "flank_spot": [spot, 0],
        });
        serde_json::from_value::<Genome>(genome).unwrap()
    };
    let newborn = frame(base, BroodAge::NEWBORN);
    assert_eq!(frame(variant(3, 0), BroodAge::NEWBORN), newborn);
    assert_eq!(frame(variant(0, 1), BroodAge::NEWBORN), newborn);

    let adult = frame(base, BroodAge::ADULT);
    let spot = frame(variant(0, 1), BroodAge::ADULT);
    let moved = frame(variant(0, 3), BroodAge::ADULT);
    let notch = frame(variant(3, 0), BroodAge::ADULT);
    let spot_pixels = |image: &ColorImage| {
        adult
            .pixels
            .iter()
            .zip(&image.pixels)
            .enumerate()
            .filter_map(|(i, (a, b))| (a != b).then_some(i % adult.width()))
            .collect::<Vec<_>>()
    };
    let front = spot_pixels(&spot);
    let rear = spot_pixels(&moved);
    assert!(front.len() > 25 && rear.len() > 25);
    assert!(
        front.iter().sum::<usize>() / front.len() > rear.iter().sum::<usize>() / rear.len() + 10
    );
    assert!(
        adult
            .pixels
            .iter()
            .zip(&spot.pixels)
            .all(|(a, b)| a.a() == b.a())
    );
    assert!(
        adult
            .pixels
            .iter()
            .zip(&notch.pixels)
            .filter(|(a, b)| a.a() > 100 && b.a() < 30)
            .count()
            > 12
    );
    assert_eq!(
        base.appearance(base.sex()).tail_quality,
        variant(3, 0).appearance(base.sex()).tail_quality
    );
}
