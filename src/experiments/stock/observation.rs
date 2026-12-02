use super::features;
use crate::{aquarium, fish_art, small, tank_click};
use bevy_egui::egui::{self, RichText, vec2};
use guppy_garden::localization::text as tr;
use guppy_garden::{Garden, Sex};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum View {
    #[default]
    Breeding,
    Pair,
    Parent(Sex),
    MoscowBlack,
    HalfBlackWhite,
}

pub(super) fn show(
    ui: &mut egui::Ui,
    garden: &Garden,
    tank: &mut fish_art::StockAquarium,
    view: &mut View,
    time: f32,
) {
    let pair = [garden.parent(Sex::Dam), garden.parent(Sex::Sire)];
    crate::appearance::control_row(ui, |ui| {
        small(ui, tr("Ваша пара"));
        ui.selectable_value(view, View::Pair, tr("Обе рыбы"));
        for fish in pair {
            ui.selectable_value(
                view,
                View::Parent(fish.sex),
                format!("{} · {}", fish.sex.label(), fish.name()),
            );
        }
    });
    crate::appearance::control_row(ui, |ui| {
        small(ui, tr("Образцы из ролика"));
        ui.selectable_value(view, View::MoscowBlack, tr("Чёрная московская"));
        ui.selectable_value(view, View::HalfBlackWhite, tr("Получёрная белая"));
    });
    let width = ui.available_width();
    let caption_space = 3. * (ui.text_style_height(&egui::TextStyle::Body) + ui.spacing().item_spacing.y);
    let available = ui.available_height() - caption_space;
    let height = available.clamp(175., 710.).min((width * 0.74).max(225.));
    let sense = if *view == View::Pair {
        egui::Sense::click()
    } else {
        egui::Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(vec2(width, height), sense);
    let painter = ui.painter_at(rect);
    aquarium::observation_water(&painter, rect, time);
    let size = (width * 0.39).min(height * 0.71);
    let center = rect.center()
        + vec2(
            (time * 0.49).sin() * width * 0.009,
            (time * 0.63).sin() * height * 0.012,
        );
    let caption = match *view {
        View::Breeding => return,
        View::Pair => {
            tank.swim(
                &painter,
                rect,
                pair,
                garden.model,
                time,
                tank_click(&response),
                None,
            );
            format!("{} × {}", pair[0].name(), pair[1].name())
        }
        View::Parent(sex) => {
            let fish = pair[sex.slot()];
            fish_art::portrait(
                &painter,
                &fish,
                garden.model.color(fish.genes),
                center,
                size,
                1.,
                time,
            );
            format!("{} · {}", fish.name(), features(fish, garden.model))
        }
        View::MoscowBlack | View::HalfBlackWhite => {
            let (name, bytes, label): (_, &[u8], _) = if *view == View::MoscowBlack {
                (
                    "moscow-black",
                    include_bytes!("../../../assets/moscow-black.png"),
                    tr("9:49 · Чёрная московская. Тёмные тело и плавники, широкий округлый веер."),
                )
            } else {
                (
                    "half-black-white",
                    include_bytes!("../../../assets/half-black-white.png"),
                    tr(
                        "10:13 · Получёрная белая. Перламутровая голова, тёмная задняя половина тела и белый хвост.",
                    ),
                )
            };
            let image = aquarium::texture(&painter, name, bytes);
            fish_art::specimen(&painter, &image, center, size, time);
            label.to_owned()
        }
    };
    ui.label(RichText::new(caption).size(16.));
    let sample = match view {
        View::MoscowBlack => Some((
            589,
            tr("Чёрная московская"),
            tr("Фоновый окрас в записи автора ролика · HmHm(MMGgeexx)"),
        )),
        View::HalfBlackWhite => Some((
            613,
            tr("Получёрная белая"),
            tr("Фоновый окрас в записи автора ролика · MMGgEexx"),
        )),
        _ => None,
    };
    if let Some((second, name, notation)) = sample {
        ui.horizontal_wrapped(|ui| {
            small(ui, notation);
            crate::media::clip(ui, "WHAE2P4s5Yo", second, tr("Фрагмент ролика"), name);
        });
    }
}
