use super::*;
use guppy_garden::localization::text as tr;

/// Ordered maternal/paternal copies. A background copy can be unrecorded
/// (None), dominant (Some(false)), or recessive (Some(true)).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct GenotypeSpec {
    pub sex: Sex,
    pub blond: [bool; 2],
    #[serde(default, skip_serializing_if = "no_mutant_copies")]
    pub albino: [bool; 2],
    #[serde(default, skip_serializing_if = "no_mutant_copies")]
    pub lutino: [bool; 2],
    #[serde(default, skip_serializing_if = "no_mutant_copies")]
    pub asian_blau: [bool; 2],
    #[serde(default, skip_serializing_if = "GuppyAncestry::is_reticulata")]
    ancestry: GuppyAncestry,
    pub background: [[Option<bool>; 2]; 4],
    #[serde(default, skip_serializing_if = "no_estimated_background")]
    estimated_background: [[Option<bool>; 2]; 4],
    pub var: [bool; 2],
    pub malinka: [bool; 2],
    #[serde(default, skip_serializing_if = "no_mutant_copies")]
    pub grass: [bool; 2],
    pub maculatus: bool,
    #[serde(default, skip_serializing_if = "no_mutant_copies")]
    pub rose_half_black: [bool; 2],
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub silverado_red: bool,
    pub(super) selection: Selection,
    #[serde(default)]
    pub(super) morphology: Morphology,
}

fn no_mutant_copies(copies: &[bool; 2]) -> bool {
    *copies == [false; 2]
}

fn no_estimated_background(copies: &[[Option<bool>; 2]; 4]) -> bool {
    *copies == [[None; 2]; 4]
}

impl Genome {
    pub fn genotype(self) -> GenotypeSpec {
        let first = self.chromosomes.0;
        let second = self.chromosomes.1;
        GenotypeSpec {
            sex: self.sex,
            blond: [self.blond.0 != 0, self.blond.1 != 0],
            albino: [self.albino.0 != 0, self.albino.1 != 0],
            lutino: [self.lutino.0 != 0, self.lutino.1 != 0],
            asian_blau: [self.asian_blau.0 != 0, self.asian_blau.1 != 0],
            ancestry: self.ancestry,
            background: self.background.copies(),
            estimated_background: self.background.estimated_values(),
            var: [first.var, second.var],
            malinka: [first.malinka, second.malinka],
            grass: [first.grass, second.grass],
            maculatus: self.y_maculatus,
            rose_half_black: [first.rose_half_black, second.rose_half_black],
            silverado_red: self.y_silverado_red,
            // Keep the exact individual, including its quantitative alleles,
            // for graphics and any later crosses by this new founder.
            selection: self.selection,
            morphology: self.morphology,
        }
    }
    pub fn sex(self) -> Sex {
        self.sex
    }
}

impl GenotypeSpec {
    pub fn grass_colour(&self) -> Option<GrassColour> {
        self.grass
            .contains(&true)
            .then(|| GrassColour::from_copies(self.asian_blau))
    }

    pub fn background_name(&self) -> Option<&'static str> {
        Background::from_spec(self.background, self.estimated_background).name()
    }

    /// True if either current copy at a background locus is an estimate.
    /// Indices follow the M/G/E/X order.
    pub fn has_estimated_background_at(&self, locus: usize) -> bool {
        Background::from_spec(self.background, self.estimated_background).has_estimates_at(locus)
    }

    pub fn from_strain(strain: Strain, sex: Sex) -> Self {
        Genome::founder(strain, sex).genotype()
    }

    /// Var exists on both X and Y. Changing the second chromosome drops only
    /// factors that cannot occur on the newly selected sex chromosome.
    pub fn set_sex(&mut self, sex: Sex) {
        self.sex = sex;
        match sex {
            Sex::Dam => {
                self.maculatus = false;
                self.silverado_red = false;
            }
            Sex::Sire => {
                self.malinka[1] = false;
                self.grass[1] = false;
                self.rose_half_black[1] = false;
            }
        }
    }

    pub fn use_strain_appearance(&mut self, strain: Strain) {
        self.use_appearance_of(&Self::from_strain(strain,self.sex));
    }

    pub fn use_appearance_of(&mut self, source: &Self) {
        self.selection = source.selection;
        self.morphology = source.morphology;
    }

    pub fn build(self) -> Result<Genome, &'static str> {
        match self.sex {
            Sex::Dam if self.maculatus => {
                return Err(tr("Фактор maculatus расположен на Y и доступен у самца."));
            }
            Sex::Sire if self.malinka[1] => {
                return Err(tr("У самца фактор малинки доступен только на X."));
            }
            Sex::Sire if self.grass[1] => {
                return Err(tr("У самца фактор Gra доступен только на X."));
            }
            _ => {}
        }
        let chromosomes = [0, 1].map(|i| SexMarks {
            var: self.var[i],
            malinka: self.malinka[i],
            grass: self.grass[i],
            rose_half_black: self.rose_half_black[i],
        });
        let genome = Genome {
            sex: self.sex,
            blond: Locus(u8::from(self.blond[0]), u8::from(self.blond[1])),
            albino: Locus(u8::from(self.albino[0]), u8::from(self.albino[1])),
            lutino: Locus(u8::from(self.lutino[0]), u8::from(self.lutino[1])),
            asian_blau: Locus(u8::from(self.asian_blau[0]), u8::from(self.asian_blau[1])),
            ancestry: self.ancestry,
            background: Background::from_spec(self.background, self.estimated_background),
            chromosomes: Pair(chromosomes[0], chromosomes[1]),
            y_maculatus: self.maculatus,
            y_silverado_red: self.silverado_red,
            selection: self.selection,
            morphology: self.morphology,
        };
        if !genome.valid() {
            return Err(tr("Недопустимые параметры оформления или строения тела."));
        }
        Ok(genome)
    }
}
