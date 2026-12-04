use super::*;
use fish_art::BroodAge;

impl LineSession {
    pub(super) fn birth_appearance_comparison(
        &self,
        ui: &mut Ui,
        id: FishId,
        sex: Sex,
        after: Appearance,
        age: BroodAge,
        time: f32,
    ) {
        let Some(before) = self.book.appearance_before_birth_variation(id) else {
            return;
        };
        crate::appearance::collapsing_wrapped_with_id(ui, egui::Id::new(("birth-appearance-comparison", id)), pick(
            "Сравнить до и после изменения",
            "Compare before and after the change",
        ), |ui| {
            small(ui, pick(
                "Исходный вид рассчитан по сохранённой копии гена. В этом возрасте изменение может ещё не проявиться.",
                "The original appearance is reconstructed from the saved gene copy. The change may not be visible at this age yet.",
            ));
            portraits(ui, sex, before, after, age, time);
        });
    }
}

fn portraits(
    ui: &mut Ui,
    sex: Sex,
    before: Appearance,
    after: Appearance,
    age: BroodAge,
    time: f32,
) {
    let available = ui.available_width();
    let wide = available >= 530.;
    let width = if wide {
        (available - ui.spacing().item_spacing.x) * 0.5
    } else {
        available
    };
    let view = vec2(width, (width * 0.34).clamp(90., 150.));
    // Fit the adult portraits so the same scale also shows growth at earlier ages.
    let size = fish_art::line_portrait_limit(sex, before, view).min(
        fish_art::line_portrait_limit(sex, after, view),
    ) * 0.90;
    let panels = [
        (pick("Исходная копия", "Original copy"), before),
        (pick("После изменения", "After the change"), after),
    ];
    let draw = |ui: &mut Ui, (label, look)| {
        ui.strong(label);
        let (rect, _) = ui.allocate_exact_size(view, egui::Sense::hover());
        if ui.is_rect_visible(rect) {
            let painter = ui.painter_at(rect);
            aquarium::observation_water(&painter, rect, time);
            fish_art::line_portrait_at_age(&painter, sex, look, rect.center(), size, time, age);
        }
    };
    if wide {
        ui.columns(2, |columns| {
            for (column, panel) in columns.iter_mut().zip(panels) {
                draw(column, panel);
            }
        });
    } else {
        for panel in panels {
            draw(ui, panel);
        }
    }
}
