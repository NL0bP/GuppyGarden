use super::{Birth, BreedingRoom, FishId, MAX_LITTER, Specimen};
use crate::{lineage::Genome, localization::pick};
use serde::{Deserialize, Serialize};
use std::{io, ops::Range};

const ESTIMATED_BACKGROUND_VERSION: u8 = 4;
const VISUAL_MEASURES_VERSION: u8 = 5;
const EDITOR_APPEARANCE_VERSION: u8 = 6;
const EXTENDED_SHAPE_VERSION: u8 = 7;
const FIN_RAY_HEADER: &[u8] = b"GGROE 12\n";
const EXTENDED_FIN_RAY_HEADER: &[u8] = b"GGROE 13\n";
const BODY_BEND_HEADER: &[u8] = b"GGROE 14\n";
const HEADERS: &[(u8, &[u8])] = &[
    (1, b"GGROE 1\n"),
    (2, b"GGROE 2\n"),
    (3, b"GGROE 3\n"),
    (ESTIMATED_BACKGROUND_VERSION, b"GGROE 4\n"),
    (VISUAL_MEASURES_VERSION, b"GGROE 5\n"),
    (EDITOR_APPEARANCE_VERSION, b"GGROE 6\n"),
    (EXTENDED_SHAPE_VERSION, b"GGROE 7\n"),
    (8, b"GGROE 8\n"),
    (9, b"GGROE 9\n"),
    (10, b"GGROE 10\n"),
    (11, b"GGROE 11\n"),
    (12, FIN_RAY_HEADER),
    (13, EXTENDED_FIN_RAY_HEADER),
    (14, BODY_BEND_HEADER),
];

pub(super) fn versioned_payload<'a>(
    bytes: &'a [u8],
    headers: &[(u8, &[u8])],
) -> Option<(u8, &'a [u8])> {
    headers
        .iter()
        .find_map(|&(version, header)| bytes.strip_prefix(header).map(|payload| (version, payload)))
}

pub(super) fn version_header(
    headers: &[(u8, &'static [u8])],
    version: u8,
) -> Result<&'static [u8], RoeError> {
    headers
        .iter()
        .find_map(|&(candidate, header)| (version == candidate).then_some(header))
        .ok_or(RoeError::Version)
}

pub const OWNER_NAME_LIMIT: usize = 48;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RoeError {
    OwnerRequired,
    OwnerName,
    Brood,
    FishNotBred,
    Empty,
    TooLarge,
    Version,
    LegacyElFish,
    InvalidFile,
    NoIds,
}

impl RoeError {
    pub fn message(self) -> &'static str {
        match self {
            Self::OwnerRequired => pick(
                "Укажите имя владельца питомника.",
                "Enter the nursery owner's name.",
            ),
            Self::OwnerName => pick(
                "Введите имя до 48 символов в одну строку.",
                "Enter a single-line name of up to 48 characters.",
            ),
            Self::Brood => pick("Выводок не найден.", "Brood not found."),
            Self::FishNotBred => pick(
                "Экспорт доступен для рыб из ваших выводков.",
                "You can export fish from your own broods.",
            ),
            Self::Empty => pick(
                "В файле должен быть хотя бы один малёк.",
                "A roe file needs at least one fry.",
            ),
            Self::TooLarge => pick(
                "Файл рыбы или икры слишком большой.",
                "The fish or roe file is too large.",
            ),
            Self::Version => pick(
                "Эта версия файла Guppy Garden не поддерживается.",
                "This Guppy Garden file version is unsupported.",
            ),
            Self::LegacyElFish => pick(
                "Похоже, это файл оригинального El-Fish. Для обмена нужен файл Guppy Garden.",
                "This looks like a roe file from the original El-Fish. Exchange requires a Guppy Garden file.",
            ),
            Self::InvalidFile => pick(
                "Повреждённый или неподдерживаемый файл рыбы или икры.",
                "Invalid or unsupported fish or roe file.",
            ),
            Self::NoIds => pick(
                "Исчерпаны номера особей.",
                "No more fish IDs are available.",
            ),
        }
    }
}

#[derive(Debug, Deserialize, Serialize)]
pub struct RoeExchange {
    owner: String,
    family: String,
    fry: Vec<Genome>,
}

impl RoeExchange {
    const BASE_BYTES: usize = 512 * 1024;
    // Per fry: 75 root/tip records, 75 bend records and two body contours.
    // Include signed i32 extremes and JSON punctuation for every inherited copy.
    pub const MAX_BYTES: usize = Self::BASE_BYTES + MAX_LITTER as usize * 14 * 1024;

    pub(super) fn check_size(bytes: &[u8]) -> Result<(), RoeError> {
        let limit = if bytes.starts_with(FIN_RAY_HEADER)
            || bytes.starts_with(EXTENDED_FIN_RAY_HEADER)
            || bytes.starts_with(BODY_BEND_HEADER)
        {
            Self::MAX_BYTES
        } else {
            Self::BASE_BYTES
        };
        if bytes.len() > limit { Err(RoeError::TooLarge) } else { Ok(()) }
    }

    pub fn owner(&self) -> &str {
        &self.owner
    }

    pub fn family(&self) -> &str {
        &self.family
    }

    pub fn count(&self) -> usize {
        self.fry.len()
    }

    pub fn encode(&self) -> Result<Vec<u8>, RoeError> {
        self.validate()?;
        let version = self.exchange_version().max(3);
        let mut bytes = version_header(HEADERS, version)?.to_vec();
        serde_json::to_writer(&mut bytes, self).map_err(|_| RoeError::InvalidFile)?;
        Self::check_size(&bytes)?;
        Ok(bytes)
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, RoeError> {
        Self::check_size(bytes)?;
        let (version, json) = versioned_payload(bytes, HEADERS).ok_or_else(|| {
            if bytes.starts_with(b"GGROE ") {
                RoeError::Version
            } else if bytes.len() == 1548 && matches!(bytes[..2], [0 | 32, 0]) {
                RoeError::LegacyElFish
            } else {
                RoeError::InvalidFile
            }
        })?;
        let exchange: Self = serde_json::from_slice(json).map_err(|_| RoeError::InvalidFile)?;
        exchange.validate()?;
        if version < exchange.exchange_version() {
            return Err(RoeError::Version);
        }
        Ok(exchange)
    }

    fn exchange_version(&self) -> u8 {
        self.fry
            .iter()
            .map(|genome| {
                genome
                    .roe_exchange_version()
                    .max(if genome.has_estimated_background() {
                        ESTIMATED_BACKGROUND_VERSION
                    } else {
                        1
                    })
            })
            .max()
            .unwrap_or(1)
    }

    fn validate(&self) -> Result<(), RoeError> {
        if self.fry.is_empty() {
            return Err(RoeError::Empty);
        }
        if self.count() > usize::from(MAX_LITTER)
            || !valid_label(&self.owner, OWNER_NAME_LIMIT)
            || !valid_label(&self.family, 100)
            || self.fry.iter().any(|genome| !genome.valid())
        {
            return Err(RoeError::InvalidFile);
        }
        Ok(())
    }
}

#[derive(Debug, Deserialize, Serialize)]
pub struct RoeSource {
    owner: String,
    family: String,
    first: FishId,
    count: u8,
}

impl RoeSource {
    pub fn owner(&self) -> &str {
        &self.owner
    }

    pub fn family(&self) -> &str {
        &self.family
    }

    pub fn ids(&self) -> Range<FishId> {
        self.first..self.first.saturating_add(u32::from(self.count))
    }
}

impl BreedingRoom {
    pub const OWNER_NAME_LIMIT: usize = OWNER_NAME_LIMIT;

    pub fn nursery_owner(&self) -> Option<&str> {
        (!self.nursery_owner.is_empty()).then_some(self.nursery_owner.as_str())
    }

    pub fn set_nursery_owner(&mut self, name: &str) -> Result<(), RoeError> {
        let name = name.trim();
        if !name.is_empty() && !valid_label(name, OWNER_NAME_LIMIT) {
            return Err(RoeError::OwnerName);
        }
        name.clone_into(&mut self.nursery_owner);
        Ok(())
    }

    pub fn export_roe(&self, index: usize, marked_only: bool) -> Result<RoeExchange, RoeError> {
        let owner = self.nursery_owner().ok_or(RoeError::OwnerRequired)?;
        let brood = self.broods.get(index).ok_or(RoeError::Brood)?;
        let family = self.families.get(brood.family).ok_or(RoeError::Brood)?;
        let mut fry = Vec::with_capacity(brood.remaining_count());
        for id in brood.remaining_ids() {
            let fish = self.fish(id).ok_or(RoeError::Brood)?;
            if !marked_only || fish.marked {
                fry.push(fish.genome);
            }
        }
        let family_name: String = family
            .display_name()
            .chars()
            .map(|ch| if ch.is_control() { ' ' } else { ch })
            .collect();
        let family_name = family_name.trim();
        let family_name = if family_name.is_empty() {
            crate::localization::text(family.study.label())
        } else {
            family_name
        };
        let exchange = RoeExchange {
            owner: owner.to_owned(),
            family: family_name.to_owned(),
            fry,
        };
        exchange.validate()?;
        Ok(exchange)
    }

    pub fn import_roe(&mut self, file: RoeExchange) -> Result<Range<FishId>, RoeError> {
        self.append_roe(&file)
    }

    pub fn import_roe_and_save(
        &mut self,
        file: &RoeExchange,
        save: impl FnOnce(&Self) -> io::Result<()>,
    ) -> io::Result<Range<FishId>> {
        let stock_len = self.stock.len();
        let imports_len = self.roe_imports.len();
        let ids = self
            .append_roe(file)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error.message()))?;
        if let Err(error) = save(self) {
            self.stock.truncate(stock_len);
            self.roe_imports.truncate(imports_len);
            return Err(error);
        }
        Ok(ids)
    }

    fn append_roe(&mut self, file: &RoeExchange) -> Result<Range<FishId>, RoeError> {
        file.validate()?;
        if self.stock.len() >= FishId::MAX as usize - file.count() {
            return Err(RoeError::NoIds);
        }
        let source = RoeSource {
            owner: file.owner.clone(),
            family: file.family.clone(),
            first: self.stock.len() as FishId + 1,
            count: file.fry.len() as u8,
        };
        let ids = source.ids();
        let index = self.roe_imports.len();
        self.stock
            .extend(file.fry.iter().copied().map(|genome| Specimen {
                sex: genome.sex(),
                genome,
                birth: Birth::Exchange(index),
                generation: None,
                kept: true,
                marked: false,
                blond_id: None,
            }));
        self.roe_imports.push(source);
        Ok(ids)
    }

    pub fn roe_source(&self, id: FishId) -> Option<&RoeSource> {
        let Birth::Exchange(index) = self.fish(id)?.birth else {
            return None;
        };
        self.roe_imports.get(index)
    }

    pub fn roe_imports(&self) -> &[RoeSource] {
        &self.roe_imports
    }

    pub(super) fn valid_roe_sources(&self) -> bool {
        let mut previous_end = 1;
        self.nursery_owner()
            .is_none_or(|owner| valid_label(owner, OWNER_NAME_LIMIT))
            && self.roe_imports.iter().enumerate().all(|(index, source)| {
                let ids = source.ids();
                if ids.start < previous_end
                    || !(1..=MAX_LITTER).contains(&source.count)
                    || ids.end as usize > self.stock.len() + 1
                    || !valid_label(&source.owner, OWNER_NAME_LIMIT)
                    || !valid_label(&source.family, 100)
                {
                    return false;
                }
                previous_end = ids.end;
                ids.into_iter().all(|id| {
                    self.fish(id)
                        .is_some_and(|fish| fish.birth == Birth::Exchange(index))
                })
            })
    }
}

pub(super) fn valid_label(value: &str, max_chars: usize) -> bool {
    !value.is_empty()
        && value == value.trim()
        && value.chars().count() <= max_chars
        && !value.chars().any(char::is_control)
}
