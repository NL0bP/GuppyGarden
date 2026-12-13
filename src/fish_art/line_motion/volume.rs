//! Rest surfaces from examples/blender/export_game_mesh.py. Deform in the
//! local frame of the swimming spine, before applying the inspector camera.
use super::*;
use crate::fish_art::line_skin::{cheek_uv, iris};

const RINGS: usize = 47;
const MUZZLE: usize = 40;
const LIP_EDGE: usize = MUZZLE + 4;
const ROWS: usize = 17;
const DATA: &[u8; 4 * RINGS * (1 + ROWS * 3) * 4] =
    include_bytes!("../../../assets/guppy-body-3d.bin");

struct Ring {
    along: f32,
    flank: [Vec3; ROWS],
}

fn surface(sex: Sex, form: Option<Outline>) -> &'static [Ring; RINGS] {
    static BODIES: OnceLock<[[Ring; RINGS]; 4]> = OnceLock::new();
    let bodies = BODIES.get_or_init(|| {
        let mut bytes = DATA.chunks_exact(4);
        let mut read = || f32::from_le_bytes(bytes.next().unwrap().try_into().unwrap());
        std::array::from_fn(|_| {
            std::array::from_fn(|_| Ring {
                along: read(),
                flank: std::array::from_fn(|_| Vec3::new(read(), read(), read())),
            })
        })
    });
    &bodies[match form {
        Some(Outline::Fan) => 2,
        Some(Outline::Delta) => 3,
        None => usize::from(sex == Sex::Dam),
    }]
}

// The caudal web and the last body ring share the same root section.
pub(super) fn peduncle_scale(shape: &Caudal, along: f32) -> f32 {
    let change = (f32::from(shape.look.peduncle_pct) - 100.) / 100.;
    1. + change * (1. - smooth(0.035, 0.255, along))
}

fn width_scale(shape: &Caudal, along: f32) -> f32 {
    let trunk = f32::from(shape.look.body_width_pct) / 100.;
    let skull = f32::from(shape.look.head_width_pct) / 100.;
    egui::lerp(trunk..=skull, smooth(0.55, 0.84, along))
}

pub(super) fn pelvic_width(shape: &Caudal, src: f32, depth: f32) -> f32 {
    let root = tail_root(shape.sex);
    // The existing attachment follows vertical depth linearly. On very deep
    // bodies limit its lateral offset to the actual growth of the flank.
    width_scale(shape, (src - root) / (LIP - root)) / (depth / 1.35).max(1.).sqrt()
}

// Lower silhouette in guppy-female.png, excluding the two folded fins.
// The photo runs from the peduncle (369,218), past the vent (461,261)
// and the fullest part of the belly (626,307), to the gill (809,260).
// Interpolate with shared slopes so no hard corner crosses the abdomen.
pub(super) fn female_belly(src: f32, bottom: f32) -> f32 {
    let (a, b, y0, y1, m0, m1) = match src {
        0.36..0.45 => (0.36, 0.45, 0.680, 0.816, 0., 1.65),
        0.45..0.61 => (0.45, 0.61, 0.816, 0.960, 1.65, 0.),
        0.61..0.79 => (0.61, 0.79, 0.960, 0.812, 0., -1.50),
        _ => return bottom,
    };
    let t = (src - a) / (b - a);
    egui::lerp(y0..=y1, smooth(0., 1., t))
        + (b - a) * t * (1. - t) * (m0 * (1. - t) - m1 * t)
}

pub(super) fn pectoral_depth(shape: &Caudal, src: f32, depth: f32) -> f32 {
    let root = tail_root(shape.sex);
    let along = (src - root) / (LIP - root);
    let rings = surface(shape.sex, None);
    let i = rings.partition_point(|r| r.along < along).clamp(1, MUZZLE);
    let (a, b) = (&rings[i - 1], &rings[i]);
    let t = (along - a.along) / (b.along - a.along);
    let radius = egui::lerp(a.flank[8].y..=b.flank[8].y, t);
    radius
        * 0.91
        * (shape.body_station(shape.sex, LIP) - shape.base)
        * depth.sqrt()
        * width_scale(shape, along)
}

// Food contact is the midpoint of the two lip edges, in the same animated
// frame as the mesh. The lower jaw projects forward beneath the upper one.
pub(super) fn mouth(fish: &FishPose<'_>, shape: &Caudal) -> Pos2 {
    let rim = &surface(shape.sex, None)[LIP_EDGE].flank;
    let length = shape.body_station(shape.sex, LIP) - shape.base;
    let project = |p: Vec3| {
        let u = shape.base + p.x * length;
        fish.project(u, -p.z * length, 0., fish.spine.sample(u))
    };
    project(rim[0]).lerp(project(rim[ROWS - 1]), 0.5)
}

pub(super) fn paint(
    mesh: &mut Mesh,
    depths: &mut Vec<f32>,
    fish: &FishPose<'_>,
    sex: Sex,
    shape: &Caudal,
    form: Option<Outline>,
) {
    let rings = surface(sex, form);
    let traced = form.is_some();
    let orbit_x = if form == Some(Outline::Delta) {
        0.888
    } else {
        0.85
    };
    let small = fish.elevation.is_none() && fish.length < 310.;
    let longitudinal = if small { 2 } else { 1 };
    let vertical = if small { 4 } else { 1 };
    let stride = ((ROWS - 1) / vertical + 1) as u32;
    let root = tail_root(sex);
    let length = shape.body_station(sex, LIP) - shape.base;
    let joint = caudal::joint_radius(shape, sex);
    let (eye_x, _, _) = iris(sex);
    let socket = if traced {
        orbit_x
    } else {
        (eye_x - root) / (LIP - root)
    };
    let temple = if traced {
        22
    } else if sex == Sex::Dam {
        26
    } else {
        24
    };
    let (yaw, forward) = fish.pose.yaw.sin_cos();
    let (tilt, level) = fish.elevation.unwrap_or((0., 1.));
    let sides: &[f32] = if fish.elevation.is_some() || yaw.abs() > 0.10 {
        &[1., -1.]
    } else if forward > 0. {
        &[1.]
    } else {
        &[-1.]
    };
    let surface_count = (MUZZLE / longitudinal + 2 + RINGS - MUZZLE) * stride as usize;
    let count = (surface_count + if small { 21 } else { 97 }) * sides.len();
    mesh.vertices.reserve(count);
    mesh.indices.reserve(count * 3);
    if fish.depth_order {
        depths.reserve(count);
    }
    let pigment = shape.look.head_color.unwrap_or_else(|| {
        if shape.look.ornaments & guppy_garden::lineage::KOI_CAP != 0 {
            [237, 114, 55]
        } else {
            shape.look.body
        }
    });

    for &side in sides {
        // Duplicate the boundaries so no triangle interpolates between tiles.
        let mut previous = Vec3::ZERO;
        let mut centre = Vec3::ZERO;
        for (start, end, step) in [
            (0, temple, longitudinal),
            (temple, MUZZLE, longitudinal),
            (MUZZLE, RINGS - 1, 1),
        ] {
            let lips = start == MUZZLE;
            for i in (start..=end).step_by(step) {
                let ring = &rings[i];
                let src = root + ring.along * (LIP - root);
                let station = shape.body_station(sex, src);
                let (top, mut bottom) = motion::body_section(sex, src);
                if sex == Sex::Dam {
                    bottom = female_belly(src, bottom);
                }
                let anchor = Caudal::body_anchor(sex, top, bottom);
                let depth = if traced {
                    1.
                } else {
                    shape.depth_scale(sex, src)
                };
                let mut width = length * depth.sqrt();
                let mut offset = 0.;
                let mut skull = 1.;
                if !traced {
                    width *= width_scale(shape, ring.along);
                    // The male trunk normally scales from its dorsal edge. At
                    // the caudal joint scale about the middle of the tail web.
                    if sex == Sex::Sire && shape.look.peduncle_pct != 100 {
                        let scale = peduncle_scale(shape, ring.along);
                        offset = 0.5 * (bottom - top) * shape.aspect * shape.body_scale * depth
                            / scale
                            * (1. - scale);
                    }
                    // Leave the pectoral insertion and the two lip edges fixed.
                    let cheek =
                        smooth(0.72, 0.86, ring.along) * (1. - smooth(0.93, 1., ring.along));
                    skull += cheek * (f32::from(shape.look.head_depth_pct) - 100.) / 100.;
                }
                let back = ring.flank[0].z;
                let span = back - ring.flank[ROWS - 1].z;
                let snout = if traced {
                    1.
                } else {
                    smooth(0.81, 1., ring.along)
                };
                let peduncle = if traced {
                    0.
                } else {
                    1. - smooth(0., 0.14, ring.along)
                };
                let first = mesh.vertices.len() as u32;
                let tex_x = if traced && ring.along <= orbit_x {
                    root + (eye_x - root) * ring.along / orbit_x
                } else if ring.along > socket {
                    egui::lerp(eye_x..=0.980, (ring.along - socket) / (1. - socket))
                } else {
                    src
                };
                let (t, b) = motion::body_section(sex, tex_x);
                let spine = fish.spine.sample(station);
                for j in (0..ROWS).step_by(vertical) {
                    let p = ring.flank[j];
                    let h = ((back - p.z) / span).clamp(0., 1.);
                    let q = 2. * h - 1.;
                    // Preserve the photographed dorsal and anal attachments.
                    // At the head the modelling profile takes over, including
                    // the offset between the upper lip and the lower jaw.
                    let v = shape.shoulder_v(src, top + h * (bottom - top), depth);
                    let height = egui::lerp(shape.body_y(anchor, v, depth)..=-p.z * length, snout)
                        * skull
                        + offset;
                    let u = station
                        + caudal::insertion(joint, q) * peduncle
                        + (p.x - ring.along) * length * snout;
                    // Set the seam inside the opaque part of the photograph.
                    let inset = 0.055 + 0.11 * smooth(0.81, 1., ring.along);
                    // Across the back and chin, sample by arc rather than
                    // stretching one row of scales over both sides.
                    let arc = j as f32 / (ROWS - 1) as f32;
                    let flat = h + inset * (1. - 2. * h).powi(3);
                    let across = egui::lerp(flat..=inset + arc * (1. - 2. * inset), 0.55);
                    let tex_y = t + (b - t) * across;
                    let radius = if i == 0 { 0. } else { width * p.y };
                    if start == temple && j == ROWS / 2 {
                        let mid = Vec3::new(u, height, radius);
                        let last = rings[i - step].along;
                        if last < socket && socket <= ring.along {
                            centre = previous.lerp(mid, (socket - last) / (ring.along - last));
                        }
                        previous = mid;
                    }
                    let point = fish.spatial_point(
                        u,
                        height,
                        side * radius,
                        if u == station {
                            spine
                        } else {
                            fish.spine.sample(u)
                        },
                    );
                    let (uv, color) = if lips {
                        let mut tone: [u8; 3] = match i - MUZZLE {
                            0 => [138, 106, 79],
                            1 => [189, 154, 118],
                            2 => [216, 182, 151],
                            3 => [204, 161, 130],
                            4 => [157, 107, 75],
                            _ => [55, 27, 21],
                        };
                        if i <= LIP_EDGE {
                            let sidewall = (p.y / 0.072).powi(2);
                            let shade = 0.91 - 0.19 * sidewall - 0.12 * q;
                            let flesh = 0.49 - 0.24 * sidewall;
                            for (c, inherited) in tone.iter_mut().zip(pigment) {
                                *c = (egui::lerp(f32::from(inherited)..=f32::from(*c), flesh)
                                    * shade) as u8;
                            }
                        }
                        (
                            INNER_UV,
                            fish.light * Color32::from_rgb(tone[0], tone[1], tone[2]),
                        )
                    } else {
                        let outward = (1. - q * q).max(0.).sqrt();
                        let facing =
                            ((side * forward * outward + yaw * snout) * level - q * tilt).max(0.);
                        // Dim the grazing edges and let the reflected band
                        // move round the shoulder as the fish turns.
                        let band = 1. - smooth(0., 0.38, (q + 0.33 + tilt * 0.43).abs());
                        let mut gain = 0.59 + 0.22 * facing.min(1.) + 0.15 * outward - 0.12 * q
                            + 0.12 * band * facing.min(1.);
                        if ring.along > 0.92 {
                            let jaw = smooth(0.92, 0.98, ring.along);
                            gain *= 1. - 0.17 * jaw * (p.y / 0.085).powi(2);
                        }
                        if ring.along > 0.978 {
                            let fold = 1. - smooth(0., 0.022, 1. - ring.along);
                            let crease = 0.72 * (1. - fold).sqrt();
                            gain *= 1. - 0.53 * fold * (1. - smooth(0., 0.24, (q - crease).abs()));
                        }
                        let uv = if start == temple {
                            cheek_uv(tex_x, across)
                        } else {
                            pos2(tex_x / ATLAS_WIDTH, tex_y / ATLAS_HEIGHT)
                        };
                        // Let the overlapping bases of the first rays show
                        // through the end of the peduncle. Keep the two
                        // pigment maps independent for crosses and edits.
                        let light = fins::lit(fish.light, gain);
                        let light = if !traced && ring.along < 0.012 {
                            let joint = 1. - smooth(0., 0.012, ring.along);
                            let edge = 1. - smooth(0.75, 1., q.abs());
                            light.gamma_multiply(1. - 0.69 * joint * edge)
                        } else {
                            light
                        };
                        (uv, light)
                    };
                    fish.vertex(mesh, depths, point, uv, color);
                }
                if i > start {
                    for row in 0..stride - 1 {
                        let a = first - stride + row;
                        let b = a + stride;
                        motion::visible_triangle(mesh, a, b, a + 1, side);
                        motion::visible_triangle(mesh, a + 1, b, b + 1, side);
                    }
                }
                if i == RINGS - 1 && yaw > 0. {
                    for row in 1..stride - 1 {
                        mesh.add_triangle(first, first + row, first + row + 1);
                    }
                }
            }
        }
        let scale = if traced {
            1.
        } else {
            (f32::from(shape.look.head_length_pct) * f32::from(shape.look.head_depth_pct)).sqrt()
                / 100.
        };
        // On very short or shallow edited heads, keep the rim on the cheek.
        let fit = if traced {
            1.
        } else {
            let shorter = shape.look.head_length_pct.min(shape.look.head_depth_pct);
            scale.min(1.25 * f32::from(shorter) / 100.)
        };
        let r = length * 0.041 * fit;
        centre.y -= if form == Some(Outline::Fan) {
            0.026 * length
        } else {
            0.25 * r
        };
        if fish.depth_order || side * forward > 0. {
            cornea(mesh, depths, fish, shape, centre, side, r, small);
        }
    }
}

// The eye follows the deformed cheek, but its diameter is independent of
// the texture's vertical stretch. A low dome exposes the rim in a head-on view.
fn cornea(
    mesh: &mut Mesh,
    depths: &mut Vec<f32>,
    fish: &FishPose<'_>,
    shape: &Caudal,
    centre: Vec3,
    side: f32,
    radius: f32,
    small: bool,
) {
    let (cx, cy, iris) = iris(shape.sex);
    // Keep the eye rigid in the local frame of the skull during a turn.
    let (origin, tangent) = fish.spine.sample(centre.x);
    static COARSE: OnceLock<[Vec2; 10]> = OnceLock::new();
    static FINE: OnceLock<[Vec2; 24]> = OnceLock::new();
    fn circle<const N: usize>() -> [Vec2; N] {
        std::array::from_fn(|k| Vec2::angled(std::f32::consts::TAU * k as f32 / N as f32))
    }
    let circle: &[Vec2] = if small {
        COARSE.get_or_init(circle)
    } else {
        FINE.get_or_init(circle)
    };
    let n = circle.len() as u32;
    let start = mesh.vertices.len() as u32;
    let rings: &[f32] = if small {
        &[0., 0.73, 1.08]
    } else {
        &[0., 0.42, 0.78, 0.98, 1.12]
    };
    for (row, &r) in rings.iter().enumerate() {
        for dir in if row == 0 { &circle[..1] } else { circle } {
            let (x, y) = (r * dir.x, r * dir.y);
            let u = centre.x + x * radius;
            let dome = 0.36 - 0.45 * r * r - 0.12 * x + 0.09 * y;
            let point = fish.spatial_point(
                u,
                centre.y + radius * y,
                side * (centre.z + radius * dome),
                (origin + tangent * (x * radius), tangent),
            );
            let uv = pos2(
                (cx + x * iris) / ATLAS_WIDTH,
                (cy + y * iris / shape.aspect) / ATLAS_HEIGHT,
            );
            let gain = 1. - 0.17 * y - 0.23 * smooth(0.90, 1.12, r);
            fish.vertex(mesh, depths, point, uv, fins::lit(fish.light, gain));
        }
        if row == 0 {
            continue;
        }
        let first = mesh.vertices.len() as u32 - n;
        for k in 0..n {
            let a = first + k;
            let b = first + (k + 1) % n;
            if row == 1 {
                motion::visible_triangle(mesh, start, a, b, side);
            } else {
                motion::visible_triangle(mesh, a - n, a, b, side);
                motion::visible_triangle(mesh, a - n, b, b - n, side);
            }
        }
    }
}

// The female photograph ends on a sloped, rounded fan. Follow its actual
// free boundary (pixel pairs in guppy-female.png), leaving the folded
// pelvic ahead of it out of the texture. Each ray opens about its own root.
pub(super) fn anal_fan(
    mesh: &mut Mesh,
    depths: &mut Vec<f32>,
    fish: &FishPose<'_>,
    shape: &Caudal,
) {
    const TIPS: [(f32, f32); 11] = [
        (362., 305.),
        (366., 309.),
        (373., 308.),
        (382., 306.),
        (391., 303.),
        (400., 299.),
        (410., 295.),
        (420., 289.),
        (430., 283.),
        (440., 276.),
        (451., 267.),
    ];
    let spread = f32::from(shape.look.anal_spread_pct) / 100.;
    let scale = f32::from(shape.look.anal_scale_pct) / 100.;
    let trailing = shape.look.ornaments & RIBBON != 0 && shape.look.lower_ribbon_pct[0] == 0;
    for (i, (x, y)) in TIPS.into_iter().enumerate() {
        let src = x / 1024.;
        let (top, photo_bottom) = motion::body_section(Sex::Dam, src);
        let bottom = female_belly(src, photo_bottom);
        let depth = shape.depth_scale(Sex::Dam, src);
        let height = shape.body_y((top + bottom) * 0.5, bottom, depth);
        let station = shape.body_station(Sex::Dam, src);
        let tip = y / 320.;
        let (sweep, drop, sway) = fins::anal_flex(fish.pose, Sex::Dam, src);
        let ray = (tip - bottom).max(0.) * shape.aspect * shape.body_scale * depth * scale;
        let aft = (src - 0.402) * (spread - 1.) * shape.body_scale * scale.min(1.);
        let first = mesh.vertices.len() as u32;
        for t in [0., 0.36, 0.73, 1.] {
            let u = station + t * (aft + ray * (sweep - if trailing { 0.85 } else { 0.10 }));
            let v = height + ray * t * (1. + drop + if trailing { 1.65 } else { 0. })
                - 0.004 * shape.body_scale * (1. - t);
            let point = fish.spatial_point(u, v, ray * t * sway, fish.spine.sample(u));
            let uv = pos2(
                src / ATLAS_WIDTH,
                egui::lerp((photo_bottom + 0.009)..=tip, t) / ATLAS_HEIGHT,
            );
            let light = fins::lit(fish.light, 0.87 + t * 0.13);
            fish.vertex(mesh, depths, point, uv, light);
        }
        if i > 0 {
            for k in 0..3 {
                let a = first + k;
                mesh.add_triangle(a - 4, a, a - 3);
                mesh.add_triangle(a, a + 1, a - 3);
            }
        }
    }
}

// Sample the continuous part of the translucent membrane. Pixels beyond
// the edge in the source photograph would open gaps on the free rays.
pub(super) fn anal_uv(reach: f32, across: f32) -> Pos2 {
    pos2(
        (0.594 - 0.041 * reach) / ATLAS_WIDTH,
        (0.646 - 0.014 * across) / ATLAS_HEIGHT,
    )
}

// The anal rays form a narrow, tapering bundle in mature males. The source
// strip ends before the folded pelvic fin in the photograph.
pub(super) fn gonopodium(
    mesh: &mut Mesh,
    depths: &mut Vec<f32>,
    fish: &FishPose<'_>,
    shape: &Caudal,
) {
    let joint = 0.636;
    let (top, bottom) = motion::body_section(Sex::Sire, joint);
    let base = shape.body_station(Sex::Sire, joint);
    let height = shape.body_y(top, bottom, shape.depth_scale(Sex::Sire, joint));
    let scale = (1. - shape.base) * f32::from(shape.look.anal_scale_pct) * 0.01;
    let spread = (f32::from(shape.look.anal_spread_pct) - 100.) / 100.;
    // On a very shallow male the vent sits higher than the narrowest part
    // of the peduncle. Let the rays slope down rather than enter the flank.
    let clearance = f32::from(17u8.saturating_sub(shape.look.body_depth_pct)) * 0.007;
    let first = mesh.vertices.len() as u32;
    for i in 0..=8 {
        let r = i as f32 / 8.;
        let src = 0.61 - r * 0.103;
        let (sweep, drop, sway) = fins::anal_flex(fish.pose, Sex::Sire, src);
        let u = base - scale * r * (0.251 - 0.048 * sweep);
        // Vary the spread of the free rays separately from their length,
        // preserving the ventral insertion and the fine terminal point.
        let web = smooth(0., 0.32, r) * (1. - 0.64 * smooth(0.66, 1., r));
        let radius = (0.019 - 0.013 * smooth(0.52, 0.77, r)) * (1. + spread * web);
        for across in [-1., 0., 1.] {
            let y = height
                + scale * (-0.006 + (0.019 + clearance) * r + r * 0.052 * drop + radius * across);
            let point = fish.spatial_point(u, y, scale * 0.13 * r * sway, fish.spine.sample(u));
            let uv = anal_uv(r, 0.5 - 0.5 * across);
            let gain = 0.99 - 0.19 * across.abs() - 0.08 * across;
            fish.vertex(mesh, depths, point, uv, fins::lit(fish.light, gain));
        }
        if i > 0 {
            for row in 0..2 {
                let a = first + (i - 1) * 3 + row;
                mesh.add_triangle(a, a + 1, a + 3);
                mesh.add_triangle(a + 1, a + 4, a + 3);
            }
        }
    }
}
