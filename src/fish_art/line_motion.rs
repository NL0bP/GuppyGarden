use super::{
    BroodAge, Outline, Pose, fins,
    line_skin::{ATLAS_HEIGHT, ATLAS_WIDTH, INNER_UV, dorsal_base, show_sail_uv, spine_colour},
    motion::{self, STATIONS, Spine},
    pelvic, skin, smooth, tail_root,
};
use bevy::math::Vec3;
use bevy_egui::egui::{
    self, Color32, Mesh, Painter, Pos2, TextureHandle, Vec2, epaint::Vertex, pos2, vec2,
};
use guppy_garden::{
    Sex,
    lineage::{Appearance, VisualMeasure, DorsalForm, DUMBO, RIBBON, TailForm},
};
use std::sync::OnceLock;

mod fan;
mod trace_uv;
mod traced;
pub(crate) use traced::{FinSurface, fin_landmarks, contour_dimensions, fin_sockets};
mod caudal;
mod body_profile;
pub(crate) use body_profile::{body_landmarks, body_profile_curve};
mod fin_rest;
mod maternity;
mod measurements;
mod ribbon;
mod show_reference;
mod volume;
#[cfg(test)]
pub(super) mod studio_export;
pub(super) mod outline;
pub(super) use measurements::measure_side;
#[cfg(test)]
mod caudal_tests;
#[cfg(test)]
mod white_trunk_tests;
#[cfg(test)]
mod atlas_geometry;
#[cfg(test)]
mod dorsal_projection_tests;
#[cfg(test)]
mod inspection_frame_tests;
#[cfg(test)]
mod show_reference_tests;

const RAYS: usize = 49;
const NODES: [f32; 9] = [0., 0.10, 0.25, 0.43, 0.62, 0.80, 0.94, 0.986, 1.];
const LIP: f32 = 0.993;

struct Caudal {
    sex: Sex,
    base: f32,
    height: f32,
    body_scale: f32,
    aspect: f32,
    look: Appearance,
    age: BroodAge,
    volume: bool,
    body_profile: std::cell::OnceCell<Option<body_profile::Deformation>>,
}

#[test]
fn c7_parent_has_short_shallow_outer_rays_and_a_round_female_fan() {
    use guppy_garden::lineage::{Genome, SADDLEBACK_BAND, Strain};

    let parents = Strain::WorkshopYellowSaddleback;
    let sire = Genome::founder(parents, Sex::Sire).appearance(Sex::Sire);
    let dam = Genome::founder(parents, Sex::Dam).appearance(Sex::Dam);
    assert_eq!(sire.tail_form, TailForm::Lyre);
    assert!(sire.tail_length < 42);
    assert_eq!(dam.tail_form, TailForm::Round);
    assert!(dam.tail_length < sire.tail_length);

    let relative_middle = |look| {
        let shape = Caudal::new(Sex::Sire, look, 1.);
        shape.ray(0., 0.).0 / shape.ray(1., 0.).0
    };
    let c7_middle = relative_middle(sire);
    assert!((0.47..0.83).contains(&c7_middle), "C7 central/outer ray length {c7_middle}");
    let ordinary_lyre = Appearance { ornaments: sire.ornaments & !SADDLEBACK_BAND, ..sire };
    assert!(relative_middle(ordinary_lyre) < 0.50);
}

impl Caudal {
    fn new(sex: Sex, look: Appearance, aspect: f32) -> Self {
        let ratio = f32::from(look.dimension(VisualMeasure::TailLength)) / 100.;
        let base = ratio / (1. + ratio);
        let half_angle = (f32::from(look.dimension(VisualMeasure::TailAngle)) * 0.5).to_radians();
        // A rounded fan is bounded by the outer ray length. Extending its
        // terminal rays all the way to the plane of the middle ray creates
        // the tall, narrow contour of a delta at large opening angles.
        let roundness = if look.tail_form == TailForm::Fan {
            smooth(81., 107., f32::from(look.dimension(VisualMeasure::TailAngle)))
        } else { 0. };
        // Beyond the old range, open the outer rays around the joint
        // instead of extending a tangent to infinity at 180 degrees.
        let flat = half_angle.sin() / half_angle.cos().max(61_f32.to_radians().cos());
        let stock_height = base * egui::lerp(flat..=half_angle.sin(), roundness);
        let opening = fan::half_opening(&look);
        let height = egui::lerp(stock_height..=base * 0.92 * opening.sin(), fan::opening_dose(&look));
        Self {
            sex,
            base,
            height,
            body_scale: (1. - base) / (1. - tail_root(sex)),
            aspect,
            look,
            age: BroodAge::ADULT,
            volume: false,
            body_profile: std::cell::OnceCell::new(),
        }
    }

    fn body_offset(&self, src: f32, across: f32) -> Vec2 {
        self.body_profile.get_or_init(|| body_profile::Deformation::new(self))
            .as_ref().map_or(Vec2::ZERO, |profile| profile.offset(self, src, across))
    }

    fn caudal_overlap(&self) -> f32 {
        let overlap = if self.volume { 0.014 } else { 0.008 + 0.012 * (1. - self.age.fins()) };
        overlap * self.body_scale
    }

    fn caudal_axis(&self, sex: Sex) -> (Vec2, Vec2) {
        let insertion = caudal::insertion(caudal::joint_radius(self, sex), 0.);
        let root_mid = if sex == Sex::Sire { 0.501 } else { 0.539 };
        let joint = vec2(self.base + self.caudal_overlap() + insertion,
            (root_mid - 0.5) * self.aspect * self.body_scale);
        let (top, bottom) = motion::body_section(sex, LIP);
        let mid = 0.5 * (top + bottom);
        let mouth = vec2(self.base + (LIP - tail_root(sex)) * self.body_scale,
            self.body_y(mid, mid, 1.));
        (joint, joint - mouth)
    }

    // q runs from the uppermost to the lowermost source ray. The length of each ray,
    // its last point, and the way it opens from the peduncle determine the silhouette.
    fn broad_fan(&self, sex: Sex) -> f32 {
        if self.look.tail_form != TailForm::Fan {
            return 0.;
        }
        // Use the inherited proportions, so fish already in the nursery and
        // offspring with the same fin measurements share the same contour.
        let (length, spread) = if sex == Sex::Dam { (0.76, 0.92) } else { (1., 1.) };
        smooth(61., 69., f32::from(self.look.dimension(VisualMeasure::TailLength)) / length)
            * smooth(84., 95., f32::from(self.look.dimension(VisualMeasure::TailAngle)) / spread)
    }

    fn ray(&self, q: f32, broad_fan: f32) -> (f32, f32) {
        use TailForm::*;
        let (outline_q, corner) = caudal::rounded_corner(&self.look, q);
        let s = outline_q.abs();
        let arc = (1. - s * s).max(0.).sqrt();
        let bulb = 0.23 + 0.20 * arc;
        let sword = bulb + (1. - bulb) * ((s - 0.39) / 0.61).clamp(0., 1.).powf(1.65);
        let blade = (sword, 0.09 + 0.87 * sword);
        let (length, height) = match self.look.tail_form {
            Round => (0.46 + 0.54 * arc, 0.79),
            Needle => (0.26 + 0.22 * arc + 0.52 * (1. - smooth(0., 0.145, s)), 0.52),
            Spade => (0.69 + 0.31 * arc, 0.79),
            Spear => (1. - 0.62 * s.powf(0.75), 0.68),
            LowerSword if q > 0. => blade,
            UpperSword if q < 0. => blade,
            LowerSword | UpperSword => (bulb, 0.46),
            DoubleSword if self.look.ornaments & guppy_garden::lineage::RED_FLANK != 0 => {
                let extension = smooth(0.44, 1., s);
                let length = 0.34 + 0.66 * extension * extension;
                (length, 0.34 + 0.60 * extension)
            }
            DoubleSword if self.look.fin_folds.rounded_swords > 0 => {
                // In the blue scissortail the longest rays sit inside each
                // lobe. The outer rays turn back toward the peduncle.
                let dose = f32::from(self.look.fin_folds.rounded_swords) * 0.5;
                let lobe = smooth(0.25, 0.72, s);
                let reach = 0.40 + 0.60 * lobe - 0.27 * smooth(0.76, 1., s);
                (egui::lerp(blade.0..=reach, dose),
                 egui::lerp(blade.1..=0.55 + 0.38 * lobe, dose))
            }
            DoubleSword => blade,
            Lyre if self.look.ornaments & guppy_garden::lineage::SADDLEBACK_BAND != 0
                && self.look.ornaments & (guppy_garden::lineage::BOLD_RAYS | guppy_garden::lineage::BLUE_CAP) == 0 => {
                (0.66 + 0.34 * s * s, 0.83)
            }
            Lyre => {
                let length = 0.37 + 0.63 * s.powf(1.95);
                (length, 0.20 + 0.79 * length)
            }
            Flag => (1., 0.64),
            Skirt => (0.69 + 0.31 * s * s, 0.91),
            AcuteFan => (0.989 - 0.040 * s * s, 0.97),
            Triangle if self.grass_delta() => {
                let upper = (-q).max(0.);
                (0.47 + 0.53 * arc + 0.22 * upper * upper, 0.70 * (1. + 0.25 * q))
            }
            Triangle => (1., 1.),
            Fan => (
                1. - (0.33 + 0.15 * broad_fan) * (1. - arc),
                0.78 + 0.13 * broad_fan,
            ),
        };
        // The swallow membrane ends between several longer, unevenly spaced rays.
        let (length, height) = if self.look.ornaments & guppy_garden::lineage::CROWNTAIL != 0 {
            // A deeply cut membrane with eight narrow rays across the spread.
            let rib = (q * std::f32::consts::PI * 4.).cos().abs().powi(6);
            let radius = 0.38 + 0.62 * rib;
            (length * radius, height * radius)
        } else if self.look.ornaments & guppy_garden::lineage::SWALLOW != 0 {
            let tip = [-0.89_f32, -0.47, 0.09, 0.64, 0.93].into_iter()
                .map(|centre| 1. - smooth(0.015, 0.16, (q - centre).abs()))
                .fold(0_f32, f32::max);
            (length * (0.57 + 0.43 * tip), height)
        } else {
            (length, height)
        };
        let edge = self.look.tail_edge.clamp(-1, 1);
        let bow = if edge > 0 {
            -0.18 * s * s
        } else if edge < 0 {
            -0.18 * (1. - s * s)
        } else {
            0.
        };
        // Unequal ray ends show up on the trailing edge when fin quality is low.
        let scallop = (0.5 + 0.5 * (q * 39. + 0.75 * (q * 7.).sin()).cos()).powi(2);
        let scalloped = (1. - f32::from(self.look.tail_quality.min(100)) / 100.) * 0.16 * scallop;
        let notch = self.look.tail_notch.map_or(0., |notch| {
            let distance = (q - f32::from(notch.ray) / 100.).abs();
            (1. - smooth(0., 0.26, distance)) * f32::from(notch.depth) / 100.
        });
        let grown = self.age.fins();
        let adult = (length * (1. + bow - scalloped - notch)).clamp(0.1, 1.);
        let early = 0.66 + 0.34 * (1. - q * q).max(0.).sqrt();
        let dose = fan::opening_dose(&self.look);
        let (adult, tip_y) = if dose > 0. {
            // In an open fan the outer rays turn back toward the body.
            // The arc spans the actual opening even when it exceeds 120 degrees.
            let half = fan::half_opening(&self.look);
            let (vertical, axial) = (outline_q * half).sin_cos();
            let radius = 1. - scalloped - notch - 0.018 * s * s - 0.013 * q - 0.14 * smooth(0.82, 1., s);
            (egui::lerp(adult..=radius * axial, dose),
             egui::lerp(outline_q * height..=radius * vertical / half.sin().max(f32::EPSILON), dose))
        } else {
            (adult, outline_q * height)
        };
        let mut rim = vec2(adult * corner, tip_y);
        if corner < 1. { rim.y *= self.spread(corner, outline_q); }
        if let Some((outline, dose)) = caudal::measured_rim(self, q) {
            let quality = 1. - scalloped - notch;
            rim = egui::lerp(rim..=vec2(outline.x * (quality + bow), outline.y * quality), dose);
        }
        if self.look.tail_angle > 122 && dose < 1. {
            let half = fan::half_opening(&self.look);
            let factor = half.cos().max(0.) / 61_f32.to_radians().cos();
            rim.x *= 1. - (1. - factor) * s * s * (1. - dose);
        }
        (egui::lerp(early..=rim.x, grown), egui::lerp(q * 0.80..=rim.y, grown))
    }

    fn grass_delta(&self) -> bool {
        use guppy_garden::lineage::{GRASS_STIPPLE, RIBBON};
        self.look.grass.is_some() || (self.look.tail_form == TailForm::Triangle
            && self.look.ornaments & (GRASS_STIPPLE | RIBBON) == GRASS_STIPPLE | RIBBON)
    }

    fn spread(&self, reach: f32, q: f32) -> f32 {
        use TailForm::*;
        let rounded = 1. - (1. - reach).powi(2);
        let adult = match self.look.tail_form {
            Fan | AcuteFan | Triangle | LowerSword | UpperSword | DoubleSword
                if self.look.show_reference => reach,
            Flag => 1. - (1. - reach).powi(4),
            Round | Spade | Needle => rounded,
            Spear | LowerSword | UpperSword | DoubleSword => reach + 0.43 * reach * (1. - reach),
            Lyre => reach - q * q * 0.35 * reach * (1. - reach) * (1. - 2. * reach),
            Skirt => reach + 0.68 * reach * (1. - reach),
            AcuteFan => reach * (0.74 + 0.26 * reach),
            Triangle if self.grass_delta() => reach + 0.72 * reach * (1. - reach),
            Triangle => reach,
            Fan => reach + 0.72 * reach * (1. - reach),
        };
        egui::lerp(rounded..=adult, self.age.fins())
    }

    fn depth_scale(&self, sex: Sex, u: f32) -> f32 {
        let root = tail_root(sex);
        let along = (u - root) / (1. - root);
        let trunk = smooth(0.01, 0.31, along);
        let depth = f32::from(self.look.dimension(VisualMeasure::BodyDepth));
        let flank_change = if sex == Sex::Sire {
            let (top, bottom) = motion::body_section(sex, u);
            // Follow the source belly toward the jaw. A thin flank must not
            // rise above the jaw while the unchanged head is still ahead.
            let taper = ((bottom - 0.586) / (0.650 - 0.586)).clamp(0., 1.);
            let mut displacement = (0.30 * (depth / 25.3 - 1.)).max(-0.058);
            if self.volume && depth < 17. {
                // Continue below the old minimum without raising the jaw.
                displacement -= (17. - depth) * 0.30 / 25.3;
            }
            trunk * displacement * taper / (bottom - top).max(0.01)
        } else {
            (depth / 31.7 - 1.) * trunk * (1. - smooth(0.60, 0.77, along))
        };
        let skull = smooth(0.55, 0.74, along) * (1. - smooth(0.88, 1., along));
        let peduncle = 1. - 0.71 * (1. - self.age.fins()) * (1. - smooth(0., 0.47, along));
        let scale = (1. + flank_change + skull * (self.age.eye_scale() - 1.) * 0.49) * peduncle;
        if self.volume && self.look.peduncle_pct != 100 {
            scale * volume::peduncle_scale(self, (u - root) / (LIP - root))
        } else {
            scale
        }
    }

    fn body_station(&self, sex: Sex, src: f32) -> f32 {
        let root = tail_root(sex);
        let station = self.base + (src - root) * self.body_scale;
        if self.volume && self.look.head_length_pct != 100 {
            // Both the snout and the caudal joint are fixed. Ease the displacement
            // into the shoulder behind the gills without reversing any sections.
            let along = (src - root) / (LIP - root);
            // The muzzle rings curve back towards the cheek. Keep that small
            // turn intact so neighbouring sections cannot cross on short heads.
            let weight = smooth(0.47, 0.83, along) * (1. - smooth(0.88, 0.985, along));
            let extra = (f32::from(self.look.dimension(VisualMeasure::HeadLength)) - 100.) / 100.;
            station - (LIP - src) * self.body_scale * weight * extra
        } else {
            station
        }
    }

    // Both filmed white half-black males rise behind the eye, more steeply in
    // ZK-009 than in DM-03. Lift the back of the shoulder while keeping the
    // mouth, eye and peduncle fixed. The same surface carries the fin bases.
    fn shoulder_v(&self, src: f32, v: f32, depth: f32) -> f32 {
        if self.sex != Sex::Sire || self.look.line_pigments.white_body == 0 { return v; }
        let from_mouth = (0.993 - src) / (0.993 - tail_root(self.sex));
        let shoulder = smooth(0.13, 0.31, from_mouth) * (1. - smooth(0.49, 0.80, from_mouth));
        let (top, bottom) = motion::body_section(self.sex, src);
        let dorsal_side = ((bottom - v) / (bottom - top).max(0.01)).clamp(0., 1.);
        let dose = f32::from(self.look.line_pigments.white_body) / 255. * self.age.fins();
        let lift = 0.047 * (1. - self.base) * shoulder * dorsal_side * dose;
        v - lift / (self.aspect * self.body_scale * depth.max(0.001))
    }

    fn lower_fin_point(&self, sex: Sex, src: f32, v: f32, bottom: f32) -> (f32, f32) {
        let u = self.body_station(sex, src);
        if v > bottom && self.look.ornaments & RIBBON != 0 && self.look.lower_ribbon_pct[0] == 0 {
            let free = (v - bottom) * self.age.fins();
            // Keep the insertion fixed. The photographed lower fin tapers aft.
            let extension = free * smooth(0.33, 0.49, src) * (1. - smooth(0.67, 0.82, src));
            return (u - 0.85 * extension * self.body_scale, v + 1.65 * extension);
        }
        if v <= bottom {
            return (u, v);
        }
        // The female anal fin is a rounded fan along the ventral edge, unlike
        // the male gonopodium which converges to a point. Shape its free edge
        // as a half ellipse between the insertion ends.
        let roundness = if sex == Sex::Dam && (0.33..=0.446).contains(&src) {
            let along = (src - 0.33) / (0.446 - 0.33);
            (1. - (2. * along - 1.).powi(2)).max(0.).sqrt()
        } else {
            1.
        };
        if self.age.is_adult() {
            return (u, bottom + (v - bottom) * roundness);
        }
        let grown = smooth(4., 10., f32::from(self.age.week()));
        let back = if sex == Sex::Sire && (0.48..0.67).contains(&src) {
            (0.67 - src) * 0.82 * (1. - grown) * smooth(0., 0.055, v - bottom)
        } else {
            0.
        };
        (
            u + back * self.body_scale,
            bottom + (v - bottom) * (0.39 + 0.61 * grown) * roundness,
        )
    }

    fn lower_fin_extent(sex: Sex, src: f32) -> f32 {
        if sex == Sex::Dam && (0.33..=0.446).contains(&src) {
            let along = (src - 0.33) / (0.446 - 0.33);
            0.17 * (1. - (2. * along - 1.).powi(2)).max(0.).sqrt()
        } else {
            0.11
        }
    }

    fn body_y(&self, anchor: f32, v: f32, depth: f32) -> f32 {
        (anchor - 0.5 + (v - anchor) * depth) * self.aspect * self.body_scale
    }

    fn body_anchor(sex: Sex, top: f32, bottom: f32) -> f32 {
        // Changing the depth of a male's flank must not pull down the back
        // and then step back up at the unscaled head.
        if sex == Sex::Sire { top } else { (top + bottom) * 0.5 }
    }

    fn length_per_size(&self) -> f32 {
        2. * f32::from(self.look.dimension(VisualMeasure::BodyLength)) / (28. * 1.62 * (1. - self.base))
    }

    fn paired_pelvics(&self) -> bool {
        self.sex == Sex::Dam || self.volume || self.look.fin_contours[2].is_some()
            || self.look.pelvic_scale_pct != 100 || self.look.pelvic_spread_pct != 100
    }

    fn envelope(&self) -> f32 {
        let body = (1. - self.base) * 0.01;
        let half_depth = f32::from(self.look.dimension(VisualMeasure::BodyDepth)) * 0.5;
        let upper = body * (half_depth + f32::from(self.look.dimension(VisualMeasure::DorsalHeight)));
        let [reach, drop] = self.look.lower_ribbon_pct.map(f32::from);
        // A ray's measured drop is its central stroke. Allow for the sideways
        // spread of the pair and the changing angle of the distal membrane.
        let lower = body * (half_depth + (drop + ribbon::TIP_SWEEP * reach) * self.age.fins());
        let caudal_height = if caudal::measured_rim(self, 0.).is_some() {
            // The deepest part of an asymmetric lobe lies between the centre
            // and the outermost ray. Use the same grown, inherited outline
            // as the membrane, including partial expression in a cross.
            let broad = self.broad_fan(self.sex);
            let furthest = (0..RAYS).map(|i| {
                let q = 2. * i as f32 / (RAYS - 1) as f32 - 1.;
                self.ray(q, broad).1.abs()
            }).fold(1., f32::max);
            self.height * furthest
        } else {
            self.height
        };
        caudal_height
            .max(upper)
            .max(lower)
            .max(self.aspect * self.body_scale * 0.5)
            + 0.025
    }

    fn fitting_length(&self, half_width: f32, half_height: f32) -> f32 {
        (half_height * 0.97 / self.envelope())
            .min(half_width * 1.94)
            .max(0.)
    }
}

pub(super) fn portrait_limit(sex: Sex, look: Appearance, view: Vec2) -> f32 {
    let source = skin::reference(sex, false);
    let shape = Caudal::new(sex, look, source.height() as f32 / source.width() as f32);
    // Both specimens use the more restrictive of their bounds. Allow for the
    // half-texel rounding of the small and large versions of the atlas.
    shape.fitting_length(view.x * 0.5, view.y * 0.5) / shape.length_per_size() * 0.99
}

#[derive(Clone, Copy)]
pub(super) struct SourceRay {
    pub(super) start: Pos2,
    pub(super) end: Pos2,
}

pub(super) fn source_rays(sex: Sex, pleated: bool) -> &'static [SourceRay] {
    static RAY_MAPS: [[OnceLock<Vec<SourceRay>>; 2]; 2] = [const { [const { OnceLock::new() }; 2] }; 2];
    RAY_MAPS[sex.slot()][usize::from(pleated)].get_or_init(|| {
        let photo = skin::reference(sex, false);
        let male = sex == Sex::Sire;
        let (cy, half) = if male { (0.501, 0.472) } else { (0.539, 0.403) };
        let count = if pleated { 2 * RAYS - 1 } else { RAYS };
        (0..count).map(|i| {
            let q = 2. * i as f32 / (count - 1) as f32 - 1.;
            let v = cy + q * half;
            let y = (v * photo.height() as f32) as u32;
            let x = (0..(tail_root(sex) * photo.width() as f32) as u32)
                .find(|&x| photo.get_pixel(x, y).0[3] >= 190)
                .unwrap_or(0);
            let u = (x as f32 + 2.) / photo.width() as f32;
            SourceRay {
                start: pos2(
                    tail_root(sex) - 0.033,
                    cy + q * if male { 0.055 } else { 0.11 },
                ),
                end: pos2(u, v),
            }
        }).collect()
    })
}

#[cfg(test)]
pub(super) fn projected_caudal_ray(
    mesh: &Mesh, sex: Sex, look: Appearance, age: BroodAge, q: f32, tip: bool,
) -> Pos2 {
    let look = age.appearance(look);
    let sex = age.source_sex(sex);
    let fraction = (q + 1.) * 0.5;
    let t = if tip { 1. } else { 0. };
    let uv = show_sail_uv(look, age, false, fraction, t).unwrap_or_else(|| {
        let rays = source_rays(sex, fan::opening_dose(&look) * age.fins() > 0.);
        let ray = rays[(fraction * (rays.len() - 1) as f32).round() as usize];
        let source = if tip { ray.end } else { ray.start };
        pos2((1. + source.x) / ATLAS_WIDTH, source.y / ATLAS_HEIGHT)
    });
    mesh.vertices.iter().find(|p| p.uv.distance(uv) < 0.00002)
        .expect("projected caudal ray").pos
}

struct FishPose<'a> {
    pose: &'a Pose,
    spine: Spine,
    length: f32,
    phase: f32,
    turning: f32,
    tail_fold: f32,
    effort: f32,
    display: f32,
    light: Color32,
    maternal_week: Option<f32>,
    rotation: Option<egui::emath::Rot2>,
    elevation: Option<(f32, f32)>,
    depth_order: bool,
    reference_tail: Option<Vec2>,
    neutral: bool,
}

impl FishPose<'_> {
    fn mouth(&self, sex: Sex, shape: &Caudal) -> Pos2 {
        if shape.volume {
            return volume::mouth(self, shape);
        }
        let u = shape.base + (LIP - tail_root(sex)) * shape.body_scale;
        let (top, bottom) = motion::body_section(sex, LIP);
        let mid = 0.5 * (top + bottom);
        self.project(u, shape.body_y(mid, mid, 1.), 0., self.spine.sample(u))
    }

    fn project(&self, u: f32, height: f32, z: f32, spine: (Vec2, Vec2)) -> Pos2 {
        let point = self.spatial_point(u, height, z, spine);
        pos2(point.x, point.y)
    }

    fn spatial_point(&self, u: f32, height: f32, z: f32, spine: (Vec2, Vec2)) -> Vec3 {
        let (mid, tangent) = spine;
        let depth = mid.y + tangent.x * z;
        let local = vec2(
            mid.x - tangent.y * z,
            height - 0.068 * depth,
        );
        let (projected, depth) = if let Some((sin, cos)) = self.elevation {
            (vec2(local.x, height * cos + depth * sin), depth * cos - height * sin)
        } else if let Some(rotate) = self.rotation {
            (rotate * local, depth)
        } else {
            (local + vec2(0., self.pose.pitch * (u - 0.5)), depth)
        };
        let point = self.pose.center + projected * self.length;
        Vec3::new(point.x, point.y, depth * self.length)
    }

    fn vertex(&self, mesh: &mut Mesh, depths: &mut Vec<f32>, point: Vec3, uv: Pos2, color: Color32) {
        mesh.vertices.push(Vertex { pos: pos2(point.x, point.y), uv, color });
        if self.depth_order {
            depths.push(point.z);
        }
    }

    fn fin_motion(&self, reference: bool) -> f32 {
        if self.neutral {
            0.
        } else if reference && self.elevation.is_some() {
            0.24
        } else if reference {
            0.55
        } else {
            1.
        }
    }

    fn dorsal_flex(&self, rear: f32, free: f32) -> (f32, f32, f32) {
        if self.neutral { (0., 1., 0.) }
        else { fins::dorsal_flex(self.pose, rear, free, self.effort) }
    }
}

fn tail(mesh: &mut Mesh, depths: &mut Vec<f32>, fish: &FishPose<'_>, sex: Sex, shape: &Caudal) {
    if traced::paint(mesh, depths, fish, shape, 4, 0., 0.) { return; }
    let male = sex == Sex::Sire;
    let root_mid = if male { 0.501 } else { 0.539 };
    let root_half = if male { 0.083 } else { 0.154 };
    let root_half = root_half * shape.depth_scale(sex, tail_root(sex));
    let overlap = shape.caudal_overlap();
    let body_height = shape.aspect * shape.body_scale;
    let joint_radius = caudal::joint_radius(shape, sex);
    let reference = shape.look.show_reference;
    let motion = fish.fin_motion(reference);
    let reference_axis = reference.then(|| shape.caudal_axis(sex));
    let slack = fin_rest::slack(fish, &shape.look);
    // Measure free ray lengths from the centre of the actual insertion. A
    // round cap moves that centre away from the original flat texture seam.
    let centre_offset = overlap + caudal::insertion(joint_radius, 0.);
    let body_ratio = 1. - centre_offset / (1. - shape.base);
    let turn_load = (fish.pose.turn_speed * 0.25).clamp(-0.75, 0.75);
    let fan_load = (shape.base / 0.38).clamp(0.65, 1.3);
    let first = mesh.vertices.len() as u32;
    let broad_fan = shape.broad_fan(sex);
    let pleated = fan::opening_dose(&shape.look) * shape.age.fins();
    let swept_swords = !reference && shape.look.tail_form == TailForm::DoubleSword
        && shape.look.ornaments & guppy_garden::lineage::RED_FLANK != 0;
    let rays = source_rays(sex, pleated > 0.);
    let pigment = fan::pigment_tile(shape, false);
    let facing = fish.pose.yaw.cos();
    for (i, map) in rays.iter().enumerate() {
        let fraction = i as f32 / (rays.len() - 1) as f32;
        let q = 2. * fraction - 1.;
        let (reach, tip_y) = if let Some((_, axis)) = reference_axis {
            let point = show_reference::tail_point(shape, q);
            let delta = axis * point.x + vec2(axis.y, -axis.x) * point.y;
            (-delta.x, delta.y)
        } else {
            let (reach, tip_y) = shape.ray(q, broad_fan);
            (shape.base * reach * body_ratio, tip_y * shape.height * body_ratio)
        };
        let insertion = caudal::insertion(joint_radius, q);
        let socket = shape.body_offset(tail_root(sex), fraction);
        let pleat = (pleated > 0.).then(|| fan::Pleat::new(fraction, fish.pose.fin_phase, false, facing));
        for (j, &t) in NODES.iter().enumerate() {
            // Overlap the body by a few texels at the root, as in the photograph.
            let span = reach * t;
            let u = shape.base + (1. - t) * (overlap + insertion) + centre_offset * t - span;
            let open = shape.spread(t, q);
            let lag = 1.5 + 3.1 * shape.base;
            let root_phase = fish.phase + 4.8 * shape.base;
            let wave = (root_phase - t * (lag + 0.80 * q.abs() + 0.28 * q)).sin();
            let flex = (0.28 + 0.72 * fish.effort) * t * t * motion;
            // The web cups under pressure and the free tips follow the peduncle.
            // Project the curved ray in both directions to keep its length on turns.
            let curl = t * t * fan_load * motion * (turn_load * (1.12 + 0.19 * q.abs())
                + (0.10 + 0.60 * fish.effort) * wave);
            let (lateral, axial) = curl.sin_cos();
            let (relief, fold_light) = pleat.as_ref().map_or((0., 0.), |fold| fold.at(t));
            let hem = 0.020 * pleated * relief * t * t * motion;
            let hanging = slack * t * t;
            let joined = socket * (1. - smooth(0., 0.35, t));
            let curved_u = u + joined.x + span * (1. - axial - hem + 0.13 * hanging);
            let opening = 1. - t * t * motion * (0.12 * turn_load.abs() + 0.09 * fish.effort * wave * wave);
            let h = (root_mid - 0.5) * body_height
                + q * root_half * body_height * (1. - open)
                + tip_y * open * fish.tail_fold * opening * (1. + hem)
                + 0.045 * shape.height * flex * wave;
            // In MS1 the two coloured swords bow away from the much shorter
            // central membrane, with the unsupported tips trailing the beat.
            let h = if swept_swords {
                h + q * smooth(0.55, 0.96, q.abs()) * shape.height * t * (1.-t)
                    * (0.56 + 0.22 * wave)
            } else { h };
            let middle = (root_mid - 0.5) * body_height;
            let fall = (h - middle) * hanging;
            let h = h + joined.y - 0.40 * fall + 0.16 * shape.base * hanging;
            // Keep the membrane slightly banked at the peduncle, where the
            // longitudinal flex is zero and an edge-on view could lose the root.
            let bank = if fish.elevation.is_some() {
                let free = smooth(0., 0.19, t);
                0.22 * (h - (root_mid - 0.5) * body_height) * free
            } else {
                0.
            };
            let uv = map.start + (map.end - map.start) * t;
            let atlas_uv = pigment.map_or_else(|| pos2((1. + uv.x) / ATLAS_WIDTH, uv.y / ATLAS_HEIGHT),
                |tile| tile.lerp_inside(vec2(fraction, t)));
            // The longest rays can pass the last sampled spine station once
            // their attachment is rounded. Continue its tangent there.
            let (mut centerline, tangent) = fish.spine.sample(curved_u);
            if curved_u < 0. { centerline += tangent * curved_u; }
            fish.vertex(mesh, depths,
                fish.spatial_point(
                    curved_u,
                    h,
                    span * lateral + bank + shape.base * 0.084 * pleated * relief * motion + 0.62 * fall,
                    (centerline, tangent),
                ),
                atlas_uv,
                {
                    let edge = if j + 1 != NODES.len() { 255. } else if reference { 177. } else { 106. };
                    let ray_light = fins::lit(fish.light, 1. + 0.12 * flex * wave + 0.19 * pleated * fold_light);
                    Color32::from_rgba_unmultiplied(
                        ray_light.r(),
                        ray_light.g(),
                        ray_light.b(),
                        (edge * (1. - 0.26 * fish.turning * t)) as u8,
                    )
                },
            );
        }
    }
    let stride = NODES.len() as u32;
    if let Some(offset_from_mouth) = fish.reference_tail {
        let edge = first as usize + (rays.len() / 2 + 1) * NODES.len() - 1;
        let correction = fish.mouth(sex, shape) + offset_from_mouth - mesh.vertices[edge].pos;
        for ray in mesh.vertices[first as usize..].chunks_exact_mut(NODES.len()) {
            for (vertex, t) in ray.iter_mut().zip(NODES) {
                vertex.pos += correction * smooth(0., 1., t);
            }
        }
    }
    for i in 0..rays.len() - 1 {
        for j in 0..NODES.len() - 1 {
            let a = first + i as u32 * stride + j as u32;
            mesh.add_triangle(a, a + 1, a + stride);
            mesh.add_triangle(a + 1, a + stride + 1, a + stride);
        }
    }
}

fn axial_column(mesh: &mut Mesh, depths: &mut Vec<f32>, fish: &FishPose<'_>, sex: Sex, shape: &Caudal) {
    let Some([r, g, b]) = spine_colour(sex, shape.look, shape.age) else { return };
    let root = tail_root(sex);
    let first = mesh.vertices.len() as u32;
    let (sin, cos) = fish.elevation.unwrap_or((0., 1.));
    const PROFILE: [(f32, f32); 5] = [(-1., 0.), (-0.44, 0.43), (0., 0.92), (0.44, 0.47), (1., 0.)];
    // Inside the flank at z=0. The near skin covers it on both sides, and
    // its parallax follows the animated spine when the animal turns.
    for i in 0..=18 {
        let along = 0.69 * i as f32 / 18.;
        let src = root + along * (1.-root);
        let at = shape.base + (src - root) * shape.body_scale;
        let (top,bottom) = motion::body_section(sex, src);
        let v = 0.534 - 0.076 * smooth(0., 0.62, along);
        let y = shape.body_y(Caudal::body_anchor(sex, top, bottom), v, shape.depth_scale(sex,src));
        let radius = shape.aspect * shape.body_scale * (0.031 + 0.024 * smooth(0., 0.39, along));
        let fade = smooth(0., 0.07, along) * (1. - smooth(0.31, 0.69, along));
        for (offset, opacity) in PROFILE {
            let pos = fish.spatial_point(at, y + cos * radius * offset, sin * radius * offset, fish.spine.sample(at));
            let alpha = (255. * fade * opacity) as u8;
            fish.vertex(mesh, depths, pos, INNER_UV, Color32::from_rgba_unmultiplied(r, g, b, alpha));
        }
    }
    let stride = PROFILE.len() as u32;
    for i in 0..18 {
        for row in 0..stride-1 {
            let a = first + i*stride+row;
            mesh.add_triangle(a,a+stride,a+1);
            mesh.add_triangle(a+1,a+stride,a+stride+1);
        }
    }
}

fn body(mesh: &mut Mesh, depths: &mut Vec<f32>, fish: &FishPose<'_>, sex: Sex, shape: &Caudal) {
    axial_column(mesh, depths, fish, sex, shape);
    let custom_anal = traced::paint(mesh, depths, fish, shape, 0, 0., 0.);
    if shape.volume {
        volume::paint(mesh, depths, fish, sex, shape, None);
        if custom_anal { return; }
        if sex == Sex::Sire {
            volume::gonopodium(mesh, depths, fish, shape);
        } else {
            volume::anal_fan(mesh, depths, fish, shape);
        }
        return;
    }
    let (depth, broadside) = fish.pose.yaw.sin_cos();
    let sides: &[f32] = if fish.elevation.is_some() || depth.abs() >= 0.12 {
        &[1., -1.]
    } else if broadside > 0. {
        &[1.]
    } else {
        &[-1.]
    };
    let root = tail_root(sex);
    let start = if sex == Sex::Sire { 6 } else { 3 };
    let stations = &STATIONS[start..];
    let anal_joint = if sex == Sex::Sire { 0.636 } else { 0.446 };
    let anal_spread = f32::from(shape.look.dimension(VisualMeasure::AnalSpread)) / 100.;
    let paired_male = sex == Sex::Sire && shape.paired_pelvics();
    let first = mesh.vertices.len() as u32;
    let joint_radius = caudal::joint_radius(shape, sex);
    // The two extra samples at each shoulder describe the curved insertion.
    // Across the rest of the flank they simply subdivide the original panels.
    const ROW_COUNT: usize = 12;
    let stride = (ROW_COUNT * sides.len()) as u32;
    for &src_u in stations {
        let u = shape.base + (src_u - root) * shape.body_scale;
        let spine = fish.spine.sample(u);
        let (top, bottom) = motion::body_section(sex, src_u);
        let mid = (top + bottom) * 0.5;
        let anchor = Caudal::body_anchor(sex, top, bottom);
        let half = (bottom - top) * 0.5;
        let scale = shape.aspect * shape.body_scale;
        let depth_scale = shape.depth_scale(sex, src_u);
        let girth = 0.69 * half * scale * depth_scale * smooth(root - 0.014, root + 0.025, src_u);
        let shoulder = |q: f32| (mid + half*q, 0.83 * (1. - q.abs()) / (1. - 0.56));
        let section: [(f32, f32); ROW_COUNT] = [
            (fins::top_row(src_u), 0.),
            (top, 0.),
            shoulder(-0.98), shoulder(-0.86),
            (mid - half * 0.56, 0.83),
            (mid, 1.),
            (mid + half * 0.56, 0.83),
            shoulder(0.86), shoulder(0.98),
            (bottom, 0.),
            ((bottom + Caudal::lower_fin_extent(sex, src_u)).min(1.), 0.),
            (1., 0.),
        ];
        for &side in sides {
            for &(v, relief) in &section {
                let (at, shaped_v) = shape.lower_fin_point(sex, src_u, v, bottom);
                let shaped_v = shape.shoulder_v(src_u, shaped_v, depth_scale);
                let mut fin_scale = 1.;
                let mut axial = 0.;
                if src_u < anal_joint && shaped_v > bottom {
                    fin_scale = f32::from(shape.look.dimension(VisualMeasure::AnalScale)) / 100.;
                    // The atlas stores a downward fan in females and a horizontal,
                    // slender bundle in males. Spread across the respective axis.
                    if sex == Sex::Dam && src_u >= 0.30 {
                        axial = (src_u - 0.389) * (anal_spread - 1.) * shape.body_scale;
                    } else if sex == Sex::Sire && src_u >= 0.45 {
                        axial = (src_u - anal_joint) * (fin_scale - 1.) * shape.body_scale;
                        fin_scale *= anal_spread;
                    }
                }
                let free = (shaped_v - bottom).max(0.) * scale * depth_scale * fin_scale;
                let scaled_v = shaped_v + (shaped_v - bottom).max(0.) * (fin_scale - 1.);
                let (sweep, drop, sway) = if free > 0. {
                    fins::anal_flex(fish.pose, sex, src_u)
                } else { (0., 0., 0.) };
                let at = at + axial + sweep * free;
                let root_q = ((v - mid) / half.max(0.001)).clamp(-1., 1.);
                let insertion = caudal::insertion(joint_radius, root_q);
                let offset = shape.body_offset(src_u, (root_q + 1.) * 0.5);
                let at = at + offset.x + insertion * (1. - smooth(root, root + 0.11, src_u));
                let pos = fish.spatial_point(
                    at,
                    shape.body_y(anchor, scaled_v + maternity::offset(fish.maternal_week, src_u, v, mid, bottom), depth_scale) + offset.y + free * drop,
                    girth * relief * side + free * sway,
                    if at == u { spine } else { fish.spine.sample(at) },
                );
                fish.vertex(mesh, depths, pos,
                    pos2(src_u / ATLAS_WIDTH, v / ATLAS_HEIGHT),
                    fins::lit(
                        fish.light,
                        1. - fish.turning
                            * (0.028 + 0.047 * (1. - relief) + 0.035 * (1. - side * broadside)),
                    ),
                );
            }
        }
    }
    for step in 0..stations.len() - 1 {
        let col = if depth >= 0. {
            step
        } else {
            stations.len() - 2 - step
        };
        for (side, &sign) in sides.iter().enumerate() {
            for row in 0..ROW_COUNT - 1 {
                // In the flat male atlas the folded pelvic rays sit below the
                // belly. Omit that patch when the paired meshes take their place.
                if custom_anal && row >= 9 && stations[col] < anal_joint {
                    continue;
                }
                if paired_male && row >= 9 && (0.65..0.75).contains(&stations[col]) {
                    continue;
                }
                let a = first + col as u32 * stride + (side * ROW_COUNT + row) as u32;
                let b = a + stride;
                if sides.len() == 1 {
                    mesh.add_triangle(a, b, a + 1);
                    mesh.add_triangle(a + 1, b, b + 1);
                } else {
                    motion::visible_triangle(mesh, a, b, a + 1, sign);
                    motion::visible_triangle(mesh, a + 1, b, b + 1, sign);
                }
            }
        }
    }
}

fn pelvic_fin(mesh: &mut Mesh, depths: &mut Vec<f32>, fish: &FishPose<'_>, shape: &Caudal, sex: Sex, side: f32) {
    let male = sex == Sex::Sire;
    let src = if male { 0.708 } else if shape.volume { 0.590 } else { pelvic::INSERTION };
    let (top, mut bottom) = motion::body_section(sex, src);
    if shape.volume && !male {
        bottom = volume::female_belly(src, bottom);
    }
    let mid = 0.5 * (top + bottom);
    let depth = shape.depth_scale(sex, src);
    let v = bottom - (bottom - top) * if shape.volume { 0.038 } else { 0.065 };
    let belly = v + maternity::offset(fish.maternal_week, src, v, mid, bottom);
    let offset = shape.body_offset(src, 0.96);
    let height = shape.body_y(if male { top } else { mid }, belly, depth) + offset.y;
    let base = shape.body_station(sex, src) + offset.x;
    let width = if shape.volume { volume::pelvic_width(shape, src, depth) } else { 1. };
    let girth = (bottom - top) * shape.aspect * shape.body_scale * depth * 0.13 * width;
    if traced::paint(mesh, depths, fish, shape, 2, side, girth) {
        return;
    }
    let ribbon = if shape.look.ornaments & RIBBON != 0 { 1.38 } else { 1. };
    let scale = shape.body_scale * ribbon * (if male { 0.64 } else { 1. })
        * (0.36 + 0.64 * shape.age.fins())
        * (f32::from(shape.look.dimension(VisualMeasure::PelvicScale)) / 100.);
    let colour = fins::lit(fish.light, if side * fish.pose.yaw.cos() > 0. { 1. } else { 0.80 });
    let spread = f32::from(shape.look.dimension(VisualMeasure::PelvicSpread)) / 100.;
    pelvic::paint_with_spread(mesh, fish.pose, side, scale, spread, pelvic::LINE_UV, |mesh, offset, uv| {
        // The photographed pelvics trail back along the belly. Keep the
        // leading edge below the flank and the trailing rays tucked in.
        let (aft, down) = if shape.volume {
            (offset.x - 0.62 * offset.y, 0.74 * offset.y + 0.14 * offset.x)
        } else { (offset.x, offset.y) };
        let u = base + aft;
        let point = fish.spatial_point(u, height + down, side * girth + offset.z, fish.spine.sample(u));
        fish.vertex(mesh, depths, point, uv, colour);
    });
}

fn pectoral(mesh: &mut Mesh, depths: &mut Vec<f32>, fish: &FishPose<'_>, sex: Sex, shape: &Caudal, side: f32) {
    let (src, v) = fins::insertion(sex);
    let (top, bottom) = motion::body_section(sex, src);
    let offset = shape.body_offset(src, (v - top) / (bottom - top).max(0.001));
    let u = shape.body_station(sex, src) + offset.x;
    let spine = fish.spine.sample(u);
    let anchor = Caudal::body_anchor(sex, top, bottom);
    let depth = shape.depth_scale(sex, src);
    // Bury the insertion inside the curved flank so that the faint inner
    // rays join the body when seen directly from above or below.
    let insertion_depth = if fish.elevation.is_some() { 0.235 } else { 0.335 };
    let girth = if shape.volume {
        volume::pectoral_depth(shape, src, depth)
    } else {
        (bottom - top) * insertion_depth * shape.aspect * shape.body_scale * depth
    };
    if traced::paint(mesh, depths, fish, shape, 1, side, girth) {
        return;
    }
    let v = shape.shoulder_v(src, v, depth);
    let joint = fish.spatial_point(u, shape.body_y(anchor, v, depth) + offset.y, side * girth, spine);
    let dumbo = if shape.look.ornaments & DUMBO != 0 {
        // Filmed dumbo ears span about the body depth; keep them broad in both sexes.
        let extra = if sex == Sex::Sire { 1.7 } else { 1.1 };
        1. + extra * (1. - 0.39 * f32::from(shape.look.narrow_dumbo_copies)) * shape.age.fins()
    } else {
        1.
    };
    let axis = |horizontal, height, depth| {
        let (screen, depth) = if let Some((sin, cos)) = fish.elevation {
            (vec2(horizontal, height * cos + depth * sin), depth * cos - height * sin)
        } else {
            let screen = vec2(horizontal, height - 0.068 * depth);
            (fish.rotation.map_or(screen, |r| r * screen), depth)
        };
        Vec3::new(screen.x, screen.y, depth)
            * (fish.length * (1. - shape.base) * (0.50 + 0.50 * shape.age.fins()) * dumbo)
    };
    let tangent = spine.1;
    let pitch = if fish.rotation.is_none() && fish.elevation.is_none() {
        fish.pose.pitch
    } else {
        0.
    };
    let frame = fins::FinFrame {
        joint,
        forward: axis(tangent.x, pitch, tangent.y),
        outward: axis(-side * tangent.y, 0., side * tangent.x),
        down: axis(0., 1., 0.),
        lowering: (dumbo - 1.) * 0.31,
    };
    fins::pectoral_with_spread(
        mesh,
        fish.depth_order.then_some(depths),
        frame,
        fish.pose,
        side,
        (1. - fish.effort + 0.16 * fish.display).clamp(0., 1.),
        vec2(ATLAS_WIDTH, ATLAS_HEIGHT),
        fish.light,
        f32::from(shape.look.dimension(VisualMeasure::PectoralScale)) / 100.,
        f32::from(shape.look.dimension(VisualMeasure::PectoralSpread)) / 100.,
    );
}

struct DorsalRows {
    nodes: usize,
    root_first: bool,
}

// The free edge is parametric: the leading corner may extend past the
// attachment, or two points may share the same horizontal coordinate.
fn traced_dorsal(
    mesh: &mut Mesh, depths: &mut Vec<f32>, fish: &FishPose<'_>, sex: Sex,
    shape: &Caudal, attachment: i16, rim: [[i16; 2]; 3],
) -> DorsalRows {
    let (rear, front, texture_height) = if sex == Sex::Sire {
        (0.285, 0.677, 0.19)
    } else {
        (0.304, 0.495, 0.115)
    };
    let body = 1. - shape.base;
    let root = tail_root(sex);
    let insert = (f32::from(attachment) / 1000.).clamp(0., 1.);
    let back = |fraction: f32| {
        let u = root + fraction * (1. - root);
        let (top, bottom) = motion::body_section(sex, u);
        let depth = shape.depth_scale(sex, u);
        let y = shape.body_y(Caudal::body_anchor(sex, top, bottom),
            shape.shoulder_v(u, top + 0.006, depth), depth);
        vec2(shape.base + fraction * body, y)
    };
    let origin = back(insert);
    let controls = rim.map(|[x, y]| origin + vec2(
        f32::from(x) * f32::from(shape.look.dimension(VisualMeasure::DorsalLength)),
        -f32::from(y) * f32::from(shape.look.dimension(VisualMeasure::DorsalHeight)),
    ) * (body / 100000.));
    let base_span = ((origin.x - controls[0].x).max(0.) / body).min(insert);
    let first = mesh.vertices.len() as u32;
    const COLUMNS: u32 = 24;
    const ROWS: u32 = 5;
    for col in 0..=COLUMNS {
        let q = col as f32 / COLUMNS as f32;
        let base = back(insert - base_span * (1. - q));
        let segment = usize::from(q >= 0.5);
        let tip = controls[segment] + (controls[segment + 1] - controls[segment]) * (2. * q - segment as f32);
        let source = egui::lerp(rear..=front, q);
        for row in 0..ROWS {
            let free = row as f32 / (ROWS - 1) as f32;
            let (sweep, extend, sway) = fish.dorsal_flex(1. - q, free);
            let mut point = base + (tip - base) * free;
            let lift = base.y - point.y;
            point.x += lift * sweep;
            point.y = base.y - lift * extend;
            let (mid, tangent) = fish.spine.sample(point.x.clamp(0., 1.));
            let spine = (mid + tangent * (point.x - point.x.clamp(0., 1.)), tangent);
            let v = dorsal_base(sex, source) + 0.012 - texture_height * free;
            fish.vertex(mesh, depths,
                fish.spatial_point(point.x, point.y, lift * sway, spine),
                pos2(source / ATLAS_WIDTH, (1. + v) / ATLAS_HEIGHT),
                fins::lit(fish.light, 1. + 0.29 * sway));
            if col > 0 && row > 0 {
                let a = first + (col - 1) * ROWS + row - 1;
                mesh.add_triangle(a, a + 1, a + ROWS);
                mesh.add_triangle(a + 1, a + ROWS + 1, a + ROWS);
            }
        }
    }
    DorsalRows { nodes: ROWS as usize, root_first: true }
}

fn dorsal(
    mesh: &mut Mesh,
    depths: &mut Vec<f32>,
    fish: &FishPose<'_>,
    sex: Sex,
    shape: &Caudal,
) -> DorsalRows {
    if traced::paint(mesh, depths, fish, shape, 3, 0., 0.) {
        return DorsalRows { nodes: NODES.len(), root_first: true };
    }
    if let DorsalForm::Free { attachment, rim } = shape.look.dorsal_form {
        return traced_dorsal(mesh, depths, fish, sex, shape, attachment, rim);
    }
    if shape.look.show_reference {
        show_reference::dorsal(mesh, depths, fish, sex, shape);
        return DorsalRows { nodes: NODES.len(), root_first: true };
    }
    let custom = shape.look.dorsal_form != DorsalForm::Natural;
    if !custom && shape.look.fin_folds.shaped_dorsal_copies() > 0 {
        fan::dorsal(mesh, depths, fish, sex, shape);
        return DorsalRows { nodes: fan::SAIL_NODES.len(), root_first: true };
    }
    // The two photographs have different insertions and aspect ratios. Sample the
    // membrane in its native coordinates, then attach its base to the reshaped back.
    let (rear, front, source_length, source_height) = if sex == Sex::Sire {
        (0.285, 0.677, 0.36, 0.19)
    } else {
        (0.304, 0.495, 0.181, 0.115)
    };
    let root = tail_root(sex);
    let grass = if !custom && shape.grass_delta() { shape.age.fins() } else { 0. };
    let length_pct = f32::from(shape.look.dimension(VisualMeasure::DorsalLength));
    let trailing = if custom { 0. } else {
        0.17 * f32::from(shape.look.fin_folds.trailing_dorsal)
            * shape.age.fins() * (1. - shape.base)
    };
    let height_pct = f32::from(shape.look.dimension(VisualMeasure::DorsalHeight));
    let slack = fin_rest::slack(fish, &shape.look);
    let length = length_pct / 100. * (1. - root) / source_length;
    let height = height_pct / 100. / source_height;
    let adult_scale = if sex == Sex::Dam { 0.70 } else { 1. };
    let fan = if custom { 0. } else {
        shape.broad_fan(sex)
            * smooth(36., 48., length_pct / adult_scale)
            * smooth(27., 39., height_pct / adult_scale)
            * shape.age.fins()
    };
    // The Grass dorsal lies back over the peduncle. Its base stays on the spine.
    let layback = 0.69 * grass;
    let full_span = (front - rear) * length * (1. + 0.16 * grass - 0.43 * fan);
    // A long dorsal may overhang the peduncle. Only its free part extends
    // backwards. Its insertion ends on the trunk, including on low sails.
    let attached_span = full_span.min((front - root) * 0.82);
    let first = mesh.vertices.len() as u32;
    let columns = 15;
    let nodes: &[f32] = if custom {
        &[1., 0.75, 0.5, 0.25, 0.]
    } else if fan > 0. {
        &[1., 0.83, 0.66, 0.49, 0.32, 0.16, 0.]
    } else {
        &[1., 0.68, 0.34, 0.]
    };
    for col in 0..=columns {
        let q = col as f32 / columns as f32;
        let source = egui::lerp(rear..=front, q);
        let profile = if custom { shape.look.dorsal_form.height_profile(q) } else { 1. };
        let aft = (front - source) * length;
        let rear_fraction = 1. - col as f32 / columns as f32;
        let at = front - attached_span * rear_fraction;
        let overhang = (full_span - attached_span) * rear_fraction * shape.body_scale;
        let offset = shape.body_offset(at, 0.);
        let u = shape.base + (at - root) * shape.body_scale + offset.x;
        let (top, bottom) = motion::body_section(sex, at);
        let anchor = Caudal::body_anchor(sex, top, bottom);
        let attachment = if (rear..=front).contains(&at) {
            dorsal_base(sex, at)
        } else {
            top
        };
        let attachment = shape.shoulder_v(at, attachment + 0.012, shape.depth_scale(sex, at));
        let anchored = shape.body_y(anchor, attachment, shape.depth_scale(sex, at)) + offset.y;
        let source_base = dorsal_base(sex, source);
        let base_v = source_base + 0.012;
        for &free in nodes {
            let shaped_free = free * profile;
            let v = if custom {
                base_v - source_height * shaped_free
            } else {
                base_v * (1. - free)
            };
            let membrane = if custom {
                -source_height * shaped_free * shape.aspect * shape.body_scale * height
                    * (1. + 0.21 * fish.display)
            } else {
                (v - base_v)
                    * shape.aspect
                    * shape.body_scale
                    * height
                    * (1. + 0.21 * fish.display + 0.36 * fan)
            };
            let rear = 1. - col as f32 / columns as f32;
            let (sweep, extend, sway) = fish.dorsal_flex(rear, shaped_free);
            // The rays radiate from a short insertion. Their unsupported tips
            // curve toward the tail and tip across the back as the fish moves.
            let fold = fan * smooth(0.19, 1., free);
            let flutter = (fish.phase - 1.7 * rear - 1.3 * free).sin() * fish.fin_motion(false);
            let arch = 1. - fold * (0.08 + 0.38 * rear.powi(3) + 0.07 * flutter);
            let at = u + membrane * (layback - sweep + fold * (0.23 + 0.18 * rear))
                - source_length * shape.look.dorsal_form.rearward_sweep() * q * shaped_free
                    * shape.body_scale
                - 0.91 * aft * shape.body_scale * fan * smooth(0., 0.61, free)
                - overhang * smooth(0., 0.48, free)
                - trailing * smooth(0., 0.35, rear_fraction) * smooth(0., 0.36, free);
            let dorsal_arch = 1. - grass * (0.21 + 0.62 * rear.powi(3));
            let point = fin_rest::dorsal_point(shape, sex, vec2(u, anchored), Vec3::new(
                at,
                anchored + membrane * extend * dorsal_arch * arch,
                -membrane * (sway + fold * (0.22 + 0.24 * flutter)),
            ), free, slack);
            // A long dorsal on a short-tailed fish can reach past the last
            // spine sample. Continue along its tangent instead of piling up
            // all the trailing rays at the same x coordinate.
            let (mid, tangent) = fish.spine.sample(point.x);
            let spine = (mid + tangent * point.x.min(0.), tangent);
            fish.vertex(mesh, depths,
                fish.spatial_point(
                    point.x, point.y, point.z, spine,
                ),
                pos2(source / ATLAS_WIDTH, (1. + v) / ATLAS_HEIGHT),
                fins::lit(fish.light, 1. + 0.29 * sway),
            );
        }
    }
    let stride = nodes.len() as u32;
    for col in 0..columns {
        for row in 0..stride - 1 {
            let a = first + col * stride + row;
            mesh.add_triangle(a, a + stride, a + 1);
            mesh.add_triangle(a + 1, a + stride, a + stride + 1);
        }
    }
    DorsalRows { nodes: nodes.len(), root_first: false }
}

pub(super) struct Presentation {
    pub reference_tail: Option<Vec2>,
    pub portrait: bool,
    pub elevation: Option<f32>,
    pub age: BroodAge,
    pub underbelly: Option<egui::Rect>,
    pub birth_vent: Option<Pos2>,
    pub maternal_week: Option<f32>,
    pub light: Color32,
    pub effort: Option<f32>,
    pub mouth_target: Option<(Pos2, f32)>,
    pub display: f32,
}

fn photographed_point(mesh: &Mesh, u: f32, v: f32) -> Option<Pos2> {
    let uv = pos2(u / ATLAS_WIDTH, v / ATLAS_HEIGHT);
    let cross = |a: Vec2, b: Vec2| a.x * b.y - a.y * b.x;
    mesh.triangles().find_map(|indices| {
        let [a, b, c] = indices.map(|i| mesh.vertices[i as usize]);
        let area = cross(b.uv - a.uv, c.uv - a.uv);
        if area.abs() < 1e-8 { return None; }
        let s = cross(b.uv - uv, c.uv - uv) / area;
        let t = cross(c.uv - uv, a.uv - uv) / area;
        let q = 1. - s - t;
        (s.min(t).min(q) >= 0.).then(|| a.pos + (b.pos - a.pos) * t + (c.pos - a.pos) * q)
    })
}

pub(super) fn paint(
    p: &Painter,
    texture: &TextureHandle,
    sex: Sex,
    look: Appearance,
    pose: Pose,
    presentation: Presentation,
) -> super::Placement {
    paint_to(p, texture, sex, look, pose, presentation, None)
}

/// Match the two landmarks with a similarity transform. Do not fit the
/// bounding box, which would mask errors in fin length or head shape.
pub(crate) fn photo_overlay(
    painter: &Painter, sex: Sex, look: Appearance, mouth: Pos2, joint: Pos2,
) {
    if mouth.distance(joint) < 0.001 { return; }
    let texture = super::line_skin::portrait_texture(painter.ctx(), sex, look);
    let pose = Pose::portrait(Pos2::ZERO, 360., 1., 0.);
    paint_to(painter, &texture, sex, look, pose, Presentation {
        reference_tail: None, portrait: true, elevation: Some(0.), age: BroodAge::ADULT,
        underbelly: None, birth_vent: None, maternal_week: None, light: Color32::WHITE,
        effort: None, mouth_target: None, display: 0.,
    }, Some([mouth, joint]));
}

fn paint_to(
    p: &Painter, texture: &TextureHandle, sex: Sex, look: Appearance, pose: Pose,
    presentation: Presentation, photo: Option<[Pos2;2]>,
) -> super::Placement {
    let Presentation {
        reference_tail,
        portrait,
        elevation,
        age,
        underbelly,
        birth_vent,
        maternal_week,
        light,
        effort,
        mouth_target,
        display,
    } = presentation;
    let mut shape = Caudal::new(
        sex,
        look,
        ATLAS_WIDTH / ATLAS_HEIGHT / texture.aspect_ratio(),
    );
    shape.age = age;
    // A 28 mm adult with a 62% caudal fin occupies the nominal portrait length.
    // Keeping a common millimetre scale also preserves differences between siblings.
    let natural_length = pose.size * shape.length_per_size();
    // The painter supplies the row or inspector bounds. Using the more distant edge
    // keeps the natural size when the other edge scrolls behind the viewport.
    let clip = p.clip_rect();
    let (half_width, half_height) = portrait_extents(&pose, clip, portrait);
    let turning = pose.yaw.sin().powi(2);
    shape.volume = reference_tail.is_none() && underbelly.is_none()
        && maternal_week.is_none() && age.is_adult()
        && super::line_skin::volume_enabled(p.ctx());
    let swept_white = if !look.show_reference && look.fin_folds.swept_sail > 0 {
        look.line_pigments.white_dorsal
    } else {
        0
    };
    let (stroke, fold) = swim_stroke(elevation.is_some(), effort, portrait, turning);
    let fish = FishPose {
        pose: &pose,
        spine: Spine::new(&pose, stroke, 0.19 + shape.base * 0.24, display),
        length: underbelly.map_or_else(
            || natural_length.min(shape.fitting_length(half_width, half_height)),
            |rect| (rect.width() / 0.61).min(rect.height() / 0.26) / (1. - shape.base),
        ),
        phase: pose.beat,
        turning,
        tail_fold: (1. - fold * turning) * (1. + 0.16 * display),
        effort: effort.unwrap_or(0.37),
        display,
        light,
        maternal_week,
        rotation: effort
            .filter(|_| reference_tail.is_none())
            .map(|_| egui::emath::Rot2::from_angle(pose.pitch * pose.yaw.cos())),
        elevation: elevation.map(f32::sin_cos),
        // Partial swept-sail white needs per-triangle depth sorting; a fully tucked
        // sail uses a fixed broadside layer order instead.
        depth_order: elevation.is_some() || (swept_white > 0 && swept_white < 255)
            || (shape.volume && turning > 0.42),
        reference_tail,
        neutral: false,
    };
    let mut mesh = Mesh::with_texture(texture.id());
    let mut depths = Vec::new();
    mesh.vertices
        .reserve(RAYS * NODES.len() + STATIONS.len() * 14 + 144);
    mesh.indices
        .reserve((RAYS - 1) * (NODES.len() - 1) * 6 + STATIONS.len() * 72 + 600);
    let near = if pose.yaw.cos() >= 0. { 1. } else { -1. };
    let has_pelvic = shape.paired_pelvics();
    pectoral(&mut mesh, &mut depths, &fish, sex, &shape, -near);
    if has_pelvic {
        pelvic_fin(&mut mesh, &mut depths, &fish, &shape, sex, -near);
    }
    ribbon::paint(&mut mesh, &mut depths, &fish, sex, &shape, -near);
    // The volume skin already carries the submerged bases of the rays.
    // Keep the membrane behind that patch on both sides of a shallow turn.
    let tail_first = pose.yaw.sin() >= 0. || (shape.volume && !fish.depth_order);
    let has_sail = !shape.look.show_reference && shape.look.fin_folds.shaped_dorsal_copies() > 0;
    let sail_near = has_sail && near > 0.;
    // At full expression this dorsal stays behind the trunk and on one
    // face of the caudal. These three layers have a fixed broadside order.
    // Crosses with partial clearance use their actual per-triangle depths.
    let tucked = swept_white == 255 && !fish.depth_order;
    if has_sail && !sail_near {
        dorsal(&mut mesh, &mut depths, &fish, sex, &shape);
    }
    if tail_first || tucked {
        tail(&mut mesh, &mut depths, &fish, sex, &shape);
    }
    if !has_sail || (tucked && sail_near) {
        dorsal(&mut mesh, &mut depths, &fish, sex, &shape);
    }
    body(&mut mesh, &mut depths, &fish, sex, &shape);
    if sail_near && !tucked {
        if !tail_first {
            tail(&mut mesh, &mut depths, &fish, sex, &shape);
        }
        dorsal(&mut mesh, &mut depths, &fish, sex, &shape);
    }
    if has_pelvic {
        pelvic_fin(&mut mesh, &mut depths, &fish, &shape, sex, near);
    }
    ribbon::paint(&mut mesh, &mut depths, &fish, sex, &shape, near);
    pectoral(&mut mesh, &mut depths, &fish, sex, &shape, near);
    if !tail_first && !sail_near && !tucked {
        tail(&mut mesh, &mut depths, &fish, sex, &shape);
    }
    if fish.depth_order {
        sort_mesh_by_depth(&mut mesh, &depths);
    }
    // The opaque lip is at this body station in both source photographs.
    let mut mouth = fish.mouth(sex, &shape);
    if let Some([lip, pivot]) = photo {
        let (root, rest_axis) = traced::body_frame(&shape);
        let joint = fish.project(root.x, root.y, 0., fish.spine.sample(root.x));
        // In a traced profile the lip itself can move. Keep the two photo
        // anchors fixed so moving it never rotates or rescales the other knots.
        let edited_profile = shape.volume && look.body_contour.is_some();
        let tip = if edited_profile {
            let at = root + rest_axis;
            fish.project(at.x, at.y, 0., fish.spine.sample(at.x))
        } else {
            mouth
        };
        let axis = tip - joint;
        let span = lip-pivot;
        let up = span.rot90() * if span.x < 0. { -1. } else { 1. };
        let project = |pos: Pos2| {
            let offset = pos - joint;
            pivot + (span*offset.dot(axis) + up*offset.dot(axis.rot90())) / axis.length_sq().max(1e-12)
        };
        for v in &mut mesh.vertices { v.pos = project(v.pos); }
        p.add(egui::Shape::mesh(mesh));
        return super::Placement {
            mouth: if edited_profile { project(mouth) } else { lip },
            center: project(pose.center),
        };
    }
    // The usual portrait envelope does not include exceptional free rays
    // (especially enlarged Dumbo ears and dorsal overhang). Only refit
    // edited extremes, leaving the common millimetre scale intact otherwise.
    let large_fins = look.body_contour.is_some() || look.fin_contours.iter().any(Option::is_some)
        || look.extended_dimensions.iter().any(|&v| v != 0) || matches!(look.dorsal_form, DorsalForm::Free { .. })
        || look.dorsal_length_pct > 96 || look.dorsal_height_pct > 70
        || look.anal_scale_pct > 200 || look.pectoral_scale_pct > 200 || look.pelvic_scale_pct > 200
        || look.anal_spread_pct > 100 || look.pectoral_spread_pct > 100 || look.pelvic_spread_pct > 100;
    if elevation.is_some() || (portrait && large_fins && underbelly.is_none() && birth_vent.is_none()) {
        // In the inspector a turn projects part of the fish's axial length
        // into the vertical dimension. Keep the centre of rotation fixed.
        // half_height/width include the scrolled-off portion of the inspector.
        let scale = inspector_fit_scale(&mesh, pose.center, half_width, half_height);
        if scale < 1. {
            scale_mesh_around(&mut mesh, pose.center, scale);
            mouth = pose.center + (mouth - pose.center) * scale;
        }
    }
    let natural_mouth = mouth;
    // Start from the cruising pose that fits the tank. A partial feeding
    // anchor can then blend back to that same pose after a bite at the glass.
    if !portrait && !mouth_target.is_some_and(|(_, amount)| amount >= 1.) {
        let offset = clip_offset(&mesh, clip);
        if offset != Vec2::ZERO {
            mesh.translate(offset);
            mouth += offset;
        }
    }
    let mut anal_tip = None;
    if let Some(rect) = underbelly {
        let src = if sex == Sex::Sire { 0.655 } else { 0.43 };
        let at = shape.base + (src - tail_root(sex)) * shape.body_scale;
        let (top, bottom) = motion::body_section(sex, src);
        let belly = fish.project(
            at,
            shape.body_y(
                Caudal::body_anchor(sex, top, bottom),
                bottom,
                shape.depth_scale(sex, src),
            ),
            0.,
            fish.spine.sample(at),
        );
        let offset = rect.min + rect.size() * vec2(0.57, 0.47) - belly;
        mesh.translate(offset);
        mouth += offset;
        let (src, v) = if sex == Sex::Sire { (0.53, 0.657) } else { (0.37, 0.958) };
        anal_tip = photographed_point(&mesh, src, v);
    } else if let Some(target) = birth_vent {
        let source_u = STATIONS[motion::VENT_STATION];
        let u = shape.base + (source_u - tail_root(sex)) * shape.body_scale;
        let (top, bottom) = motion::body_section(sex, source_u);
        let mid = (top + bottom) * 0.5;
        let height = shape.body_y(
            mid,
            bottom + maternity::offset(maternal_week, source_u, bottom, mid, bottom),
            shape.depth_scale(sex, source_u),
        );
        let vent = fish.project(u, height, 0., fish.spine.sample(u));
        let offset = target - vent;
        mesh.translate(offset);
        mouth += offset;
    } else if let Some((target, amount)) = mouth_target {
        let offset = (target - mouth) * amount;
        mesh.translate(offset);
        mouth += offset;
    }
    p.add(egui::Shape::mesh(mesh));
    if let Some(tip) = anal_tip {
        let point = tip + vec2(0., 4.);
        for stroke in [
            egui::Stroke::new(3_f32, Color32::from_rgb(25, 39, 42)),
            egui::Stroke::new(1.25_f32, Color32::from_rgb(158, 239, 222)),
        ] {
            p.line_segment([point + vec2(-7., 12.), point], stroke);
            p.line_segment([point + vec2(-4.5, 2.5), point], stroke);
            p.line_segment([point + vec2(0.2, 5.), point], stroke);
        }
    }
    if let Some(week) = maternal_week.filter(|&w| w > 0.) {
        let mut spot = maternity::spot(&fish, &shape, week, near);
        spot.translate(mouth - natural_mouth);
        p.add(egui::Shape::mesh(spot));
    }
    super::Placement {
        mouth,
        center: pose.center + (mouth - natural_mouth),
    }
}

fn portrait_extents(pose: &Pose, clip: egui::Rect, portrait: bool) -> (f32, f32) {
    if portrait {
        (
            (pose.center.x - clip.left()).max(clip.right() - pose.center.x),
            (pose.center.y - clip.top()).max(clip.bottom() - pose.center.y),
        )
    } else {
        (clip.width() * 0.48, clip.height() * 0.46)
    }
}

fn swim_stroke(elevated: bool, effort: Option<f32>, portrait: bool, turning: f32) -> (f32, f32) {
    if elevated {
        (0., 0.)
    } else if let Some(effort) = effort {
        let stroke = 0.09 + 0.85 * smooth(0.12, 0.90, effort);
        (stroke * (1. - 0.30 * turning), 0.34)
    } else if portrait {
        (0.31, 0.61)
    } else {
        (0.70 - 0.38 * turning, 0.61)
    }
}

fn sort_mesh_by_depth(mesh: &mut Mesh, depths: &[f32]) {
    debug_assert_eq!(mesh.vertices.len(), depths.len());
    // The same textured fins and flanks are drawn from far to near.
    let mut triangles: Vec<_> = mesh
        .triangles()
        .map(|[a, b, c]| {
            (
                depths[a as usize] + depths[b as usize] + depths[c as usize],
                [a, b, c],
            )
        })
        .collect();
    triangles.sort_by(|a, b| a.0.total_cmp(&b.0));
    mesh.indices.clear();
    mesh.indices
        .extend(triangles.into_iter().flat_map(|(_, triangle)| triangle));
}

fn inspector_fit_scale(mesh: &Mesh, center: Pos2, half_width: f32, half_height: f32) -> f32 {
    let bounds = mesh.calc_bounds();
    let span = (center - bounds.min).max(bounds.max - center);
    (0.96 * half_width / span.x).min(0.96 * half_height / span.y)
}

fn scale_mesh_around(mesh: &mut Mesh, center: Pos2, scale: f32) {
    for v in &mut mesh.vertices {
        v.pos = center + (v.pos - center) * scale;
    }
}

fn clip_offset(mesh: &Mesh, clip: egui::Rect) -> Vec2 {
    let bounds = mesh.calc_bounds();
    vec2(
        (clip.left() - bounds.left()).max(0.) - (bounds.right() - clip.right()).max(0.),
        (clip.top() - bounds.top()).max(0.) - (bounds.bottom() - clip.bottom()).max(0.),
    )
}

#[test]
fn editor_fin_spreads_move_free_rays_and_keep_the_body_fixed() {
    use guppy_garden::lineage::{Genome, Strain};

    let ctx = egui::Context::default();
    ctx.data_mut(|d| d.insert_temp(egui::Id::new("guppy.line.3d"), true));
    for sex in [Sex::Dam, Sex::Sire] {
        let render = |look: Appearance, size: Vec2| {
            let rect = egui::Rect::from_min_size(Pos2::ZERO, size);
            let output = ctx.run(Default::default(), |ctx| {
                let p = ctx.layer_painter(egui::LayerId::background()).with_clip_rect(rect);
                super::facing_portrait(&p, sex, look, rect.center(), 150., 0.4, 1.);
            });
            let mesh = output.shapes.into_iter().find_map(|s| match s.shape {
                egui::Shape::Mesh(mesh) => Some(mesh),
                _ => None,
            }).unwrap();
            assert!(mesh.vertices.iter().all(|v| rect.contains(v.pos)), "{sex:?} {:?}", mesh.calc_bounds());
            mesh
        };
        let normal = Genome::founder(Strain::Wild, sex).appearance(sex);
        let roomy = vec2(1000., 1000.);
        let original = render(normal, roomy);
        for spread in [25, 220] {
            for edited in [
                Appearance { anal_spread_pct: spread, ..normal },
                Appearance { pectoral_spread_pct: spread, ..normal },
                Appearance { pelvic_spread_pct: spread, ..normal },
            ] {
                let changed = render(edited, roomy);
                assert_eq!(original.indices, changed.indices);
                assert_eq!(original.vertices.len(), changed.vertices.len());
                let moving = original.vertices.iter().zip(&changed.vertices)
                    .filter(|(a, b)| a.pos.distance(b.pos) > 0.0001).count();
                assert!((4..=80).contains(&moving), "{sex:?} spread {spread} moved {moving} vertices");
            }
        }
        for (scale, spread, length, angle, height, dorsal) in [
            (20, 25, 12, 12, 2, 4), (250, 220, 12, 122, 90, 120), (250, 220, 120, 122, 90, 120),
        ] {
            render(Appearance {
                body_depth_pct: match (sex, scale) {
                    (Sex::Sire, 20) => 12, (Sex::Dam, 20) => 20,
                    (Sex::Sire, _) => 44, (Sex::Dam, _) => 52,
                },
                anal_scale_pct: scale, pelvic_scale_pct: scale, pectoral_scale_pct: scale,
                anal_spread_pct: spread, pelvic_spread_pct: spread, pectoral_spread_pct: spread,
                dorsal_height_pct: height, dorsal_length_pct: dorsal,
                tail_length: length, tail_angle: angle, ornaments: DUMBO, ..normal
            }, vec2(360., 160.));
        }
    }
}
