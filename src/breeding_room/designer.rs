use super::*;
use guppy_garden::localization::text as tr;

impl BreedingRoom {
    /// Create an independent generation-zero fish. The source fish and the
    /// family's current pair remain available even when they share its genome.
    pub fn create_founder(&mut self, name: &str, genome: Genome) -> Result<FishId, &'static str> {
        let name = name.trim();
        if !valid_name(name) {
            return Err(tr("Введите имя от 1 до 48 символов в одну строку."));
        }
        if !genome.valid() {
            return Err(tr("Параметры генома основателя недопустимы."));
        }
        if self.stock.len() >= FishId::MAX as usize - 1 {
            return Err(tr("Исчерпаны номера особей."));
        }
        let id = self.stock.len() as FishId + 1;
        self.stock.push(Specimen {
            sex: genome.sex(),
            genome,
            birth: Birth::Designed,
            generation: Some(0),
            kept: true,
            marked: false,
            blond_id: None,
        });
        self.designed_names.insert(id, name.to_owned());
        Ok(id)
    }

    pub(super) fn valid_designed_names(&self) -> bool {
        self.designed_names.iter().all(|(&id, name)| {
            valid_name(name)
                && name == name.trim()
                && self
                    .fish(id)
                    .is_some_and(|fish| fish.birth == Birth::Designed)
        })
    }
}

fn valid_name(name: &str) -> bool {
    !name.is_empty() && name.chars().count() <= 48 && !name.chars().any(char::is_control)
}
