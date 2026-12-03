use super::*;
use guppy_garden::lineage::{Genome, Strain};
use rand::{SeedableRng, rngs::StdRng};

#[test]
fn half_black_white_sire_and_dam_show_their_material_on_body_and_both_fin_webs() {
    for sex in [Sex::Sire, Sex::Dam] {
        let skin = template(sex, false);
        let fish = Genome::founder(Strain::HalfBlackWhite, sex).appearance(sex);
        let img = skin.color(pigments(sex, fish, false, BroodAge::ADULT));
        let mut totals = [(0, 0); 3];
        let mut eye = 0;
        let mut posterior = (0, 0);
        let mut ray_opacity = [(0u32, 0u32); 2];
        for (i, t) in skin.samples.iter().enumerate() {
            let (x, y) = (i % skin.width, i / skin.width);
            let u = (x as f32 + 0.5) / skin.width as f32;
            let v = (y as f32 + 0.5) / skin.height as f32;
            let body_u = (u - tail_root(sex)) / (1. - tail_root(sex));
            let (top, bottom) = body_section(sex, u);
            let across = (v - top) / (bottom - top).max(0.01);
            if (0.03..0.30).contains(&body_u)
                && (0.15..0.85).contains(&across)
                && t.body_alpha >= 235
                && t.lower_fin == 0
            {
                let [r, g, b, a] = img[(x, y)].to_srgba_unmultiplied();
                let cool = sex == Sex::Sire || b.saturating_sub(r) >= 12;
                posterior.0 += u32::from(r.max(g) <= 57 && b <= 103 && a > 202 && cool);
                posterior.1 += 1;
            }
            for (part, yes, pos) in [
                (
                    0,
                    t.body_alpha >= 235 && t.eye < 2 && t.lower_fin == 0 && body_u > 0.68,
                    (x, y),
                ),
                (
                    1,
                    t.tail_alpha > 100 && t.source[3] >= 240,
                    (x + skin.width, y),
                ),
                (2, t.dorsal_alpha >= 215, (x, y + skin.height)),
            ] {
                if !yes {
                    continue;
                }
                let [r, g, b, a] = img[pos].to_srgba_unmultiplied();
                let expected = if sex == Sex::Sire {
                    r.min(g).min(b) >= 210 && r.max(g).max(b) - r.min(g).min(b) <= 16 && a > 174
                } else {
                    b.saturating_sub(r) >= 15 && g > r && (21..203).contains(&a)
                };
                totals[part].0 += u32::from(expected);
                totals[part].1 += 1;
            }
            if sex == Sex::Dam && t.tail_alpha > 100 && t.source[3] >= 240 {
                let ray = t.tail_print.clear_ray;
                if ray < 50 || ray > 170 {
                    let group = usize::from(ray > 170);
                    ray_opacity[group].0 += u32::from(img[(x + skin.width, y)].a());
                    ray_opacity[group].1 += 1;
                }
            }
            if t.eye > 220 && t.source[0].max(t.source[1]).max(t.source[2]) < 90 {
                let p = img[(x, y)];
                if p.a() > 200 && p.r().max(p.b()) < 112 {
                    eye += 1;
                }
            }
        }
        if sex == Sex::Dam {
            let [(web, n), (ray, m)] = ray_opacity;
            assert!(
                n > 20 && m > 20 && ray / m > web / n + 30,
                "{ray_opacity:?}"
            );
        }
        assert!(
            posterior.1 > 100 && posterior.0 * 100 >= posterior.1 * 96,
            "{sex:?} posterior {posterior:?}"
        );
        assert!(eye > 2, "{sex:?} eye");
        for (part, (good, all)) in totals.into_iter().enumerate() {
            assert!(
                all > 20 && good * 100 >= all * 96,
                "{sex:?}, part {part}: {good}/{all}"
            );
        }
    }
}

#[test]
fn half_black_white_single_copy_keeps_outcross_darkening_and_fry_matures() {
    let sex = Sex::Sire;
    let dam = Genome::founder(Strain::HalfBlackWhite, Sex::Dam);
    let sire = Genome::founder(Strain::MoscowBlack, sex);
    let son = Genome::offspring(dam, sire, sex, &mut StdRng::seed_from_u64(104));
    assert!(son.possible_child(dam, sire, sex));
    let skin = template(sex, false);
    let light = |genome: Genome, age| {
        let image = skin.color(pigments(sex, genome.appearance(sex), false, age));
        let mut sum = 0u32;
        let mut n = 0;
        for (i, t) in skin.samples.iter().enumerate() {
            let u = (i % skin.width) as f32 / skin.width as f32;
            let along = (u - tail_root(sex)) / (1. - tail_root(sex));
            if along < 0.68 || t.eye > 5 || t.body_alpha < 230 || t.lower_fin > 0 {
                continue;
            }
            sum += u32::from(image[(i % skin.width, i / skin.width)].to_srgba_unmultiplied()[1]);
            n += 1;
        }
        assert!(n > 30);
        sum / n
    };
    let white = light(dam, BroodAge::ADULT);
    let mixed = light(son, BroodAge::ADULT);
    let black = light(sire, BroodAge::ADULT);
    assert!(
        black + 10 < mixed && mixed + 20 < white,
        "{black} {mixed} {white}"
    );
    assert!(light(dam, BroodAge::NEWBORN) + 35 < white);
}

#[test]
fn half_black_white_pectoral_web_is_continuous_and_the_dams_rays_scatter_blue_light() {
    for sex in [Sex::Sire, Sex::Dam] {
        let fish = Genome::founder(Strain::HalfBlackWhite, sex).appearance(sex);
        let source = template(sex, false);
        let out = Context::default().run(Default::default(), |ctx| {
            texture_at_age(ctx, sex, fish, false, BroodAge::ADULT);
        });
        let atlas = out
            .textures_delta
            .set
            .iter()
            .find_map(|(_, data)| {
                let bevy_egui::egui::ImageData::Color(img) = &data.image;
                (img.width() == source.width + source.width / 2).then_some(img)
            })
            .unwrap();
        let mut good = 0;
        let mut total = 0;
        for y in (0.025 * source.height as f32) as usize..(0.120 * source.height as f32) as usize {
            for x in (0.83 * source.width as f32) as usize..(0.92 * source.width as f32) as usize {
                let [r, g, b, a] = atlas[(x, y)].to_srgba_unmultiplied();
                let expected = if sex == Sex::Sire {
                    (55..180).contains(&a) && r.min(g).min(b) > 222
                } else {
                    (24..195).contains(&a) && b.saturating_sub(r) > 68
                };
                good += u32::from(expected);
                total += 1;
            }
        }
        assert!(
            total > 50 && good * 100 >= total * 96,
            "{sex:?} pectoral {good}/{total}"
        );
        if sex == Sex::Dam {
            let mut rays = (0u32, 0u32);
            for (i, t) in source.samples.iter().enumerate() {
                if t.source[3] < 242 || t.tail_alpha < 100 || t.tail_print.clear_ray < 175 {
                    continue;
                }
                let [r, _, b, a] = atlas[(i % source.width + source.width, i / source.width)]
                    .to_srgba_unmultiplied();
                if b.saturating_sub(r) > 80 && a >= 125 {
                    rays.0 += 1;
                }
                rays.1 += 1;
            }
            assert!(
                rays.1 > 20 && rays.0 * 100 > rays.1 * 95,
                "blue rays {rays:?}"
            );
        }
    }
}

#[test]
fn half_black_white_material_segregates_by_region_and_is_absent_in_other_founders() {
    for &strain in Strain::ALL {
        for sex in [Sex::Sire, Sex::Dam] {
            let paint = Genome::founder(strain, sex).appearance(sex).line_pigments;
            let expected = if strain == Strain::HalfBlackWhite {
                255
            } else {
                0
            };
            assert_eq!(
                [paint.white_body, paint.white_caudal, paint.white_dorsal],
                [expected; 3],
                "{strain:?} {sex:?}"
            );
        }
    }

    let dam = Genome::founder(Strain::HalfBlackWhite, Sex::Dam);
    let sire = Genome::founder(Strain::MoscowBlack, Sex::Sire);
    let mut rng = StdRng::seed_from_u64(104);
    let f1 = Genome::offspring(dam, sire, Sex::Dam, &mut rng);
    let mut encountered = std::collections::BTreeSet::new();
    for _ in 0..96 {
        let fry = Genome::offspring(f1, sire, Sex::Sire, &mut rng);
        let paint = fry.appearance(Sex::Sire).line_pigments;
        assert!(fry.possible_child(f1, sire, Sex::Sire));
        assert_eq!(paint.white_dorsal, paint.white_caudal);
        encountered.insert((paint.white_body, paint.white_caudal));
    }
    assert_eq!(encountered, [(0, 0), (0, 128), (128, 0), (128, 128)].into());
}

#[test]
fn half_black_white_posterior_depends_on_the_inherited_marking_in_a_backcross() {
    let white = Genome::founder(Strain::HalfBlackWhite, Sex::Dam);
    let blue = Genome::founder(Strain::BluePlatinum, Sex::Sire);
    let mut rng = StdRng::seed_from_u64(105);
    let daughter = Genome::offspring(white, blue, Sex::Dam, &mut rng);
    let skin = template(Sex::Sire, false);
    let mut samples = [None; 2];
    for _ in 0..96 {
        let son = Genome::offspring(daughter, blue, Sex::Sire, &mut rng);
        let look = son.appearance(Sex::Sire);
        let marked = usize::from(look.ornaments & HALF_BLACK != 0);
        if look.line_pigments.white_body != 128 || samples[marked].is_some() {
            continue;
        }
        assert!(son.possible_child(daughter, blue, Sex::Sire));
        let loaded: Genome = serde_json::from_str(&serde_json::to_string(&son).unwrap()).unwrap();
        assert_eq!(loaded.appearance(Sex::Sire), look);
        let image = skin.color(pigments(Sex::Sire, look, false, BroodAge::ADULT));
        let mut sum = 0u32;
        let mut count = 0;
        for (i, t) in skin.samples.iter().enumerate() {
            if t.half < 235 || t.body_alpha < 245 || t.lower_fin != 0 {
                continue;
            }
            sum += u32::from(image[(i % skin.width, i / skin.width)].to_srgba_unmultiplied()[1]);
            count += 1;
        }
        assert!(count > 200);
        samples[marked] = Some(sum / count);
        if samples.iter().all(Option::is_some) {
            break;
        }
    }
    let [plain, marked] = samples.map(|mean| mean.expect("both backcross classes"));
    assert!(marked < 55 && plain > marked + 65, "{marked} vs {plain}");
}
