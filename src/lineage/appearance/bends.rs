//! Sparse midpoint displacement of each fin ray, in thousandths of body length.
use super::{Appearance, GenotypeSpec, Pair, Selection};
use serde::{Deserialize, Serialize};

pub(super) type Bends = [[i32; 2]; 15];
const EMPTY: Bends = [[0; 2]; 15];

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub(super) struct BendLoci(pub(super) [Pair<Bends>; 5]);

impl Default for BendLoci {
    fn default() -> Self {
        Self([Pair(EMPTY, EMPTY); 5])
    }
}

impl BendLoci {
    pub(super) fn is_empty(&self) -> bool {
        self.0.iter().all(|pair| pair.0 == EMPTY && pair.1 == EMPTY)
    }

    pub(super) fn express(&self) -> [Bends; 5] {
        std::array::from_fn(|fin| {
            let Pair(a, b) = self.0[fin];
            std::array::from_fn(|ray| match (a[ray], b[ray]) {
                ([0, 0], other) | (other, [0, 0]) => other,
                (a, b) => [a[0].midpoint(b[0]), a[1].midpoint(b[1])],
            })
        })
    }
}

impl Serialize for BendLoci {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeSeq;
        let mut seq = serializer.serialize_seq(None)?;
        for (fin, Pair(a, b)) in self.0.iter().enumerate() {
            for ray in 0..a.len() {
                if a[ray] != [0, 0] || b[ray] != [0, 0] {
                    seq.serialize_element(&(fin, ray, Pair(a[ray], b[ray])))?;
                }
            }
        }
        seq.end()
    }
}

impl<'de> Deserialize<'de> for BendLoci {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use serde::de::Error;
        let mut genes = Self::default();
        let edits = Vec::<(usize, usize, Pair<[i32; 2]>)>::deserialize(deserializer)?;
        for (fin, ray, Pair(a, b)) in edits {
            let Some(Pair(left, right)) = genes.0.get_mut(fin) else {
                return Err(D::Error::custom("invalid bent fin index"));
            };
            if ray >= left.len() || (a == [0, 0] && b == [0, 0]) {
                return Err(D::Error::custom("invalid fin bend"));
            }
            if left[ray] != [0, 0] || right[ray] != [0, 0] {
                return Err(D::Error::custom("duplicate fin bend"));
            }
            left[ray] = a;
            right[ray] = b;
        }
        Ok(genes)
    }
}

impl Selection {
    pub(in crate::lineage) fn has_fin_ray_bends(&self) -> bool {
        !self.fin_ray_bends.is_empty()
    }
}

impl Appearance {
    /// Displacement of the ray midpoint from its unbent surface path.
    pub fn fin_ray_bend(&self, fin: usize, ray: usize) -> Option<[i32; 2]> {
        let offset = *self.fin_ray_bends.get(fin)?.get(ray)?;
        (offset != [0, 0]).then_some(offset)
    }
}

impl GenotypeSpec {
    pub fn set_fin_ray_bend(&mut self, fin: usize, ray: usize, offset: Option<[i32; 2]>) {
        if let Some(Pair(left, right)) = self.selection.fin_ray_bends.0.get_mut(fin)
            && ray < left.len()
        {
            let value = offset.unwrap_or_default();
            left[ray] = value;
            right[ray] = value;
        }
    }
}
