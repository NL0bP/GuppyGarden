use bevy_egui::egui;
use guppy_garden::{lineage::Strain, localization::pick};

mod catalogue;
mod groups;
use catalogue::FISH;
use groups::Group;

pub(super) fn title() -> &'static str {
    pick("150 линий · Zeke’s Guppy", "150 Strains · Zeke’s Guppy")
}

struct Entry {
    group: Group,
    caption: &'static str,
    seconds: u16,
    stock: Strain,
}

impl Entry {
    const fn new(group: Group, caption: &'static str, seconds: u16, stock: Strain) -> Self {
        Self {
            group,
            caption,
            seconds,
            stock,
        }
    }

    fn label(&self) -> String {
        format!("{} · {}", self.group.label(), self.caption)
    }

    fn matches(&self, group: Option<Group>, query: &str) -> bool {
        group.is_none_or(|group| group == self.group)
            && (query.is_empty()
                || self.label().to_lowercase().contains(query)
                || self.stock.label().to_lowercase().contains(query))
    }
}

#[derive(Default)]
pub(super) struct Page {
    group: Option<Group>,
    query: String,
    selected: usize,
}

pub(super) fn model_photo(strain: Strain) -> Option<image::RgbImage> {
    let selected = FISH.iter().position(|entry| entry.stock == strain)?;
    Page { selected, ..Default::default() }.reference().editor_photo()
}

impl Page {
    pub(super) fn reference(&self) -> super::video_reference::Reference<'static> {
        super::video_reference::Reference::chart("zW5DSPOut1g", FISH[self.selected].seconds, None)
    }

    pub(super) fn aquarium_stock(&self) -> Option<Strain> {
        let query = self.query.trim().to_lowercase();
        FISH.get(self.selected)
            .filter(|fish| fish.matches(self.group, &query))
            .map(|fish| fish.stock)
    }

    pub(super) fn show(&mut self, ui: &mut egui::Ui, controls: &mut egui::Ui) -> Option<super::BreederChoice> {
        let all = pick("Все группы", "All groups");
        controls.vertical(|ui| {
            egui::ComboBox::from_id_salt("zeke-group")
                .width(ui.available_width()).truncate()
                .selected_text(self.group.map_or(all, Group::label))
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.group, None, all);
                    for &group in Group::ALL {
                        ui.selectable_value(&mut self.group, Some(group), group.label());
                    }
                });
            ui.add(
                egui::TextEdit::singleline(&mut self.query)
                    .desired_width(ui.available_width())
                    .hint_text(pick("Найти по названию", "Search by name")),
            );
        });
        let query = self.query.trim().to_lowercase();
        let matches: Vec<usize> = FISH
            .iter()
            .enumerate()
            .filter(|(_, fish)| fish.matches(self.group, &query))
            .map(|(index, _)| index)
            .collect();
        if matches.is_empty() {
            ui.weak(pick("Совпадений нет", "No matches"));
            return None;
        }
        let mut position = matches.binary_search(&self.selected).unwrap_or(0);
        super::panels::picker(controls, "zeke-fish", &mut position, matches.len(), |i| FISH[matches[i]].label());
        self.selected = matches[position];
        let fish = &FISH[self.selected];
        let t = fish.seconds;
        ui.heading(fish.stock.label());
        crate::media::clip(ui, "zW5DSPOut1g", t, &format!("Zeke’s Guppy · {:02}:{:02}", t / 60, t % 60), &fish.label());
        crate::media::fish_keeping_tips::atlas_reference(ui, fish.stock);
        super::video_reference::pair(ui, self.reference(), fish.stock);
        ui.weak(pick(
            "В списке сохранены подписи автора. Для скрещивания игра моделирует пару по внешним признакам показанных рыб. Родословные в ролике не приведены.",
            "The list keeps the original captions. Breeding uses a pair modelled on the visible traits of the featured fish. The video gives no pedigrees.",
        ));
        super::take_line(ui, fish.stock)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use guppy_garden::{
        Sex,
        lineage::{CROWNTAIL, Genome, GenotypeSpec, ZekeLine},
    };
    use std::collections::HashSet;

    #[test]
    fn catalogue_has_timestamped_breedable_entries_and_reuses_the_blue_leopard() {
        assert_eq!(FISH.len(), 159);
        assert!(
            FISH.windows(2)
                .all(|pair| pair[0].seconds <= pair[1].seconds)
        );
        assert!(FISH.iter().all(|fish| (20..798).contains(&fish.seconds)));
        assert_eq!(
            FISH.iter().map(|f| f.stock).collect::<HashSet<_>>().len(),
            158
        );
        assert!(
            Group::ALL
                .iter()
                .all(|group| FISH.iter().any(|f| f.group == *group))
        );
        let leopards: Vec<_> = FISH
            .iter()
            .filter(|f| f.caption == "Blue Leopard")
            .collect();
        assert_eq!(leopards.len(), 2);
        assert_ne!(leopards[0].group, leopards[1].group);
        assert_eq!(leopards[0].stock, leopards[1].stock);
        for fish in FISH {
            assert!(Strain::ALL.contains(&fish.stock));
            for sex in [Sex::Dam, Sex::Sire] {
                let spec = GenotypeSpec::from_strain(fish.stock, sex);
                assert_eq!(spec.build().unwrap(), Genome::founder(fish.stock, sex));
            }
        }
        let strain = Strain::Zeke(ZekeLine::AlbinoCrownPlatinum);
        let dam = Genome::founder(strain, Sex::Dam);
        let sire = Genome::founder(strain, Sex::Sire);
        let young = Genome::offspring(dam, sire, Sex::Sire, &mut rand::rng());
        assert_ne!(young.appearance(Sex::Sire).ornaments & CROWNTAIL, 0);
        assert_eq!(young.genotype().albino, [true, true]);
    }
}
