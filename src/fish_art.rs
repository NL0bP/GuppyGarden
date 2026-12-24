use bevy_egui::egui::{self, Color32, Painter, Pos2, TextureHandle};
use guppy_garden::{BodyColor, Fish, Sex};

mod brood_motion;
mod fins;
mod growth;
mod line_motion;
pub(crate) use line_motion::{FinSurface, body_landmarks, body_profile_curve, photo_overlay, contour_dimensions, fin_sockets, fin_landmarks};
mod line_skin;
pub(super) use line_skin::orange::DietPortraits;
#[cfg(test)]
mod line_tests;
#[cfg(test)]
pub(crate) use line_tests::audit::{studio_guides, studio_portrait};
mod motion;
mod pelvic;
pub(crate) mod ray_layout;
mod reference_motion;
pub(super) use reference_motion::reference_swim;
mod skin;
#[cfg(test)]
mod tests;

pub(crate) const AQUARIUM_GROUP_TRANSITION_SECONDS: f32 = 1.2;

pub use brood_motion::{
    Artemia, BroodRoute, BroodSkin, ParentAquarium, StockAquarium, brood_routes, brood_swim_at_age,
};
pub use growth::BroodAge;

fn smooth(low: f32, high: f32, x: f32) -> f32 {
    let t = ((x - low) / (high - low)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

fn tail_root(sex: Sex) -> f32 {
    match sex {
        Sex::Sire => 0.405,
        Sex::Dam => 0.203,
    }
}

fn fan(fish: &Fish, background: BodyColor) -> f32 {
    match background {
        BodyColor::Grey | BodyColor::Blond => 1.,
        _ if fish.genes.wide() => 1.08,
        _ => 0.62,
    }
}

struct Placement {
    mouth: Pos2,
    center: Pos2,
}

struct Pose {
    center: Pos2,
    size: f32,
    yaw: f32,
    pitch: f32,
    beat: f32,
    fin_phase: f32,
    turn_speed: f32,
    thrust: f32,
    /// Smoothed swimming speed relative to the route's cruise pace.
    water_flow: f32,
}

impl Pose {
    fn portrait(center: Pos2, size: f32, direction: f32, time: f32) -> Self {
        Self {
            center,
            size,
            yaw: direction.clamp(-1., 1.).acos(),
            pitch: (time * 0.9).sin() * 0.009,
            beat: time * 6.6 + 0.32 * (time * 1.3).sin(),
            fin_phase: time * 21. + 0.42 * (time * 2.6).sin(),
            turn_speed: 0.,
            thrust: 0.32,
            water_flow: 1.,
        }
    }
}

fn draw_fish(p: &Painter, fish: &Fish, background: BodyColor, pose: Pose, vent: Option<Pos2>) {
    let small = pose.size * 2. * p.ctx().pixels_per_point() <= 220.;
    let texture = skin::texture(p.ctx(), fish, background, small);
    motion::paint(
        p,
        texture.as_ref(),
        fish.sex,
        fan(fish, background),
        pose,
        vent,
        true,
    );
}

#[derive(Clone, Copy)]
pub(super) enum BirthMother {
    Line(guppy_garden::lineage::Appearance),
    Stock(Fish, BodyColor),
}

impl BirthMother {
    pub(super) fn paint(self, p: &Painter, vent: Pos2, size: f32, time: f32, remaining: f32) {
        let pose = Pose::portrait(vent - egui::vec2(0., size * 0.28), size, -1., time * 0.64);
        match self {
            Self::Line(look) => {
                draw_line(p, Sex::Dam, look, pose, LineView::Birth(vent, remaining * 4.));
            }
            Self::Stock(fish, color) => draw_fish(p, &fish, color, pose, Some(vent)),
        }
    }
}

pub fn line_portrait(
    p: &Painter,
    sex: Sex,
    look: guppy_garden::lineage::Appearance,
    center: Pos2,
    size: f32,
    time: f32,
) {
    facing_portrait(p, sex, look, center, size, time, 1.);
}

pub(super) fn pair_cards(
    ui: &mut egui::Ui,
    parents: [(&str, guppy_garden::lineage::Appearance); 2],
    portrait_height: f32,
    time: f32,
) {
    let card = |ui: &mut egui::Ui, sex: Sex| {
        let (name, look) = parents[sex.slot()];
        crate::appearance::card(ui).show(ui, |ui| {
            ui.take_available_width();
            ui.weak(sex.label());
            ui.label(crate::appearance::title(name, 15.));
            let view = egui::vec2(ui.available_width(), portrait_height);
            let (rect, _) = ui.allocate_exact_size(view, egui::Sense::hover());
            if ui.is_rect_visible(rect) {
                let painter = ui.painter_at(rect);
                crate::aquarium::preview_water(&painter, rect);
                line_portrait(
                    &painter, sex, look, rect.center(),
                    line_portrait_limit(sex, look, view * 0.86), time,
                );
            }
        });
    };
    if ui.available_width() >= 410. {
        ui.columns(2, |cols| {
            card(&mut cols[0], Sex::Dam);
            card(&mut cols[1], Sex::Sire);
        });
    } else {
        card(ui, Sex::Dam);
        card(ui, Sex::Sire);
    }
}

pub(super) fn facing_portrait(
    p: &Painter, sex: Sex, look: guppy_garden::lineage::Appearance,
    center: Pos2, size: f32, time: f32, direction: f32,
) {
    draw_line(p, sex, look, Pose::portrait(center, size, direction, time), LineView::Portrait);
}

pub(super) fn maternal_portrait(
    p: &Painter,
    look: guppy_garden::lineage::Appearance,
    center: Pos2,
    size: f32,
    time: f32,
    week: f32,
) {
    draw_line(p, Sex::Dam, look, Pose::portrait(center, size, 1., time), LineView::Maternity(week));
}

pub fn line_portrait_limit(
    sex: Sex,
    look: guppy_garden::lineage::Appearance,
    view: egui::Vec2,
) -> f32 {
    line_motion::portrait_limit(sex, look, view)
}

pub fn line_portrait_at_age(
    p: &Painter,
    sex: Sex,
    look: guppy_garden::lineage::Appearance,
    center: Pos2,
    size: f32,
    time: f32,
    age: BroodAge,
) {
    draw_line_at_age(p, sex, look, Pose::portrait(center, size, 1., time), LineView::Portrait, age);
}

#[derive(Clone, Copy, Default)]
pub(super) struct InspectionAngle {
    yaw: f32,
    elevation: f32,
}

impl InspectionAngle {
    pub(super) const LEFT: Self = Self { yaw: std::f32::consts::PI, elevation: 0. };
    pub(super) const FRONT: Self = Self { yaw: std::f32::consts::FRAC_PI_2, elevation: 0. };
    pub(super) const TOP: Self = Self { yaw: 0., elevation: std::f32::consts::FRAC_PI_2 };
    pub(super) const BOTTOM: Self = Self { yaw: 0., elevation: -std::f32::consts::FRAC_PI_2 };

    pub(super) fn turn_around(&mut self) {
        use std::f32::consts::{PI, TAU};
        self.yaw = (self.yaw + PI).rem_euclid(TAU);
    }

    pub(super) fn drag(&mut self, delta: egui::Vec2) {
        use std::f32::consts::{FRAC_PI_2, TAU};
        self.yaw = (self.yaw - delta.x * 0.012).rem_euclid(TAU);
        self.elevation = (self.elevation + delta.y * 0.012).clamp(-FRAC_PI_2, FRAC_PI_2);
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Outline {
    Fan,
    Delta,
}

pub(super) fn inspect_outline(
    painter: &Painter, look: guppy_garden::lineage::Appearance, center: Pos2,
    angle: InspectionAngle, time: f32, form: Outline,
) {
    line_motion::outline::inspect(painter, look, center, angle, time, form);
}

pub(super) fn inspect_line(
    p: &Painter,
    sex: Sex,
    look: guppy_garden::lineage::Appearance,
    center: Pos2,
    size: f32,
    age: BroodAge,
    angle: InspectionAngle,
    time: f32,
) {
    let mut pose = Pose::portrait(center, size, 1., time * 0.6);
    pose.yaw = angle.yaw;
    draw_line_at_age(p, sex, look, pose, LineView::Inspection(angle.elevation), age);
}

#[derive(Clone, Copy)]
pub(super) struct InspectionMeasurements {
    pub(super) look: guppy_garden::lineage::Appearance,
    /// Percent of standard body length. Positive values extend behind the peduncle.
    pub(super) dorsal_tip_pct: i16,
}

pub(super) fn inspection_measurements(
    sex: Sex, look: guppy_garden::lineage::Appearance, age: BroodAge,
) -> InspectionMeasurements {
    line_motion::measure_side(age.source_sex(sex), age.appearance(look), age)
}

pub fn underbelly(
    p: &Painter,
    sex: Sex,
    look: guppy_garden::lineage::Appearance,
    rect: egui::Rect,
    time: f32,
    age: BroodAge,
) {
    draw_line_at_age(
        p, sex, look, Pose::portrait(rect.center(), rect.width(), 1., time),
        LineView::Underbelly(rect), age,
    );
}

#[derive(Clone, Copy)]
enum LineView {
    Portrait,
    Inspection(f32),
    Underbelly(egui::Rect),
    Birth(Pos2, f32),
    Maternity(f32),
    Brood {
        depth: f32,
        dense: bool,
        effort: f32,
        mouth_target: Option<(Pos2, f32)>,
        display: f32,
    },
}

fn draw_line(
    p: &Painter,
    sex: Sex,
    look: guppy_garden::lineage::Appearance,
    pose: Pose,
    view: LineView,
) -> Option<Placement> {
    draw_line_at_age(p, sex, look, pose, view, BroodAge::ADULT)
}

fn draw_line_at_age(
    p: &Painter,
    sex: Sex,
    look: guppy_garden::lineage::Appearance,
    pose: Pose,
    view: LineView,
    age: BroodAge,
) -> Option<Placement> {
    if pose.size <= 0. {
        return None;
    }
    let sex = age.source_sex(sex);
    let small = matches!(view, LineView::Brood { dense: true, .. })
        || (!matches!(view, LineView::Underbelly(_)) && pose.size * 2. * p.ctx().pixels_per_point() <= 300.);
    let texture = if !small && age.is_adult() && matches!(view, LineView::Inspection(_)) {
        line_skin::portrait_texture(p.ctx(), sex, look)
    } else {
        line_skin::texture_at_age(p.ctx(), sex, look, small, age)
    };
    let (light, effort, mouth_target, display) = if let LineView::Brood {
        depth,
        effort,
        mouth_target,
        display,
        ..
    } = view
    {
        let shade = depth * depth;
        (
            Color32::from_rgb(
                (255. - 34. * shade) as u8,
                (255. - 21. * shade) as u8,
                (255. - 8. * shade) as u8,
            ),
            Some(effort),
            mouth_target,
            display,
        )
    } else {
        (Color32::WHITE, None, None, 0.)
    };
    Some(line_motion::paint(
        p,
        &texture,
        sex,
        age.appearance(look),
        pose,
        line_motion::Presentation {
            reference_tail: None,
            portrait: !matches!(view, LineView::Brood { .. }),
            elevation: if let LineView::Inspection(angle) = view { Some(angle) } else { None },
            age,
            underbelly: if let LineView::Underbelly(rect) = view { Some(rect) } else { None },
            maternal_week: match view {
                LineView::Maternity(week) | LineView::Birth(_, week) => Some(week),
                _ => None,
            },
            birth_vent: if let LineView::Birth(vent, _) = view {
                Some(vent)
            } else {
                None
            },
            light,
            effort,
            mouth_target,
            display,
        },
    ))
}

/// `size` is half the length of the whole fish in a broadside view.
pub fn portrait(
    p: &Painter,
    fish: &Fish,
    background: BodyColor,
    center: Pos2,
    size: f32,
    direction: f32,
    time: f32,
) {
    draw_fish(
        p,
        fish,
        background,
        Pose::portrait(center, size, direction, time),
        None,
    );
}

/// External reference photographs have the same right-facing side view as the breeding stock.
pub fn specimen(p: &Painter, texture: &TextureHandle, center: Pos2, size: f32, time: f32) {
    motion::paint(
        p,
        texture,
        Sex::Sire,
        1.,
        Pose::portrait(center, size, 1., time),
        None,
        false,
    );
}
