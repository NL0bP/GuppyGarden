use super::*;

pub(super) const RAY_COUNT: usize = 15;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct RayPoint {
    pub(super) ray: usize,
    end: usize,
}

impl RayPoint {
    pub(super) fn label(self) -> String {
        let part = if self.end == 0 {
            pick("основание", "base")
        } else {
            pick("кончик", "tip")
        };
        format!("{} {} · {part}", pick("Луч", "Ray"), self.ray + 1)
    }
}

pub(super) struct RayGuides {
    pub(super) points: [[Pos2; 2]; RAY_COUNT],
}

impl RayGuides {
    pub(super) fn nearest(&self, p: Pos2, selected: usize, scale: f32) -> Option<RayPoint> {
        // Several rays can share a socket. Within the selected handle's
        // visible ring its number breaks the tie, even after zooming out.
        let mut nearest = None;
        let mut best = 15.;
        for (ray, ends) in self.points.iter().enumerate() {
            for (end, point) in ends.iter().enumerate() {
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
        nearest
    }

    pub(super) fn paint(
        &self,
        painter: &egui::Painter,
        project: impl Fn(Pos2) -> Pos2,
        color: Color32,
        selected: usize,
        active: Option<RayPoint>,
    ) {
        let dark = Color32::from_rgb(8, 28, 34);
        let selected_line = Color32::WHITE;
        let points = self.points.map(|ends| ends.map(&project));
        // Keep the selected ray above all adjacent sockets.
        let order = (0..points.len())
            .filter(|&i| i != selected)
            .chain([selected]);
        for i in order.clone() {
            let focus = i == selected || active.is_some_and(|p| p.ray == i);
            let ink = if focus {
                selected_line
            } else {
                color.gamma_multiply(0.78)
            };
            painter.line_segment(
                points[i],
                (if focus { 4. } else { 2.5 }, Color32::from_black_alpha(155)),
            );
            painter.line_segment(points[i], (if focus { 2. } else { 1. }, ink));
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
        let [base, tip] = points[selected];
        let clip = painter.clip_rect();
        if clip.width() < 20. || clip.height() < 20. {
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
            (selected + 1).to_string(),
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
        let points = crate::fish_art::ray_handles(landmarks, index, sex, frame, look);
        RayGuides {
            points: points.map(|ends| ends.map(|p| p.to_pos2())),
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
        if let Some(rays) = rays {
            extent = rays.points.iter().flatten().fold(extent, include);
        } else if self.mode == Mode::Outline {
            let (axis, up) = axes(self.points[0], self.points[1]);
            for index in 0..FIN_POINTS.len() {
                if (self.group == 0 || self.selected_fin() == Some(index))
                    && (0..RAY_COUNT).any(|r| look.fin_ray(index, r).is_some())
                {
                    let guides = self.handles_for_fin(index, sex, [axis, up], look);
                    extent = guides.points.iter().flatten().fold(extent, include);
                }
            }
        }
        (bounds.width().max(1.) / extent.x).min(bounds.height().max(1.) / extent.y)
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
        let mut offsets = look.fin_ray(index, point.ray).unwrap_or_default();
        let [x, y] = &mut offsets[point.end];
        *x = x.saturating_add(step.x as i32);
        *y = y.saturating_add(step.y as i32);
        if self.from_sample[index] || look.fin_contours[index].is_none() {
            self.fit_fin(spec, index);
        }
        spec.set_fin_ray(
            index,
            point.ray,
            (offsets != [[0; 2]; 2]).then_some(offsets),
        );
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
        let axis = self.points[0] - self.points[1];
        let unit = axis.length() / 100.;
        let ray_name = pick("Луч", "Ray");
        let select = |ui: &mut Ui, selected: &mut usize| {
            for (ray, [base, tip]) in guides.points.into_iter().enumerate() {
                let length = tip.distance(base) / unit;
                ui.selectable_value(selected, ray, (ray + 1).to_string())
                    .on_hover_text(format!("{ray_name} {} · {length:.1}%", ray + 1));
            }
        };
        if ui.available_width() >= 510. {
            ui.label(ray_name);
            select(ui, &mut self.selected_ray);
        } else {
            egui::ComboBox::from_id_salt("photo-ray")
                .width(76.)
                .selected_text(format!("{ray_name} {}", self.selected_ray + 1))
                .show_ui(ui, |ui| select(ui, &mut self.selected_ray));
        }
        let ray = self.selected_ray;
        let [base, tip] = guides.points[ray];
        let mut length = tip.distance(base) / unit;
        let label = ui.label(pick("Длина", "Length"));
        let response = ui
            .push_id(("ray-length", index, ray), |ui| {
                ui.add(
                    egui::DragValue::new(&mut length)
                        .speed(0.1)
                        .fixed_decimals(1)
                        .range(0.0..=f32::INFINITY)
                        .update_while_editing(false)
                        .suffix("%"),
                )
            })
            .inner;
        if response
            .labelled_by(label.id)
            .on_hover_text(pick(
                "Длина в процентах корпуса. Потяните число или щёлкните для точного ввода.",
                "Percent of body length. Drag the value or click to type it.",
            ))
            .changed()
        {
            let direction = if base == tip { -axis } else { tip - base };
            let delta = direction.normalized() * (length * unit) - (tip - base);
            let mut remainder = egui::Vec2::ZERO;
            self.move_ray(spec, &look, RayPoint { ray, end: 1 }, delta, &mut remainder);
        }
        if ui
            .add_enabled(
                look.fin_ray(index, ray).is_some(),
                egui::Button::new(pick("Сбросить луч", "Reset ray")),
            )
            .on_hover_text(pick(
                "Вернуть оба конца выбранного луча на исходный контур.",
                "Restore both ends of this ray to the original outline.",
            ))
            .clicked()
        {
            if self.from_sample[index] {
                self.fit_fin(spec, index);
            }
            spec.set_fin_ray(index, ray, None);
        }
        true
    }
}
