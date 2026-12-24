//! Offsets of the root and tip from each fin's interpolated guide.
//! Keep both copies on the same chromosome as the contour they modify.
use super::{Appearance, FinContour, GenotypeSpec, Pair, Selection, bends::Bends};
use serde::{Deserialize, Serialize};

type Offset = [[i32; 2]; 2];
const STANDARD_RAYS: usize = 9;
pub(super) type Fan = [Offset; 15];
const UNEDITED: Offset = [[0; 2]; 2];
const EMPTY: Fan = [UNEDITED; 15];

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub(super) struct RayLoci(pub(super) [Pair<Fan>; 5]);

impl Default for RayLoci {
    fn default() -> Self {
        Self([Pair(EMPTY, EMPTY); 5])
    }
}

impl RayLoci {
    pub(super) fn is_empty(&self) -> bool {
        self.0.iter().all(|pair| pair.0 == EMPTY && pair.1 == EMPTY)
    }

    pub(super) fn express(&self) -> [Fan; 5] {
        std::array::from_fn(|i| {
            let Pair(a, b) = &self.0[i];
            if a == b {
                return *a;
            }
            std::array::from_fn(|r| match (a[r], b[r]) {
                (UNEDITED, offset) | (offset, UNEDITED) => offset,
                (left, right) => std::array::from_fn(|end| {
                    std::array::from_fn(|axis| left[end][axis].midpoint(right[end][axis]))
                }),
            })
        })
    }
}

// Keep nursery saves and full litters small when only a few rays were edited.
// Each record is [fin, ray, [maternal, paternal]] in thousandths of body length.
impl Serialize for RayLoci {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeSeq;
        let mut seq = serializer.serialize_seq(None)?;
        for (i, Pair(a, b)) in self.0.iter().enumerate() {
            for r in 0..a.len() {
                if a[r] != UNEDITED || b[r] != UNEDITED {
                    seq.serialize_element(&(i, r, Pair(a[r], b[r])))?;
                }
            }
        }
        seq.end()
    }
}

impl<'de> Deserialize<'de> for RayLoci {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use serde::de::Error;
        let mut genes = Self::default();
        let edits = Vec::<(usize, usize, Pair<Offset>)>::deserialize(deserializer)?;
        for (fin, ray, Pair(a, b)) in edits {
            let Some(Pair(left, right)) = genes.0.get_mut(fin) else {
                return Err(D::Error::custom("invalid fin index"));
            };
            if ray >= left.len() || (a == UNEDITED && b == UNEDITED) {
                return Err(D::Error::custom("invalid fin ray"));
            }
            if left[ray] != UNEDITED || right[ray] != UNEDITED {
                return Err(D::Error::custom("duplicate fin ray"));
            }
            left[ray] = a;
            right[ray] = b;
        }
        Ok(genes)
    }
}

impl Selection {
    pub(super) fn fin_copies(&self, index: usize) -> Pair<(&Option<FinContour>, &Fan, &Bends)> {
        let Pair(a, b) = &self.fin_contours[index];
        let Pair(left, right) = &self.fin_rays.0[index];
        let Pair(bend_left, bend_right) = &self.fin_ray_bends.0[index];
        Pair((a, left, bend_left), (b, right, bend_right))
    }

    pub(in crate::lineage) fn has_fin_rays(&self) -> bool {
        !self.fin_rays.is_empty()
    }

    pub(in crate::lineage) fn has_extended_fin_rays(&self) -> bool {
        self.fin_rays.0.iter().any(|pair| {
            pair.0[STANDARD_RAYS..].iter().any(|&ray| ray != UNEDITED)
                || pair.1[STANDARD_RAYS..].iter().any(|&ray| ray != UNEDITED)
        })
    }
}

impl Appearance {
    /// Root and tip offsets measured along the mouth and back axes, in ‰ of body length.
    pub fn fin_ray(&self, fin: usize, ray: usize) -> Option<[[i32; 2]; 2]> {
        let offset = *self.fin_rays.get(fin)?.get(ray)?;
        (offset != UNEDITED).then_some(offset)
    }
}

impl GenotypeSpec {
    /// Set both copies of this ray. An unedited ray follows the contour.
    pub fn set_fin_ray(&mut self, fin: usize, ray: usize, offset: Option<[[i32; 2]; 2]>) {
        if let Some(Pair(left, right)) = self.selection.fin_rays.0.get_mut(fin)
            && ray < left.len()
        {
            let value = offset.unwrap_or(UNEDITED);
            left[ray] = value;
            right[ray] = value;
        }
    }
}
