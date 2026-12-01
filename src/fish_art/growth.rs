use super::smooth;
use bevy_egui::egui::{ColorImage, vec2};
use guppy_garden::{Sex, lineage::Appearance};

/// A reconstruction of one recorded fish. The final stop uses the adult
/// dimensions already stored in its genome; the intervening weeks are illustrative.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BroodAge(u8);

impl Default for BroodAge {
    fn default() -> Self {
        Self::ADULT
    }
}

impl BroodAge {
    pub const NEWBORN: Self = Self(0);
    pub const JUVENILE: Self = Self(6);
    pub const ADULT: Self = Self(12);

    pub fn at_week(week: u8) -> Self {
        Self(week.min(Self::ADULT.0))
    }

    pub fn week(self) -> u8 {
        self.0
    }

    pub fn is_adult(self) -> bool {
        self == Self::ADULT
    }

    pub fn sex_visible(self) -> bool {
        self.0 >= 7
    }

    pub(super) fn pigment(self) -> f32 {
        smooth(4., 12., f32::from(self.0))
    }

    pub(super) fn fins(self) -> f32 {
        smooth(2., 12., f32::from(self.0))
    }

    pub(super) fn eye_scale(self) -> f32 {
        1. + 0.72 * (1. - smooth(0., 9., f32::from(self.0)))
    }

    pub(super) fn enlarge_eye(self, image: &mut ColorImage, sex: Sex, w: usize, h: usize) {
        let scale = self.eye_scale();
        if scale == 1. {
            return;
        }
        let (u, v, radius) = if sex == Sex::Dam {
            (0.916, 0.453, 0.030)
        } else {
            (0.926, 0.477, 0.024)
        };
        let center = vec2(u * w as f32, v * h as f32);
        let iris = radius * w as f32;
        let outer = iris * 2.65;
        let left = (center.x - outer).floor().max(0.) as usize;
        let top = (center.y - outer).floor().max(0.) as usize;
        let right = ((center.x + outer).ceil() as usize).min(w);
        let bottom = ((center.y + outer).ceil() as usize).min(h);
        // Resample only the eye patch, so the native pupil, iris and catchlight
        // enlarge together and the outline of the snout remains fixed.
        let patch: Vec<_> = (top..bottom)
            .flat_map(|y| {
                image.pixels[y * image.width() + left..y * image.width() + right]
                    .iter()
                    .copied()
            })
            .collect();
        for y in top..bottom {
            for x in left..right {
                let offset = vec2(x as f32 + 0.5, y as f32 + 0.5) - center;
                let dist = offset.length();
                if dist >= outer || image[(x, y)].a() < 145 {
                    continue;
                }
                let zoom = 1. + (scale - 1.) * (1. - smooth(iris * scale, outer, dist));
                let from = center + offset / zoom;
                image[(x, y)] =
                    patch[(from.y as usize - top) * (right - left) + from.x as usize - left];
            }
        }
    }

    pub(super) fn source_sex(self, sex: Sex) -> Sex {
        // A short, undifferentiated anal fin precedes the male's elongating rays.
        if self.0 < 5 { Sex::Dam } else { sex }
    }

    pub fn appearance(self, adult: Appearance) -> Appearance {
        if self.is_adult() {
            return adult;
        }
        let week = f32::from(self.0);
        let fins = self.fins();
        let from = |a: u8, b: u8, amount: f32| {
            (f32::from(a) + (f32::from(b) - f32::from(a)) * amount).round() as u8
        };
        let adult_mm = f32::from(adult.body_length_mm);
        let at_birth = (7. + 0.085 * (adult_mm - 30.)).clamp(6., 8.);
        let at_four = at_birth + 5.6;
        let length = if self.0 <= 4 {
            at_birth + 1.4 * week
        } else {
            at_four + (adult_mm - at_four) * (week - 4.) / 8.
        };
        Appearance {
            fin_folds: if self.source_sex(Sex::Sire) == Sex::Dam { Default::default() } else { adult.fin_folds },
            body_length_mm: length.round() as u8,
            body_depth_pct: from(19, adult.body_depth_pct, smooth(3., 12., week)),
            dorsal_height_pct: from(4, adult.dorsal_height_pct, fins),
            dorsal_length_pct: from(10, adult.dorsal_length_pct, fins),
            tail_length: from(17, adult.tail_length, fins),
            tail_angle: from(42, adult.tail_angle, fins),
            ..adult
        }
    }
}
