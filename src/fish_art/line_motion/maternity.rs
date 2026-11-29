use super::{Caudal, FishPose, Sex, motion, smooth, tail_root};
use bevy_egui::egui::{Color32, Mesh};
use std::f32::consts::TAU;

/// The vent and the lower-fin insertions follow the photographed abdominal outline.
/// Limiting displacement to the lower flank preserves the stock's skeletal proportions.
pub(super) fn offset(week: Option<f32>, u: f32, v: f32, mid: f32, bottom: f32) -> f32 {
    let Some(week) = week else { return 0. };
    let fullness = smooth(0., 4., week);
    let abdomen = smooth(0.36, 0.51, u) * (1. - smooth(0.61, 0.85, u));
    let lower = smooth(mid - 0.02, bottom, v);
    (-0.06 + 0.30 * fullness) * abdomen * lower
}

pub(super) fn spot(fish: &FishPose<'_>, shape: &Caudal, week: f32, side: f32) -> Mesh {
    let progress = smooth(0., 4., week);
    let root = tail_root(Sex::Dam);
    let mut mesh = Mesh::default();
    const EDGES: u32 = 24;
    // The template already has a small gravid spot. Add a soft, translucent
    // margin to the same spot; the underlying scale detail stays visible.
    for (ring, radius) in [0., 0.48, 0.76, 1.].into_iter().enumerate() {
        for sector in 0..EDGES {
            let angle = TAU * sector as f32 / EDGES as f32;
            let (s, c) = angle.sin_cos();
            let u = 0.478 + radius * (0.030 + 0.016 * progress) * c;
            let v = 0.728 + radius * ((0.077 + 0.033 * progress) * s + 0.020 * c);
            let (top, bottom) = motion::body_section(Sex::Dam, u);
            let mid = (top + bottom) * 0.5;
            let half = (bottom - top) * 0.5;
            let depth = shape.depth_scale(Sex::Dam, u);
            let h = shape.body_y(mid, v + offset(Some(week), u, v, mid, bottom), depth);
            let relief = (1. - ((v - mid) / half).powi(2)).max(0.).sqrt();
            let girth = 0.69 * half * shape.aspect * shape.body_scale * depth;
            let station = shape.base + (u - root) * shape.body_scale;
            let alpha = if shape.look.blond { 54. } else { 107. }
                * progress
                * (1. - smooth(0.20, 1., radius))
                * smooth(0., 0.035, bottom - v);
            mesh.colored_vertex(
                fish.project(
                    station,
                    h,
                    side * girth * relief,
                    fish.spine.sample(station),
                ),
                Color32::from_rgba_unmultiplied(52, 32, 30, alpha as u8),
            );
            if ring > 0 {
                let a = (ring as u32 - 1) * EDGES + sector;
                let b = (ring as u32 - 1) * EDGES + (sector + 1) % EDGES;
                mesh.add_triangle(a, a + EDGES, b + EDGES);
                if ring > 1 {
                    mesh.add_triangle(a, b + EDGES, b);
                }
            }
        }
    }
    mesh
}
