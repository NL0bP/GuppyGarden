use super::{Pose, smooth};
use bevy::math::Vec3;
use bevy_egui::egui::{Color32, ColorImage, Mesh, Vec2, epaint::Vertex, pos2};
use guppy_garden::Sex;
use image::RgbaImage;
use std::sync::OnceLock;

fn layers(sex: Sex) -> &'static RgbaImage {
    static LAYERS: [OnceLock<RgbaImage>; 2] = [const { OnceLock::new() }; 2];
    LAYERS[sex.slot()].get_or_init(|| {
        let bytes: &[u8] = match sex {
            Sex::Sire => include_bytes!("../../assets/guppy-male-fins.png"),
            Sex::Dam => include_bytes!("../../assets/guppy-female-fins.png"),
        };
        image::load_from_memory_with_format(bytes, image::ImageFormat::Png)
            .expect("valid pectoral layers")
            .into_rgba8()
    })
}

// Each layer contains the scales behind the folded fin and a strip of the
// original fin rays, unwrapped from insertion to tip.
pub(super) fn uncover_flank(photo: &mut RgbaImage, sex: Sex) {
    let (x, y, w, h) = match sex {
        Sex::Sire => (736, 230, 120, 112),
        Sex::Dam => (643, 103, 170, 141),
    };
    let layer = layers(sex);
    for row in 0..h {
        for col in 0..w {
            photo.put_pixel(x + col, y + row, *layer.get_pixel(col, row));
        }
    }
}

pub(super) const TILE_U: (f32, f32) = (0.795, 0.955);
pub(super) const TILE_V: (f32, f32) = (0.012, 0.134);

pub(super) fn pack_membrane(image: &mut ColorImage, sex: Sex, w: usize, h: usize) {
    pack_pectoral(image, sex, w, h, None, 0);
}

// Both paired fins unwrap along their moving rays. A narrow reflective ridge
// borders a wider shadow on the web. Average them on the small atlas where
// a ridge would otherwise jump between rows as the fin opens.
pub(super) fn web_relief(q: f32, reach: f32, gaps: f32, detail: f32) -> (f32, f32, f32) {
    let fan = q * (1. - q);
    let phase = gaps * q + fan * (0.85 - 1.65 * q + 1.35 * reach * (1. - reach));
    let d = phase - phase.round();
    let crest = 1. - smooth(0.02, 0.18 + 0.09 * (1. - reach), d.abs());
    let hollow = 1. - smooth(0., 0.30, (d - 0.22).abs());
    let ray = 0.23 + detail * (crest - 0.23);
    let shadow = 0.30 + detail * (hollow - 0.30);
    // Thin the unsupported tissue earlier than the tips of the rays.
    let rim = 1. - (0.87 - 0.61 * ray) * smooth(0.84, 1., reach);
    (ray, shadow, rim)
}

pub(super) fn pack_pectoral(
    image: &mut ColorImage, sex: Sex, w: usize, h: usize, tint: Option<[u8; 3]>, white_dose: u8,
) {
    let layer = layers(sex);
    let x0 = (TILE_U.0 * w as f32).floor() as usize;
    let x1 = (TILE_U.1 * w as f32).ceil() as usize;
    let y0 = (TILE_V.0 * h as f32).floor() as usize;
    let y1 = (TILE_V.1 * h as f32).ceil() as usize;
    let detail = smooth(9., 23., (y1 - y0) as f32);
    for y in y0..y1 {
        let q = (y - y0) as f32 / (y1 - y0 - 1) as f32;
        for x in x0..x1 {
            let u = (x - x0) as f32 / (x1 - x0 - 1) as f32;
            let [_, g, _, a] = layer.get_pixel(176 + (u * 127.) as u32, (q * 79.) as u32).0;
            let (crest, shadow, rim) = web_relief(q, u, 8., detail);
            // Preserve the irregular highlights from the unwrapped photograph
            // in the dyed and white fins as well as in a colourless fin.
            let fleck = smooth(108., 232., f32::from(g));
            let ray = (0.72 * crest + 0.28 * fleck) * (1. - 0.25 * u);
            let shade = 0.88 - 0.17 * shadow + 0.12 * ray;
            let [r, g, b, a] = if let Some([red, green, blue]) = tint {
                let lit = |c: u8| (f32::from(c) * shade
                    + f32::from(255 - c) * 0.32 * ray).round() as u8;
                [lit(red), lit(green), lit(blue),
                 (f32::from(a) * (0.92 + 0.48 * ray)) as u8]
            } else {
                let lit = |c: f32| (c * shade + 85. * ray) as u8;
                [lit(159.), lit(169.), lit(175.),
                 (f32::from(a) * (0.24 + 0.62 * ray + 0.10 * shadow)) as u8]
            };
            let mut rgba = [r, g, b, a];
            if white_dose != 0 {
                let ray = (ray * 255.) as u8;
                let ([r,g,b], a) = super::line_skin::white_web(sex == Sex::Dam, ray);
                let opacity = if sex == Sex::Dam { a } else { 77 + ray / 4 };
                for (value, white) in rgba.iter_mut().zip([r, g, b, opacity]) {
                    *value = super::line_skin::mix_channel(*value, white, white_dose);
                }
            }
            rgba[3] = (f32::from(rgba[3]) * rim * (0.65 + 0.35 * smooth(0., 0.15, u))) as u8;
            image[(x, y)] = Color32::from_rgba_unmultiplied(rgba[0], rgba[1], rgba[2], rgba[3]);
        }
    }
}

// Both source portraits have clear water above the snout. The body mesh
// skips the material swatch packed there.
pub(super) fn top_row(u: f32) -> f32 {
    if u >= 0.75 { 0.15 } else { 0. }
}

pub(super) fn insertion(sex: Sex) -> (f32, f32) {
    match sex {
        Sex::Sire => (0.815, 0.537),
        Sex::Dam => (0.770, 0.577),
    }
}

/// Projected attachment and axes, with depth toward the viewer in z.
pub(super) struct FinFrame {
    pub joint: Vec3,
    pub forward: Vec3,
    pub outward: Vec3,
    pub down: Vec3,
    pub lowering: f32,
}

pub(super) fn lit(light: Color32, gain: f32) -> Color32 {
    let channel = |c| (f32::from(c) * gain).min(255.) as u8;
    Color32::from_rgb(channel(light.r()), channel(light.g()), channel(light.b()))
}

pub(super) fn pectoral(
    mesh: &mut Mesh,
    depths: Option<&mut Vec<f32>>,
    frame: FinFrame,
    pose: &Pose,
    side: f32,
    sculling: f32,
    atlas: Vec2,
    light: Color32,
) {
    pectoral_with_spread(mesh, depths, frame, pose, side, sculling, atlas, light, 1., 1.);
}

pub(super) fn pectoral_with_spread(
    mesh: &mut Mesh,
    mut depths: Option<&mut Vec<f32>>,
    frame: FinFrame,
    pose: &Pose,
    side: f32,
    sculling: f32,
    atlas: Vec2,
    light: Color32,
    scale: f32,
    opening: f32,
) {
    const RAYS: usize = 10;
    const NODES: [f32; 4] = [0., 0.38, 0.73, 1.];
    let first = mesh.vertices.len() as u32;
    let steering = (side * pose.turn_speed * 0.26).clamp(-0.65, 0.65);
    let strength = (0.21 + 0.70 * sculling + 0.38 * steering).clamp(0.12, 1.);
    // The power stroke opens a broad fan. On recovery it feathers and takes
    // a narrower, higher path. Distal rays follow the wrist a little later.
    let phase = pose.fin_phase + side * (0.55 + 0.21 * (pose.beat * 0.33).sin()) + steering;
    let cycle = NODES.map(|r| {
        let angle = phase - 0.72 * r * r;
        // The fin spends longer extended, then slices back close to the flank.
        (angle + 0.30 * angle.cos()).sin_cos()
    });
    let (depth, broadside) = pose.yaw.sin_cos();
    for ray in 0..RAYS {
        let q = ray as f32 / (RAYS - 1) as f32;
        let across = 2. * q - 1.;
        let round_edge = (1. - across * across).max(0.).sqrt();
        let radius = 0.215 * (0.60 + 0.40 * round_edge) * (1. - 0.13 * q.powi(3)) * scale;
        for (j, &r) in NODES.iter().enumerate() {
            let (beat, lift) = cycle[j];
            let sweep = 0.16 + strength * (0.70 + 0.64 * beat) + 0.13 * r * across * opening;
            let (out, back) = sweep.sin_cos();
            let spread = 0.73 + strength * 0.42 * lift + steering * 0.20 * lift.max(0.);
            let drop = 0.17 + frame.lowering - 0.34 * strength * lift;
            // The socket keeps its width as the free rays lengthen and fan out.
            let h = across * (0.018 * (1. - r) + 0.066 * r * spread * scale * opening)
                + r * radius * drop;
            let pos = frame.joint
                + frame.forward * (-r * radius * back - 0.005 * across)
                + frame.outward * (r * radius * out)
                + frame.down * h;
            let uv = pos2(
                (TILE_U.0 + r * (TILE_U.1 - TILE_U.0)) / atlas.x,
                (TILE_V.0 + q * (TILE_V.1 - TILE_V.0)) / atlas.y,
            );
            let facing_glass = (broadside * back + side * depth * out).abs();
            let glint = 0.73 + 0.24 * facing_glass + 0.12 * lift * r;
            mesh.vertices.push(Vertex {
                pos: pos2(pos.x, pos.y),
                uv,
                color: lit(light, glint),
            });
            if let Some(depths) = depths.as_deref_mut() {
                depths.push(pos.z);
            }
        }
    }
    let stride = NODES.len() as u32;
    for ray in 0..RAYS as u32 - 1 {
        for node in 0..stride - 1 {
            let a = first + ray * stride + node;
            mesh.add_triangle(a, a + 1, a + stride);
            mesh.add_triangle(a + 1, a + stride + 1, a + stride);
        }
    }
}

pub(super) fn unsupported_web(water_flow: f32, display: f32) -> f32 {
    let current = smooth(0.10, 0.67, water_flow);
    // A courting fish can deliberately hold the rays open while hovering.
    1. - current.max(smooth(0.05, 0.70, display))
}

/// Flex relative to the insertion. x is longitudinal displacement, y is
/// extension, z is lateral deflection, all in units of local ray height.
pub(super) fn dorsal_flex(pose: &Pose, rear: f32, free: f32, effort: f32) -> (f32, f32, f32) {
    let soft = smooth(0., 1., free) * (0.25 + 0.75 * rear);
    let ripple = (pose.beat - 2.8 * rear - 0.75 * free).sin();
    let flutter = (pose.fin_phase * 0.52 - 3.5 * rear - free).sin();
    let loading = (pose.turn_speed.abs() * 0.30).min(1.);
    let load = 0.54 * effort + 0.46 * loading;
    let wave = (0.20 + 0.49 * load) * ripple + 0.34 * flutter;
    (
        -soft * (0.21 * effort + 0.15 * wave),
        1. + soft * (0.14 * wave - 0.09 * effort + 0.13 * loading),
        soft * (0.22 * wave + 0.13 * pose.turn_speed.clamp(-2., 2.)),
    )
}

/// Swing about the vent. The male's narrow gonopodium stays close to the belly;
/// the female's wider membrane can spread as she brakes. Return axial, vertical
/// and lateral offsets per unit of free fin below the photographed body outline.
pub(super) fn anal_flex(pose: &Pose, sex: Sex, u: f32) -> (f32, f32, f32) {
    let (rear, joint, amplitude) = match sex {
        Sex::Sire => (0.49, 0.66, 0.35),
        Sex::Dam => (0.30, 0.45, 0.60),
    };
    let mask = smooth(rear - 0.035, rear + 0.025, u) * (1. - smooth(joint - 0.035, joint, u));
    if mask == 0. { return (0., 0., 0.); }
    let reach = ((joint - u) / (joint - rear)).clamp(0., 1.);
    let trim = (pose.fin_phase * 0.43 - 1.15 * reach).sin();
    let steer = (pose.turn_speed * 0.34).clamp(-1., 1.);
    let angle = amplitude * mask * (0.36 * trim + 0.42 * steer.abs() - 0.22 * pose.thrust);
    (0.38 * angle, angle, mask * amplitude * (0.47 * steer + 0.23 * trim))
}
