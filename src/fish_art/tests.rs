use super::{StockAquarium, portrait};
use bevy_egui::egui::{
    self, Color32, ColorImage, Context, FullOutput, Mesh, Painter, Rect, Shape, TextureId, pos2,
    vec2,
};
use guppy_garden::{BodyColor, Fish, Garden, Sex};
use std::sync::Arc;

fn frame(ctx: &Context, mut draw: impl FnMut(&Painter)) -> FullOutput {
    ctx.run(Default::default(), |ctx| {
        draw(&ctx.layer_painter(egui::LayerId::background()))
    })
}

fn specimens(out: &FullOutput) -> Vec<&Mesh> {
    out.shapes
        .iter()
        .filter_map(|shape| match &shape.shape {
            Shape::Mesh(mesh) if mesh.texture_id != TextureId::default() => Some(mesh.as_ref()),
            _ => None,
        })
        .collect()
}

fn photo(fish: &Fish, color: BodyColor) -> Arc<ColorImage> {
    let out = frame(&Context::default(), |p| {
        portrait(p, fish, color, pos2(320., 210.), 210., 1., 0.);
    });
    let skins = specimens(&out);
    assert_eq!(
        skins.len(),
        1,
        "a fish must draw one skin with its own texture"
    );
    let (_, change) = out
        .textures_delta
        .set
        .iter()
        .find(|(id, _)| *id == skins[0].texture_id)
        .unwrap();
    let egui::ImageData::Color(image) = &change.image;
    image.clone()
}

fn pixel(image: &ColorImage, u: f32, v: f32) -> Color32 {
    image[(
        (u * image.width() as f32) as usize,
        (v * image.height() as f32) as usize,
    )]
}

fn near_uv(mesh: &Mesh, u: f32, v: f32) -> egui::Pos2 {
    mesh.vertices
        .iter()
        .min_by(|a, b| {
            a.uv.distance_sq(pos2(u, v))
                .total_cmp(&b.uv.distance_sq(pos2(u, v)))
        })
        .unwrap()
        .pos
}

#[test]
fn classic_tail_gene_changes_the_fan_without_widening_the_head_or_the_experiment_line() {
    let ctx = Context::default();
    let narrow = Garden::new().parent(Sex::Sire);
    let mut wide = narrow;
    wide.genes.tail = serde_json::from_str("[0, 1]").unwrap();
    let out = frame(&ctx, |p| {
        for (fish, color) in [
            (&narrow, BodyColor::Coral),
            (&wide, BodyColor::Coral),
            (&narrow, BodyColor::Grey),
            (&wide, BodyColor::Grey),
        ] {
            portrait(p, fish, color, pos2(250., 175.), 140., 1., 0.5);
        }
    });
    let skins = specimens(&out);
    let tail_height = |m| near_uv(m, 0.10, 0.).distance(near_uv(m, 0.10, 1.));
    assert!(tail_height(skins[1]) > tail_height(skins[0]) * 1.40);
    assert_eq!(near_uv(skins[0], 0.94, 0.47), near_uv(skins[1], 0.94, 0.47));
    assert_eq!(skins[2].vertices, skins[3].vertices);
    assert!(tail_height(skins[2]) > tail_height(skins[0]) * 1.35);
}

#[test]
fn stock_females_show_moving_pelvic_fins_across_palettes_and_portrait_sizes() {
    use super::line_tests::{pixels_below_belly, rasterized};

    let fish = Garden::new().parent(Sex::Dam);
    let colors = [
        BodyColor::Grey, BodyColor::Blond, BodyColor::Sapphire, BodyColor::Turquoise, BodyColor::Coral,
    ];
    for (color, size, direction) in colors.map(|color| (color, 205., 1.)).into_iter()
        .chain([(BodyColor::Grey, 95., -1.)])
    {
        let visible = [0., 1.5, 3., 4.5].map(|phase| {
            let out = frame(&Context::default(), |p| {
                let mut pose = super::Pose::portrait(pos2(260., 110.), size, direction, 0.);
                pose.fin_phase = phase;
                super::draw_fish(p, &fish, color, pose, None);
            });
            let mesh = specimens(&out)[0];
            let belly = [0.50, 0.55, 0.60].map(|u| {
                near_uv(mesh, u, super::motion::body_section(fish.sex, u).1)
            });
            pixels_below_belly(&rasterized(&out, [520, 220]), belly)
        });
        let count = visible.each_ref().map(Vec::len);
        assert!(count.iter().all(|&n| n >= 5), "{color:?} at {size}: {count:?}");
        assert!(visible.windows(2).any(|pair| pair[0] != pair[1]), "{color:?} at {size} stayed still");
    }
}

#[test]
fn external_specimen_uses_its_photo_and_moves_its_tail_more_than_its_eye() {
    let ctx = Context::default();
    let texture = ctx.load_texture(
        "specimen",
        ColorImage::filled([400, 170], Color32::WHITE),
        egui::TextureOptions::LINEAR,
    );
    let out = frame(&ctx, |p| {
        for t in [0.15, 0.69] {
            super::specimen(p, &texture, pos2(300., 140.), 170., t);
        }
    });
    let poses = specimens(&out);
    assert_eq!(poses.len(), 2);
    assert!(poses.iter().all(|mesh| mesh.texture_id == texture.id()));
    let travel = |u, v| near_uv(poses[0], u, v).distance(near_uv(poses[1], u, v));
    assert!(travel(0.05, 0.) > travel(0.94, 0.47) * 3. + 2.);
}

#[test]
fn turning_toward_the_glass_keeps_the_face_closed_between_the_eyes() {
    let garden = Garden::new();
    let center = pos2(300., 200.);
    let out = frame(&Context::default(), |p| {
        portrait(
            p,
            &garden.parent(Sex::Dam),
            BodyColor::Grey,
            center,
            115.,
            0.,
            0.70,
        );
    });
    let mesh = specimens(&out)[0];
    let (_, upload) = out
        .textures_delta
        .set
        .iter()
        .find(|(id, _)| *id == mesh.texture_id)
        .unwrap();
    let egui::ImageData::Color(image) = &upload.image;
    for point in [center + vec2(0.5, -2.5), center + vec2(0.5, 0.5)] {
        let mut alpha = 0;
        for indices in mesh.triangles() {
            let [a, b, c] = indices.map(|i| mesh.vertices[i as usize]);
            let cross = |a: egui::Vec2, b: egui::Vec2| a.x * b.y - a.y * b.x;
            let area = cross(b.pos - a.pos, c.pos - a.pos);
            let wa = cross(b.pos - point, c.pos - point) / area;
            let wb = cross(c.pos - point, a.pos - point) / area;
            let wc = 1. - wa - wb;
            if wa >= 0. && wb >= 0. && wc >= 0. {
                let uv = a.uv.to_vec2() * wa + b.uv.to_vec2() * wb + c.uv.to_vec2() * wc;
                alpha = alpha.max(pixel(image, uv.x, uv.y).a());
            }
        }
        assert!(
            alpha > 220,
            "transparent hole in the face at {point:?}, opacity {alpha}"
        );
    }
}

#[test]
fn hidden_carrier_uses_the_same_skin_and_never_uploads_again_when_it_moves() {
    let ctx = Context::default();
    let garden = Garden::new();
    let founders = [garden.fish(2).unwrap(), garden.fish(4).unwrap()];
    assert_ne!(founders[0].genes.color, founders[1].genes.color);
    let draw = |p: &Painter, t| {
        for fish in &founders {
            portrait(
                p,
                fish,
                garden.model.color(fish.genes),
                pos2(280., 180.),
                144.,
                1.,
                t,
            );
        }
    };
    let first = frame(&ctx, |p| draw(p, 0.));
    let skins = specimens(&first);
    assert_eq!(
        skins.len(),
        2,
        "each founder should have a photographic skin"
    );
    assert_eq!(skins[0].texture_id, skins[1].texture_id);
    assert_eq!(skins[0].vertices, skins[1].vertices);
    let next = frame(&ctx, |p| draw(p, 0.4));
    assert!(
        next.textures_delta
            .set
            .iter()
            .all(|(id, _)| *id != skins[0].texture_id)
    );
    assert_ne!(specimens(&next)[0].vertices, skins[0].vertices);
}

#[test]
fn blond_softens_body_pigment_and_preserves_the_red_fin_and_pupil_in_both_sexes() {
    let garden = Garden::new();
    for (sex, eye_u, eye_v) in [(Sex::Dam, 0.916, 0.453), (Sex::Sire, 0.926, 0.477)] {
        let fish = garden.parent(sex);
        let grey = photo(&fish, BodyColor::Grey);
        let blond = photo(&fish, BodyColor::Blond);
        let flank = pixel(&grey, 0.66, 0.50);
        let light = pixel(&blond, 0.66, 0.50);
        assert!(light.r() > flank.r() + 24 && light.g() > flank.g() + 16);
        assert!(light.r() > light.b() + 14);
        assert_eq!(flank.a(), light.a());
        let eye = pixel(&grey, eye_u, eye_v);
        assert!(eye.r() < 45, "sample should be the dark pupil");
        assert_eq!(eye, pixel(&blond, eye_u, eye_v));
        let tail = pixel(&grey, 0.12, 0.50);
        assert!(tail.r() > tail.g() + 48);
        assert_eq!(tail, pixel(&blond, 0.12, 0.50));
    }
}

#[test]
fn classic_fin_colors_and_inherited_spots_remain_visible() {
    let mut fish = Garden::new().parent(Sex::Sire);
    let blue = photo(&fish, BodyColor::Sapphire);
    let turquoise = photo(&fish, BodyColor::Turquoise);
    let coral = photo(&fish, BodyColor::Coral);
    let (a, b, c) = (
        pixel(&blue, 0.12, 0.50),
        pixel(&turquoise, 0.12, 0.50),
        pixel(&coral, 0.12, 0.50),
    );
    assert!(a.b() > a.g() + 25 && b.g() > b.r() + 30 && b.g() >= b.b() && c.r() > c.g() + 40);
    fish.genes.pattern = serde_json::from_str("[1, 1]").unwrap();
    let marked = photo(&fish, BodyColor::Sapphire);
    let mut darkened = 0;
    for y in 37..60 {
        for x in 42..78 {
            let (u, v) = (x as f32 / 100., y as f32 / 100.);
            if pixel(&blue, u, v)
                .b()
                .saturating_sub(pixel(&marked, u, v).b())
                > 30
            {
                darkened += 1;
            }
        }
    }
    assert!(darkened > 10);
    assert_eq!(pixel(&blue, 0.926, 0.477), pixel(&marked, 0.926, 0.477));
}

#[test]
fn turn_shows_a_body_and_swimming_fish_stay_inside_the_glass() {
    let ctx = Context::default();
    let garden = Garden::new();
    let turn = frame(&ctx, |p| {
        portrait(
            p,
            &garden.parent(Sex::Sire),
            BodyColor::Grey,
            pos2(250., 160.),
            150.,
            0.,
            1.,
        )
    });
    let skin = specimens(&turn);
    assert_eq!(skin.len(), 1);
    assert!(skin[0].calc_bounds().width() > 60.);
    for (width, height) in [(310., 180.), (940., 240.)] {
        let tank = Rect::from_min_size(pos2(13., 29.), vec2(width, height));
        let pair = [Sex::Dam, Sex::Sire].map(|sex| garden.parent(sex));
        let mut aquarium = StockAquarium::new(pair.map(|fish| fish.id));
        let sequence = frame(&ctx, |p| {
            for step in 0..48 {
                aquarium.swim(p, tank, pair, garden.model, step as f32 * 0.37, None, None);
            }
        });
        let frames = specimens(&sequence);
        assert_eq!(frames.len(), 96);
        for mesh in frames {
            assert!(mesh.is_valid() && !mesh.indices.is_empty());
            assert!(
                tank.contains_rect(mesh.calc_bounds()),
                "fish outside {tank:?}: {:?}",
                mesh.calc_bounds()
            );
        }
    }
}
