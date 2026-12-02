use bevy_egui::egui::{
    Align, Button, Label, Layout, RichText, ScrollArea, Sense, TextEdit, Ui, vec2,
};
use guppy_garden::localization::text as tr;

mod content;
mod tips;
pub(super) use tips::{Tip, blond_inheritance};
use content::{Chapter, Hit, Kind, chapters, search};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Topic {
    #[default]
    Start,
    Basics,
    Breeding,
    Genotype,
    Selection,
    Mendel,
    Standards,
    Families,
    Blond,
    BlueGrass,
    Saving,
    Atlas,
    Glossary,
}

impl Topic {
    const ALL: [Self; 13] = [
        Self::Start,
        Self::Basics,
        Self::Breeding,
        Self::Genotype,
        Self::Selection,
        Self::Mendel,
        Self::Standards,
        Self::Families,
        Self::Blond,
        Self::BlueGrass,
        Self::Saving,
        Self::Atlas,
        Self::Glossary,
    ];

    fn key(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Basics => "basics",
            Self::Breeding => "breeding",
            Self::Genotype => "genotype",
            Self::Selection => "selection",
            Self::Mendel => "mendel",
            Self::Standards => "standards",
            Self::Families => "families",
            Self::Blond => "blond",
            Self::BlueGrass => "blue-grass",
            Self::Saving => "saving",
            Self::Atlas => "atlas",
            Self::Glossary => "glossary",
        }
    }
}

#[derive(Clone, Copy, Default, Eq, PartialEq)]
pub(super) struct Location {
    topic: Topic,
    section: Option<&'static str>,
}

#[derive(Default)]
pub(super) struct Manual {
    visible: bool,
    topic: Topic,
    section: Option<&'static str>,
    query: String,
    results: Vec<Hit>,
    mobile_contents: bool,
    contents_to_top: bool,
    scroll_to_passage: bool,
    passage: Option<usize>,
    #[cfg(any(target_arch = "wasm32", test))]
    pub(super) requested_presentation: bool,
}

impl Manual {
    pub(super) fn follow_tip(&mut self, ui: &Ui) {
        if let Some(location) = tips::requested_location(ui) {
            self.open_location(location);
        }
    }

    pub(super) fn is_open(&self) -> bool {
        self.visible
    }

    pub(super) fn location(&self) -> Option<Location> {
        self.visible.then_some(Location {
            topic: self.topic,
            section: self.section,
        })
    }

    pub(super) fn open(&mut self, topic: Topic) {
        self.open_location(Location {
            topic,
            section: None,
        });
    }

    pub(super) fn open_location(&mut self, location: Location) {
        self.visible = true;
        self.query.clear();
        self.refresh_search();
        self.show_location(location);
    }

    pub(super) fn close(&mut self) {
        self.visible = false;
    }

    fn refresh_search(&mut self) {
        self.results = search(&self.query);
        self.contents_to_top = true;
        self.mobile_contents = true;
    }

    fn go_to(&mut self, topic: Topic, passage: Option<usize>) {
        self.topic = topic;
        self.section = None;
        self.passage = passage;
        self.scroll_to_passage = true;
        self.mobile_contents = false;
    }

    fn show_location(&mut self, location: Location) {
        let passage = location.section.and_then(|key| {
            chapter_for(location.topic)
                .blocks
                .iter()
                .position(|block| block.tip_key == Some(key))
        });
        self.go_to(location.topic, passage);
        self.section = location.section;
    }

    pub(super) fn show(&mut self, ui: &mut Ui, history: &mut crate::navigation::History) {
        if !self.visible {
            return;
        }
        let narrow = ui.available_width() < 700.;
        history.header(ui, |ui| {
            ui.heading(content::title());
            if ui.button(tr("Закрыть справку")).clicked() {
                self.close();
            }
        });
        if !self.visible {
            return;
        }
        ui.horizontal_wrapped(|ui| {
            if self.topic != Topic::Basics && ui.button(chapter_for(Topic::Basics).title).clicked() {
                self.open(Topic::Basics);
            }
            #[cfg(any(target_arch = "wasm32", test))]
            if ui.button(tr("Открыть презентацию")).clicked() {
                self.requested_presentation = true;
            }
        });
        crate::appearance::control_row(ui, |ui| {
            let edit_width = (ui.available_width() - 95.).clamp(115., 380.);
            let input = ui.add(
                TextEdit::singleline(&mut self.query)
                    .hint_text(tr("Поиск по справке"))
                    .desired_width(edit_width),
            );
            let clear = !self.query.is_empty() && ui.button(tr("Очистить")).clicked();
            if clear {
                self.query.clear();
                input.request_focus();
            }
            if input.changed() || clear {
                self.refresh_search();
            }
        });
        if narrow {
            let label = if self.mobile_contents {
                tr("Вернуться к теме")
            } else {
                tr("Оглавление")
            };
            if ui.button(label).clicked() {
                self.mobile_contents = !self.mobile_contents;
            }
        }
        ui.separator();
        if narrow {
            if self.mobile_contents {
                self.contents(ui);
            } else {
                self.article(ui);
            }
        } else {
            let width = ui.available_width();
            let side = (width * 0.27).clamp(210., 300.);
            let height = ui.available_height();
            ui.horizontal_top(|ui| {
                ui.allocate_ui_with_layout(
                    vec2(side, height),
                    Layout::top_down(Align::Min),
                    |ui| {
                        self.contents(ui);
                    },
                );
                ui.separator();
                ui.allocate_ui_with_layout(
                    ui.available_size(),
                    Layout::top_down(Align::Min),
                    |ui| {
                        self.article(ui);
                    },
                );
            });
        }
    }

    fn contents(&mut self, ui: &mut Ui) {
        let filtering = !self.query.trim().is_empty();
        let title = if filtering {
            guppy_garden::localized_format!(
                "Найдено тем · {}",
                "Topics found · {}",
                self.results.len()
            )
        } else {
            tr("Оглавление").into()
        };
        ui.strong(title);
        let mut chosen = None;
        let mut area = ScrollArea::vertical()
            .id_salt("help-contents")
            .auto_shrink([false, false]);
        if std::mem::take(&mut self.contents_to_top) {
            area = area.vertical_scroll_offset(0.);
        }
        area.show(ui, |ui| {
            if self.results.is_empty() {
                ui.add(Label::new(tr("Совпадений нет. Попробуйте другое слово.")).wrap());
            }
            for hit in &self.results {
                let chapter = chapter_for(hit.topic);
                if ui
                    .add(Button::selectable(hit.topic == self.topic, chapter.title).wrap())
                    .clicked()
                {
                    chosen = Some((hit.topic, hit.block));
                }
                if let Some(block) = hit.block {
                    let snippet = Label::new(RichText::new(&hit.preview).small().weak())
                        .wrap()
                        .sense(Sense::click());
                    if ui
                        .add(snippet)
                        .on_hover_text(chapter.blocks[block].text)
                        .clicked()
                    {
                        chosen = Some((hit.topic, hit.block));
                    }
                }
            }
        });
        if let Some((topic, block)) = chosen {
            self.go_to(topic, block);
        }
    }

    fn article(&mut self, ui: &mut Ui) {
        if let Some(index) = self.results.iter().position(|hit| hit.topic == self.topic) {
            let mut selected = index;
            crate::navigation::pager(ui, &mut selected, self.results.len(), |_, _| {});
            if selected != index {
                let hit = &self.results[selected];
                self.go_to(hit.topic, hit.block);
            }
        }
        let chapter = chapter_for(self.topic);
        let navigate = std::mem::take(&mut self.scroll_to_passage);
        let mut area = ScrollArea::vertical()
            .id_salt("help-article")
            .auto_shrink([false, false]);
        if navigate {
            area = area.vertical_scroll_offset(0.);
        }
        area.show(ui, |ui| {
            // Keep long paragraphs readable on large monitors.
            ui.set_max_width(ui.available_width().min(750.));
            ui.add(Label::new(RichText::new(chapter.title).heading().strong()).wrap());
            ui.add_space(6.);
            for (i, block) in chapter.blocks.iter().enumerate() {
                let mut text = match block.kind {
                    Kind::Heading => {
                        ui.add_space(8.);
                        RichText::new(block.text).strong().size(16.)
                    }
                    Kind::Bullet => RichText::new(format!("•  {}", block.text)),
                    Kind::Paragraph => RichText::new(block.text),
                };
                let targeted = self.passage == Some(i);
                if targeted {
                    text =
                        text.background_color(ui.visuals().selection.bg_fill.gamma_multiply(0.55));
                }
                let response = ui.add(Label::new(text).wrap());
                if navigate && targeted {
                    response.scroll_to_me(Some(Align::TOP));
                }
                ui.add_space(4.);
            }
        });
    }
}

fn chapter_for(topic: Topic) -> &'static Chapter {
    chapters()
        .iter()
        .find(|chapter| chapter.topic == topic)
        .expect("documented help topic")
}

#[cfg(test)]
mod tests;
