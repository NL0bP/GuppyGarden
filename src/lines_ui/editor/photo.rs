use super::{
    ColorRegion, DorsalForm, GenotypeSpec, Sex, TailForm, VisualMeasure, egui, set_displayed_measure,
    silhouette,
};
use egui::{Color32, Pos2, Rect, Ui, pos2, vec2};
use guppy_garden::localization::pick;
use image::RgbImage;

pub(super) struct Photo {
    image: RgbImage,
    texture: egui::TextureHandle,
    points: [Pos2; 11],
    dragging: Option<usize>,
    detected: bool,
    pub(super) guides: bool,
}

const LABELS: [(&str, &str); 11] = [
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
    ("Передняя кромка спинного плавника", "Leading edge of dorsal fin"),
];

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
        Self {
            image,
            texture,
            points,
            dragging: None,
            detected: found.is_some(),
            guides: true,
        }
    }

    pub(super) fn faces_left(&self) -> bool {
        self.points[0].x < self.points[1].x
    }

    pub(super) fn reflect_guides(&mut self) {
        for p in &mut self.points {
            p.x = self.image.width() as f32 - p.x;
        }
        self.detected = false;
    }

    // Work in the fish's frame so a tilted or mirrored photograph yields the same ratios.
    fn measures(&self) -> Option<[(VisualMeasure, u8); 5]> {
        let [mouth, root, back, belly, top, bottom, origin, tip, edge, peak, shoulder] = self.points;
        let length = mouth.distance(root);
        if length < 8. {
            return None;
        }
        let axis = (mouth - root) / length;
        let normal = axis.rot90() * axis.x.signum();
        let pct = |d: f32| (100. * d.abs() / length).round() as u8;
        let upper = root - top;
        let lower = root - bottom;
        let angle = upper
            .normalized()
            .dot(lower.normalized())
            .clamp(-1., 1.)
            .acos()
            .to_degrees();
        let depth = (belly - back).dot(normal);
        let up = normal * -depth.signum();
        let height = (peak - origin).dot(up);
        let reach = |p: Pos2| (origin - p).dot(axis);
        let span = (origin - tip).dot(axis);
        if (root - edge).dot(axis) <= 0.
            || upper.dot(axis) <= 0.
            || lower.dot(axis) <= 0.
            || upper.dot(normal) * lower.dot(normal) >= 0.
            || depth.abs() < 2.
            || height < 1.
            || reach(peak) < 0.
            || reach(peak) > span
            || reach(shoulder) < 0.
            || reach(shoulder) > reach(peak)
            || (shoulder - origin).dot(up) < 0.
            || span < 1.
            || axis.x.abs() < 0.3
        {
            return None;
        }
        Some([
            (VisualMeasure::BodyDepth, pct(depth)),
            (VisualMeasure::TailLength, pct((root - edge).dot(axis))),
            (VisualMeasure::TailAngle, angle.round() as u8),
            (VisualMeasure::DorsalHeight, pct(height)),
            (VisualMeasure::DorsalLength, pct(span)),
        ])
    }

    pub(super) fn fit(&self, spec: &mut GenotypeSpec) -> bool {
        let Some(values) = self.measures() else {
            return false;
        };
        // A broad, nearly straight trailing edge is a delta. Keep unusual outlines
        // (e.g. swords) selected by the breeder instead of trying to infer them.
        let current = spec.build().map(|g| g.appearance(spec.sex).tail_form);
        if matches!(
            current,
            Ok(TailForm::Fan | TailForm::Round | TailForm::Triangle | TailForm::AcuteFan)
        ) {
            let [mouth, root, _, _, top, bottom, _, _, edge, ..] = self.points;
            let axis = (mouth - root).normalized();
            let rounded = (top.lerp(bottom, 0.5) - edge).dot(axis) > 0.11 * root.distance(edge);
            spec.set_tail_form(match (rounded, values[1].1, values[2].1) {
                (true, 0..=34, _) => TailForm::Round,
                (true, _, _) => TailForm::Fan,
                (_, _, 0..=48) => TailForm::AcuteFan,
                _ => TailForm::Triangle,
            });
        }
        // Match relative contour samples in the fish frame, independent of photo scale.
        let [mouth, root, back, belly, _, _, origin, rear, _, peak, shoulder] = self.points;
        let axis = (mouth - root).normalized();
        let normal = axis.rot90();
        let up = normal * (back - belly).dot(normal).signum();
        let span = (origin - rear).dot(axis);
        let height = (peak - origin).dot(up);
        let peak_q = (peak - rear).dot(axis) / span;
        let shoulder_q = (shoulder - rear).dot(axis) / span;
        let shoulder_h = (shoulder - origin).dot(up) / height;
        let rear_h = (rear - origin).dot(up) / height;
        let score = |form: DorsalForm| {
            let profile = |q| form.height_profile(q);
            let max_h = (0..=32).map(|i| profile(i as f32 / 32.)).fold(0., f32::max);
            (1. - profile(peak_q) / max_h).powi(2)
                + (shoulder_h - profile(shoulder_q) / max_h).powi(2)
                + (rear_h - profile(0.) / max_h).powi(2)
                + (height / span - max_h * 0.65).powi(2) * 0.25
        };
        if let Some(form) = DorsalForm::ALL.iter().copied()
            .filter(|f| *f != DorsalForm::Natural)
            .min_by(|a, b| score(*a).total_cmp(&score(*b)))
        {
            spec.set_dorsal_form(form);
        }
        for (m, v) in values {
            set_displayed_measure(spec, m, v);
        }
        true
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
        let [mouth, root, back, belly, top, bottom, origin, tip, _, peak, _] = self.points;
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

    pub(super) fn draw(&mut self, ui: &mut Ui, area: Rect) -> Option<[u8; 3]> {
        let painter = ui.painter_at(area);
        painter.rect_filled(area, 6., Color32::from_rgb(6, 23, 29));
        let size = self.texture.size_vec2();
        // Keep the same photo framing when switching between guides and the sampler.
        let frame = area.shrink2(vec2(area.width() * 0.055, area.height() * 0.10));
        let scale = (frame.width() / size.x)
            .min(frame.height() / size.y)
            .max(0.001);
        let rect = Rect::from_center_size(area.center(), size * scale);
        painter.image(
            self.texture.id(),
            rect,
            Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
            Color32::WHITE,
        );
        let screen = |p: Pos2| area.shrink(9.).clamp(rect.min + p.to_vec2() * scale);
        let response = ui.interact(
            area,
            ui.id().with("reference-image"),
            egui::Sense::click_and_drag(),
        );
        let local = |p: Pos2| ((p - rect.min) / scale).to_pos2();
        if !self.guides {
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
        let nearest = |p: Pos2| {
            self.points
                .iter()
                .enumerate()
                .map(|(i, &point)| (i, screen(point).distance(p)))
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .filter(|(_, d)| *d < 17.)
                .map(|(i, _)| i)
        };
        let hover = response.hover_pos().and_then(nearest);
        if response.drag_started() {
            self.dragging = ui.input(|i| i.pointer.press_origin()).and_then(nearest);
        }
        if response.drag_stopped() {
            self.dragging = None;
        }
        if response.dragged()
            && let (Some(i), Some(p)) = (self.dragging, response.interact_pointer_pos())
        {
            self.points[i] = local(area.shrink(9.).clamp(p));
        }
        let active = self.dragging.or(hover);
        let points = self.points.map(screen);
        let accent = Color32::from_rgb(78, 241, 207);
        for (a, b) in [(0, 1), (2, 3), (1, 4), (1, 5), (1, 8), (6, 7), (6, 9), (6, 10), (7, 9), (9, 10)] {
            painter.line_segment(
                [points[a], points[b]],
                (2.5, Color32::from_black_alpha(140)),
            );
            let color = if matches!(a, 6 | 7 | 9) { Color32::GOLD } else { accent };
            painter.line_segment([points[a], points[b]], (1., color));
        }
        for (i, p) in points.into_iter().enumerate() {
            painter.circle_filled(
                p,
                if active == Some(i) { 7. } else { 5. },
                Color32::from_rgb(8, 28, 34),
            );
            painter.circle_stroke(
                p,
                5.,
                (
                    2.,
                    if matches!(i, 6 | 7 | 9 | 10) {
                        Color32::GOLD
                    } else {
                        accent
                    },
                ),
            );
        }
        if let Some(index) = active {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
            let (ru, en) = LABELS[index];
            response.on_hover_text(pick(ru, en));
        }
        None
    }

    pub(super) fn hint(&self) -> &'static str {
        if !self.guides {
            pick(
                "Щёлкните на фото, чтобы взять цвет.",
                "Click the photo to sample a colour.",
            )
        } else if self.measures().is_none() {
            pick(
                "Проверьте корпус и хвост. Золотые точки от головы к хвосту — начало, передняя кромка, вершина, задний край.",
                "Check body and tail. Gold points from head to tail — origin, leading edge, peak, trailing edge.",
            )
        } else if self.detected {
            pick(
                "Уточните точки перетаскиванием. Золотые — спинной плавник.",
                "Drag to refine. Gold points mark the dorsal fin.",
            )
        } else {
            pick(
                "Совместите точки с контуром. Золотые — спинной плавник.",
                "Align points with the outline. Gold marks the dorsal fin.",
            )
        }
    }

    pub(super) fn valid(&self) -> bool {
        self.measures().is_some()
    }
}
