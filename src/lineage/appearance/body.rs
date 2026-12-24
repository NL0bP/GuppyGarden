//! An inherited silhouette in the mouth-to-tail-joint coordinate frame.
use super::{GenotypeSpec, Pair, Selection};

pub(super) type BodyContour = [[[i32; 2]; 9]; 2];
pub(super) type BodyLocus = Pair<Option<BodyContour>>;

pub(super) fn empty() -> BodyLocus {
    Pair(None, None)
}

pub(super) fn is_empty(value: &BodyLocus) -> bool {
    *value == empty()
}

pub(super) fn express(Pair(a, b): BodyLocus) -> Option<BodyContour> {
    match (a, b) {
        (Some(a), Some(b)) => Some(std::array::from_fn(|side| {
            std::array::from_fn(|point| {
                std::array::from_fn(|axis| a[side][point][axis].midpoint(b[side][point][axis]))
            })
        })),
        _ => a.or(b),
    }
}

impl Selection {
    pub(in crate::lineage) fn has_body_contour(&self) -> bool {
        !is_empty(&self.body_contour)
    }
}

impl GenotypeSpec {
    /// Both sides have nine knots, from tail joint toward mouth. Coordinates
    /// use thousandths of body length, positive toward the mouth and the back.
    pub fn set_body_contour(&mut self, contour: Option<BodyContour>) {
        self.selection.body_contour = Pair::same(contour);
    }
}
