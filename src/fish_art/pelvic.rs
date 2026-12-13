use super::{Pose, fins::web_relief, motion::body_section, smooth};
use bevy::math::Vec3;
use bevy_egui::egui::{Color32, ColorImage, Mesh, Pos2, Rect, lerp, pos2};
use guppy_garden::Sex;
use image::RgbaImage;
use std::f32::consts::PI;

pub(super) const INSERTION: f32 = 0.565;
// Clear water above the female stock photo and an unused corner of the lineage atlas.
pub(super) const STOCK_UV: Rect = Rect::from_min_max(pos2(0.555, 0.02), pos2(0.725, 0.135));
pub(super) const LINE_UV: Rect = Rect::from_min_max(pos2(0.075, 0.71), pos2(0.175, 0.84));

pub(super) fn uv(tile: Rect, ray: f32, reach: f32) -> Pos2 {
    pos2(lerp(tile.x_range(), ray), lerp(tile.y_range(), reach))
}

pub(super) fn uncover_belly(photo: &mut RgbaImage) {
    let (width, height) = photo.dimensions();
    // Remove the folded free edge from the shared photograph before making the smaller skins.
    for x in (0.450 * width as f32) as u32..(0.497 * width as f32).ceil() as u32 {
        let u = (x as f32 + 0.5) / width as f32;
        let (_, bottom) = body_section(Sex::Dam, u);
        let folded = smooth(0.450, 0.460, u) * (1. - smooth(0.480, 0.497, u));
        for y in (bottom * height as f32) as u32..height {
            let v = (y as f32 + 0.5) / height as f32;
            let alpha = &mut photo.get_pixel_mut(x, y).0[3];
            let coverage = 1. - folded * smooth(0.004, 0.028, v - bottom);
            *alpha = (f32::from(*alpha) * coverage).round() as u8;
        }
    }
}

pub(super) fn pack(image: &mut ColorImage, tile: Rect, base: [u8; 3], clear: bool, density: f32) {
    let width = image.width() as f32;
    let height = image.height() as f32;
    let highlight = [230., 229., 215.];
    let detail = smooth(10., 25., tile.width() * width);
    for y in (tile.min.y * height).floor() as usize..(tile.max.y * height).ceil() as usize {
        let reach = (((y as f32 + 0.5) / height - tile.min.y) / tile.height()).clamp(0., 1.);
        let root = smooth(0.01, 0.20, reach);
        for x in (tile.min.x * width).floor() as usize..(tile.max.x * width).ceil() as usize {
            let q = (((x as f32 + 0.5) / width - tile.min.x) / tile.width()).clamp(0., 1.);
            let (crest, shadow, rim) = web_relief(q, reach, 6., detail);
            // The leading ray catches more light than the shorter trailing ones.
            let ray = crest * (1. - 0.38 * q) * (1. - 0.20 * reach);
            let shade = 0.95 - 0.20 * shadow + 0.05 * reach;
            let [r, g, b] = std::array::from_fn(|i| {
                lerp(f32::from(base[i]) * shade..=highlight[i], ray * 0.73).round() as u8
            });
            let edge = smooth(0., 0.075, q.min(1. - q)) * rim;
            let opacity = if clear {
                0.26 + 0.37 * ray
            } else {
                0.39 + 0.39 * ray
            };
            let alpha = (255. * opacity * edge * root * density).round() as u8;
            image[(x, y)] = Color32::from_rgba_unmultiplied(r, g, b, alpha);
        }
    }
}

pub(super) fn paint(
    mesh: &mut Mesh,
    pose: &Pose,
    side: f32,
    scale: f32,
    tile: Rect,
    vertex: impl FnMut(&mut Mesh, Vec3, Pos2),
) {
    paint_with_spread(mesh, pose, side, scale, 1., tile, vertex);
}

pub(super) fn paint_with_spread(
    mesh: &mut Mesh,
    pose: &Pose,
    side: f32,
    scale: f32,
    spread: f32,
    tile: Rect,
    mut vertex: impl FnMut(&mut Mesh, Vec3, Pos2),
) {
    const RAYS: u32 = 9;
    const NODES: [f32; 4] = [0., 0.35, 0.69, 1.];

    let steering = (side * pose.turn_speed * 0.10).clamp(-0.2, 0.2);
    let phase = pose.fin_phase * 0.58 + side * 0.78;
    let stroke = NODES.map(|reach| (phase - 0.78 * reach * reach).sin_cos());
    let first = mesh.vertices.len() as u32;
    for ray in 0..RAYS {
        let q = ray as f32 / (RAYS - 1) as f32;
        // Close towards the middle ray. When opening beyond the normal fan,
        // swing the leading rays forward so the rear edge clears the belly.
        let pivot = if spread > 1. { 1. } else { 0.5 };
        let direction = q + (q - pivot) * (spread - 1.);
        let length = scale * (0.064 + 0.021 * (PI * q).sin());
        for (&reach, (sweep, open)) in NODES.iter().zip(stroke) {
            // The membrane opens as the fin moves down, then trails aft on recovery.
            let angle = 0.26 + 0.22 * sweep + steering + direction * (0.97 + 0.23 * open);
            let (aft, down) = angle.sin_cos();
            let radius = length * reach;
            let offset = Vec3::new(
                -radius * aft,
                radius * down,
                side * radius * (0.32 + 0.23 * open + 0.24 * direction.max(0.)),
            );
            vertex(mesh, offset, uv(tile, q, reach));
        }
    }

    let stride = NODES.len() as u32;
    for ray in 0..RAYS - 1 {
        for node in 0..stride - 1 {
            let a = first + ray * stride + node;
            mesh.add_triangle(a, a + 1, a + stride);
            mesh.add_triangle(a + 1, a + stride + 1, a + stride);
        }
    }
}
