use guppy_garden::breeding_room::BreedingRoom;
use guppy_garden::{ColorModel, Garden};
use serde::{Deserialize, Serialize};
use std::io;

pub(crate) mod atlas;
#[cfg(target_arch = "wasm32")]
mod browser;
#[cfg(target_arch = "wasm32")]
pub use browser::*;
#[cfg(not(target_arch = "wasm32"))]
mod native;
#[cfg(not(target_arch = "wasm32"))]
pub use native::*;

pub(super) struct SaveSlots {
    pub(super) lines: Slot,
    pub(super) blond: Slot,
    display: Slot,
    classic: Slot,
    reset_marker: Slot,
}

impl SaveSlots {
    const RESET_TOKEN: &'static str = "guppy-garden-reset-v1";

    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn in_directory(dir: &std::path::Path) -> Self {
        Self {
            lines: dir.join("lines.json"),
            blond: file_in(dir, ColorModel::Blond),
            display: dir.join("display.json"),
            classic: file_in(dir, ColorModel::Classic),
            reset_marker: dir.join("reset.pending"),
        }
    }

    #[cfg(target_arch = "wasm32")]
    pub(super) fn for_browser() -> Self {
        Self {
            lines: "guppy-garden/lines.json",
            blond: "guppy-garden/blond.json",
            display: "guppy-garden/display.json",
            classic: "guppy-garden/garden.json",
            reset_marker: "guppy-garden/reset.pending",
        }
    }

    pub(super) fn existing_classic(&self) -> Option<Slot> {
        Some(&self.classic)
            .filter(|slot| slot_exists(slot))
            .cloned()
    }

    pub(super) fn load_display(&self) -> crate::appearance::DisplaySettings {
        read_bytes(&self.display)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .map(crate::appearance::DisplaySettings::normalized)
            .unwrap_or_default()
    }

    pub(super) fn save_display(&self, display: crate::appearance::DisplaySettings) -> io::Result<()> {
        write_json(&self.display, &display)
    }

    pub(super) fn begin_reset(&self) -> io::Result<()> {
        write_json(&self.reset_marker, &Self::RESET_TOKEN)
    }

    // Once the marker exists, every old save is obsolete. Keep it until all
    // three slots have been removed so either platform can resume an interrupted reset.
    pub(super) fn finish_pending_reset(&self, writable: bool) -> io::Result<bool> {
        let marker = match read_bytes(&self.reset_marker) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(false),
            Err(e) => return Err(e),
            Ok(marker) => marker,
        };
        if serde_json::from_slice::<&str>(&marker)? != Self::RESET_TOKEN {
            return Err(io::ErrorKind::InvalidData.into());
        }
        if !writable {
            return Err(io::ErrorKind::WouldBlock.into());
        }
        for slot in [&self.lines, &self.blond, &self.classic, &self.reset_marker] {
            remove_slot(slot)?;
        }
        Ok(true)
    }
}

fn version(model: ColorModel) -> u32 {
    match model {
        ColorModel::Classic => 1,
        ColorModel::Blond => 2,
    }
}

#[derive(Serialize, Deserialize)]
struct Save<T> {
    version: u32,
    garden: T,
}

fn decode(bytes: &[u8], model: ColorModel) -> io::Result<Garden> {
    let saved: Save<Garden> = serde_json::from_slice(bytes)?;
    if saved.version != version(model) || saved.garden.model != model || !saved.garden.valid() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Некорректный формат сохранения",
        ));
    }
    Ok(saved.garden)
}

fn snapshot(garden: &Garden) -> Save<&Garden> {
    Save {
        version: version(garden.model),
        garden,
    }
}

#[derive(Serialize, Deserialize)]
struct LineSave<T> {
    version: u32,
    // Older builds expect this field when opening the same nursery.
    #[serde(rename = "open", skip_deserializing)]
    legacy_open: bool,
    room: T,
    #[serde(default)]
    screensaver: ScreensaverSettings,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum AtlasSex {
    #[default]
    Both,
    Males,
    Females,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ScreensaverSettings {
    pub background_seconds: u32,
    pub brood_seconds: u32,
    pub compressor_sound: bool,
    pub atlas_sex: AtlasSex,
    pub atlas_mixed: bool,
    pub atlas_fish_count: u32,
}

impl Default for ScreensaverSettings {
    fn default() -> Self {
        Self {
            background_seconds: 30,
            brood_seconds: 60,
            compressor_sound: true,
            atlas_sex: AtlasSex::Both,
            atlas_mixed: false,
            atlas_fish_count: Self::DEFAULT_ATLAS_FISH_COUNT,
        }
    }
}

impl ScreensaverSettings {
    pub const SECONDS: std::ops::RangeInclusive<u32> = 1..=3600;
    pub const DEFAULT_ATLAS_FISH_COUNT: u32 = 24;
    pub const ATLAS_FISH_COUNT: std::ops::RangeInclusive<u32> = 1..=120;

    pub fn normalized(self) -> Self {
        let min = *Self::SECONDS.start();
        let max = *Self::SECONDS.end();
        Self {
            background_seconds: self.background_seconds.clamp(min, max),
            brood_seconds: self.brood_seconds.clamp(min, max),
            atlas_fish_count: self
                .atlas_fish_count
                .clamp(*Self::ATLAS_FISH_COUNT.start(), *Self::ATLAS_FISH_COUNT.end()),
            ..self
        }
    }
}

const BACKGROUND_ESTIMATE_SAVE_VERSION: u32 = 5;

pub fn load_lines(slot: &Slot) -> io::Result<(BreedingRoom, ScreensaverSettings)> {
    let mut save: LineSave<BreedingRoom> = serde_json::from_slice(&read_bytes(slot)?)?;
    if !matches!(save.version, 1..=3 | BACKGROUND_ESTIMATE_SAVE_VERSION)
        || (save.version == 1 && save.room.has_inherited_patterns())
        || (save.version < 3 && save.room.culled_count() != 0)
        || (save.version < BACKGROUND_ESTIMATE_SAVE_VERSION && save.room.has_estimated_background())
        || !save.room.valid()
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Нарушена структура родословной",
        ));
    }
    save.room.apply_catalogue_background_estimates();
    Ok((save.room, save.screensaver.normalized()))
}

pub fn save_lines(
    slot: &Slot,
    room: &BreedingRoom,
    screensaver: ScreensaverSettings,
) -> io::Result<()> {
    write_json(
        slot,
        &LineSave {
            version: if room.has_estimated_background() {
                BACKGROUND_ESTIMATE_SAVE_VERSION
            } else if room.culled_count() != 0 {
                3
            } else {
                2
            },
            legacy_open: true,
            room,
            screensaver: screensaver.normalized(),
        },
    )
}

#[cfg(test)]
pub(super) const LEGACY_SAMPLE: &str = r#"{"version":1,"garden":{"stock":[
{"id":1,"sex":"Dam","genes":{"color":[0,1],"tail":[0,1],"pattern":[0,1]},"generation":0,"parents":null},
{"id":2,"sex":"Sire","genes":{"color":[1,0],"tail":[0,0],"pattern":[1,1]},"generation":0,"parents":null},
{"id":3,"sex":"Dam","genes":{"color":[0,0],"tail":[0,0],"pattern":[1,1]},"generation":0,"parents":null},
{"id":4,"sex":"Sire","genes":{"color":[1,1],"tail":[1,1],"pattern":[0,0]},"generation":0,"parents":null}
],"pair":[1,2],"brood":[],"next_id":5}}"#;

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use guppy_garden::{BodyColor, ColorModel, Sex};
    use rand::{SeedableRng, rngs::StdRng};
    use std::fs;

    #[test]
    fn old_line_saves_get_default_intervals_and_new_ones_keep_custom_intervals() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("lines.json");
        let room = BreedingRoom::default();
        let v1 = serde_json::json!({ "version": 1, "open": true, "room": &room });
        fs::write(&path, serde_json::to_vec(&v1).unwrap()).unwrap();
        let (loaded, actual) = load_lines(&path).unwrap();
        assert_eq!(actual, ScreensaverSettings::default());
        assert_eq!(actual.atlas_fish_count, 24);
        let custom = ScreensaverSettings {
            background_seconds: 14,
            brood_seconds: 73,
            compressor_sound: false,
            ..Default::default()
        };
        save_lines(&path, &loaded, custom).unwrap();
        assert_eq!(load_lines(&path).unwrap().1, custom);
    }

    #[test]
    fn atlas_screensaver_options_default_for_old_saves_and_persist_new_values() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("lines.json");
        let room = BreedingRoom::default();
        let mut save = serde_json::json!({
            "version": 2,
            "open": true,
            "room": &room,
            "screensaver": {
                "background_seconds": 19,
                "brood_seconds": 49,
                "compressor_sound": false,
            },
        });
        fs::write(&path, serde_json::to_vec(&save).unwrap()).unwrap();

        let (room, settings) = load_lines(&path).unwrap();
        save_lines(&path, &room, settings).unwrap();
        let defaults: serde_json::Value =
            serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        assert_eq!(defaults["screensaver"]["atlas_sex"], "Both");
        assert_eq!(defaults["screensaver"]["atlas_mixed"], false);
        assert_eq!(defaults["screensaver"]["atlas_fish_count"], 24);
        assert_eq!(defaults["screensaver"]["background_seconds"], 19);
        assert_eq!(defaults["screensaver"]["brood_seconds"], 49);
        assert_eq!(defaults["screensaver"]["compressor_sound"], false);

        save["screensaver"]["atlas_sex"] = serde_json::json!("Females");
        save["screensaver"]["atlas_mixed"] = serde_json::json!(true);
        save["screensaver"]["atlas_fish_count"] = serde_json::json!(87);
        fs::write(&path, serde_json::to_vec(&save).unwrap()).unwrap();
        let (room, settings) = load_lines(&path).unwrap();
        assert_eq!(settings.atlas_fish_count, 87);
        save_lines(&path, &room, settings).unwrap();
        let persisted: serde_json::Value =
            serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        assert_eq!(persisted["screensaver"], save["screensaver"]);
    }

    #[test]
    fn atlas_fish_count_is_clamped_when_loading_and_saving() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("lines.json");
        let room = BreedingRoom::default();
        for (requested, expected) in [(0, 1), (1, 1), (120, 120), (u32::MAX, 120)] {
            let save = serde_json::json!({
                "version": 2,
                "room": &room,
                "screensaver": { "atlas_fish_count": requested },
            });
            fs::write(&path, serde_json::to_vec(&save).unwrap()).unwrap();
            let (_, loaded) = load_lines(&path).unwrap();
            assert_eq!(loaded.atlas_fish_count, expected);

            let settings = ScreensaverSettings {
                atlas_fish_count: requested,
                ..Default::default()
            };
            save_lines(&path, &room, settings).unwrap();
            let saved: serde_json::Value =
                serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
            assert_eq!(saved["screensaver"]["atlas_fish_count"], expected);
        }
    }

    #[test]
    fn line_saves_preserve_culled_fry_without_rewriting_history() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("lines.json");
        let mut room = BreedingRoom::default();
        let index = room.cross_with_count(2, &mut StdRng::seed_from_u64(42)).unwrap();
        let ids = room.broods[index].ids();
        room.set_marked(ids.start, true);
        assert_eq!(room.cull_marked_fry(index), 1);
        save_lines(&path, &room, Default::default()).unwrap();

        let (reopened, _) = load_lines(&path).unwrap();
        assert_eq!(reopened.broods[index].ids(), ids);
        assert_eq!(reopened.broods[index].remaining_ids().collect::<Vec<_>>(), [ids.start + 1]);
        let mut save: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        assert_eq!(save["version"], 3);
        save["version"] = serde_json::json!(2);
        std::fs::write(&path, serde_json::to_vec(&save).unwrap()).unwrap();
        assert!(load_lines(&path).is_err());
    }

    #[test]
    fn line_saves_reopen_the_same_new_fin_variant() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("lines.json");
        let mut room = BreedingRoom::default();
        let mut rng = StdRng::seed_from_u64(42);
        let mut varied = None;
        for _ in 0..16 {
            let index = room.cross_with_count(24, &mut rng).unwrap();
            varied = room.broods[index].ids().find_map(|id| {
                let fish = room.fish(id).unwrap();
                (fish.look().dorsal_tint != 0).then_some((id, fish))
            });
            if varied.is_some() {
                break;
            }
        }
        let (id, fish) = varied.expect("the seeded nursery produces a dorsal shade");
        save_lines(&path, &room, ScreensaverSettings::default()).unwrap();
        let (reopened, _) = load_lines(&path).unwrap();
        assert_eq!(reopened.fish(id).unwrap().genome, fish.genome);
        assert_eq!(reopened.fish(id).unwrap().look(), fish.look());
    }

    #[test]
    fn line_saves_reopen_inherited_patterns_and_keep_older_saves_readable() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("lines.json");
        let mut room = BreedingRoom::default();
        save_lines(&path, &room, Default::default()).unwrap();
        let mut old: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        assert_eq!(old["version"], 2);
        old["version"] = 1.into();
        std::fs::write(&path, serde_json::to_vec(&old).unwrap()).unwrap();
        assert!(load_lines(&path).unwrap().0.valid());

        let brood = room.cross_with_count(6, &mut StdRng::seed_from_u64(42)).unwrap();
        let first = room.broods[brood].first;
        let expected = [(first, "flank_spot", [0, 4]), (first + 1, "tail_notch", [3, 0])].map(
            |(id, field, copies)| {
                let fish = &mut room.stock[id as usize - 1];
                let mut data = serde_json::to_value(fish.genome).unwrap();
                let variation = &mut data["selection"]["fin_variation"];
                *variation = serde_json::json!({"tail_length": [0, 0], "dorsal_tint": [0, 0]});
                variation[field] = serde_json::json!(copies);
                fish.genome = serde_json::from_value(data).unwrap();
                (id, *fish)
            },
        );
        save_lines(&path, &room, Default::default()).unwrap();
        let mut saved: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        assert_eq!(saved["version"], 2);
        let (reopened, _) = load_lines(&path).unwrap();
        for (id, fish) in expected {
            let loaded = reopened.fish(id).unwrap();
            assert_eq!(loaded.genome, fish.genome);
            assert_eq!(loaded.look(), fish.look());
        }
        saved["version"] = 1.into();
        std::fs::write(&path, serde_json::to_vec(&saved).unwrap()).unwrap();
        assert_eq!(load_lines(&path).err().unwrap().kind(), io::ErrorKind::InvalidData);
    }

    #[test]
    fn line_saves_reopen_birth_changes_and_read_broods_without_the_record() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("lines.json");
        let mut room = BreedingRoom::default();
        let (index, id, change) = (0..8)
            .find_map(|seed| {
                let index = room
                    .cross_with_count(24, &mut StdRng::seed_from_u64(seed))
                    .unwrap();
                let id = room.broods[index]
                    .ids()
                    .find(|&id| room.birth_variation(id).is_some())?;
                Some((index, id, room.birth_variation(id).unwrap()))
            })
            .expect("seeded broods contain a change at birth");
        let genome = room.fish(id).unwrap().genome;
        save_lines(&path, &room, Default::default()).unwrap();

        let (reopened, _) = load_lines(&path).unwrap();
        assert!(reopened.broods[index].records_birth_variations());
        assert_eq!(reopened.birth_variation(id), Some(change));
        assert_eq!(reopened.fish(id).unwrap().genome, genome);

        let mut stored: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        assert_eq!(stored["version"], 2);
        assert!(stored["room"]["broods"][index]
            .as_object_mut().unwrap().remove("birth_variations").is_some());
        fs::write(&path, serde_json::to_vec(&stored).unwrap()).unwrap();
        let (older, _) = load_lines(&path).unwrap();
        assert!(!older.broods[index].records_birth_variations());
        assert_eq!(older.birth_variation(id), None);
        assert_eq!(older.fish(id).unwrap().genome, genome);
    }

    #[test]
    fn display_settings_restore_pinned_colours_and_accept_older_files() {
        let dir = tempfile::tempdir().unwrap();
        let slots = SaveSlots::in_directory(dir.path());
        fs::write(&slots.display, br#"{"light":true,"zoom":125,"line_fish_3d":false}"#).unwrap();
        let mut display = slots.load_display();
        assert_eq!(display.pinned_colours, [None; 8]);
        assert_eq!(display.effective_zoom(1280.), 125);
        assert!(!display.line_fish_3d);
        display.pinned_colours[0] = Some([10, 179, 255]);
        display.pinned_colours[1] = Some([0, 0, 0]);
        slots.save_display(display).unwrap();
        let reopened = SaveSlots::in_directory(dir.path()).load_display();
        assert!(reopened == display);
    }

    #[test]
    fn nursery_save_uses_version_five_for_a_background_estimate() {
        use guppy_garden::lineage::{Genome, Strain};

        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("lines.json");
        let mut room = BreedingRoom::default();
        let genome = Genome::founder(Strain::PearlLemon, Sex::Dam);
        let id = room.create_founder("Lemon pearl", genome).unwrap();
        save_lines(&path, &room, Default::default()).unwrap();

        let mut saved: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        assert_eq!(saved["version"], 5);
        let (reopened, _) = load_lines(&path).unwrap();
        let fish = reopened.fish(id).unwrap();
        assert_eq!(fish.genome, genome);
        assert_eq!(fish.look(), room.fish(id).unwrap().look());

        saved["version"] = 4.into();
        fs::write(&path, serde_json::to_vec(&saved).unwrap()).unwrap();
        assert_eq!(load_lines(&path).unwrap_err().kind(), io::ErrorKind::InvalidData);
    }

    #[test]
    fn old_nursery_preserves_bred_founders_and_fry_when_upgrading_unused_founders() {
        use guppy_garden::{
            breeding_room::{Origin, Study},
            lineage::Strain,
        };
        use serde_json::{Value, json};

        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("lines.json");
        let mut stock = BreedingRoom::default();
        stock.open_study(Study::PearlOnBodies);
        let [dam, sire] = stock.family().starting_pair;
        let unused = stock
            .founders(Origin::Stock(Strain::PearlGold), Sex::Dam)
            .unwrap();
        let mut previous = serde_json::to_value(stock).unwrap();
        for fish in previous["stock"].as_array_mut().unwrap() {
            let genome = &mut fish["genome"];
            if genome.as_object_mut().unwrap().remove("background_estimates").is_some() {
                genome["background"] = json!([[null, null], [null, null], [null, null], [null, null]]);
            }
        }
        let mut previous: BreedingRoom = serde_json::from_value(previous).unwrap();
        assert!(previous.valid());
        assert!(!previous.has_estimated_background());
        let brood = previous
            .cross_with_count(6, &mut StdRng::seed_from_u64(42))
            .unwrap();
        let before = json!({"version": 2, "room": &previous});
        fs::write(&path, serde_json::to_vec(&before).unwrap()).unwrap();

        let (reopened, _) = load_lines(&path).unwrap();
        assert!(reopened.valid());
        for id in [dam, sire].into_iter().chain(previous.broods[brood].ids()) {
            assert_eq!(
                reopened.fish(id).unwrap().genome,
                previous.fish(id).unwrap().genome
            );
        }
        let upgraded = reopened.fish(unused).unwrap().genome;
        assert_eq!(upgraded.background_formula(), "MM gg EE xx");
        assert_eq!(
            serde_json::to_value(upgraded).unwrap()["background_estimates"],
            json!([[true, true], [true, true], [true, true], [true, true]])
        );

        save_lines(&path, &reopened, Default::default()).unwrap();
        let saved: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        assert_eq!(saved["version"], 5);
        let (reopened_again, _) = load_lines(&path).unwrap();
        assert_eq!(reopened_again.fish(unused).unwrap().genome, upgraded);
    }

    #[test]
    fn original_v1_aquarium_retains_its_palette_and_saves_separately() {
        let dir = tempfile::tempdir().unwrap();
        let classic_file = file_in(dir.path(), ColorModel::Classic);
        let blond_file = file_in(dir.path(), ColorModel::Blond);
        fs::write(&classic_file, LEGACY_SAMPLE).unwrap();
        let mut old = load(&classic_file, ColorModel::Classic).unwrap();
        assert_eq!(
            old.model.color(old.parent(Sex::Dam).genes),
            BodyColor::Turquoise
        );
        assert!(load(&classic_file, ColorModel::Blond).is_err());
        save(&blond_file, &Garden::new()).unwrap();
        assert_eq!(fs::read_to_string(&classic_file).unwrap(), LEGACY_SAMPLE);
        old.spawn_brood(&mut rand::rng());
        let kept = old.brood[0];
        old.select(&kept);
        old.spawn_brood(&mut rand::rng());
        save(&classic_file, &old).unwrap();
        let stored: serde_json::Value =
            serde_json::from_slice(&fs::read(&classic_file).unwrap()).unwrap();
        assert_eq!(stored["version"], 1);
        assert!(
            stored["garden"].get("model").is_none()
                && stored["garden"].get("earlier_broods").is_none()
        );
        let classic = load(&classic_file, ColorModel::Classic).unwrap();
        assert_eq!(classic.brood_count(), 1);
        assert_eq!(classic.parent(kept.sex), kept);
        assert_eq!(
            load(&blond_file, ColorModel::Blond).unwrap().brood_count(),
            0
        );
    }
    #[test]
    fn second_write_replaces_first_and_retains_the_selected_fry() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("Аквариум 1/blond.json");
        let mut garden = Garden::new();
        save(&path, &garden).unwrap();
        garden.spawn_brood(&mut rand::rng());
        let fry = garden.brood[0];
        garden.select(&fry);
        save(&path, &garden).unwrap();
        let restored = load(&path, ColorModel::Blond).unwrap();
        assert_eq!(restored.parent(fry.sex), fry);
        assert_eq!(restored.brood, garden.brood);
        fs::write(&path, b"invalid").unwrap();
        assert!(load(&path, ColorModel::Blond).is_err());
        assert_eq!(fs::read(&path).unwrap(), b"invalid");
    }
}
