use guppy_garden::localization::pick;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Group {
    Moscow,
    Tuxedo,
    Dragon,
    Mosaic,
    Lace,
    Grass,
    Snakeskin,
    Cobra,
    Albino,
    Dumbo,
    Leopard,
    Galaxy,
    Phoenix,
    Koi,
    Swallow,
    Crown,
    Pingu,
    Panda,
    Other,
}

impl Group {
    pub(super) const ALL: &'static [Self] = &[
        Self::Moscow,
        Self::Tuxedo,
        Self::Dragon,
        Self::Mosaic,
        Self::Lace,
        Self::Grass,
        Self::Snakeskin,
        Self::Cobra,
        Self::Albino,
        Self::Dumbo,
        Self::Leopard,
        Self::Galaxy,
        Self::Phoenix,
        Self::Koi,
        Self::Swallow,
        Self::Crown,
        Self::Pingu,
        Self::Panda,
        Self::Other,
    ];

    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Moscow => pick("Московские", "Moscow"),
            Self::Tuxedo => pick("Тукседо / получёрные", "Tuxedo / Half Black"),
            Self::Dragon => pick("Драконы", "Dragon"),
            Self::Mosaic => pick("Мозаика", "Mosaic"),
            Self::Lace => pick("Кружево", "Lace"),
            Self::Grass => pick("Трава", "Grass"),
            Self::Snakeskin => pick("Змеиная кожа", "Snakeskin"),
            Self::Cobra => pick("Кобры", "Cobra"),
            Self::Albino => pick("Альбиносы", "Albino"),
            Self::Dumbo => pick("Дамбо", "Dumbo Ear"),
            Self::Leopard => pick("Леопарды", "Leopard"),
            Self::Galaxy => pick("Галактика", "Galaxy"),
            Self::Phoenix => pick("Фениксы", "Phoenix"),
            Self::Koi => pick("Кои", "Koi"),
            Self::Swallow => pick("Ласточки", "Swallow"),
            Self::Crown => pick("Коронохвостые", "Crowntail"),
            Self::Pingu => pick("Пингу", "Pingu"),
            Self::Panda => pick("Панды", "Panda"),
            Self::Other => pick("Вне групп автора", "Unclassified"),
        }
    }
}
