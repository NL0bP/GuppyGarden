use guppy_garden::lineage::TailForm;
use guppy_garden::localization::text as tr;

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Reading {
    Ideal,
    Within,
    Below,
    Above,
    Different,
    Unspecified,
}

impl Reading {
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Ideal => tr("совпадает с эталоном"),
            Self::Within => tr("указанные границы соблюдены"),
            Self::Below => tr("ниже нижней границы"),
            Self::Above => tr("выше верхней границы"),
            Self::Different => tr("отличается от ориентира"),
            Self::Unspecified => tr("отдельного сравнения нет"),
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Rule {
    ideal: Option<u8>,
    open_ideal: bool,
    min: Option<u8>,
    max: Option<u8>,
}

impl Rule {
    pub(super) fn has_ideal(self) -> bool {
        self.ideal.is_some()
    }

    const fn exact(ideal: u8, min: Option<u8>) -> Self {
        Self {
            ideal: Some(ideal),
            open_ideal: false,
            min,
            max: None,
        }
    }

    const fn from(ideal: u8, min: u8) -> Self {
        Self {
            ideal: Some(ideal),
            open_ideal: true,
            min: Some(min),
            max: None,
        }
    }

    const fn range(min: u8, max: u8, ideal: Option<u8>) -> Self {
        Self {
            ideal,
            open_ideal: false,
            min: Some(min),
            max: Some(max),
        }
    }

    fn compare(self, value: u8) -> Reading {
        if self.min.is_some_and(|min| value < min) {
            return Reading::Below;
        }
        if self.max.is_some_and(|max| value > max) {
            return Reading::Above;
        }
        if self
            .ideal
            .is_some_and(|ideal| value == ideal || self.open_ideal && value >= ideal)
        {
            return Reading::Ideal;
        }
        if self.min.is_some() || self.max.is_some() {
            Reading::Within
        } else {
            Reading::Different
        }
    }

    pub(super) fn description(self, unit: &str) -> String {
        self.format_values(|value| format!("{value}{unit}"))
    }

    pub(super) fn format_values(self, value: impl Fn(u8) -> String) -> String {
        let mut parts = Vec::new();
        if let Some(ideal) = self.ideal {
            let prefix = if self.open_ideal {
                tr("идеал от")
            } else {
                tr("идеал")
            };
            parts.push(format!("{prefix} {}", value(ideal)));
        }
        match (self.min, self.max) {
            (Some(min), Some(max)) => parts.push(guppy_garden::localized_format!(
                "диапазон {}–{}",
                "range {}–{}",
                value(min),
                value(max)
            )),
            (Some(min), None) => parts.push(guppy_garden::localized_format!(
                "минимум {}",
                "minimum {}",
                value(min)
            )),
            _ => {}
        }
        parts.join(", ")
    }
}

pub(super) struct Standard {
    pub(super) form: TailForm,
    pub(super) name: &'static str,
    pub(super) length: Rule,
    pub(super) opening: Option<Rule>,
    pub(super) edge: Option<i8>,
    pub(super) silhouette: &'static str,
    pub(super) dorsal: &'static str,
}

// Row numbers and proportions follow the Russian 2007 edition, including its unresolved values.
pub(super) static STANDARDS: &[Standard; 13] = &[
    Standard {
        form: TailForm::Round,
        name: "Круглохвостые",
        length: Rule::exact(50, Some(30)),
        opening: None,
        edge: None,
        silhouette: "Круглый хвост. Его диаметр равен длине. Закруглённый спинной плавник доходит до начала хвоста.",
        dorsal: "Закруглённый, доходит до начала хвоста.",
    },
    Standard {
        form: TailForm::Needle,
        name: "Иглохвостые",
        length: Rule::exact(100, Some(60)),
        opening: None,
        edge: None,
        silhouette: "Круглое основание длиной 40% корпуса, в центре вытянута игла. Общую длину измеряют до её острия. Спинной плавник тонкий, заострённый.",
        dorsal: "Тонкий, заострённый.",
    },
    Standard {
        form: TailForm::Spade,
        name: "Лопатохвостые",
        length: Rule::exact(50, Some(30)),
        opening: None,
        edge: None,
        silhouette: "Хвост напоминает штыковую лопату с параллельными кромками. Высота равна 80% длины хвоста. Спинной плавник прямой с острым концом.",
        dorsal: "Прямой с острым концом.",
    },
    Standard {
        form: TailForm::Spear,
        name: "Копьехвостые",
        length: Rule::exact(80, Some(50)),
        opening: None,
        edge: None,
        silhouette: "Верхняя и нижняя кромки сходятся к острию. Высота равна 60% длины хвоста. Спинной плавник изогнут и заострён.",
        dorsal: "Изогнутый и заострённый.",
    },
    Standard {
        form: TailForm::LowerSword,
        name: "Нижний меч",
        length: Rule::exact(100, Some(60)),
        opening: None,
        edge: None,
        silhouette: "Прямой заострённый нижний меч. Овальное основание занимает до 40% корпуса. Идеальный наклон меча к оси тела от 15°. Минимум напечатан как «70». Единица требует уточнения. Спинной плавник узкий и острый.",
        dorsal: "Узкий и острый.",
    },
    Standard {
        form: TailForm::UpperSword,
        name: "Верхний меч",
        length: Rule::exact(100, Some(60)),
        opening: None,
        edge: None,
        silhouette: "Прямой заострённый верхний меч. Овальное основание занимает до 40% корпуса. Идеальный наклон меча к оси тела 15°. Минимум напечатан как «70». Единица требует уточнения. Спинной плавник узкий и острый.",
        dorsal: "Узкий и острый.",
    },
    Standard {
        form: TailForm::DoubleSword,
        name: "Двойной меч",
        length: Rule::exact(100, Some(60)),
        opening: None,
        edge: None,
        silhouette: "Два прямых заострённых меча с овальным основанием до 40% корпуса. Идеальный угол между мечами от 30°. Минимум напечатан как «150». Единица требует уточнения. Спинной плавник узкий и острый.",
        dorsal: "Узкий и острый.",
    },
    Standard {
        form: TailForm::Lyre,
        name: "Лирохвостые",
        length: Rule::exact(80, Some(50)),
        opening: None,
        edge: None,
        silhouette: "Круглое основание занимает до 40% корпуса. Заострённые крайние лучи изгибаются наружу. Спинной плавник изогнут и заострён.",
        dorsal: "Изогнутый и заострённый.",
    },
    Standard {
        form: TailForm::Flag,
        name: "Флагохвостые",
        length: Rule::range(60, 80, None),
        opening: None,
        edge: Some(0),
        silhouette: "У прямоугольного хвоста параллельные кромки и ровный срез. Спинной плавник узкий и острый. Для высоты указаны 4/10 «длины хвостового корпуса». Основание для расчёта неоднозначно.",
        dorsal: "Узкий и острый.",
    },
    Standard {
        form: TailForm::Skirt,
        name: "Юбочные",
        length: Rule::from(80, 50),
        opening: None,
        edge: Some(-1),
        silhouette: "Верхняя и нижняя кромки закруглены, задняя вогнута. Высота равна ¾ длины хвоста. Узкий спинной плавник закруглён на конце.",
        dorsal: "Узкий, закруглённый на конце.",
    },
    Standard {
        form: TailForm::AcuteFan,
        name: "Веерохвостые остроугольные",
        length: Rule::exact(100, None),
        opening: Some(Rule::range(30, 55, Some(45))),
        edge: Some(0),
        silhouette: "Хвост похож на почти сложенный веер. Задний срез и обе боковые кромки прямые. Спинной плавник узкий, с острым концом.",
        dorsal: "Узкий, с острым концом.",
    },
    Standard {
        form: TailForm::Triangle,
        name: "Триангель",
        length: Rule::exact(80, Some(50)),
        opening: Some(Rule::from(70, 50)),
        edge: Some(0),
        silhouette: "Частично раскрытый веер образует равнобедренный треугольник с прямым задним срезом. Широкий спинной плавник расширяется к тупому концу.",
        dorsal: "Широкий, расширяется к тупому концу.",
    },
    Standard {
        form: TailForm::Fan,
        name: "Веерохвостые",
        length: Rule::from(80, 50),
        opening: Some(Rule::from(90, 75)),
        edge: Some(1),
        silhouette: "Раскрытый веер напоминает сектор круга с выпуклой задней кромкой. Широкий спинной плавник расширяется к закруглённому концу.",
        dorsal: "Широкий, расширяется к закруглённому концу.",
    },
];

impl Standard {
    pub(super) fn length_reading(&self, length: u8) -> Reading {
        self.length.compare(length)
    }

    pub(super) fn opening_reading(&self, opening: u8) -> Reading {
        self.opening
            .map_or(Reading::Unspecified, |rule| rule.compare(opening))
    }

    pub(super) fn edge_reading(&self, edge: i8) -> Reading {
        match self.edge {
            Some(expected) if expected == edge => Reading::Ideal,
            Some(_) => Reading::Different,
            None => Reading::Unspecified,
        }
    }
}

pub(super) fn tail_mm(body_mm: f32, length_percent: u16) -> Option<f32> {
    (body_mm.is_finite() && body_mm > 0.).then(|| body_mm * (f32::from(length_percent) / 100.))
}

#[cfg(test)]
mod tests {
    use super::{Reading::*, STANDARDS, tail_mm};

    #[test]
    fn the_real_body_size_scales_the_tail_and_invalid_sizes_are_not_measurements() {
        assert!((tail_mm(28.0, 80).unwrap_or_default() - 22.4).abs() < 0.001);
        assert_eq!(tail_mm(22.0, 50), Some(11.0));
        assert_eq!(tail_mm(0.0, 80), None);
        assert_eq!(tail_mm(f32::NAN, 80), None);
        assert_eq!(tail_mm(f32::INFINITY, 80), None);
    }

    #[test]
    fn length_range_and_open_ended_ideals_include_the_boundaries() {
        let flag = &STANDARDS[8];
        assert_eq!(flag.length_reading(59), Below);
        assert_eq!(flag.length_reading(60), Within);
        assert_eq!(flag.length_reading(80), Within);
        assert_eq!(flag.length_reading(81), Above);
        let triangle = &STANDARDS[11];
        let fan = &STANDARDS[12];
        assert_eq!(triangle.length_reading(49), Below);
        assert_eq!(triangle.length_reading(50), Within);
        assert_eq!(triangle.length_reading(80), Ideal);
        assert_eq!(triangle.length_reading(81), Within);
        assert_eq!(fan.length_reading(81), Ideal);
        assert_eq!(STANDARDS[10].length_reading(99), Different);
    }

    #[test]
    fn overlapping_openings_and_rear_edges_are_independent() {
        let acute = &STANDARDS[10];
        let triangle = &STANDARDS[11];
        let fan = &STANDARDS[12];
        assert_eq!(acute.opening_reading(29), Below);
        assert_eq!(acute.opening_reading(45), Ideal);
        assert_eq!(acute.opening_reading(55), Within);
        assert_eq!(acute.opening_reading(56), Above);
        assert_eq!(triangle.opening_reading(49), Below);
        assert_eq!(triangle.opening_reading(55), Within);
        assert_eq!(triangle.opening_reading(70), Ideal);
        assert_eq!(fan.opening_reading(74), Below);
        assert_eq!(fan.opening_reading(75), Within);
        assert_eq!(fan.opening_reading(90), Ideal);
        assert_eq!(triangle.edge_reading(0), Ideal);
        assert_eq!(triangle.edge_reading(1), Different);
        assert_eq!(fan.edge_reading(1), Ideal);
        assert_eq!(STANDARDS[9].edge_reading(-1), Ideal);
        assert_eq!(STANDARDS[8].edge_reading(0), Ideal);
    }

    #[test]
    fn a_swords_ray_angle_is_not_the_models_caudal_opening() {
        for sword in &STANDARDS[4..7] {
            assert_eq!(sword.opening_reading(15), Unspecified);
            assert_eq!(sword.opening_reading(70), Unspecified);
            assert_eq!(sword.opening_reading(150), Unspecified);
            assert_eq!(sword.edge_reading(0), Unspecified);
            assert_eq!(sword.length_reading(59), Below);
            assert_eq!(sword.length_reading(60), Within);
            assert_eq!(sword.length_reading(100), Ideal);
        }
    }
}
