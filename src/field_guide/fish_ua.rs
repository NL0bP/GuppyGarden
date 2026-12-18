use bevy_egui::egui;
use guppy_garden::{
    Sex,
    lineage::Strain,
    localization::pick,
};

mod slides;
mod crops;
use slides::SLIDES;
use super::video_reference::{self, Reference};

const SOURCE: &str = "ZY_k185YS0Q";

pub(super) fn title() -> &'static str {
    pick("Основные породы · Fish UA", "Main strains · Fish UA")
}

type Text = (&'static str, &'static str);

fn local((ru, en): Text) -> &'static str {
    pick(ru, en)
}

struct Slide {
    name: Text,
    seconds: u16,
    note: Text,
    fish: &'static [(&'static str, Strain)],
}

struct Scene {
    label: Text,
    seconds: u16,
    stock: Strain,
    sex: Sex,
    note: Text,
}

const SCENES: &[Scene] = &[
    Scene {
        label: ("Получёрная белая", "Half Black White"),
        seconds: 208,
        stock: Strain::HalfBlackWhite,
        sex: Sex::Dam,
        note: (
            "У самки округлое серебристое брюшко, тёмный хвостовой стебель и полупрозрачный белый веер. На вставке автор показывает самца HB White для сравнения.",
            "The female has a rounded silver belly, dark peduncle and translucent white fan. The inset shows a male HB White for comparison.",
        ),
    },
    Scene {
        label: ("«Клубничка»", "Strawberry"),
        seconds: 228,
        stock: Strain::PlantedStrawberry,
        sex: Sex::Sire,
        note: (
            "Так автор зовёт своего самца. На его медном веере видны тёмные пятна, у основания хвоста — чернильная полоса. Во вставке у HB Red веер сплошной красный. Игровая пара передаёт внешность рыбки из травника.",
            "Strawberry is the keeper’s nickname for this male. His copper fan bears dark spots, with an inky band on the rear body. The HB Red in the inset has a solid red tail. The game pair is based on the tank fish.",
        ),
    },
    Scene {
        label: ("Пёстрая мозаика", "Pied mosaic"),
        seconds: 256,
        stock: Strain::PlantedMosaic,
        sex: Sex::Sire,
        note: (
            "У самца голубовато-серебристый бок. На светлом хвосте видны крупные тёмные отметины. Автор сравнивает его с Red Mosaic HM и говорит о смешанном происхождении.",
            "The male has a silvery blue flank and large dark markings on a pale tail. The keeper compares him with Red Mosaic HM and describes mixed stock.",
        ),
    },
    Scene {
        label: ("Сравнение с Japan Blue", "Japan Blue comparison"),
        seconds: 268,
        stock: Strain::PlantedStrawberry,
        sex: Sex::Sire,
        note: (
            "Во вставке Japanese Blue RedTail виден красный веер. У рыбки перед камерой тёмная задняя половина корпуса и оранжевый пятнистый хвост. Здесь повторно доступна игровая пара «Клубнички».",
            "The Japanese Blue RedTail inset shows a red fan. The fish in front of the camera has a dark rear body and spotted orange tail. This scene links to the same Strawberry pair.",
        ),
    },
    Scene {
        label: ("Эндлер", "Endler"),
        seconds: 280,
        stock: Strain::Endler,
        sex: Sex::Sire,
        note: (
            "Автор представляет рыбу как Эндлера и отмечает, что в аквариуме она выглядит ярче, чем на записи. В игре для сравнения доступна линия Эндлера.",
            "The keeper identifies this fish as an Endler and says it looks brighter in the tank than on camera. The existing Endler stock is available for comparison.",
        ),
    },
    Scene {
        label: ("Самка с жёлтой мозаикой", "Yellow mosaic female"),
        seconds: 296,
        stock: Strain::PlantedYellowMosaic,
        sex: Sex::Dam,
        note: (
            "У самки светлое брюшко, тёмный хвостовой стебель и желтоватый веер с тёмными пятнами. Автор отдельно уточняет цвет хвоста словом yellow.",
            "The female has a pale belly, dark peduncle and yellowish fan with dark spots. The keeper specifically labels the tail colour yellow.",
        ),
    },
];

#[derive(Default)]
pub(super) struct Page {
    tank: bool,
    slide: usize,
    specimen: usize,
    scene: usize,
    portrait_sex: Option<Sex>,
}

pub(super) fn model_photo((strain, sex): super::BreederChoice) -> Option<image::RgbImage> {
    if let Some(scene) = SCENES.iter().position(|s| (s.stock, s.sex) == (strain, sex)) {
        return Page { tank: true, scene, ..Default::default() }.reference().editor_photo();
    }
    if sex == Sex::Sire {
        for (slide, entry) in SLIDES.iter().enumerate() {
            if let Some(specimen) = entry.fish.iter().position(|fish| fish.1 == strain) {
                return Page { slide, specimen, ..Default::default() }.reference().editor_photo();
            }
        }
    }
    None
}

impl Page {
    // Switching the aquarium portrait does not change the sex in the source.
    pub(super) fn source_sex(&self) -> Sex {
        if self.tank { SCENES[self.scene].sex } else { Sex::Sire }
    }

    pub(super) fn reference(&self) -> Reference<'static> {
        if self.tank {
            Reference::shot(SOURCE, SCENES[self.scene].seconds)
        } else {
            let seconds = SLIDES[self.slide].seconds;
            Reference::chart(SOURCE, seconds, crops::regions(seconds).get(self.specimen).copied())
        }
    }

    pub(super) fn aquarium_model(&self) -> (Strain, Sex) {
        if self.tank {
            let scene = &SCENES[self.scene];
            (scene.stock, self.portrait_sex.unwrap_or(scene.sex))
        } else {
            let slide = &SLIDES[self.slide];
            let stock = slide.fish[self.specimen].1;
            (stock, self.portrait_sex.unwrap_or(Sex::Sire))
        }
    }

    pub(super) fn show(&mut self, ui: &mut egui::Ui, controls: &mut egui::Ui) -> Option<super::BreederChoice> {
        let previous = (self.tank, self.slide, self.specimen, self.scene);
        controls.vertical(|ui| {
            ui.selectable_value(
                &mut self.tank,
                false,
                pick("Породные таблицы", "Strain charts"),
            );
            ui.selectable_value(
                &mut self.tank,
                true,
                pick("Живые рыбы из травника", "Fish in the planted tank"),
            );
        });
        let (stock, seconds, note, default_sex) = if self.tank {
            super::panels::picker(controls, "fish-ua-scene", &mut self.scene, SCENES.len(), |i| local(SCENES[i].label));
            let scene = &SCENES[self.scene];
            (scene.stock, scene.seconds, scene.note, scene.sex)
        } else {
            let old_slide = self.slide;
            super::panels::picker(controls, "fish-ua-group", &mut self.slide, SLIDES.len(), |i| local(SLIDES[i].name));
            if old_slide != self.slide { self.specimen = 0; }
            let slide = &SLIDES[self.slide];
            super::panels::picker(controls, "fish-ua-specimen", &mut self.specimen, slide.fish.len(), |i| slide.fish[i].0);
            (
                slide.fish[self.specimen].1,
                slide.seconds,
                slide.note,
                Sex::Sire,
            )
        };
        if previous != (self.tank, self.slide, self.specimen, self.scene) {
            self.portrait_sex = None;
        }
        ui.heading(stock.label());
        ui.label(local(note));
        crate::media::clip(ui, SOURCE, seconds, &format!("Fish UA 2022 · {}:{:02}", seconds / 60, seconds % 60), stock.label());
        crate::media::fish_keeping_tips::atlas_reference(ui, stock);
        let reference = self.reference();
        let sex = self.portrait_sex.get_or_insert(default_sex);
        controls.horizontal_wrapped(|ui| {
            ui.selectable_value(sex, Sex::Dam, pick("Самка", "Female"));
            ui.selectable_value(sex, Sex::Sire, pick("Самец", "Male"));
        });
        let look = crate::atlas_models::stock(stock, *sex);
        video_reference::compare(ui, reference, |ui, height| {
            super::video_strains::portrait(ui, *sex, look, height);
        });
        if *sex != default_sex {
            ui.weak(pick("Переключатель пола меняет только игровую модель.", "The sex selector changes the game model."));
        }
        ui.weak(pick(
            "На портрете показана игровая модель. Наследование признаков рассчитывает питомник.",
            "The portrait shows the game model. The nursery simulates trait inheritance.",
        ));
        super::take_line(ui, stock)
    }
}

#[test]
fn atlas_editor_follows_the_selected_fish_ua_portrait_sex() {
    let mut page = Page { tank: true, ..Default::default() };
    assert_eq!(page.aquarium_model(), (Strain::HalfBlackWhite, Sex::Dam));
    page.portrait_sex = Some(Sex::Sire);
    assert_eq!(page.aquarium_model(), (Strain::HalfBlackWhite, Sex::Sire));
    assert_eq!(page.reference().editor_photo().unwrap().dimensions(), (960, 540));
}

#[cfg(test)]
mod tests {
    use super::*;
    use guppy_garden::lineage::{Genome, SPARSE_TAIL_SPOTS, HALF_BLACK};

    #[test]
    fn charts_and_live_scenes_resolve_to_breeders() {
        assert_eq!(SLIDES.iter().map(|s| s.fish.len()).sum::<usize>(), 70);
        for slide in SLIDES {
            let regions = crops::regions(slide.seconds);
            assert_eq!(regions.len(), slide.fish.len(), "slide {}", slide.seconds);
            assert!(regions.iter().all(|[x0, y0, x1, y1]| x0 < x1 && y0 < y1 && *x1 <= 400 && *y1 <= 225));
        }
        for stock in SLIDES
            .iter()
            .flat_map(|s| s.fish.iter().map(|&(_, stock)| stock))
            .chain(SCENES.iter().map(|s| s.stock))
        {
            assert!(Strain::ALL.contains(&stock));
            for sex in [Sex::Sire, Sex::Dam] {
                assert!(Genome::founder(stock, sex).valid());
            }
        }
        assert_eq!(SCENES[1].stock, SCENES[3].stock);
        let marks = Genome::founder(SCENES[1].stock, Sex::Sire)
            .appearance(Sex::Sire)
            .ornaments;
        assert_eq!(marks & (SPARSE_TAIL_SPOTS | HALF_BLACK), SPARSE_TAIL_SPOTS | HALF_BLACK);
    }
}
