use super::{BG, aquarium, egui, field_guide, fish_art, small, storage};
use crate::birth_scene::{BirthPlayer, BirthScene};
use egui::{RichText, Ui, vec2};
use guppy_garden::localization::{Language, language, text as tr};
use guppy_garden::{
    Sex,
    breeding_room::{Birth, BreedingRoom, FishId, Litter, Mating, Origin, Parentage, Study},
    lineage::{Strain, TailForm, forecast},
};
use std::io;

mod austin_outcross;
mod brood_aquarium;
mod editor;
mod growth;
mod kinship;
mod maternity;
mod punnett;
mod records;
mod roe;
mod selection;
mod workflow;
mod workbench;
#[cfg(test)]
mod tests;

#[derive(Clone, Copy, Default, Eq, PartialEq)]
pub(super) enum Tab {
    #[default]
    Tank,
    Families,
    Journal,
    Guide,
    Selection,
    Mendel,
    Brood,
    PairBrood,
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) struct Location {
    tab: Tab,
    family: usize,
    focus: Option<FishId>,
    guide: Option<field_guide::Topic>,
    model: Option<(Strain, Sex)>,
    editing: bool,
    shown_brood: Option<usize>,
    prediction_brood: Option<usize>,
    aquarium: Option<usize>,
    moscow_aquarium: Option<usize>,
}

#[derive(Clone, Copy)]
struct VariantReturn {
    source: FishId,
    offspring: FishId,
    family: usize,
    tab: Tab,
}

pub(super) struct LineSession {
    pub(super) book: BreedingRoom,
    file: Option<storage::Slot>,
    pub(super) notice: String,
    feedback: String,
    tab: Tab,
    guide: field_guide::GuidePage,
    catalogue: crate::atlas_models::Catalogue,
    model: Option<Box<editor::AtlasEditor>>,
    focus: Option<FishId>,
    inspection_playback: records::InspectionPlayback,
    variant_return: Option<VariantReturn>,
    shown_brood: Option<usize>,
    growth_views: growth::BroodViews,
    birth_player: BirthPlayer,
    brood_aquarium: Option<brood_aquarium::BroodAquarium>,
    parent_aquarium: fish_art::ParentAquarium,
    previous_backdrop: Option<aquarium::Backdrop>,
    screensaver: storage::ScreensaverSettings,
    branch_name: String,
    maternal_week: u8,
    strain: Strain,
    form: TailForm,
    forecast_for: Option<(([FishId; 2], Language), Vec<String>)>,
    selection: selection::SelectionTable,
    editor: editor::Editor,
    editing: bool,
    punnett_view: punnett::PunnettView,
    litter_size: Option<u8>,
    #[cfg(all(feature = "variation-preview", debug_assertions, not(target_arch = "wasm32")))]
    variation_preview: bool,
    compact: bool,
    workbench: workbench::Workbench,
    family_panels: crate::panels::Panels,
    journal_panels: crate::panels::Panels,
    roe: roe::RoeUi,
}

impl LineSession {
    pub(super) fn load(slot: Option<storage::Slot>, writable: bool) -> Self {
        let catalogue = crate::atlas_models::Catalogue::load(slot.as_ref(), writable);
        let mut notice = String::new();
        let (book, file, screensaver) = match slot {
            Some(slot) => match storage::load_lines(&slot) {
                Ok((room, settings)) => (room, writable.then_some(slot), settings),
                Err(e) if e.kind() == io::ErrorKind::NotFound => (
                    BreedingRoom::default(),
                    writable.then_some(slot),
                    Default::default(),
                ),
                Err(e) => {
                    notice = guppy_garden::localized_format!(
                        "Ошибка чтения {}. Новая семья доступна на один сеанс. {e}",
                        "Could not read {}. A new family is available for this session. {e}",
                        storage::label(&slot)
                    );
                    (
                        BreedingRoom::default(),
                        None,
                        Default::default(),
                    )
                }
            },
            None => (
                BreedingRoom::default(),
                None,
                Default::default(),
            ),
        };
        let mut punnett_view = punnett::PunnettView::default();
        punnett_view.prefer_study(book.family().study);
        let roe = roe::RoeUi::new(book.nursery_owner());
        Self {
            book,
            file,
            notice,
            feedback: String::new(),
            tab: Tab::Tank,
            guide: Default::default(),
            catalogue,
            model: None,
            focus: None,
            inspection_playback: Default::default(),
            variant_return: None,
            shown_brood: None,
            growth_views: Default::default(),
            birth_player: Default::default(),
            brood_aquarium: None,
            parent_aquarium: Default::default(),
            previous_backdrop: None,
            screensaver,
            branch_name: String::new(),
            maternal_week: 4,
            strain: Strain::MoscowBlue,
            form: TailForm::Triangle,
            forecast_for: None,
            selection: Default::default(),
            editor: Default::default(),
            editing: false,
            punnett_view,
            litter_size: None,
            #[cfg(all(feature = "variation-preview", debug_assertions, not(target_arch = "wasm32")))]
            variation_preview: false,
            compact: true,
            workbench: Default::default(),
            family_panels: Default::default(),
            journal_panels: Default::default(),
            roe,
        }
    }

    pub(super) fn open_start_page(&mut self) {
        self.tab = Tab::Guide;
        self.guide.topic = field_guide::Topic::MoscowCollection;
    }

    pub(super) fn start_atlas_screensaver(&mut self) {
        self.open_start_page();
        self.catalogue.enter(|| self.guide.start_moscow_screensaver(&self.book, self.screensaver));
    }

    pub(super) fn store(&mut self) {
        if let Some(path) = &self.file {
            self.notice = match storage::save_lines(path, &self.book, self.screensaver) {
                Ok(()) => String::new(),
                Err(e) => guppy_garden::localized_format!(
                    "Ошибка сохранения {}. {e}",
                    "Could not save {}. {e}",
                    storage::label(path)
                ),
            };
        }
    }

    pub(super) fn leave(&mut self) {
        self.clear_variant_return();
        self.birth_player.stop();
        self.close_brood_aquarium();
    }

    pub(super) fn import(&mut self, garden: &guppy_garden::Garden) -> Result<(), &'static str> {
        self.book.import_blond(garden)?;
        self.change_family();
        self.feedback =
            tr("Семья из опыта blond открыта. Её рыбам можно подбирать партнёров из других линий.")
                .into();
        Ok(())
    }

    fn update(&mut self, result: Result<(), &'static str>) -> bool {
        match result {
            Ok(()) => {
                self.feedback.clear();
                self.store();
                true
            }
            Err(e) => {
                self.feedback = e.into();
                false
            }
        }
    }

    fn select(&mut self, id: FishId) {
        // Keep the source record open when a fry becomes part of the next pair.
        let source_brood = if self.tab == Tab::PairBrood && !self.book.family().pair.contains(&id) {
            self.current_brood()
        } else {
            None
        };
        let result = self.book.select(id);
        if self.update(result) {
            self.birth_player.stop();
            if let Some(index) = source_brood {
                self.shown_brood = Some(index);
                self.tab = Tab::Brood;
            }
            self.feedback = guppy_garden::localized_format!(
                "В пару выбрана рыба «{}».",
                "“{}” is now in the breeding pair.",
                self.book.name(id)
            );
        }
    }

    fn add(&mut self, source: Origin, sex: Sex) {
        // Only a deliberate transfer makes a copy in the nursery. Existing
        // founders and their descendants keep their recorded genomes.
        let id = if let Origin::Stock(strain) = source
            && let Some(spec) = self.catalogue.models.get(strain, sex)
        {
            let name: String = strain.label().chars().take(48).collect();
            match spec.build().and_then(|genome| self.book.create_founder(&name, genome)) {
                Ok(id) => id,
                Err(message) => {
                    self.feedback = message.into();
                    return;
                }
            }
        } else {
            self.book.introduce(source, sex)
        };
        self.select(id);
        self.tab = Tab::Tank;
        self.focus = None;
    }

    fn change_family(&mut self) {
        self.clear_variant_return();
        self.birth_player.stop();
        self.tab = Tab::Tank;
        self.shown_brood = None;
        self.close_brood_aquarium();
        self.punnett_view.prefer_study(self.book.family().study);
        self.focus = None;
        self.feedback.clear();
        self.store();
    }

    fn open_variant_offspring(&mut self, source: FishId, offspring: FishId) {
        self.variant_return = Some(VariantReturn {
            source,
            offspring,
            family: self.book.active,
            tab: self.tab,
        });
        self.focus = Some(offspring);
    }

    fn variant_return_source(&self, offspring: FishId) -> Option<FishId> {
        let route = self.variant_return?;
        (self.focus == Some(offspring)
            && route.offspring == offspring
            && route.family == self.book.active)
            .then_some(route.source)
    }

    fn return_to_birth_variant(&mut self, offspring: FishId) {
        if let Some(route) = self.variant_return
            && self.variant_return_source(offspring).is_some()
        {
            self.clear_variant_return();
            self.tab = route.tab;
            self.focus = Some(route.source);
        }
    }

    fn clear_variant_return(&mut self) {
        self.variant_return = None;
    }

    pub(super) fn location(&self) -> Location {
        Location {
            tab: self.tab,
            family: self.book.active,
            focus: self.focus,
            guide: (self.tab == Tab::Guide).then_some(self.guide.topic),
            model: self.model.as_ref().filter(|_| self.tab == Tab::Guide).map(|editor| editor.target()),
            editing: self.tab == Tab::Selection && self.editing,
            shown_brood: if matches!(self.tab, Tab::Brood | Tab::Journal) {
                self.displayed()
            } else {
                None
            },
            prediction_brood: if self.tab == Tab::Mendel {
                self.punnett_view.litter
            } else {
                None
            },
            aquarium: self.opened_aquarium_brood(),
            moscow_aquarium: self.guide.opened_moscow_aquarium(),
        }
    }

    pub(super) fn restore_location(&mut self, page: Location, time: f32) {
        self.clear_variant_return();
        if self.location() == page {
            return;
        }
        let switched_family = self.book.active != page.family;
        if switched_family {
            if self.book.activate(page.family).is_err() {
                return;
            }
            self.shown_brood = None;
            self.store();
        }
        self.birth_player.stop();
        self.feedback.clear();
        self.tab = page.tab;
        self.focus = page.focus;
        if let Some(topic) = page.guide {
            self.guide.topic = topic;
        }
        if page.tab == Tab::Guide && self.model.as_ref().map(|editor| editor.target()) != page.model {
            if let Some(editor) = &mut self.model {
                let (strain, sex) = editor.target();
                if editor.spec != self.catalogue.spec(strain, sex) {
                    editor.confirm_navigation(page.model);
                    return;
                }
            }
            self.model = page.model.map(|(strain, sex)| {
                Box::new(editor::AtlasEditor::new(&self.catalogue, strain, sex))
            });
        }
        match page.tab {
            Tab::Selection => self.editing = page.editing,
            Tab::Brood | Tab::Journal => self.shown_brood = page.shown_brood,
            Tab::Mendel => self.punnett_view.litter = page.prediction_brood,
            _ => {}
        }
        match (page.aquarium, page.moscow_aquarium) {
            (Some(index), _) => self.open_brood_aquarium(index, time),
            (None, Some(index)) => self.catalogue.enter(||self.guide.open_moscow_aquarium(index, &self.book, time)),
            (None, None) => self.close_brood_aquarium(),
        }
    }

    pub(super) fn help_topic(&self) -> crate::help::Topic {
        use crate::help::Topic;
        if self.focus.is_some() {
            return Topic::Standards;
        }
        match self.tab {
            Tab::Tank if self.book.family().study == Study::BlueGrass => Topic::BlueGrass,
            Tab::Tank if self.book.broods.is_empty() => Topic::Start,
            Tab::Tank | Tab::Brood | Tab::PairBrood => Topic::Breeding,
            Tab::Mendel => Topic::Mendel,
            Tab::Selection if self.editing => Topic::Genotype,
            Tab::Selection => Topic::Selection,
            Tab::Families | Tab::Journal => Topic::Families,
            Tab::Guide => Topic::Atlas,
        }
    }

    pub(super) fn tab_selected(&self, tab: Tab) -> bool {
        self.tab == tab && self.focus.is_none()
    }

    pub(super) fn open_tab(&mut self, tab: Tab) {
        self.clear_variant_return();
        self.birth_player.stop();
        self.tab = tab;
        if tab == Tab::Mendel {
            if let Some(index) = self.current_brood() {
                self.punnett_view.select_litter(index);
            } else {
                self.punnett_view.select_current();
            }
        }
        self.focus = None;
        self.feedback.clear();
    }

    pub(super) fn open_study(&mut self, study: Study) {
        if self.book.family().study != study {
            self.book.open_study(study);
        }
        self.change_family();
    }

    pub(super) fn show(&mut self, ui: &mut Ui, t: f32) {
        if self.on_workbench() {
            self.show_workbench(ui, t);
        } else if self.tab == Tab::Guide && self.focus.is_none() {
            self.show_atlas(ui, t);
        } else if matches!(self.tab, Tab::Families | Tab::Journal) && self.focus.is_none() {
            self.show_records(ui, t);
        } else {
            self.show_page(ui, t);
        }
        if let Some(route) = self.variant_return
            && self.variant_return_source(route.offspring).is_none()
        {
            self.clear_variant_return();
        }
    }

    fn show_page(&mut self, ui: &mut Ui, t: f32) {
        let page = (
            self.tab as u8,
            self.book.active,
            self.focus,
            self.editing,
        );
        egui::ScrollArea::vertical()
            .id_salt(("line-page", page))
            .auto_shrink([false, false])
            .show(ui, |ui| self.contents(ui, t));
    }

    fn contents(&mut self, ui: &mut Ui, t: f32) {
        if !self.notice.is_empty() {
            ui.colored_label(ui.visuals().error_fg_color, &self.notice);
        }
        if !self.feedback.is_empty() {
            ui.colored_label(crate::appearance::accent(ui), tr(&self.feedback));
        }
        if let Some(id) = self.focus {
            self.inspector(ui, id, t);
            return;
        }
        match self.tab {
            Tab::Tank => self.tank(ui, t),
            Tab::Families | Tab::Journal => self.show_records(ui, t),
            Tab::Selection => {
                ui.horizontal_wrapped(|ui| {
                    ui.selectable_value(&mut self.editing, false, tr("Найти и сравнить рыб"));
                    ui.selectable_value(&mut self.editing, true, tr("Редактор генотипа"));
                });
                ui.separator();
                if self.editing {
                    self.genotype_editor(ui, t);
                } else {
                    self.selection_table(ui, t);
                }
            }
            Tab::Mendel => self.punnett(ui),
            Tab::Brood => {
                if let Some(i) = self.displayed() {
                    let i = self.browse_family_broods(ui, i);
                    self.litter(ui, i, t);
                } else {
                    ui.label(tr("У этой семьи пока нет выводков."));
                }
            }
            Tab::PairBrood => {
                if let Some(index) = self.current_brood() {
                    self.litter(ui, index, t);
                } else {
                    ui.label(guppy_garden::localization::pick(
                        "У этой пары пока нет выводков.",
                        "This pair has no broods yet.",
                    ));
                }
            }
            Tab::Guide => {}
        }
    }

    fn show_atlas(&mut self, ui: &mut Ui, t: f32) {
        if let Some(editor) = &mut self.model {
            if editor.show_studio(ui, t, &mut self.catalogue, &self.guide) {
                self.model = None;
            }
            return;
        }
        if !self.notice.is_empty() {
            ui.colored_label(ui.visuals().error_fg_color, &self.notice);
        }
        if !self.feedback.is_empty() {
            ui.colored_label(crate::appearance::accent(ui), tr(&self.feedback));
        }
        if let Some((strain, sex)) = self.catalogue.enter(|| field_guide::show(ui, &mut self.guide, &self.book)) {
            self.add(Origin::Stock(strain), sex);
        }
        if let Some((strain, sex)) = self.guide.edit_requested.take() {
            self.model = Some(Box::new(editor::AtlasEditor::new(&self.catalogue, strain, sex)));
            self.feedback.clear();
        }
        if let Some(index) = self.guide.take_moscow_aquarium_request() {
            self.catalogue.enter(||self.guide.open_moscow_aquarium(index, &self.book, t));
        }
    }

    fn parent_tank(&mut self, ui: &mut Ui, size: egui::Vec2, t: f32) {
        let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
        let painter = ui.painter_at(rect);
        aquarium::water(&painter, rect, t);
        let pair = self.book.family().pair;
        let mut swimmers = vec![pair[0]];
        match self.book.planned_father() {
            Some(Parentage::Known(f)) if self.book.family().mating != Mating::Stored => {
                swimmers.push(f)
            }
            Some(Parentage::Candidates(ids)) if self.book.family().mating != Mating::Stored => {
                swimmers.extend(ids)
            }
            _ => {}
        }
        let parents = swimmers.iter().map(|id| {
            let fish = self.book.fish(*id).unwrap();
            (fish.sex, fish.look())
        });
        self.parent_aquarium.swim(&painter, rect, &swimmers, parents, t);
        if let Some(point) = crate::tank_click(&response) {
            self.parent_aquarium.artemia.scatter(rect, point);
        }
    }

    fn pair_portraits(&mut self, ui: &mut Ui, size: egui::Vec2, t: f32) {
        let (stage, _) = ui.allocate_exact_size(size, egui::Sense::hover());
        let painter = ui.painter_at(stage);
        aquarium::water(&painter, stage, t);
        painter.rect_filled(stage, 0., egui::Color32::from_black_alpha(103));
        let pair = self.book.family().pair;
        for sex in [Sex::Dam, Sex::Sire] {
            let fish = self.book.fish(pair[sex.slot()]).expect("current parent");
            let mut bounds = stage;
            if sex == Sex::Dam {
                bounds.max.x = stage.center().x;
            } else {
                bounds.min.x = stage.center().x;
            }
            let center = bounds.center();
            let look = fish.look();
            let limit = fish_art::line_portrait_limit(sex, look, vec2(bounds.width() * 0.88, bounds.height() * 0.68));
            fish_art::facing_portrait(&painter, sex, look, center, limit, t, if sex == Sex::Dam { -1. } else { 1. });
            let title = format!("{} · {}", sex.label(), self.book.name(pair[sex.slot()]));
            let mut caption = ui.new_child(egui::UiBuilder::new()
                .max_rect(bounds.shrink(10.)).layout(egui::Layout::top_down(if sex == Sex::Dam { egui::Align::Min } else { egui::Align::Max })));
            egui::Frame::new().fill(egui::Color32::from_rgba_unmultiplied(7, 27, 32, 232))
                .corner_radius(7).inner_margin(7).show(&mut caption, |ui| {
                    ui.add(egui::Label::new(RichText::new(title).color(egui::Color32::WHITE).strong()).truncate());
                });
            if !self.workbench.both_hidden && size.x >= 640. {
                let footer = egui::Rect::from_min_max(egui::pos2(bounds.left(), bounds.bottom() - 30.), bounds.max).shrink2(vec2(0., 3.));
                painter.rect_filled(footer, 3., egui::Color32::from_rgba_unmultiplied(7, 27, 32, 232));
                let summary = guppy_garden::localized_format!("№{} · {} · {} мм", "#{} · {} · {} mm", pair[sex.slot()], look.tail_form.label(), look.body_length_mm);
                painter.text(footer.center(), egui::Align2::CENTER_CENTER, summary,
                    egui::FontId::new(11., egui::FontFamily::Name("studio-bold".into())), egui::Color32::WHITE);
            }
            if ui.interact(bounds, ui.id().with(("pair-portrait", sex.slot())), egui::Sense::click())
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text(tr("Осмотр")).clicked()
            {
                self.focus = Some(pair[sex.slot()]);
            }
        }
        if size.x > 400. {
            let radius = (stage.height() * 0.085).clamp(14., 32.);
            painter.circle_stroke(stage.center(), radius + 1., egui::Stroke::new(1_f32, crate::appearance::accent(ui)));
            painter.circle_filled(stage.center(), radius, egui::Color32::from_rgb(10, 38, 43));
            painter.text(stage.center(), egui::Align2::CENTER_CENTER, "×", egui::FontId::proportional(20.), egui::Color32::from_rgb(117, 228, 201));
        }
    }

    fn tank(&mut self, ui: &mut Ui, t: f32) {
        use guppy_garden::localization::pick;
        let study = self.book.family().study;
        let width = ui.available_width();
        ui.add_space(5.);
        ui.colored_label(crate::appearance::accent(ui), RichText::new(format!("{}  /  {}",
            pick("СЕЛЕКЦИОННАЯ СТУДИЯ", "BREEDING STUDIO"), self.book.family().display_name())).small().strong());
        let title = if self.workbench.both_hidden { pick("Аквариум и пара родителей", "Aquarium and breeding pair") }
            else { pick("Рабочий стол селекционера", "Breeder’s workbench") };
        ui.label(crate::appearance::title(title, 25.));
        ui.weak(tr(study.task()));
        let factor = if self.workbench.both_hidden { 0.47 } else { 0.36 };
        let height = (ui.ctx().content_rect().height() * factor).clamp(165., 490.);
        let size = vec2(width, (width * 0.35).clamp(130., height));
        if !self.birth_player.show(ui, size, t) {
            if self.workbench.swimming || self.book.family().mating != Mating::Pair {
                self.parent_tank(ui, size, t);
            } else {
                self.pair_portraits(ui, size, t);
            }
        }
        if self.workbench.both_hidden && matches!(self.book.planned_father(), Some(Parentage::Known(_))) {
            self.quick_forecasts(ui);
            crate::appearance::card(ui).show(ui, |ui| {
                ui.take_available_width();
                ui.horizontal_wrapped(|ui| {
                    ui.label(crate::appearance::title(pick("Следующий выводок", "Next brood"), 16.));
                    if width > 620. { ui.add_space((width - 530.).max(0.)); }
                    self.breeding_controls(ui);
                });
            });
        } else {
            self.forecast_dashboard(ui);
        }
        crate::appearance::collapsing_wrapped(ui, pick("Выбор родителей и режим аквариума", "Parent selection and aquarium mode"), |ui| {
            let stored = self.book.family().mating == Mating::Stored;
            crate::appearance::card(ui).show(ui, |ui| {
                ui.take_available_width();
                if width >= 680. {
                    ui.columns(2, |cols| {
                        self.picker(&mut cols[0], Sex::Dam);
                        if stored {
                            small(&mut cols[1], tr("Повторный помёт от предыдущего спаривания"));
                        } else {
                            self.picker(&mut cols[1], Sex::Sire);
                        }
                    });
                } else {
                    self.picker(ui, Sex::Dam);
                    if stored {
                        small(ui, tr("Повторный помёт от предыдущего спаривания"));
                    } else {
                        self.picker(ui, Sex::Sire);
                    }
                }
            });
            ui.horizontal_wrapped(|ui| {
                if self.book.family().mating == Mating::Pair {
                    ui.selectable_value(&mut self.workbench.swimming, false, pick("Сравнить родителей", "Compare parents"));
                    ui.selectable_value(&mut self.workbench.swimming, true, pick("Свободное плавание", "Free swimming"));
                }
                if let Some(index) = self.current_brood() {
                    self.brood_aquarium_button(ui, index, t);
                }
            });
        });
        if study == Study::BlueGrass {
            crate::help::Tip::BlueGrass.show(ui);
        }
        crate::help::Tip::Parents.show_with(ui, |ui| self.pair_example(ui));
        kinship::show(ui, &self.book, self.book.family().pair);
        self.tank_details(ui, study, t);
    }

    #[cfg(all(feature = "variation-preview", debug_assertions, not(target_arch = "wasm32")))]
    pub(super) fn enable_variation_preview(&mut self) {
        self.file = None;
        self.tab = Tab::Tank;
        self.variation_preview = true;
    }

    #[cfg(all(feature = "variation-preview", debug_assertions, not(target_arch = "wasm32")))]
    fn is_variation_preview(&self) -> bool {
        self.variation_preview
    }

    #[cfg(not(all(feature = "variation-preview", debug_assertions, not(target_arch = "wasm32"))))]
    fn is_variation_preview(&self) -> bool {
        false
    }

    fn cross_selected(&mut self, rng: &mut impl rand::Rng) -> Result<usize, &'static str> {
        #[cfg(all(feature = "variation-preview", debug_assertions, not(target_arch = "wasm32")))]
        if self.variation_preview {
            return self.book.cross_for_variation_preview(self.litter_size, rng);
        }
        match self.litter_size {
            Some(n) => self.book.cross_with_count(n, rng),
            None => self.book.cross(rng),
        }
    }

    fn breeding_controls(&mut self, ui: &mut Ui) {
        if self.is_variation_preview() {
            ui.label(guppy_garden::localization::pick(
                "Тестовый питомник · 50% · без сохранения и экспорта",
                "Preview nursery · 50% · saving and export disabled",
            ));
        }
        let stacked = ui.available_width() < 380.;
        crate::appearance::control_row_with_min_height(ui, crate::appearance::PRIMARY_BUTTON_HEIGHT, |ui| {
            let (action, hint) = match self.book.family().mating {
                Mating::Pair => (tr("Скрестить пару"), ""),
                Mating::Group(_) => (
                    tr("Получить групповой выводок"),
                    tr("В родословной сохранятся оба возможных отца"),
                ),
                Mating::Stored => (
                    tr("Получить повторный помёт"),
                    tr("Родители берутся из истории самки"),
                ),
            };
            if ui
                .add(crate::appearance::primary(ui, action))
                .on_hover_text(tr("Каждый малёк наследует копии от обоих родителей. У братьев и сестёр сочетания могут совпасть."))
                .clicked()
            {
                let mut rng = rand::rng();
                let result = self.cross_selected(&mut rng);
                match result {
                    Ok(index) => {
                        self.shown_brood = Some(index);
                        self.birth_player.play([BirthScene::lines(&self.book, index)]);
                        self.feedback = guppy_garden::localized_format!(
                            "Выводок №{} · {} мальков.",
                            "Brood #{} · {} fry.",
                            index + 1,
                            self.book.broods[index].count
                        );
                        self.store();
                    }
                    Err(e) => self.feedback = e.into(),
                }
            }
            if stacked { ui.end_row(); }
            egui::ComboBox::from_id_salt("litter-size")
                .height(300.)
                .selected_text(
                    self.litter_size
                        .map(|n| guppy_garden::localized_format!("{n} мальков", "{n} fry"))
                        .unwrap_or_else(|| tr("18–32 малька").into()),
                )
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.litter_size, None, tr("Обычный выводок · 18–32"));
                    for n in [6, 12, 24, 48, 80, 120] {
                        ui.selectable_value(
                            &mut self.litter_size,
                            Some(n),
                            guppy_garden::localized_format!("{n} мальков", "{n} fry"),
                        );
                    }
                })
                .response.on_hover_text(tr("Число мальков в следующем выводке. При том же сочетании родителей шанс для каждого малька одинаков при любом размере выводка."));
            if !hint.is_empty() {
                small(ui, hint);
            }
        });
    }

    fn tank_details(&mut self, ui: &mut Ui, study: Study, t: f32) {
        self.next_step(ui);
        self.maternal_observation(ui, self.book.family().pair[0], t);
        crate::appearance::collapsing_wrapped(ui, tr("Условия спаривания и прогноз"), |ui| self.mating(ui));
        crate::appearance::collapsing_wrapped(ui, tr("Как описан опыт в источнике"), |ui| {
                ui.label(tr(study.evidence()));
                if study == Study::AustinDumbo {
                    austin_outcross::show_source(ui);
                }
                if study == Study::WorkshopCross12 {
                    field_guide::workshop::cross_notes(ui);
                }
                if study == Study::WorkshopCross1 {
                    field_guide::workshop_cross1::cross_notes(ui);
                }
                if study == Study::WorkshopIvoryCross {
                    field_guide::workshop_ivory::cross_notes(ui);
                }
                if study == Study::WorkshopDragonParentage {
                    field_guide::workshop_update11::parentage_notes(ui);
                }
                if matches!(study, Study::WorkshopCross7 | Study::WorkshopCross10) {
                    field_guide::workshop_update13::cross_notes(ui, study);
                }
                if matches!(study, Study::WorkshopCross11 | Study::WorkshopCross15 | Study::WorkshopCross16) {
                    field_guide::workshop_update14::cross_notes(ui, study);
                }
                if study == Study::BlueGrass {
                    ui.horizontal_wrapped(|ui| {
                        crate::media::clip(ui, "BcnC5Hkjads", 139, tr("Расщепление · 2:19"), "Blue Grass");
                        crate::media::clip(ui, "BcnC5Hkjads", 261, tr("Три пары · 4:21"), "Blue Grass");
                        crate::media::clip(ui, "BcnC5Hkjads", 332, tr("Отбор · 5:32"), "Blue Grass");
                    });
                }
            });
        ui.separator();
        if let Some(index) = self.current_brood() {
            self.litter(ui, index, t);
        } else {
            small(
                ui,
                guppy_garden::localization::pick(
                    "У этой пары пока нет выводков. После скрещивания здесь появятся мальки.",
                    "This pair has no broods yet. Its fry will appear here after crossing.",
                ),
            );
        }
    }

    fn pair_example(&mut self, ui: &mut Ui) {
        let dam = self.book.family().pair[0];
        let mut show_blond = false;
        match self.book.planned_father() {
            Some(Parentage::Known(sire)) => {
                let [mother, father] = [dam, sire].map(|id| self.book.fish(id).expect("recorded parent").genome.blond_locus());
                let [ordinary, carriers, blond] = mother.odds(father).map(|n| n * 25);
                show_blond = ordinary < 100;
                let pair = format!("{} × {}", self.book.name(dam), self.book.name(sire));
                if show_blond {
                    ui.label(guppy_garden::localized_format!(
                        "{pair}. Для каждого малька этой пары шанс получить +/+ равен {ordinary}%, одну скрытую копию b — {carriers}%, а светлый фон b/b — {blond}%.",
                        "{pair}. Each fry of this pair has a {ordinary}% chance of +/+, a {carriers}% chance of carrying one hidden b, and a {blond}% chance of a blond b/b base."
                    ));
                } else {
                    ui.label(pair);
                }
            }
            Some(Parentage::Candidates(_)) => {
                ui.label(tr("В выводке возможны два отца. Каждый расчёт показывает результат при указанном отце."));
            }
            _ => {
                ui.label(tr("Отец неизвестен. Для родительской таблицы нужны гаметы обоих производителей."));
                return;
            }
        }
        let link = if show_blond {
            tr("Разобрать blond для этой пары")
        } else {
            guppy_garden::localization::pick("Открыть таблицу для этой пары", "Open the table for this pair")
        };
        if ui.link(link).clicked() {
            if show_blond {
                self.punnett_view = punnett::PunnettView::default();
            } else {
                self.punnett_view.select_current();
                self.punnett_view.prefer_study(self.book.family().study);
            }
            self.tab = Tab::Mendel;
        }
    }

    fn picker(&mut self, ui: &mut Ui, sex: Sex) {
        let current = self.book.family().pair[sex.slot()];
        crate::appearance::control_row(ui, |ui| {
            small(ui, sex.label());
            let mut chosen = None;
            egui::ComboBox::from_id_salt(("line-parent", sex.slot()))
                .selected_text(self.book.name(current))
                .show_ui(ui, |ui| {
                    for (i, _) in self
                        .book
                        .stock
                        .iter()
                        .enumerate()
                        .filter(|(_, f)| f.kept && f.sex == sex)
                    {
                        let id = i as FishId + 1;
                        if ui
                            .selectable_label(id == current, self.book.name(id))
                            .clicked()
                        {
                            chosen = Some(id);
                        }
                    }
                });
            if let Some(id) = chosen {
                self.select(id);
                self.workbench.inspected = sex;
            }
            if ui.small_button(tr("Осмотр"))
                .on_hover_text(tr("Открыть эту рыбу и посмотреть её генотип, родителей и промеры."))
                .clicked() {
                self.focus = Some(current);
            }
        });
    }

    fn current_brood(&self) -> Option<usize> {
        let dam = self.book.family().pair[0];
        let father = self.book.planned_father()?;
        self.book
            .family_broods(self.book.active)
            .rev()
            .find(|(_, brood)| brood.dam == dam && brood.father == father)
            .map(|(index, _)| index)
    }

    fn displayed(&self) -> Option<usize> {
        self.shown_brood
            .filter(|&i| {
                self.book
                    .broods
                    .get(i)
                    .is_some_and(|b| b.family == self.book.active)
            })
            .or_else(|| {
                self.book
                    .family_broods(self.book.active)
                    .next_back()
                    .map(|x| x.0)
            })
    }

    fn mating(&mut self, ui: &mut Ui) {
        crate::help::Tip::Mating.show(ui);
        crate::appearance::control_row(ui, |ui| {
            if ui
                .selectable_label(
                    self.book.family().mating == Mating::Pair,
                    tr("Контролируемая пара"),
                )
                .clicked()
            {
                self.book.set_pair();
                self.update(Ok(()));
            }
            if ui
                .selectable_label(
                    self.book.family().mating == Mating::Stored,
                    tr("Сперма от прошлого спаривания"),
                )
                .clicked()
            {
                let result = self.book.set_stored();
                self.update(result);
            }
            let mut other = None;
            egui::ComboBox::from_id_salt("line-group-sire")
                .selected_text(tr("Добавить второго самца"))
                .show_ui(ui, |ui| {
                    let first = self.book.family().pair[1];
                    for (i, _) in self
                        .book
                        .stock
                        .iter()
                        .enumerate()
                        .filter(|(_, f)| f.kept && f.sex == Sex::Sire)
                    {
                        let id = i as FishId + 1;
                        if id != first
                            && ui
                                .selectable_label(
                                    self.book.family().mating == Mating::Group(id),
                                    self.book.name(id),
                                )
                                .clicked()
                        {
                            other = Some(id);
                        }
                    }
                    if self
                        .book
                        .stock
                        .iter()
                        .filter(|f| f.kept && f.sex == Sex::Sire)
                        .count()
                        < 2
                    {
                        small(ui, tr("Добавьте другого самца в разделе «Семьи»."));
                    }
                });
            if let Some(id) = other {
                let result = self.book.set_group(id);
                self.update(result);
            }
        });
        match self.book.planned_father() {
            Some(Parentage::Known(sire)) => {
                ui.label(guppy_garden::localized_format!(
                    "Отец · {}",
                    "Father · {}",
                    self.book.name(sire)
                ));
                let pair = [self.book.family().pair[0], sire];
                let key = (pair, language());
                if self
                    .forecast_for
                    .as_ref()
                    .is_none_or(|(cached, _)| *cached != key)
                {
                    let [dam, sire] = pair.map(|id| self.book.fish(id).unwrap().genome);
                    self.forecast_for = Some((key, forecast(dam, sire)));
                }
                if let Some((_, rows)) = &self.forecast_for {
                    for line in rows {
                        small(ui, line);
                    }
                }
            }
            Some(Parentage::Candidates([a, b])) => {
                ui.label(guppy_garden::localized_format!(
                    "Возможные отцы · {} и {}",
                    "Possible fathers · {} and {}",
                    self.book.name(a),
                    self.book.name(b)
                ));
                small(
                    ui,
                    tr(
                        "В игре у каждого малька равный шанс происходить от одного из двух самцов. Отец отдельной рыбы в журнале остаётся неизвестным.",
                    ),
                );
            }
            _ => {
                small(
                    ui,
                    tr(
                        "Предыдущее спаривание привозной самки не наблюдали. Для расчёта этого выводка игра использует условного самца дикого типа.",
                    ),
                );
            }
        }
    }

}
