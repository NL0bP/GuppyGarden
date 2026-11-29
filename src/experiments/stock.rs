use crate::{
    ACCENT, BG, INK, MUTED, SURFACE, aquarium, birth_scene, egui, fish_art, help, small, storage,
    tank_click, tr,
};
use egui::{Align2, Color32, FontId, RichText, Stroke, vec2};
use guppy_garden::{BlondJournal, COLORS, ColorModel, Fish, Garden, Sex, TEST_SIRES, Tally};
use std::io;

mod observation;
mod offspring;
pub(crate) use observation::View;

#[derive(Clone, Copy, Default, Eq, PartialEq)]
pub(crate) struct Location {
    pub(crate) view: View,
    pub(crate) all_offspring: bool,
}

pub(crate) struct Session {
    pub(crate) garden: Garden,
    tank: fish_art::StockAquarium,
    file: Option<storage::Slot>,
    pub(crate) journal: BlondJournal,
    pub(crate) shown_brood: usize,
    pub(crate) location: Location,
    birth_player: birth_scene::BirthPlayer,
    pub(crate) message: String,
}

impl Session {
    pub(super) fn new(garden: Garden, file: Option<storage::Slot>) -> Self {
        Self {
            journal: BlondJournal::from_garden(&garden),
            shown_brood: garden.brood_count().saturating_sub(1),
            location: Default::default(),
            birth_player: Default::default(),
            tank: fish_art::StockAquarium::new(garden.pair),
            garden,
            file,
            message: String::new(),
        }
    }

    pub(super) fn open_blond(path: storage::Slot, writable: bool) -> Self {
        match storage::load(&path, ColorModel::Blond) {
            Ok(garden) => Self::new(garden, writable.then_some(path)),
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                let mut session = Self::new(Garden::new(), writable.then_some(path));
                session.store();
                session
            }
            Err(e) => {
                let mut session = Self::new(Garden::new(), None);
                session.message = guppy_garden::localized_format!(
                    "Игра на один сеанс. Ошибка чтения {}: {e}",
                    "Changes last for this session. Could not read {}: {e}",
                    storage::label(&path)
                );
                session
            }
        }
    }

    pub(super) fn show(&mut self, ui: &mut egui::Ui, time: f32) -> bool {
        let transfer = ui
            .horizontal_wrapped(|ui| {
                let transfer = self.garden.model == ColorModel::Blond
                    && ui
                        .button(tr("Перенести семью в селекцию линий"))
                        .on_hover_text(tr("Добавить эту родословную в общую коллекцию рыб"))
                        .clicked();
                small(
                    ui,
                    &guppy_garden::localized_format!(
                        "В коллекции: {}",
                        "In the collection: {}",
                        self.garden.stock.len()
                    ),
                );
                let label = if self.location.view == View::Breeding {
                    tr("Рассмотреть рыб")
                } else {
                    tr("К селекции")
                };
                if ui.button(label).clicked() {
                    self.location.view = if self.location.view == View::Breeding {
                        View::Pair
                    } else {
                        View::Breeding
                    };
                }
                transfer
            })
            .inner;
        if !transfer {
            show_contents(ui, self, time);
        }
        transfer
    }

    fn breed(&mut self) {
        let parents = [self.garden.parent(Sex::Dam), self.garden.parent(Sex::Sire)];
        self.garden.spawn_brood(&mut rand::rng());
        let number = self.garden.brood_count();
        self.shown_brood = number - 1;
        if self.garden.model == ColorModel::Blond {
            self.journal.observe(number, parents, &self.garden.brood);
        }
    }

    fn play_births(&mut self, records: impl IntoIterator<Item = usize>) {
        self.birth_player.play(
            records
                .into_iter()
                .filter_map(|i| birth_scene::BirthScene::garden(&self.garden, i)),
        );
    }

    fn store(&mut self) {
        let Some(path) = &self.file else {
            return;
        };
        match storage::save(path, &self.garden) {
            Ok(()) => {
                self.message.clear();
            }
            Err(e) => {
                self.message = guppy_garden::localized_format!(
                    "Ошибка сохранения {}: {e}",
                    "Could not save {}: {e}",
                    storage::label(path)
                );
            }
        }
    }
}

pub(crate) fn features(f: Fish, model: ColorModel) -> String {
    let color = tr(model.color(f.genes).label());
    if model == ColorModel::Blond {
        return color.to_owned();
    }
    format!(
        "{} · {} · {}",
        color,
        if f.genes.wide() {
            tr("веерный хвост")
        } else {
            tr("узкий хвост")
        },
        if f.genes.spotted() {
            tr("крап")
        } else {
            tr("без крапа")
        }
    )
}

fn show_contents(ui: &mut egui::Ui, session: &mut Session, t: f32) {
    if !session.message.is_empty() {
        ui.colored_label(Color32::LIGHT_RED, tr(&session.message));
    }
    if session.location.view != View::Breeding {
        observation::show(
            ui,
            &session.garden,
            &mut session.tank,
            &mut session.location.view,
            t,
        );
        return;
    }
    let model = session.garden.model;
    if model == ColorModel::Blond && offspring::show_if_open(ui, session, t) {
        return;
    }
    if model == ColorModel::Blond {
        let (title, instruction, tip) = if session.journal.fixed_at.is_some() {
            (
                tr("Линия со светлым фоном"),
                tr("Выбирайте производителей в журнале, чтобы проследить следующие поколения."),
                help::Tip::BlondSelection,
            )
        } else if session.journal.carrier_identified() {
            (
                tr("Отбор светлой пары"),
                tr(
                    "Выберите светлых самку и самца, затем скрестите их. Можно взять потомков из разных выводков.",
                ),
                help::Tip::BlondSelection,
            )
        } else {
            (
                tr("Кто несёт светлый фон?"),
                tr(
                    "Лагуна светлая. Из двух серых самцов один несёт аллель blond. Проверьте Янтаря и Рифа по потомству.",
                ),
                help::Tip::Blond,
            )
        };
        ui.label(RichText::new(title).size(21.).strong());
        small(ui, instruction);
        tip.show(ui);
    }
    let pair = [
        session.garden.parent(Sex::Dam),
        session.garden.parent(Sex::Sire),
    ];
    let w = ui.available_width();
    let height = if session.garden.brood.is_empty() {
        (w * 0.29).clamp(172., 310.)
    } else {
        (w * 0.20).clamp(135., 198.)
    };
    let tank_size = vec2(w, height);
    if !session.birth_player.show(ui, tank_size, t) {
        let (rect, response) = ui.allocate_exact_size(tank_size, egui::Sense::click());
        let painter = ui.painter_at(rect);
        let scenery = aquarium::water(&painter, rect, t);
        let label_area =
            egui::Rect::from_min_size(rect.left_top() + vec2(10., 9.), vec2(158., 24.));
        let feed_at = tank_click(&response).filter(|point| !label_area.contains(*point));
        session
            .tank
            .swim(&painter, rect, pair, model, t, feed_at, Some(scenery));
        painter.rect_filled(label_area, 5., Color32::from_black_alpha(120));
        painter.text(
            label_area.left_top() + vec2(7., 3.),
            Align2::LEFT_TOP,
            tr("Родительская пара"),
            FontId::proportional(15.),
            INK,
        );
    }

    let mut changed = false;
    let mut parent_picker = |ui: &mut egui::Ui, f: Fish| {
        ui.horizontal_wrapped(|ui| {
            small(ui, f.sex.label());
            egui::ComboBox::from_id_salt(f.sex.slot())
                .width(146.)
                .selected_text(f.name())
                .show_ui(ui, |ui| {
                    for entry in &session.garden.stock {
                        if entry.sex == f.sex
                            && ui
                                .selectable_label(
                                    entry.id == f.id,
                                    format!(
                                        "{}  ·  {}",
                                        entry.name(),
                                        generation_label(model, entry.generation)
                                    ),
                                )
                                .clicked()
                        {
                            session.garden.pair[f.sex.slot()] = entry.id;
                            changed = true;
                        }
                    }
                });
        });
        small(ui, &features(f, model));
    };
    if w >= 620. {
        ui.columns(2, |cols| {
            parent_picker(&mut cols[0], pair[0]);
            parent_picker(&mut cols[1], pair[1]);
        });
    } else {
        for f in pair {
            parent_picker(ui, f);
        }
    }
    ui.add_space(4.);
    if model == ColorModel::Classic {
        classic_forecast(ui, &session.garden);
    }
    ui.horizontal_wrapped(|ui| {
        let breed = egui::Button::new(
            RichText::new(tr("Скрестить пару"))
                .size(16.)
                .strong()
                .color(BG),
        )
        .fill(ACCENT)
        .min_size(vec2(170., 36.));
        if ui.add(breed).clicked() {
            session.breed();
            session.play_births([session.shown_brood]);
            changed = true;
        }
        small(ui, tr("6 мальков от выбранной пары"));
        if model == ColorModel::Blond && offspring::controls(ui, session) {
            changed = true;
        }
    });
    ui.add_space(4.);
    ui.separator();
    if model == ColorModel::Blond {
        test_cross_notes(ui, session);
    }
    let total = session.garden.brood_count();
    ui.horizontal_wrapped(|ui| {
        let title = if model == ColorModel::Blond {
            tr("Журнал выводков")
        } else {
            tr("Выводок")
        };
        ui.label(RichText::new(title).size(22.).strong());
        if model == ColorModel::Blond && total > 0 {
            let previous = session.shown_brood;
            crate::navigation::pager(ui, &mut session.shown_brood, total, |_, _| {});
            if previous != session.shown_brood { session.birth_player.stop(); }
        }
        if total > 0 && ui.button(tr("Повторить рождение")).clicked() {
            session.play_births([session.shown_brood]);
        }
    });
    if let Some(brood) = session.garden.brood_at(session.shown_brood) {
        let fry = brood[0];
        let [dam, sire] = fry
            .parents
            .unwrap()
            .map(|id| session.garden.fish(id).unwrap().name());
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new(format!(
                    "{dam} × {sire}  ·  {}",
                    generation_label(model, fry.generation)
                ))
                .strong(),
            );
            if model == ColorModel::Blond {
                let counts = Tally::from_brood(brood);
                small(
                    ui,
                    &guppy_garden::localized_format!(
                        "Серых {}  ·  Светлых {}",
                        "Gray {}  ·  Blond {}",
                        counts.grey,
                        counts.blond
                    ),
                );
            }
        });
        let instruction = if model == ColorModel::Blond {
            tr("Нажмите на малька, чтобы оставить его в коллекции и выбрать родителем.")
        } else {
            tr("Нажмите на малька, чтобы выбрать родителем. Следующий выводок заменит текущий.")
        };
        small(ui, instruction);
        let columns = if w >= 810. {
            3
        } else if w >= 550. {
            2
        } else {
            1
        };
        let mut chosen = None;
        for row in brood.chunks(columns) {
            ui.columns(columns, |cols| {
                for (col, f) in cols.iter_mut().zip(row) {
                    let active = session.garden.pair.contains(&f.id);
                    let kept = session.garden.stock.iter().any(|s| s.id == f.id);
                    if fry_card(col, *f, model, active, kept, t) {
                        chosen = Some(f.id);
                    }
                }
            });
        }
        if let Some(id) = chosen {
            session.garden.select_from_brood(session.shown_brood, id);
            changed = true;
        }
    } else {
        small(
            ui,
            tr("После первого скрещивания здесь появятся родители и их мальки."),
        );
    }
    if changed {
        if session.garden.pair != pair.map(|f| f.id) {
            session.birth_player.stop();
        }
        session.store();
    }
}

fn generation_label(model: ColorModel, generation: u32) -> String {
    match model {
        ColorModel::Blond => {
            guppy_garden::localized_format!("пок. {generation}", "gen. {generation}")
        }
        ColorModel::Classic => format!("F{generation}"),
    }
}

fn test_cross_notes(ui: &mut egui::Ui, session: &mut Session) {
    ui.label(RichText::new(tr("Потомство исходных самцов")).strong());
    let confirmed = session.journal.carrier_identified();
    for id in TEST_SIRES {
        let name = session.garden.fish(id).unwrap().name();
        let record = session.journal.record_for(id).unwrap();
        let total = record.test_crosses;
        ui.horizontal_wrapped(|ui| {
            if total.broods == 0 {
                small(
                    ui,
                    &guppy_garden::localized_format!(
                        "{name} · со светлой самкой выводков пока нет",
                        "{name} · no broods with the blond female yet"
                    ),
                );
            } else {
                small(
                    ui,
                    &guppy_garden::localized_format!(
                        "{name} · со светлой самкой · выводков {} · серых {} · светлых {}",
                        "{name} · with the blond female · {} broods · {} gray · {} blond",
                        total.broods,
                        total.grey,
                        total.blond
                    ),
                );
            }
            if let Some(number) = record.confirmed_at {
                ui.colored_label(ACCENT, tr("Носительство подтверждено"));
                let fry = session.garden.brood_at(number - 1).unwrap()[0];
                let mother = session.garden.fish(fry.parents.unwrap()[0]).unwrap();
                if ui
                    .small_button(guppy_garden::localized_format!(
                        "Выводок №{number} · мать {}",
                        "Brood #{number} · mother {}",
                        mother.name()
                    ))
                    .clicked()
                {
                    session.shown_brood = number - 1;
                    session.birth_player.stop();
                }
            } else if confirmed {
                small(ui, tr("Без аллеля blond по условию опыта"));
            } else if total.broods > 0 {
                small(ui, tr("Носительство пока под вопросом"));
            }
        });
    }
    if let Some(number) = session.journal.fixed_at {
        ui.colored_label(
            ACCENT,
            guppy_garden::localized_format!("Светлый фон закреплён. Первый выводок от двух светлых родителей — №{number}.", "The blond line is established. Brood #{number} is the first from two blond parents."),
        );
    } else if !confirmed {
        small(
            ui,
            tr(
                "Светлый малёк подтверждает носительство отца. Если все мальки серые, пару можно проверить ещё раз.",
            ),
        );
    }
}

fn classic_forecast(ui: &mut egui::Ui, garden: &Garden) {
    let dam = garden.parent(Sex::Dam).genes;
    let sire = garden.parent(Sex::Sire).genes;
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(tr("Прогноз потомства")).strong());
        for (color, count) in COLORS.into_iter().zip(dam.color.odds(sire.color)) {
            let color = tr(color);
            if count > 0 {
                small(ui, &format!("{color}  {}%", count * 25));
            }
        }
    });
    let wide = 100 - 25 * dam.tail.odds(sire.tail)[0];
    let spots = 25 * dam.pattern.odds(sire.pattern)[2];
    small(
        ui,
        &guppy_garden::localized_format!(
            "Веерный хвост  {wide}%    ·    Крап  {spots}%",
            "Fan tail {wide}%    ·    Spots {spots}%"
        ),
    );
}

fn fry_card(
    ui: &mut egui::Ui,
    fish: Fish,
    model: ColorModel,
    active: bool,
    kept: bool,
    t: f32,
) -> bool {
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), 112.), egui::Sense::click());
    let p = ui.painter_at(rect);
    let fill = if response.hovered() {
        Color32::from_rgb(31, 59, 65)
    } else {
        SURFACE
    };
    p.rect_filled(rect, 6., fill);
    if active {
        p.rect_stroke(
            rect,
            6.,
            Stroke::new(1.5_f32, ACCENT),
            egui::StrokeKind::Inside,
        );
    }
    let x = rect.left() + 12.;
    let y = rect.top();
    let label = |x, y, anchor, text: String, size, color| {
        p.text(
            egui::pos2(x, y),
            anchor,
            text,
            FontId::proportional(size),
            color,
        );
    };
    label(x, y + 9., Align2::LEFT_TOP, fish.name(), 16., INK);
    let status = if active {
        tr(" · в паре")
    } else if kept {
        tr(" · в коллекции")
    } else {
        ""
    };
    label(
        rect.right() - 10.,
        y + 11.,
        Align2::RIGHT_TOP,
        format!("{}{status}", fish.sex.label()),
        13.,
        MUTED,
    );
    fish_art::portrait(
        &p,
        &fish,
        model.color(fish.genes),
        egui::pos2(rect.center().x, y + 57.),
        (rect.width() * 0.31).min(67.),
        1.,
        t,
    );
    label(
        x,
        rect.bottom() - 9.,
        Align2::LEFT_BOTTOM,
        features(fish, model),
        13.,
        INK,
    );
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
}
