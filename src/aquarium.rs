use bevy_egui::egui::{
    Color32, ColorImage, Id, Mesh, Painter, Rect, TextureHandle, TextureOptions, epaint::Vertex,
    pos2, vec2,
};
use rand::Rng;
use std::f32::consts::TAU;

mod adaptive;
mod generated_motion;
mod plant_motion;
mod shelters;
#[cfg(all(test, not(target_arch = "wasm32")))]
pub(crate) use adaptive::hold_test_variant;
use plant_motion::{Patch, patch};
pub(super) use shelters::Scenery;

const PANORAMA_ROWS: [f32; 4] = [0., 0.16, 0.81, 1.];

pub(super) fn texture(
    painter: &Painter,
    name: &'static str,
    bytes: &'static [u8],
) -> TextureHandle {
    let ctx = painter.ctx();
    let key = Id::new(name);
    if let Some(texture) = ctx.data(|data| data.get_temp::<TextureHandle>(key)) {
        return texture;
    }
    let texture = load_texture(painter, name, bytes);
    ctx.data_mut(|data| data.insert_temp(key, texture.clone()));
    texture
}

fn load_texture(painter: &Painter, name: &str, bytes: &[u8]) -> TextureHandle {
    let photo = image::load_from_memory(bytes)
        .expect("bundled image")
        .into_rgba8();
    upload_texture(painter, name, &photo)
}

fn upload_texture(painter: &Painter, name: &str, photo: &image::RgbaImage) -> TextureHandle {
    let pixels = ColorImage::from_rgba_unmultiplied(
        [photo.width() as usize, photo.height() as usize],
        photo.as_raw(),
    );
    painter
        .ctx()
        .load_texture(name, pixels, TextureOptions::LINEAR)
}

fn cover_uv(frame: Rect, image_size: [usize; 2]) -> Rect {
    let ratio = (frame.width() / frame.height()) / (image_size[0] as f32 / image_size[1] as f32);
    let extent = vec2(ratio.min(1.), ratio.recip().min(1.));
    // Keep a strip of the planted left bank when a narrow parent tank crops
    // away the ends of the panorama.
    let left = ((1. - extent.x) * 0.5).min(0.035);
    Rect::from_min_size(pos2(left, (1. - extent.y) * 0.5), extent)
}

fn centered_cover_uv(frame: Rect, image_size: [usize; 2]) -> Rect {
    let ratio = (frame.width() / frame.height()) / (image_size[0] as f32 / image_size[1] as f32);
    let extent = vec2(ratio.min(1.), ratio.recip().min(1.));
    Rect::from_center_size(pos2(0.5, 0.5), extent)
}

fn aquarium_photo(painter: &Painter) -> TextureHandle {
    texture(
        painter,
        "planted-aquarium",
        include_bytes!("../assets/aquarium.png"),
    )
}

pub fn water(painter: &Painter, rect: Rect, time: f32) -> Scenery {
    let scenery = Scenery::planted(rect);
    scenery.paint(painter, aquarium_photo(painter).id(), Color32::WHITE);
    particles(painter, rect, time);
    scenery
}

pub(super) struct ToolbarSlide {
    shown_until: f32,
    last_frame: f32,
    progress: f32,
    pub(super) height: f32,
}

impl ToolbarSlide {
    pub(super) fn new(time: f32) -> Self {
        Self {
            shown_until: time + 2.5,
            last_frame: time,
            progress: 1.,
            height: 48.,
        }
    }

    pub(super) fn hidden(time: f32) -> Self {
        Self { shown_until: time, progress: 0., ..Self::new(time) }
    }

    pub(super) fn offset(
        &mut self,
        viewport: Rect,
        pointer: Option<bevy_egui::egui::Pos2>,
        editing: bool,
        time: f32,
    ) -> Option<f32> {
        let distance = self.height + 14.;
        let visible_height = (distance * self.progress).max(22.);
        let over_panel = pointer.is_some_and(|point| {
            viewport.contains(point) && point.y <= viewport.top() + visible_height
        });
        if over_panel || editing {
            self.shown_until = time + 1.65;
        }
        let elapsed = (time - self.last_frame).clamp(0., 0.1);
        self.last_frame = time;
        let direction = if time < self.shown_until { 1. } else { -1. };
        self.progress = (self.progress + direction * elapsed / 0.25).clamp(0., 1.);
        (self.progress > 0.).then(|| {
            let eased = self.progress * self.progress * (3. - 2. * self.progress);
            -distance * (1. - eased)
        })
    }
}

#[derive(Clone, Copy)]
pub(super) struct FeedingLevels {
    pub surface: f32,
    pub bottom: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Backdrop(usize);

struct BackdropArt {
    bytes: &'static [u8],
    surface: f32,
    gravel: f32,
    banks: [(f32, f32); 2],
    plants: &'static [Patch],
}

const fn art(
    bytes: &'static [u8],
    surface: f32,
    gravel: f32,
    banks: [(f32, f32); 2],
    plants: &'static [Patch],
) -> BackdropArt {
    BackdropArt {
        bytes,
        surface,
        gravel,
        banks,
        plants,
    }
}

const BACKDROPS: [BackdropArt; adaptive::PANORAMAS.len()] = [
    art(
        include_bytes!("../assets/aquarium.png"),
        0.075,
        0.972,
        [(0.049, 0.69), (0.963, 0.74)],
        &[
            patch([0, 56, 332, 390], 2.5, 6.7),
            patch([1272, 56, 1536, 403], 2.05, 8.0),
        ],
    ),
    art(
        include_bytes!("../assets/aquariums/mossy-roots.jpg"),
        0.060,
        0.950,
        [(0.105, 0.80), (0.925, 0.78)],
        &[
            patch([172, 139, 282, 205], 1.75, 7.4),
            patch([1215, 60, 1410, 150], 1.85, 8.6),
        ],
    ),
    art(
        include_bytes!("../assets/aquariums/basalt-canyon.jpg"),
        0.047,
        0.950,
        [(0.104, 0.72), (0.916, 0.74)],
        &[
            patch([0, 38, 144, 149], 2.05, 6.3),
            patch([276, 358, 375, 448], 1.65, 7.8),
            patch([1440, 44, 1536, 166], 1.95, 8.5),
        ],
    ),
    art(
        include_bytes!("../assets/aquariums/jungle-ferns.jpg"),
        0.054,
        0.928,
        [(0.112, 0.78), (0.908, 0.73)],
        &[
            patch([38, 52, 217, 223], 2.3, 7.1),
            patch([1298, 49, 1520, 223], 2.45, 8.7),
        ],
    ),
    art(
        include_bytes!("../assets/aquariums/amber-blackwater.jpg"),
        0.069,
        0.938,
        [(0.073, 0.76), (0.888, 0.46)],
        &[
            patch([34, 103, 298, 263], 2.2, 7.9),
            patch([1410, 51, 1536, 136], 1.75, 9.2),
        ],
    ),
    art(
        include_bytes!("../assets/aquariums/white-sand.jpg"),
        0.062,
        0.948,
        [(0.087, 0.74), (0.946, 0.81)],
        &[
            patch([7, 42, 172, 140], 1.85, 6.1),
            patch([226, 324, 372, 448], 2.15, 7.4),
            patch([1288, 51, 1536, 278], 2.05, 8.1),
        ],
    ),
    art(
        include_bytes!("../assets/aquariums/riverbank.jpg"),
        0.055,
        0.943,
        [(0.083, 0.77), (0.926, 0.81)],
        &[
            patch([14, 48, 337, 232], 2.7, 6.0),
            patch([1266, 51, 1536, 212], 2.35, 7.7),
        ],
    ),
    art(
        include_bytes!("../assets/aquariums/red-stems.jpg"),
        0.048,
        0.941,
        [(0.126, 0.72), (0.925, 0.73)],
        &[
            patch([20, 42, 271, 151], 2.15, 7.2),
            patch([1256, 49, 1525, 201], 2.45, 8.4),
        ],
    ),
    art(
        include_bytes!("../assets/aquariums/forest-pool.jpg"),
        0.055,
        0.945,
        [(0.092, 0.75), (0.930, 0.72)],
        &[
            patch([203, 60, 376, 175], 1.75, 8.4),
            patch([1315, 123, 1528, 271], 2.4, 9.4),
        ],
    ),
    art(
        include_bytes!("../assets/aquariums/moonlit-slate.jpg"),
        0.059,
        0.944,
        [(0.075, 0.73), (0.915, 0.80)],
        &[
            patch([98, 46, 319, 143], 1.95, 8.2),
            patch([1132, 195, 1341, 383], 2.18, 9.2),
        ],
    ),
    art(
        include_bytes!("../assets/aquariums/limestone-spring.jpg"),
        0.068,
        0.944,
        [(0.090, 0.76), (0.921, 0.79)],
        &[
            patch([142, 51, 289, 228], 2.35, 6.8),
            patch([1232, 51, 1517, 183], 2.28, 8.0),
        ],
    ),
    art(
        include_bytes!("../assets/aquariums/autumn-bank.jpg"),
        0.057,
        0.925,
        [(0.080, 0.73), (0.926, 0.71)],
        &[
            patch([238, 133, 447, 313], 2.32, 8.1),
            patch([1191, 87, 1424, 222], 2.25, 9.1),
        ],
    ),
    art(
        include_bytes!("../assets/aquariums/blue-grotto.jpg"),
        0.068,
        0.943,
        [(0.091, 0.76), (0.921, 0.76)],
        &[
            patch([0, 65, 83, 173], 1.65, 7.2),
            patch([166, 146, 271, 278], 2.3, 8.1),
            patch([1188, 236, 1268, 363], 2.1, 9.0),
        ],
    ),
    art(
        include_bytes!("../assets/aquariums/emerald-bamboo.jpg"),
        0.065,
        0.934,
        [(0.071, 0.71), (0.945, 0.74)],
        &[
            patch([0, 36, 430, 317], 3.0, 6.4),
            patch([1075, 36, 1536, 256], 2.45, 8.1),
        ],
    ),
    art(
        include_bytes!("../assets/aquariums/pink-stone.jpg"),
        0.052,
        0.930,
        [(0.081, 0.59), (0.916, 0.71)],
        &[
            patch([6, 43, 273, 163], 2.3, 7.1),
            patch([1139, 197, 1290, 351], 2.18, 8.2),
            patch([1325, 49, 1536, 164], 1.95, 7.8),
        ],
    ),
    art(
        include_bytes!("../assets/aquariums/cloudy-highland.jpg"),
        0.066,
        0.951,
        [(0.088, 0.72), (0.926, 0.73)],
        &[
            patch([266, 212, 383, 274], 1.55, 7.5),
            patch([1147, 263, 1291, 371], 2.2, 8.5),
        ],
    ),
    art(
        include_bytes!("../assets/aquariums/tropical-lagoon.jpg"),
        0.070,
        0.950,
        [(0.078, 0.73), (0.930, 0.73)],
        &[
            patch([102, 101, 365, 254], 2.55, 6.4),
            patch([1237, 91, 1526, 316], 2.45, 8.1),
        ],
    ),
];

impl Backdrop {
    pub(super) const FIRST: Self = Self(0);
    const EMERALD_BAMBOO: Self = Self(13);
    pub(super) const COUNT: usize = BACKDROPS.len() + adaptive::NEW_SCENES.len();

    fn is_panorama(self) -> bool {
        self.0 < BACKDROPS.len()
    }

    fn bundled_photo(self) -> &'static [u8] {
        if self.is_panorama() {
            BACKDROPS[self.0].bytes
        } else {
            adaptive::NEW_SCENES[self.0 - BACKDROPS.len()].1
        }
    }

    pub(super) fn next(self) -> Self {
        Self((self.0 + 1) % Self::COUNT)
    }

    pub(super) fn number(self) -> usize {
        self.0 + 1
    }

    pub(super) fn picker(&mut self, ui: &mut bevy_egui::egui::Ui) -> bool {
        let previous = self.0;
        crate::navigation::picker(ui, "aquarium-backdrop", &mut self.0, Self::COUNT, |index| {
            guppy_garden::localized_format!("Фон №{}", "Background #{}", index + 1)
        });
        self.0 != previous
    }

    pub(super) fn choose(previous: Option<Self>, rng: &mut impl Rng) -> Self {
        let index = rng.random_range(0..Self::COUNT - usize::from(previous.is_some()));
        Self(index + usize::from(previous.is_some_and(|previous| index >= previous.0)))
    }

    fn texture(self, painter: &Painter) -> TextureHandle {
        if self.0 == 0 {
            return aquarium_photo(painter);
        }
        let ctx = painter.ctx();
        let key = Id::new("active-fullscreen-backdrop");
        if let Some((_, texture)) = ctx
            .data(|data| data.get_temp::<(Self, TextureHandle)>(key))
            .filter(|(backdrop, _)| *backdrop == self)
        {
            return texture;
        }
        let texture = load_texture(painter, "fullscreen aquarium", self.bundled_photo());
        ctx.data_mut(|data| data.insert_temp(key, (self, texture.clone())));
        texture
    }
}

pub(super) struct BackdropTransition {
    current: Backdrop,
    visible: Backdrop,
    requested: Option<Backdrop>,
    phase: Option<BackdropPhase>,
}

#[derive(Clone, Copy)]
enum BackdropPhase {
    FadeOut { started_at: f32 },
    FadeIn { started_at: f32 },
}

impl BackdropTransition {
    pub(super) fn new(current: Backdrop) -> Self {
        Self { current, visible: current, requested: None, phase: None }
    }

    pub(super) fn current(&self) -> Backdrop {
        self.current
    }

    pub(super) fn visible(&self) -> Backdrop {
        self.visible
    }

    pub(super) fn dim(&self, time: f32) -> f32 {
        const FADE_SECONDS: f32 = 0.35;
        let Some(phase) = &self.phase else {
            return 0.;
        };
        match phase {
            BackdropPhase::FadeOut { started_at } => ((time - started_at) / FADE_SECONDS).clamp(0., 1.),
            BackdropPhase::FadeIn { started_at } => (1. - (time - started_at) / FADE_SECONDS).clamp(0., 1.),
        }
    }

    pub(super) fn request(&mut self, backdrop: Backdrop) {
        self.requested = (backdrop != self.current).then_some(backdrop);
    }

    pub(super) fn cancel(&mut self) {
        self.requested = None;
    }

    pub(super) fn picker(&mut self, ui: &mut bevy_egui::egui::Ui) -> bool {
        let mut selected = self.requested.unwrap_or(self.current);
        if !selected.picker(ui) {
            return false;
        }
        self.request(selected);
        true
    }

    pub(super) fn advance(
        &mut self,
        time: f32,
        automatic_at: Option<f32>,
        prepare: impl FnOnce(Backdrop) -> bool,
    ) -> bool {
        const PRELOAD_SECONDS: f32 = 3.0;
        const FADE_SECONDS: f32 = 0.35;

        let transition_active = match self.phase {
            Some(BackdropPhase::FadeOut { started_at }) if time >= started_at + FADE_SECONDS => {
                self.visible = self.current;
                self.phase = Some(BackdropPhase::FadeIn { started_at: started_at + FADE_SECONDS });
                true
            }
            Some(BackdropPhase::FadeOut { .. }) => true,
            Some(BackdropPhase::FadeIn { started_at }) if time < started_at + FADE_SECONDS => true,
            Some(BackdropPhase::FadeIn { .. }) => {
                self.phase = None;
                false
            }
            None => false,
        };

        let target = self.requested.map(|backdrop| (backdrop, time)).or_else(|| {
            automatic_at
                .filter(|&switch_at| time + PRELOAD_SECONDS >= switch_at)
                .map(|switch_at| (self.current.next(), switch_at))
        });
        let Some((backdrop, switch_at)) = target else {
            return false;
        };
        if backdrop == self.current {
            return false;
        }
        let prepared = prepare(backdrop);
        if transition_active || !prepared || time < switch_at {
            return false;
        }
        self.current = backdrop;
        self.requested = None;
        self.phase = Some(BackdropPhase::FadeOut { started_at: time });
        true
    }
}

pub fn full_water(painter: &Painter, rect: Rect, time: f32, backdrop: Backdrop) -> (FeedingLevels, Scenery) {
    let variant = adaptive::Variant::select(backdrop, rect, painter.ctx().pixels_per_point());
    let (scenery, photo) = match variant.and_then(|variant| {
        adaptive::photo(painter, variant).map(|photo| (variant, photo))
    }) {
        Some((variant, photo)) => (Scenery::adapted(rect, backdrop, variant), photo.texture),
        None => (Scenery::full(rect, backdrop), backdrop.texture(painter)),
    };
    scenery.paint(painter, photo.id(), Color32::WHITE);
    particles(painter, rect, time);
    let (surface, gravel) = scenery.feeding_lines();
    let levels = FeedingLevels {
        surface: scenery.point(pos2(0.5, surface)).y.max(rect.top()),
        bottom: scenery.point(pos2(0.5, gravel)).y.min(rect.bottom()),
    };
    (levels, scenery)
}

pub(super) fn prepare_background(painter: &Painter, rect: Rect, backdrop: Backdrop) -> bool {
    match adaptive::Variant::select(backdrop, rect, painter.ctx().pixels_per_point()) {
        Some(variant) => adaptive::prepare(painter, variant),
        None => true,
    }
}

pub fn preview_water(painter: &Painter, rect: Rect) {
    let mut mesh = Mesh::default();
    let (top, bottom) = if painter.ctx().style().visuals.dark_mode {
        (Color32::from_rgb(42, 50, 57), Color32::from_rgb(15, 23, 29))
    } else {
        (Color32::from_rgb(202, 217, 219), Color32::from_rgb(139, 165, 171))
    };
    mesh.colored_vertex(rect.left_top(), top);
    mesh.colored_vertex(rect.right_top(), top);
    mesh.colored_vertex(rect.left_bottom(), bottom);
    mesh.colored_vertex(rect.right_bottom(), bottom);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(1, 3, 2);
    painter.add(mesh);
}

// A plain observation tank keeps delicate fin rays visible in close-up.
pub fn observation_water(painter: &Painter, rect: Rect, time: f32) {
    let mut mesh = Mesh::default();
    let tones = [
        [(50, 103, 120), (63, 127, 146), (41, 94, 114)],
        [(43, 91, 109), (66, 128, 146), (36, 81, 99)],
        [(29, 62, 78), (40, 84, 100), (24, 54, 70)],
    ];
    for (row, colors) in tones.into_iter().enumerate() {
        for (col, (r, g, b)) in colors.into_iter().enumerate() {
            mesh.colored_vertex(
                rect.min
                    + vec2(
                        rect.width() * col as f32 * 0.5,
                        rect.height() * row as f32 * 0.5,
                    ),
                Color32::from_rgb(r, g, b),
            );
        }
    }
    for start in [0, 1, 3, 4] {
        mesh.add_triangle(start, start + 1, start + 3);
        mesh.add_triangle(start + 1, start + 4, start + 3);
    }
    painter.add(mesh);
    particles(painter, rect, time);
}

fn particles(painter: &Painter, rect: Rect, time: f32) {
    for i in 0..21 {
        let seed = (i * 71 % 47) as f32 / 47.;
        let y = (seed - time * (0.003 + 0.008 * seed)).rem_euclid(1.);
        let x = (i as f32 * 0.618_034 + 0.009 * (time * 0.35 + seed * TAU).sin()).rem_euclid(1.);
        painter.circle_filled(
            rect.min + vec2(x * rect.width(), y * rect.height()),
            0.55 + 0.7 * seed,
            Color32::from_white_alpha(26),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_preloaded_backdrop_respects_a_new_automatic_deadline() {
        let mut transition = BackdropTransition::new(Backdrop::FIRST);
        let next = Backdrop::FIRST.next();
        let mut prepared = None;
        assert!(!transition.advance(7., Some(10.), |backdrop| {
            prepared = Some(backdrop);
            true
        }));
        assert_eq!(prepared, Some(next));

        assert!(!transition.advance(10., Some(20.), |_| true));
        assert_eq!(transition.current(), Backdrop::FIRST);
        assert!(transition.advance(20., Some(20.), |backdrop| backdrop == next));
        assert_eq!(transition.current(), next);
    }

    #[test]
    fn screensavers_include_all_thirty_seven_scenes() {
        let mut scene = Backdrop::FIRST;
        for expected in 1..=37 {
            assert_eq!(scene.number(), expected);
            scene = scene.next();
        }
        assert_eq!(scene, Backdrop::FIRST);
    }

    #[test]
    fn narrow_parent_tanks_keep_a_real_planted_bank_in_view() {
        let frame = Rect::from_min_size(pos2(12., 70.), vec2(320., 175.));
        let crop = cover_uv(frame, [1536, 512]);
        assert!(
            crop.contains(pos2(0.080, 0.70)) || crop.contains(pos2(0.935, 0.70)),
            "both planted banks were cropped out: {crop:?}"
        );
    }

    #[test]
    fn photograph_is_cropped_without_stretching_or_sampling_outside_its_edges() {
        for (w, h) in [(320., 680.), (1080., 200.), (900., 300.)] {
            let uv = cover_uv(Rect::from_min_size(pos2(0., 0.), vec2(w, h)), [1536, 512]);
            assert!(uv.min.x >= 0. && uv.min.y >= 0. && uv.max.x <= 1. && uv.max.y <= 1.);
            assert!((uv.width() * 1536. / (uv.height() * 512.) - w / h).abs() < 1e-4);
        }
    }

    #[test]
    fn every_backdrop_can_be_selected_without_repeating_the_previous_one() {
        use rand::{SeedableRng, rngs::StdRng};
        let mut rng = StdRng::seed_from_u64(10308);
        let mut seen = [false; Backdrop::COUNT];
        let mut previous = None;
        for _ in 0..350 {
            let next = Backdrop::choose(previous, &mut rng);
            assert_ne!(previous, Some(next));
            seen[next.0] = true;
            previous = Some(next);
        }
        assert!(seen.into_iter().all(|selected| selected));
    }

    #[test]
    fn all_panoramas_decode_and_put_the_crumbs_in_the_unstretched_edge_bands() {
        for (i, art) in BACKDROPS.iter().enumerate() {
            let image =
                image::load_from_memory(art.bytes).unwrap_or_else(|e| panic!("backdrop {i}: {e}"));
            assert!((2.95..3.05).contains(&(image.width() as f32 / image.height() as f32)));
            assert!((0.02..0.16).contains(&art.surface));
            assert!((0.90..0.99).contains(&art.gravel));
        }
    }
}
