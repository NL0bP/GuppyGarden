use super::{BreederChoice, GuidePage, Sex, Topic, show_library, video_strains, workshop};

/// Coordinates belong to the exact crop, not to the strain or its saved genome.
pub(crate) struct EditorPhoto {
    pub image: image::RgbImage,
    pub landmarks: Option<super::photos::Landmarks>,
}

impl From<image::RgbImage> for EditorPhoto {
    fn from(image: image::RgbImage) -> Self {
        Self { image, landmarks: None }
    }
}

impl GuidePage {
    /// Resolve only the specimen identified by the current page. The shared
    /// aquarium can still be showing the selection from a previous page.
    pub(crate) fn edit_target(&self) -> Option<BreederChoice> {
        let stock = match self.topic {
            Topic::Photos => return self.gallery.editor_target(),
            Topic::VideoStrains => video_strains::aquarium_stock(self.video_strain, false),
            Topic::Popular => video_strains::aquarium_stock(self.popular, true),
            Topic::AquaParadise => video_strains::short_stock(self.aqua_paradise),
            Topic::MoscowCollection => self.moscow_collection.editor_source().0,
            Topic::ShortsCharts => self.shorts_charts.aquarium_stock(),
            Topic::DatGuppy => self.dat_guppy.aquarium_stock()?,
            Topic::Zeke => self.zeke.aquarium_stock()?,
            Topic::FishUa => return Some(self.fish_ua.aquarium_model()),
            Topic::FishKeepingTips => {
                crate::media::fish_keeping_tips::ATLAS
                    .get(self.fish_keeping_tips)?
                    .stock
            }
            Topic::Workshop => workshop::editor_source(self.workshop_entry)?.0,
            Topic::ShowLibrary => show_library::editor_stock(self)?,
            Topic::RegionalNames => self
                .regional_names
                .aquarium_selection_is_visible()
                .then(|| self.regional_names.aquarium_stock())?,
            Topic::Pedigrees | Topic::Standards | Topic::Sources => return None,
        };
        Some((stock, Sex::Sire))
    }

    /// The editor can switch lines without changing the open atlas page.
    /// Prefer a dedicated portrait over a video frame or chart.
    pub(crate) fn model_photo(&self, strain: super::Strain, sex: Sex) -> Option<EditorPhoto> {
        let target = (strain, sex);
        if let Some(image) = super::photos::model_photo(target) {
            return Some(image);
        }
        if self.edit_target() == Some(target)
            && (!matches!(self.topic, Topic::FishUa) || self.fish_ua.source_sex() == sex)
            && let Some(image) = self.edit_photo()
        {
            return Some(image);
        }
        if let Some(image) = super::fish_ua::model_photo(target) {
            return Some(image.into());
        }
        if sex == Sex::Dam {
            return None;
        }
        super::moscow_collection::model_photo(strain)
            .or_else(|| video_strains::model_photo(strain))
            .or_else(|| super::dat_guppy::model_photo(strain))
            .or_else(|| super::regional_names::model_photo(strain))
            .or_else(|| super::zeke::model_photo(strain))
            .or_else(|| super::shorts_charts::model_photo(strain))
            .or_else(|| {
                [0, 2].into_iter().filter_map(workshop::editor_source)
                    .find(|(stock, _)| *stock == strain)?.1.editor_photo()
            })
            .map(EditorPhoto::from)
    }

    /// Decode the selected crop at the original resolution only on opening
    /// the editor. A playable stock can have no matching bundled image.
    pub(crate) fn edit_photo(&self) -> Option<EditorPhoto> {
        self.edit_target()?;
        let reference = match self.topic {
            Topic::Photos => return self.gallery.editor_photo(),
            Topic::VideoStrains | Topic::Popular | Topic::AquaParadise => {
                video_strains::editor_reference(self)?
            }
            Topic::MoscowCollection => self.moscow_collection.editor_source().1,
            Topic::ShortsCharts => return self.shorts_charts.editor_photo().map(EditorPhoto::from),
            Topic::DatGuppy => self.dat_guppy.reference(),
            Topic::Zeke => self.zeke.reference(),
            Topic::FishUa => self.fish_ua.reference(),
            Topic::RegionalNames => self.regional_names.reference(),
            Topic::Workshop => workshop::editor_source(self.workshop_entry)?.1,
            Topic::FishKeepingTips
            | Topic::ShowLibrary
            | Topic::Pedigrees
            | Topic::Standards
            | Topic::Sources => return None,
        };
        reference.editor_photo().map(EditorPhoto::from)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::field_guide::{Strain, video_reference::Reference};

    #[test]
    fn atlas_editor_uses_the_selected_gallery_crop_and_subject() {
        let mut page = GuidePage::default();
        assert_eq!(page.edit_target(), Some((Strain::MoscowBlue, Sex::Dam)));
        assert_eq!(page.edit_photo().unwrap().image.dimensions(), (370, 256));
        page.gallery.open("arowana-fins", 1);
        assert_eq!(page.edit_target(), Some((Strain::CobaltSail, Sex::Sire)));
        let frame = page.edit_photo().unwrap();
        assert_eq!(frame.image.dimensions(), (404, 202));
        let sample = page.model_photo(Strain::CobaltSail, Sex::Sire).unwrap();
        assert_eq!(frame.landmarks.as_ref().unwrap().mouth, [337, 127]);
        assert_eq!(sample.landmarks, frame.landmarks);
        page.gallery.open("gulfstream", 2);
        assert!(page.edit_target().is_none() && page.edit_photo().is_none());
    }

    #[test]
    fn atlas_editor_selects_the_line_still_and_respects_fish_ua_crops() {
        let mut page = GuidePage {
            topic: Topic::MoscowCollection,
            ..Default::default()
        };
        assert_eq!(
            page.edit_target(),
            Some((Strain::BerlinHalfBlackRed, Sex::Sire))
        );
        let frame = Reference::shot("hsfeVR3uhVk", 128).editor_photo().unwrap();
        assert_eq!(page.edit_photo().unwrap().image.as_raw(), frame.as_raw());
        page.topic = Topic::FishUa;
        assert_eq!(
            page.edit_target(),
            Some((Strain::DumboRedMosaic, Sex::Sire))
        );
        assert_eq!(page.edit_photo().unwrap().image.dimensions(), (292, 204));
        for topic in [
            Topic::VideoStrains,
            Topic::AquaParadise,
            Topic::DatGuppy,
            Topic::Zeke,
            Topic::Workshop,
            Topic::RegionalNames,
            Topic::ShortsCharts,
        ] {
            page.topic = topic;
            assert!(page.edit_target().is_some() && page.edit_photo().is_some());
        }
    }

    #[test]
    fn atlas_editor_does_not_substitute_unrelated_photos_or_multiple_stocks() {
        let mut page = GuidePage {
            topic: Topic::Popular,
            popular: 4,
            ..Default::default()
        };
        assert_eq!(page.edit_target(), Some((Strain::RedCobra, Sex::Sire)));
        assert!(page.edit_photo().is_none());
        page.popular = 5;
        assert_eq!(page.edit_target(), Some((Strain::GoldenCobra, Sex::Sire)));
        assert!(page.edit_photo().is_some());
        page.topic = Topic::FishKeepingTips;
        assert!(page.edit_target().is_some() && page.edit_photo().is_none());
        page.workshop_entry = 1;
        for topic in [
            Topic::Workshop,
            Topic::Standards,
            Topic::Sources,
            Topic::Pedigrees,
        ] {
            page.topic = topic;
            assert!(page.edit_target().is_none() && page.edit_photo().is_none());
        }
    }
}
