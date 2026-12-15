use super::{VisualMeasure, Appearance, Caudal, FishPose, Sex, Vec2, Vec3, fins, motion, smooth, tail_root, vec2};

pub(super) fn slack(fish: &FishPose<'_>, look: &Appearance) -> f32 {
    if fish.neutral {
        return 0.;
    }
    let quality = f32::from(look.tail_quality.min(100)) / 100.;
    let pliability = 1. - 0.52 * quality;
    fins::unsupported_web(fish.pose.water_flow, fish.display) * pliability
}

pub(super) fn dorsal_point(
    shape: &Caudal,
    sex: Sex,
    attached: Vec2,
    spread: Vec3,
    free: f32,
    slack: f32,
) -> Vec3 {
    if free == 0. || slack == 0. {
        return spread;
    }
    let relative_length = smooth(14., 54., f32::from(shape.look.dimension(VisualMeasure::DorsalLength)));
    let bend = slack * smooth(0., 0.75, free) * (0.65 + 0.35 * relative_length);
    let (sin, cos) = (-1.75 * bend).sin_cos();
    let ray = vec2(spread.x, spread.y) - attached;
    let u = attached.x + cos * ray.x - sin * ray.y;
    let y = attached.y + sin * ray.x + cos * ray.y;

    // The bent web settles along the back and hangs farther beyond the stem.
    // The rays also tip sideways out of the median plane.
    let root = tail_root(sex);
    let src = root + (u - shape.base) / shape.body_scale;
    let (top, bottom) = motion::body_section(sex, src);
    let depth = shape.depth_scale(sex, src);
    let back = shape.body_y(
        Caudal::body_anchor(sex, top, bottom),
        shape.shoulder_v(src, top, depth),
        depth,
    );
    let body = 1. - shape.base;
    let past_stem = 1. - smooth(-0.19, 0.02, (u - shape.base) / body);
    let rest = back + body * (0.24 * past_stem - 0.012);
    Vec3::new(
        u,
        y.min(rest.max(spread.y)),
        spread.z + 0.30 * ray.length() * bend,
    )
}

#[cfg(test)]
mod tests {
    use super::super::*;
    use guppy_garden::{
        breeding_room::Origin,
        lineage::{Genome, Strain},
    };

    fn membranes(
        sex: Sex,
        look: Appearance,
        water_flow: f32,
        display: f32,
    ) -> (Mesh, Mesh, DorsalRows) {
        let photo = skin::reference(sex, false);
        let shape = Caudal::new(sex, look, photo.height() as f32 / photo.width() as f32);
        let mut pose = Pose::portrait(Pos2::ZERO, 1., 1., 0.);
        pose.water_flow = water_flow;
        let fish = FishPose {
            pose: &pose,
            spine: Spine::new(&pose, 0., 0., 0.),
            length: 1.,
            phase: 0.,
            turning: 0.,
            tail_fold: 1.,
            effort: 0.32,
            display,
            light: Color32::WHITE,
            maternal_week: None,
            rotation: None,
            elevation: Some((0., 1.)),
            depth_order: false,
            reference_tail: None,
            neutral: false,
        };
        let mut dorsal_mesh = Mesh::default();
        let mut tail_mesh = Mesh::default();
        let rows = dorsal(&mut dorsal_mesh, &mut Vec::new(), &fish, sex, &shape);
        tail(&mut tail_mesh, &mut Vec::new(), &fish, sex, &shape);
        (dorsal_mesh, tail_mesh, rows)
    }

    #[test]
    fn the_photograph_sail_and_show_dorsals_all_lower_without_moving_their_insertions() {
        let cases = [
            (
                Sex::Sire,
                Genome::founder(Strain::YellowPearl, Sex::Sire).appearance(Sex::Sire),
            ),
            (
                Sex::Sire,
                Genome::founder(Strain::CobaltSail, Sex::Sire).appearance(Sex::Sire),
            ),
            (Sex::Dam, Origin::Form(TailForm::Fan).appearance(Sex::Dam)),
        ];
        for (sex, look) in cases {
            let (raised, _, rows) = membranes(sex, look, 1., 0.);
            let (rest, _, _) = membranes(sex, look, 0., 0.);
            let (courting, _, _) = membranes(sex, look, 0., 1.);
            let root = if rows.root_first { 0 } else { rows.nodes - 1 };
            for ((raised, rest), courting) in raised
                .vertices
                .chunks_exact(rows.nodes)
                .zip(rest.vertices.chunks_exact(rows.nodes))
                .zip(courting.vertices.chunks_exact(rows.nodes))
            {
                assert_eq!(rest[root].pos, raised[root].pos);
                assert_eq!(courting[root].pos, raised[root].pos);
            }
            let height = |mesh: &Mesh| {
                mesh.vertices
                    .chunks_exact(rows.nodes)
                    .flat_map(|ray| ray.iter().map(|vertex| ray[root].pos.y - vertex.pos.y))
                    .fold(0., f32::max)
            };
            assert!(
                height(&rest) < 0.82 * height(&raised),
                "{:?}: {} → {}",
                look.tail_form,
                height(&raised),
                height(&rest)
            );
            assert!(height(&courting) >= 0.995 * height(&raised));
        }
    }

    #[test]
    fn rigid_tail_rays_stay_closer_to_the_open_shape_in_still_water() {
        let sex = Sex::Sire;
        let stiff = Origin::Stock(Strain::YellowPearl).appearance(sex);
        let soft = Appearance {
            tail_quality: 25,
            ..stiff
        };
        let aperture = |look, flow| {
            let (_, mesh, _) = membranes(sex, look, flow, 0.);
            mesh.vertices.last().unwrap().pos.y - mesh.vertices[NODES.len() - 1].pos.y
        };
        let stiff_fraction = aperture(stiff, 0.) / aperture(stiff, 1.);
        let soft_fraction = aperture(soft, 0.) / aperture(soft, 1.);
        assert!(
            soft_fraction + 0.09 < stiff_fraction && stiff_fraction < 0.88,
            "soft rays retain {soft_fraction}, stiff rays retain {stiff_fraction}"
        );
    }
}
