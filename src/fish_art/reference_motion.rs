use super::{BroodAge, Pose, line_motion, line_skin};
use bevy_egui::egui::{Color32, Painter, Rect, Vec2, vec2};
use guppy_garden::{Sex, lineage::Appearance};

mod tracks;
use tracks::TRACKS;

fn landmarks(fish: usize, time: f32) -> [Vec2; 3] {
    let frame = (time * 8.).clamp(0., (TRACKS.len() - 1) as f32);
    let index = frame.floor() as usize;
    let t = frame.fract();
    std::array::from_fn(|joint| {
        let point = |index: usize| {
            let p = TRACKS[index.min(TRACKS.len() - 1)][fish];
            vec2(f32::from(p[2 * joint]), f32::from(p[2 * joint + 1]))
        };
        let a = point(index);
        let b = point(index + 1);
        let v0 = (b - point(index.saturating_sub(1))) * 0.5;
        let v1 = (point(index + 2) - a) * 0.5;
        a + (b - a) * (t * t * (3. - 2. * t)) + v0 * (t * (1. - t).powi(2))
            - v1 * (t * t * (1. - t))
    })
}

/// Image-plane landmarks come from the Short. Depth and the occluded fin
/// surfaces are reconstructed with the same articulated mesh as the free swimmers.
pub(crate) fn reference_swim(
    p: &Painter,
    rect: Rect,
    residents: &[(Sex, Appearance); 4],
    time: f32,
) {
    let scale = (rect.width() / 346.).min(rect.height() / 355.);
    let origin = rect.center() - vec2(160., 115.) * scale;
    for (i, &(sex, look)) in residents.iter().enumerate() {
        let [nose, stem, edge] = landmarks(i, time);
        let [old_nose, old_stem, _] = landmarks(i, time - 0.13);
        let length = [96., 86., 83., 84.][i];
        let sign = if i == 0 { -1. } else { 1. };
        let bearing = |axis: Vec2| sign * (axis.x / length).clamp(-1., 1.).acos();
        let axis = nose - stem;
        let yaw = bearing(axis);
        let turn = ((yaw - bearing(old_nose - old_stem)) / 0.13).clamp(-4., 4.);
        let effort = (0.07 + 0.045 * (nose - old_nose).length() + 0.13 * turn.abs()).min(0.90);
        let anchor = origin + nose * scale;
        let pose = Pose {
            center: origin + (nose + edge) * (0.5 * scale),
            size: scale * length * (28. * 0.81) / f32::from(look.body_length_mm),
            yaw,
            pitch: axis.y / length + 0.068 * yaw.sin(),
            beat: time * (8. + i as f32 * 0.71) + i as f32 * 1.7,
            fin_phase: time * (22. + i as f32 * 1.31) + i as f32,
            thrust: effort,
            turn_speed: turn,
            water_flow: 1.,
        };
        let small = pose.size * 2. * p.ctx().pixels_per_point() <= 300.;
        let texture = line_skin::texture_at_age(p.ctx(), sex, look, small, BroodAge::ADULT);
        line_motion::paint(
            p,
            &texture,
            sex,
            look,
            pose,
            line_motion::Presentation {
                elevation: None,
                reference_tail: Some((edge - nose) * scale),
                portrait: false,
                age: BroodAge::ADULT,
                underbelly: None,
                birth_vent: None,
                maternal_week: None,
                light: Color32::WHITE,
                effort: Some(effort),
                mouth_target: Some((anchor, 1.)),
                display: 0.,
            },
        );
    }
}
