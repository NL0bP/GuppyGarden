use super::*;
use guppy_garden::localization::text as tr;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(super) enum Blond {
    #[default]
    Any,
    Ordinary,
    Visible,
    Carrier,
    Clear,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(super) enum StandardFilter {
    Compare,
    #[default]
    Meets,
    Outside,
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub(super) struct Filters {
    pub sex: Option<Sex>,
    pub marks: u32,
    pub blond: Blond,
    pub grass: Option<GrassColour>,
    pub form: Option<TailForm>,
    pub angle: u8,
    pub quality: u8,
    pub formula: String,
    pub offspring_formula: String,
    pub standard: Option<TailForm>,
    pub grade: StandardFilter,
    pub measurements: [Option<(u8, u8)>; 4],
}

impl Blond {
    pub(super) const ALL: [Self; 5] = [
        Self::Any,
        Self::Ordinary,
        Self::Visible,
        Self::Carrier,
        Self::Clear,
    ];
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Any => tr("Любой фон и генотип"),
            Self::Ordinary => tr("Обычный видимый фон"),
            Self::Visible => tr("Светлый фон · b/b"),
            Self::Carrier => tr("Скрытый носитель · +/b"),
            Self::Clear => tr("Без аллеля b · +/+"),
        }
    }
    pub(super) fn matches(self, dose: usize) -> bool {
        match self {
            Self::Any => true,
            Self::Ordinary => dose < 2,
            Self::Visible => dose == 2,
            Self::Carrier => dose == 1,
            Self::Clear => dose == 0,
        }
    }
}

impl StandardFilter {
    pub(super) const ALL: [Self; 3] = [Self::Compare, Self::Meets, Self::Outside];
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Compare => tr("Сравнивать с классом"),
            Self::Meets => tr("Контур и условия соблюдены"),
            Self::Outside => tr("Свой контур, есть отклонение"),
        }
    }
}

pub(super) enum Formula {
    Any,
    Invalid,
    Pattern([u8; 8]),
}
impl Formula {
    pub(super) fn parse(value: &str) -> Self {
        let mut alleles = [0; 8];
        let mut count = 0;
        for c in value.chars().filter(|c| !c.is_whitespace()) {
            if count >= 8 || (c != '?' && c.to_ascii_uppercase() != ['M', 'G', 'E', 'X'][count / 2])
            {
                return Self::Invalid;
            }
            alleles[count] = c as u8;
            count += 1;
        }
        match count {
            0 => Self::Any,
            8 => Self::Pattern(alleles),
            _ => Self::Invalid,
        }
    }

    pub(super) fn matches(&self, observed: &str) -> bool {
        let Self::Pattern(pattern) = self else {
            return matches!(self, Self::Any);
        };
        let mut written = observed.bytes().filter(|c| !c.is_ascii_whitespace());
        for pair in pattern.as_chunks::<2>().0 {
            let (Some(a), Some(b)) = (written.next(), written.next()) else {
                return false;
            };
            let fits = |query, allele| query == b'?' || query == allele;
            if !(fits(pair[0], a) && fits(pair[1], b) || fits(pair[0], b) && fits(pair[1], a)) {
                return false;
            }
        }
        written.next().is_none()
    }
}

impl Filters {
    pub(super) fn matches(&self, fish: Specimen, query: &Formula) -> bool {
        if self.sex.is_some_and(|s| s != fish.sex)
            || !self.blond.matches(fish.genome.blond_locus().dose())
            || self.grass.is_some_and(|colour| fish.genome.grass_colour() != Some(colour))
        {
            return false;
        }
        match query {
            Formula::Invalid => return false,
            Formula::Pattern(_) if !query.matches(&fish.genome.background_formula()) => {
                return false;
            }
            _ => {}
        }
        let standard = self
            .standard
            .filter(|_| self.grade != StandardFilter::Compare);
        if self.form.is_none()
            && self.marks == 0
            && self.angle == 0
            && self.quality == 0
            && self.measurements.iter().all(Option::is_none)
            && standard.is_none()
        {
            return true;
        }
        let look = fish.look();
        if self.form.is_some_and(|form| look.tail_form != form)
            || standard.is_some_and(|form| look.tail_form != form)
            || look.ornaments & self.marks != self.marks
            || look.tail_quality < self.quality
            || self.measurements[0].is_some_and(|(low, high)| {
                !(low..=high).contains(&look.body_length_mm)
            })
        {
            return false;
        }
        let shape_ranges = &self.measurements[1..];
        if self.angle == 0 && standard.is_none() && shape_ranges.iter().all(Option::is_none) {
            return true;
        }
        let look = fish_art::inspection_measurements(fish.sex, look, fish_art::BroodAge::ADULT).look;
        let measured = [
            look.body_depth_pct,
            look.dorsal_height_pct,
            look.dorsal_length_pct,
        ];
        if look.tail_angle < self.angle
            || measured.into_iter().zip(shape_ranges).any(|(value, range)| {
                range.is_some_and(|(low, high)| !(low..=high).contains(&value))
            })
        {
            return false;
        }
        standard.is_none_or(|form| {
            field_guide::standard_match(form, look).meets_known_limits
                == (self.grade == StandardFilter::Meets)
        })
    }
}
