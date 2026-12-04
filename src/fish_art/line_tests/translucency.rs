use super::*;
use crate::fish_art::{BroodAge, InspectionAngle, inspect_line, line_skin::INNER_UV};

fn flank(image: &ColorImage, sex: Sex, along: f32, across: f32) -> [u8; 4] {
    let root = super::super::tail_root(sex);
    let u = root + along * (1. - root);
    let (top, bottom) = super::super::motion::body_section(sex, u);
    sample_atlas(image, false, u, top + (bottom - top) * across).to_srgba_unmultiplied()
}

#[test]
fn red_endler_transmits_through_the_stem_and_retains_opaque_flank_pigment() {
    let photo = |sex| {
        let look = Genome::founder(Strain::RedEndler, sex).appearance(sex);
        skin(&portrait(&Context::default(), sex, look, 0.))
    };
    let dam = photo(Sex::Dam);
    let stem = flank(&dam, Sex::Dam, 0.13, 0.48)[3];
    let abdomen = flank(&dam, Sex::Dam, 0.55, 0.60)[3];
    assert!(
        stem > 10 && stem + 70 < abdomen,
        "peduncle {stem}, abdomen {abdomen}"
    );
    let sire = photo(Sex::Sire);
    let [red, green, _, alpha] = flank(&sire, Sex::Sire, 0.62, 0.48);
    assert!(
        red.saturating_sub(green) > 85 && alpha > 210,
        "flank {red} {green} {alpha}"
    );
}

#[test]
fn albino_koi_dorsal_keeps_its_sex_specific_pigment_and_transmission() {
    let median_dorsal = |sex| {
        let look = Genome::founder(Strain::RedKoiAlbino, sex).appearance(sex);
        let image = skin(&portrait(&Context::default(), sex, look, 0.));
        let photo_width = (image.width() * 2).div_ceil(3);
        let photo_height = (image.height() * 2).div_ceil(3);
        let mut pixels = Vec::new();
        for y in photo_height..image.height() {
            for x in 0..photo_width {
                let pixel = image[(x, y)].to_srgba_unmultiplied();
                if pixel[3] > 10 {
                    pixels.push(pixel);
                }
            }
        }
        assert!(pixels.len() > 25);
        pixels.sort_unstable_by_key(|p| p[3]);
        pixels[pixels.len() / 2]
    };
    let dam = median_dorsal(Sex::Dam);
    let sire = median_dorsal(Sex::Sire);
    assert!(
        dam[3] < 125 && sire[3] > 190 && sire[0] > sire[2].saturating_add(100),
        "female {dam:?}, male {sire:?}"
    );
}

#[test]
fn the_soft_axial_layer_follows_the_female_through_an_inspection_turn() {
    for (strain, sex, visible) in [
        (Strain::RedEndler, Sex::Dam, true),
        (Strain::RedKoiAlbino, Sex::Dam, true),
        (Strain::RedEndler, Sex::Sire, false),
        (Strain::MoscowBlue, Sex::Dam, false),
    ] {
        let look = Genome::founder(strain, sex).appearance(sex);
        let mut angle = InspectionAngle::default();
        let mut widths = Vec::new();
        for delta in [vec2(0., 0.), vec2(103., 18.)] {
            angle.drag(delta);
            let ctx = Context::default();
            let out = ctx.run(Default::default(), |ctx| {
                inspect_line(
                    &ctx.layer_painter(egui::LayerId::background()),
                    sex,
                    look,
                    pos2(180., 110.),
                    220.,
                    BroodAge::ADULT,
                    angle,
                    0.,
                );
            });
            let axial: Vec<_> = meshes(&out)
                .flat_map(|m| &m.vertices)
                .filter(|v| v.uv == INNER_UV)
                .collect();
            assert_eq!(!axial.is_empty(), visible, "{strain:?} {sex:?}");
            if visible {
                assert!(axial.iter().any(|v| v.color.a() == 0));
                assert!(axial.iter().any(|v| (70..190).contains(&v.color.a())));
                widths.push(
                    Rect::from_points(&axial.iter().map(|v| v.pos).collect::<Vec<_>>()).width(),
                );
            }
        }
        if visible {
            assert!(widths[1] < widths[0] * 0.72, "{widths:?}");
        }
    }
}
