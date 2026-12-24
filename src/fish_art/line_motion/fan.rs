use super::*;
use std::f32::consts::TAU;

pub(super) fn opening_dose(look: &Appearance) -> f32 {
    if look.tail_form == TailForm::Fan {
        f32::from(look.fin_folds.open_caudal) * 0.5
    } else {
        0.
    }
}

pub(super) fn half_opening(look: &Appearance) -> f32 {
    (f32::from(look.dimension(VisualMeasure::TailAngle)) * 0.5).to_radians()
}

// Rim offsets from the leading insertion. The Scarlet profile is traced clockwise
// around the separate dorsal in the broadside reference. Positive y is above the back.
const DRAPED: [[f32; 2]; 19] = [
    [0.05, 0.83],
    [0.13, 0.91],
    [0.29, 0.97],
    [0.41, 0.96],
    [0.55, 1.00],
    [0.69, 0.85],
    [0.84, 0.77],
    [0.93, 0.58],
    [0.99, 0.41],
    [1.00, 0.21],
    [0.99, -0.02],
    [0.94, -0.19],
    [0.88, -0.35],
    [0.77, -0.58],
    [0.68, -0.71],
    [0.52, -0.83],
    [0.40, -0.77],
    [0.26, -0.64],
    [0.18, -0.53],
];
const RAISED: [[f32; 2]; 19] = [
    [0.01, 0.49],
    [0.06, 0.68],
    [0.15, 0.83],
    [0.26, 0.94],
    [0.40, 1.00],
    [0.53, 0.99],
    [0.65, 0.92],
    [0.78, 0.80],
    [0.88, 0.66],
    [0.96, 0.49],
    [1.00, 0.30],
    [0.99, 0.13],
    [0.95, -0.02],
    [0.89, -0.14],
    [0.80, -0.23],
    [0.70, -0.27],
    [0.60, -0.24],
    [0.49, -0.18],
    [0.40, -0.08],
];

// ZK-009, rotated to the mouth–peduncle axis. The low crown runs
// into a free, oblique rear edge that fans down across the caudal.
const SWEPT: [[f32; 2]; 19] = [
    [0.01, 0.07],
    [0.04, 0.33],
    [0.10, 0.63],
    [0.19, 0.84],
    [0.29, 0.96],
    [0.40, 1.00],
    [0.51, 0.98],
    [0.62, 0.94],
    [0.73, 0.87],
    [0.83, 0.80],
    [0.92, 0.77],
    [0.99, 0.76],
    [1.00, 0.46],
    [0.98, 0.19],
    [0.92, -0.07],
    [0.84, -0.31],
    [0.75, -0.55],
    [0.65, -0.72],
    [0.55, -0.82],
];

fn outline(q: f32, drape: f32, swept: f32) -> Vec2 {
    let col = q * (DRAPED.len() - 1) as f32;
    let i = (col as usize).min(DRAPED.len() - 2);
    let station = |n: usize| {
        let [x, y] = RAISED[n];
        let [dx, dy] = DRAPED[n];
        let raised = vec2(egui::lerp(x..=dx, drape), egui::lerp(y..=dy, drape));
        let [sx, sy] = SWEPT[n];
        raised + (vec2(sx, sy) - raised) * swept
    };
    station(i) + (station(i + 1) - station(i)) * (col - i as f32)
}

// Height across the membrane, and the change of light across its sloped faces.
// The free hem moves in phase with the fin. Ray origins stay on the insertion.
pub(super) struct Pleat {
    angle: f32,
    bend: f32,
    ripple: f32,
    facing: f32,
}

impl Pleat {
    pub(super) fn new(q: f32, phase: f32, dorsal: bool, facing: f32) -> Self {
        let count = if dorsal { 8.3 } else { 10.1 };
        Self {
            angle: TAU * (count * q + 0.19 * (11. * q).sin() + 0.09 * (21. * q + 1.).sin()),
            bend: TAU * 0.15 * (7. * q).sin(),
            ripple: TAU * 0.035 * (phase * 0.53 - 10. * q).sin(),
            facing,
        }
    }

    pub(super) fn at(&self, t: f32) -> (f32, f32) {
        let (wave, slope) = (self.angle + t * (self.bend + t * self.ripple)).sin_cos();
        let envelope = t * (0.56 + 0.44 * t);
        (
            envelope * wave,
            envelope * (0.73 * slope * self.facing + 0.27 * wave),
        )
    }
}

pub(super) fn pigment_tile(shape: &Caudal, dorsal: bool) -> Option<egui::Rect> {
    let min = show_sail_uv(shape.look, shape.age, dorsal, 0., 0.)?;
    let max = show_sail_uv(shape.look, shape.age, dorsal, 1., 1.)?;
    Some(egui::Rect::from_min_max(min, max))
}

const SAIL_RAYS: usize = 97;
pub(super) const SAIL_NODES: [f32; 14] = [
    0., 0.055, 0.11, 0.18, 0.26, 0.36, 0.46, 0.56, 0.67, 0.77, 0.86, 0.94, 0.986, 1.,
];

// Width of the body under a descending ray. It meets the back, follows
// the rounded flank and hangs free after the body's widest point.
fn flank_clearance(shape: &Caudal, sex: Sex, u: f32, y: f32) -> f32 {
    let tail = tail_root(sex);
    let src = tail + (u - shape.base) / shape.body_scale;
    let (top, bottom) = motion::body_section(sex, src);
    let anchor = Caudal::body_anchor(sex, top, bottom);
    let depth = shape.depth_scale(sex, src);
    let back = shape.body_y(anchor, shape.shoulder_v(src, top, depth), depth);
    let deep = shape.body_y(anchor, bottom, depth) - back;
    let across = ((y - back) / deep).clamp(0., 0.5);
    let radius = 0.345 * deep * smooth(tail - 0.035, tail + 0.025, src);
    2. * (across * (1. - across)).sqrt() * (radius + 0.028 * (1. - shape.base))
}

fn source_rays() -> &'static [SourceRay; SAIL_RAYS] {
    static UVS: OnceLock<[SourceRay; SAIL_RAYS]> = OnceLock::new();
    UVS.get_or_init(|| {
        let photo = skin::reference(Sex::Sire, false);
        std::array::from_fn(|i| {
            let q = i as f32 / (SAIL_RAYS - 1) as f32;
            let u = egui::lerp(0.615..=0.396, q);
            let x = (u * photo.width() as f32) as u32;
            let root = dorsal_base(Sex::Sire, u) - 0.009;
            let root_y = (root * photo.height() as f32) as u32;
            let tip_y = (0..root_y)
                .find(|&y| photo.get_pixel(x, y).0[3] >= 175)
                .unwrap_or(root_y);
            SourceRay {
                start: pos2(u, root),
                end: pos2(u, ((tip_y + 2) as f32 / photo.height() as f32).min(root)),
            }
        })
    })
}

pub(super) fn dorsal(
    mesh: &mut Mesh,
    depths: &mut Vec<f32>,
    fish: &FishPose<'_>,
    sex: Sex,
    shape: &Caudal,
) {
    let folds = shape.look.fin_folds;
    let copies = f32::from(folds.shaped_dorsal_copies());
    let dose = copies * 0.5 * shape.age.fins();
    let drape = f32::from(folds.draped_sail) / f32::from(folds.sail.max(1));
    let swept = f32::from(folds.swept_sail) / copies;
    // The swept fins show shallow, continuous corrugations even while spread.
    // Their leading edge is smooth compared with the deep folds on a show sail.
    let relief_scale = 1. - 0.64 * swept;
    let body = 1. - shape.base;
    let height = body * f32::from(shape.look.dimension(VisualMeasure::DorsalHeight)) * 0.01;
    let width = body * f32::from(shape.look.dimension(VisualMeasure::DorsalLength)) * egui::lerp(0.0092..=0.01, swept);
    let insertion_shift = (f32::from(folds.swept_insertion) * 0.01 / copies - 0.43 * swept) * dose;
    let pivot = shape.base + (0.406 + insertion_shift) * body;
    let first = mesh.vertices.len() as u32;
    let root = tail_root(sex);
    let pigment = pigment_tile(shape, true);
    let facing = fish.pose.yaw.cos();
    let slack = super::fin_rest::slack(fish, &shape.look);
    let white_dorsal =
        f32::from(shape.look.line_pigments.white_dorsal) / 255. * swept * shape.age.fins();
    for (i, uv_ray) in source_rays().iter().enumerate() {
        let q = i as f32 / (SAIL_RAYS - 1) as f32;
        let pleat = Pleat::new(q, fish.pose.fin_phase, true, facing);
        let along = 0.43 + insertion_shift - (0.083 + 0.12 * (1. - dose)) * q;
        let src = root + along * (1. - root);
        let socket = shape.body_offset(src, 0.);
        let joint = shape.base + along * body + socket.x;
        let (top, bottom) = motion::body_section(sex, src);
        let attached_y = socket.y + shape.body_y(
            Caudal::body_anchor(sex, top, bottom),
            shape.shoulder_v(src, top + 0.006, shape.depth_scale(sex, src)),
            shape.depth_scale(sex, src),
        );
        let rim = outline(q, drape, swept);
        let edge_u = pivot - width * egui::lerp(q * 0.9..=rim.x, dose);
        // A low laid-back dorsal can extend down well beyond its height above
        // the back. Its hanging lobe scales with ray length rather than lift.
        let depth = if rim.y < 0. {
            egui::lerp(height..=0.44 * width, swept)
        } else {
            height
        };
        let edge_y = -depth * egui::lerp((1. - q) * 0.74..=rim.y, dose);
        for &t in &SAIL_NODES {
            let (sweep, extension, sway) = fish.dorsal_flex(q, t);
            let (relief, fold_light) = pleat.at(t);
            let relief = relief * relief_scale * fish.fin_motion(false);
            let free = t * t;
            let hem = 1. + (0.019 + 0.020 * drape) * relief * free * dose;
            let u = joint + (edge_u - joint) * t * hem + width * 0.31 * sweep * free;
            let y = attached_y + edge_y * t * extension * hem
                - height * (0.11 * q * (1. - t) * t + 0.012 * relief) * dose;
            // The trailing rays turn down on one flank. From the opposite side the
            // body hides the same lobe, and an overhead view reveals its camber.
            let hanging = smooth(0.39, 0.70, q);
            let curl = body * (0.036 + 0.060 * drape) * t;
            let contact = if hanging > 0. {
                flank_clearance(shape, sex, u, y) * smooth(0., 0.12, t)
            } else {
                0.
            };
            let folds_z = body * ((0.031 + 0.019 * drape) * relief + 0.14 * sway * t);
            // In ZK-009 the rays lie along the back of the black peduncle
            // before spreading onto the near face of the free caudal web.
            let on_stem = smooth(-0.13, -0.035, (u - shape.base) / body);
            let z = dose * (hanging * (contact + curl) + folds_z) * (1. - white_dorsal * on_stem);
            let uv = uv_ray.start + (uv_ray.end - uv_ray.start) * t;
            let atlas_uv = pigment.map_or_else(
                || pos2(uv.x / ATLAS_WIDTH, (1. + uv.y) / ATLAS_HEIGHT),
                |tile| tile.lerp_inside(vec2(q, t)),
            );
            let light = fins::lit(
                fish.light,
                0.97 + 0.23 * fold_light * relief_scale * dose + 0.12 * sway,
            );
            let alpha = if t >= 1. { 142 } else { 255 };
            let point = super::fin_rest::dorsal_point(
                shape,
                sex,
                vec2(joint, attached_y),
                Vec3::new(u, y, z),
                t,
                slack,
            );
            fish.vertex(
                mesh,
                depths,
                fish.spatial_point(point.x, point.y, point.z, fish.spine.sample(point.x)),
                atlas_uv,
                Color32::from_rgba_unmultiplied(light.r(), light.g(), light.b(), alpha),
            );
        }
    }
    let stride = SAIL_NODES.len() as u32;
    for i in 0..SAIL_RAYS as u32 - 1 {
        for j in 0..stride - 1 {
            let a = first + i * stride + j;
            mesh.add_triangle(a, a + 1, a + stride);
            mesh.add_triangle(a + 1, a + stride + 1, a + stride);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use guppy_garden::lineage::{Genome, Strain, ZekeLine};

    fn scarlet_dorsal(phase: f32) -> (Caudal, Mesh, Vec<f32>) {
        isolated_dorsal(Strain::ScarletFan, Sex::Sire, phase)
    }

    fn isolated_dorsal(strain: Strain, sex: Sex, phase: f32) -> (Caudal, Mesh, Vec<f32>) {
        let look = Genome::founder(strain, sex).appearance(sex);
        posed_dorsal(look, sex, phase)
    }

    fn posed_dorsal(look: Appearance, sex: Sex, phase: f32) -> (Caudal, Mesh, Vec<f32>) {
        let photo = skin::reference(sex, false);
        let shape = Caudal::new(sex, look, photo.height() as f32 / photo.width() as f32);
        let mut pose = Pose::portrait(Pos2::ZERO, 1., 1., 0.);
        pose.yaw = 0.;
        pose.beat = phase;
        pose.fin_phase = phase;
        let fish = FishPose {
            pose: &pose,
            spine: Spine::new(&pose, 0., 0., 0.),
            length: 1.,
            phase,
            turning: 0.,
            tail_fold: 1.,
            effort: 0.25,
            display: 0.,
            light: Color32::WHITE,
            maternal_week: None,
            rotation: None,
            elevation: Some((0., 1.)),
            depth_order: true,
            reference_tail: None,
            neutral: false,
        };
        let mut mesh = Mesh::default();
        let mut z = Vec::new();
        super::super::dorsal(&mut mesh, &mut z, &fish, sex, &shape);
        (shape, mesh, z)
    }

    #[test]
    fn peduncle_clearance_follows_canadian_dosage_without_changing_the_broadside_outline() {
        let male = Genome::founder(Strain::HalfBlackWhite, Sex::Sire).appearance(Sex::Sire);
        let layers = [0, 128, 255].map(|copies| {
            let mut look = male;
            look.line_pigments.white_dorsal = copies;
            posed_dorsal(look, Sex::Sire, 1.4)
        });
        let mut cleared = 0;
        for (i, vertex) in layers[0].1.vertices.iter().enumerate() {
            assert_eq!(vertex.pos, layers[1].1.vertices[i].pos);
            assert_eq!(vertex.pos, layers[2].1.vertices[i].pos);
            let [untucked, half, full] = layers.each_ref().map(|layer| layer.2[i]);
            assert!((half - egui::lerp(untucked..=full, 128. / 255.)).abs() < 1e-5);
            if untucked - full > 0.015 {
                cleared += 1;
            }
        }
        assert!(cleared > SAIL_RAYS);
    }

    #[test]
    fn tuxedo_dorsal_sweeps_across_the_near_surface_of_the_caudal() {
        for stock in [
            Strain::HalfBlackWhite,
            Strain::HalfBlackBlue,
            Strain::Zeke(ZekeLine::MoscowGreen),
            Strain::Zeke(ZekeLine::AlbinoBlueTopaz),
        ] {
            let (shape, mesh, z) = isolated_dorsal(stock, Sex::Sire, 0.);
            let body = 1. - shape.base;
            let bounds = mesh.calc_bounds();
            let extent = bounds.width() / body;
            assert!(
                (0.59..0.94).contains(&extent),
                "{stock:?} dorsal span {extent}"
            );
            let (_, moving, z_moving) = isolated_dorsal(stock, Sex::Sire, 2.8);
            let roots = (0..SAIL_RAYS).map(|i| i * SAIL_NODES.len());
            for root in roots {
                assert_eq!(mesh.vertices[root].pos, moving.vertices[root].pos);
            }
            let tip = |q: f32| {
                (q * (SAIL_RAYS - 1) as f32).round() as usize * SAIL_NODES.len() + SAIL_NODES.len()
                    - 1
            };
            let back = tip(0.65);
            assert!(mesh.vertices[back].pos.x < mesh.vertices[0].pos.x - 0.53 * body);
            assert!(
                z[back] > body * 0.025,
                "{stock:?} free hem behind the near surface"
            );
            assert!(
                z.iter()
                    .zip(z_moving)
                    .any(|(a, b)| (a - b).abs() > 0.006 * body)
            );
        }
        let dam = Genome::founder(Strain::HalfBlackWhite, Sex::Dam).appearance(Sex::Dam);
        assert!(dam.dorsal_length_pct <= 23 && dam.dorsal_height_pct <= 14);
        assert_eq!(dam.fin_folds, Default::default());
    }

    #[test]
    fn scarlet_sail_drops_over_the_flank_and_has_folded_free_rays() {
        let (shape, mesh, z) = scarlet_dorsal(0.);
        let body = 1. - shape.base;
        let bounds = mesh.calc_bounds();
        let joint = mesh.vertices[0].pos;
        assert!(((joint.y - bounds.min.y) / body - 0.37).abs() < 0.09);
        assert!(((bounds.max.y - joint.y) / body - 0.33).abs() < 0.07);
        assert!((bounds.width() / body - 0.47).abs() < 0.09);

        let stride = SAIL_NODES.len();
        let free_edge = (0..SAIL_RAYS / 3).map(|i| z[i * stride + stride - 1]);
        let (low, high) = free_edge.fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), depth| {
            (lo.min(depth), hi.max(depth))
        });
        assert!(
            high - low > body * 0.05,
            "folds need physical depth on rotation"
        );
        let (_, other, other_z) = scarlet_dorsal(2.6);
        for i in 0..SAIL_RAYS {
            assert_eq!(
                mesh.vertices[i * stride].pos,
                other.vertices[i * stride].pos
            );
            assert_eq!(z[i * stride], other_z[i * stride]);
        }
        assert!(
            z.iter()
                .zip(other_z)
                .any(|(a, b)| (a - b).abs() > 0.008 * body)
        );
    }

    #[test]
    fn the_four_documented_sails_preserve_sex_and_age_differences() {
        for strain in [
            Strain::ScarletFan,
            Strain::CobaltSail,
            Strain::SpottedTurquoise,
            Strain::AmberDorsalZebra,
        ] {
            let sire = Genome::founder(strain, Sex::Sire).appearance(Sex::Sire);
            assert_eq!(sire.fin_folds.open_caudal, 2);
            assert_eq!(sire.fin_folds.sail, 2);
            assert_eq!(
                sire.fin_folds.draped_sail == 2,
                strain == Strain::ScarletFan
            );
            assert_eq!(
                Genome::founder(strain, Sex::Dam)
                    .appearance(Sex::Dam)
                    .fin_folds,
                Default::default()
            );
            assert_eq!(
                BroodAge::NEWBORN.appearance(sire).fin_folds,
                Default::default()
            );
        }
        let shortfin = Genome::founder(Strain::ShortfinTangerine, Sex::Sire).appearance(Sex::Sire);
        assert_eq!(shortfin.fin_folds, Default::default());
    }
}
