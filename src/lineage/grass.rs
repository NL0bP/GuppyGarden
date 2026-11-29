use crate::localization::text as tr;

/// The colour classes shown for the Grass line in the Moscow Guppies video.
/// Gra supplies the pattern. The independent Asian Blau locus changes its colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GrassColour {
    Red,
    Blue,
    SmoothBlue,
}

impl GrassColour {
    pub const ALL: [Self; 3] = [Self::Red, Self::Blue, Self::SmoothBlue];

    pub fn from_copies(copies: [bool; 2]) -> Self {
        Self::ALL[usize::from(copies[0]) + usize::from(copies[1])]
    }

    pub fn genotype(self) -> &'static str {
        match self {
            Self::Red => "RR",
            Self::Blue => "Rr",
            Self::SmoothBlue => "rr",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Red => tr("Красная трава"),
            Self::Blue => tr("Голубая трава"),
            Self::SmoothBlue => tr("Гладкая синяя"),
        }
    }

    pub(super) fn fin_label(self) -> &'static str {
        use crate::localization::pick;
        match self {
            Self::Red => pick("медно-красный", "copper-red"),
            Self::Blue => pick("серебристо-голубой", "silver-blue"),
            Self::SmoothBlue => pick("серо-синий", "slate-blue"),
        }
    }

    pub(super) fn fin_colours(self) -> ([u8; 3], [u8; 3]) {
        match self {
            Self::Red => ([170, 98, 67], [163, 112, 85]),
            Self::Blue => ([133, 145, 168], [158, 161, 174]),
            Self::SmoothBlue => ([81, 100, 119], [105, 119, 134]),
        }
    }
}
