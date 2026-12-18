// Keep the photographic alpha fringe inside the UV margin. The mesh itself
// defines the outer edge, including the three user-placed rim vertices.
use super::*;

pub(super) fn sample(shape: &Caudal, index: usize, q: f32, t: f32) -> Pos2 {
    match index {
        0 if shape.sex == Sex::Dam => volume::female_anal_uv(0.08 + 0.84 * q, 0.09 + 0.77 * t),
        0 => volume::anal_uv(t, 0.12 + 0.80 * q),
        1 => pos2(
            egui::lerp(fins::TILE_U.0..=fins::TILE_U.1, 0.08 + 0.78 * t) / ATLAS_WIDTH,
            egui::lerp(fins::TILE_V.0..=fins::TILE_V.1, 0.055 + 0.89 * q) / ATLAS_HEIGHT,
        ),
        // Before adulthood the male skin has no separate pelvic tile.
        2 if shape.sex == Sex::Sire && !shape.age.is_adult() => {
            let src = 0.68 + 0.025 * q;
            let (_, bottom) = motion::body_section(shape.sex, src);
            pos2(src / ATLAS_WIDTH, (bottom + 0.04 * t) / ATLAS_HEIGHT)
        }
        2 => pelvic::uv(pelvic::LINE_UV, 0.075 + 0.85 * q, 0.18 + 0.69 * t),
        3 | 4 => {
            let dorsal = index == 3;
            // The sail atlas runs from front to rear, opposite to the guide.
            let fraction = if dorsal { 1. - q } else { q };
            if let Some(uv) = show_sail_uv(
                shape.look,
                shape.age,
                dorsal,
                0.02 + 0.96 * fraction,
                0.025 + 0.95 * t,
            ) {
                return uv;
            }
            if dorsal {
                dorsal_uv(shape, q, t)
            } else {
                tail_uv(shape, q, t)
            }
        }
        _ => unreachable!("unknown traced fin"),
    }
}

fn dorsal_uv(shape: &Caudal, q: f32, t: f32) -> Pos2 {
    let male = shape.sex == Sex::Sire;
    let (u, v) = if shape.look.dorsal_form == DorsalForm::Natural {
        // A ray has two UV stations. On the photo the free ends sweep
        // backwards from their roots. Sampling vertical strips here
        // would bend the pigment bands across neighbouring rays.
        let (u0, u1, v1) = if male {
            (
                0.406 + 0.235 * (2. * q - q * q),
                0.382 + 0.242 * q,
                0.205 + 0.097 * ((q - 0.39) * 1.8).powi(2),
            )
        } else {
            (
                0.329 + 0.141 * (2. * q - q * q),
                0.325 + 0.135 * q * q,
                0.046 + 0.16 * ((q - 0.42) * 1.67).powi(2),
            )
        };
        let u = egui::lerp(u0..=u1, t);
        let v = egui::lerp((dorsal_base(shape.sex, u0) - 0.011)..=v1, t);
        (u, v.min(dorsal_base(shape.sex, u) - 0.008))
    } else {
        // Use the same height profile as line_skin::edited_dorsal when
        // unwrapping pigment, never to change the shape of the mesh.
        let (start, end, height) = if male {
            (0.285, 0.677, 0.19)
        } else {
            (0.304, 0.495, 0.115)
        };
        let fraction = 0.09 + 0.82 * q;
        let u = egui::lerp(start..=end, fraction);
        let span = height * shape.look.dorsal_form.height_profile(fraction);
        (
            u,
            dorsal_base(shape.sex, u) + 0.012 - span * (0.12 + 0.76 * t),
        )
    };
    pos2(u / ATLAS_WIDTH, (1. + v) / ATLAS_HEIGHT)
}

fn tail_uv(shape: &Caudal, q: f32, t: f32) -> Pos2 {
    let rays = source_rays(shape.sex, false);
    let at = (0.065 + 0.87 * q) * (rays.len() - 1) as f32;
    let i = at.floor() as usize;
    let sample = |ray: SourceRay| ray.start.lerp(ray.end, 0.08 + 0.84 * t);
    let uv = sample(rays[i]).lerp(sample(rays[i + 1]), at - i as f32);
    pos2((1. + uv.x) / ATLAS_WIDTH, uv.y / ATLAS_HEIGHT)
}
