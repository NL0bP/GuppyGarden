//! The camera is local to the photograph. Panning and zooming must never edit a fish.
use super::*;

#[derive(Clone, Copy)]
pub(super) struct View {
    pub(super) focus: Pos2,
    pub(super) scale: f32,
}

impl View {
    pub(super) fn project(self, area: Rect, p: Pos2) -> Pos2 {
        area.center() + (p - self.focus) * self.scale
    }

    pub(super) fn unproject(self, area: Rect, p: Pos2) -> Pos2 {
        self.focus + (p - area.center()) / self.scale
    }

    pub(super) fn reveal(&mut self, area: Rect, [base, tip]: [Pos2; 2]) {
        let frame = area.shrink(16.);
        if frame.contains(self.project(area, tip)) && frame.contains(self.project(area, base)) {
            return;
        }
        self.focus = base.lerp(tip, 0.5);
        let extent = (tip - base).abs().max(vec2(0.001, 0.001));
        self.scale = self
            .scale
            .min(frame.width() / extent.x)
            .min(frame.height() / extent.y);
    }

    // The pointer can travel beyond the editor, but the point remains in view.
    pub(super) fn follow(&mut self, area: Rect, point: Pos2) {
        let p = self.project(area, point);
        self.focus += (p - area.shrink(10.).clamp(p)) / self.scale;
    }
}

#[derive(Default)]
pub(super) enum Camera {
    #[default]
    Fit,
    FocusPart,
    FocusRay([Pos2; 2]),
    FocusPoint { point: Pos2, previous_scale: f32 },
    Manual(View),
}

impl Photo {
    pub(in crate::lines_ui::editor) fn view_controls(&mut self, ui: &mut Ui) {
        let auto = matches!(self.camera, Camera::Fit);
        let label = if auto {
            pick("Крупно", "Zoom in")
        } else {
            pick("Вписать", "Fit")
        };
        if ui.button(label)
            .on_hover_text(pick(
                "Приблизить выбранную часть или вернуть общий вид. Колесо меняет масштаб под курсором. Для сдвига тяните правой или средней кнопкой мыши.",
                "Focus on the selected part or fit the whole photo. Zoom at the pointer with the wheel. Drag with the right or middle button to pan.",
            ))
            .clicked()
        {
            self.camera = if auto { Camera::FocusPart } else { Camera::Fit };
        }
    }

    fn focus_part(&self, area: Rect, sex: Sex, look: &Appearance, fit: View) -> View {
        let mut bounds = Rect::NOTHING;
        if let Some(index) = self.selected_fin() {
            let (axis, up) = axes(self.points[0], self.points[1]);
            let frame = [axis, up];
            let fin = FIN_POINTS[index].map(|id| self.points[id].to_vec2());
            let surface = FinSurface::new(fin, index, sex, frame, look);
            for p in surface.guide() {
                bounds.extend_with(p.to_pos2());
            }
            for slot in 0..rays::RAY_COUNT {
                for p in surface.path(slot) {
                    bounds.extend_with(p.to_pos2());
                }
            }
        } else {
            if self.group == 1 {
                for (_, point) in self.profile(*look, sex).positions() {
                    bounds.extend_with(point);
                }
            }
            for (id, &p) in self.points.iter().enumerate() {
                if self.group == 0 || self.group == group_of(id) {
                    bounds.extend_with(p);
                }
            }
        }
        let size = bounds.size().max(vec2(1., 1.));
        let scale = (area.width() / size.x).min(area.height() / size.y) * 0.80;
        // With all landmarks visible, give a useful close-up even if they fill the frame.
        let minimum = if self.group == 0 { 2. } else { 1. };
        View {
            focus: bounds.center(),
            scale: scale.clamp(fit.scale * minimum, fit.scale * 64.),
        }
    }

    pub(super) fn focus_point(&mut self, point: Pos2) {
        let previous_scale = match self.camera {
            Camera::Manual(view) => view.scale,
            _ => 0.,
        };
        self.camera = Camera::FocusPoint { point, previous_scale };
    }

    pub(super) fn navigate(
        &mut self,
        response: &egui::Response,
        sex: Sex,
        look: &Appearance,
        fit: View,
    ) -> View {
        use egui::PointerButton::{Middle, Secondary};
        let area = response.rect;
        let mut view = match self.camera {
            Camera::Fit => fit,
            Camera::Manual(view) => view,
            Camera::FocusRay([min, max]) => {
                let bounds = Rect::from_min_max(min, max);
                let extent = bounds.size().max(vec2(1., 1.));
                let frame = area.shrink(16.).size().max(vec2(1., 1.));
                let view = View {
                    focus: bounds.center(),
                    scale: (frame.x / extent.x).min(frame.y / extent.y).min(fit.scale * 64.),
                };
                self.camera = Camera::Manual(view);
                view
            }
            Camera::FocusPoint { point, previous_scale } => {
                let view = View {
                    focus: point,
                    scale: previous_scale.max(fit.scale * 4.),
                };
                self.camera = Camera::Manual(view);
                view
            }
            Camera::FocusPart => {
                let view = self.focus_part(area, sex, look, fit);
                self.camera = Camera::Manual(view);
                view
            }
        };
        if self.dragging.is_some() || !response.enabled() {
            return view;
        }
        if response.dragged_by(Secondary) || response.dragged_by(Middle) {
            view.focus -= response.drag_delta() / view.scale;
            self.camera = Camera::Manual(view);
            response.ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
        } else if let Some(p) = response.hover_pos() {
            let wheel = response.ctx.input(|i| {
                if i.modifiers.command {
                    0.
                } else {
                    i.raw_scroll_delta.y
                }
            });
            if wheel != 0. {
                let scale = view.scale * (wheel * 0.005).exp();
                if scale <= fit.scale {
                    self.camera = Camera::Fit;
                    return fit;
                }
                let anchored = view.unproject(area, p);
                view.scale = scale.min(fit.scale * 64.);
                view.focus += anchored - view.unproject(area, p);
                self.camera = Camera::Manual(view);
            }
        }
        view
    }
}
