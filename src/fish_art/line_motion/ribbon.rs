use super::*;

const STROKE: f32 = 0.13;
const SIDES: f32 = 0.16;
pub(super) const TIP_SWEEP: f32 = STROKE + SIDES;

// A narrow membrane with a bright supporting ray. MS34, MS43 and MS45 show
// the two tips moving separately below the belly as the fish turns.
pub(super) fn paint(
    mesh: &mut Mesh,
    depths: &mut Vec<f32>,
    fish: &FishPose<'_>,
    sex: Sex,
    shape: &Caudal,
    side: f32,
) {
    let look = shape.look;
    let growth = shape.age.fins();
    let [length, down] = look.lower_ribbon_pct;
    if length == 0 || growth == 0. {
        return;
    }
    let body = 1. - shape.base;
    let along = if sex == Sex::Dam { 0.46 } else { 0.48 };
    let src = tail_root(sex) + along * (1. - tail_root(sex));
    let (top, bottom) = motion::body_section(sex, src);
    let belly = bottom
        + maternity::offset(
            fish.maternal_week,
            src,
            bottom,
            (top + bottom) * 0.5,
            bottom,
        );
    let height = shape.body_y(
        Caudal::body_anchor(sex, top, bottom),
        belly - 0.010,
        shape.depth_scale(sex, src),
    );
    let base = shape.body_station(sex, src);
    let reach = body * f32::from(length) * 0.01 * growth;
    let tip_angle = (f32::from(down) / f32::from(length)).asin();
    let phase = fish.pose.fin_phase * 0.60 + side * 0.80;
    let first = mesh.vertices.len() as u32;
    const STEPS: u32 = 12;
    for step in 0..=STEPS {
        let t = step as f32 / STEPS as f32;
        let wave = (phase - 2.8 * t).sin();
        let angle = tip_angle + 0.67 * (1. - t) + STROKE * wave + side * SIDES * t;
        let (down, aft) = angle.sin_cos();
        let u = base - reach * t * aft;
        let y = height + reach * t * down;
        let z = side * (0.018 * body + reach * t * (0.11 + 0.13 * wave));
        let width = reach * (0.002 + 0.021 * (1. - t) + 0.007 * (std::f32::consts::PI * t).sin());
        let dorsal = look.dorsal.unwrap_or(look.fin);
        for (edge, opacity) in [(-1., 100), (0., 221), (1., 64)] {
            let shade = |i: usize, light: u8| {
                let base = f32::from(dorsal[i]);
                let glint = if edge == 0. { 0.62 } else { 0.32 };
                (egui::lerp(base..=223., glint) * f32::from(light) / 255.) as u8
            };
            let color = Color32::from_rgba_unmultiplied(
                shade(0, fish.light.r()),
                shade(1, fish.light.g()),
                shade(2, fish.light.b()),
                opacity,
            );
            let x = u + 0.28 * edge * width;
            let point = fish.spatial_point(
                x,
                y + edge * width,
                z + side * edge * width * 0.33,
                fish.spine.sample(x),
            );
            fish.vertex(mesh, depths, point, INNER_UV, color);
        }
        if step != 0 {
            let a = first + (step - 1) * 3;
            for across in [a, a + 1] {
                mesh.add_triangle(across, across + 3, across + 1);
                mesh.add_triangle(across + 1, across + 3, across + 4);
            }
        }
    }
}
