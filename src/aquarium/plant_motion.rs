use super::{
    BACKDROPS, Color32, Mesh, PANORAMA_ROWS, Painter, Rect, Scenery, TAU, Vertex, adaptive,
    generated_motion, pos2, vec2,
};
use bevy_egui::egui::{
    Pos2, TextureId,
    cache::{ComputerMut, FrameCache},
};
use std::sync::Arc;

const SOURCE_WIDTH: f32 = 1536.;
const SOURCE_HEIGHT: f32 = 512.;

// Aspect, left edge and visible height in the original Emerald Bamboo panorama.
const FRAMING: [(f32, f32, f32); 6] = [
    (9. / 16., 64., 512.),
    (4. / 3., 13., 510.),
    (16. / 10., 11., 510.),
    (16. / 9., 10., 504.),
    (21. / 9., 97., 510.),
    (3., 0., 512.),
];

pub(super) struct Patch {
    bounds: Rect,
    amplitude: f32,
    period: f64,
}

/// Coordinates and amplitude are in pixels of the original panorama.
pub(super) const fn patch(
    [left, top, right, bottom]: [u16; 4],
    amplitude: f32,
    period: f64,
) -> Patch {
    normalized_patch(
        [
            left as f32 / SOURCE_WIDTH,
            top as f32 / SOURCE_HEIGHT,
            right as f32 / SOURCE_WIDTH,
            bottom as f32 / SOURCE_HEIGHT,
        ],
        amplitude / SOURCE_WIDTH,
        period,
    )
}

pub(super) const fn normalized_patch(
    [left, top, right, bottom]: [f32; 4],
    amplitude: f32,
    period: f64,
) -> Patch {
    Patch {
        bounds: Rect::from_min_max(pos2(left, top), pos2(right, bottom)),
        amplitude,
        period,
    }
}

pub(super) fn crop(frame: Rect) -> Rect {
    if !frame.is_positive() {
        return Rect::from_min_max(pos2(0., 0.), pos2(1., 1.));
    }
    let aspect = frame.width() / frame.height();
    let mut left = 0.;
    let mut height = SOURCE_HEIGHT;
    // Interpolate the authored framing through intermediate window sizes.
    for pair in FRAMING.windows(2) {
        let [(a, x0, h0), (b, x1, h1)] = [pair[0], pair[1]];
        let t = ((aspect - a) / (b - a)).clamp(0., 1.);
        left = x0 + (x1 - x0) * t;
        height = h0 + (h1 - h0) * t;
        if aspect <= b {
            break;
        }
    }
    height = height.min(SOURCE_WIDTH / aspect);
    let width = (height * aspect).min(SOURCE_WIDTH);
    left = left.min(SOURCE_WIDTH - width);
    let top = (SOURCE_HEIGHT - height) * 0.5;
    Rect::from_min_size(
        pos2(left / SOURCE_WIDTH, top / SOURCE_HEIGHT),
        vec2(width / SOURCE_WIDTH, height / SOURCE_HEIGHT),
    )
}

pub(super) fn paint(scenery: Scenery, painter: &Painter, texture: TextureId, tint: Color32) {
    let ctx = painter.ctx();
    let time = ctx.input(|input| input.time.to_bits());
    let source = scenery
        .generated_source()
        .map_or(scenery.backdrop.0, |source| BACKDROPS.len() + source);
    let geometry = ctx.memory_mut(|memory| {
        memory
            .caches
            .cache::<FrameCache<Arc<Mesh>, PlantGeometry>>()
            .get((source, time))
    });
    let region = scenery.raster_variant().map(adaptive::Variant::source_rect);
    let mut mesh = (*geometry).clone();
    mesh.texture_id = texture;
    for vertex in &mut mesh.vertices {
        vertex.pos = scenery.point(vertex.pos);
        if let Some(region) = region {
            vertex.uv = ((vertex.uv - region.min) / region.size()).to_pos2();
        }
        vertex.color = tint;
    }
    painter.add(mesh);
}

#[derive(Default)]
struct PlantGeometry;

impl ComputerMut<(usize, u64), Arc<Mesh>> for PlantGeometry {
    fn compute(&mut self, (source, time): (usize, u64)) -> Arc<Mesh> {
        let plants = BACKDROPS.get(source).map_or_else(
            || generated_motion::SOURCES[source - BACKDROPS.len()].plants,
            |art| art.plants,
        );
        Arc::new(swaying_grid(plants, f64::from_bits(time)))
    }
}

// Store deformed positions in source coordinates so the photo and its silhouette
// share the same pose, including when several views of the scene have different crops.
fn swaying_grid(patches: &[Patch], time: f64) -> Mesh {
    let mut mesh = Mesh::default();
    let mut previous = 0.;
    for patch in patches {
        let bounds = patch.bounds;
        if previous < bounds.left() {
            add_strip(
                &mut mesh,
                &[previous, bounds.left()],
                &PANORAMA_ROWS,
                |_| 0.,
            );
        }
        let width = bounds.width();
        let height = bounds.height();
        let columns = [
            bounds.left(),
            bounds.left() + width * 0.25,
            bounds.center().x,
            bounds.right() - width * 0.25,
            bounds.right(),
        ];
        let [top, upper, lower, bottom] = PANORAMA_ROWS;
        let mut rows = [
            top,
            upper,
            lower,
            bottom,
            bounds.top(),
            bounds.top() + height * 0.18,
            bounds.top() + height * 0.36,
            bounds.top() + height * 0.57,
            bounds.bottom() - height * 0.20,
            bounds.bottom(),
        ];
        rows.sort_unstable_by(f32::total_cmp);
        let phase = TAU * (time.rem_euclid(patch.period) / patch.period) as f32
            + bounds.left() * 6.8
            + bounds.top() * 1.9;
        add_strip(&mut mesh, &columns, &rows, |uv| {
            let local = (uv - bounds.min) / bounds.size();
            let weight = smooth(local.x / 0.25)
                * smooth((1. - local.x) / 0.25)
                * smooth(local.y / 0.26)
                * smooth((1. - local.y) / 0.74);
            patch.amplitude * weight * (phase + local.x * 0.68 + local.y * 1.35).sin()
        });
        previous = bounds.right();
    }
    if previous < 1. {
        add_strip(&mut mesh, &[previous, 1.], &PANORAMA_ROWS, |_| 0.);
    }
    mesh
}

fn add_strip(mesh: &mut Mesh, columns: &[f32], rows: &[f32], bend: impl Fn(Pos2) -> f32) {
    let first = mesh.vertices.len() as u32;
    let stride = columns.len() as u32;
    for (row, &v) in rows.iter().enumerate() {
        for (column, &u) in columns.iter().enumerate() {
            let uv = pos2(u, v);
            mesh.vertices.push(Vertex {
                pos: pos2(u + bend(uv), v),
                uv,
                color: Color32::WHITE,
            });
            if row > 0 && column > 0 {
                let i = first + row as u32 * stride + column as u32;
                mesh.add_triangle(i - stride - 1, i - stride, i - 1);
                mesh.add_triangle(i - stride, i, i - 1);
            }
        }
    }
}

fn smooth(value: f32) -> f32 {
    let t = value.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
