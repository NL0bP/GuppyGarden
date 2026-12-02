//! The register records what the breeder knows about a family. In group and stored
//! matings the sampled gamete does not turn a candidate into an identified father.
use crate::lineage::{Appearance, Genome, Strain, TailForm};
use crate::{Locus, Sex};
use guppy_garden::localization::text as tr;
use rand::Rng;
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, HashMap},
    ops::Range,
};

mod designer;
mod fish_files;
mod import;
mod kinship;
mod roe;
mod studies;
pub use fish_files::{FishFile, FishImage, FshExchange, LegacyFsh, LegacyRoe};
pub use roe::{RoeError, RoeExchange, RoeSource};
pub use studies::Study;
pub use kinship::{AncestryCertainty, CommonAncestor, PairAncestry};

pub type FishId = u32;
const MIN_LITTER: u8 = 1;
pub const MAX_LITTER: u8 = 120;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Origin {
    Stock(Strain),
    Form(TailForm),
    Imported,
    BlondArchive(Locus),
    WorkshopDragonDamA,
    WorkshopDragonDamB,
    WorkshopEarlierDragonModel,
}

impl Origin {
    pub fn appearance(self, sex: Sex) -> Appearance {
        self.genome(sex).appearance(sex)
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Stock(strain) => strain.label(),
            Self::Form(form) => form.label(),
            Self::Imported => tr("Привозная самка"),
            Self::BlondArchive(_) => tr("Основатель опыта blond"),
            Self::WorkshopDragonDamA => tr("Привозная самка A"),
            Self::WorkshopDragonDamB => tr("Привозная самка B"),
            Self::WorkshopEarlierDragonModel => tr("Гипотеза · прежний краснохвостый самец"),
        }
    }
    fn genome(self, sex: Sex) -> Genome {
        match self {
            Self::Stock(strain) => Genome::founder(strain, sex),
            Self::Form(form) => Genome::form_founder(form, sex),
            Self::Imported => Genome::founder(Strain::Wild, sex),
            Self::BlondArchive(locus) => Genome::founder(Strain::Wild, sex).with_blond_locus(locus),
            Self::WorkshopDragonDamA | Self::WorkshopDragonDamB => {
                Genome::founder(Strain::WorkshopDragonImport, sex)
            }
            Self::WorkshopEarlierDragonModel => Genome::founder(
                Strain::Zeke(crate::lineage::ZekeLine::RedDragon),
                sex,
            ),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Birth {
    Founder(Origin),
    Designed,
    Litter(usize),
    Exchange(usize),
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Specimen {
    pub sex: Sex,
    pub genome: Genome,
    pub birth: Birth,
    pub generation: Option<u32>,
    pub kept: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub marked: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blond_id: Option<u64>,
}

impl Specimen {
    fn unrecorded_sire_model(self) -> Genome {
        // The imported dam is a wild-line founder. Use her saved line template
        // for the unrecorded mate, including the measurements in old saves.
        let mut hypothetical = self.genome.genotype();
        hypothetical.set_sex(Sex::Sire);
        hypothetical.build().expect("imported wild-line phenotype")
    }
    pub fn look(self) -> Appearance {
        self.genome.appearance(self.sex)
    }
    pub fn name(self, id: FishId) -> String {
        if let Some(source) = self.blond_id {
            let name = match source {
                1 => tr("Лагуна"),
                2 => tr("Янтарь"),
                4 => tr("Риф"),
                _ => tr("Гуппи"),
            };
            return format!("{name} №{id} · blond №{source}");
        }
        match self.birth {
            Birth::Founder(origin) => format!("{} №{id}", origin.label()),
            Birth::Designed => guppy_garden::localized_format!(
                "Пользовательский основатель №{id}",
                "Custom founder #{id}"
            ),
            Birth::Litter(_) => guppy_garden::localized_format!("Гуппи №{id}", "Guppy #{id}"),
            Birth::Exchange(_) => guppy_garden::localized_format!(
                "Гуппи из обмена №{id}",
                "Exchanged guppy #{id}"
            ),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Parentage {
    Known(FishId),
    Candidates([FishId; 2]),
    Unrecorded,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub enum Mating {
    #[default]
    Pair,
    Group(FishId),
    Stored,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Family {
    pub name: String,
    pub study: Study,
    pub branch_of: Option<usize>,
    pub starting_pair: [FishId; 2],
    pub pair: [FishId; 2],
    pub mating: Mating,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Litter {
    pub family: usize,
    pub dam: FishId,
    pub father: Parentage,
    pub stored: bool,
    pub first: FishId,
    pub count: u8,
}

impl Family {
    pub fn display_name(&self) -> &str {
        if self.study == Study::BlondArchive
            && self.branch_of.is_none()
            && self.name == "Мой опыт blond"
        {
            return tr(self.study.label());
        }
        if self.branch_of.is_none()
            || matches!(
                self.name.as_str(),
                "Ветвь с Зелёной Дельтой" | "Ветвь с Синей Платиной"
            )
        {
            tr(&self.name)
        } else {
            &self.name
        }
    }
}

impl Litter {
    pub fn ids(&self) -> Range<FishId> {
        self.first..self.first.saturating_add(u32::from(self.count))
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct BreedingRoom {
    pub stock: Vec<Specimen>,
    pub families: Vec<Family>,
    pub broods: Vec<Litter>,
    pub active: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    blond_archive: Option<import::BlondArchive>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    designed_names: BTreeMap<FishId, String>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    nursery_owner: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    roe_imports: Vec<RoeSource>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    fsh_imports: BTreeMap<FishId, Option<String>>,
}

impl Default for BreedingRoom {
    fn default() -> Self {
        let mut room = Self {
            stock: Vec::new(),
            families: Vec::new(),
            broods: Vec::new(),
            active: 0,
            blond_archive: None,
            designed_names: BTreeMap::new(),
            nursery_owner: String::new(),
            roe_imports: Vec::new(),
            fsh_imports: BTreeMap::new(),
        };
        room.open_study(Study::Gulfstream);
        room
    }
}

impl BreedingRoom {
    pub fn family(&self) -> &Family {
        &self.families[self.active]
    }

    pub fn fish(&self, id: FishId) -> Option<Specimen> {
        self.stock.get(id.checked_sub(1)? as usize).copied()
    }

    pub fn set_marked(&mut self, id: FishId, marked: bool) {
        if let Some(fish) = id.checked_sub(1).and_then(|i| self.stock.get_mut(i as usize)) {
            fish.marked = marked;
        }
    }

    pub fn name(&self, id: FishId) -> String {
        if let Some(name) = self.designed_names.get(&id) {
            return format!("{name} №{id}");
        }
        self.fish(id)
            .map(|fish| fish.name(id))
            .unwrap_or_else(|| format!("№{id}"))
    }

    pub fn birth(&self, id: FishId) -> Option<&Litter> {
        match self.fish(id)?.birth {
            Birth::Founder(_) | Birth::Designed | Birth::Exchange(_) => None,
            Birth::Litter(index) => self.broods.get(index),
        }
    }

    pub fn founders(&self, origin: Origin, sex: Sex) -> Option<FishId> {
        self.stock
            .iter()
            .position(|f| f.sex == sex && f.birth == Birth::Founder(origin))
            .map(|i| i as FishId + 1)
    }

    pub fn introduce(&mut self, origin: Origin, sex: Sex) -> FishId {
        if let Some(id) = self.founders(origin, sex) {
            return id;
        }
        self.stock.push(Specimen {
            sex,
            genome: origin.genome(sex),
            generation: Some(0),
            birth: Birth::Founder(origin),
            kept: true,
            marked: false,
            blond_id: None,
        });
        self.stock.len() as FishId
    }

    pub fn open_study(&mut self, study: Study) {
        if let Some(index) = self.families.iter().position(|f| f.study == study) {
            self.active = index;
            return;
        }
        if study == Study::BlondArchive {
            return;
        }
        self.active = self.families.len();
        if study == Study::WorkshopDragonParentage {
            self.introduce(Origin::WorkshopEarlierDragonModel, Sex::Sire);
        }
        for (dam, sire, name) in study.setups() {
            let pair = [
                self.introduce(dam, Sex::Dam),
                self.introduce(sire, Sex::Sire),
            ];
            self.families.push(Family {
                name: name.into(),
                study,
                pair,
                starting_pair: pair,
                branch_of: None,
                mating: if matches!(study, Study::Colombia | Study::WorkshopDragonParentage) {
                    Mating::Stored
                } else {
                    Mating::Pair
                },
            });
        }
        for &(strain, sex) in study.additional() {
            self.introduce(Origin::Stock(strain), sex);
        }
    }

    pub fn activate(&mut self, index: usize) -> Result<(), &'static str> {
        if index >= self.families.len() {
            return Err("Семья не найдена");
        }
        self.active = index;
        Ok(())
    }

    pub fn select(&mut self, id: FishId) -> Result<(), &'static str> {
        let fish = self.fish(id).ok_or("Рыба не найдена")?;
        self.stock[id as usize - 1].kept = true;
        let family = &mut self.families[self.active];
        if family.pair[fish.sex.slot()] != id {
            family.pair[fish.sex.slot()] = id;
            family.mating = Mating::Pair;
        }
        Ok(())
    }

    pub fn branch(&mut self, name: &str) -> Result<usize, &'static str> {
        self.branch_from_pair(name, self.family().pair)
    }

    pub fn branch_from_pair(
        &mut self,
        name: &str,
        pair: [FishId; 2],
    ) -> Result<usize, &'static str> {
        let name = name.trim();
        if name.chars().count() > 48 {
            return Err("Название ветви должно быть не длиннее 48 символов");
        }
        if [Sex::Dam, Sex::Sire].into_iter().any(|sex| {
            self.fish(pair[sex.slot()])
                .is_none_or(|fish| fish.sex != sex)
        }) {
            return Err("Для ветви нужны самка и самец");
        }
        let mut branch = self.family().clone();
        if branch.pair != pair {
            branch.mating = Mating::Pair;
        }
        branch.pair = pair;
        branch.starting_pair = pair;
        for id in pair {
            self.stock[id as usize - 1].kept = true;
        }
        branch.branch_of = Some(self.active);
        branch.name = if name.is_empty() {
            guppy_garden::localized_format!(
                "{} · ветвь {}",
                "{} · branch {}",
                branch.study.label(),
                self.families.len() + 1
            )
        } else {
            name.to_owned()
        };
        self.active = self.families.len();
        self.families.push(branch);
        Ok(self.active)
    }

    pub fn set_pair(&mut self) {
        self.families[self.active].mating = Mating::Pair;
    }

    pub fn set_group(&mut self, other: FishId) -> Result<(), &'static str> {
        if other == self.family().pair[1] || self.fish(other).is_none_or(|f| f.sex != Sex::Sire) {
            return Err("Для группы выберите второго, отличного от первого, самца");
        }
        self.stock[other as usize - 1].kept = true;
        self.families[self.active].mating = Mating::Group(other);
        Ok(())
    }

    fn import_dam(&self, id: FishId) -> bool {
        self.fish(id)
            .is_some_and(|f| f.sex == Sex::Dam && f.birth == Birth::Founder(Origin::Imported))
    }

    pub fn workshop_dragon_candidates(&self, dam: FishId) -> Option<Parentage> {
        let specimen = self.fish(dam)?;
        if specimen.sex != Sex::Dam
            || !matches!(specimen.birth, Birth::Founder(Origin::WorkshopDragonDamA | Origin::WorkshopDragonDamB))
        {
            return None;
        }
        let blue = self.founders(Origin::Stock(Strain::WorkshopDragonTrioBlue), Sex::Sire)?;
        let earlier = self.founders(Origin::WorkshopEarlierDragonModel, Sex::Sire)?;
        Some(Parentage::Candidates([blue, earlier]))
    }

    fn initial_parentage(&self, dam: FishId) -> Option<Parentage> {
        self.workshop_dragon_candidates(dam)
            .or_else(|| self.import_dam(dam).then_some(Parentage::Unrecorded))
    }

    fn past_father(&self, dam: FishId) -> Option<Parentage> {
        // Synchronizing older external records must preserve the mate actually
        // last used by this aquarium, including stored matings in other families.
        let mut archived = None;
        for litter in self.broods.iter().rev().filter(|b| b.dam == dam) {
            if !self.is_archived_blond_litter(litter) {
                return Some(litter.father);
            }
            if archived.is_none() {
                archived = Some(litter.father);
            }
        }
        archived.or_else(|| self.initial_parentage(dam))
    }

    pub fn set_stored(&mut self) -> Result<(), &'static str> {
        self.past_father(self.family().pair[0])
            .ok_or("Для этой самки ещё нет предыдущего спаривания")?;
        self.families[self.active].mating = Mating::Stored;
        Ok(())
    }

    pub fn planned_father(&self) -> Option<Parentage> {
        let f = self.family();
        match f.mating {
            Mating::Pair => Some(Parentage::Known(f.pair[1])),
            Mating::Group(other) => Some(Parentage::Candidates([f.pair[1], other])),
            Mating::Stored => self.past_father(f.pair[0]),
        }
    }

    pub fn family_broods(
        &self,
        family: usize,
    ) -> impl DoubleEndedIterator<Item = (usize, &Litter)> {
        self.broods
            .iter()
            .enumerate()
            .filter(move |(_, b)| b.family == family)
    }

    pub fn rotate_sires(&mut self) -> Result<(), &'static str> {
        let homes: Vec<_> = self
            .families
            .iter()
            .enumerate()
            .filter(|(_, f)| f.study == Study::Rotation && f.branch_of.is_none())
            .map(|(index, _)| index)
            .collect();
        let [a, b, c]: [usize; 3] = homes
            .try_into()
            .map_err(|_| tr("Сначала откройте опыт с тремя семьями"))?;
        let males = [a, b, c].map(|i| self.families[i].pair[1]);
        for (i, sire) in [b, c, a].into_iter().zip(males) {
            self.families[i].pair[1] = sire;
            self.families[i].mating = Mating::Pair;
        }
        Ok(())
    }

    fn generation(&self, dam: Specimen, father: Parentage) -> Option<u32> {
        let m = dam.generation?;
        let gen_of = |id| self.fish(id)?.generation.map(|g| g.max(m));
        let g = match father {
            Parentage::Known(id) => gen_of(id)?,
            Parentage::Candidates([a, b]) => {
                let g = gen_of(a)?;
                (gen_of(b)? == g).then_some(g)?
            }
            Parentage::Unrecorded => return None,
        };
        g.checked_add(1)
    }

    pub fn cross(&mut self, rng: &mut impl Rng) -> Result<usize, &'static str> {
        let count = rng.random_range(18..=32);
        self.cross_with_count(count, rng)
    }

    pub fn cross_with_count(
        &mut self,
        count: u8,
        rng: &mut impl Rng,
    ) -> Result<usize, &'static str> {
        if !(MIN_LITTER..=MAX_LITTER).contains(&count) {
            return Err("Для опыта задайте от 1 до 120 мальков");
        }
        if self.stock.len() >= u32::MAX as usize - usize::from(count) {
            return Err("Исчерпаны номера особей");
        }
        let dam_id = self.family().pair[0];
        let dam = self.fish(dam_id).ok_or("Самка не выбрана")?;
        let father = self
            .planned_father()
            .ok_or("Для этой самки ещё нет предыдущего спаривания")?;
        let genomes = match father {
            Parentage::Unrecorded => [dam.unrecorded_sire_model(); 2],
            Parentage::Known(id) => [self.fish(id).ok_or("Самец не найден")?.genome; 2],
            Parentage::Candidates([a, b]) => [
                self.fish(a).ok_or("Самец не найден")?.genome,
                self.fish(b).ok_or("Самец не найден")?.genome,
            ],
        };
        let generation = self.generation(dam, father);
        let index = self.broods.len();
        let first = self.stock.len() as FishId + 1;
        let stored = self.family().mating == Mating::Stored;
        for _ in 0..count {
            let sex = if rng.random() { Sex::Dam } else { Sex::Sire };
            let sire = genomes
                [usize::from(matches!(father, Parentage::Candidates(_)) && rng.random::<bool>())];
            self.stock.push(Specimen {
                sex,
                genome: Genome::offspring(dam.genome, sire, sex, rng),
                birth: Birth::Litter(index),
                generation,
                kept: false,
                marked: false,
                blond_id: None,
            });
        }
        self.broods.push(Litter {
            family: self.active,
            dam: dam_id,
            father,
            stored,
            first,
            count,
        });
        Ok(index)
    }

    pub fn valid(&self) -> bool {
        if self.active >= self.families.len()
            || self.stock.len() >= u32::MAX as usize
            || !self.valid_roe_sources()
            || !self.valid_fsh_imports()
        {
            return false;
        }
        let is_sex = |id, sex| self.fish(id).is_some_and(|f| f.sex == sex && f.kept);
        if self.families.iter().enumerate().any(|(i, f)| {
            f.name.trim().is_empty()
                || f.name.chars().count() > 100
                || f.branch_of
                    .is_some_and(|p| p >= i || self.families[p].study != f.study)
                || [f.pair, f.starting_pair]
                    .iter()
                    .any(|p| !is_sex(p[0], Sex::Dam) || !is_sex(p[1], Sex::Sire))
                || matches!(f.mating,Mating::Group(s) if s==f.pair[1] || !is_sex(s,Sex::Sire))
                || (f.mating == Mating::Stored && self.past_father(f.pair[0]).is_none())
        }) {
            return false;
        }
        if self.stock.iter().enumerate().any(|(i, f)| {
            !f.genome.valid()
                || match f.birth {
                    Birth::Founder(origin) => {
                        !f.kept
                            || f.generation != Some(0)
                            || !f.genome.matches_founder_loci(origin.genome(f.sex))
                    }
                    Birth::Litter(b) => self
                        .broods
                        .get(b)
                        .is_none_or(|b| !b.ids().contains(&(i as FishId + 1))),
                    Birth::Designed => {
                        !f.kept
                            || f.generation != Some(0)
                            || f.blond_id.is_some()
                            || f.sex != f.genome.sex()
                            || !self.designed_names.contains_key(&(i as FishId + 1))
                    }
                    Birth::Exchange(index) => {
                        !f.kept
                            || f.generation.is_some()
                            || f.blond_id.is_some()
                            || f.sex != f.genome.sex()
                            || self.roe_imports.get(index).is_none_or(|source| {
                                !source.ids().contains(&(i as FishId + 1))
                            })
                    }
                }
        }) {
            return false;
        }
        let mut previous_end = 1;
        let mut last = HashMap::new();
        let mut last_archived = HashMap::new();
        for (index, b) in self.broods.iter().enumerate() {
            if b.family >= self.families.len()
                || !(MIN_LITTER..=MAX_LITTER).contains(&b.count)
                || b.first < previous_end
                || b.first
                    .checked_add(u32::from(b.count))
                    .is_none_or(|end| end as usize > self.stock.len() + 1)
                || b.dam >= b.first
                || !is_sex(b.dam, Sex::Dam)
            {
                return false;
            }
            let dam = self.fish(b.dam).unwrap();
            let father_genomes = match b.father {
                Parentage::Known(id) if id < b.first && is_sex(id, Sex::Sire) => {
                    [self.fish(id).unwrap().genome; 2]
                }
                Parentage::Candidates([a, c])
                    if a != c
                        && [a, c]
                            .iter()
                            .all(|id| *id < b.first && is_sex(*id, Sex::Sire)) =>
                {
                    [self.fish(a).unwrap().genome, self.fish(c).unwrap().genome]
                }
                Parentage::Unrecorded if b.stored && self.import_dam(b.dam) => {
                    [dam.unrecorded_sire_model(); 2]
                }
                _ => return false,
            };
            let prior = last
                .get(&b.dam)
                .or_else(|| last_archived.get(&b.dam))
                .copied()
                .or_else(|| self.initial_parentage(b.dam));
            if b.stored && prior != Some(b.father) {
                return false;
            }
            if self.is_archived_blond_litter(b) {
                last_archived.insert(b.dam, b.father);
            } else {
                last.insert(b.dam, b.father);
            }
            let generation = self.generation(dam, b.father);
            if b.ids().any(|id| {
                self.fish(id).is_none_or(|f| {
                    f.birth != Birth::Litter(index)
                        || f.generation != generation
                        || !father_genomes
                            .iter()
                            .any(|s| f.genome.possible_child(dam.genome, *s, f.sex))
                })
            }) {
                return false;
            }
            previous_end = b.first + u32::from(b.count);
        }
        self.valid_blond_archive() && self.valid_designed_names()
    }
}
