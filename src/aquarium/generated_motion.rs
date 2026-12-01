use super::{Rect, adaptive, plant_motion::Patch, plant_motion::normalized_patch, pos2};

pub(super) struct Art {
    pub(super) surface: f32,
    pub(super) gravel: f32,
    pub(super) banks: [(f32, f32); 2],
    pub(super) cover_bounds: [f32; 4],
    pub(super) plants: &'static [Patch],
}

#[derive(Clone, Copy)]
pub(super) struct Sampling {
    pub(super) source: usize,
    pub(super) region: Rect,
}

const fn frame(source: usize, [left, top, right, bottom]: [f32; 4]) -> Sampling {
    Sampling {
        source,
        region: Rect::from_min_max(pos2(left, top), pos2(right, bottom)),
    }
}

// The final source is the separately outpainted Seiryu Terrace for wide views.
pub(super) const SOURCES: [Art; adaptive::NEW_SCENES.len() + 1] =
    include!("generated-plant-sources.in");

// Source rectangles match the exported JPEGs, including fractional-pixel crops.
const FRAMES: [[Sampling; adaptive::SIZES.len()]; adaptive::NEW_SCENES.len()] =
    include!("generated-plant-frames.in");

pub(super) fn sampling(scene: usize, size: usize) -> Sampling {
    FRAMES[scene][size]
}
