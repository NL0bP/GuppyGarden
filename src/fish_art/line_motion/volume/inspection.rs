//! Full Blender body used only for the adult in the inspection camera.
//! Cache one half per sex on the heap. The opposite flank shares all
//! geometry and is mirrored at draw time, as in the aquarium.
use super::{FIRST_TEMPLE, LIP, MUZZLE, Ring, Sex, body_section, prepare, tail_root};
use std::sync::OnceLock;

// Original longitudinal indices selected by examples/blender/export_game_mesh.py.
pub(super) const KNOTS: [usize; super::RINGS] = [
    0, 6, 13, 18, 24, 29, 34, 39, 44, 49, 54, 59, 64, 69, 74, 79, 84, 89, 94, 99, 104, 109, 114,
    119, 124, 128, 132, 135, 139, 142, 145, 148, 151, 155, 159, 163, 168, 172, 177, 180, 184, 188,
    192, 196, 204, 212, 216,
];
pub(super) const ROWS: usize = 49;
pub(super) const GLOSS: usize = ROWS * (KNOTS[MUZZLE] - KNOTS[FIRST_TEMPLE] + 1);
const RINGS: usize = 217;
const BYTES: usize = RINGS * (1 + ROWS * 3) * 4;
const DATA: &[u8; 2 * BYTES] = include_bytes!("../../../../assets/guppy-body-detail.bin");

pub(super) struct Surface {
    pub(super) rings: Vec<Ring<ROWS>>,
    pub(super) sections: Vec<(f32, f32)>,
}

pub(super) fn surface(sex: Sex) -> &'static Surface {
    static BODIES: [OnceLock<Surface>; 2] = [const { OnceLock::new() }; 2];
    let side = usize::from(sex == Sex::Dam);
    BODIES[side].get_or_init(|| {
        let start = side * BYTES;
        let mut bytes = DATA[start..start + BYTES].chunks_exact(4);
        let mut rings: Vec<Ring<ROWS>> = (0..RINGS).map(|_| Ring::read(&mut bytes)).collect();
        prepare(&mut rings, sex == Sex::Dam);
        let sections = profile(sex, &rings);
        Surface { rings, sections }
    })
}

// Camera-independent back and belly in the source photograph. The artist's
// original sections anchor both fins and the body proportions. Join those
// sections with shared slopes, avoiding overshoot at the belly and throat.
// The Blender surface takes over entirely at the muzzle.
fn profile(sex: Sex, rings: &[Ring<ROWS>]) -> Vec<(f32, f32)> {
    let root = tail_root(sex);
    let at = |i: usize| body_section(sex, root + rings[i].along * (LIP - root));
    let mut sections = vec![at(KNOTS[MUZZLE]); RINGS];
    for (i, pair) in KNOTS[..=MUZZLE].windows(2).enumerate() {
        let (a, b) = (pair[0], pair[1]);
        let before = KNOTS[i.saturating_sub(1)];
        let after = KNOTS[(i + 2).min(MUZZLE)];
        let [w, x, y, z] = [before, a, b, after].map(|j| rings[j].along);
        let [p, q, r, s] = [before, a, b, after].map(at);
        let slope = |left: f32, right: f32| {
            if left * right > 0. {
                2. * left * right / (left + right)
            } else {
                0.
            }
        };
        let cubic = |p: f32, q: f32, r: f32, s: f32| {
            let d = (r - q) / (y - x);
            let u = if before == a {
                d
            } else {
                slope((q - p) / (x - w), d)
            };
            let v = if after == b {
                d
            } else {
                slope(d, (s - r) / (z - y))
            };
            move |t: f32| {
                let inv = 1. - t;
                q + (r - q) * t * t * (3. - 2. * t) + (y - x) * t * inv * (u * inv - v * t)
            }
        };
        let back = cubic(p.0, q.0, r.0, s.0);
        let belly = cubic(p.1, q.1, r.1, s.1);
        for j in a..b {
            let t = (rings[j].along - x) / (y - x);
            sections[j] = (back(t), belly(t));
        }
    }
    sections
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn original_landmarks_survive_full_resolution() {
        for sex in [Sex::Sire, Sex::Dam] {
            let coarse = super::super::surface(sex, None);
            let full = surface(sex);
            for (i, j) in KNOTS.into_iter().enumerate() {
                let a = &coarse[i];
                let b = &full.rings[j];
                assert!((a.along - b.along).abs() < 1e-6);
                for (p, q) in a.flank.iter().zip(b.flank.iter().step_by(3)) {
                    assert!(p.distance(*q) < 1e-6, "{sex:?} ring {i} / {j}: {p:?} {q:?}");
                }
                let root = tail_root(sex);
                let section = body_section(sex, root + a.along * (LIP - root));
                assert_eq!(section, full.sections[j]);
            }
            for ring in &full.rings {
                assert!(ring.flank.iter().all(|p| p.is_finite()));
                assert!(ring.normal.iter().all(|n| n.is_finite()));
                assert!(ring.arc.iter().all(|x| x.is_finite()));
            }
        }
    }
}
