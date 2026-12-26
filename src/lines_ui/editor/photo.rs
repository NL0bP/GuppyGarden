use super::{
    ColorRegion, GenotypeSpec, Sex, VisualMeasure, egui, set_displayed_measure, silhouette,
};
use crate::field_guide::EditorPhoto;
use crate::fish_art::FinSurface;
use egui::{Color32, Pos2, Rect, Ui, pos2, vec2};
use guppy_garden::lineage::Appearance;
use guppy_garden::localization::pick;
use image::RgbImage;

pub(super) mod body;
mod rays;
use body::BodyPoint;
mod view;
use rays::RayPoint;
use view::{Camera, View};

#[derive(Clone, Copy)]
pub(super) struct GuideState {
    image: egui::TextureId,
    points: [Pos2; 28],
    edited: [bool; 28],
    from_sample: [bool; 5],
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Mode {
    Original,
    Outline,
    Sampler,
}

struct Sample {
    points: [Pos2; 28],
    tail_rays: [[[i32; 2]; 2]; rays::RAY_COUNT],
    peduncle: u16,
}

pub(super) struct Photo {
    image: RgbImage,
    sample_radius: i32,
    pub(super) hover_colour: Option<[u8; 3]>,
    pub(super) preview_colour: Option<[u8; 3]>,
    texture: egui::TextureHandle,
    points: [Pos2; 28],
    group: usize,
    detected: bool,
    // Keep the measured crop independent of previously saved contours and rays.
    sample: Option<Sample>,
    from_sample: [bool; 5],
    edit_rays: bool,
    solo_ray: bool,
    reveal_ray: bool,
    overlay: bool,
    opacity: u8,
    selected_ray: usize,
    selected_body: Option<BodyPoint>,
    reveal_body: bool,
    edited: [bool; 28],
    length_scale: f32,
    dragging: Option<Drag>,
    camera: Camera,
    pub(super) mode: Mode,
    pub(super) hide_guides: bool,
}

#[cfg(test)]
mod drag_tests;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Handle {
    Landmark(usize),
    Body(BodyPoint),
    Ray(RayPoint),
}

struct Drag {
    target: Handle,
    remainder: egui::Vec2,
    translate: Option<usize>,
    pointer: Pos2,
    start_scale: f32,
    scale: f32,
}

impl Drag {
    fn advance(&mut self, pointer: Pos2, area: Rect, dt: f32) -> egui::Vec2 {
        // Use relative motion so a change of zoom never moves a stationary landmark.
        let delta = pointer - self.pointer;
        self.pointer = pointer;
        let edge = |position: f32, movement: f32, span: f32| {
            if movement * position < 0. {
                return 0.;
            }
            let band = (span * 0.05).min(16.).max(1.);
            let pressure = ((position.abs() - span * 0.5 + band) / band).clamp(0., 1.);
            position.signum() * pressure * pressure
        };
        let offset = pointer - area.center();
        let outward = vec2(
            edge(offset.x, delta.x, area.width()),
            edge(offset.y, delta.y, area.height()),
        );
        // Holding at an edge keeps extending the contour, even at the edge of
        // the physical screen. Use the initial zoom for a constant speed.
        delta / self.scale + outward * (dt * area.height() * 0.55 / self.start_scale)
    }
}

// Each fan starts at its socket, then follows the outer edge in texture order.
const FIN_POINTS: [[usize; 4]; 5] = [
    [16, 17, 18, 19],
    [20, 21, 22, 23],
    [24, 25, 26, 27],
    [6, 7, 9, 10],
    [1, 4, 8, 5],
];

const LABELS: [(&str, &str); 16] = [
    ("Рот", "Mouth"),
    ("Основание хвоста", "Tail base"),
    ("Спина", "Back"),
    ("Брюшко", "Belly"),
    ("Верх хвоста", "Top of tail"),
    ("Низ хвоста", "Bottom of tail"),
    ("Начало спинного плавника", "Dorsal origin"),
    (
        "Задний край спинного плавника",
        "Trailing edge of dorsal fin",
    ),
    ("Середина кромки хвоста", "Middle of tail edge"),
    ("Вершина спинного плавника", "Dorsal peak"),
    (
        "Передняя кромка спинного плавника",
        "Leading edge of dorsal fin",
    ),
    ("Задняя граница головы", "Back of head"),
    ("Верх головы", "Crown"),
    ("Низ головы", "Chin"),
    ("Верх хвостового стебля", "Upper peduncle"),
    ("Низ хвостового стебля", "Lower peduncle"),
];

const GROUPS: [(&str, &str); 7] = [
    ("Все точки", "All points"),
    ("Голова и тело", "Head and body"),
    ("Хвост", "Tail"),
    ("Спинной", "Dorsal"),
    ("Анальный", "Anal"),
    ("Грудные", "Pectoral"),
    ("Брюшные", "Pelvic"),
];

fn group_of(i: usize) -> usize {
    match i {
        0..=3 | 11..=15 => 1,
        4 | 5 | 8 => 2,
        6 | 7 | 9 | 10 => 3,
        _ => 4 + (i - 16) / 4,
    }
}

fn axes(mouth: Pos2, root: Pos2) -> (egui::Vec2, egui::Vec2) {
    let axis = mouth - root;
    let up = axis.rot90() * if axis.x < 0. { -1. } else { 1. };
    (axis, up)
}

fn peduncle_scale(points: &[Pos2; 28], sex: Sex) -> u16 {
    let (axis, up) = axes(points[0], points[1]);
    let rest = if sex == Sex::Dam { 0.140 } else { 0.136 };
    let depth = (points[14] - points[15]).dot(up).abs() / axis.length_sq().max(1e-6);
    (100. * depth / rest).round() as u16
}

fn guide_color(index: usize) -> Color32 {
    match group_of(index) {
        3 => Color32::GOLD,
        4 => Color32::from_rgb(255, 142, 92),
        5 => Color32::from_rgb(131, 197, 255),
        6 => Color32::from_rgb(244, 154, 255),
        _ => Color32::from_rgb(78, 241, 207),
    }
}

fn guide_label(i: usize, sex: Sex) -> String {
    if (16..20).contains(&i) {
        let labels = if sex == Sex::Sire {
            [
                ("Основание гоноподия", "Gonopodium base"),
                ("Верхняя кромка", "Upper edge"),
                ("Кончик гоноподия", "Gonopodium tip"),
                ("Нижняя кромка", "Lower edge"),
            ]
        } else {
            [
                (
                    "Переднее крепление анального плавника",
                    "Front anal insertion",
                ),
                ("Заднее крепление анального плавника", "Rear anal insertion"),
                ("Нижний край", "Lower edge"),
                ("Передняя кромка", "Leading edge"),
            ]
        };
        let (ru, en) = labels[i - 16];
        return pick(ru, en).into();
    }
    if let Some(&(ru, en)) = LABELS.get(i) {
        return pick(ru, en).into();
    }
    let (ru, en) = GROUPS[group_of(i)];
    let part = [
        pick("основание", "base"),
        pick("задний край", "rear edge"),
        pick("вершина", "tip"),
        pick("передний край", "front edge"),
    ][i % 4];
    format!("{} · {part}", pick(ru, en))
}

#[cfg(test)]
pub(super) fn example(sex: Sex) -> RgbImage {
    let bytes: &[u8] = match sex {
        Sex::Sire => include_bytes!("../../../assets/guppy-male.png"),
        Sex::Dam => include_bytes!("../../../assets/guppy-female.png"),
    };
    image::load_from_memory(bytes)
        .expect("bundled portrait")
        .into_rgb8()
}

// Translate the stored coordinates, leaving the size and spread sliders intact.
pub(super) fn move_contour(spec: &mut GenotypeSpec, index: usize, base: egui::Vec2) -> bool {
    let Some(mut contour) = spec
        .build()
        .ok()
        .and_then(|g| g.appearance(spec.sex).fin_contours[index])
    else {
        return false;
    };
    let origin = contour[0];
    let target = [base.x, base.y].map(|v| (v * 1000.).round() as i32);
    if target != origin {
        for point in &mut contour {
            for i in 0..2 {
                point[i] = (i64::from(point[i]) + i64::from(target[i]) - i64::from(origin[i]))
                    .clamp(i32::MIN as i64, i32::MAX as i64) as i32;
            }
        }
        spec.set_fin_contour(index, Some(contour));
    }
    true
}

impl Photo {
    pub(super) fn new(
        ctx: &egui::Context,
        source: impl Into<EditorPhoto>,
        spec: &GenotypeSpec,
    ) -> Self {
        let EditorPhoto { image, landmarks } = source.into();
        let (w, h) = image.dimensions();
        let texture = ctx.load_texture(
            "fish-reference",
            egui::ColorImage::from_rgb([w as usize, h as usize], image.as_raw()),
            egui::TextureOptions::LINEAR,
        );
        let sample = landmarks.map(|p| {
            let mut points = [[0; 2]; 28];
            points[0] = p.mouth;
            points[1] = p.joint;
            points[2..4].copy_from_slice(&p.body);
            points[11..14].copy_from_slice(&p.head);
            points[14..16].copy_from_slice(&p.peduncle);
            let [upper, edge, lower] = p.tail;
            let fins = [
                p.anal,
                p.pectoral,
                p.pelvic,
                p.dorsal,
                [p.joint, upper, edge, lower],
            ];
            for (ids, fin) in FIN_POINTS.into_iter().zip(fins) {
                for (id, point) in ids.into_iter().zip(fin) {
                    points[id] = point;
                }
            }
            let pixel = |[x, y]: [u16; 2]| pos2(f32::from(x), f32::from(y));
            let points = points.map(pixel);
            let mut tail_rays = [[[0; 2]; 2]; rays::RAY_COUNT];
            if let Some(rim) = p.tail_rim
                && let Ok(genome) = spec.build()
            {
                let mut look = genome.appearance(spec.sex);
                look.fin_rays[4] = Default::default();
                let (axis, up) = axes(points[0], points[1]);
                let handles = FinSurface::new(
                    FIN_POINTS[4].map(|i| points[i].to_vec2()),
                    4,
                    spec.sex,
                    [axis, up],
                    &look,
                )
                .handles();
                for (i, tip) in [0, 1, 2, 3, 5, 6, 7, 8].into_iter().zip(rim) {
                    let delta = pixel(tip) - handles[i][1].to_pos2();
                    tail_rays[i][1] = [axis, up]
                        .map(|v| (1000. * delta.dot(v) / axis.length_sq()).round() as i32);
                }
            }
            Sample {
                points,
                tail_rays,
                peduncle: peduncle_scale(&points, spec.sex),
            }
        });
        let found = if sample.is_none() {
            silhouette::detect(&image)
        } else {
            None
        };
        let guides = sample
            .as_ref()
            .map_or_else(|| Self::initial_guides(w, h, found), |s| s.points);
        let mut photo = Self {
            image,
            sample_radius: 1,
            hover_colour: None,
            preview_colour: None,
            texture,
            points: guides,
            group: 0,
            detected: found.is_some(),
            from_sample: [sample.is_some(); 5],
            sample,
            edit_rays: false,
            solo_ray: false,
            reveal_ray: false,
            overlay: false,
            opacity: 55,
            selected_ray: 4,
            selected_body: None,
            reveal_body: false,
            edited: [false; 28],
            length_scale: 0.,
            dragging: None,
            camera: Camera::Fit,
            hide_guides: false,
            mode: Mode::Outline,
        };
        if photo.sample.is_none() {
            photo.prepare_fins(ctx, spec);
        }
        photo
    }

    fn initial_guides(w: u32, h: u32, found: Option<[[f32; 2]; 11]>) -> [Pos2; 28] {
        let points = found
            .unwrap_or_else(|| {
                [
                    [0.94, 0.48],
                    [0.33, 0.5],
                    [0.64, 0.34],
                    [0.64, 0.67],
                    [0.08, 0.16],
                    [0.08, 0.84],
                    [0.59, 0.34],
                    [0.39, 0.29],
                    [0.05, 0.5],
                    [0.46, 0.18],
                    [0.53, 0.22],
                ]
                .map(|[x, y]| [x * w as f32, y * h as f32])
            })
            .map(Pos2::from);
        let (axis, up) = axes(points[0], points[1]);
        let at = |x: f32, y: f32| points[1] + axis * x + up * y;
        let mut guides = [Pos2::ZERO; 28];
        guides[..11].copy_from_slice(&points);
        // Initial landmarks are suggestions, not measurements from the bitmap.
        guides[11..16].copy_from_slice(&[
            at(0.78, 0.),
            at(0.86, 0.078),
            at(0.86, -0.08),
            at(0.04, 0.068),
            at(0.04, -0.068),
        ]);
        guides
    }

    pub(super) fn measured_sample(&self) -> bool {
        self.sample.is_some()
    }

    fn guide_look(&self, mut look: Appearance) -> Appearance {
        for (fin, measured) in self.from_sample.into_iter().enumerate() {
            if measured {
                look.fin_rays[fin] = Default::default();
                look.fin_ray_bends[fin] = Default::default();
            }
        }
        if self.from_sample[4]
            && let Some(sample) = &self.sample
        {
            look.fin_rays[4] = sample.tail_rays;
            // A tail-only edit keeps the model's peduncle. Show its actual
            // sockets before the first drag, just as after fitting the fin.
            if self.group != 2 && !self.edited[14] && !self.edited[15] {
                look.set_dimension(VisualMeasure::Peduncle, sample.peduncle);
            }
        }
        look
    }

    pub(super) fn prepare_fins(&mut self, ctx: &egui::Context, spec: &GenotypeSpec) {
        if let Some(sample) = &self.sample {
            self.points = sample.points;
            self.from_sample.fill(true);
            self.edited.fill(false);
            return;
        }
        let mut fitted = *spec;
        self.fit_body(&mut fitted, 2);
        let Ok(genome) = fitted.build() else { return };
        let sockets = crate::fish_art::fin_sockets(ctx, spec.sex, genome.appearance(spec.sex));
        let root = self.points[1];
        let (axis, up) = axes(self.points[0], root);
        // Offsets from the socket to the three free-edge points. The male
        // gonopodium folds along the belly, the female fan opens downwards.
        let rays = match spec.sex {
            Sex::Dam => [
                [(-0.120, 0.058), (-0.091, -0.151), (-0.014, -0.090)],
                [(-0.141, 0.072), (-0.150, -0.027), (-0.080, -0.054)],
                [(-0.104, 0.007), (-0.128, -0.081), (-0.050, -0.057)],
            ],
            Sex::Sire => [
                [(-0.136, 0.010), (-0.239, -0.025), (-0.104, -0.035)],
                [(-0.127, 0.027), (-0.119, -0.054), (-0.053, -0.064)],
                [(-0.096, -0.005), (-0.102, -0.067), (-0.043, -0.055)],
            ],
        };
        for (i, p) in sockets.into_iter().enumerate() {
            let ids = FIN_POINTS[i];
            let base = root + axis * p.x + up * p.y;
            self.points[ids[0]] = base;
            if i < 3 {
                for (&id, (x, y)) in ids[1..].iter().zip(rays[i]) {
                    self.points[id] = base + axis * x + up * y;
                }
            }
        }
        // The silhouette finds the top of the trailing edge. Place the
        // rear landmark at its lower end, where the web meets the back.
        if !self.edited[7] && axis.length_sq() > 0. {
            let rear = self.points[7] - root;
            let height = rear.dot(up) / axis.length_sq();
            let join = if spec.sex == Sex::Dam { 0.06 } else { 0.065 };
            self.points[7] -= up * (height - join).max(0.);
        }
        self.load_fins(spec, None);
    }

    pub(super) fn state(&self) -> GuideState {
        GuideState {
            image: self.texture.id(),
            points: self.points,
            edited: self.edited,
            from_sample: self.from_sample,
        }
    }

    pub(super) fn restore(&mut self, state: GuideState) {
        if self.texture.id() == state.image {
            self.points = state.points;
            self.edited = state.edited;
            self.from_sample = state.from_sample;
        }
    }

    pub(super) fn load_fins(&mut self, spec: &GenotypeSpec, previous: Option<&Appearance>) {
        if let Ok(genome) = spec.build() {
            let look = genome.appearance(spec.sex);
            let root = self.points[1];
            let (axis, up) = axes(self.points[0], root);
            for (index, ids) in FIN_POINTS.iter().enumerate() {
                let next = crate::fish_art::fin_landmarks(&look, index);
                if previous.is_some_and(|old| crate::fish_art::fin_landmarks(old, index) == next) {
                    continue;
                }
                if let Some(points) = next {
                    self.from_sample[index] = false;
                    for (&id, p) in ids.iter().zip(points) {
                        if id != 1 {
                            self.points[id] = root + axis * p.x + up * p.y;
                        }
                    }
                }
            }
        }
    }

    pub(super) fn faces_left(&self) -> bool {
        self.points[0].x < self.points[1].x
    }

    pub(super) fn reflect_guides(&mut self) {
        for p in &mut self.points {
            p.x = self.image.width() as f32 - p.x;
        }
    }

    pub(super) fn parts(&mut self, ui: &mut Ui, spec: &mut GenotypeSpec) {
        ui.toggle_value(&mut self.overlay, pick("Наложение", "Overlay"))
            .on_hover_text(pick(
                "Совместить модель и фото по рту и основанию хвоста.",
                "Align the model with the photo at the mouth and tail base.",
            ));
        if self.overlay {
            ui.add(
                egui::DragValue::new(&mut self.opacity)
                    .range(0..=100)
                    .suffix("%"),
            )
            .on_hover_text(pick(
                "Видимость модели поверх фото",
                "Model opacity over the photo",
            ));
        }
        let previous_group = self.group;
        let (ru, en) = GROUPS[self.group];
        egui::ComboBox::from_id_salt("photo-landmarks")
            .selected_text(pick(ru, en))
            .show_ui(ui, |ui| {
                for (i, &(ru, en)) in GROUPS.iter().enumerate() {
                    ui.selectable_value(&mut self.group, i, pick(ru, en));
                }
            });
        if self.group != previous_group && !matches!(self.camera, Camera::Fit) {
            self.camera = if self.group == 0 {
                Camera::Fit
            } else {
                Camera::FocusPart
            };
        }
        let Some(index) = self.selected_fin() else {
            self.edit_rays = false;
            if self.group == 1
                && ui.add_enabled(
                    spec.build().is_ok_and(|g| g.appearance(spec.sex).body_contour.is_some()),
                    egui::Button::new(pick("Сбросить контур тела", "Reset body outline")),
                ).clicked()
            {
                spec.set_body_contour(None);
            }
            return;
        };
        if ui.toggle_value(&mut self.edit_rays, pick("Лучи", "Rays"))
            .on_hover_text(pick(
                "У выбранного луча можно передвинуть основание, изгиб и кончик. Для близких точек выберите номер под фото.",
                "Drag the base, bend or tip of the selected ray. Pick its number below the photo for overlapping handles.",
            ))
            .changed()
        {
            self.hide_guides = false;
            self.dragging = None;
        }
        if self.edit_rays {
            if ui.toggle_value(&mut self.solo_ray, pick("Один луч", "Solo ray"))
                .on_hover_text(pick(
                    "Показать только выбранный луч и его точки. Выберите его номер под фото.",
                    "Show only the selected ray and its handles. Pick its number below the photo.",
                ))
                .changed() && self.solo_ray
            {
                self.reveal_ray = true;
            }
        }
        if !self.edit_rays
            && ui
                .button(pick("Сбросить контур", "Reset outline"))
                .clicked()
        {
            spec.set_fin_contour(index, None);
            for id in FIN_POINTS[index] {
                self.edited[id] = false;
            }
            if let Some(sample) = &self.sample {
                self.from_sample[index] = true;
                for id in FIN_POINTS[index] {
                    if id != 1 {
                        self.points[id] = sample.points[id];
                    }
                }
            } else if index < 3 {
                let previous = self.points;
                self.prepare_fins(ui.ctx(), spec);
                let defaults = self.points;
                self.points = previous;
                for id in FIN_POINTS[index] {
                    self.points[id] = defaults[id];
                }
            }
        }
    }

    pub(super) fn inclination(&mut self, ui: &mut Ui, spec: &mut GenotypeSpec) -> bool {
        if self.group < 4 || self.hide_guides {
            return false;
        }
        let index = self.group - 4;
        let [base, rear, tip, front] = FIN_POINTS[index];
        let pivot = self.points[base];
        let ray = self.points[tip] - pivot;
        let (axis, up) = axes(self.points[0], self.points[1]);
        if ray.length_sq() < 1e-6 || axis.length_sq() < 1e-6 {
            return false;
        }
        let angle = (-ray.dot(up)).atan2(-ray.dot(axis));
        let mut degrees = angle.to_degrees();
        ui.spacing_mut().slider_width = (ui.available_width() - 150.).clamp(48., 170.);
        if ui
            .add(
                egui::Slider::new(&mut degrees, -180.0..=180.0)
                    .suffix("°")
                    .text(pick("Наклон", "Tilt"))
                    .fixed_decimals(0),
            )
            .on_hover_text(pick(
                "Повернуть плавник у основания без изменения длины. Ноль направляет его к хвосту.",
                "Rotate around the base without shortening the fin. Zero points towards the tail.",
            ))
            .changed()
        {
            let turn = egui::emath::Rot2::from_angle(
                (degrees.to_radians() - angle) * axis.rot90().dot(up).signum() * -1.,
            );
            for id in [rear, tip, front] {
                if spec.sex == Sex::Dam && index == 0 && id == rear {
                    continue;
                }
                self.points[id] = pivot + turn * (self.points[id] - pivot);
                self.edited[id] = true;
            }
            self.fit_fin(spec, index);
        }
        true
    }

    fn fit_fin(&mut self, spec: &mut GenotypeSpec, index: usize) {
        use VisualMeasure::*;
        let root = self.points[1];
        let (axis, up) = axes(self.points[0], root);
        if axis.length() < 0.001 {
            return;
        }
        let contour = FIN_POINTS[index].map(|id| {
            let offset = self.points[id] - root;
            [axis, up].map(|v| (1000. * offset.dot(v) / axis.length_sq()).round() as i32)
        });
        if self.from_sample[index] {
            // Ray offsets belong to the previous contour. Replace that fin
            // only when the user explicitly fits or edits the photo.
            spec.set_fin_contour(index, None);
            if index == 4
                && let Some(sample) = &self.sample
            {
                for (i, ray) in sample.tail_rays.iter().enumerate() {
                    spec.set_fin_ray(index, i, Some(*ray));
                }
            }
            self.from_sample[index] = false;
        }
        spec.set_fin_contour(index, Some(contour));
        let measures = [
            [AnalScale, AnalSpread],
            [PectoralScale, PectoralSpread],
            [PelvicScale, PelvicSpread],
            [DorsalLength, DorsalHeight],
            [TailLength, TailAngle],
        ][index];
        let values = crate::fish_art::contour_dimensions(index, contour);
        for (m, value) in measures.into_iter().zip(values) {
            set_displayed_measure(spec, m, value);
        }
    }

    fn rebase_fins(&mut self, spec: &mut GenotypeSpec) {
        if let Ok(genome) = spec.build() {
            for (index, contour) in genome.appearance(spec.sex).fin_contours.iter().enumerate() {
                if (contour.is_some() && !self.from_sample[index])
                    || (self.group == 2 && index == 4)
                {
                    self.fit_fin(spec, index);
                }
            }
        }
    }

    pub(super) fn fit(&mut self, spec: &mut GenotypeSpec) {
        if self.group == 0 || self.group == 1 {
            let before = spec.build().ok().map(|g| g.appearance(spec.sex));
            self.fit_body(spec, 2);
            for i in [11, 12, 14] {
                if self.sample.is_some()
                    || self.group == 1
                    || self.edited[i]
                    || (i != 11 && self.edited[i + 1])
                {
                    self.fit_body(spec, i);
                }
            }
            if let Some(before) = before { body::rescale(spec, &before); }
        }
        let previous = spec.build().ok().map(|g| g.appearance(spec.sex));
        for (index, group) in [(4, 2), (3, 3)] {
            if self.group != 0 && self.group != group {
                continue;
            }
            self.fit_fin(spec, index);
            if self.detected
                && previous
                    .as_ref()
                    .is_some_and(|look| look.fin_contours[index].is_none())
                && !FIN_POINTS[index].iter().any(|&i| self.edited[i])
            {
                self.trace_free_edge(spec, index);
            }
        }
        for index in 0..3 {
            if self.group == 4 + index || self.group == 0 {
                self.fit_fin(spec, index);
            }
        }
    }

    fn fit_body(&self, spec: &mut GenotypeSpec, i: usize) {
        use VisualMeasure::*;
        let [mouth, root, ..] = self.points;
        let (axis, up) = axes(mouth, root);
        if axis.length() < 0.001 {
            return;
        }
        let depth =
            |j: usize| (self.points[j] - self.points[j + 1]).dot(up).abs() / axis.length_sq();
        // Rest section depths at 86% and 4% along the male and female meshes.
        let female = spec.sex == Sex::Dam;
        let (measure, ratio) = match i {
            0 | 1 => (BodyLength, axis.length() * self.length_scale / 100.),
            2 | 3 => (BodyDepth, depth(2)),
            11 => (
                HeadLength,
                (mouth - self.points[11]).dot(axis).abs() / axis.length_sq() / 0.22,
            ),
            12 | 13 => (HeadDepth, depth(12) / if female { 0.163 } else { 0.157 }),
            _ => {
                return set_displayed_measure(
                    spec,
                    Peduncle,
                    peduncle_scale(&self.points, spec.sex),
                );
            }
        };
        set_displayed_measure(spec, measure, (100. * ratio).round() as u16);
    }

    pub(super) fn sampler_controls(&mut self, ui: &mut Ui) {
        let label = |radius: i32| {
            let side = radius * 2 + 1;
            format!("{side}×{side}")
        };
        egui::ComboBox::from_id_salt("sample-size")
            .width(58.)
            .selected_text(label(self.sample_radius))
            .show_ui(ui, |ui| {
                for radius in [0, 1, 3] {
                    ui.selectable_value(&mut self.sample_radius, radius, label(radius));
                }
            })
            .response
            .on_hover_text(pick(
                "Размер выборки в пикселях. Для нескольких пикселей берётся медианный цвет.",
                "Sample size in pixels. Larger samples use the median colour.",
            ));
    }

    // Median of a small patch rejects specular highlights on individual scales.
    fn sample(&self, p: Pos2, radius: i32) -> [u8; 3] {
        let w = self.image.width() as i32;
        let h = self.image.height() as i32;
        let x = (p.x as i32).clamp(0, w - 1);
        let y = (p.y as i32).clamp(0, h - 1);
        let mut pixels = Vec::new();
        for row in (y - radius).max(0)..=(y + radius).min(h - 1) {
            for col in (x - radius).max(0)..=(x + radius).min(w - 1) {
                pixels.push(self.image.get_pixel(col as u32, row as u32).0);
            }
        }
        let mid = pixels.len() / 2;
        std::array::from_fn(|i| pixels.select_nth_unstable_by_key(mid, |rgb| rgb[i]).1[i])
    }

    // Sample the interior on a bounded grid. Keep an actual photo colour
    // near the median, so highlights and shadows cannot invent a new hue.
    fn region_sample(&self, outline: &[Pos2], background: Option<[u8; 3]>) -> Option<[u8; 3]> {
        let bounds = Rect::from_points(outline)
            .intersect(Rect::from_min_size(Pos2::ZERO, self.texture.size_vec2()));
        if !bounds.is_positive() {
            return None;
        }
        let mut pixels = Vec::with_capacity(225);
        for row in 0..15 {
            let y = bounds.top() + bounds.height() * (row as f32 + 0.5) / 15.;
            let mut intersections = Vec::new();
            for edge in outline.windows(2) {
                let (a, b) = (edge[0], edge[1]);
                if (a.y > y) != (b.y > y) {
                    intersections.push(a.x + (b.x - a.x) * ((y - a.y) / (b.y - a.y)));
                }
            }
            intersections.sort_unstable_by(f32::total_cmp);
            for span in intersections.chunks_exact(2) {
                let start = span[0].max(bounds.left());
                let end = span[1].min(bounds.right());
                if start >= end {
                    continue;
                }
                let count = (15. * (end - start) / bounds.width()).ceil() as usize;
                for col in 0..count {
                    let x = start + (end - start) * (col as f32 + 0.5) / count as f32;
                    if let Some(pixel) = self.image.get_pixel_checked(x as u32, y as u32) {
                        if background
                            .is_none_or(|bg| (0..3).any(|i| pixel.0[i].abs_diff(bg[i]) > 14))
                        {
                            pixels.push(pixel.0);
                        }
                    }
                }
            }
        }
        if pixels.is_empty() {
            return None;
        }
        let mid = pixels.len() / 2;
        let median: [u8; 3] =
            std::array::from_fn(|i| pixels.select_nth_unstable_by_key(mid, |rgb| rgb[i]).1[i]);
        pixels.into_iter().min_by_key(|rgb| {
            (0..3)
                .map(|i| i32::from(rgb[i].abs_diff(median[i])).pow(2))
                .sum::<i32>()
        })
    }

    pub(super) fn palette(&self, spec: &mut GenotypeSpec) {
        use ColorRegion::*;
        let Ok(genome) = spec.build() else { return };
        let look = self.guide_look(genome.appearance(spec.sex));
        let (axis, up) = axes(self.points[0], self.points[1]);
        let bg = silhouette::plain_background(&self.image);
        let selected = self.group;
        if selected <= 1 {
            for (region, ids) in [
                (Head, &[0, 12, 11, 13, 0][..]),
                (Body, &[11, 2, 14, 15, 3, 11][..]),
            ] {
                let outline: Vec<_> = ids.iter().map(|&i| self.points[i]).collect();
                if let Some(rgb) = self.region_sample(&outline, bg) {
                    spec.set_region_color(region, rgb);
                }
            }
        }
        for (index, region) in [Anal, Pectoral, Pelvic, Dorsal, Tail]
            .into_iter()
            .enumerate()
        {
            let ids = FIN_POINTS[index];
            if selected != 0 && selected != group_of(ids[1]) {
                continue;
            }
            let points = ids.map(|id| self.points[id]);
            let rim = FinSurface::new(
                points.map(|p| p.to_vec2()),
                index,
                spec.sex,
                [axis, up],
                &look,
            )
            .guide();
            let rgb = self.region_sample(&rim.map(|v| v.to_pos2()), bg);
            if let Some(rgb) = rgb {
                spec.set_region_color(region, rgb);
            }
        }
    }

    fn move_landmark(
        &mut self,
        spec: &mut GenotypeSpec,
        i: usize,
        moving: Option<usize>,
        delta: egui::Vec2,
    ) -> bool {
        let point = self.points[i] + delta;
        if self.points[i] == point {
            return false;
        }
        if let Some(fin) = moving {
            for id in FIN_POINTS[fin] {
                self.points[id] += delta;
                self.edited[id] = true;
            }
        } else {
            self.points[i] = point;
            self.edited[i] = true;
        }
        match (moving, group_of(i)) {
            (Some(fin), _) => {
                let root = self.points[1];
                let (axis, up) = axes(self.points[0], root);
                let offset = self.points[FIN_POINTS[fin][0]] - root;
                if axis.length_sq() >= 1e-6 {
                    let base = vec2(offset.dot(axis), offset.dot(up)) / axis.length_sq();
                    if self.from_sample[fin] || !move_contour(spec, fin, base) {
                        self.fit_fin(spec, fin);
                    }
                }
            }
            (_, 1) => {
                let before = spec.build().ok().map(|g| g.appearance(spec.sex));
                self.fit_body(spec, i);
                if let Some(before) = before { body::rescale(spec, &before); }
                if i <= 1 {
                    self.rebase_fins(spec);
                }
            }
            (_, 2) => self.fit_fin(spec, 4),
            (_, 3) => self.fit_fin(spec, 3),
            (_, part) => self.fit_fin(spec, part - 4),
        }
        true
    }

    pub(super) fn draw(
        &mut self,
        ui: &mut Ui,
        area: Rect,
        spec: &mut GenotypeSpec,
    ) -> Option<[u8; 3]> {
        self.hover_colour = None;
        self.preview_colour = None;
        if self.mode != Mode::Outline || self.hide_guides {
            self.dragging = None;
        }
        let painter = ui.painter_at(area);
        painter.rect_filled(area, 6., Color32::from_rgb(6, 23, 29));
        let size = self.texture.size_vec2();
        if self.mode == Mode::Original {
            // The comparison view depends only on the source frame, never on a dragged point.
            let scale = (area.width() / size.x).min(area.height() / size.y);
            painter.image(
                self.texture.id(),
                Rect::from_center_size(area.center(), size * scale),
                Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
                Color32::WHITE,
            );
            return None;
        }
        let frame = area.shrink2(vec2(area.width() * 0.055, area.height() * 0.10));
        let center = area.center();
        let origin = (size * 0.5).to_pos2();
        let mut look = spec.build().ok()?.appearance(spec.sex);
        let mut guide = self.guide_look(look);
        let mut rays = self.ray_guides(spec.sex, &guide);
        let texture = self.texture.id();
        let paint = |view: View, photo: &Self, look, sex| {
            let rect = Rect::from_center_size(view.project(area, origin), size * view.scale);
            let uv = Rect::from_min_max(Pos2::ZERO, pos2(1., 1.));
            painter.image(texture, rect, uv, Color32::WHITE);
            if photo.mode == Mode::Outline && photo.overlay && photo.opacity > 0 {
                let on_screen = |p: Pos2| view.project(area, p);
                crate::fish_art::photo_overlay(
                    &painter,
                    sex,
                    look,
                    on_screen(photo.points[0]),
                    on_screen(photo.points[1]),
                );
                // Blend the whole rendered fish only once. Applying opacity
                // per triangle would expose the far eye through the skull.
                let alpha = (255 * (100 - u16::from(photo.opacity)) / 100) as u8;
                if alpha > 0 {
                    painter.image(texture, rect, uv, Color32::from_white_alpha(alpha));
                }
            }
            rect
        };
        let response = ui.interact(
            area,
            ui.id().with("reference-image"),
            egui::Sense::click_and_drag(),
        );
        let fit = View {
            focus: origin,
            scale: self.dragging.as_ref().map_or_else(
                || self.guide_scale(spec.sex, &guide, rays.as_ref(), frame),
                |d| d.scale,
            ),
        };
        let mut view = self.navigate(&response, spec.sex, &guide, fit);
        // Use the freshly rebuilt guides, including after numeric edits and reset.
        if std::mem::take(&mut self.reveal_ray)
            && matches!(self.camera, Camera::Manual(_))
            && let Some(guides) = &rays
        {
            view.reveal(area, guides.ray_bounds(self.selected_ray));
            self.camera = Camera::Manual(view);
        }
        if std::mem::take(&mut self.reveal_body)
            && self.group == 1
            && matches!(self.camera, Camera::Manual(_))
            && let Some(point) = self.selected_body
        {
            let at = self.profile(look, spec.sex).position(point);
            view.reveal(area, [at, at]);
            self.camera = Camera::Manual(view);
        }
        if self.mode == Mode::Outline && self.hide_guides {
            paint(view, self, look, spec.sex);
            return None;
        }
        if self.mode == Mode::Sampler {
            let rect = paint(view, self, look, spec.sex);
            let local = |p: Pos2| view.unproject(area, p);
            if let Some(p) = response.hover_pos().filter(|p| rect.contains(*p)) {
                ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
                let rgb = self.sample(local(p), self.sample_radius);
                self.hover_colour = Some(rgb);
                if ui.input(|input| input.modifiers.shift_only()) {
                    self.preview_colour = Some(rgb);
                }
                // Show source pixels at a constant magnification even when
                // the guide has zoomed out to fit distant landmarks.
                let side = 96_f32.min(area.width() * 0.4).min(area.height() * 0.6);
                let offset = if p.x < center.x { 1. } else { -1. };
                let lens = Rect::from_center_size(
                    area.shrink(side * 0.5)
                        .clamp(p + vec2(offset * (side * 0.5 + 14.), 0.)),
                    vec2(side, side),
                );
                let source = local(p).to_vec2().floor() + vec2(0.5, 0.5);
                let uv = Rect::from_center_size((source / size).to_pos2(), vec2(19., 19.) / size);
                painter.image(texture, lens, uv, Color32::WHITE);
                painter.rect_stroke(lens, 0., (1., Color32::WHITE), egui::StrokeKind::Inside);
                let patch = (2 * self.sample_radius + 1) as f32;
                let focus = Rect::from_center_size(lens.center(), lens.size() * (patch / 19.));
                painter.rect_stroke(focus, 0., (3., Color32::BLACK), egui::StrokeKind::Outside);
                painter.rect_stroke(focus, 0., (1., Color32::WHITE), egui::StrokeKind::Outside);
                let swatch = lens.right_bottom() - vec2(12., 12.);
                painter.circle_filled(swatch, 9., Color32::from_rgb(rgb[0], rgb[1], rgb[2]));
                painter.circle_stroke(swatch, 9., (1.5, Color32::WHITE));
                if response.clicked() {
                    return Some(rgb);
                }
            }
            return None;
        }
        let group = self.group;
        let mut body = (group == 1).then(|| self.profile(look, spec.sex));
        let visible = |i| group == 0 || group == group_of(i) || (group == 2 && i == 1);
        let clip = response.interact_rect;
        let visible_photo = Rect::from_min_max(
            view.unproject(area, clip.min),
            view.unproject(area, clip.max),
        );
        let nearest = |p: Pos2| {
            if let Some(guides) = &rays {
                return guides
                    .nearest(
                        view.unproject(area, p),
                        self.selected_ray,
                        view.scale,
                        visible_photo,
                    )
                    .map(Handle::Ray);
            }
            if let Some(profile) = &body
                && let Some(point) = profile.nearest(view.unproject(area, p), view.scale, visible_photo)
            {
                return Some(Handle::Body(point));
            }
            self.points
                .iter()
                .enumerate()
                .filter(|(i, p)| visible(*i) && visible_photo.contains(**p))
                .map(|(i, &point)| (i, view.project(area, point).distance(p)))
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .filter(|(_, d)| *d < 17.)
                .map(|(i, _)| Handle::Landmark(i))
        };
        let hover = response.hover_pos().and_then(nearest);
        // A whole gesture can fit in one frame. egui clears press_origin on
        // release, and drag_started may never fire, so capture the raw press
        // and use the matching release position even outside the image.
        let (press, pointer, down, dt) = ui.input(|input| {
            let mut press = None;
            let mut release = None;
            for event in &input.events {
                if let egui::Event::PointerButton {
                    button: egui::PointerButton::Primary,
                    pressed,
                    pos,
                    modifiers,
                } = event
                {
                    if *pressed {
                        press = Some((*pos, modifiers.shift));
                        release = None;
                    } else {
                        release = Some(*pos);
                    }
                }
            }
            (
                press,
                release.or(input.pointer.interact_pos()),
                input.pointer.primary_down(),
                input.stable_dt.min(0.05),
            )
        });
        let transform = ui.ctx().layer_transform_from_global(response.layer_id);
        let local = |p: Pos2| transform.map_or(p, |t| t * p);
        if let Some((global, shift)) = press
            && response.enabled()
            && ui.ctx().layer_id_at(global) == Some(response.layer_id)
            && response.interact_rect.contains(local(global))
            && let Some(target) = nearest(local(global))
        {
            let pointer = local(global);
            let translate = match target {
                Handle::Ray(point) => {
                    self.selected_ray = point.ray;
                    None
                }
                Handle::Body(point) => {
                    self.selected_body = Some(point);
                    None
                }
                Handle::Landmark(index) if shift => {
                    FIN_POINTS[..4].iter().position(|ids| ids.contains(&index))
                }
                _ => None,
            };
            self.dragging = Some(Drag {
                target,
                remainder: egui::Vec2::ZERO,
                translate,
                pointer,
                start_scale: view.scale,
                scale: view.scale,
            });
            self.length_scale =
                f32::from(super::displayed_measure(spec, VisualMeasure::BodyLength))
                    / self.points[0].distance(self.points[1]).max(0.001);
        }
        if let Some(p) = pointer.map(local)
            && let Some(mut drag) = self.dragging.take()
        {
            let dt = if down && press.is_none() { dt } else { 0. };
            let delta = drag.advance(p, area, dt);
            let changed = match drag.target {
                Handle::Landmark(i) => self.move_landmark(spec, i, drag.translate, delta),
                Handle::Body(point) => self.move_body(spec, look, point, delta, &mut drag.remainder),
                Handle::Ray(point) => {
                    self.move_ray(spec, &guide, point, delta, &mut drag.remainder)
                }
            };
            if changed {
                look = spec.build().ok()?.appearance(spec.sex);
                guide = self.guide_look(look);
                body = (group == 1).then(|| self.profile(look, spec.sex));
                rays = self.ray_guides(spec.sex, &guide);
                if matches!(self.camera, Camera::Manual(_)) {
                    // In close-up, pan with the active point instead of shrinking the detail.
                    let point = match drag.target {
                        Handle::Landmark(id) => self.points[id],
                        Handle::Body(point) => body.as_ref().map_or(view.focus, |p| p.position(point)),
                        Handle::Ray(p) => rays.as_ref().map_or(view.focus, |g| g.position(p)),
                    };
                    view.follow(area, point);
                    self.camera = Camera::Manual(view);
                } else {
                    view.scale = view.scale.min(self.guide_scale(
                        spec.sex,
                        &guide,
                        rays.as_ref(),
                        area.shrink(9.),
                    ));
                    drag.scale = view.scale;
                }
                ui.ctx().request_repaint();
            }
            self.dragging = Some(drag);
        }
        if self.dragging.is_some() && !down {
            self.dragging = None;
            if matches!(self.camera, Camera::Fit) {
                view.scale = self.guide_scale(spec.sex, &guide, rays.as_ref(), frame);
            }
            ui.ctx().request_repaint();
        }
        paint(view, self, look, spec.sex);
        let active = self.dragging.as_ref().map(|d| d.target).or(hover);
        let points = self.points.map(|p| view.project(area, p));
        let line = |a: usize, b: usize| {
            if visible(a) && visible(b) {
                let edge = [points[a], points[b]];
                painter.line_segment(edge, (2.5, Color32::from_black_alpha(140)));
                painter.line_segment(edge, (1., guide_color(b)));
            }
        };
        for (a, b) in [
            (0, 1),
            (2, 3),
            (12, 13),
            (14, 15),
            (11, 12),
            (11, 13),
            (12, 0),
            (13, 0),
        ] {
            line(a, b);
        }
        let (axis, up) = axes(points[0], points[1]);
        for (index, ids) in FIN_POINTS.into_iter().enumerate() {
            let [base, rear, tip, front] = ids;
            if !visible(tip) {
                continue;
            }
            let color = guide_color(tip);
            let surface = FinSurface::new(
                ids.map(|i| points[i].to_vec2()),
                index,
                spec.sex,
                [axis, up],
                &guide,
            );
            let rim = surface
                .guide()
                .into_iter()
                .map(|p| p.to_pos2())
                .collect::<Vec<_>>();
            painter.add(egui::Shape::line(
                rim.clone(),
                (3., Color32::from_black_alpha(140)),
            ));
            painter.add(egui::Shape::line(rim, (1.5, color)));
            if let Some(guides) = &rays {
                let active = match active {
                    Some(Handle::Ray(point)) => Some(point),
                    _ => None,
                };
                guides.paint(&painter, &surface, color, self.selected_ray, active);
                if let Some(point) = active {
                    ui.ctx().set_cursor_icon(if self.dragging.is_some() {
                        egui::CursorIcon::Grabbing
                    } else {
                        egui::CursorIcon::Grab
                    });
                    response.on_hover_text(point.label());
                }
                return None;
            }
            if index == 0 && spec.sex == Sex::Sire {
                painter.line_segment(
                    [points[base], points[tip]],
                    (1., color.gamma_multiply(0.55)),
                );
                continue;
            }
            for at in [rear, tip, front] {
                painter.line_segment([points[base], points[at]], (1., color.gamma_multiply(0.55)));
            }
        }
        for (i, p) in points.into_iter().enumerate() {
            if !visible(i) {
                continue;
            }
            painter.circle_filled(
                p,
                if active == Some(Handle::Landmark(i)) {
                    7.
                } else {
                    5.
                },
                Color32::from_rgb(8, 28, 34),
            );
            painter.circle_stroke(
                p,
                if active == Some(Handle::Landmark(i)) {
                    7.
                } else {
                    5.
                },
                (2., guide_color(i)),
            );
        }
        if let Some(profile) = &body {
            profile.paint(&painter, |p| view.project(area, p), self.selected_body, active);
        }
        if let Some(Handle::Body(point)) = active {
            ui.ctx().set_cursor_icon(if self.dragging.is_some() {
                egui::CursorIcon::Grabbing
            } else {
                egui::CursorIcon::Grab
            });
            response.on_hover_text(point.label());
            return None;
        }
        if let Some(Handle::Landmark(index)) = active {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
            response.on_hover_text(guide_label(index, spec.sex));
        }
        None
    }

    pub(super) fn hint(&self) -> &'static str {
        if self.mode == Mode::Original {
            return pick(
                "Исходное фото · Для разметки нажмите «Контур».",
                "Original photo · Select Outline to show the landmarks.",
            );
        }
        if self.mode == Mode::Sampler {
            pick(
                "Удерживайте Shift для примерки цвета. Щёлкните, чтобы применить.",
                "Hold Shift to preview the colour. Click to apply it.",
            )
        } else if self.group == 1 && self.points[0].distance(self.points[1]) >= 0.001 {
            pick("Ромбы меняют профиль тела. Колесо приближает фото.",
                 "Drag diamonds to shape the body. Scroll to zoom the photo.")
        } else if self.points[0].distance(self.points[1]) < 0.001 {
            pick(
                "Разведите точки рта и основания хвоста.",
                "Separate the mouth and tail base.",
            )
        } else {
            pick(
                "Shift + перетаскивание двигает плавник целиком. У края панели движение продолжается.",
                "Shift-drag moves a whole fin. Hold at the panel edge to keep extending.",
            )
        }
    }
}
