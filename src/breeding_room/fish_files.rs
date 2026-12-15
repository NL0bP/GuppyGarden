use super::{
    BreedingRoom, FishId, RoeError, RoeExchange,
    roe::{valid_label, version_header, versioned_payload},
};
use crate::lineage::Genome;
use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde::{Deserialize, Serialize};
use std::io::{self, Cursor};

mod legacy;
pub use legacy::{LegacyFsh, LegacyRoe};

const ESTIMATED_BACKGROUND_VERSION: u8 = 5;
const VISUAL_MEASURES_VERSION: u8 = 6;
const EDITOR_APPEARANCE_VERSION: u8 = 7;
const EXTENDED_SHAPE_VERSION: u8 = 8;
const FSH_HEADERS: &[(u8, &[u8])] = &[
    (1, b"GGFSH 1\n"),
    (2, b"GGFSH 2\n"),
    (3, b"GGFSH 3\n"),
    (ESTIMATED_BACKGROUND_VERSION, b"GGFSH 5\n"),
    (VISUAL_MEASURES_VERSION, b"GGFSH 6\n"),
    (EDITOR_APPEARANCE_VERSION, b"GGFSH 7\n"),
    (EXTENDED_SHAPE_VERSION, b"GGFSH 8\n"),
    (9, b"GGFSH 9\n"),
    (10, b"GGFSH 10\n"),
    (11, b"GGFSH 11\n"),
    (12, b"GGFSH 12\n"),
];
const MAX_SNAPSHOT_SIDE: usize = 512;
const MAX_PNG_BYTES: usize = 256 * 1024;

#[derive(Debug)]
pub enum FishFile {
    Fsh(FshExchange),
    Roe(RoeExchange),
    LegacyFsh(LegacyFsh),
    LegacyRoe(LegacyRoe),
}

impl FishFile {
    pub const MAX_BYTES: usize = RoeExchange::MAX_BYTES;

    pub fn accepts_extension(extension: &str) -> bool {
        ["fsh", "fish", "roe"]
            .iter()
            .any(|name| extension.eq_ignore_ascii_case(name))
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, RoeError> {
        if bytes.len() > Self::MAX_BYTES {
            return Err(RoeError::TooLarge);
        }
        if let Some((version, json)) = versioned_payload(bytes, FSH_HEADERS) {
            let file: FshExchange =
                serde_json::from_slice(json).map_err(|_| RoeError::InvalidFile)?;
            file.validate()?;
            if version < file.minimum_version() {
                return Err(RoeError::Version);
            }
            return Ok(Self::Fsh(file));
        }
        if bytes.starts_with(b"GGFSH ") {
            return Err(RoeError::Version);
        }
        if bytes.starts_with(legacy::FSH_MAGIC) {
            return LegacyFsh::decode(bytes).map(Self::LegacyFsh);
        }
        if legacy::is_roe(bytes) {
            return LegacyRoe::decode(bytes).map(Self::LegacyRoe);
        }
        RoeExchange::decode(bytes).map(Self::Roe)
    }
}

#[derive(Debug)]
pub struct FishImage {
    size: [usize; 2],
    rgba: Vec<u8>,
}

impl FishImage {
    pub fn size(&self) -> [usize; 2] {
        self.size
    }

    pub fn rgba(&self) -> &[u8] {
        &self.rgba
    }

    fn from_png(bytes: &[u8]) -> Result<Self, RoeError> {
        if bytes.len() > MAX_PNG_BYTES {
            return Err(RoeError::TooLarge);
        }
        let decoder = png::Decoder::new_with_limits(
            Cursor::new(bytes),
            png::Limits {
                bytes: 2 * 1024 * 1024,
            },
        );
        let mut reader = decoder.read_info().map_err(|_| RoeError::InvalidFile)?;
        let info = reader.info();
        let size = [info.width as usize, info.height as usize];
        if size
            .iter()
            .any(|side| !(1..=MAX_SNAPSHOT_SIDE).contains(side))
            || info.animation_control.is_some()
            || info.color_type != png::ColorType::Rgba
            || info.bit_depth != png::BitDepth::Eight
        {
            return Err(RoeError::InvalidFile);
        }
        let mut rgba = vec![0; reader.output_buffer_size().ok_or(RoeError::InvalidFile)?];
        reader
            .next_frame(&mut rgba)
            .map_err(|_| RoeError::InvalidFile)?;
        reader.finish().map_err(|_| RoeError::InvalidFile)?;
        Ok(Self { size, rgba })
    }
}

#[derive(Debug, Deserialize, Serialize)]
pub struct FshExchange {
    name: String,
    genome: Genome,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    snapshot_png: Option<String>,
}

impl FshExchange {
    pub fn new(name: &str, genome: Genome, snapshot_png: Option<&[u8]>) -> Result<Self, RoeError> {
        if snapshot_png.is_some_and(|bytes| bytes.len() > MAX_PNG_BYTES) {
            return Err(RoeError::TooLarge);
        }
        let file = Self {
            name: name.trim().into(),
            genome,
            snapshot_png: snapshot_png.map(|bytes| STANDARD.encode(bytes)),
        };
        file.validate()?;
        Ok(file)
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn genome(&self) -> Genome {
        self.genome
    }

    pub fn image(&self) -> Result<Option<FishImage>, RoeError> {
        self.snapshot_png
            .as_deref()
            .map(decode_snapshot)
            .transpose()
    }

    pub fn encode(&self) -> Result<Vec<u8>, RoeError> {
        self.validate()?;
        let version = self.minimum_version().max(3);
        let mut bytes = version_header(FSH_HEADERS, version)?.to_vec();
        serde_json::to_writer(&mut bytes, self).map_err(|_| RoeError::InvalidFile)?;
        if bytes.len() > FishFile::MAX_BYTES {
            return Err(RoeError::TooLarge);
        }
        Ok(bytes)
    }

    fn minimum_version(&self) -> u8 {
        self.genome
            .exchange_version()
            .max(if self.genome.has_estimated_background() {
                ESTIMATED_BACKGROUND_VERSION
            } else {
                1
            })
    }

    fn validate(&self) -> Result<(), RoeError> {
        if !valid_label(&self.name, 48) || !self.genome.valid() {
            return Err(RoeError::InvalidFile);
        }
        self.image()?;
        Ok(())
    }
}

fn decode_snapshot(snapshot: &str) -> Result<FishImage, RoeError> {
    if snapshot.len() > MAX_PNG_BYTES.div_ceil(3) * 4 {
        return Err(RoeError::TooLarge);
    }
    let bytes = STANDARD
        .decode(snapshot)
        .map_err(|_| RoeError::InvalidFile)?;
    FishImage::from_png(&bytes)
}

impl BreedingRoom {
    pub fn can_export_fsh(&self, id: FishId) -> bool {
        let Some(fish) = self.fish(id) else {
            return false;
        };
        match fish.birth {
            super::Birth::Designed => !self.is_fsh_import(id),
            super::Birth::Litter(_) => self
                .birth(id)
                .is_some_and(|brood| !brood.culled.contains(&id)),
            super::Birth::Founder(_) | super::Birth::Exchange(_) => false,
        }
    }

    pub fn export_fsh(&self, id: FishId) -> Result<FshExchange, RoeError> {
        let fish = self.fish(id).ok_or(RoeError::InvalidFile)?;
        if !self.can_export_fsh(id) {
            return Err(RoeError::FishNotBred);
        }
        FshExchange::new(&fish.name(id), fish.genome, None)
    }

    pub fn import_fsh(&mut self, file: &FshExchange) -> Result<FishId, RoeError> {
        file.validate()?;
        if self.stock.len() >= FishId::MAX as usize - 1 {
            return Err(RoeError::NoIds);
        }
        let id = self
            .create_founder(&file.name, file.genome)
            .map_err(|_| RoeError::InvalidFile)?;
        self.fsh_imports.insert(id, file.snapshot_png.clone());
        Ok(id)
    }

    pub fn import_fsh_and_save(
        &mut self,
        file: &FshExchange,
        save: impl FnOnce(&Self) -> io::Result<()>,
    ) -> io::Result<FishId> {
        let id = self
            .import_fsh(file)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error.message()))?;
        if let Err(error) = save(self) {
            self.fsh_imports.remove(&id);
            self.designed_names.remove(&id);
            self.stock.pop();
            return Err(error);
        }
        Ok(id)
    }

    pub fn fsh_snapshot(&self, id: FishId) -> Option<FishImage> {
        decode_snapshot(self.fsh_imports.get(&id)?.as_deref()?).ok()
    }

    pub fn fsh_imports(&self) -> impl DoubleEndedIterator<Item = FishId> + '_ {
        self.fsh_imports.keys().copied()
    }

    pub fn is_fsh_import(&self, id: FishId) -> bool {
        self.fsh_imports.contains_key(&id)
    }

    pub(super) fn valid_fsh_imports(&self) -> bool {
        self.fsh_imports.iter().all(|(id, snapshot)| {
            self.designed_names.contains_key(id)
                && snapshot
                    .as_deref()
                    .is_none_or(|png| decode_snapshot(png).is_ok())
        })
    }
}
