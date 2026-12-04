//! The register records what the breeder knows about a family. In group and stored
//! matings the sampled gamete does not turn a candidate into an identified father.
use crate::lineage::{Appearance, FinCopyChange, Genome, Strain, TailForm};
use crate::lineage::{CROWNTAIL, ENDLER_PATCHES, GRASS_STIPPLE, RIBBON, SWALLOW, WILD_PATCHES};
use crate::{Locus, Sex};
use guppy_garden::localization::text as tr;
use rand::{Rng, SeedableRng, rngs::SmallRng};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    ops::Range,
};

mod designer;
mod fish_files;
mod import;
mod kinship;
mod roe;
mod studies;
pub use crate::lineage::BirthVariation;
pub use fish_files::{FishFile, FishImage, FshExchange, LegacyFsh, LegacyRoe};
pub use kinship::{AncestryCertainty, CommonAncestor, PairAncestry};
pub use roe::{RoeError, RoeExchange, RoeSource};
pub use studies::Study;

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
        self.show_appearance(sex, self.genome(sex).appearance(sex))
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

    fn show_appearance(self, sex: Sex, mut look: Appearance) -> Appearance {
        match self {
            Self::Form(form) => look.as_show_reference(form, sex, false),
            Self::Stock(strain) => {
                use Strain::*;
                look.tail_quality = 100;
                // Keep the outlines measured for a stock, including the rounded white rim
                // and the swept dorsal of the white tuxedo.
                let calibrated_fins = look.fin_folds != Default::default()
                    || look.line_pigments.white_caudal > 0
                    || look.grass.is_some()
                    || look.ornaments & (GRASS_STIPPLE | RIBBON) == GRASS_STIPPLE | RIBBON;
                if sex == Sex::Dam
                    || calibrated_fins
                    || look.ornaments & (CROWNTAIL | ENDLER_PATCHES | SWALLOW | WILD_PATCHES) != 0
                    || matches!(
                        strain,
                        Wild | WildDoubleSword | WildLowerSword | WildShortKoiRibbon
                            | Endler | RedEndler | WorkshopElTigre | BlueScissortail
                            | ShortfinTangerine | WorkshopYellowSaddleback
                    )
                {
                    return look;
                }
                if strain == YellowPearl {
                    // OT-171 shows a silver body, a lemon caudal and a paler dorsal.
                    look.body = [190, 200, 196];
                    look.fin = [221, 218, 122];
                    look.dorsal = Some([231, 233, 206]);
                }
                look.as_show_reference(look.tail_form, sex, true)
            }
            _ => look,
        }
    }

    fn genome(self, sex: Sex) -> Genome {
        match self {
            Self::Stock(strain) => Genome::founder(strain, sex),
            Self::Form(form) => Genome::form_founder(form, sex),
            Self::Imported => Genome::founder(Strain::Wild, sex).without_estimated_background(),
            Self::BlondArchive(locus) => Genome::founder(Strain::Wild, sex)
                .without_estimated_background()
                .with_blond_locus(locus),
            Self::WorkshopDragonDamA | Self::WorkshopDragonDamB => {
                Genome::founder(Strain::WorkshopDragonImport, sex)
            }
            Self::WorkshopEarlierDragonModel => {
                Genome::founder(Strain::Zeke(crate::lineage::ZekeLine::RedDragon), sex)
            }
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
    fn unrecorded_sire_model(self) -> Result<Genome, &'static str> {
        // The imported dam is a wild-line founder. Use her saved line template
        // for the unrecorded mate, including the measurements in old saves.
        let mut hypothetical = self.genome.genotype();
        hypothetical.set_sex(Sex::Sire);
        hypothetical.build()
    }
    pub fn look(self) -> Appearance {
        let appearance = self.genome.appearance(self.sex);
        match self.birth {
            Birth::Founder(origin) => origin.show_appearance(self.sex, appearance),
            _ => appearance,
        }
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
            Birth::Exchange(_) => {
                guppy_garden::localized_format!("Гуппи из обмена №{id}", "Exchanged guppy #{id}")
            }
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
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    culled: BTreeSet<FishId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    birth_variations: Option<Vec<FryBirthVariation>>,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
struct FryBirthVariation {
    offset: u8,
    #[serde(flatten)]
    change: FinCopyChange,
}

/// Transmission of the recorded copy's new value, before any changes in the offspring.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BirthVariationTransmission {
    /// Chance of sampling this value from the parent, as 50 or 100 percent.
    pub chance_percent: u8,
    /// Direct offspring whose copy from this parent can be checked.
    pub checked_offspring: usize,
    /// Checked offspring whose inherited copy matched the recorded value.
    pub inherited_offspring: usize,
}

/// Forecast for the recorded value in one offspring of the active family's planned parents.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BirthVariationPairForecast {
    pub dam: FishId,
    pub sire: FishId,
    /// Percentages for zero, one, and two inherited copies, before changes at birth.
    pub copy_percent: [u8; 3],
}

/// Observed inheritance in the latest recorded brood of the active family's planned parents.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BirthVariationPairObservation {
    pub brood_index: usize,
    /// Numbers of offspring that inherited zero, one, and two copies of the recorded value.
    pub copy_counts: [u8; 3],
    /// Offspring with two current copies of the recorded value, in fish ID order.
    pub current_two_copy_ids: Vec<FishId>,
}

/// Direct offspring that inherited the recorded value from the fish being examined.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BirthVariationRecipient {
    pub id: FishId,
    pub brood_index: usize,
    /// Whether the copy inherited from this parent still has the recorded value.
    pub same_copy_retained: bool,
    /// Number of current copies of the recorded value, from zero to two.
    pub current_value_copies: u8,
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
    /// The original birth record, including fry later removed from the brood.
    pub fn ids(&self) -> Range<FishId> {
        self.first..self.first.saturating_add(u32::from(self.count))
    }

    pub fn remaining_ids(&self) -> impl DoubleEndedIterator<Item = FishId> + '_ {
        self.ids().filter(|id| !self.culled.contains(id))
    }

    pub fn remaining_count(&self) -> usize {
        usize::from(self.count) - self.culled.len()
    }

    /// Old and archived litters lack a history, while newly recorded litters may have no changes.
    pub fn records_birth_variations(&self) -> bool {
        self.birth_variations.is_some()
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
        if self.is_culled(id) {
            return;
        }
        if let Some(fish) = id
            .checked_sub(1)
            .and_then(|i| self.stock.get_mut(i as usize))
        {
            fish.marked = marked;
        }
    }

    pub fn is_culled(&self, id: FishId) -> bool {
        self.birth(id)
            .is_some_and(|brood| brood.culled.contains(&id))
    }

    pub fn culled_count(&self) -> usize {
        self.broods.iter().map(|brood| brood.culled.len()).sum()
    }

    pub fn cull_marked_fry(&mut self, index: usize) -> usize {
        let Some(brood) = self.broods.get_mut(index) else {
            return 0;
        };
        let previous = brood.culled.len();
        for id in brood.ids() {
            let fish = &self.stock[id as usize - 1];
            if fish.marked && !fish.kept {
                brood.culled.insert(id);
            }
        }
        brood.culled.len() - previous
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

    /// Returns the recorded change for this fish, if its birth supplied one.
    pub fn birth_variation(&self, id: FishId) -> Option<BirthVariation> {
        Self::recorded_birth_copy(self.birth(id)?, id)?.map(|change| change.locus)
    }

    /// Models the same fish with its recorded birth change reverted.
    pub fn appearance_before_birth_variation(&self, id: FishId) -> Option<Appearance> {
        let (fish, change) = self.validated_birth_change(id)?;
        Some(
            fish.genome
                .before_birth_variation(change)?
                .appearance(fish.sex),
        )
    }

    /// Counts the new value in the parent's copies and in offspring with a known parent role.
    pub fn birth_variation_transmission(&self, id: FishId) -> Option<BirthVariationTransmission> {
        let (fish, change) = self.validated_birth_change(id)?;
        let [maternal, paternal] = fish.genome.variation_copies(change.locus);
        let mut transmission = BirthVariationTransmission {
            chance_percent: 50
                * (u8::from(maternal == change.after) + u8::from(paternal == change.after)),
            checked_offspring: 0,
            inherited_offspring: 0,
        };
        self.observe_birth_variation_offspring(id, fish.sex, change, |recipient| {
            transmission.checked_offspring += 1;
            transmission.inherited_offspring += usize::from(recipient.is_some());
        });
        Some(transmission)
    }

    /// Forecasts the recorded value in the planned cross when the sire is known.
    pub fn birth_variation_pair_forecast(&self, id: FishId) -> Option<BirthVariationPairForecast> {
        let (_, change) = self.validated_birth_change(id)?;
        let [dam, sire] = self.known_planned_pair()?;
        let dam_copies = self.fish(dam)?.genome.variation_copies(change.locus);
        let sire_copies = self.fish(sire)?.genome.variation_copies(change.locus);
        let mut copy_percent = [0; 3];
        for dam_copy in dam_copies {
            for sire_copy in sire_copies {
                let matches =
                    usize::from(dam_copy == change.after) + usize::from(sire_copy == change.after);
                copy_percent[matches] += 25;
            }
        }
        Some(BirthVariationPairForecast {
            dam,
            sire,
            copy_percent,
        })
    }

    /// Counts inherited copies and identifies current two-copy offspring in the latest matching brood.
    pub fn birth_variation_pair_observation(
        &self,
        id: FishId,
    ) -> Option<BirthVariationPairObservation> {
        let (_, change) = self.validated_birth_change(id)?;
        let [dam, sire] = self.known_planned_pair()?;
        let (brood_index, litter) = self.family_broods(self.active).rev().find(|(_, litter)| {
            litter.dam == dam
                && litter.father == Parentage::Known(sire)
                && litter.records_birth_variations()
        })?;
        self.litter_parents(litter)?;
        let offspring = litter.ids();
        if !(MIN_LITTER..=MAX_LITTER).contains(&litter.count)
            || offspring.len() != usize::from(litter.count)
            || litter
                .birth_variations
                .as_ref()?
                .iter()
                .any(|entry| entry.offset >= litter.count)
        {
            return None;
        }

        let mut copy_counts = [0; 3];
        let mut current_two_copy_ids = Vec::new();
        for id in offspring {
            let (child, genome) = self.offspring_at_inheritance(brood_index, litter, id)?;
            let [maternal, paternal] = genome.variation_copies(change.locus);
            let copies =
                usize::from(maternal == change.after) + usize::from(paternal == change.after);
            copy_counts[copies] += 1;
            if !litter.culled.contains(&id)
                && child.genome.variation_copies(change.locus) == [change.after; 2]
            {
                current_two_copy_ids.push(id);
            }
        }
        Some(BirthVariationPairObservation {
            brood_index,
            copy_counts,
            current_two_copy_ids,
        })
    }

    fn known_planned_pair(&self) -> Option<[FishId; 2]> {
        let dam = self.families.get(self.active)?.pair[0];
        let Parentage::Known(sire) = self.planned_father()? else {
            return None;
        };
        Some([dam, sire])
    }

    /// Lists recipients in brood order and then by fish ID.
    pub fn birth_variation_recipients(&self, id: FishId) -> Vec<BirthVariationRecipient> {
        let mut recipients = Vec::new();
        if let Some((fish, change)) = self.validated_birth_change(id) {
            self.observe_birth_variation_offspring(id, fish.sex, change, |recipient| {
                recipients.extend(recipient);
            });
        }
        recipients
    }

    /// Calls `observe` for each checked offspring, with its record if it inherited the value.
    fn observe_birth_variation_offspring(
        &self,
        id: FishId,
        sex: Sex,
        change: FinCopyChange,
        mut observe: impl FnMut(Option<BirthVariationRecipient>),
    ) {
        let slot = sex.slot();
        for (index, litter) in self.broods.iter().enumerate() {
            let known_parent = match sex {
                Sex::Dam => litter.dam == id,
                Sex::Sire => litter.father == Parentage::Known(id),
            };
            if !known_parent || litter.first <= id || !litter.records_birth_variations() {
                continue;
            }
            for offspring in litter.ids() {
                let Some((child, genome)) = self.offspring_at_inheritance(index, litter, offspring)
                else {
                    continue;
                };
                let inherited = genome.variation_copies(change.locus)[slot] == change.after;
                observe(inherited.then(|| {
                    let current_copies = child.genome.variation_copies(change.locus);
                    BirthVariationRecipient {
                        id: offspring,
                        brood_index: index,
                        same_copy_retained: current_copies[slot] == change.after,
                        current_value_copies: u8::from(current_copies[0] == change.after)
                            + u8::from(current_copies[1] == change.after),
                    }
                }));
            }
        }
    }

    fn offspring_at_inheritance(
        &self,
        brood_index: usize,
        litter: &Litter,
        id: FishId,
    ) -> Option<(Specimen, Genome)> {
        let child = self
            .fish(id)
            .filter(|child| child.birth == Birth::Litter(brood_index))?;
        let genome = match Self::recorded_birth_copy(litter, id)? {
            Some(change) => child.genome.before_birth_variation(change)?,
            None => child.genome,
        };
        Some((child, genome))
    }

    fn validated_birth_change(&self, id: FishId) -> Option<(Specimen, FinCopyChange)> {
        let fish = self.fish(id)?;
        let litter = self.birth(id)?;
        let change = Self::recorded_birth_copy(litter, id)??;
        if self.is_archived_blond_litter(litter) {
            return None;
        }
        let (dam, sires) = self.litter_parents(litter)?;
        if !sires.into_iter().any(|sire| {
            fish.genome
                .possible_child_with_variation(dam.genome, sire, fish.sex, Some(change))
        }) {
            return None;
        }
        Some((fish, change))
    }

    // The outer option distinguishes a missing or inconsistent history from no change.
    fn recorded_birth_copy(litter: &Litter, id: FishId) -> Option<Option<FinCopyChange>> {
        let offset = id.checked_sub(litter.first)?;
        if offset >= u32::from(litter.count) {
            return None;
        }
        let mut records = litter
            .birth_variations
            .as_ref()?
            .iter()
            .filter(|variation| u32::from(variation.offset) == offset);
        let change = records.next().map(|variation| variation.change);
        records.next().is_none().then_some(change)
    }

    fn litter_parents(&self, litter: &Litter) -> Option<(Specimen, [Genome; 2])> {
        let parent = |id, sex| {
            self.fish(id)
                .filter(|fish| id < litter.first && fish.sex == sex && fish.kept)
        };
        let dam = parent(litter.dam, Sex::Dam)?;
        let sires = match litter.father {
            Parentage::Known(id) => [parent(id, Sex::Sire)?.genome; 2],
            Parentage::Candidates([a, b]) if a != b => {
                [parent(a, Sex::Sire)?.genome, parent(b, Sex::Sire)?.genome]
            }
            Parentage::Unrecorded if litter.stored && self.import_dam(litter.dam) => {
                [dam.unrecorded_sire_model().ok()?; 2]
            }
            _ => return None,
        };
        Some((dam, sires))
    }

    pub fn founders(&self, origin: Origin, sex: Sex) -> Option<FishId> {
        self.stock
            .iter()
            .position(|f| f.sex == sex && f.birth == Birth::Founder(origin))
            .map(|i| i as FishId + 1)
    }

    pub fn introduce(&mut self, origin: Origin, sex: Sex) -> FishId {
        let genome = origin.genome(sex);
        if let Some(index) = self.stock.iter().position(|fish| {
            fish.sex == sex
                && fish.birth == Birth::Founder(origin)
                && fish.genome.has_estimated_background() == genome.has_estimated_background()
        }) {
            return index as FishId + 1;
        }
        self.stock.push(Specimen {
            sex,
            genome,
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
        let fish = self
            .fish(id)
            .filter(|_| !self.is_culled(id))
            .ok_or("Рыба не найдена")?;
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
            let id = pair[sex.slot()];
            self.is_culled(id) || self.fish(id).is_none_or(|fish| fish.sex != sex)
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
        if other == self.family().pair[1]
            || self.is_culled(other)
            || self.fish(other).is_none_or(|f| f.sex != Sex::Sire)
        {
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
            || !matches!(
                specimen.birth,
                Birth::Founder(Origin::WorkshopDragonDamA | Origin::WorkshopDragonDamB)
            )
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
        self.cross_with_variation_rate(count, 2, rng)
    }

    #[cfg(all(
        feature = "variation-preview",
        debug_assertions,
        not(target_arch = "wasm32")
    ))]
    pub fn cross_for_variation_preview(
        &mut self,
        count: Option<u8>,
        rng: &mut impl Rng,
    ) -> Result<usize, &'static str> {
        let count = count.unwrap_or_else(|| rng.random_range(18..=32));
        self.cross_with_variation_rate(count, 50, rng)
    }

    fn cross_with_variation_rate(
        &mut self,
        count: u8,
        percent: u32,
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
            Parentage::Unrecorded => {
                [dam.unrecorded_sire_model()
                    .expect("imported wild-line phenotype"); 2]
            }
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
        // Draw the decorative changes after normal inheritance for the whole brood.
        let mut fin_variation = SmallRng::seed_from_u64(rng.random());
        let mut birth_variations = Vec::new();
        for (offset, fish) in (0..count).zip(&mut self.stock[(first - 1) as usize..]) {
            if fin_variation.random_ratio(percent, 100) {
                birth_variations.push(FryBirthVariation {
                    offset,
                    change: fish.genome.vary_fins(&mut fin_variation),
                });
            }
        }
        self.broods.push(Litter {
            family: self.active,
            dam: dam_id,
            father,
            stored,
            first,
            count,
            culled: BTreeSet::new(),
            birth_variations: Some(birth_variations),
        });
        Ok(index)
    }

    pub fn has_inherited_patterns(&self) -> bool {
        self.stock
            .iter()
            .any(|fish| fish.genome.exchange_version() >= 3)
    }

    pub fn has_estimated_background(&self) -> bool {
        self.stock.iter().any(|fish| fish.genome.has_estimated_background())
    }

    /// Old parent records still produce the genotypes recorded in their broods.
    /// A fresh catalogue fish can be introduced for crosses with the estimate.
    pub fn apply_catalogue_background_estimates(&mut self) {
        let mut parents = BTreeSet::new();
        for litter in &self.broods {
            parents.insert(litter.dam);
            match litter.father {
                Parentage::Known(sire) => { parents.insert(sire); }
                Parentage::Candidates(sires) => { parents.extend(sires); }
                Parentage::Unrecorded => {}
            }
        }
        for (index, fish) in self.stock.iter_mut().enumerate() {
            if let Birth::Founder(origin @ Origin::Stock(_)) = fish.birth
                && !fish.genome.has_estimated_background()
                && !parents.contains(&(index as FishId + 1))
            {
                fish.genome.apply_background_from_founder(origin.genome(fish.sex));
            }
        }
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
                            || self
                                .roe_imports
                                .get(index)
                                .is_none_or(|source| !source.ids().contains(&(i as FishId + 1)))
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
            {
                return false;
            }
            if b.culled.iter().any(|&id| {
                !b.ids().contains(&id) || self.fish(id).is_none_or(|fish| fish.kept || !fish.marked)
            }) {
                return false;
            }
            let Some((dam, father_genomes)) = self.litter_parents(b) else {
                return false;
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
                if b.records_birth_variations() {
                    return false;
                }
                last_archived.insert(b.dam, b.father);
            } else {
                last.insert(b.dam, b.father);
            }
            let mut changes = [None; MAX_LITTER as usize];
            if let Some(recorded) = &b.birth_variations {
                for entry in recorded {
                    if entry.offset >= b.count
                        || changes[usize::from(entry.offset)]
                            .replace(entry.change)
                            .is_some()
                    {
                        return false;
                    }
                }
            }
            let generation = self.generation(dam, b.father);
            if b.ids().enumerate().any(|(offset, id)| {
                self.fish(id).is_none_or(|f| {
                    f.birth != Birth::Litter(index)
                        || f.generation != generation
                        || !father_genomes.iter().any(|s| {
                            f.genome.possible_child_with_variation(
                                dam.genome,
                                *s,
                                f.sex,
                                changes[offset],
                            )
                        })
                })
            }) {
                return false;
            }
            previous_end = b.first + u32::from(b.count);
        }
        self.valid_blond_archive() && self.valid_designed_names()
    }
}
