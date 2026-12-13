use super::{GuidePage, Topic, video_strains};
use crate::fish_art::BroodAge;
use guppy_garden::{
    Sex,
    breeding_room::Origin,
    lineage::{Appearance, Strain, TailForm},
    localization::pick,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Specimen {
    pub(super) sex: Sex,
    pub(super) appearance: Appearance,
    pub(super) age: BroodAge,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Selection {
    pub(super) title: String,
    pub(super) specimens: Vec<Specimen>,
}

fn specimen(sex: Sex, appearance: Appearance, age: BroodAge) -> Specimen {
    Specimen {
        sex,
        appearance,
        age,
    }
}

fn stock_specimen(stock: Strain, sex: Sex) -> Specimen {
    specimen(sex, crate::atlas_models::origin(Origin::Stock(stock), sex), BroodAge::ADULT)
}

fn stock_pair(stock: Strain) -> Selection {
    Selection {
        title: stock.label().to_owned(),
        specimens: vec![
            stock_specimen(stock, Sex::Dam),
            stock_specimen(stock, Sex::Sire),
        ],
    }
}

fn stocks(title: impl Into<String>, values: impl IntoIterator<Item = Strain>) -> Option<Selection> {
    let values: Vec<_> = values.into_iter().collect();
    if values.is_empty() {
        return None;
    }
    let mut specimens = Vec::with_capacity(values.len() * 2);
    for stock in values {
        specimens.push(stock_specimen(stock, Sex::Dam));
        specimens.push(stock_specimen(stock, Sex::Sire));
    }
    Some(Selection {
        title: title.into(),
        specimens,
    })
}

fn form_pair(form: TailForm) -> Selection {
    Selection {
        title: guppy_garden::localized_format!(
            "Выставочная форма · {}",
            "Show form · {}",
            form.label()
        ),
        specimens: [Sex::Dam, Sex::Sire]
            .into_iter()
            .map(|sex| specimen(sex, crate::atlas_models::origin(Origin::Form(form), sex), BroodAge::ADULT))
            .collect(),
    }
}

pub(super) fn initial() -> Selection {
    stock_pair(Strain::Wild)
}

pub(super) fn for_page(page: &GuidePage) -> Option<Selection> {
    match page.topic {
        Topic::Photos => page.gallery.aquarium_stock().map(stock_pair),
        Topic::VideoStrains => Some(stock_pair(video_strains::aquarium_stock(
            page.video_strain,
            false,
        ))),
        Topic::Popular => Some(stock_pair(video_strains::aquarium_stock(
            page.popular,
            true,
        ))),
        Topic::AquaParadise | Topic::MoscowCollection => None,
        Topic::ShortsCharts => Some(stock_pair(page.shorts_charts.aquarium_stock())),
        Topic::DatGuppy => page.dat_guppy.aquarium_stock().map(stock_pair),
        Topic::Zeke => page.zeke.aquarium_stock().map(stock_pair),
        Topic::FishUa => {
            let (stock, sex) = page.fish_ua.aquarium_model();
            Some(Selection {
                title: guppy_garden::localized_format!(
                    "{} · {}",
                    "{} · {}",
                    stock.label(),
                    if sex == Sex::Dam {
                        pick("самка", "female")
                    } else {
                        pick("самец", "male")
                    }
                ),
                specimens: vec![stock_specimen(stock, sex)],
            })
        }
        Topic::FishKeepingTips => crate::media::fish_keeping_tips::ATLAS
            .get(page.fish_keeping_tips)
            .map(|entry| stock_pair(entry.stock)),
        Topic::Workshop => {
            let specimens = super::workshop::aquarium_examples(
                page.workshop_entry,
                page.workshop_report10_entry,
            )
            .into_iter()
            .map(|(sex, appearance, age)| specimen(sex, appearance, age))
            .collect::<Vec<_>>();
            (!specimens.is_empty()).then(|| Selection {
                title: pick(
                    "Выбранный пример Guppy Workshop",
                    "Selected Guppy Workshop example",
                )
                .to_owned(),
                specimens,
            })
        }
        Topic::ShowLibrary => {
            let (title, stock, form) = super::show_library::aquarium_models(page);
            let mut specimens = Vec::new();
            if let Some(stock) = stock {
                specimens.extend(stock_pair(stock).specimens);
            }
            if let Some(form) = form {
                specimens.extend(form_pair(form).specimens);
            }
            (!specimens.is_empty()).then_some(Selection { title, specimens })
        }
        Topic::RegionalNames => page
            .regional_names
            .aquarium_selection_is_visible()
            .then(|| stock_pair(page.regional_names.aquarium_stock())),
        Topic::Pedigrees => {
            let entries = super::pedigrees::aquarium_stocks(page.case);
            stocks(
                pick(
                    "Линии выбранной родословной",
                    "Strains in the selected pedigree",
                ),
                entries.iter().copied(),
            )
        }
        Topic::Standards => Some(form_pair(super::STANDARDS[page.standard].form)),
        Topic::Sources => None,
    }
}
