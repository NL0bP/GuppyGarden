use super::{
    Backdrop, Id, Painter, Rect, TextureHandle, generated_motion, pos2, upload_texture, vec2,
};
use std::{collections::VecDeque, sync::Arc};

pub(super) const SIZES: [(u16, u16); 14] = [
    (540, 960),
    (1024, 768),
    (1200, 900),
    (1280, 960),
    (1280, 1024),
    (1360, 768),
    (1366, 768),
    (1440, 900),
    (1440, 1080),
    (1600, 900),
    (1600, 1024),
    (1680, 720),
    (1680, 1050),
    (1920, 1080),
];

pub(super) const PANORAMAS: [&str; 17] = [
    "planted-aquarium",
    "mossy-roots",
    "basalt-canyon",
    "jungle-ferns",
    "amber-blackwater",
    "white-sand",
    "riverbank",
    "red-stems",
    "forest-pool",
    "moonlit-slate",
    "limestone-spring",
    "autumn-bank",
    "blue-grotto",
    "emerald-bamboo",
    "pink-stone",
    "cloudy-highland",
    "tropical-lagoon",
];

macro_rules! new_scenes {
    ($($name:literal),+ $(,)?) => {
        pub(super) const NEW_SCENES: &[(&str, &[u8])] = &[
            $(($name, include_bytes!(concat!("../../assets/aquariums/adaptive/", $name,
                "/", $name, "_1024x768.jpg")))),+
        ];
    };
}

new_scenes![
    "alpine-seep",
    "clay-ravine",
    "crimson-islets",
    "cypress-knees",
    "fern-amphitheater",
    "golden-valley",
    "granite-arch",
    "jade-bonsai",
    "lily-canopy",
    "obsidian-fan",
    "opal-basin",
    "quartz-creek",
    "reed-shoal",
    "root-bridge",
    "seiryu-terrace",
    "silk-current",
    "silver-delta",
    "sword-oasis",
    "tannin-hollow",
    "willow-drift",
];

// Each rectangle locates the JPEG in its 1536 × 512 panorama.
// Measured against the original pixels, in SIZES order.
const SOURCE_CROPS: [[[u16; 4]; SIZES.len()]; PANORAMAS.len()] = include!("adaptive_crops.in");

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Variant {
    backdrop: Backdrop,
    size: usize,
}

impl Variant {
    pub(super) fn select(backdrop: Backdrop, rect: Rect, pixel_scale: f32) -> Option<Self> {
        if !rect.is_positive() {
            return None;
        }
        let aspect = rect.width() / rect.height();
        if backdrop.is_panorama() && aspect >= 2.67 {
            return None;
        }
        let aspect_error = |w: u16, h: u16| (aspect / (f32::from(w) / f32::from(h))).ln().abs();
        let best_aspect = SIZES
            .iter()
            .map(|&(w, h)| aspect_error(w, h))
            .fold(f32::INFINITY, f32::min);
        let height = rect.height() * pixel_scale;
        let size = SIZES
            .iter()
            .enumerate()
            .filter(|&(_, &(w, h))| aspect_error(w, h) <= best_aspect + 0.0001)
            .min_by_key(|&(_, &(_, h))| {
                (f32::from(h) < height, (f32::from(h) - height).abs() as u32)
            })?
            .0;
        Some(Self { backdrop, size })
    }

    fn filename(self) -> String {
        let name = PANORAMAS
            .get(self.backdrop.0)
            .copied()
            .unwrap_or_else(|| NEW_SCENES[self.backdrop.0 - PANORAMAS.len()].0);
        let (w, h) = SIZES[self.size];
        format!("{name}/{name}_{w}x{h}.jpg")
    }

    pub(super) fn source_rect(self) -> Rect {
        if let Some(frame) = self.generated_frame() {
            return frame.region;
        }
        let [x, y, w, h] = SOURCE_CROPS[self.backdrop.0][self.size].map(f32::from);
        Rect::from_min_size(pos2(x / 1536., y / 512.), vec2(w / 1536., h / 512.))
    }

    pub(super) fn bundled(backdrop: Backdrop) -> Self {
        // The small JPEG built into each generated scene is the 1024 × 768 export.
        Self { backdrop, size: 1 }
    }

    pub(super) fn generated_frame(self) -> Option<generated_motion::Sampling> {
        self.backdrop
            .0
            .checked_sub(PANORAMAS.len())
            .map(|index| generated_motion::sampling(index, self.size))
    }

    pub(super) fn dimensions(self) -> [usize; 2] {
        let (w, h) = SIZES[self.size];
        [usize::from(w), usize::from(h)]
    }
}

#[derive(Clone)]
pub(super) struct Photo {
    pub(super) bytes: Arc<[u8]>,
    pub(super) texture: TextureHandle,
}

#[derive(Clone)]
struct Load {
    variant: Variant,
    pending: Completion,
    photo: Option<Photo>,
    failed: bool,
}

type Completion = Arc<std::sync::Mutex<Option<Vec<u8>>>>;
const PHOTO_CACHE_CAPACITY: usize = 2;

pub(super) fn photo(painter: &Painter, variant: Variant) -> Option<Photo> {
    load_photo(painter, variant).0
}

pub(super) fn prepare(painter: &Painter, variant: Variant) -> bool {
    load_photo(painter, variant).1
}

fn load_photo(painter: &Painter, variant: Variant) -> (Option<Photo>, bool) {
    let ctx = painter.ctx();
    let key = Id::new("adaptive aquarium background");
    let mut loads = ctx
        .data(|data| data.get_temp::<VecDeque<Load>>(key))
        .unwrap_or_default();
    let mut load = loads
        .iter()
        .position(|load| load.variant == variant)
        .and_then(|index| loads.remove(index))
        .unwrap_or_else(|| {
            if loads.len() == PHOTO_CACHE_CAPACITY {
                loads.pop_front();
            }
            Load {
                variant,
                pending: request(variant, ctx),
                photo: None,
                failed: false,
            }
        });
    if let Some(bytes) = load.pending.lock().unwrap().take() {
        match image::load_from_memory(&bytes) {
            Ok(image) => {
                let rgba = image.into_rgba8();
                let texture = upload_texture(painter, "adaptive aquarium", &rgba);
                load.photo = Some(Photo {
                    bytes: bytes.into(),
                    texture,
                });
            }
            Err(_) => load.failed = true,
        }
    }
    let photo = load.photo.clone();
    let resolved = photo.is_some() || load.failed;
    loads.push_back(load);
    ctx.data_mut(|data| data.insert_temp(key, loads));
    (photo, resolved)
}

#[cfg(not(target_arch = "wasm32"))]
fn request(variant: Variant, _: &bevy_egui::egui::Context) -> Completion {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("assets/aquariums/adaptive")
        .join(variant.filename());
    Arc::new(std::sync::Mutex::new(Some(
        std::fs::read(path).unwrap_or_default(),
    )))
}

#[cfg(target_arch = "wasm32")]
fn request(variant: Variant, ctx: &bevy_egui::egui::Context) -> Completion {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_namespace = window, js_name = loadGuppyBackdrop)]
        fn load(path: &str, callback: &JsValue);
    }

    let pending = Arc::new(std::sync::Mutex::new(None));
    let result = pending.clone();
    let ctx = ctx.clone();
    let callback = Closure::once_into_js(move |bytes: Vec<u8>| {
        *result.lock().unwrap() = Some(bytes);
        ctx.request_repaint();
    });
    load(&variant.filename(), &callback);
    pending
}

#[cfg(all(test, not(target_arch = "wasm32")))]
pub(crate) fn hold_test_variant(
    ctx: &bevy_egui::egui::Context,
    backdrop: Backdrop,
    rect: Rect,
) -> impl FnOnce() + use<> {
    let variant = Variant::select(backdrop, rect, ctx.pixels_per_point()).unwrap();
    let pending = Arc::new(std::sync::Mutex::new(None));
    ctx.data_mut(|data| {
        let key = Id::new("adaptive aquarium background");
        let mut loads = data.get_temp::<VecDeque<Load>>(key).unwrap_or_default();
        assert!(loads.len() < PHOTO_CACHE_CAPACITY);
        assert!(loads.iter().all(|load| load.variant != variant));
        loads.push_back(Load {
            variant,
            pending: pending.clone(),
            photo: None,
            failed: false,
        });
        data.insert_temp(key, loads);
    });
    let ctx = ctx.clone();
    move || {
        *pending.lock().unwrap() = request(variant, &ctx).lock().unwrap().take();
        ctx.request_repaint();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_window_sizes_select_the_corresponding_jpegs() {
        for (index, (w, h)) in SIZES.into_iter().enumerate() {
            let frame = Rect::from_min_size(pos2(0., 0.), vec2(w.into(), h.into()));
            for scene in [Backdrop::FIRST, Backdrop(Backdrop::COUNT - 1)] {
                let variant = Variant::select(scene, frame, 1.).unwrap();
                assert_eq!(variant.size, index, "scene {scene:?} at {w} × {h}");
                assert!(variant.filename().ends_with(&format!("_{w}x{h}.jpg")));
            }
        }
        let frame = Rect::from_min_size(pos2(0., 0.), vec2(960., 540.));
        let high_dpi = Variant::select(Backdrop::FIRST, frame, 2.).unwrap();
        assert_eq!(high_dpi.dimensions(), [1920, 1080]);
    }
}
