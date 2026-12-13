//! Rest surfaces from examples/blender/export_game_mesh.py. Deform in the
//! local frame of the swimming spine, before applying the inspector camera.
use super::*;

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
    let (orbit_x, orbit_z) = if form == Some(Outline::Delta) {
        (0.888, -0.034)
    } else {
        (0.85, -0.002)
    };
    let small = fish.elevation.is_none() && fish.length < 310.;
    let longitudinal = if small { 2 } else { 1 };
    let vertical = if small { 4 } else { 1 };
    let stride = ((ROWS - 1) / vertical + 1) as u32;
    let root = tail_root(sex);
    let length = shape.body_station(sex, LIP) - shape.base;
    let joint = caudal::joint_radius(shape, sex);
    let (eye_x, eye_y, iris) = if sex == Sex::Sire {
        (0.926, 0.477, 0.024)
    } else {
        (0.916, 0.453, 0.030)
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
    let count = (MUZZLE / longitudinal + 1 + RINGS - MUZZLE) * stride as usize * sides.len();
    mesh.vertices.reserve(count);
    mesh.indices.reserve(count * 3);
    if fish.depth_order {
        depths.reserve(count);
    }
    let pigment = shape.look.head_color.unwrap_or(shape.look.body);
    // Compensate for unequal stretching of the head only around the eye.
    // The projected iris retains the geometric mean of the two dimensions.
    let eye_ratio = if traced || shape.look.head_length_pct == shape.look.head_depth_pct {
        1.
    } else {
        (f32::from(shape.look.head_length_pct) / f32::from(shape.look.head_depth_pct)).sqrt()
    };

    for &side in sides {
        // Duplicate the outer lip rim so no triangle interpolates between
        // the patterned flank and the solid swatch in the pigment atlas.
        for (start, end, step) in [(0, MUZZLE, longitudinal), (MUZZLE, RINGS - 1, 1)] {
            let lips = start == MUZZLE;
            for i in (start..=end).step_by(step) {
                let ring = &rings[i];
                let src = root + ring.along * (LIP - root);
                let station = shape.body_station(sex, src);
                let (top, bottom) = motion::body_section(sex, src);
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
                let mut tex_x = if traced {
                    (root + (eye_x - root) * ring.along / orbit_x).min(0.980)
                } else {
                    src.min(0.980)
                };
                let orbit = if eye_ratio != 1. {
                    1. - smooth(0.7, 2.4, (tex_x - eye_x).abs() / iris)
                } else {
                    0.
                };
                tex_x += (tex_x - eye_x) * (eye_ratio - 1.) * orbit;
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
                    // Keep the eye circular. The top and bottom seam are
                    // inset from transparent pixels outside the source fish.
                    let inset = 0.055 + 0.11 * smooth(0.81, 1., ring.along);
                    let mut tex_y = t + (b - t) * (h + inset * (1. - 2. * h).powi(3));
                    if traced {
                        let orbit = 1. - smooth(0.04, 0.092, (ring.along - orbit_x).abs());
                        let face_v = eye_y - (p.z - orbit_z) * iris / (0.041 * shape.aspect);
                        let fade = 1. - smooth(0.045, 0.096, (p.z - orbit_z).abs());
                        tex_y = egui::lerp(tex_y..=face_v.clamp(t, b), orbit * fade);
                    } else if orbit > 0. {
                        let fade = 1. - smooth(0.4, 1., q.abs());
                        let delta = (tex_y - eye_y) * (eye_ratio.recip() - 1.);
                        tex_y = (tex_y + delta * orbit * fade).clamp(t, b);
                    }
                    let eye = ((tex_x - eye_x).powi(2) + ((tex_y - eye_y) * shape.aspect).powi(2))
                        / (iris * iris);
                    let bulge = if j == 0 || j == ROWS - 1 {
                        0.
                    } else {
                        0.011 * (1. - eye).max(0.)
                    };
                    let radius = if i == 0 { 0. } else { width * (p.y + bulge) };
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
                            for (c, inherited) in tone.iter_mut().zip(pigment) {
                                *c = ((u16::from(*c) + u16::from(inherited)) / 2) as u8;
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
                        let mut gain = 0.73 + 0.27 * facing.min(1.) - 0.17 * q + 0.055 * outward;
                        if !small && (0.58..0.88).contains(&ring.along) {
                            let (arc, mask) = if form == Some(Outline::Fan) {
                                let r = ((ring.along - 0.831) / 0.154).hypot((p.z + 0.008) / 0.119);
                                (
                                    r,
                                    (1. - smooth(0.807, 0.84, ring.along))
                                        * (1. - smooth(-0.009, 0.014, p.z)),
                                )
                            } else {
                                let r = ((ring.along - 0.861) / 0.096).hypot((q - 0.045) / 0.858);
                                (
                                    r,
                                    (1. - smooth(0.85, 0.874, ring.along)) * smooth(-0.21, 0.04, q),
                                )
                            };
                            let seam = 1. - smooth(0., 0.14, (arc - 1.05).abs());
                            let edge = 1. - smooth(0., 0.12, (arc - 0.9).abs());
                            gain *= 1. + mask * (0.18 * edge - 0.32 * seam);
                        }
                        if ring.along > 0.978 {
                            let fold = 1. - smooth(0., 0.022, 1. - ring.along);
                            let crease = 0.72 * (1. - fold).sqrt();
                            gain *= 1. - 0.53 * fold * (1. - smooth(0., 0.24, (q - crease).abs()));
                        }
                        (
                            pos2(tex_x / ATLAS_WIDTH, tex_y / ATLAS_HEIGHT),
                            fins::lit(fish.light, gain),
                        )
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
            fish.vertex(mesh, depths, point, uv, fish.light);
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
