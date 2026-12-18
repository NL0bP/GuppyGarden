use bevy_egui::egui;
use guppy_garden::{lineage::Strain, localization::pick};

mod catalogue;
use catalogue::FISH;

struct Entry {
    code: u8,
    caption: &'static str,
    seconds: u16,
    stock: Option<Strain>,
}

impl Entry {
    const fn new(code: u8, caption: &'static str, seconds: u16, stock: Option<Strain>) -> Self {
        Self {
            code,
            caption,
            seconds,
            stock,
        }
    }

    fn label(&self) -> String {
        format!("MS{} · {}", self.code, self.caption)
    }
}

pub(super) fn title() -> &'static str {
    pick("Топ-60 · Dat Guppy", "Top 60 · Dat Guppy")
}

#[derive(Default)]
pub(super) struct Page {
    selected: usize,
    alternate: bool,
    search: String,
}

pub(super) fn model_photo(strain: Strain) -> Option<image::RgbImage> {
    let selected = FISH.iter().position(|entry| entry.stock == Some(strain))?;
    Page { selected, ..Default::default() }.reference().editor_photo()
}

impl Page {
    pub(super) fn reference(&self) -> super::video_reference::Reference<'static> {
        super::video_reference::Reference::shot("y4_nitoDnZw", FISH[self.selected].seconds)
    }

    pub(super) fn aquarium_stock(&self) -> Option<Strain> {
        let fish = &FISH[self.selected];
        match (fish.code, self.alternate) {
            (13, true) => Some(Strain::YellowPlatinumAlbino),
            (47, true) => Some(Strain::ShortHalfBlackBlueRibbon),
            _ => fish.stock,
        }
    }

    pub(super) fn show(&mut self, ui: &mut egui::Ui, controls: &mut egui::Ui) -> Option<super::BreederChoice> {
        let selected = &mut self.selected;
        let previous = *selected;
        super::panels::pager(controls, selected, FISH.len(), |ui, selected| {
            egui::ComboBox::from_id_salt("dat-guppy-catalogue")
                .selected_text(FISH[*selected].label())
                .width(ui.available_width())
                .truncate()
                .height(360.)
                .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
                .show_ui(ui, |ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.search)
                            .hint_text(pick("Номер или название", "Number or name")),
                    );
                    let query = self.search.trim().to_lowercase();
                    let mut found = false;
                    for (index, fish) in FISH.iter().enumerate() {
                        let label = fish.label();
                        if query.is_empty()
                            || label.to_lowercase().contains(&query)
                            || fish
                                .stock
                                .is_some_and(|stock| stock.label().to_lowercase().contains(&query))
                        {
                            found = true;
                            if ui.selectable_value(selected, index, label).clicked() {
                                self.search.clear();
                                ui.close();
                            }
                        }
                    }
                    if !found {
                        ui.weak(pick("Совпадений нет", "No matches"));
                    }
                });
        });
        let fish = &FISH[*selected];
        if *selected != previous {
            self.alternate = false;
        }
        let t = fish.seconds;
        let link = format!(
            "{} · {:02}:{:02}",
            pick("Посмотреть в ролике", "Watch in the video"),
            t / 60,
            t % 60
        );
        crate::media::clip(ui, "y4_nitoDnZw", t, &link, &fish.label());
        let Some(mut stock) = fish.stock else {
            ui.heading(pick(
                "Гуппи в растительном аквариуме",
                "Guppies in a planted aquarium",
            ));
            ui.label(pick("В MS65 автор показывает общую группу гуппи и кормление с поверхности. У отдельных рыб нет подписей. Для выбора производителей откройте один из эпизодов MS1–MS59.", "MS65 shows a mixed group of guppies feeding at the surface. Individual fish are unlabelled. Choose a breeder from one of the MS1–MS59 entries."));
            self.reference().paint(ui, 275.);
            return None;
        };
        let alternative = match fish.code {
            13 => Some((
                Strain::YellowPlatinumAlbino,
                pick("Ленточная", "Ribbon"),
                pick("Обычные плавники", "Standard fins"),
            )),
            47 => Some((
                Strain::ShortHalfBlackBlueRibbon,
                pick("Обычный корпус", "Standard body"),
                pick("Короткий корпус", "Short body"),
            )),
            _ => None,
        };
        if let Some((other, first, second)) = alternative {
            controls.horizontal_wrapped(|ui| {
                ui.selectable_value(&mut self.alternate, false, first);
                ui.selectable_value(&mut self.alternate, true, second);
            });
            if self.alternate {
                stock = other;
            }
        }
        ui.heading(stock.label());
        match fish.code {
            1 => {
                ui.label(pick("У самца красная полоса и два оранжевых хвостовых луча. У самки светлый бок и округлый прозрачный хвост. Для скрещивания используется игровая модель Эндлера.", "The male has a red flank stripe and two orange tail rays. The female has pale flanks and a clear, rounded tail. Breeding uses the game’s Endler model."));
            }
            29 => {
                ui.label(pick("У самца зелёный металлический отблеск на боку, а широкий полукруглый хвост в этом освещении выглядит тёмно-фиолетовым.", "The male has a green metallic sheen on the flank. In this light the broad semicircular tail looks dark violet."));
            }
            45 => {
                ui.label(pick("На синем веере виден мелкий крап, под корпусом — длинные ленты. Родословная этой пары в ролике не приведена.", "The blue fan has fine stippling, with long ribbon fins below the body. The video gives no pedigree for this pair."));
            }
            58 => {
                ui.label(pick("В этом эпизоде рыб снимают сверху. Под названием Albino Blue Koi видны светло-жёлтые спины.", "This shot shows the fish from above. The fish labelled Albino Blue Koi have pale yellow backs."));
            }
            _ => {}
        }
        crate::media::fish_keeping_tips::atlas_reference(ui, stock);
        super::video_reference::pair(ui, self.reference(), stock);
        crate::appearance::collapsing_wrapped(ui, pick("Признаки игрового самца", "Traits of the male in the game"), |ui| {
                ui.label(crate::atlas_models::stock(stock, guppy_garden::Sex::Sire).description());
            });
        ui.weak(pick("MS — номер в каталоге автора. Игровая пара подобрана по видимым признакам. Наследование окраса и формы плавников рассчитывает модель игры.", "MS is the code in the filmmaker’s catalogue. The game pair represents visible traits. Colour and fin inheritance follow the game model."));
        super::take_line(ui, stock)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use guppy_garden::{
        Sex,
        lineage::{Genome, GenotypeSpec},
    };

    #[test]
    fn catalogue_preserves_source_codes_and_all_breeders_open_in_the_editor() {
        let mut codes: Vec<_> = (1..=59).collect();
        codes.push(65);
        assert_eq!(FISH.iter().map(|fish| fish.code).collect::<Vec<_>>(), codes);
        assert!(
            FISH.windows(2)
                .all(|pair| pair[0].seconds < pair[1].seconds)
        );
        assert_eq!(FISH[14].stock, FISH[29].stock);
        assert_eq!(FISH.last().unwrap().stock, None);
        for stock in FISH[..59].iter().map(|fish| fish.stock.unwrap()).chain([
            Strain::ShortHalfBlackBlueRibbon,
            Strain::YellowPlatinumAlbino,
        ]) {
            assert!(Strain::ALL.contains(&stock));
            for sex in [Sex::Dam, Sex::Sire] {
                let genome = Genome::founder(stock, sex);
                assert!(genome.valid(), "{stock:?}");
                assert_eq!(
                    GenotypeSpec::from_strain(stock, sex).build().unwrap(),
                    genome
                );
            }
        }
    }
}
