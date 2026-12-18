//! Write the unprojected inspector mesh, one part at a time, for Blender.
use super::*;

pub(in crate::fish_art) fn write(dir: &std::path::Path, sex: Sex, look: Appearance) {
    let source = skin::reference(sex, false);
    let mut shape = Caudal::new(sex, look, source.height() as f32 / source.width() as f32);
    shape.volume = true;
    let pose = Pose::portrait(Pos2::ZERO, 1., 1., 0.);
    let length = 1. / (shape.body_station(sex, LIP) - shape.base);
    let fish = FishPose {
        pose: &pose,
        spine: Spine::new(&pose, 0., 0., 0.),
        length,
        phase: 0.,
        // Request both members of paired fins, without the side view's depth bias.
        turning: 1.,
        tail_fold: 1.,
        effort: 0.,
        display: 0.,
        light: Color32::WHITE,
        maternal_week: None,
        rotation: None,
        elevation: Some((0., 1.)),
        depth_order: true,
        reference_tail: None,
        neutral: false,
    };
    let mut bytes = Vec::new();
    let mut part = |name: &str, draw: &dyn Fn(&mut Mesh, &mut Vec<f32>)| {
        let mut mesh = Mesh::default();
        let mut depth = Vec::new();
        draw(&mut mesh, &mut depth);
        assert!(mesh.is_valid() && mesh.vertices.len() == depth.len());
        bytes.push(name.len() as u8);
        bytes.extend(name.as_bytes());
        bytes.extend((mesh.vertices.len() as u32).to_le_bytes());
        bytes.extend((mesh.indices.len() as u32).to_le_bytes());
        for (v, z) in mesh.vertices.iter().zip(depth) {
            for coord in [
                v.pos.x - (shape.base - 0.5) * length,
                -z,
                -v.pos.y,
                v.uv.x,
                1. - v.uv.y,
            ] {
                assert!(coord.is_finite());
                bytes.extend(coord.to_le_bytes());
            }
            bytes.extend(v.color.to_srgba_unmultiplied());
        }
        for i in mesh.indices {
            bytes.extend(i.to_le_bytes());
        }
    };
    part("Body", &|m, d| volume::full_model(m, d, &fish, &shape));
    part("Caudal", &|m, d| tail(m, d, &fish, sex, &shape));
    part("Dorsal", &|m, d| {
        dorsal(m, d, &fish, sex, &shape);
    });
    part("Anal", &|m, d| {
        assert!(traced::paint(m, d, &fish, &shape, 0, 0., 0.));
    });
    for (side, suffix) in [(1., "L"), (-1., "R")] {
        part(&format!("Pectoral.{suffix}"), &|m, d| {
            pectoral(m, d, &fish, sex, &shape, side)
        });
        part(&format!("Pelvic.{suffix}"), &|m, d| {
            pelvic_fin(m, d, &fish, &shape, sex, side)
        });
    }
    std::fs::write(dir.join(format!("studio-{sex:?}.mesh")), bytes).unwrap();
}
