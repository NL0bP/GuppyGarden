//! Inspect the geometry traced from the two side views with the
//! selected male's pigment atlas. This view never writes to the genome.
use super::*;
use crate::fish_art::{InspectionAngle, line_skin};

const COLUMNS: [usize; 7] = [49, 25, 17, 25, 25, 13, 13];
const NODES_PER_SHAPE: usize = 167 * 9;
const DATA: &[u8; 2 * NODES_PER_SHAPE * 12] =
    include_bytes!("../../../assets/guppy-outline-fins.bin");

fn fins_rest() -> &'static [Vec3] {
    static FIN: OnceLock<Vec<Vec3>> = OnceLock::new();
    FIN.get_or_init(|| {
        DATA.chunks_exact(12)
            .map(|p| {
                let f = |i| f32::from_le_bytes(p[i..i + 4].try_into().unwrap());
                Vec3::new(f(0), f(4), f(8))
            })
            .collect()
    })
}

pub(in crate::fish_art) fn inspect(
    painter: &Painter,
    mut look: Appearance,
    center: Pos2,
    angle: InspectionAngle,
    time: f32,
    form: Outline,
) {
    let sex = Sex::Sire;
    let texture = line_skin::texture_at_age(painter.ctx(), sex, look, false, BroodAge::ADULT);
    // Keep this fitting session independent of the fish's recorded measurements.
    look.tail_length = if form == Outline::Fan { 64 } else { 60 };
    let shape = Caudal::new(sex, look, 1. / texture.aspect_ratio());
    let rect = painter.clip_rect();
    let mut pose = Pose::portrait(center, rect.height(), 1., time * 0.6);
    pose.yaw = angle.yaw;
    let fish = FishPose {
        pose: &pose,
        spine: Spine::new(&pose, 0.07, 0.24, 0.),
        length: (rect.width() * 0.94).min(rect.height() * 1.61),
        phase: pose.beat,
        turning: 0.,
        tail_fold: 1.,
        effort: 0.25,
        display: 0.,
        light: Color32::WHITE,
        maternal_week: None,
        rotation: None,
        elevation: Some(angle.elevation.sin_cos()),
        depth_order: true,
        reference_tail: None,
        neutral: false,
    };
    let mut mesh = Mesh::with_texture(texture.id());
    let mut depths = Vec::new();
    volume::paint(&mut mesh, &mut depths, &fish, sex, &shape, Some(form));
    let length = shape.body_station(sex, LIP) - shape.base;
    let rays = source_rays(sex, false);
    let offset = usize::from(form == Outline::Delta) * NODES_PER_SHAPE;
    let mut nodes = fins_rest()[offset..offset + NODES_PER_SHAPE].iter();
    for (part, columns) in COLUMNS.into_iter().enumerate() {
        let first = mesh.vertices.len() as u32;
        for i in 0..columns {
            let q = i as f32 / (columns - 1) as f32;
            for j in 0..9 {
                let t = j as f32 / 8.;
                let p = *nodes.next().unwrap();
                let u = shape.base + p.x * length;
                let wave = if part == 0 {
                    0.051 * (pose.beat - 2.8 * t).sin()
                } else if part == 3 || part == 4 {
                    0.052 * (pose.fin_phase + part as f32).sin()
                } else {
                    0.012 * (pose.beat - t + q).sin()
                };
                let point = fish.spatial_point(
                    u,
                    -p.z * length,
                    (p.y + wave * t * t) * length,
                    fish.spine.sample(u),
                );
                let uv = match part {
                    0 => show_sail_uv(look, BroodAge::ADULT, false, q, t).unwrap_or_else(|| {
                        let map = rays[i];
                        let uv = map.start.lerp(map.end, t);
                        pos2((1. + uv.x) / ATLAS_WIDTH, uv.y / ATLAS_HEIGHT)
                    }),
                    1 => show_sail_uv(look, BroodAge::ADULT, true, q, t).unwrap_or_else(|| {
                        let src = 0.529 - 0.121 * q;
                        let v = egui::lerp((dorsal_base(sex, src) - 0.02)..=0.28, t);
                        pos2(src / ATLAS_WIDTH, (1. + v) / ATLAS_HEIGHT)
                    }),
                    2 => volume::anal_uv(t, q),
                    3 | 4 => pos2(
                        (0.795 + 0.160 * t) / ATLAS_WIDTH,
                        (0.012 + 0.122 * q) / ATLAS_HEIGHT,
                    ),
                    _ => pelvic::uv(pelvic::LINE_UV, q, t),
                };
                fish.vertex(&mut mesh, &mut depths, point, uv, Color32::WHITE);
                if i > 0 && j > 0 {
                    let b = first + i as u32 * 9 + j as u32;
                    mesh.add_triangle(b - 10, b - 1, b);
                    mesh.add_triangle(b - 10, b, b - 9);
                }
            }
        }
    }
    sort_mesh_by_depth(&mut mesh, &depths);
    let fit = inspector_fit_scale(&mesh, center, rect.width() * 0.5, rect.height() * 0.5);
    if fit < 1. {
        scale_mesh_around(&mut mesh, center, fit);
    }
    painter.add(egui::Shape::mesh(mesh));
}
