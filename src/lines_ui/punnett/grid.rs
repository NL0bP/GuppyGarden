use super::{Marker, Square, Ui, egui, percent};
use egui::{Color32, FontId, Galley, Painter, Rect, Stroke, StrokeKind, vec2};
use guppy_garden::localization::text as tr;
use std::sync::Arc;

pub(super) const CELL: Color32 = Color32::from_rgb(25, 48, 57);
pub(super) const BORDER: Color32 = Color32::from_rgb(68, 99, 106);
pub(super) const ACCENT: Color32 = Color32::from_rgb(148, 229, 198);
const HEADER: Color32 = Color32::from_rgb(32, 67, 74);
const TEXT: Color32 = Color32::from_rgb(234, 245, 241);
const MUTED: Color32 = Color32::from_rgb(180, 202, 203);
const PAD: f32 = 10.;

struct Tile {
    width: f32,
    header: bool,
    title: Arc<Galley>,
    note: Arc<Galley>,
    probability: Option<Arc<Galley>>,
}

impl Tile {
    fn layout(
        p: &Painter,
        width: f32,
        title: &str,
        note: &str,
        probability: Option<String>,
    ) -> Self {
        let usable = width - 2. * PAD - 3.;
        let line = |s: &str, size, color| {
            p.layout(s.to_owned(), FontId::proportional(size), color, usable)
        };
        let header = probability.is_none();
        Self {
            width,
            header,
            title: line(
                title,
                if header { 17. } else { 21. },
                if header { ACCENT } else { TEXT },
            ),
            note: line(note, 13., MUTED),
            probability: probability.map(|s| line(&s, 15., ACCENT)),
        }
    }

    fn height(&self) -> f32 {
        let third = self.probability.as_ref().map_or(0., |g| g.size().y + 4.);
        (2. * PAD + self.title.size().y + self.note.size().y + 4. + third + 2.)
            .max(if self.header { 62. } else { 86. })
    }

    fn paint(&self, p: &Painter, body: Rect) {
        p.rect(
            body,
            3.,
            if self.header { HEADER } else { CELL },
            Stroke::new(1_f32, BORDER),
            StrokeKind::Inside,
        );
        let mut start = body.min + vec2(PAD, PAD);
        p.galley(start, self.title.clone(), TEXT);
        start.y += self.title.size().y + 3.;
        p.galley(start, self.note.clone(), MUTED);
        if let Some(odds) = &self.probability {
            p.galley(
                egui::pos2(start.x, body.bottom() - PAD - odds.size().y),
                odds.clone(),
                ACCENT,
            );
        }
    }
}

pub(super) fn matrix(ui: &mut Ui, square: &Square, marker: Marker) -> Option<usize> {
    let columns = square.paternal.len();
    let available = ui.available_width();
    let width = if columns <= 2 {
        available.clamp(310., 706.)
    } else {
        available.clamp(646., 1000.)
    };
    let header_width = (width * 0.205).clamp(90., 146.);
    let cell_width = (width - header_width) / columns as f32;
    let p = ui.painter();
    let maternal_sum = square.maternal.iter().map(|g| g.weight).sum();
    let paternal_sum = square.paternal.iter().map(|g| g.weight).sum();
    let mut top = vec![Tile::layout(
        p,
        header_width,
        tr("Гаметы"),
        tr("родителей"),
        None,
    )];
    for gamete in &square.paternal {
        top.push(Tile::layout(
            p,
            cell_width,
            &gamete.label(marker),
            &guppy_garden::localized_format!(
                "Отец · {}",
                "Father · {}",
                percent(gamete.weight, paternal_sum)
            ),
            None,
        ));
    }
    let mut rows = vec![top];
    for (i, a) in square.maternal.iter().enumerate() {
        let mut row = vec![Tile::layout(
            p,
            header_width,
            &a.label(marker),
            &guppy_garden::localized_format!(
                "Мать · {}",
                "Mother · {}",
                percent(a.weight, maternal_sum)
            ),
            None,
        )];
        for (j, b) in square.paternal.iter().enumerate() {
            let cell = &square.cells[i * columns + j];
            row.push(Tile::layout(
                p,
                cell_width,
                &cell.genotype,
                &cell.phenotype,
                Some(percent(a.weight * b.weight, square.total)),
            ));
        }
        rows.push(row);
    }
    let heights = rows
        .iter()
        .map(|row| row.iter().map(Tile::height).fold(0., f32::max))
        .collect::<Vec<_>>();
    ui.label(guppy_garden::localized_format!(
        "Нажмите на клетку с генотипом малька, чтобы увидеть, что передал каждый родитель и как рассчитан шанс.",
        "Select a fry's genotype cell to see what each parent passed on and how the chance was calculated."
    ));
    if width > available + 2. {
        ui.weak(tr(
            "Прокрутите решётку вбок, чтобы увидеть остальные гаметы.",
        ));
    }
    egui::ScrollArea::horizontal()
        .id_salt("punnett-scroll")
        .show(ui, |ui| {
            let (canvas, _) =
                ui.allocate_exact_size(vec2(width, heights.iter().sum()), egui::Sense::hover());
            let p = ui.painter_at(canvas);
            let mut clicked = None;
            let mut y = canvas.top();
            for (i, (row, h)) in rows.iter().zip(heights).enumerate() {
                let mut x = canvas.left();
                for (j, tile) in row.iter().enumerate() {
                    let body = Rect::from_min_size(egui::pos2(x, y), vec2(tile.width - 2., h - 2.));
                    tile.paint(&p, body);
                    if !tile.header {
                        let index = (i - 1) * columns + j - 1;
                        let response = ui
                            .interact(body, ui.id().with(("cell", index)), egui::Sense::click())
                            .on_hover_cursor(egui::CursorIcon::PointingHand);
                        response.widget_info(|| {
                            egui::WidgetInfo::labeled(
                                egui::WidgetType::Button,
                                ui.is_enabled(),
                                tile.title.text(),
                            )
                        });
                        if response.hovered() || response.has_focus() {
                            p.rect_stroke(body, 3., Stroke::new(2_f32, ACCENT), StrokeKind::Inside);
                        }
                        if response.clicked() {
                            clicked = Some(index);
                        }
                    }
                    x += tile.width;
                }
                y += h;
            }
            clicked
        })
        .inner
}
