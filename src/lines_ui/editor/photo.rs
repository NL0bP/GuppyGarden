use super::{
    ColorRegion, GenotypeSpec, Sex, VisualMeasure, egui, set_displayed_measure, silhouette,
};
use egui::{Color32, Pos2, Rect, Ui, pos2, vec2};
use guppy_garden::localization::pick;
use image::RgbImage;

#[derive(Clone, Copy)]
pub(super) struct GuideState {
    image: egui::TextureId,
    points: [Pos2; 28],
    edited: [bool; 28],
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Mode {
    Original,
    Outline,
    Sampler,
}

pub(super) struct Photo {
    image: RgbImage,
    texture: egui::TextureHandle,
    points: [Pos2; 28],
    group: usize,
    edited: [bool; 28],
    length_scale: f32,
    dragging: Option<Drag>,
    pub(super) mode: Mode,
}

#[cfg(test)]
mod drag_tests;

struct Drag {
    index: usize,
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

fn guide_color(index: usize) -> Color32 {
    match group_of(index) {
        3 => Color32::GOLD,
        4 => Color32::from_rgb(255, 142, 92),
        5 => Color32::from_rgb(131, 197, 255),
        6 => Color32::from_rgb(244, 154, 255),
        _ => Color32::from_rgb(78, 241, 207),
    }
}

fn guide_label(i: usize) -> String {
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

impl Photo {
    pub(super) fn new(ctx: &egui::Context, image: RgbImage) -> Self {
        let (w, h) = image.dimensions();
        let texture = ctx.load_texture(
            "fish-reference",
            egui::ColorImage::from_rgb([w as usize, h as usize], image.as_raw()),
            egui::TextureOptions::LINEAR,
        );
        let found = silhouette::detect(&image);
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
        guides[11..].copy_from_slice(&[
            at(0.78, 0.),
            at(0.86, 0.078),
            at(0.86, -0.08),
            at(0.04, 0.068),
            at(0.04, -0.068),
            at(0.40, -0.115),
            at(0.18, -0.14),
            at(0.22, -0.21),
            at(0.34, -0.18),
            at(0.70, -0.025),
            at(0.51, 0.015),
            at(0.50, -0.065),
            at(0.61, -0.10),
            at(0.54, -0.13),
            at(0.42, -0.16),
            at(0.43, -0.24),
            at(0.51, -0.21),
        ]);
        Self {
            image,
            texture,
            points: guides,
            group: 0,
            edited: [false; 28],
            length_scale: 0.,
            dragging: None,
            mode: Mode::Outline,
        }
    }

    pub(super) fn state(&self) -> GuideState {
        GuideState {
            image: self.texture.id(),
            points: self.points,
            edited: self.edited,
        }
    }

    pub(super) fn restore(&mut self, state: GuideState) {
        if self.texture.id() == state.image {
            self.points = state.points;
            self.edited = state.edited;
        }
    }

    pub(super) fn load_fins(&mut self, spec: &GenotypeSpec) {
        if let Ok(genome) = spec.build() {
            let look = genome.appearance(spec.sex);
            let root = self.points[1];
            let (axis, up) = axes(self.points[0], root);
            for (index, ids) in FIN_POINTS.iter().enumerate() {
                if let Some(points) = crate::fish_art::fin_landmarks(&look, index) {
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
        let (ru, en) = GROUPS[self.group];
        egui::ComboBox::from_id_salt("photo-landmarks")
            .selected_text(pick(ru, en))
            .show_ui(ui, |ui| {
                for (i, &(ru, en)) in GROUPS.iter().enumerate() {
                    ui.selectable_value(&mut self.group, i, pick(ru, en));
                }
            });
        if self.group >= 2
            && ui
                .button(pick("Сбросить контур", "Reset outline"))
                .clicked()
        {
            let index = [4, 3, 0, 1, 2][self.group - 2];
            spec.set_fin_contour(index, None);
            for id in FIN_POINTS[index] {
                self.edited[id] = false;
            }
        }
    }

    fn fit_fin(&self, spec: &mut GenotypeSpec, index: usize) {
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

    fn rebase_fins(&self, spec: &mut GenotypeSpec) {
        if let Ok(genome) = spec.build() {
            for (index, contour) in genome.appearance(spec.sex).fin_contours.iter().enumerate() {
                if contour.is_some() || (self.group == 2 && index == 4) {
                    self.fit_fin(spec, index);
                }
            }
        }
    }

    pub(super) fn fit(&self, spec: &mut GenotypeSpec) {
        if self.group == 0 || self.group == 1 {
            self.fit_body(spec, 2);
            for i in [11, 12, 14] {
                if self.group == 1 || self.edited[i] || (i != 11 && self.edited[i + 1]) {
                    self.fit_body(spec, i);
                }
            }
        }
        if self.group == 0 || self.group == 2 {
            self.fit_fin(spec, 4);
        }
        if self.group == 0 || self.group == 3 {
            self.fit_fin(spec, 3);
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
            _ => (Peduncle, depth(14) / if female { 0.140 } else { 0.136 }),
        };
        set_displayed_measure(spec, measure, (100. * ratio).round() as u16);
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

    pub(super) fn palette(&self, spec: &mut GenotypeSpec) {
        let [
            mouth,
            root,
            back,
            belly,
            top,
            bottom,
            origin,
            tip,
            _,
            peak,
            ..,
        ] = self.points;
        let mid = back.lerp(belly, 0.49);
        let radius = (mouth.distance(root) * 0.017).clamp(1., 18.) as i32;
        for (region, at) in [
            (ColorRegion::Head, mouth.lerp(mid, 0.39)),
            (ColorRegion::Body, mid),
            (ColorRegion::Tail, root.lerp(top.lerp(bottom, 0.5), 0.66)),
            (ColorRegion::Dorsal, origin.lerp(tip, 0.5).lerp(peak, 0.38)),
        ] {
            spec.set_region_color(region, self.sample(at, radius));
        }
    }

    pub(super) fn draw(
        &mut self,
        ui: &mut Ui,
        area: Rect,
        spec: &mut GenotypeSpec,
    ) -> Option<[u8; 3]> {
        if self.mode != Mode::Outline {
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
        let fit = |points: &[Pos2; 28], bounds: Rect| {
            let extent = points
                .iter()
                .fold(size, |extent, p| extent.max((*p - origin).abs() * 2.));
            (bounds.width().max(1.) / extent.x).min(bounds.height().max(1.) / extent.y)
        };
        let texture = self.texture.id();
        let paint = |scale: f32| {
            let rect = Rect::from_center_size(center, size * scale);
            painter.image(
                texture,
                rect,
                Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
                Color32::WHITE,
            );
            rect
        };
        let mut scale = self
            .dragging
            .as_ref()
            .map_or_else(|| fit(&self.points, frame), |d| d.scale);
        let response = ui.interact(
            area,
            ui.id().with("reference-image"),
            egui::Sense::click_and_drag(),
        );
        if self.mode == Mode::Sampler {
            let rect = paint(scale);
            let local = |p: Pos2| ((p - rect.min) / scale).to_pos2();
            if let Some(p) = response.hover_pos().filter(|p| rect.contains(*p)) {
                ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
                let rgb = self.sample(local(p), 1);
                painter.circle_filled(
                    p + vec2(16., -16.),
                    9.,
                    Color32::from_rgb(rgb[0], rgb[1], rgb[2]),
                );
                painter.circle_stroke(p + vec2(16., -16.), 9., (1.5, Color32::WHITE));
                if response.clicked() {
                    return Some(rgb);
                }
            }
            return None;
        }
        let group = self.group;
        let visible = |i| group == 0 || group == group_of(i) || (group == 2 && i == 1);
        let nearest = |p: Pos2| {
            self.points
                .iter()
                .enumerate()
                .filter(|(i, _)| visible(*i))
                .map(|(i, &point)| (i, (center + (point - origin) * scale).distance(p)))
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .filter(|(_, d)| *d < 17.)
                .map(|(i, _)| i)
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
                    ..
                } = event
                {
                    if *pressed {
                        press = Some(*pos);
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
        if let Some(global) = press
            && response.enabled()
            && ui.ctx().layer_id_at(global) == Some(response.layer_id)
            && response.interact_rect.contains(local(global))
            && let Some(index) = nearest(local(global))
        {
            let pointer = local(global);
            self.dragging = Some(Drag {
                index,
                pointer,
                start_scale: scale,
                scale,
            });
            self.length_scale =
                f32::from(super::displayed_measure(spec, VisualMeasure::BodyLength))
                    / self.points[0].distance(self.points[1]).max(0.001);
        }
        if let Some(drag) = &mut self.dragging
            && let Some(p) = pointer.map(local)
        {
            let i = drag.index;
            let dt = if down && press.is_none() { dt } else { 0. };
            let point = self.points[i] + drag.advance(p, area, dt);
            if self.points[i] != point {
                self.points[i] = point;
                self.edited[i] = true;
                // Zoom out in this frame, before drawing either the image or the
                // overlay. Keep this zoom until release so dragging back is stable.
                scale = scale.min(fit(&self.points, area.shrink(9.)));
                drag.scale = scale;
                match group_of(i) {
                    1 => {
                        self.fit_body(spec, i);
                        if i <= 1 {
                            self.rebase_fins(spec);
                        }
                    }
                    2 => self.fit_fin(spec, 4),
                    3 => self.fit_fin(spec, 3),
                    part => self.fit_fin(spec, part - 4),
                }
                ui.ctx().request_repaint();
            }
        }
        if self.dragging.is_some() && !down {
            self.dragging = None;
            scale = fit(&self.points, frame);
            ui.ctx().request_repaint();
        }
        paint(scale);
        let active = self.dragging.as_ref().map(|d| d.index).or(hover);
        let points = self.points.map(|p| center + (p - origin) * scale);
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
        for (index, ids) in FIN_POINTS.into_iter().enumerate() {
            let [base, rear, tip, front] = ids;
            if !visible(tip) {
                continue;
            }
            if index >= 3 {
                let color = guide_color(tip);
                let rim =
                    crate::fish_art::fan_outline(ids.map(|i| points[i].to_vec2()), index == 3)
                        .map(|p| p.to_pos2());
                painter.add(egui::Shape::line(
                    rim.to_vec(),
                    (3., Color32::from_black_alpha(140)),
                ));
                painter.add(egui::Shape::line(rim.to_vec(), (1.5, color)));
                for at in [rear, tip, front] {
                    painter
                        .line_segment([points[base], points[at]], (1., color.gamma_multiply(0.55)));
                }
            } else {
                for at in [rear, tip, front] {
                    line(base, at);
                }
                line(rear, tip);
                line(tip, front);
            }
        }
        for (i, p) in points.into_iter().enumerate() {
            if !visible(i) {
                continue;
            }
            painter.circle_filled(
                p,
                if active == Some(i) { 7. } else { 5. },
                Color32::from_rgb(8, 28, 34),
            );
            painter.circle_stroke(
                p,
                if active == Some(i) { 7. } else { 5. },
                (2., guide_color(i)),
            );
        }
        if let Some(index) = active {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
            response.on_hover_text(guide_label(index));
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
                "Щёлкните на фото, чтобы взять цвет.",
                "Click the photo to sample a colour.",
            )
        } else if self.points[0].distance(self.points[1]) < 0.001 {
            pick(
                "Разведите точки рта и основания хвоста.",
                "Separate the mouth and tail base.",
            )
        } else {
            pick(
                "Тяните точки за фото. Удерживайте у края панели, чтобы двигать дальше.",
                "Drag points beyond the photo. Hold at the panel edge to keep extending.",
            )
        }
    }
}
