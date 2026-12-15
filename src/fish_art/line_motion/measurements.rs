use super::{super::InspectionMeasurements, *};

/// Measure the same contour the game paints with the body broadside and the
/// fins fully spread. The scale is the distance from the mouth to the joint.
pub(in crate::fish_art) fn measure_side(
    sex: Sex,
    mut look: Appearance,
    age: BroodAge,
) -> InspectionMeasurements {
    let photo = skin::reference(sex, false);
    let mut shape = Caudal::new(sex, look, photo.height() as f32 / photo.width() as f32);
    shape.age = age;
    let pose = Pose::portrait(Pos2::ZERO, 1., 1., 0.);
    let fish = FishPose {
        pose: &pose,
        spine: Spine::new(&pose, 0., 0., 0.),
        length: 1.,
        phase: 0.,
        turning: 0.,
        tail_fold: 1.,
        effort: 0.,
        display: 0.,
        light: Color32::WHITE,
        maternal_week: None,
        rotation: None,
        elevation: Some((0., 1.)),
        depth_order: false,
        reference_tail: None,
        neutral: true,
    };

    let mut mesh = Mesh::default();
    let mut depths = Vec::new();
    tail(&mut mesh, &mut depths, &fish, sex, &shape);
    let count = mesh.vertices.len() / NODES.len();
    let joint = if look.fin_contours[4].is_some() {
        let root = shape.caudal_axis(sex).0;
        fish.project(root.x,root.y,0.,fish.spine.sample(root.x))
    } else {
        mesh.vertices[count / 2 * NODES.len()].pos
    };
    let aft = joint - fish.mouth(sex, &shape);
    let down = vec2(aft.y, -aft.x);
    let length2 = aft.length_sq();
    let along = |p: Pos2| (p - joint).dot(aft) / length2;
    let percent = |value: f32| (value * 100.).round() as u16;
    let rays = mesh.vertices.chunks_exact(NODES.len());
    let mut tips = rays.clone().map(|ray| ray.last().unwrap().pos);
    let max_reach = if look.fin_contours[4].is_some() {
        mesh.vertices.iter().map(|v|along(v.pos)).fold(0., f32::max)
    } else {
        tips.clone().map(along).fold(0., f32::max)
    };
    look.set_dimension(VisualMeasure::TailLength, percent(max_reach));
    let [upper, lower] = [tips.next().unwrap(), tips.next_back().unwrap()].map(|p| p - joint);
    let cosine = upper.dot(lower) / (upper.length() * lower.length());
    if look.fin_contours[4].is_none() {
        look.tail_angle = cosine.clamp(-1., 1.).acos().to_degrees().round() as u8;
    }

    mesh.vertices.clear();
    mesh.indices.clear();
    body(&mut mesh, &mut depths, &fish, sex, &shape);
    look.set_dimension(VisualMeasure::BodyDepth, percent(body_depth(sex, &mesh, down) / length2));
    mesh.vertices.clear();
    mesh.indices.clear();
    let rows = dorsal(&mut mesh, &mut depths, &fish, sex, &shape);
    let (mut front, mut back, mut height) = (f32::INFINITY, f32::NEG_INFINITY, 0_f32);
    for ray in mesh.vertices.chunks_exact(rows.nodes) {
        let (root, tip) = if rows.root_first {
            (ray[0].pos, Some(ray[rows.nodes - 1].pos))
        } else {
            (ray[rows.nodes - 1].pos, photographed_dorsal_tip(sex, ray))
        };
        if let Some(tip) = tip {
            front = front.min(along(root)).min(along(tip));
            back = back.max(along(root)).max(along(tip));
            height = height.max((root - tip).dot(down) / length2);
        }
    }
    if look.fin_contours[3].is_some() {
        front = mesh.vertices.iter().map(|v| along(v.pos)).fold(f32::INFINITY, f32::min);
        back = mesh.vertices.iter().map(|v| along(v.pos)).fold(f32::NEG_INFINITY, f32::max);
        let bounds = mesh.vertices.iter().map(|v| (v.pos-joint).dot(down)/length2)
            .fold((f32::INFINITY,f32::NEG_INFINITY), |(lo,hi),y|(lo.min(y),hi.max(y)));
        height = bounds.1-bounds.0;
    }
    look.set_dimension(VisualMeasure::DorsalLength, percent(back - front));
    look.set_dimension(VisualMeasure::DorsalHeight, percent(height));
    let dorsal_tip_pct = if back.is_finite() {
        (100. * back).round() as i16
    } else {
        0
    };
    InspectionMeasurements {
        look,
        dorsal_tip_pct,
    }
}

fn body_depth(sex: Sex, mesh: &Mesh, down: Vec2) -> f32 {
    // Sample the back and belly rows of the body grid, above the anal fin.
    let root = tail_root(sex);
    STATIONS
        .iter()
        .copied()
        .filter(|&src| src >= root)
        .filter_map(|src| {
            let (top, bottom) = motion::body_section(sex, src);
            let point = |v| {
                let uv = pos2(src / ATLAS_WIDTH, v / ATLAS_HEIGHT);
                mesh.vertices.iter().find(|p| p.uv == uv).map(|p| p.pos)
            };
            Some((point(bottom)? - point(top)?).dot(down))
        })
        .fold(0., f32::max)
}

fn photographed_dorsal_tip(sex: Sex, ray: &[Vertex]) -> Option<Pos2> {
    // The ordinary dorsal grid samples past the edge of the photographed fin.
    // Find the last textured point on each ray using the same source alpha.
    let u = ray[0].uv.x * ATLAS_WIDTH;
    let range = if sex == Sex::Sire {
        0.307..=0.674
    } else {
        0.307..=0.497
    };
    if !range.contains(&u) {
        return None;
    }
    let photo = skin::reference(sex, false);
    let x = (u * photo.width() as f32) as u32;
    let base = dorsal_base(sex, u);
    let bottom = (base * photo.height() as f32) as u32;
    let y = (0..bottom).find(|&y| photo.get_pixel(x, y).0[3] >= 100)?;
    let uv_y = (1. + y as f32 / photo.height() as f32) / ATLAS_HEIGHT;
    ray.windows(2).find_map(|pair| {
        let a = pair[0];
        let b = pair[1];
        (a.uv.y..=b.uv.y)
            .contains(&uv_y)
            .then(|| a.pos.lerp(b.pos, (uv_y - a.uv.y) / (b.uv.y - a.uv.y)))
    })
}
