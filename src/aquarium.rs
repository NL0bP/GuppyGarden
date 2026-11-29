use bevy_egui::egui::{
    Color32, ColorImage, Id, Mesh, Painter, Rect, TextureHandle, TextureOptions, epaint::Vertex,
    pos2, vec2,
};
use rand::Rng;
use std::f32::consts::TAU;

mod shelters;
pub(super) use shelters::Scenery;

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
}

const fn art(
    bytes: &'static [u8],
    surface: f32,
    gravel: f32,
    banks: [(f32, f32); 2],
) -> BackdropArt {
    BackdropArt {
        bytes,
        surface,
        gravel,
        banks,
    }
}

const BACKDROPS: [BackdropArt; 17] = [
    art(
        include_bytes!("../assets/aquarium.png"),
        0.075,
        0.972,
        [(0.049, 0.69), (0.963, 0.74)],
    ),
    art(
        include_bytes!("../assets/aquariums/mossy-roots.jpg"),
        0.060,
        0.950,
        [(0.105, 0.80), (0.925, 0.78)],
    ),
    art(
        include_bytes!("../assets/aquariums/basalt-canyon.jpg"),
        0.047,
        0.950,
        [(0.104, 0.72), (0.916, 0.74)],
    ),
    art(
        include_bytes!("../assets/aquariums/jungle-ferns.jpg"),
        0.054,
        0.928,
        [(0.112, 0.78), (0.908, 0.73)],
    ),
    art(
        include_bytes!("../assets/aquariums/amber-blackwater.jpg"),
        0.069,
        0.938,
        [(0.073, 0.76), (0.888, 0.46)],
    ),
    art(
        include_bytes!("../assets/aquariums/white-sand.jpg"),
        0.062,
        0.948,
        [(0.087, 0.74), (0.946, 0.81)],
    ),
    art(
        include_bytes!("../assets/aquariums/riverbank.jpg"),
        0.055,
        0.943,
        [(0.083, 0.77), (0.926, 0.81)],
    ),
    art(
        include_bytes!("../assets/aquariums/red-stems.jpg"),
        0.048,
        0.941,
        [(0.126, 0.72), (0.925, 0.73)],
    ),
    art(
        include_bytes!("../assets/aquariums/forest-pool.jpg"),
        0.055,
        0.945,
        [(0.092, 0.75), (0.930, 0.72)],
    ),
    art(
        include_bytes!("../assets/aquariums/moonlit-slate.jpg"),
        0.059,
        0.944,
        [(0.075, 0.73), (0.915, 0.80)],
    ),
    art(
        include_bytes!("../assets/aquariums/limestone-spring.jpg"),
        0.068,
        0.944,
        [(0.090, 0.76), (0.921, 0.79)],
    ),
    art(
        include_bytes!("../assets/aquariums/autumn-bank.jpg"),
        0.057,
        0.925,
        [(0.080, 0.73), (0.926, 0.71)],
    ),
    art(
        include_bytes!("../assets/aquariums/blue-grotto.jpg"),
        0.068,
        0.943,
        [(0.091, 0.76), (0.921, 0.76)],
    ),
    art(
        include_bytes!("../assets/aquariums/emerald-bamboo.jpg"),
        0.065,
        0.934,
        [(0.071, 0.71), (0.945, 0.74)],
    ),
    art(
        include_bytes!("../assets/aquariums/pink-stone.jpg"),
        0.052,
        0.930,
        [(0.081, 0.59), (0.916, 0.71)],
    ),
    art(
        include_bytes!("../assets/aquariums/cloudy-highland.jpg"),
        0.066,
        0.951,
        [(0.088, 0.72), (0.926, 0.73)],
    ),
    art(
        include_bytes!("../assets/aquariums/tropical-lagoon.jpg"),
        0.070,
        0.950,
        [(0.078, 0.73), (0.930, 0.73)],
    ),
];

impl Backdrop {
    pub(super) const FIRST: Self = Self(0);
    pub(super) const COUNT: usize = BACKDROPS.len();

    pub(super) fn next(self) -> Self {
        Self((self.0 + 1) % Self::COUNT)
    }

    pub(super) fn number(self) -> usize {
        self.0 + 1
    }

    pub(super) fn choose(previous: Option<Self>, rng: &mut impl Rng) -> Self {
        let index = rng.random_range(0..BACKDROPS.len() - usize::from(previous.is_some()));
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
        let texture = load_texture(painter, "fullscreen aquarium", BACKDROPS[self.0].bytes);
        ctx.data_mut(|data| data.insert_temp(key, (self, texture.clone())));
        texture
    }
}

pub fn full_water(painter: &Painter, rect: Rect, time: f32, backdrop: Backdrop) -> FeedingLevels {
    let scenery = Scenery::full(rect, backdrop);
    let art = &BACKDROPS[backdrop.0];
    scenery.paint(painter, backdrop.texture(painter).id(), Color32::WHITE);
    particles(painter, rect, time);
    FeedingLevels {
        surface: scenery.point(pos2(0.5, art.surface)).y,
        bottom: scenery.point(pos2(0.5, art.gravel)).y,
    }
}

pub fn preview_water(painter: &Painter, rect: Rect) {
    let mut mesh = Mesh::default();
    let top = Color32::from_rgb(42, 50, 57);
    let bottom = Color32::from_rgb(15, 23, 29);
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
        let mut seen = [false; BACKDROPS.len()];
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
