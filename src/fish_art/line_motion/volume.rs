//! Rest surfaces from examples/blender/export_game_mesh.py. Deform in the
//! local frame of the swimming spine, before applying the inspector camera.
use super::*;
use crate::fish_art::line_skin::{JOINT, JOINT_LENGTH, LIPS, cheek_uv, iris};

mod inspection;

const RINGS: usize = 47;
const MUZZLE: usize = 40;
const LIP_EDGE: usize = MUZZLE + 4;
const ROWS: usize = 17;
const FIRST_CROWN: usize = 20;
const FIRST_TEMPLE: usize = 26;
const BRIDGE: usize = 32;
const DATA: &[u8; 4 * RINGS * (1 + ROWS * 3) * 4] =
    include_bytes!("../../../assets/guppy-body-3d.bin");

struct Ring<const N: usize = ROWS> {
    along: f32,
    flank: [Vec3; N],
    normal: [Vec3; N],
    arc: [f32; N],
    snout_distance: [f32; N],
}

impl<const N: usize> Ring<N> {
    fn read(bytes: &mut std::slice::ChunksExact<'_, u8>) -> Self {
        let mut read = || f32::from_le_bytes(bytes.next().unwrap().try_into().unwrap());
        Self {
            along: read(),
            flank: std::array::from_fn(|_| Vec3::new(read(), read(), read())),
            normal: [Vec3::ZERO; N],
            arc: [0.; N],
            snout_distance: [0.; N],
        }
    }
}

// Both exports share the same landmarks, with extra sections between them
// on the full Blender surface. Never scale indices by a constant: the nose
// and rolls have a different sampling density from the flank.
const fn index<const N: usize>(i: usize) -> usize {
    if N == ROWS { i } else { inspection::KNOTS[i] }
}

fn lip_roll<const N: usize>(i: usize) -> f32 {
    if N == ROWS {
        return (i - MUZZLE) as f32;
    }
    let roll = &inspection::KNOTS[MUZZLE..];
    let j = roll.partition_point(|&x| x < i).max(1);
    (j - 1) as f32 + (i - roll[j - 1]) as f32 / (roll[j] - roll[j - 1]) as f32
}

fn prepare<const N: usize>(rings: &mut [Ring<N>], female: bool) {
    // Match the bite to the photographed body section. Keep the centre
    // of the jaw and both rolls in the same frame at either resolution.
    let rim = rings[index::<N>(LIP_EDGE)].flank;
    let offset = (rim[0].z+rim[N-1].z)*0.5;
    if female {
        for ring in &mut rings[index::<N>(FIRST_TEMPLE)..] {
            let shift = (offset-0.019) * smooth(0.78,0.986,ring.along);
            for p in &mut ring.flank { p.z -= shift; }
        }
    }
    let bridge = index::<N>(BRIDGE);
    let lip_edge = index::<N>(LIP_EDGE);
    // Narrow the snout beyond the eye sockets. Leave the bridge
    // broad, with a shallower taper than the fleshy corners below.
    for ring in &mut rings[bridge..] {
        let tip = smooth(0.915, 1., ring.along);
        for (j, point) in ring.flank.iter_mut().enumerate() {
            point.y *= 1. - tip * (0.02 + 0.019 * smooth(0., (N / 2) as f32, j as f32));
        }
    }
    // Taper the rolls into the corners and keep the food contact at
    // the centre of the bite. Fade each adjustment over the intervening
    // sculpted rings rather than pulling on a single edge.
    let rim = rings[lip_edge].flank;
    for (i, ring) in rings.iter_mut().enumerate().take(index::<N>(LIP_EDGE + 1)).skip(index::<N>(MUZZLE) + 1) {
        let roll = lip_roll::<N>(i);
        let taper = smooth(0., 1., roll) * (1. - smooth(3., 4., roll));
        let close = smooth(2., 3., roll) * (1. - smooth(3., 4., roll));
        let bite = smooth(3., 4., roll) * (1. - smooth(4., 5., roll));
        for (j, p) in ring.flank.iter_mut().enumerate() {
            let edge = rim[j];
            let mid = 0.5 * (edge + rim[N - 1 - j]);
            let lateral = edge.y / rim[N / 2].y;
            p.z = egui::lerp(p.z..=mid.z, 0.32 * lateral * lateral * taper);
            p.z = egui::lerp(p.z..=edge.z, 0.40 * close);
            if bite > 0. {
                *p = mid + (*p - mid) * Vec3::new(1. - 0.32 * bite, 1., 1. - 0.48 * bite);
            }
        }
    }
    // The profile turns forward at the chin and folds back inside the
    // lips. Derive these normals once in the Blender frame (+Z up).
    // Mirror the adjacent sample along the midline to avoid a ridge.
    for i in 1..=lip_edge {
        // Unroll by actual surface distance, not by the height of
        // the profile: the broad forehead needs as much UV space as
        // the same length of skin on the cheek.
        let ring = &mut rings[i];
        for j in 1..N {
            ring.arc[j] = ring.arc[j - 1] + ring.flank[j].distance(ring.flank[j - 1]);
        }
        let total = ring.arc[N - 1];
        for a in &mut ring.arc {
            *a /= total;
        }
        for j in 0..N {
            if i > bridge {
                // The skin under the mouth turns nearly vertical. Its
                // projection on the spine collapses to a few texels.
                let last = &rings[i - 1];
                rings[i].snout_distance[j] = last.snout_distance[j]
                    + last.flank[j].distance(rings[i].flank[j]);
            }
            let along = rings[i + 1].flank[j] - rings[i - 1].flank[j];
            let arc = if j == 0 {
                Vec3::Y
            } else if j == N - 1 {
                -Vec3::Y
            } else {
                rings[i].flank[j + 1] - rings[i].flank[j - 1]
            };
            rings[i].normal[j] = along.cross(arc).normalize_or_zero();
        }
    }
}

fn surface(sex: Sex, form: Option<Outline>) -> &'static [Ring; RINGS] {
    static BODIES: OnceLock<[[Ring; RINGS]; 4]> = OnceLock::new();
    let bodies = BODIES.get_or_init(|| {
        let mut bytes = DATA.chunks_exact(4);
        std::array::from_fn(|i| {
            let mut rings = std::array::from_fn(|_| Ring::read(&mut bytes));
            prepare(&mut rings, i == 1);
            rings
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
    let change = (f32::from(shape.look.dimension(VisualMeasure::Peduncle)) - 100.) / 100.;
    1. + change * (1. - smooth(0.035, 0.255, along))
}

fn width_scale(shape: &Caudal, along: f32) -> f32 {
    let trunk = f32::from(shape.look.dimension(VisualMeasure::BodyWidth)) / 100.;
    let skull = f32::from(shape.look.dimension(VisualMeasure::HeadWidth)) / 100.;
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
pub(super) fn mouth_station(shape: &Caudal) -> Vec2 {
    let rim = &surface(shape.sex, None)[LIP_EDGE].flank;
    let mid = (rim[0] + rim[ROWS - 1]) * 0.5;
    let length = shape.body_station(shape.sex, LIP) - shape.base;
    vec2(shape.base + mid.x * length, -mid.z * length)
}

pub(super) fn mouth(fish: &FishPose<'_>, shape: &Caudal) -> Pos2 {
    let rim = &surface(shape.sex, None)[LIP_EDGE].flank;
    let length = shape.body_station(shape.sex, LIP) - shape.base;
    let project = |p: Vec3, across| {
        let offset = shape.body_offset(LIP, across);
        let u = shape.base + p.x * length + offset.x;
        fish.project(u, -p.z * length + offset.y, 0., fish.spine.sample(u))
    };
    project(rim[0], 0.).lerp(project(rim[ROWS - 1], 1.), 0.5)
}

fn body_section(sex: Sex, src: f32) -> (f32, f32) {
    let (top, bottom) = motion::body_section(sex, src);
    (top, if sex == Sex::Dam { female_belly(src, bottom) } else { bottom })
}

// Evaluate the same outer vertices as the body mesh, between adjacent rings.
pub(super) fn profile_edge(shape: &Caudal, along: f32, side: usize) -> Vec2 {
    let sex = shape.sex;
    let detail = inspection::surface(sex);
    let rings = &detail.rings;
    let last = index::<{ inspection::ROWS }>(LIP_EDGE);
    let src_root = tail_root(sex);
    let length = shape.body_station(sex, LIP) - shape.base;
    let project = |i: usize| {
        let ring = &rings[i];
        let src = src_root + ring.along * (LIP - src_root);
        let (top, bottom) = detail.sections[i];
        let depth = shape.depth_scale(sex, src);
        let anchor = Caudal::body_anchor(sex, top, bottom);
        let p = ring.flank[if side == 0 { 0 } else { inspection::ROWS - 1 }];
        let v = shape.shoulder_v(src, if side == 0 { top } else { bottom }, depth);
        let snout = smooth(0.81, 1., ring.along);
        let cheek = smooth(0.72, 0.86, ring.along) * (1. - smooth(0.93, 1., ring.along));
        let skull = 1. + cheek * (f32::from(shape.look.dimension(VisualMeasure::HeadDepth)) - 100.) / 100.;
        let scale = peduncle_scale(shape, ring.along);
        let offset = if sex == Sex::Sire && shape.look.peduncle_pct != 100 && scale != 0. {
            0.5 * (bottom - top) * shape.aspect * shape.body_scale * depth / scale * (1. - scale)
        } else {
            0.
        };
        let u = shape.body_station(sex, src) + (p.x - ring.along) * length * snout;
        let y = egui::lerp(shape.body_y(anchor, v, depth)..=-p.z * length, snout) * skull + offset;
        vec2(u, y)
    };
    if along >= rings[last].along {
        return project(last);
    }
    let i = rings[..=last].partition_point(|r| r.along < along).clamp(1, last);
    let t = (along - rings[i - 1].along) / (rings[i].along - rings[i - 1].along);
    egui::lerp(project(i - 1)..=project(i), t.clamp(0., 1.))
}

pub(super) fn paint(
    mesh: &mut Mesh,
    depths: &mut Vec<f32>,
    fish: &FishPose<'_>,
    sex: Sex,
    shape: &Caudal,
    form: Option<Outline>,
) {
    if fish.elevation.is_some() && shape.age.is_adult() && !fish.neutral && form.is_none() {
        let detail = inspection::surface(sex);
        paint_surface::<{ inspection::ROWS }, { inspection::GLOSS }>(
            mesh, depths, fish, sex, shape, form, &detail.rings, &detail.sections, false,
        );
    } else {
        paint_surface::<ROWS, { ROWS * (MUZZLE - FIRST_TEMPLE + 1) }>(
            mesh, depths, fish, sex, shape, form, surface(sex, form), &[], false,
        );
    }
}

#[cfg(test)]
pub(super) fn full_model(mesh: &mut Mesh, depths: &mut Vec<f32>, fish: &FishPose<'_>, shape: &Caudal) {
    let detail = inspection::surface(shape.sex);
    paint_surface::<{ inspection::ROWS }, { inspection::GLOSS }>(
        mesh, depths, fish, shape.sex, shape, None, &detail.rings, &detail.sections, true,
    );
}

// The offline export needs both sides, including hidden faces of the muzzle.
fn surface_triangle(mesh: &mut Mesh, a: u32, b: u32, c: u32, side: f32, all: bool) {
    if !all { motion::visible_triangle(mesh,a,b,c,side); }
    else if side > 0. { mesh.add_triangle(a,c,b); }
    else { mesh.add_triangle(a,b,c); }
}

fn paint_surface<const N: usize, const GLOSS: usize>(
    mesh: &mut Mesh,
    depths: &mut Vec<f32>,
    fish: &FishPose<'_>,
    sex: Sex,
    shape: &Caudal,
    form: Option<Outline>,
    rings: &[Ring<N>],
    sections: &[(f32, f32)],
    all: bool,
) {
    let detailed = N != ROWS;
    let crown = index::<N>(FIRST_CROWN);
    let temple = index::<N>(FIRST_TEMPLE);
    let muzzle = index::<N>(MUZZLE);
    let traced = form.is_some();
    let orbit_x = if form == Some(Outline::Delta) {
        0.888
    } else {
        0.85
    };
    let small = fish.elevation.is_none() && fish.length < 310.;
    let longitudinal = if small { 2 } else { 1 };
    let vertical = if small { 4 } else { 1 };
    let root = tail_root(sex);
    let length = shape.body_station(sex, LIP) - shape.base;
    let joint = caudal::joint_radius(shape, sex);
    let (eye_x, _, _) = iris(sex);
    let socket = if traced {
        orbit_x
    } else {
        (eye_x - root) / (LIP - root)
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
    let stride = ((N - 1) / vertical + 1) as u32;
    let cover = shape.look.ornaments & guppy_garden::lineage::SHEER_BODY == 0;
    let cover_rings = if cover { (temple - crown) / longitudinal + 1 } else { 0 };
    let surface_count = (muzzle / longitudinal + 4 + rings.len() - muzzle + cover_rings) * stride as usize;
    let count = (surface_count + if small { 21 } else { 106 }) * sides.len();
    mesh.vertices.reserve(count);
    mesh.indices.reserve(count * 3);
    if fish.depth_order {
        depths.reserve(count);
    }
    for &side in sides {
        let view = Vec3::new(yaw * level, side * forward * level, tilt);
        let reflection = (view + Vec3::new(0.23, -0.29 * side, 0.93)).normalize_or_zero();
        // Duplicate the boundaries so no triangle interpolates between tiles.
        let mut previous = Vec3::ZERO;
        let mut centre = Vec3::ZERO;
        let joint_end = if traced { 0 } else { index::<N>(4) };
        // Fade the full resolution gill cover over the wrap at equal depth.
        // Never double the density of a translucent skin.
        for (start, end, step, wrap) in [
            (0, joint_end, longitudinal, false),
            (joint_end, crown, longitudinal, false),
            (crown, temple, longitudinal, true),
            (crown, temple, longitudinal, false),
            (temple, muzzle, longitudinal, true),
            (muzzle, rings.len() - 1, 1, false),
        ] {
            let gill = start == crown && !wrap;
            if start == end || (gill && !cover) {
                continue;
            }
            let lips = start == muzzle;
            let glossy = !all && !small && (start == temple || lips);
            let start_vertex = mesh.vertices.len();
            let start_index = mesh.indices.len();
            let mut shine = [0u8; GLOSS];
            for i in (start..=end).step_by(step) {
                let ring = &rings[i];
                let src = root + ring.along * (LIP - root);
                let station = shape.body_station(sex, src);
                let (top, bottom) = if detailed { sections[i] } else { body_section(sex, src) };
                let roll = if lips { lip_roll::<N>(i) } else { 0. };
                let lip_level = |values: [f32; 7]| {
                    let step = (roll as usize).min(values.len() - 2);
                    egui::lerp(values[step]..=values[step + 1], roll - step as f32)
                };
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
                    skull += cheek * (f32::from(shape.look.dimension(VisualMeasure::HeadDepth)) - 100.) / 100.;
                }
                let back = ring.flank[0].z;
                let span = back - ring.flank[N - 1].z;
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
                let photo_x = |along: f32| if traced && along <= orbit_x {
                    root + (eye_x - root) * along / orbit_x
                } else if along > socket {
                    egui::lerp(eye_x..=0.980, (along - socket) / (1. - socket))
                } else {
                    root + along * (LIP - root)
                };
                let tex_x = photo_x(ring.along.min(rings[index::<N>(BRIDGE)].along));
                let (t, b) = motion::body_section(sex, tex_x);
                let spine = fish.spine.sample(station);
                let face = smooth(0.74, 0.91, ring.along);
                let stretch = if traced { 1. } else {
                    egui::lerp(1.0..=f32::from(shape.look.dimension(VisualMeasure::HeadLength)) * 0.01,
                        1. - smooth(0.92, 0.99, ring.along))
                };
                let inverse = Vec3::new(stretch.recip(), length / width, skull.recip());
                let profile = [shape.body_offset(src, 0.), shape.body_offset(src, 1.)];
                for j in (0..N).step_by(vertical) {
                    let p = ring.flank[j];
                    let h = ((back - p.z) / span).clamp(0., 1.);
                    let q = 2. * h - 1.;
                    // Preserve the photographed dorsal and anal attachments.
                    // At the head the modelling profile takes over, including
                    // the offset between the upper lip and the lower jaw.
                    let v = shape.shoulder_v(src, top + h * (bottom - top), depth);
                    let contour = egui::lerp(profile[0]..=profile[1], h);
                    let height = contour.y + egui::lerp(shape.body_y(anchor, v, depth)..=-p.z * length, snout)
                        * skull
                        + offset;
                    let u = station + contour.x
                        + caudal::insertion(joint, q) * peduncle
                        + (p.x - ring.along) * length * snout;
                    // Set the seam inside the opaque part of the photograph.
                    let inset = 0.055 + 0.11 * smooth(0.81, 1., ring.along);
                    // Across the back and chin, sample by arc rather than
                    // stretching one row of scales over both sides.
                    let arc = j as f32 / (N - 1) as f32;
                    let flat = h + inset * (1. - 2. * h).powi(3);
                    let across = egui::lerp(flat..=inset + arc * (1. - 2. * inset), 0.55);
                    let tex_y = t + (b - t) * across;
                    // Give the offline gill cover its own surface. The game uses
                    // a stable painter order, Blender uses a depth buffer.
                    let lift = if all && gill { 0.00012 * length * (1.-q*q) } else { 0. };
                    let radius = if i == 0 { 0. } else { width * p.y + lift };
                    if start == temple && j == N / 2 {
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
                    let n = if face > 0. && i <= index::<N>(LIP_EDGE) {
                        (ring.normal[j] * inverse).normalize_or_zero()
                    } else {
                        Vec3::ZERO
                    };
                    if glossy {
                        let spot = smooth(0.91, 1., n.dot(reflection));
                        let intensity = if i > muzzle { 68. } else { 42. * face };
                        // Blend the reflection into the non-glossy gill
                        // cover at their common temple seam.
                        let fade = if detailed && start == temple {
                            smooth(rings[temple].along, rings[index::<N>(FIRST_TEMPLE + 2)].along, ring.along)
                        } else {
                            1.
                        };
                        shine[(i - start) * N + j] = (intensity * spot * fade) as u8;
                    }
                    // Same illumination on both copies of the shared lip
                    // boundary. Under the lower roll, catch the short shadow
                    // before reflected light reaches the underside of the jaw.
                    let head_light = || {
                        let shadow = smooth(0.976, 0.998, ring.along) * smooth(0.5, 0.94, h);
                        0.68 + 0.32 * n.dot(view).max(0.) + 0.17 * n.z
                            + 0.28 * (-n.z).max(0.) - 0.085 * shadow
                    };
                    let (uv, color) = if lips {
                        // The inner rings recede into the mouth. The outer
                        // rings roll into the skin without a painted border.
                        let lateral = side * p.y / rings[muzzle].flank[N / 2].y;
                        let edge = lip_level([1., 0.87, 0.66, 0.42, 0.105, 0., 0.]);
                        // The widest point of a dense lip roll can fall between
                        // the coarse equator and its first neighbour.
                        let uv = LIPS.clamp(LIPS.lerp_inside(vec2(0.5 + 0.5 * lateral, 0.5 + 0.5 * q * edge)));
                        let occlusion = lip_level([1., 1., 1., 0.98, 0.80, 0.50, 0.36]);
                        let lip_light = occlusion * (0.83 + 0.18 * n.dot(view).max(0.)
                            + 0.12 * n.z - 0.07 * lateral * lateral
                            + 0.24 * edge * (-n.z).max(0.));
                        let gain = egui::lerp(head_light()..=lip_light, smooth(0., 2., roll));
                        (uv, fins::lit(fish.light, gain))
                    } else {
                        let outward = (1. - q * q).max(0.).sqrt();
                        let facing =
                            ((side * forward * outward + yaw * snout) * level - q * tilt).max(0.);
                        // Dim the grazing edges and let the reflected band
                        // move round the shoulder as the fish turns.
                        let band = 1. - smooth(0., 0.38, (q + 0.33 + tilt * 0.43).abs());
                        let mut gain = 0.59 + 0.22 * facing.min(1.) + 0.15 * outward - 0.12 * q
                            + 0.12 * band * facing.min(1.);
                        if face > 0. {
                            gain = egui::lerp(gain..=head_light(), face);
                        }
                        let uv = if end == joint_end {
                            // End the patch on the same ring at both detail levels.
                            let fade = 1. - smooth(0., 0.027, ring.along);
                            gain = egui::lerp(gain..=1., fade);
                            JOINT.lerp_inside(vec2(across, (src - root) / JOINT_LENGTH))
                        } else if wrap {
                            cheek_uv(tex_x + ring.snout_distance[j], side * ring.arc[j])
                        } else {
                            pos2(tex_x / ATLAS_WIDTH, tex_y / ATLAS_HEIGHT)
                        };
                        (uv, fins::lit(fish.light, gain))
                    };
                    let color = if gill {
                        let edge = (j.min(N - 1 - j)) as f32;
                        let fade = smooth(0., 5. * ((N - 1) / (ROWS - 1)) as f32, edge)
                            * (1. - smooth(index::<N>(23) as f32, temple as f32, i as f32));
                        color.gamma_multiply(fade)
                    } else {
                        color
                    };
                    fish.vertex(mesh, depths, point, uv, color);
                }
                if i > start {
                    for row in 0..stride - 1 {
                        let a = first - stride + row;
                        let b = a + stride;
                        surface_triangle(mesh, a, b, a + 1, side, all);
                        surface_triangle(mesh, a + 1, b, b + 1, side, all);
                    }
                }
                if i == rings.len() - 1 && (yaw > 0. || all) {
                    for row in 1..stride - 1 {
                        mesh.add_triangle(first, first + row, first + row + 1);
                    }
                }
            }
            if glossy && shine.iter().any(|&a| a > 0) {
                reflected_light(mesh, depths, fish, start_vertex, start_index, &shine);
            }
        }
        let scale = if traced {
            1.
        } else {
            (f32::from(shape.look.dimension(VisualMeasure::HeadLength)) * f32::from(shape.look.dimension(VisualMeasure::HeadDepth))).sqrt()
                / 100.
        };
        // On very short or shallow edited heads, keep the rim on the cheek.
        let fit = if traced {
            1.
        } else {
            let shorter = shape.look.dimension(VisualMeasure::HeadLength).min(shape.look.dimension(VisualMeasure::HeadDepth));
            scale.min(1.25 * f32::from(shorter) / 100.)
        };
        let r = length * 0.041 * fit;
        centre.y -= if form == Some(Outline::Fan) {
            0.026 * length
        } else {
            0.25 * r
        };
        if fish.depth_order || side * forward > 0. {
            cornea(mesh, depths, fish, shape, centre, side, r, small, all);
        }
    }
}

// Vertex colour multiplies the pigment and clips at white. Reflected light
// must also show on dark fish. Reuse only lit triangles, at the exact same
// depth, so the stable depth sort keeps the reflection next to its surface.
fn reflected_light<const N: usize>(
    mesh: &mut Mesh,
    depths: &mut Vec<f32>,
    fish: &FishPose<'_>,
    start: usize,
    first: usize,
    shine: &[u8; N],
) {
    let mut mapped = [u32::MAX; N];
    for i in (first..mesh.indices.len()).step_by(3) {
        let tri = [0, 1, 2].map(|j| mesh.indices[i + j] as usize - start);
        if tri.iter().all(|&j| shine[j] == 0) {
            continue;
        }
        let [a, b, c] = tri.map(|j| {
            if mapped[j] == u32::MAX {
                let p = mesh.vertices[start + j].pos;
                let z = if fish.depth_order { depths[start + j] } else { 0. };
                let tint = Color32::from_rgba_unmultiplied(231, 244, 255, shine[j]);
                mapped[j] = mesh.vertices.len() as u32;
                fish.vertex(mesh, depths, Vec3::new(p.x, p.y, z), INNER_UV, tint * fish.light);
            }
            mapped[j]
        });
        mesh.add_triangle(a, b, c);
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
    all: bool,
) {
    let (cx, cy, iris) = iris(shape.sex);
    // Keep the eye rigid in the local frame of the skull during a turn.
    let (origin, tangent) = fish.spine.sample(centre.x);
    let facing = side * tangent.x;
    let on_cornea = |x: f32, y: f32| {
        // Wrap the outer edge down into the socket. Without this return
        // the far rim can be seen floating past the face in a shallow turn.
        let r2 = x * x + y * y;
        let dome = 0.41 - 0.35 * r2 - 0.21 * x + 0.10 * y - 0.20 * y * y
            - 0.10 * x * (1. - smooth(0.20, 0.78, r2))
            - 0.39 * smooth(0.86 * 0.86, 1.12 * 1.12, r2);
        let mut point = fish.spatial_point(
            centre.x + x * radius,
            centre.y + radius * y,
            side * (centre.z + radius * dome),
            (origin + tangent * (x * radius), tangent),
        );
        // The painter sorts whole triangles by mean depth. Keep the
        // visible iris above the socket without lifting the far eye.
        if !all { point.z += radius * fish.length * 0.22 * facing.max(0.); }
        point
    };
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
            let point = on_cornea(x, y);
            let uv = pos2(
                (cx + x * iris) / ATLAS_WIDTH,
                (cy + y * iris / shape.aspect) / ATLAS_HEIGHT,
            );
            let gain = 1. - 0.17 * y - 0.18 * smooth(0.90, 1.12, r);
            let rim = 1. - smooth(0.70, 1.05, r);
            fish.vertex(mesh, depths, point, uv, fins::lit(fish.light, gain).gamma_multiply(rim));
        }
        if row == 0 {
            continue;
        }
        let first = mesh.vertices.len() as u32 - n;
        for k in 0..n {
            let a = first + k;
            let b = first + (k + 1) % n;
            if row == 1 {
                surface_triangle(mesh, start, a, b, side, all);
            } else {
                surface_triangle(mesh, a - n, a, b, side, all);
                surface_triangle(mesh, a - n, b, b - n, side, all);
            }
        }
    }
    // Narrow reflection of the illuminated water surface. Move it over
    // the dome with the view, fading at grazing angles and on small cards.
    if !all && !small && facing > 0. {
        let (tilt, level) = fish.elevation.unwrap_or((0., 1.));
        let strength = smooth(0., 0.64, facing * level) * smooth(3., 9., radius * fish.length);
        if strength > 0. {
            let first = mesh.vertices.len() as u32;
            let x = 0.45 * tangent.y - 0.13;
            let y = -0.37 - 0.20 * tilt;
            let depth = 0.19 * radius * fish.length;
            let centre = on_cornea(x, y) + Vec3::Z * depth;
            let shine = Color32::from_rgba_unmultiplied(219, 246, 255, (165. * strength) as u8);
            fish.vertex(mesh, depths, centre, INNER_UV, shine);
            for (i, dir) in circle.iter().step_by(3).enumerate() {
                let point = on_cornea(x + 0.19 * dir.x, y + 0.078 * dir.y) + Vec3::Z * depth;
                fish.vertex(mesh, depths, point, INNER_UV, Color32::TRANSPARENT);
                mesh.add_triangle(first, first + 1 + i as u32, first + 1 + (i as u32 + 1) % 8);
            }
        }
    }
}

// The female photograph ends on a sloped, rounded fan. Follow its actual
// free boundary (pixel pairs in guppy-female.png), leaving the folded
// pelvic ahead of it out of the texture. Each ray opens about its own root.
const ANAL_TIPS: [(f32, f32); 11] = [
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

pub(super) fn female_anal_uv(q: f32, reach: f32) -> Pos2 {
    let at = q * (ANAL_TIPS.len() - 1) as f32;
    let i = (at as usize).min(ANAL_TIPS.len() - 2);
    let (x, y) = ANAL_TIPS[i];
    let (nx, ny) = ANAL_TIPS[i + 1];
    let src = egui::lerp(x..=nx, at - i as f32) / 1024.;
    let tip = egui::lerp(y..=ny, at - i as f32) / 320.;
    let (_, bottom) = motion::body_section(Sex::Dam, src);
    pos2(src / ATLAS_WIDTH, egui::lerp((bottom + 0.009)..=tip, reach) / ATLAS_HEIGHT)
}

pub(super) fn anal_fan(
    mesh: &mut Mesh,
    depths: &mut Vec<f32>,
    fish: &FishPose<'_>,
    shape: &Caudal,
) {
    let spread = f32::from(shape.look.dimension(VisualMeasure::AnalSpread)) / 100.;
    let scale = f32::from(shape.look.dimension(VisualMeasure::AnalScale)) / 100.;
    let trailing = shape.look.ornaments & RIBBON != 0 && shape.look.lower_ribbon_pct[0] == 0;
    for (i, (x, y)) in ANAL_TIPS.into_iter().enumerate() {
        let src = x / 1024.;
        let (top, photo_bottom) = motion::body_section(Sex::Dam, src);
        let bottom = female_belly(src, photo_bottom);
        let depth = shape.depth_scale(Sex::Dam, src);
        let offset = shape.body_offset(src, 1.);
        let height = shape.body_y((top + bottom) * 0.5, bottom, depth) + offset.y;
        let station = shape.body_station(Sex::Dam, src) + offset.x;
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
    let offset = shape.body_offset(joint, 1.);
    let base = shape.body_station(Sex::Sire, joint) + offset.x;
    let height = shape.body_y(top, bottom, shape.depth_scale(Sex::Sire, joint)) + offset.y;
    let scale = (1. - shape.base) * f32::from(shape.look.dimension(VisualMeasure::AnalScale)) * 0.01;
    let spread = (f32::from(shape.look.dimension(VisualMeasure::AnalSpread)) - 100.) / 100.;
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
