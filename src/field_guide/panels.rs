use crate::egui;
use egui::{ComboBox, Ui};

pub(super) fn pager(
    ui: &mut Ui,
    selected: &mut usize,
    count: usize,
    choose: impl FnOnce(&mut Ui, &mut usize),
) {
    if count == 0 {
        return;
    }
    *selected = (*selected).min(count - 1);
    choose(ui, selected);
    crate::navigation::pager(ui, selected, count, |_, _| {});
}

pub(super) fn picker<T: Into<egui::WidgetText>>(
    ui: &mut Ui,
    id: &str,
    selected: &mut usize,
    count: usize,
    label: impl Fn(usize) -> T,
) {
    pager(ui, selected, count, |ui, selected| {
        ComboBox::from_id_salt(id)
            .width(ui.available_width())
            .height(360.)
            .truncate()
            .selected_text(label(*selected))
            .show_ui(ui, |ui| {
                for index in 0..count {
                    ui.selectable_value(selected, index, label(index));
                }
            });
    });
}
