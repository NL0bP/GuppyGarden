use super::*;

use crate::fish_art::ray_layout;
pub(super) use ray_layout::COUNT as RAY_COUNT;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct RayPoint {
    pub(super) ray: usize,
    end: usize,
}

impl RayPoint {
    pub(super) fn label(self) -> String {
        let part = match self.end {
            0 => pick("основание", "base"),
            1 => pick("кончик", "tip"),
            _ => pick("изгиб", "bend"),
        };
        format!(
            "{} {} · {part}",
            pick("Луч", "Ray"),
            ray_layout::number(self.ray)
        )
    }
}

pub(super) struct RayGuides {
    pub(super) points: [[Pos2; 2]; RAY_COUNT],
    midpoints: [Pos2; RAY_COUNT],
    bounds: [[Pos2; 2]; RAY_COUNT],
    solo: bool,
}

impl RayGuides {
    pub(super) fn position(&self, point: RayPoint) -> Pos2 {
        if point.end == 2 {
            self.midpoints[point.ray]
        } else {
            self.points[point.ray][point.end]
        }
    }

    pub(super) fn ray_bounds(&self, ray: usize) -> [Pos2; 2] {
        self.bounds[ray]
    }

    fn extent_points(&self) -> impl Iterator<Item = &Pos2> {
        self.bounds.iter().flatten()
    }

    pub(super) fn nearest(
        &self,
        p: Pos2,
        selected: usize,
        scale: f32,
        visible: Rect,
    ) -> Option<RayPoint> {
        // Several rays can share a socket. Within the selected handle's
        // visible ring its number breaks the tie, even after zooming out.
        let mut nearest = None;
        let mut best = 15.;
        for (ray, ends) in self.points.iter().enumerate() {
            if self.solo && ray != selected {
                continue;
            }
            for (end, point) in ends.iter().enumerate() {
                if !visible.contains(*point) {
                    continue;
                }
                let distance = p.distance(*point) * scale;
                let score = if ray == selected && distance <= 6. {
                    distance - 7.
                } else {
                    distance
                };
                if score < best {
                    nearest = Some(RayPoint { ray, end });
                    best = score;
                }
            }
        }
        let midpoint = self.midpoints[selected];
        if visible.contains(midpoint) {
            let distance = p.distance(midpoint) * scale;
            let score = if distance <= 7. { distance - 8. } else { distance };
            if score < best {
                nearest = Some(RayPoint { ray: selected, end: 2 });
            }
        }
        nearest
    }

    pub(super) fn paint(
        &self,
        painter: &egui::Painter,
        surface: &FinSurface,
        color: Color32,
        selected: usize,
        active: Option<RayPoint>,
    ) {
        let dark = Color32::from_rgb(8, 28, 34);
        let selected_line = Color32::WHITE;
        let points = surface.handles().map(|ends| ends.map(|p| p.to_pos2()));
        // Keep the selected ray above all adjacent sockets.
        let order = (0..points.len())
            .filter(|&i| !self.solo && i != selected)
            .chain([selected]);
        for i in order.clone() {
            let focus = i == selected || active.is_some_and(|p| p.ray == i);
            let ink = if focus {
                selected_line
            } else {
                color.gamma_multiply(0.78)
            };
            let path: Vec<_> = surface.path(i).map(|p| p.to_pos2()).collect();
            painter.add(egui::Shape::line(
                path.clone(),
                (if focus { 4. } else { 2.5 }, Color32::from_black_alpha(155)),
            ));
            painter.add(egui::Shape::line(path, (if focus { 2. } else { 1. }, ink)));
        }
        for i in order {
            for (end, p) in points[i].into_iter().enumerate() {
                let hot = active == Some(RayPoint { ray: i, end });
                let r = if hot {
                    7.
                } else if i == selected {
                    5.5
                } else {
                    3.5
                };
                let edge = if i == selected || hot {
                    selected_line
                } else {
                    color
                };
                painter.circle_filled(p, r, dark);
                painter.circle_stroke(p, r, (if i == selected || hot { 2. } else { 1.5 }, edge));
                if end == 0 {
                    painter.circle_filled(p, r * 0.48, edge);
                }
            }
        }
        let mid = surface.midpoints()[selected].to_pos2();
        let hot = active == Some(RayPoint { ray: selected, end: 2 });
        let r = if hot { 8. } else { 6.5 };
        painter.add(egui::Shape::convex_polygon(
            [vec2(-r, 0.), vec2(0., -r), vec2(r, 0.), vec2(0., r)]
                .map(|delta| mid + delta).to_vec(),
            dark,
            (2., selected_line),
        ));
        let [base, tip] = points[selected];
        let clip = painter.clip_rect();
        if !clip.contains(tip) || clip.width() < 20. || clip.height() < 20. {
            return;
        }
        let bounds = clip.shrink(10.);
        let away = (tip - base).normalized();
        let at = [away, away.rot90(), -away.rot90(), -away]
            .into_iter()
            .map(|direction| tip + direction * 19.)
            .find(|&p| bounds.contains(p) && points.iter().flatten().all(|q| p.distance(*q) > 14.))
            .unwrap_or_else(|| bounds.clamp(tip + vec2(16., -16.)));
        painter.circle_filled(at, 9., dark);
        painter.text(
            at,
            egui::Align2::CENTER_CENTER,
            ray_layout::number(selected).to_string(),
            egui::FontId::proportional(12.),
            Color32::WHITE,
        );
    }
}

impl Photo {
    // On the first fit only, refine a detected free edge against the
    // bitmap. A folded ventral fin is not evidence for the open shape.
    pub(super) fn trace_free_edge(&self, spec: &mut GenotypeSpec, index: usize) {
        let Some(bg) = silhouette::plain_background(&self.image) else {
            return;
        };
        let Ok(genome) = spec.build() else { return };
        let look = genome.appearance(spec.sex);
        let (axis, up) = axes(self.points[0], self.points[1]);
        if axis.length_sq() < 1. {
            return;
        }
        let guides = self.handles_for_fin(index, spec.sex, [axis, up], &look);
        let inside = |p: Pos2| {
            if p.x < 0. || p.y < 0. {
                return false;
            }
            self.image
                .get_pixel_checked(p.x as u32, p.y as u32)
                .is_some_and(|rgb| (0..3).any(|i| rgb[i].abs_diff(bg[i]) > 40))
        };
        for (ray, [root, tip]) in guides.points.into_iter().enumerate() {
            if look.fin_ray(index, ray).is_some() {
                continue;
            }
            let delta = tip - root;
            let len = delta.length();
            if len < 12. {
                continue;
            }
            let direction = delta / len;
            let edge = |offset: f32| {
                let at = |s: f32| inside(root + direction * s + direction.rot90() * offset);
                // Only a continuous foreground ending in a clean transition
                // is usable. Ignore separated fins, text and borders.
                if !at(len * 0.68) {
                    return None;
                }
                let mut run = 0;
                for n in (len * 0.68) as usize..=(len * 1.30) as usize {
                    if at(n as f32) {
                        run = 0;
                    } else {
                        run += 1;
                    }
                    if run == 3 {
                        return Some((n - 2) as f32);
                    }
                }
                None
            };
            let (Some(a), Some(b), Some(c)) = (edge(-1.), edge(0.), edge(1.)) else {
                continue;
            };
            let mut hits = [a, b, c];
            hits.sort_by(f32::total_cmp);
            if hits[2] - hits[0] > len * 0.10 + 3. {
                continue;
            }
            let adjustment = direction * (hits[1] - len);
            let d =
                [axis, up].map(|v| (1000. * adjustment.dot(v) / axis.length_sq()).round() as i32);
            if d != [0, 0] {
                spec.set_fin_ray(index, ray, Some([[0, 0], d]));
            }
        }
    }

    pub(super) fn selected_fin(&self) -> Option<usize> {
        match self.group {
            2 => Some(4),
            3 => Some(3),
            4..=6 => Some(self.group - 4),
            _ => None,
        }
    }

    pub(super) fn ray_guides(&self, sex: Sex, look: &Appearance) -> Option<RayGuides> {
        if self.mode != Mode::Outline || !self.edit_rays {
            return None;
        }
        let index = self.selected_fin()?;
        let (axis, up) = axes(self.points[0], self.points[1]);
        if axis.length_sq() < 1e-6 {
            return None;
        }
        Some(self.handles_for_fin(index, sex, [axis, up], look))
    }

    fn handles_for_fin(
        &self,
        index: usize,
        sex: Sex,
        frame: [egui::Vec2; 2],
        look: &Appearance,
    ) -> RayGuides {
        let landmarks = FIN_POINTS[index].map(|i| self.points[i].to_vec2());
        let surface = FinSurface::new(landmarks, index, sex, frame, look);
        RayGuides {
            points: surface.handles().map(|ends| ends.map(|p| p.to_pos2())),
            midpoints: surface.midpoints().map(|p| p.to_pos2()),
            bounds: std::array::from_fn(|ray| {
                let mut bounds = Rect::NOTHING;
                for p in surface.path(ray) {
                    bounds.extend_with(p.to_pos2());
                }
                [bounds.min, bounds.max]
            }),
            solo: self.solo_ray,
        }
    }

    // Leaving ray mode must not crop an edited fin out of the outline.
    pub(super) fn guide_scale(
        &self,
        sex: Sex,
        look: &Appearance,
        rays: Option<&RayGuides>,
        bounds: Rect,
    ) -> f32 {
        let size = self.texture.size_vec2();
        let origin = (size * 0.5).to_pos2();
        let include = |extent: egui::Vec2, p: &Pos2| extent.max((*p - origin).abs() * 2.);
        let mut extent = self.points.iter().fold(size, include);
        if self.group == 1 {
            for (_, point) in self.profile(*look, sex).positions() {
                extent = include(extent, &point);
            }
        }
        if let Some(rays) = rays {
            extent = rays.extent_points().fold(extent, include);
        } else if self.mode == Mode::Outline {
            let (axis, up) = axes(self.points[0], self.points[1]);
            for index in 0..FIN_POINTS.len() {
                if (self.group == 0 || self.selected_fin() == Some(index))
                    && (0..RAY_COUNT).any(|r| {
                        look.fin_ray(index, r).is_some() || look.fin_ray_bend(index, r).is_some()
                    })
                {
                    let guides = self.handles_for_fin(index, sex, [axis, up], look);
                    extent = guides.extent_points().fold(extent, include);
                }
            }
        }
        (bounds.width().max(1.) / extent.x).min(bounds.height().max(1.) / extent.y)
    }

    // The first nine slots predate the six optional midpoints. In old files
    // a missing midpoint follows the smooth curve between its neighbours.
    fn expanded_offsets(source: &[[[i32; 2]; 2]; RAY_COUNT]) -> [[[i32; 2]; 2]; RAY_COUNT] {
        let mut offsets = *source;
        let first = ray_layout::ORIGINAL;
        if offsets[first..].iter().all(|&pair| pair == [[0; 2]; 2]) {
            let at = |i: usize| {
                if (1..=first).contains(&i) {
                    source[i - 1]
                } else {
                    [[0; 2]; 2]
                }
            };
            for (i, slot) in ray_layout::MIDPOINT.into_iter().enumerate() {
                let Some(slot) = slot else { continue };
                let (a, b) = (at(i), at(i + 1));
                offsets[slot] = std::array::from_fn(|end| {
                    std::array::from_fn(|axis| a[end][axis].midpoint(b[end][axis]))
                });
            }
        }
        offsets
    }

    // Work in the mouth–peduncle frame, including on mirrored and inclined
    // photographs. Keep fractions between events so slow drags do not stall.
    pub(super) fn move_ray(
        &mut self,
        spec: &mut GenotypeSpec,
        look: &Appearance,
        point: RayPoint,
        delta: egui::Vec2,
        remainder: &mut egui::Vec2,
    ) -> bool {
        let Some(index) = self.selected_fin() else {
            return false;
        };
        let (axis, up) = axes(self.points[0], self.points[1]);
        if axis.length_sq() < 1e-6 || delta == egui::Vec2::ZERO {
            return false;
        }
        let local = *remainder + vec2(delta.dot(axis), delta.dot(up)) * (1000. / axis.length_sq());
        let step = vec2(local.x.round(), local.y.round());
        *remainder = local - step;
        if step == egui::Vec2::ZERO {
            return false;
        }
        if self.from_sample[index] || look.fin_contours[index].is_none() {
            self.fit_fin(spec, index);
        }
        if point.end == 2 {
            let mut bend = look.fin_ray_bend(index, point.ray).unwrap_or_default();
            bend[0] = bend[0].saturating_add(step.x as i32);
            bend[1] = bend[1].saturating_add(step.y as i32);
            spec.set_fin_ray_bend(index, point.ray, Some(bend));
            return true;
        }
        let first = ray_layout::ORIGINAL;
        let mut offsets = if point.ray >= first {
            Self::expanded_offsets(&look.fin_rays[index])
        } else {
            look.fin_rays[index]
        };
        let [x, y] = &mut offsets[point.ray][point.end];
        *x = x.saturating_add(step.x as i32);
        *y = y.saturating_add(step.y as i32);
        if point.ray >= first && offsets[first..].iter().all(|&pair| pair == [[0; 2]; 2]) {
            // An all-zero extension means "interpolate" in existing fish files.
            // If that would move the point, use the closest representable step
            // and carry it into the next event so a slow drag can cross zero.
            if Self::expanded_offsets(&offsets) != offsets {
                let k = usize::from(step.y.abs() > step.x.abs());
                let n = step[k].signum();
                offsets[point.ray][point.end][k] = n as i32;
                remainder[k] -= n;
            }
        }
        for (ray, pair) in offsets.into_iter().enumerate() {
            if pair != look.fin_rays[index][ray] {
                spec.set_fin_ray(index, ray, Some(pair));
            }
        }
        true
    }

    pub(in crate::lines_ui::editor) fn ray_controls(
        &mut self,
        ui: &mut Ui,
        spec: &mut GenotypeSpec,
    ) -> bool {
        if !self.edit_rays || self.hide_guides || self.mode != Mode::Outline {
            return false;
        }
        let Some(index) = self.selected_fin() else {
            return false;
        };
        let Ok(genome) = spec.build() else {
            return false;
        };
        let look = self.guide_look(genome.appearance(spec.sex));
        let Some(guides) = self.ray_guides(spec.sex, &look) else {
            return false;
        };
        let (axis, up) = axes(self.points[0], self.points[1]);
        let unit = axis.length() / 100.;
        let ray_name = pick("Луч", "Ray");
        let previous = self.selected_ray;
        let ray_angle = |vector: egui::Vec2| {
            if vector == egui::Vec2::ZERO {
                0.
            } else {
                vector.dot(up).atan2(-vector.dot(axis)).to_degrees()
            }
        };
        let ray_label = |ray| {
            let number = ray_layout::number(ray);
            if look.fin_ray(index, ray).is_some() || look.fin_ray_bend(index, ray).is_some() {
                format!("{number} •")
            } else {
                number.to_string()
            }
        };
        let select = |ui: &mut Ui, selected: &mut usize| {
            for ray in ray_layout::ORDER {
                let [base, tip] = guides.points[ray];
                let vector = tip - base;
                let length = vector.length() / unit;
                let angle = ray_angle(vector);
                let mut hint = format!("{ray_name} {} · {length:.1}% · {angle:.1}°", ray_layout::number(ray));
                if look.fin_ray(index, ray).is_some() {
                    hint.push_str(pick("\nИзменены концы", "\nAdjusted endpoints"));
                }
                if look.fin_ray_bend(index, ray).is_some() {
                    hint.push_str(pick("\nИзменён изгиб", "\nAdjusted bend"));
                }
                ui.selectable_value(selected, ray, ray_label(ray)).on_hover_text(hint);
            }
        };
        let (mut back, mut forward) = if !ui.ctx().wants_keyboard_input()
            && self.dragging.is_none()
        {
            ui.input_mut(|input| {
                (
                    input.consume_key(egui::Modifiers::NONE, egui::Key::ArrowLeft),
                    input.consume_key(egui::Modifiers::NONE, egui::Key::ArrowRight),
                )
            })
        } else {
            (false, false)
        };
        // Leave space for length, angle and the two bend coordinates.
        let width = ui.available_size_before_wrap().x;
        if width >= 1120. {
            ui.label(ray_name);
            select(ui, &mut self.selected_ray);
        } else {
            if width >= 485. {
                back |= ui.button("←")
                    .on_hover_text(pick("Предыдущий луч · ←", "Previous ray · ←"))
                    .clicked();
            }
            egui::ComboBox::from_id_salt("photo-ray")
                .width(88.)
                .selected_text(format!(
                    "{ray_name} {}",
                    ray_label(self.selected_ray)
                ))
                .show_ui(ui, |ui| select(ui, &mut self.selected_ray))
                .response
                .on_hover_text(pick(
                    "• — луч с индивидуальной настройкой. Переключайте лучи клавишами ← и →.",
                    "• marks an adjusted ray. Use ← and → to switch rays.",
                ));
            if width >= 485. {
                forward |= ui.button("→")
                    .on_hover_text(pick("Следующий луч · →", "Next ray · →"))
                    .clicked();
            }
        }
        if back != forward {
            let current = ray_layout::number(self.selected_ray) - 1;
            let step = if forward { 1 } else { RAY_COUNT - 1 };
            self.selected_ray = ray_layout::ORDER[(current + step) % RAY_COUNT];
        }
        let ray = self.selected_ray;
        let [base, tip] = guides.points[ray];
        self.reveal_ray |= ray != previous;
        let vector = tip - base;
        let mut length = vector.length() / unit;
        let mut angle = ray_angle(vector);
        let changed = ui.push_id(("ray", index, ray), |ui| {
            let label = ui.label(pick("Длина", "Length"));
            let resized = ui.add(
                egui::DragValue::new(&mut length)
                    .speed(0.1)
                    .fixed_decimals(1)
                    .range(0.0..=f32::INFINITY)
                    .update_while_editing(false)
                    .suffix("%"),
            )
            .labelled_by(label.id)
            .on_hover_text(pick(
                "Длина в процентах корпуса. Потяните число или щёлкните для точного ввода.",
                "Percent of body length. Drag the value or click to type it.",
            ))
            .changed();
            let label = ui.label(pick("Угол", "Angle"));
            let rotated = ui.add_enabled(
                vector != egui::Vec2::ZERO,
                egui::DragValue::new(&mut angle)
                    .speed(0.5)
                    .fixed_decimals(1)
                    .update_while_editing(false)
                    .suffix("°"),
            )
            .labelled_by(label.id)
            .on_hover_text(pick(
                "Поворот вокруг основания луча. 0° направлен к хвосту, +90° к спине, −90° к брюшку.",
                "Rotate about the base. 0° points to the tail, +90° to the back, −90° to the belly.",
            ))
            .changed();
            resized || rotated
        }).inner;
        if changed {
            let (sin, cos) = angle.to_radians().sin_cos();
            let delta = (up * sin - axis * cos) * (length / 100.) - vector;
            let mut remainder = egui::Vec2::ZERO;
            self.reveal_ray |=
                self.move_ray(spec, &look, RayPoint { ray, end: 1 }, delta, &mut remainder);
        }
        let old_bend = look.fin_ray_bend(index, ray).unwrap_or_default();
        let mut bend = old_bend.map(|value| value as f64 / 10.);
        let bend_changed = ui.push_id(("bend", index, ray), |ui| {
            let mut changed = false;
            for i in 0..2 {
                let label = if i == 0 { pick("Изгиб X", "Bend X") } else { pick("Изгиб Y", "Bend Y") };
                changed |= ui.horizontal(|ui| {
                    let label = ui.label(label);
                    ui.add(
                        egui::DragValue::new(&mut bend[i])
                            .speed(0.1)
                            .fixed_decimals(1)
                            .update_while_editing(false)
                            .suffix("%"),
                    )
                    .labelled_by(label.id)
                }).inner
                .on_hover_text(pick(
                    "Смещение середины луча в процентах корпуса. X — к голове, Y — к спине. Ромб на луче можно тянуть мышью.",
                    "Midpoint offset as a percentage of body length. X points to the head, Y to the back. Drag the diamond on the ray to bend it.",
                ))
                .changed();
            }
            changed
        }).inner;
        let bend_offset = bend.map(|value| (value * 10.).round() as i32);
        if bend_changed && bend.iter().all(|v| v.is_finite()) && bend_offset != old_bend {
            if self.from_sample[index] || look.fin_contours[index].is_none() {
                self.fit_fin(spec, index);
            }
            spec.set_fin_ray_bend(index, ray, Some(bend_offset));
            self.reveal_ray = true;
        }
        if ui.button(pick("К лучу", "Focus ray"))
            .on_hover_text(pick(
                "Показать выбранный луч целиком, включая изгиб.",
                "Frame the entire selected ray, including its bend.",
            ))
            .clicked()
        {
            self.camera = Camera::FocusRay(guides.ray_bounds(ray));
            ui.ctx().request_repaint();
        }
        if ui.add_enabled(
            look.fin_ray_bend(index, ray).is_some(),
            egui::Button::new(pick("Сбросить изгиб", "Reset bend")),
        ).on_hover_text(pick(
            "Убрать изгиб выбранного луча, сохранив положение его основания и кончика.",
            "Remove this ray's bend while keeping its base and tip in place.",
        )).clicked() {
            spec.set_fin_ray_bend(index, ray, None);
            self.reveal_ray = true;
        }
        if ui
            .add_enabled(
                look.fin_ray(index, ray).is_some() || look.fin_ray_bend(index, ray).is_some(),
                egui::Button::new(pick("Сбросить луч", "Reset ray")),
            )
            .on_hover_text(pick(
                "Вернуть основание, кончик и изгиб выбранного луча на исходный контур.",
                "Restore this ray's base, tip and bend to the original outline.",
            ))
            .clicked()
        {
            if self.from_sample[index] {
                self.fit_fin(spec, index);
            }
            spec.set_fin_ray(index, ray, None);
            spec.set_fin_ray_bend(index, ray, None);
            self.reveal_ray = true;
        }
        true
    }
}
