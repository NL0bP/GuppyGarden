use super::{Session, features};
use crate::fish_art;
use bevy_egui::egui::{self, Align2, FontId, RichText, Stroke, vec2};
use guppy_garden::localization::text as tr;
use guppy_garden::{BROOD_SIZE, ColorModel, Fish, Garden};

const CARD_HEIGHT: f32 = 86.;

fn view_key() -> egui::Id {
    egui::Id::new("all-blond-offspring")
}

/// Return true only if the caller needs to save a newly observed batch.
pub(super) fn controls(ui: &mut egui::Ui, session: &mut Session) -> bool {
    let batch = ui
        .button(tr("Получить 24 малька"))
        .on_hover_text(tr("Четыре выводка по шесть от выбранной пары"))
        .clicked();
    if batch {
        let first = session.garden.brood_count();
        for _ in 0..4 {
            session.breed();
        }
        session.play_births(first..session.garden.brood_count());
        session.location.all_offspring = true;
    }
    if ui.button(tr("Все потомки")).clicked() {
        session.location.all_offspring = true;
    }
    batch
}

pub(super) fn show_if_open(ui: &mut egui::Ui, session: &mut Session, time: f32) -> bool {
    if !session.location.all_offspring {
        return false;
    }
    let broods = session.garden.brood_count();
    let count = broods * BROOD_SIZE;
    let order_key = view_key().with("newest-first");
    let mut newest = ui.data(|d| d.get_temp::<bool>(order_key).unwrap_or_default());
    let mut scroll_to_start = false;
    crate::appearance::control_row(ui, |ui| {
        ui.heading(tr("Все потомки"));
        ui.label(guppy_garden::localized_format!(
            "Рыб {count} · выводков {broods}",
            "{count} fish · {broods} broods"
        ));
        if ui.button(tr("Вернуться к паре")).clicked() {
            session.location.all_offspring = false;
        }
        if broods > 1 && ui.checkbox(&mut newest, tr("Сначала новые")).changed() {
            ui.data_mut(|d| d.insert_temp(order_key, newest));
            scroll_to_start = true;
        }
    });
    let width = ui.available_width();
    session
        .birth_player
        .show(ui, vec2(width, (width * 0.20).clamp(145., 195.)), time);
    if count == 0 {
        ui.label(tr("Потомки появятся после первого скрещивания."));
        return true;
    }
    ui.label(tr("Выберите рыбу для родительской пары."));
    let gap = ui.spacing().item_spacing.x;
    let columns = (((ui.available_width() + gap) / (151. + gap)).floor() as usize).max(1);
    let height = (ui.ctx().content_rect().bottom() - ui.cursor().top() - 8.)
        .clamp(96., ui.ctx().content_rect().height().max(96.));
    let mut selected = None;
    let mut scroll = egui::ScrollArea::vertical()
        .id_salt("blond-descendant-cards")
        .auto_shrink([false, true])
        .max_height(height);
    if scroll_to_start {
        scroll = scroll.vertical_scroll_offset(0.);
    }
    scroll.show_rows(ui, CARD_HEIGHT, count.div_ceil(columns), |ui, visible| {
        for row in visible {
            ui.columns(columns, |cells| {
                for (column, cell) in cells.iter_mut().enumerate() {
                    let position = row * columns + column;
                    if position >= count {
                        break;
                    }
                    let index = if newest {
                        count - 1 - position
                    } else {
                        position
                    };
                    let brood = index / BROOD_SIZE;
                    let fish = session
                        .garden
                        .brood_at(brood)
                        .expect("validated blond history")[index % BROOD_SIZE];
                    if cell
                        .push_id(fish.id, |ui| card(ui, &session.garden, fish, brood, time))
                        .inner
                    {
                        selected = Some((brood, fish.id));
                    }
                }
            });
        }
    });
    if let Some((brood, id)) = selected {
        session.garden.select_from_brood(brood, id);
        session.birth_player.stop();
        session.shown_brood = brood;
        session.store();
        session.location.all_offspring = false;
    }
    true
}

fn card(ui: &mut egui::Ui, garden: &Garden, fish: Fish, brood: usize, time: f32) -> bool {
    let (rect, response) = ui.allocate_exact_size(
        vec2(ui.available_width(), CARD_HEIGHT),
        egui::Sense::click(),
    );
    let painter = ui.painter_at(rect);
    painter.rect_filled(
        rect,
        5.,
        if response.hovered() {
            ui.visuals().widgets.hovered.weak_bg_fill
        } else {
            ui.visuals().window_fill()
        },
    );
    if garden.pair.contains(&fish.id) {
        painter.rect_stroke(
            rect,
            5.,
            Stroke::new(1.5_f32, crate::appearance::accent(ui)),
            egui::StrokeKind::Inside,
        );
    }
    painter.text(
        rect.left_top() + vec2(8., 5.),
        Align2::LEFT_TOP,
        fish.name(),
        FontId::proportional(14.),
        ui.visuals().text_color(),
    );
    fish_art::portrait(
        &painter,
        &fish,
        ColorModel::Blond.color(fish.genes),
        rect.center(),
        (rect.width() * 0.26).min(45.),
        1.,
        time,
    );
    painter.text(
        rect.left_bottom() + vec2(8., -5.),
        Align2::LEFT_BOTTOM,
        guppy_garden::localized_format!(
            "{} · выводок №{}",
            "{} · brood #{}",
            fish.sex.label(),
            brood + 1
        ),
        FontId::proportional(12.),
        ui.visuals().weak_text_color(),
    );
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_ui(|ui| {
            ui.label(RichText::new(features(fish, ColorModel::Blond)).strong());
            if let Some([dam, sire]) = fish.parents
                && let (Some(mother), Some(father)) = (garden.fish(dam), garden.fish(sire))
            {
                ui.label(format!("{} × {}", mother.name(), father.name()));
            }
        })
        .clicked()
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests;
