use super::{Slot, read_bytes, write_json};
use guppy_garden::{
    Sex,
    lineage::{GenotypeSpec, Strain},
    localization::pick,
};
use serde::{Deserialize, Serialize};
use std::{collections::HashSet, io};

const FILE_NAME: &str = "atlas-models.json";
const VERSION: u32 = 1;

#[cfg(not(target_arch = "wasm32"))]
type Target = Slot;
#[cfg(target_arch = "wasm32")]
type Target = String;

fn sibling(lines: &Slot) -> Target {
    #[cfg(not(target_arch = "wasm32"))]
    {
        lines.with_file_name(FILE_NAME)
    }
    #[cfg(target_arch = "wasm32")]
    {
        lines.rsplit_once('/').map_or_else(
            || FILE_NAME.to_owned(),
            |(prefix, _)| format!("{prefix}/{FILE_NAME}"),
        )
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Edit {
    strain: Strain,
    sex: Sex,
    spec: GenotypeSpec,
}

impl Edit {
    fn validate(&self) -> io::Result<()> {
        if self.sex != self.spec.sex {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                pick(
                    "Пол модели не совпадает с генотипом.",
                    "Model sex and genotype do not match.",
                ),
            ));
        }
        self.spec
            .build()
            .map_err(|why| io::Error::new(io::ErrorKind::InvalidData, why))?;
        Ok(())
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    version: u32,
    models: Vec<Edit>,
}

fn read_models(target: &Target) -> io::Result<Vec<Edit>> {
    let bytes = match read_bytes(target) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e),
    };
    let file: File = serde_json::from_slice(&bytes)?;
    if file.version != VERSION {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            pick(
                "Неизвестная версия моделей атласа.",
                "Unsupported atlas model version.",
            ),
        ));
    }
    let mut keys = HashSet::new();
    for edit in &file.models {
        edit.validate()?;
        if !keys.insert((edit.strain, edit.sex.slot())) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                pick(
                    "Для одной рыбы сохранено несколько моделей.",
                    "Duplicate atlas model.",
                ),
            ));
        }
    }
    Ok(file.models)
}

/// Local catalogue changes, independent of the nursery and its pedigree.
#[derive(Default)]
pub(crate) struct Models {
    models: Vec<Edit>,
    target: Option<Target>,
    load_error: Option<String>,
}

impl Models {
    pub(crate) fn load(slot: Option<&Slot>, writable: bool) -> Self {
        let Some(target) = slot.map(sibling) else {
            return Self::default();
        };
        match read_models(&target) {
            Ok(models) => Self {
                models,
                target: writable.then_some(target),
                load_error: None,
            },
            Err(err) => Self {
                load_error: Some(format!("{FILE_NAME} · {err}")),
                ..Self::default()
            },
        }
    }

    pub(crate) fn is_persistent(&self) -> bool {
        self.target.is_some()
    }

    pub(crate) fn load_error(&self) -> Option<&str> {
        self.load_error.as_deref()
    }

    pub(crate) fn entries(&self) -> impl Iterator<Item = (Strain, Sex, GenotypeSpec)> + '_ {
        self.models.iter().map(|m| (m.strain, m.sex, m.spec))
    }

    pub(crate) fn get(&self, strain: Strain, sex: Sex) -> Option<GenotypeSpec> {
        self.models
            .iter()
            .find(|m| m.strain == strain && m.sex == sex)
            .map(|m| m.spec)
    }

    pub(crate) fn write(
        &mut self,
        strain: Strain,
        sex: Sex,
        spec: Option<GenotypeSpec>,
    ) -> io::Result<()> {
        if let Some(message) = &self.load_error {
            return Err(io::Error::new(io::ErrorKind::InvalidData, message.clone()));
        }
        let mut next = File {
            version: VERSION,
            models: self.models.clone(),
        };
        let index = next
            .models
            .iter()
            .position(|m| m.strain == strain && m.sex == sex);
        if let Some(spec) = spec {
            let edit = Edit { strain, sex, spec };
            edit.validate()?;
            if let Some(i) = index {
                next.models[i] = edit;
            } else {
                next.models.push(edit);
            }
        } else if let Some(i) = index {
            next.models.remove(i);
        } else {
            return Ok(());
        }
        if let Some(target) = &self.target {
            // A second browser tab or an external edit can invalidate our copy.
            if read_models(target)? != self.models {
                return Err(io::Error::other(pick(
                    "Модели атласа изменились. Откройте игру заново.",
                    "Atlas models changed. Reopen the game.",
                )));
            }
            write_json(target, &next)?;
        }
        self.models = next.models;
        Ok(())
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use guppy_garden::{
        Sex::{Dam, Sire},
        lineage::{ColorRegion, DecorativeSpot, VisualMeasure},
    };
    use std::fs;

    fn custom(sex: Sex) -> GenotypeSpec {
        let mut spec = GenotypeSpec::from_strain(Strain::TuxedoKoi, sex);
        spec.set_visual_measure(VisualMeasure::HeadWidth, 136)
            .unwrap();
        assert!(spec.set_spot(
            3,
            Some(DecorativeSpot {
                region: ColorRegion::Dorsal,
                center: [45, 70],
                radii: [9, 8],
                rgb: [13, 30, 45],
            })
        ));
        spec
    }

    #[test]
    fn atlas_editor_reopens_edits_and_resets_only_the_selected_sex_and_strain() {
        let dir = tempfile::tempdir().unwrap();
        let slot = dir.path().join("lines.json");
        fs::write(&slot, b"nursery").unwrap();
        let mut atlas = Models::load(Some(&slot), true);
        assert!(atlas.is_persistent());
        assert!(atlas.load_error().is_none());
        let (dam, sire) = (custom(Dam), custom(Sire));
        atlas.write(Strain::Wild, Dam, Some(dam)).unwrap();
        atlas.write(Strain::Wild, Sire, Some(sire)).unwrap();
        atlas.write(Strain::MoscowBlue, Sire, Some(sire)).unwrap();
        let mut changed = sire;
        changed.set_region_color(ColorRegion::Head, [230, 120, 45]);
        atlas.write(Strain::Wild, Sire, Some(changed)).unwrap();
        let mut reopened = Models::load(Some(&slot), true);
        assert_eq!(reopened.entries().count(), 3);
        assert_eq!(reopened.get(Strain::Wild, Sire), Some(changed));
        reopened.write(Strain::Wild, Sire, None).unwrap();
        let after = Models::load(Some(&slot), true);
        assert_eq!(after.get(Strain::Wild, Sire), None);
        assert_eq!(after.get(Strain::Wild, Dam), Some(dam));
        assert_eq!(after.get(Strain::MoscowBlue, Sire), Some(sire));
        assert_eq!(fs::read(slot).unwrap(), b"nursery");
    }

    #[test]
    fn atlas_editor_read_only_or_no_slot_keeps_changes_in_memory() {
        let dir = tempfile::tempdir().unwrap();
        let slot = dir.path().join("lines.json");
        let mut saved = Models::load(Some(&slot), true);
        saved.write(Strain::Wild, Dam, Some(custom(Dam))).unwrap();
        let readonly = Models::load(Some(&slot), false);
        assert_eq!(readonly.get(Strain::Wild, Dam), Some(custom(Dam)));
        for mut atlas in [readonly, Models::load(None, true), Models::default()] {
            assert!(!atlas.is_persistent());
            atlas.write(Strain::Wild, Dam, None).unwrap();
            atlas.write(Strain::Wild, Sire, Some(custom(Sire))).unwrap();
            assert_eq!(atlas.get(Strain::Wild, Sire), Some(custom(Sire)));
            assert!(atlas.get(Strain::Wild, Dam).is_none());
        }
        let reopened = Models::load(Some(&slot), true);
        assert_eq!(reopened.get(Strain::Wild, Dam), Some(custom(Dam)));
        assert!(reopened.get(Strain::Wild, Sire).is_none());
    }

    #[test]
    fn atlas_editor_rejects_malformed_duplicate_and_unbuildable_models_without_overwriting() {
        let dir = tempfile::tempdir().unwrap();
        let slot = dir.path().join("lines.json");
        let path = dir.path().join(FILE_NAME);
        let edit = Edit {
            strain: Strain::Wild,
            sex: Dam,
            spec: custom(Dam),
        };
        let mut bad = edit;
        bad.spec.maculatus = true;
        let file = |version, models| serde_json::to_vec(&File { version, models }).unwrap();
        for bytes in [
            b"{".to_vec(),
            file(VERSION + 1, vec![edit]),
            file(VERSION, vec![edit, edit]),
            file(VERSION, vec![Edit { sex: Sire, ..edit }]),
            file(VERSION, vec![bad]),
        ] {
            fs::write(&path, &bytes).unwrap();
            let mut atlas = Models::load(Some(&slot), true);
            assert!(atlas.load_error().is_some());
            assert_eq!(atlas.entries().count(), 0);
            assert!(atlas.write(Strain::Wild, Dam, Some(edit.spec)).is_err());
            assert!(atlas.write(Strain::Wild, Dam, None).is_err());
            assert_eq!(fs::read(&path).unwrap(), bytes);
        }
    }

    #[test]
    fn atlas_editor_failed_writes_preserve_live_and_saved_models() {
        let dir = tempfile::tempdir().unwrap();
        let slot = dir.path().join("lines.json");
        let path = dir.path().join(FILE_NAME);
        let mut atlas = Models::load(Some(&slot), true);
        let dam = custom(Dam);
        atlas.write(Strain::Wild, Dam, Some(dam)).unwrap();
        let before = fs::read(&path).unwrap();
        let mut invalid = dam;
        invalid.maculatus = true;
        assert!(atlas.write(Strain::Wild, Dam, Some(invalid)).is_err());
        assert!(atlas.write(Strain::Wild, Dam, Some(custom(Sire))).is_err());
        assert_eq!(fs::read(&path).unwrap(), before);
        let mut concurrent = Models::load(Some(&slot), true);
        concurrent
            .write(Strain::Wild, Sire, Some(custom(Sire)))
            .unwrap();
        let external = fs::read(&path).unwrap();
        assert!(atlas.write(Strain::Wild, Dam, None).is_err());
        assert_eq!(fs::read(&path).unwrap(), external);
        fs::write(&path, b"corrupted").unwrap();
        assert!(atlas.write(Strain::Wild, Dam, None).is_err());
        assert_eq!(atlas.get(Strain::Wild, Dam), Some(dam));
        assert_eq!(fs::read(path).unwrap(), b"corrupted");
    }
}
