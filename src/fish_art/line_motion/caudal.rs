use super::{Caudal, Sex, TailForm, Vec2, motion, smooth, tail_root, vec2};
use guppy_garden::lineage::{Appearance, CROWNTAIL, CaudalLobe, SWALLOW};

/// Axial radius of the muscular end of the peduncle in units of model length.
/// Scale it to the actual section, including the narrow peduncle of a fry.
pub(super) fn joint_radius(shape: &Caudal, sex: Sex) -> f32 {
    let root = tail_root(sex);
    let (top, bottom) = motion::body_section(sex, root);
    0.55 * (bottom - top) * shape.aspect * shape.body_scale * shape.depth_scale(sex, root)
}

/// Both flanks taper onto this line in the median plane of the membrane.
/// The middle attaches furthest aft, with the marginal rays starting forward.
pub(super) fn insertion(radius: f32, q: f32) -> f32 {
    radius * (0.50 - (1. - q * q).max(0.).sqrt())
}

/// Round the transition from the rim to the leading edge. At the last ray the
/// angle stops changing while the radius is still decreasing along the edge.
pub(super) fn rounded_corner(look: &Appearance, q: f32) -> (f32, f32) {
    let s = q.abs();
    if s <= 0.73
        || look.ornaments & (CROWNTAIL | SWALLOW) != 0
        || !matches!(
            look.tail_form,
            TailForm::Triangle
                | TailForm::AcuteFan
                | TailForm::Fan
                | TailForm::Flag
                | TailForm::Skirt
        )
    {
        return (q, 1.);
    }
    let t = (s - 0.73) / 0.27;
    let spread = smooth(32., 66., f32::from(look.tail_angle));
    let angle = s + 0.27 * t * t * (1. - t) * spread;
    (q.signum() * angle, 1. - 0.23 * spread * t * t)
}

/// Observed ray ends in units of mouth-to-peduncle length. In both sexes
/// the lower membrane opens farther; the oblique male photo partially hides
/// the foremost upper rays behind the dorsal.
fn white_rim(sex: Sex, q: f32) -> Vec2 {
    // ZK-009, 1:01.24, and DM-03, 1:57.30. Order goes from the upper
    // leading corner round the free rim to the leading edge of the lower lobe.
    const SIRE: [(f32, f32); 17] = [
        (0.17, -0.36),
        (0.32, -0.45),
        (0.45, -0.50),
        (0.51, -0.45),
        (0.54, -0.34),
        (0.52, -0.23),
        (0.50, -0.13),
        (0.49, -0.055),
        (0.49, 0.01),
        (0.43, 0.13),
        (0.36, 0.25),
        (0.34, 0.34),
        (0.35, 0.46),
        (0.32, 0.55),
        (0.24, 0.63),
        (0.16, 0.67),
        (0.05, 0.54),
    ];
    const DAM: [(f32, f32); 17] = [
        (-0.002, -0.094),
        (0.06, -0.115),
        (0.13, -0.128),
        (0.165, -0.124),
        (0.178, -0.101),
        (0.178, -0.077),
        (0.173, -0.053),
        (0.166, -0.028),
        (0.156, 0.00),
        (0.146, 0.055),
        (0.133, 0.103),
        (0.113, 0.152),
        (0.090, 0.197),
        (0.066, 0.224),
        (0.039, 0.234),
        (0.006, 0.225),
        (-0.052, 0.175),
    ];
    let (rim, length, half_span) = match sex {
        Sex::Sire => (&SIRE, 0.80, 0.56),
        Sex::Dam => (&DAM, 0.27, 0.207),
    };
    sample_rim(rim, q, length, half_span)
}

fn sample_rim(rim: &[(f32, f32); 17], q: f32, length: f32, half_span: f32) -> Vec2 {
    let row = (q + 1.) * 0.5 * (rim.len() - 1) as f32;
    let i = (row as usize).min(rim.len() - 2);
    let t = row - i as f32;
    let point = |n: usize| vec2(rim[n].0, rim[n].1);
    let (a, b) = (point(i), point(i + 1));
    let da = 0.5 * (b - point(i.saturating_sub(1)));
    let db = 0.5 * (point((i + 2).min(rim.len() - 1)) - a);
    let p = a + (b - a) * (t * t * (3. - 2. * t)) + da * (t * (1. - t) * (1. - t))
        - db * (t * t * (1. - t));
    // Convert back to the selected ray length and spread, so inherited
    // dimensions and fin injuries continue to act on this outline.
    vec2(p.x / length, p.y / half_span)
}

fn male_rim(lobe: CaudalLobe, q: f32) -> Vec2 {
    // Broadside outlines, measured from the peduncle along each fish's own
    // axis. The forward upper rays under the draped dorsal are partly hidden.
    const BLUE: [(f32, f32); 17] = [
        (0.25, -0.30),
        (0.34, -0.35),
        (0.43, -0.38),
        (0.48, -0.39),
        (0.52, -0.36),
        (0.54, -0.28),
        (0.52, -0.17),
        (0.50, -0.06),
        (0.47, 0.04),
        (0.43, 0.15),
        (0.38, 0.26),
        (0.33, 0.39),
        (0.29, 0.50),
        (0.25, 0.56),
        (0.19, 0.57),
        (0.11, 0.52),
        (0.05, 0.45),
    ];
    // ZK-004 shows a local notch in the upper free edge. A single fish does
    // not establish that it is inherited: damage is carried separately.
    const GREEN: [(f32, f32); 17] = [
        (0.30, -0.24),
        (0.47, -0.26),
        (0.61, -0.29),
        (0.68, -0.28),
        (0.73, -0.23),
        (0.76, -0.12),
        (0.78, -0.01),
        (0.75, 0.10),
        (0.68, 0.21),
        (0.59, 0.32),
        (0.52, 0.44),
        (0.49, 0.54),
        (0.44, 0.61),
        (0.37, 0.69),
        (0.29, 0.75),
        (0.18, 0.75),
        (0.08, 0.69),
    ];
    const TOPAZ: [(f32, f32); 17] = [
        (0.32, -0.20),
        (0.42, -0.20),
        (0.52, -0.20),
        (0.61, -0.18),
        (0.67, -0.12),
        (0.71, -0.05),
        (0.72, 0.03),
        (0.70, 0.13),
        (0.64, 0.23),
        (0.59, 0.34),
        (0.53, 0.45),
        (0.46, 0.56),
        (0.40, 0.67),
        (0.33, 0.75),
        (0.26, 0.81),
        (0.18, 0.79),
        (0.10, 0.73),
    ];
    // OT-162, 5:05. Both blades narrow towards their tips, with a much
    // shorter rounded membrane in between. Coordinates follow the body axis.
    const WILD_SWORD: [(f32, f32); 17] = [
        (0.40, -0.36),
        (0.34, -0.305),
        (0.26, -0.226),
        (0.197, -0.143),
        (0.161, -0.100),
        (0.168, -0.068),
        (0.175, -0.044),
        (0.183, -0.016),
        (0.185, 0.015),
        (0.182, 0.050),
        (0.174, 0.078),
        (0.177, 0.107),
        (0.202, 0.138),
        (0.273, 0.194),
        (0.382, 0.279),
        (0.514, 0.381),
        (0.66, 0.50),
    ];
    let (rim, length, half_span) = match lobe {
        CaudalLobe::HalfBlackBlue => (&BLUE, 0.63, 0.57), // ZK-008, 00:55.
        CaudalLobe::MoscowGreen => (&GREEN, 0.77, 0.70),  // ZK-004, 00:36.
        CaudalLobe::AlbinoBlueTopaz => (&TOPAZ, 0.77, 0.65), // ZK-065, 05:41.
        CaudalLobe::WildDoubleSword => (&WILD_SWORD, 0.66, 0.57),
    };
    sample_rim(rim, q, length, half_span)
}

pub(super) fn measured_rim(shape: &Caudal, q: f32) -> Option<(Vec2, f32)> {
    let look = &shape.look;
    if look.ornaments & (CROWNTAIL | SWALLOW) != 0 {
        return None;
    }
    if look.tail_form == TailForm::DoubleSword {
        let copies = look.fin_folds.wild_double_sword_copies();
        return (copies > 0).then(|| {
            (
                male_rim(CaudalLobe::WildDoubleSword, q),
                f32::from(copies) * 0.5,
            )
        });
    }
    if !matches!(look.tail_form, TailForm::Triangle | TailForm::Fan) {
        return None;
    }
    let white = look.line_pigments.white_caudal;
    let [a, b] = look
        .fin_folds
        .caudal_lobes
        .map(|lobe| lobe.filter(|&lobe| lobe != CaudalLobe::WildDoubleSword));
    match (a, b) {
        (None, None) => (white > 0).then(|| (white_rim(shape.sex, q), f32::from(white) / 255.)),
        (Some(a), Some(b)) if a == b => Some((male_rim(a, q), 1.)),
        (Some(a), Some(b)) => Some(((male_rim(a, q) + male_rim(b, q)) * 0.5, 1.)),
        (Some(lobe), None) | (None, Some(lobe)) if white > 0 => {
            Some(((male_rim(lobe, q) + white_rim(shape.sex, q)) * 0.5, 1.))
        }
        (Some(lobe), None) | (None, Some(lobe)) => Some((male_rim(lobe, q), 0.5)),
    }
}
