use guppy_garden::localization::text as tr;
use guppy_garden::{
    Sex,
    lineage::{GenotypeSpec, GrassColour, VAR_RECOMBINANTS_PER_THOUSAND},
};
use std::collections::BTreeMap;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub(super) enum Marker {
    #[default]
    Blond,
    Albino,
    Lutino,
    AsianBlau,
    M,
    G,
    E,
    X,
    GE,
    Malinka,
    Maculatus,
    Var,
    WorkshopCross1,
}

impl Marker {
    pub(super) const ALL: [Self; 13] = [
        Self::Blond,
        Self::Albino,
        Self::Lutino,
        Self::AsianBlau,
        Self::M,
        Self::G,
        Self::E,
        Self::X,
        Self::GE,
        Self::Malinka,
        Self::Maculatus,
        Self::Var,
        Self::WorkshopCross1,
    ];
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Blond => tr("Светлый фон blond"),
            Self::Albino => tr("Альбинизм"),
            Self::Lutino => tr("Лютино"),
            Self::AsianBlau => "Asian Blau (R/r)",
            Self::M => tr("Фоновый локус M"),
            Self::G => tr("Фоновый локус G"),
            Self::E => tr("Фоновый локус E"),
            Self::X => tr("Фоновый локус X"),
            Self::GE => tr("Два локуса G и E"),
            Self::Malinka => tr("Малинка на X-хромосоме"),
            Self::Maculatus => tr("Пятно maculatus на Y и blond"),
            Self::Var => tr("Пёстрый хвост Var"),
            Self::WorkshopCross1 => guppy_garden::localization::pick("C1 · X(Hb) и Y(Sr)", "C1 · X(Hb) and Y(Sr)"),
        }
    }
    pub(super) fn loci(self) -> &'static [usize] {
        match self {
            Self::M => &[0],
            Self::G => &[1],
            Self::E => &[2],
            Self::X => &[3],
            Self::GE => &[1, 2],
            _ => &[],
        }
    }
    pub(super) fn linked(self) -> bool {
        matches!(self, Self::Malinka | Self::Maculatus | Self::Var | Self::WorkshopCross1)
    }
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
pub(super) enum Group {
    All,
    Daughters,
    Sons,
}

impl Group {
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::All => tr("Весь выводок"),
            Self::Daughters => tr("Дочери"),
            Self::Sons => tr("Сыновья"),
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Gamete {
    first: bool,
    second: bool,
    y: bool,
    albino: bool,
    grass: Option<bool>,
    pub(super) weight: u32,
}

const LETTERS: [char; 4] = ['M', 'G', 'E', 'X'];
fn letter(index: usize, allele: bool) -> char {
    if allele {
        LETTERS[index].to_ascii_lowercase()
    } else {
        LETTERS[index]
    }
}

impl Gamete {
    fn new(first: bool) -> Self {
        Self {
            first,
            second: false,
            y: false,
            albino: false,
            grass: None,
            weight: 1,
        }
    }
    pub(super) fn same_alleles(self, other: Self) -> bool {
        self.first == other.first && self.second == other.second && self.y == other.y
            && self.albino == other.albino
            && self.grass == other.grass
    }
    pub(super) fn label(self, marker: Marker) -> String {
        let chrom = if self.y { "Y" } else { "X" };
        let b = if self.first { "b" } else { "+" };
        let a = if self.albino { " · a" } else { "" };
        match marker {
            Marker::Blond => b.into(),
            Marker::Albino => if self.first { "a" } else { "A" }.into(),
            Marker::Lutino => if self.first { "l" } else { "L" }.into(),
            Marker::AsianBlau => {
                let allele = if self.first { "r" } else { "R" };
                match self.grass {
                    Some(_) if self.y => format!("{allele} · Y"),
                    Some(true) => format!("{allele} · X(Gra)"),
                    Some(false) => format!("{allele} · X(+)"),
                    None => allele.into(),
                }
            }
            Marker::Malinka if self.y => "Y".into(),
            Marker::Malinka => format!("X({})", if self.first { tr("мал") } else { "+" }),
            Marker::Var => format!("{chrom}({})", if self.first { "Var" } else { "Var+" }),
            Marker::WorkshopCross1 => format!(
                "{chrom}({}){a}",
                match (self.y, self.first) {
                    (true, true) => "Sr",
                    (false, true) => "Hb",
                    _ => "+",
                }
            ),
            Marker::Maculatus if self.y => {
                format!("Y({}) · {b}{a}", if self.second { "mac+" } else { "mac-" })
            }
            Marker::Maculatus => format!("X · {b}{a}"),
            _ => marker
                .loci()
                .iter()
                .zip([self.first, self.second])
                .map(|(&i, v)| letter(i, v))
                .collect(),
        }
    }
}

fn gametes(marker: Marker, parent: &GenotypeSpec, track_grass: bool) -> Result<Vec<Gamete>, String> {
    let sire = parent.sex == Sex::Sire;
    let copies = |i: usize| -> Result<[bool; 2], String> {
        let [one, two] = parent.background[i];
        one.zip(two).map(|(a, b)| [a, b]).ok_or_else(|| {
            guppy_garden::localized_format!(
                "У {} неизвестна копия фонового локуса {}.",
                "The {} has an unknown copy at base-color locus {}.",
                if sire {
                    tr("отца")
                } else {
                    tr("матери")
                },
                LETTERS[i]
            )
        })
    };
    let result = match marker {
        Marker::Blond => parent.blond.map(Gamete::new).to_vec(),
        Marker::Albino => parent.albino.map(Gamete::new).to_vec(),
        Marker::Lutino => parent.lutino.map(Gamete::new).to_vec(),
        Marker::AsianBlau if track_grass => {
            let mut result = Vec::with_capacity(4);
            for (i, grass) in parent.grass.into_iter().enumerate() {
                for colour in parent.asian_blau {
                    result.push(Gamete {
                        grass: Some(grass),
                        y: sire && i == 1,
                        ..Gamete::new(colour)
                    });
                }
            }
            result
        }
        Marker::AsianBlau => parent.asian_blau.map(Gamete::new).to_vec(),
        Marker::Maculatus if sire => {
            let mut result = Vec::with_capacity(4);
            for y in [false, true] {
                for b in parent.blond {
                    result.push(Gamete {
                        y,
                        second: y && parent.maculatus,
                        ..Gamete::new(b)
                    });
                }
            }
            result
        }
        Marker::Maculatus => parent.blond.map(Gamete::new).to_vec(),
        Marker::Var if sire && parent.var[0] != parent.var[1] => {
            let mut result = Vec::with_capacity(4);
            for (i, usual) in parent.var.into_iter().enumerate() {
                let r = VAR_RECOMBINANTS_PER_THOUSAND;
                result.push(Gamete {
                    y: i == 1,
                    weight: 1000 - r,
                    ..Gamete::new(usual)
                });
                result.push(Gamete {
                    y: i == 1,
                    weight: r,
                    ..Gamete::new(!usual)
                });
            }
            result
        }
        Marker::Var | Marker::Malinka => {
            let alleles = if marker == Marker::Var {
                parent.var
            } else {
                parent.malinka
            };
            vec![
                Gamete::new(alleles[0]),
                Gamete {
                    y: sire,
                    ..Gamete::new(alleles[1])
                },
            ]
        }
        Marker::WorkshopCross1 => {
            let [first, second] = parent.rose_half_black;
            vec![
                Gamete::new(first),
                Gamete { y: sire, ..Gamete::new(if sire { parent.silverado_red } else { second }) },
            ]
        }
        Marker::GE => {
            let first = copies(1)?;
            let second = copies(2)?;
            let mut result = Vec::with_capacity(4);
            for g in first {
                for e in second {
                    result.push(Gamete {
                        second: e,
                        ..Gamete::new(g)
                    });
                }
            }
            result
        }
        _ => copies(marker.loci()[0])?.map(Gamete::new).to_vec(),
    };
    if matches!(marker, Marker::Maculatus | Marker::WorkshopCross1) && parent.albino.contains(&true) {
        Ok(result.into_iter().flat_map(|gamete| {
            parent.albino.map(|albino| Gamete { albino, ..gamete })
        }).collect())
    } else {
        Ok(result)
    }
}

pub(super) struct Outcome {
    pub(super) group: Group,
    pub(super) genotype: String,
    pub(super) phenotype: String,
    pub(super) background_limit: Option<BackgroundLimit>,
}

#[derive(Clone, Copy)]
pub(super) enum BackgroundLimit {
    UnknownCopies,
    OtherLociSegregate,
    UnnamedHeterozygote,
}

impl BackgroundLimit {
    fn label(self) -> &'static str {
        match self {
            Self::UnknownCopies => tr("Полный фон не определён"),
            Self::OtherLociSegregate => guppy_garden::localization::pick(
                "Другие фоновые локусы расщепляются",
                "Other base-color loci segregate",
            ),
            Self::UnnamedHeterozygote => tr("Оттенок гетерозиготы не указан"),
        }
    }
}

fn blond_label(alleles: [bool; 2]) -> &'static str {
    match alleles {
        [false, false] => "+/+",
        [true, true] => "b/b",
        _ => "+/b",
    }
}

fn albino_label(alleles: [bool; 2]) -> &'static str {
    match alleles {
        [false, false] => "A/A",
        [true, true] => "a/a",
        _ => "A/a",
    }
}

fn background_pair(index: usize, mut pair: [Option<bool>; 2]) -> String {
    pair.sort_by_key(|v| match v {
        Some(false) => 0,
        Some(true) => 1,
        None => 2,
    });
    pair.map(|v| v.map_or('?', |a| letter(index, a)))
        .iter()
        .collect()
}

pub(super) fn classify(marker: Marker, fish: &GenotypeSpec) -> Outcome {
    classify_with_background_limit(marker, fish, BackgroundLimit::UnknownCopies)
}

fn classify_with_background_limit(
    marker: Marker,
    fish: &GenotypeSpec,
    incomplete_background: BackgroundLimit,
) -> Outcome {
    let male = fish.sex == Sex::Sire;
    let group = if !marker.linked() {
        Group::All
    } else if male {
        Group::Sons
    } else {
        Group::Daughters
    };
    let b = blond_label(fish.blond);
    let mut background_limit = None;
    let (genotype, phenotype) = match marker {
        Marker::Blond => (
            b.to_owned(),
            if fish.blond == [true, true] {
                tr("Светлый blond")
            } else {
                tr("Без blond")
            },
        ),
        Marker::Albino => (
            albino_label(fish.albino).to_owned(),
            if fish.albino == [true, true] { tr("Альбинос (красные глаза)") } else { tr("Без альбинизма") },
        ),
        Marker::Lutino => (
            match fish.lutino {
                [false, false] => "L/L",
                [true, true] => "l/l",
                _ => "L/l",
            }.into(),
            if fish.lutino == [true, true] { tr("Две копии l") } else { tr("Меньше двух копий l") },
        ),
        Marker::AsianBlau => (
            GrassColour::from_copies(fish.asian_blau).genotype().into(),
            fish.grass_colour().map_or_else(|| tr("Без фактора Gra"), GrassColour::label),
        ),
        Marker::Malinka | Marker::Var => {
            let var = marker == Marker::Var;
            let mut alleles = if var { fish.var } else { fish.malinka };
            if !male {
                alleles.sort_unstable();
            }
            let [a, b] = alleles.map(|v| match (var, v) {
                (true, true) => "Var",
                (true, false) => "Var+",
                (false, true) => tr("мал"),
                (false, false) => "+",
            });
            let genotype = if male && !var {
                format!("X({a}) / Y")
            } else {
                format!("X({a}) / {}({b})", if male { "Y" } else { "X" })
            };
            let phenotype = if var {
                if alleles.contains(&true) {
                    tr("Пёстрый хвост")
                } else {
                    tr("Однотонный по Var")
                }
            } else if male && fish.malinka[0] {
                tr("Есть малинка")
            } else {
                tr("Без малинки")
            };
            (genotype, phenotype)
        }
        Marker::Maculatus => {
            let chrom = if !male {
                "XX"
            } else if fish.maculatus {
                "XY(mac+)"
            } else {
                "XY(mac-)"
            };
            let visible = if !male || !fish.maculatus {
                tr("Без пятна")
            } else if fish.albino == [true, true] {
                tr("Пятно скрыто альбинизмом")
            } else if fish.blond == [true, true] {
                tr("Пятно скрыто фоном blond")
            } else {
                tr("Пятно видно")
            };
            let mut genotype = format!("{chrom} · {b}");
            if fish.albino.contains(&true) {
                genotype.push_str(" · ");
                genotype.push_str(albino_label(fish.albino));
            }
            (genotype, visible)
        }
        Marker::WorkshopCross1 => {
            use guppy_garden::localization::pick;
            let mut hb = fish.rose_half_black;
            if !male {
                hb.sort_unstable();
            }
            let [first, second] = hb.map(|present| if present { "Hb" } else { "+" });
            let second = if male {
                if fish.silverado_red { "Y(Sr)".into() } else { "Y(+)".into() }
            } else {
                format!("X({second})")
            };
            let mut genotype = format!("X({first}) / {second}");
            if fish.albino.contains(&true) {
                genotype.push_str(" · ");
                genotype.push_str(albino_label(fish.albino));
            }
            let visible_hb = hb.contains(&true) && fish.albino != [true, true];
            let visible_sr = male && fish.silverado_red;
            let phenotype = match (visible_hb, visible_sr) {
                (true, true) => pick("Получёрный корпус и отлив Сильверадо", "Half-black body and Silverado sheen"),
                (true, false) => pick("Получёрный корпус", "Half-black body"),
                (false, true) => pick("Отлив Сильверадо", "Silverado sheen"),
                (false, false) => pick("Без окраски от маркеров C1", "No colour from C1 markers"),
            };
            (genotype, phenotype)
        }
        _ => {
            let genotype = marker
                .loci()
                .iter()
                .map(|&i| background_pair(i, fish.background[i]))
                .collect::<Vec<_>>()
                .join(" ");
            let phenotype = fish.background_name().unwrap_or_else(|| {
                let limit = if fish.background.iter().flatten().any(Option::is_none) {
                    incomplete_background
                } else {
                    BackgroundLimit::UnnamedHeterozygote
                };
                background_limit = Some(limit);
                limit.label()
            });
            (genotype, phenotype)
        }
    };
    Outcome {
        group,
        genotype,
        phenotype: phenotype.into(),
        background_limit,
    }
}

#[derive(Default)]
pub(super) struct Counts {
    pub(super) genotypes: BTreeMap<(Group, String), u32>,
    pub(super) phenotypes: BTreeMap<(Group, String), u32>,
    pub(super) totals: [u32; 3],
}

impl Counts {
    pub(super) fn add(&mut self, outcome: &Outcome, weight: u32) {
        self.totals[outcome.group as usize] += weight;
        *self
            .genotypes
            .entry((outcome.group, outcome.genotype.clone()))
            .or_default() += weight;
        *self
            .phenotypes
            .entry((outcome.group, outcome.phenotype.clone()))
            .or_default() += weight;
    }
}

pub(super) struct Square {
    pub(super) total: u32,
    pub(super) distribution: Counts,
    pub(super) maternal: Vec<Gamete>,
    pub(super) paternal: Vec<Gamete>,
    pub(super) cells: Vec<Outcome>,
    pub(super) uses_background_estimates: bool,
}

impl Square {
    pub(super) fn cross(
        marker: Marker,
        dam: GenotypeSpec,
        sire: GenotypeSpec,
    ) -> Result<Self, String> {
        if dam.sex != Sex::Dam || sire.sex != Sex::Sire {
            return Err(tr("Для расчёта нужны мать и отец.").into());
        }
        let grass_fixed = dam.grass == [true; 2];
        let track_grass = marker == Marker::AsianBlau && !grass_fixed
            && (dam.grass.contains(&true) || sire.grass[0]);
        let maternal = gametes(marker, &dam, track_grass)?;
        let paternal = gametes(marker, &sire, track_grass)?;
        let mut distribution = Counts::default();
        let mut cells = Vec::with_capacity(maternal.len() * paternal.len());
        let mut total = 0;
        // Only a fixed parental gamete determines an unselected background locus.
        let constant = |pair: [Option<bool>; 2]| if pair[0] == pair[1] { pair[0] } else { None };
        let mut child = dam;
        child.background =
            std::array::from_fn(|i| [constant(dam.background[i]), constant(sire.background[i])]);
        let incomplete_background = if dam.background.iter().chain(&sire.background).flatten().any(Option::is_none) {
            BackgroundLimit::UnknownCopies
        } else {
            BackgroundLimit::OtherLociSegregate
        };
        let loci = marker.loci();
        let other_loci_fixed = child.background.iter().enumerate().all(|(i, copies)| {
            loci.contains(&i) || copies.iter().all(Option::is_some)
        });
        let uses_background_estimates = !loci.is_empty() && (0..child.background.len()).any(|i| {
            (other_loci_fixed || loci.contains(&i))
                && (dam.has_estimated_background_at(i) || sire.has_estimated_background_at(i))
        });
        for a in &maternal {
            for b in &paternal {
                child.sex = if b.y { Sex::Sire } else { Sex::Dam };
                let alleles = [a.first, b.first];
                match marker {
                    Marker::Blond => child.blond = alleles,
                    Marker::Albino => child.albino = alleles,
                    Marker::Lutino => child.lutino = alleles,
                    Marker::AsianBlau => {
                        child.asian_blau = alleles;
                        child.grass = [a.grass.unwrap_or(grass_fixed), b.grass.unwrap_or(false)];
                    }
                    Marker::Maculatus => {
                        child.blond = alleles;
                        child.maculatus = b.second;
                        child.albino = [a.albino, b.albino];
                    }
                    Marker::Var => child.var = alleles,
                    Marker::Malinka => child.malinka = alleles,
                    Marker::WorkshopCross1 => {
                        child.rose_half_black = [a.first, !b.y && b.first];
                        child.silverado_red = b.y && b.first;
                        child.albino = [a.albino, b.albino];
                    }
                    _ => {
                        child.background[loci[0]] = alleles.map(Some);
                        if let [_, second] = loci {
                            child.background[*second] = [Some(a.second), Some(b.second)];
                        }
                    }
                }
                let outcome = classify_with_background_limit(marker, &child, incomplete_background);
                let weight = a.weight * b.weight;
                distribution.add(&outcome, weight);
                cells.push(outcome);
                total += weight;
            }
        }
        Ok(Self {
            total,
            distribution,
            maternal,
            paternal,
            cells,
            uses_background_estimates,
        })
    }
}

#[cfg(test)]
#[path = "model_tests.rs"]
mod model_tests;
