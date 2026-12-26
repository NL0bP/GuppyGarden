use super::*;
use guppy_garden::localization::{pick, text as tr};

mod atlas;
mod dam_palette;
mod rays;
mod bends;
mod body;
use bends::BendLoci;
pub use atlas::LinePigments;
use rays::RayLoci;
mod variation;
pub(crate) use variation::FinCopyChange;
use variation::FinVariation;
pub use variation::{BirthVariation, FlankSpot, TailNotch};

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ColorRegion {
    Head,
    Body,
    Tail,
    Dorsal,
    Anal,
    Pectoral,
    Pelvic,
}

/// Center and radii are percentages of the selected region's local dimensions.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct DecorativeSpot {
    pub region: ColorRegion,
    pub center: [u8; 2],
    pub radii: [u16; 2],
    pub rgb: [u8; 3],
}

impl DecorativeSpot {
    fn valid(self) -> bool {
        self.center.into_iter().all(|n| n <= 100)
            && !self.radii.contains(&0)
    }

    fn express(Pair(maternal, paternal): Pair<Option<Self>>) -> Option<Self> {
        match (maternal, paternal) {
            (Some(a), Some(b)) if a.region == b.region => Some(Self {
                region: a.region,
                center: std::array::from_fn(|i| mean(Pair(a.center[i], b.center[i]))),
                radii: std::array::from_fn(|i| a.radii[i].midpoint(b.radii[i])),
                rgb: mean_rgb(a.rgb, b.rgb),
            }),
            // Different regions use different coordinates. Display the maternal
            // spot in this case, retaining both copies for later generations.
            _ => maternal.or(paternal),
        }
    }
}

// Anal, pectoral, pelvic, dorsal, caudal. Coordinates are thousandths of body length
// from the tail joint, positive toward the mouth and toward the back.
type FinContour = [[i32; 2]; 4];
type ContourLoci = [Pair<Option<FinContour>>; 5];

fn empty_contours() -> ContourLoci {
    [Pair(None, None); 5]
}

fn no_contours(contours: &ContourLoci) -> bool {
    *contours == empty_contours()
}

// GGFSH 11 / GGROE 10 encode only the first three loci with 16-bit coordinates.
fn extended_contours(contours: &ContourLoci) -> bool {
    contours[3..].iter().any(|pair| pair.0.is_some() || pair.1.is_some())
        || contours[..3].iter().any(|pair| {
            [pair.0, pair.1].into_iter().flatten().flatten().flatten()
                .any(|value| i16::try_from(value).is_err())
        })
}

fn serialize_contours<S: serde::Serializer>(contours: &ContourLoci, serializer: S) -> Result<S::Ok, S::Error> {
    let count = if extended_contours(contours) { 5 } else { 3 };
    contours[..count].serialize(serializer)
}

fn deserialize_contours<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<ContourLoci, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Stored {
        All(ContourLoci),
        Legacy([Pair<Option<FinContour>>; 3]),
    }
    match Stored::deserialize(deserializer)? {
        Stored::All(all) => Ok(all),
        Stored::Legacy(legacy) => {
            let mut all = empty_contours();
            all[..3].copy_from_slice(&legacy);
            Ok(all)
        }
    }
}

fn express_contour(Pair(a, b): Pair<Option<FinContour>>) -> Option<FinContour> {
    // Match the dorsal rule. A traced fin overrides a preset, two traces blend.
    match (a, b) {
        (Some(a), Some(b)) => Some(std::array::from_fn(|i| {
            std::array::from_fn(|j| a[i][j].midpoint(b[i][j]))
        })),
        _ => a.or(b),
    }
}

type SpotLoci = [Pair<Option<DecorativeSpot>>; 6];

fn empty_spots() -> SpotLoci {
    [Pair(None, None); 6]
}

fn no_spots(spots: &SpotLoci) -> bool {
    *spots == empty_spots()
}

impl ColorRegion {
    pub const ALL: [Self; 7] = [
        Self::Head,
        Self::Body,
        Self::Tail,
        Self::Dorsal,
        Self::Anal,
        Self::Pectoral,
        Self::Pelvic,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Head => tr("Голова"),
            Self::Body => tr("Корпус"),
            Self::Tail => tr("Хвост"),
            Self::Dorsal => tr("Спинной плавник"),
            Self::Anal => tr("Анальный плавник"),
            Self::Pectoral => tr("Грудные плавники"),
            Self::Pelvic => tr("Брюшные плавники"),
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct RegionColors {
    #[serde(default = "no_region_color")]
    head: Pair<Option<[u8; 3]>>,
    #[serde(default = "no_region_color")]
    body: Pair<Option<[u8; 3]>>,
    #[serde(default = "no_region_color")]
    tail: Pair<Option<[u8; 3]>>,
    #[serde(default = "no_region_color")]
    dorsal: Pair<Option<[u8; 3]>>,
    #[serde(default = "no_region_color")]
    anal: Pair<Option<[u8; 3]>>,
    #[serde(default = "no_region_color")]
    pectoral: Pair<Option<[u8; 3]>>,
    #[serde(default = "no_region_color")]
    pelvic: Pair<Option<[u8; 3]>>,
}

fn no_region_color() -> Pair<Option<[u8; 3]>> {
    Pair::same(None)
}

impl Default for RegionColors {
    fn default() -> Self {
        Self {
            head: no_region_color(),
            body: no_region_color(),
            tail: no_region_color(),
            dorsal: no_region_color(),
            anal: no_region_color(),
            pectoral: no_region_color(),
            pelvic: no_region_color(),
        }
    }
}

impl RegionColors {
    fn pair(&self, region: ColorRegion) -> Pair<Option<[u8; 3]>> {
        match region {
            ColorRegion::Head => self.head,
            ColorRegion::Body => self.body,
            ColorRegion::Tail => self.tail,
            ColorRegion::Dorsal => self.dorsal,
            ColorRegion::Anal => self.anal,
            ColorRegion::Pectoral => self.pectoral,
            ColorRegion::Pelvic => self.pelvic,
        }
    }

    fn set(&mut self, region: ColorRegion, rgb: [u8; 3]) {
        self.set_pair(region, Pair::same(Some(rgb)));
    }

    fn set_pair(&mut self, region: ColorRegion, pair: Pair<Option<[u8; 3]>>) {
        match region {
            ColorRegion::Head => self.head = pair,
            ColorRegion::Body => self.body = pair,
            ColorRegion::Tail => self.tail = pair,
            ColorRegion::Dorsal => self.dorsal = pair,
            ColorRegion::Anal => self.anal = pair,
            ColorRegion::Pectoral => self.pectoral = pair,
            ColorRegion::Pelvic => self.pelvic = pair,
        }
    }

    fn resolve(&self, region: ColorRegion, base: [u8; 3]) -> Option<[u8; 3]> {
        let Pair(a, b) = self.pair(region);
        if a.is_none() && b.is_none() {
            None
        } else {
            Some(mean_rgb(a.unwrap_or(base), b.unwrap_or(base)))
        }
    }

    fn is_plain(&self) -> bool {
        *self == Self::default()
    }

    fn inherited(self, dam: Self, sire: Self) -> bool {
        self.head.inherited(dam.head, sire.head)
            && self.body.inherited(dam.body, sire.body)
            && self.tail.inherited(dam.tail, sire.tail)
            && self.dorsal.inherited(dam.dorsal, sire.dorsal)
            && self.anal.inherited(dam.anal, sire.anal)
            && self.pectoral.inherited(dam.pectoral, sire.pectoral)
            && self.pelvic.inherited(dam.pelvic, sire.pelvic)
    }

    fn cross(self, sire: Self, rng: &mut impl Rng) -> Self {
        let mut cross = |a: Pair<Option<[u8; 3]>>, b: Pair<Option<[u8; 3]>>| {
            if a == no_region_color() && b == no_region_color() {
                no_region_color()
            } else {
                a.cross(b, rng)
            }
        };
        Self {
            head: cross(self.head, sire.head),
            body: cross(self.body, sire.body),
            tail: cross(self.tail, sire.tail),
            dorsal: cross(self.dorsal, sire.dorsal),
            anal: cross(self.anal, sire.anal),
            pectoral: cross(self.pectoral, sire.pectoral),
            pelvic: cross(self.pelvic, sire.pelvic),
        }
    }
}

/// A photographed caudal rim expressed by an inherited fin copy in the male.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum CaudalLobe {
    HalfBlackBlue,
    MoscowGreen,
    AlbinoBlueTopaz,
    WildDoubleSword,
}

/// Observed outlines carried by the separate caudal and dorsal stock copies.
/// A single copy can contribute to the outline of an outcross.
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash)]
pub struct FinFolds {
    pub caudal_lobes: [Option<CaudalLobe>; 2],
    pub open_caudal: u8,
    pub rounded_swords: u8,
    pub sail: u8,
    pub draped_sail: u8,
    pub swept_sail: u8,
    /// Sum of the leading insertions of swept copies, in % of standard length from the caudal joint.
    pub swept_insertion: u8,
    pub trailing_dorsal: u8,
}

impl FinFolds {
    pub fn shaped_dorsal_copies(self) -> u8 {
        self.sail + self.swept_sail
    }

    pub fn wild_double_sword_copies(self) -> u8 {
        let [a, b] = self.caudal_lobes;
        u8::from(a == Some(CaudalLobe::WildDoubleSword))
            + u8::from(b == Some(CaudalLobe::WildDoubleSword))
    }

    fn from_copies(sex: Sex, caudal: Pair<[u8; 3]>, dorsal: Pair<Option<[u8; 3]>>) -> Self {
        let mut folds = Self::default();
        if sex == Sex::Sire {
            folds.caudal_lobes = [caudal.0, caudal.1].map(|copy| match copy {
                [69, 77, 172] => Some(CaudalLobe::HalfBlackBlue),
                [109, 214, 157] => Some(CaudalLobe::MoscowGreen),
                [50, 88, 173] => Some(CaudalLobe::AlbinoBlueTopaz),
                regional::WILD_SWORD_CAUDAL => Some(CaudalLobe::WildDoubleSword),
                _ => None,
            });
            for (tail, back) in [(caudal.0, dorsal.0), (caudal.1, dorsal.1)] {
                if regional::fin_proportions::open_fan(tail).is_some() {
                    folds.open_caudal += 1;
                }
                if tail == [102, 192, 252] {
                    folds.rounded_swords += 1;
                }
                // Where the source records one pigment for both fins, the
                // dorsal follows that copy. Apply before lighting or colour mixing.
                match back.unwrap_or(tail) {
                    [218, 66, 40] => {
                        folds.sail += 1;
                        folds.draped_sail += 1;
                    }
                    [97, 153, 223] | [225, 220, 177] | [217, 148, 72] => folds.sail += 1,
                    [55, 157, 107] => folds.trailing_dorsal += 1, // Flamenco plate 018.
                    copy => {
                        if let Some((insertion, _, _)) =
                            regional::fin_proportions::swept_dorsal(copy)
                        {
                            folds.swept_sail += 1;
                            folds.swept_insertion += insertion;
                        }
                    }
                }
            }
        }
        folds
    }
}

pub const PEARL: u32 = 1;
pub const CARPET: u32 = 2;
pub const VAR: u32 = 4;
pub const MACULATUS: u32 = 8;
pub const MALINKA: u32 = 16;
pub const HALF_BLACK: u32 = 32;
pub const GOLD_PEDUNCLE: u32 = 64;
pub const STREAKS: u32 = 128;
pub const FINE_LACE: u32 = 1 << 8;
pub const FIN_SPOTS: u32 = 1 << 9;
pub const BOLD_RAYS: u32 = 1 << 10;
pub const DARK_RIM: u32 = 1 << 11;
pub const COBRA: u32 = 1 << 12;
pub const SHEER_FINS: u32 = 1 << 13;
pub const KOI_CAP: u32 = 1 << 14;
pub const ENDLER_PATCHES: u32 = 1 << 15;
pub const ALBINO: u32 = 1 << 16;
pub const LUTINO: u32 = 1 << 17;
pub const DUMBO: u32 = 1 << 18;
pub const MOSAIC: u32 = 1 << 19;
pub const METAL_HEAD: u32 = 1 << 20;
pub const TIGER_BANDS: u32 = 1 << 21;
pub const WILD_PATCHES: u32 = 1 << 22;
pub const RIBBON: u32 = 1 << 24;
pub const SPARSE_TAIL_SPOTS: u32 = 1 << 29;
pub const CROWNTAIL: u32 = 1 << 28;
pub const SWALLOW: u32 = 1 << 25;
pub const SHEER_BODY: u32 = 1 << 26;
pub const RED_FLANK: u32 = 1 << 27;
pub const GRASS_STIPPLE: u32 = 1 << 23;
pub const SADDLEBACK_BAND: u32 = 1 << 30;
pub const BLUE_CAP: u32 = 1 << 31;

/// Relative pigment coverage of the cover, in M/G/E/X order.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct CoverPigments([u16; 4]);

impl Default for CoverPigments {
    fn default() -> Self {
        Self([100; 4])
    }
}

impl CoverPigments {
    fn relative_to(background: Background, reference: Background) -> Self {
        let coverage = |value: Background| {
            let doses = value.loci()?.map(Locus::dose);
            // Storozhev gives the size example for M. The game uses its midpoint
            // for heterozygotes and the same curve for the other three pigments.
            // Only the direction of the shared density change comes from the source.
            let density = 100 - 7 * doses.iter().sum::<usize>();
            Some(doses.map(|dose| [100, 85, 50][dose] * density))
        };
        let (Some(actual), Some(calibrated)) = (coverage(background), coverage(reference)) else {
            return Self::default();
        };
        Self(std::array::from_fn(|i| {
            (100 * actual[i] / calibrated[i]) as u16
        }))
    }

    /// Shade already composed pigments, before the eye and fry layers.
    pub fn shade(self, rgb: [u8; 3]) -> [u8; 3] {
        if self == Self::default() {
            return rgb;
        }
        let [m, g, e, x] = self.0;
        let scale = |coverage, pigment| i32::from(coverage) * i32::from(pigment) / 100;
        // Decompose the distance from white into shadow and subtractive tint.
        // Red absorbs both green and blue. Yellow absorbs the remaining blue.
        // Blue-green absorbs red and any remaining green.
        let light = rgb[0].max(rgb[1]).max(rgb[2]);
        let [cyan, green, blue] = rgb.map(|channel| light - channel);
        let red = green.min(blue);
        let light = 255 - scale(255 - light, m);
        let warm = scale(red, e);
        [
            light - scale(cyan, g),
            light - warm - scale(green - red, g),
            light - warm - scale(blue - red, x),
        ]
        .map(|channel| channel.clamp(0, 255) as u8)
    }
}

/// Adult colour and geometry used by the renderer and specimen comparisons.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct Appearance {
    /// Values above the legacy eight-bit range, indexed by VisualMeasure.
    pub extended_dimensions: [u16; VisualMeasure::ALL.len()],
    pub fin_contours: [Option<FinContour>; 5],
    pub fin_rays: [rays::Fan; 5],
    pub fin_ray_bends: [bends::Bends; 5],
    pub body_contour: Option<body::BodyContour>,
    pub spots: [Option<DecorativeSpot>; 6],
    pub head_length_pct: u8,
    pub head_depth_pct: u8,
    pub head_width_pct: u8,
    pub body_width_pct: u8,
    pub peduncle_pct: u8,
    pub anal_spread_pct: u8,
    pub pectoral_spread_pct: u8,
    pub pelvic_spread_pct: u8,
    pub anal_scale_pct: u8,
    pub pectoral_scale_pct: u8,
    pub pelvic_scale_pct: u8,
    pub fin_folds: FinFolds,
    pub grass: Option<GrassColour>,
    pub body: [u8; 3],
    pub head_color: Option<[u8; 3]>,
    pub body_accent: Option<[u8; 3]>,
    pub half_black_strength: u8,
    pub cover_pigments: CoverPigments,
    pub line_pigments: LinePigments,
    pub caudal_cobra_strength: u8,
    pub albino_caudal_print: Option<(u32, [u8; 3], u8)>,
    pub silverado_red: bool,
    pub fin: [u8; 3],
    pub tail_color: Option<[u8; 3]>,
    pub fin_accent: Option<[u8; 3]>,
    pub dorsal: Option<[u8; 3]>,
    pub anal_color: Option<[u8; 3]>,
    pub pelvic_color: Option<[u8; 3]>,
    pub dorsal_tint: i8,
    pub flank_spot: Option<FlankSpot>,
    pub pectoral: Option<[u8; 3]>,
    /// Length and vertical drop of the free lower rays, as percentages of standard length.
    pub lower_ribbon_pct: [u8; 2],
    /// Reduction of the broad dumbo ear on the observed gold stock (0, 1 or 2 copies).
    pub narrow_dumbo_copies: u8,
    pub ornaments: u32,
    /// The geometry represents an exhibit prepared to the selected show standard.
    pub show_reference: bool,
    pub tail_form: TailForm,
    pub dorsal_form: DorsalForm,
    pub tail_length: u8,
    /// Change to the adult tail length in percentage points of body length.
    pub tail_length_delta: i16,
    pub tail_angle: u8,
    pub tail_edge: i8,
    pub tail_quality: u8,
    pub tail_notch: Option<TailNotch>,
    pub blond: bool,
    pub body_length_mm: u8,
    pub body_depth_pct: u8,
    pub dorsal_height_pct: u8,
    pub dorsal_length_pct: u8,
}

impl Appearance {
    pub(crate) fn as_show_reference(
        mut self,
        form: TailForm,
        sex: Sex,
        keep_larger_measures: bool,
    ) -> Self {
        use TailForm::*;
        let (length, opening, edge) = form.reference();
        self.show_reference = true;
        self.tail_form = form;
        self.tail_length = if keep_larger_measures && matches!(form, Fan | Skirt) {
            length.max(self.tail_length)
        } else {
            length
        };
        self.tail_angle = if keep_larger_measures && matches!(form, Fan | Triangle) {
            opening.max(self.tail_angle)
        } else {
            opening
        };
        self.tail_edge = edge;
        self.tail_quality = 100;
        let reach = if form == Round {
            0
        } else {
            ((u16::from(self.tail_length) + 1) / 3) as u8
        };
        if self.dorsal_form == DorsalForm::Natural {
            self.dorsal_length_pct = 56 + reach;
            // Legacy exhibit fish use a dorsal proportion keyed to the selected standard.
            self.dorsal_height_pct = match form {
                Round | Spade | Skirt => 12,
                Needle | LowerSword | UpperSword | DoubleSword => 10,
                Spear | AcuteFan => 13,
                Lyre => 14,
                Flag => 11,
                Triangle => 18,
                Fan => 20,
            };
        }
        if sex == Sex::Sire {
            self.body_length_mm = form.show_body_mm();
        }
        self
    }

    pub fn dorsal_pigment(self) -> Option<[u8; 3]> {
        if self.dorsal_tint == 0 {
            return self.dorsal;
        }
        let base = self.dorsal.unwrap_or(self.fin);
        let target = if self.dorsal_tint > 0 {
            [248, 156, 91]
        } else {
            [92, 161, 250]
        };
        let strength = u16::from(self.dorsal_tint.unsigned_abs().min(100));
        Some(std::array::from_fn(|i| {
            ((u16::from(base[i]) * (100 - strength) + target[i] * strength + 50) / 100) as u8
        }))
    }

    fn has_visible_dorsal_tint(self) -> bool {
        self.dorsal_tint != 0 && self.dorsal_pigment() != Some(self.dorsal.unwrap_or(self.fin))
    }

    pub fn has_visible_variation(self) -> bool {
        self.tail_length_delta != 0
            || self.has_visible_dorsal_tint()
            || self.tail_notch.is_some()
            || self.flank_spot.is_some()
    }

    pub fn inherited_variation_labels(self) -> Vec<String> {
        let mut labels = Vec::new();
        let delta = self.tail_length_delta;
        if delta != 0 {
            labels.push(guppy_garden::localized_format!(
                "Длина хвоста {delta:+} п. п.",
                "Tail length {delta:+} pp"
            ));
        }
        if self.has_visible_dorsal_tint() {
            let label = if self.dorsal_tint > 0 {
                pick("Оттенок спинного плавника теплее", "Warmer dorsal fin tint")
            } else {
                pick(
                    "Оттенок спинного плавника холоднее",
                    "Cooler dorsal fin tint",
                )
            };
            labels.push(label.to_owned());
        }
        if let Some(notch) = self.tail_notch {
            let label = if notch.ray < 0 {
                pick("Верхняя выемка на хвосте", "Upper tail notch")
            } else {
                pick("Нижняя выемка на хвосте", "Lower tail notch")
            };
            labels.push(label.to_owned());
        }
        if let Some(spot) = self.flank_spot {
            let position = match spot.center[0] {
                ..=39 => pick("ближе к хвосту", "near the tail"),
                60.. => pick("ближе к голове", "near the head"),
                _ => pick("посередине корпуса", "mid-body"),
            };
            let colour = colour_word(spot.rgb);
            labels.push(guppy_garden::localized_format!(
                "Пятно на боку {position} ({colour} цвет)",
                "Flank spot {position} ({colour})"
            ));
        }
        labels
    }

    /// Representative swatch for the adult body.
    pub fn visible_body_colour(self) -> [u8; 3] {
        self.cover_pigments.shade(self.body)
    }

    /// Representative swatch for the adult tail.
    pub fn visible_tail_colour(self) -> [u8; 3] {
        self.cover_pigments.shade(self.fin)
    }

    pub fn body_colour_label(self) -> &'static str {
        colour_word(self.visible_body_colour())
    }

    fn grass_fin_label(self) -> Option<&'static str> {
        self.grass
            .filter(|_| {
                self.ornaments & ALBINO == 0 && self.cover_pigments == CoverPigments::default()
            })
            .map(GrassColour::fin_label)
    }

    pub fn tail_colour_label(self) -> &'static str {
        self.grass_fin_label()
            .unwrap_or_else(|| colour_word(self.visible_tail_colour()))
    }

    pub fn description(self) -> String {
        let markings: Vec<_> = [
            (PEARL, tr("перламутр")),
            (CARPET, tr("ковровый рисунок")),
            (VAR, tr("пёстрый хвост Var")),
            (MACULATUS, tr("чёрное пятно на спинном плавнике")),
            (MALINKA, tr("малиновые точки на хвосте")),
            (HALF_BLACK, tr("тёмная задняя половина корпуса")),
            (
                SADDLEBACK_BAND,
                crate::localization::pick("седловидная полоса", "saddleback band"),
            ),
            (
                BLUE_CAP,
                crate::localization::pick("синий отлив Blue Cap", "Blue Cap sheen"),
            ),
            (GOLD_PEDUNCLE, tr("жёлтая зона у основания хвоста")),
            (STREAKS, tr("штрихи на хвосте")),
            (FINE_LACE, tr("мелкое кружево на боку и плавниках")),
            (FIN_SPOTS, tr("пятнистые плавники")),
            (BOLD_RAYS, tr("полосы вдоль лучей плавников")),
            (DARK_RIM, tr("тёмная кайма плавников")),
            (COBRA, tr("сетчатый рисунок кобры")),
            (SHEER_FINS, tr("полупрозрачные плавники")),
            (KOI_CAP, tr("красная отметина кои на голове")),
            (ENDLER_PATCHES, tr("цветные пятна Эндлера")),
            (
                SHEER_BODY,
                crate::localization::pick("полупрозрачный корпус", "translucent body"),
            ),
            (
                RED_FLANK,
                crate::localization::pick("красная полоса на боку", "red flank stripe"),
            ),
            (ALBINO, tr("красные глаза альбиноса")),
            (LUTINO, tr("винно-красные глаза лютино")),
            (DUMBO, tr("крупные грудные плавники Дамбо")),
            (
                RIBBON,
                crate::localization::pick("ленточные нижние плавники", "ribbon-like lower fins"),
            ),
            (
                SPARSE_TAIL_SPOTS,
                crate::localization::pick(
                    "редкие тёмные пятна на хвосте",
                    "scattered dark tail spots",
                ),
            ),
            (
                CROWNTAIL,
                crate::localization::pick(
                    "корона из удлинённых лучей хвоста",
                    "crown of extended caudal rays",
                ),
            ),
            (
                SWALLOW,
                crate::localization::pick("выступающие лучи хвоста", "extended caudal rays"),
            ),
            (MOSAIC, tr("крупная мозаика на плавниках")),
            (METAL_HEAD, tr("металлическая голова")),
            (TIGER_BANDS, tr("тигровые полосы")),
            (WILD_PATCHES, tr("цветные пятна дикого типа")),
            (GRASS_STIPPLE, tr("мелкий крап Grass на плавниках")),
        ]
        .into_iter()
        .filter_map(|(bit, label)| (self.ornaments & bit != 0).then_some(label))
        .collect();
        let edge = match self.tail_edge {
            -1 => tr("вогнутая"),
            1 => tr("выпуклая"),
            _ => tr("прямая"),
        };
        let mut description = guppy_garden::localized_format!(
            "{} корпус, {} хвост. {} · {}% длины корпуса · {}° · {} кромка · прочность {}/100",
            "{} body, {} tail. {} · {}% of body length · {}° · {} edge · strength {}/100",
            self.body_colour_label(),
            self.tail_colour_label(),
            if self.fin_contours[4].is_some() {
                pick("Свободный контур", "Custom contour")
            } else {
                self.tail_form.label()
            },
            self.dimension(VisualMeasure::TailLength),
            self.tail_angle,
            edge,
            self.tail_quality,
        );
        let visible_colour_word = |rgb| colour_word(self.cover_pigments.shade(rgb));
        if let Some(head) = self.head_color {
            description.push_str(tr(". Голова — "));
            description.push_str(visible_colour_word(head));
        }
        if !markings.is_empty() {
            description.push_str(". ");
            description.push_str(&markings.join(", "));
        }
        if self.silverado_red {
            description.push_str(crate::localization::pick(
                ". Серебристый отлив Сильверадо",
                ". Silverado sheen",
            ));
        }
        if let Some(accent) = self.fin_accent {
            description.push_str(tr(". Дополнительный цвет хвоста — "));
            description.push_str(visible_colour_word(accent));
        }
        if let Some(accent) = self.body_accent {
            description.push_str(tr(". Отлив на боку — "));
            description.push_str(visible_colour_word(accent));
        }
        let dorsal = self.dorsal_pigment().unwrap_or(self.fin);
        let label = self
            .grass_fin_label()
            .filter(|_| self.dorsal_tint == 0)
            .unwrap_or_else(|| visible_colour_word(dorsal));
        description.push_str(tr(". Спинной плавник — "));
        description.push_str(label);
        if self.fin_contours[3].is_some() {
            description.push_str(pick(" · свободный контур", " · custom contour"));
        } else if self.dorsal_form != DorsalForm::Natural {
            description.push_str(tr(" · форма: "));
            description.push_str(self.dorsal_form.label());
        }
        for (i, (region, color)) in [
            (tr(". Анальный плавник — "), self.anal_color),
            (tr(". Грудные плавники — "), self.pectoral),
            (tr(". Брюшные плавники — "), self.pelvic_color),
        ].into_iter().enumerate() {
            if let Some(color) = color {
                description.push_str(region);
                description.push_str(visible_colour_word(color));
            }
            if self.fin_contours[i].is_some() {
                description.push_str(if color.is_some() { " · " } else { region });
                description.push_str(pick("свободный контур", "custom contour"));
            }
        }
        description
    }
}

fn colour_word(rgb: [u8; 3]) -> &'static str {
    const SWATCHES: [([u8; 3], &str); 19] = [
        ([29, 32, 41], "чёрный"),
        ([72, 76, 81], "графитовый"),
        ([116, 132, 125], "серый"),
        ([147, 151, 149], "серый"),
        ([184, 197, 199], "серебристый"),
        ([226, 231, 220], "жемчужно-белый"),
        ([194, 198, 104], "лимонный"),
        ([199, 154, 72], "золотистый"),
        ([208, 139, 108], "коралловый"),
        ([238, 174, 172], "розовый"),
        ([191, 83, 66], "красный"),
        ([239, 119, 43], "оранжевый"),
        ([136, 151, 84], "оливковый"),
        ([73, 161, 121], "зелёный"),
        ([75, 167, 169], "бирюзовый"),
        ([43, 81, 151], "синий"),
        ([101, 151, 192], "голубой"),
        ([197, 190, 149], "песочный"),
        ([140, 121, 148], "лиловый"),
    ];
    tr(SWATCHES
        .iter()
        .min_by_key(|(sample, _)| {
            (0..3)
                .map(|i| (i32::from(sample[i]) - i32::from(rgb[i])).pow(2))
                .sum::<i32>()
        })
        .expect("the colour vocabulary is nonempty")
        .1)
}

const MOTIFS: [u32; 5] = [PEARL, CARPET, HALF_BLACK, GOLD_PEDUNCLE, STREAKS];
const PEARL_LEMON_BODY: [u8; 3] = [206, 205, 108];
const PEARL_LEMON_FIN: [u8; 3] = [195, 198, 104];
const PEARL_GOLD_BODY: [u8; 3] = [198, 150, 63];
const PEARL_GOLD_FIN: [u8; 3] = [188, 141, 61];
const MOSCOW_BLACK_BODY: [u8; 3] = [36, 41, 48];
const MOSCOW_BLACK_FIN: [u8; 3] = [25, 29, 40];
const BACKGROUND_FIN: [u8; 3] = [150, 171, 165];
// This swatch is also present on inherited copies in existing family saves.
pub(super) const BERLIN_BODY: [u8; 3] = [211, 64, 31];
const TANGERINE_BODY: [u8; 3] = [232, 213, 187];
const VARIEGATED_BODY: [u8; 3] = [112, 153, 119];
const VARIEGATED_CAUDAL: [u8; 3] = [149, 165, 94];
pub(super) const GRASS_CAUDAL: [u8; 3] = [190, 108, 87];
pub(super) const RED_COBRA_CAUDAL: [u8; 3] = [243, 70, 39];
const RED_COBRA_BODY: [u8; 3] = [184, 157, 100];

fn body_pigment(copy: Option<[u8; 3]>, background: [u8; 3]) -> [u8; 3] {
    match copy {
        Some(TANGERINE_BODY) => [237, 137, 43],
        Some(VARIEGATED_BODY) => [123, 151, 155],
        Some(regional::WORKSHOP_SADDLEBACK_BODY) => [229, 188, 81],
        _ => copy.unwrap_or(background),
    }
}

fn albino_caudal_print(copies: Pair<[u8; 3]>, sex: Sex, marks: u32) -> Option<(u32, [u8; 3], u8)> {
    if sex != Sex::Sire || marks & ALBINO == 0 {
        return None;
    }
    let left = regional::albino_caudal_print(copies.0);
    let right = regional::albino_caudal_print(copies.1);
    match (left, right) {
        (Some((a, ink_a)), Some((b, ink_b))) => {
            // Different motifs each have one contributing copy.
            Some((
                a | b,
                mean_rgb(ink_a, ink_b),
                if a == b { 255 } else { 128 },
            ))
        }
        (Some((mark, ink)), None) | (None, Some((mark, ink))) => Some((mark, ink, 128)),
        (None, None) => None,
    }
}
const FIN_MOTIFS: [u32; 4] = [FINE_LACE, FIN_SPOTS, BOLD_RAYS, DARK_RIM];
const VIDEO_MOTIFS: [u32; 2] = [COBRA, SHEER_FINS];
const POPULAR_MOTIFS: [u32; 2] = [KOI_CAP, ENDLER_PATCHES];
const FIN_EXTENSIONS: [u32; 2] = [RIBBON, SWALLOW];
const SURFACE_PATTERNS: [u32; 3] = [SHEER_BODY, RED_FLANK, GRASS_STIPPLE];
const REGIONAL_MOTIFS: [u32; 5] = [DUMBO, MOSAIC, METAL_HEAD, TIGER_BANDS, WILD_PATCHES];

fn empty_markings<const N: usize>() -> [Locus; N] {
    [Locus(0, 0); N]
}

fn empty_regional_markings() -> [Locus; 5] {
    [Locus(0, 0); 5]
}

fn no_markings<const N: usize>(markings: &[Locus; N]) -> bool {
    *markings == [Locus(0, 0); N]
}

fn cross_optional_markings<const N: usize>(
    dam: [Locus; N],
    sire: [Locus; N],
    rng: &mut impl Rng,
) -> [Locus; N] {
    std::array::from_fn(|i| pigment_cross(dam[i], sire[i], rng))
}

// These optional artistic traits use the same independent sampling as the
// original motifs. With neither dorsal copy specified the caudal dye is shared.
fn no_fin_accent() -> Pair<Option<[u8; 3]>> {
    Pair::same(None)
}

fn lacks_fin_accent(pair: &Pair<Option<[u8; 3]>>) -> bool {
    *pair == no_fin_accent()
}

// Represents the observed colour interaction for these two workshop stocks.
// It is a game model of their coat, separate from named biological loci.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
enum WorkshopCoat {
    IvoryMosaic,
    BlueMetal,
}

fn no_workshop_coat() -> Pair<Option<WorkshopCoat>> {
    Pair::same(None)
}

fn lacks_workshop_coat(pair: &Pair<Option<WorkshopCoat>>) -> bool {
    *pair == no_workshop_coat()
}

fn natural_dorsal_forms() -> Pair<DorsalForm> {
    Pair::same(DorsalForm::Natural)
}

fn is_natural_dorsal_forms(pair: &Pair<DorsalForm>) -> bool {
    *pair == natural_dorsal_forms()
}

fn no_explicit_tail_form() -> Pair<bool> {
    Pair::same(false)
}

fn is_no_explicit_tail_form(pair: &Pair<bool>) -> bool {
    *pair == no_explicit_tail_form()
}

fn cross_dorsal_forms(dam: Pair<DorsalForm>, sire: Pair<DorsalForm>, rng: &mut impl Rng) -> Pair<DorsalForm> {
    if is_natural_dorsal_forms(&dam) && is_natural_dorsal_forms(&sire) {
        natural_dorsal_forms()
    } else {
        dam.cross(sire, rng)
    }
}

fn cross_explicit_tail_form(dam: Pair<bool>, sire: Pair<bool>, rng: &mut impl Rng) -> Pair<bool> {
    if is_no_explicit_tail_form(&dam) && is_no_explicit_tail_form(&sire) {
        no_explicit_tail_form()
    } else {
        dam.cross(sire, rng)
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct FinDetails {
    markings: [Locus; 4],
    dorsal: Pair<Option<[u8; 3]>>,
    #[serde(default = "no_fin_accent", skip_serializing_if = "lacks_fin_accent")]
    caudal_accent: Pair<Option<[u8; 3]>>,
    #[serde(default = "empty_markings", skip_serializing_if = "no_markings")]
    video_markings: [Locus; 2],
    #[serde(default, skip_serializing_if = "RegionColors::is_plain")]
    region_colors: RegionColors,
}

impl Default for FinDetails {
    fn default() -> Self {
        Self {
            markings: [Locus(0, 0); 4],
            dorsal: Pair::same(None),
            caudal_accent: no_fin_accent(),
            video_markings: empty_markings(),
            region_colors: RegionColors::default(),
        }
    }
}

impl FinDetails {
    fn is_plain(&self) -> bool {
        *self == Self::default()
    }

    fn cross(self, sire: Self, rng: &mut impl Rng) -> Self {
        // A saved cross between the original lines keeps its sampling sequence.
        if self.is_plain() && sire.is_plain() {
            return self;
        }
        Self {
            markings: std::array::from_fn(|i| self.markings[i].cross(sire.markings[i], rng)),
            dorsal: self.dorsal.cross(sire.dorsal, rng),
            caudal_accent: if lacks_fin_accent(&self.caudal_accent)
                && lacks_fin_accent(&sire.caudal_accent)
            {
                no_fin_accent()
            } else {
                self.caudal_accent.cross(sire.caudal_accent, rng)
            },
            video_markings: cross_optional_markings(self.video_markings, sire.video_markings, rng),
            region_colors: self.region_colors.cross(sire.region_colors, rng),
        }
    }
}

/// Two inherited values per artistic dimension give the player stable material
/// to select from. Coat pattern, fin strength and shape in these named strains
/// have no measured segregation ratios in the reference photographs.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Selection {
    #[serde(
        default = "empty_contours",
        skip_serializing_if = "no_contours",
        serialize_with = "serialize_contours",
        deserialize_with = "deserialize_contours"
    )]
    fin_contours: ContourLoci,
    #[serde(default, skip_serializing_if = "RayLoci::is_empty")]
    fin_rays: RayLoci,
    #[serde(default, skip_serializing_if = "BendLoci::is_empty")]
    fin_ray_bends: BendLoci,
    #[serde(default = "body::empty", skip_serializing_if = "body::is_empty")]
    body_contour: body::BodyLocus,
    #[serde(default = "empty_spots", skip_serializing_if = "no_spots")]
    spots: SpotLoci,
    body: Pair<Option<[u8; 3]>>,
    fin: Pair<[u8; 3]>,
    contrast: Pair<u8>,
    markings: [Locus; 5],
    form: Pair<TailForm>,
    #[serde(default = "natural_dorsal_forms", skip_serializing_if = "is_natural_dorsal_forms")]
    dorsal_form: Pair<DorsalForm>,
    #[serde(default = "no_explicit_tail_form", skip_serializing_if = "is_no_explicit_tail_form")]
    explicit_tail_form: Pair<bool>,
    length: Pair<u8>,
    angle: Pair<u8>,
    edge: Pair<i8>,
    quality: Pair<u8>,
    #[serde(default, skip_serializing_if = "FinVariation::is_neutral")]
    fin_variation: FinVariation,
    #[serde(default, skip_serializing_if = "FinDetails::is_plain")]
    fin_details: FinDetails,
    #[serde(default = "empty_markings", skip_serializing_if = "no_markings")]
    popular_markings: [Locus; 2],
    #[serde(
        default = "empty_regional_markings",
        skip_serializing_if = "no_markings"
    )]
    regional_markings: [Locus; 5],
    #[serde(default = "empty_markings", skip_serializing_if = "no_markings")]
    extensions: [Locus; 2],
    #[serde(default = "empty_markings", skip_serializing_if = "no_markings")]
    surface_patterns: [Locus; 3],
    #[serde(default = "empty_markings", skip_serializing_if = "no_markings")]
    crown: [Locus; 1],
    #[serde(default = "empty_markings", skip_serializing_if = "no_markings")]
    tail_spots: [Locus; 1],
    #[serde(
        default = "no_workshop_coat",
        skip_serializing_if = "lacks_workshop_coat"
    )]
    workshop_coat: Pair<Option<WorkshopCoat>>,
}

impl Selection {
    pub(super) fn has_extended_contours(&self) -> bool {
        extended_contours(&self.fin_contours)
    }

    pub(super) fn has_fin_contours(&self) -> bool {
        !no_contours(&self.fin_contours)
    }

    pub(super) fn has_large_spots(&self) -> bool {
        self.spots.iter().any(|pair| [pair.0, pair.1].into_iter().flatten()
            .any(|spot| spot.radii.into_iter().any(|r| r > 60)))
    }

    pub(super) fn has_spots(&self) -> bool {
        !no_spots(&self.spots)
    }

    pub(super) fn tail_measure(self, angle: bool) -> [u8; 2] {
        let pair = if angle { self.angle } else { self.length };
        [pair.0, pair.1]
    }
    pub(super) fn set_tail_measure(&mut self, angle: bool, value: u8) {
        if angle {
            self.angle = Pair::same(value);
        } else {
            self.length = Pair::same(value);
        }
    }
    pub(super) fn vary_fins(&mut self, rng: &mut impl Rng) -> FinCopyChange {
        self.fin_variation.change(rng)
    }

    pub(super) fn restore_birth_copy(&mut self, change: FinCopyChange) -> bool {
        self.fin_variation.restore_birth_copy(change)
    }

    pub(super) fn variation_copies(&self, locus: BirthVariation) -> [i8; 2] {
        self.fin_variation.copies(locus)
    }

    pub(super) fn exchange_version(self) -> u8 {
        if self.fin_variation.has_pattern() {
            3
        } else if self.fin_variation.is_neutral() {
            1
        } else {
            2
        }
    }

    pub(super) fn has_free_dorsal(self) -> bool {
        matches!(self.dorsal_form.0, DorsalForm::Free { .. })
            || matches!(self.dorsal_form.1, DorsalForm::Free { .. })
    }

    pub(super) fn requires_editor_exchange(self) -> bool {
        !is_natural_dorsal_forms(&self.dorsal_form)
            || !is_no_explicit_tail_form(&self.explicit_tail_form)
            || !self.fin_details.region_colors.is_plain()
    }

    pub(super) fn has_same_markers(self, reference: Self) -> bool {
        let [sheer, red_flank, grass] = self.surface_patterns;
        let [reference_sheer, reference_red_flank, reference_grass] = reference.surface_patterns;
        // A stock newly described as translucent can already exist in a save.
        // Accept its original genotype so every recorded cross stays valid.
        let compatible_sheer =
            sheer == reference_sheer || (sheer == Locus(0, 0) && reference_sheer == Locus(1, 1));
        self.markings == reference.markings
            && self.fin_details.markings == reference.fin_details.markings
            && self.fin_details.video_markings == reference.fin_details.video_markings
            && self.popular_markings == reference.popular_markings
            && self.regional_markings == reference.regional_markings
            && self.crown == reference.crown
            && self.tail_spots == reference.tail_spots
            && self.extensions == reference.extensions
            && compatible_sheer
            && red_flank == reference_red_flank
            && grass == reference_grass
            && self.workshop_coat == reference.workshop_coat
            && self.fin_variation == reference.fin_variation
            && self.fin_contours == reference.fin_contours
            && self.fin_rays == reference.fin_rays
            && self.fin_ray_bends == reference.fin_ray_bends
            && self.body_contour == reference.body_contour
            && self.spots == reference.spots
            && self.dorsal_form == reference.dorsal_form
            && self.explicit_tail_form == reference.explicit_tail_form
            && self.fin_details.region_colors == reference.fin_details.region_colors
    }

    pub(super) fn founder(strain: Strain, sex: Sex) -> Self {
        use Strain::*;
        use TailForm::*;
        if let Some(profile) = regional::profile(strain) {
            let [body, fin, dorsal] = profile.colours;
            let [length, angle] = profile.tail;
            let fixed_marking = |bit| {
                let copy = u8::from(profile.ornaments & bit != 0);
                Locus(copy, copy)
            };
            return Self {
                body: Pair::same(Some(body)),
                fin: Pair::same(fin),
                length: Pair(length - 5, length + 5),
                angle: Pair(angle - 5, angle + 5),
                edge: Pair::same(if strain == ViennaEmerald {
                    -1
                } else {
                    profile.form.reference().2
                }),
                markings: MOTIFS.map(fixed_marking),
                fin_details: FinDetails {
                    markings: FIN_MOTIFS.map(fixed_marking),
                    dorsal: Pair::same(Some(dorsal)),
                    caudal_accent: Pair::same(match strain {
                        Zeke(line) => line.caudal_accent(),
                        AlbinoGoldRibbon => Some([199, 222, 238]),
                        PandaWhiteFront => Some([235, 231, 208]),
                        ViennaEmerald => Some([242, 160, 59]),
                        RainbowFan => Some([222, 145, 84]),
                        FlameCobra => Some([219, 80, 45]),
                        _ => None,
                    }),
                    video_markings: VIDEO_MOTIFS.map(fixed_marking),
                    region_colors: RegionColors::default(),
                },
                popular_markings: POPULAR_MOTIFS.map(fixed_marking),
                regional_markings: REGIONAL_MOTIFS.map(fixed_marking),
                crown: [fixed_marking(CROWNTAIL)],
                tail_spots: [fixed_marking(SPARSE_TAIL_SPOTS)],
                extensions: FIN_EXTENSIONS.map(fixed_marking),
                surface_patterns: SURFACE_PATTERNS.map(fixed_marking),
                workshop_coat: Pair::same(match strain {
                    WorkshopIvoryPurpleMosaic => Some(WorkshopCoat::IvoryMosaic),
                    WorkshopBlueMetalSnakeskin => Some(WorkshopCoat::BlueMetal),
                    _ => None,
                }),
                ..Self::reference(profile.form)
            };
        }
        let (body, fin, form, motifs) = match strain {
            MoscowBlue => (Some([59, 102, 146]), [35, 62, 111], Fan, 0),
            YellowPearl => (
                Some([213, 211, 186]),
                [228, 211, 104],
                Fan,
                PEARL | GOLD_PEDUNCLE,
            ),
            Marlboro => (Some([185, 194, 181]), [199, 81, 56], Triangle, 0),
            Flamenco => (Some([204, 134, 98]), [228, 128, 52], Triangle, STREAKS),
            GreenDelta => (Some([85, 153, 114]), [55, 157, 107], Triangle, 0),
            BlueTopaz => (Some([79, 161, 193]), [53, 147, 199], Fan, 0),
            BluePlatinum => (Some([168, 198, 212]), [143, 188, 219], Triangle, 0),
            Carpet | CarpetFixed => (Some([143, 143, 108]), [159, 123, 63], AcuteFan, CARPET),
            BroadFan => (Some([134, 151, 163]), [115, 142, 179], Fan, 0),
            PearlLemon => (Some(PEARL_LEMON_BODY), PEARL_LEMON_FIN, Fan, PEARL),
            PearlGold => (Some(PEARL_GOLD_BODY), PEARL_GOLD_FIN, Fan, PEARL),
            PearlGrey => (Some([121, 130, 129]), [113, 126, 133], Fan, PEARL),
            MoscowBlack => (Some(MOSCOW_BLACK_BODY), MOSCOW_BLACK_FIN, Fan, 0),
            HalfBlackWhite => (
                Some(atlas::WHITE_BODY),
                atlas::WHITE_FIN,
                Triangle,
                HALF_BLACK,
            ),
            Wild | Blond | Maculatus => (Some([133, 147, 123]), [134, 143, 110], Round, 0),
            Variegated => (Some(VARIEGATED_BODY), VARIEGATED_CAUDAL, Triangle, 0),
            Malinka | MoscowVeil => (Some([119, 145, 161]), [46, 53, 61], Skirt, 0),
            SilverA | SilverB | BackgroundGrey | BackgroundClear => {
                (None, BACKGROUND_FIN, Round, 0)
            }
            // Visible palettes and fin profiles from the two guppy videos.
            // These founders carry no assigned M/G/E/X or sex-linked markings.
            CobaltSail => (
                Some([181, 195, 211]),
                [97, 153, 223],
                Fan,
                FINE_LACE | DARK_RIM,
            ),
            ShortfinTangerine => (Some(TANGERINE_BODY), [240, 110, 34], Round, 0),
            GoldenLace => (
                Some([210, 185, 102]),
                [226, 193, 94],
                Fan,
                PEARL | BOLD_RAYS | SHEER_BODY,
            ),
            OrangeSnakeskin => (Some([205, 133, 77]), [240, 121, 63], Fan, COBRA | FIN_SPOTS),
            IridescentBlue => (
                Some([75, 107, 146]),
                [113, 139, 185],
                Fan,
                FINE_LACE | BOLD_RAYS,
            ),
            ScarletFan => (Some([194, 201, 206]), [218, 66, 40], Fan, HALF_BLACK),
            SpottedTurquoise => (
                Some([108, 149, 170]),
                [160, 219, 202],
                Fan,
                FIN_SPOTS | DARK_RIM,
            ),
            AmberDorsalZebra => (Some([135, 173, 185]), [211, 225, 212], Fan, BOLD_RAYS),
            RedBlond => (Some([251, 146, 65]), [255, 29, 5], Fan, 0),
            GreenCobra => (Some([112, 189, 146]), [229, 226, 34], Triangle, COBRA),
            BlueSapphire => (Some([107, 157, 211]), [72, 102, 212], Triangle, DARK_RIM),
            BlueScissortail => (Some([114, 187, 200]), [102, 192, 252], DoubleSword, 0),
            SnowWhite => (Some([248, 252, 255]), [252, 253, 255], Fan, 0),
            Black => (Some([75, 82, 96]), [19, 23, 38], Fan, HALF_BLACK),
            WhiteGhost => (Some([234, 211, 196]), [217, 223, 208], Round, SHEER_FINS),
            RedCoral => (Some([142, 211, 221]), [255, 78, 38], Round, 0),
            Endler => (
                Some([101, 161, 150]),
                [164, 198, 189],
                DoubleSword,
                ENDLER_PATCHES | SHEER_FINS,
            ),
            TuxedoKoi => (
                Some([183, 198, 204]),
                [253, 72, 20],
                Fan,
                HALF_BLACK | KOI_CAP,
            ),
            BlueCobra => (Some([111, 163, 192]), [89, 143, 232], Triangle, COBRA),
            Carnation => (
                Some([91, 142, 201]),
                [250, 104, 40],
                Fan,
                HALF_BLACK | CARPET | BOLD_RAYS,
            ),
            RedCobra => (Some(RED_COBRA_BODY), RED_COBRA_CAUDAL, Triangle, COBRA),
            GoldenCobra => (Some([227, 189, 90]), [251, 191, 48], Triangle, COBRA),
            Albino => (Some([243, 227, 214]), [236, 223, 224], Round, 0),
            BlueGrass | RedGrass | SmoothBlue => (Some([145, 152, 149]), GRASS_CAUDAL, Triangle, 0),
            _ => unreachable!("regional profile handled above"),
        };
        let (length, angle, edge) = form.reference();
        let fixed_marking = |bit| {
            let allele = u8::from(motifs & bit != 0);
            Locus(allele, allele)
        };
        let mut traits = Self {
            fin_contours: empty_contours(),
            fin_rays: RayLoci::default(),
            fin_ray_bends: BendLoci::default(),
            body_contour: body::empty(),
            spots: empty_spots(),
            body: Pair::same(body),
            fin: Pair::same(fin),
            contrast: Pair(82, 100),
            markings: MOTIFS.map(fixed_marking),
            form: Pair::same(form),
            dorsal_form: natural_dorsal_forms(),
            explicit_tail_form: no_explicit_tail_form(),
            length: Pair::same(length),
            angle: Pair::same(angle),
            edge: Pair::same(edge),
            quality: Pair(72, 88),
            fin_variation: FinVariation::default(),
            fin_details: FinDetails {
                markings: FIN_MOTIFS.map(fixed_marking),
                caudal_accent: no_fin_accent(),
                dorsal: Pair::same(match strain {
                    SpottedTurquoise => Some([225, 220, 177]),
                    GoldenLace => Some([221, 204, 134]),
                    OrangeSnakeskin => Some([229, 109, 57]),
                    IridescentBlue => Some([109, 129, 179]),
                    AmberDorsalZebra => Some([217, 148, 72]),
                    RedBlond => Some([254, 55, 14]),
                    GreenCobra => Some([211, 213, 57]),
                    BlueSapphire => Some([107, 130, 208]),
                    BlueScissortail => Some([151, 218, 243]),
                    WhiteGhost => Some([221, 220, 201]),
                    RedCoral => Some([253, 124, 70]),
                    TuxedoKoi => Some([54, 89, 183]),
                    BlueCobra => Some([93, 165, 232]),
                    Carnation => Some([246, 86, 43]),
                    Albino => Some([240, 230, 230]),
                    _ => None,
                }),
                video_markings: VIDEO_MOTIFS.map(fixed_marking),
                region_colors: RegionColors::default(),
            },
            popular_markings: POPULAR_MOTIFS.map(fixed_marking),
            regional_markings: empty_regional_markings(),
            crown: empty_markings(),
            tail_spots: empty_markings(),
            extensions: empty_markings(),
            surface_patterns: SURFACE_PATTERNS.map(fixed_marking),
            workshop_coat: no_workshop_coat(),
        };
        match strain {
            // Photo 1 identifies the female in the lower part of the group. The
            // yellow males on photo 2 have a short caudal and a pale anterior flank.
            // These ranges describe our visual reconstruction, not class standards.
            MoscowBlue => {
                traits.length = Pair(48, 56);
                traits.angle = Pair(79, 85);
            }
            YellowPearl => {
                traits.length = Pair(33, 43);
                traits.angle = Pair(71, 81);
            }
            PearlLemon | PearlGold | PearlGrey => {
                // Zaytsev, photos 22–24: a short caudal in each of the three males.
                traits.length = Pair(33, 41);
                traits.angle = Pair(66, 80);
            }
            Carpet => {
                traits.markings[1] = Locus(1, 0);
                traits.angle = Pair(49, 92);
                traits.length = Pair(40, 83);
                traits.quality = Pair(22, 88);
                traits.form = Pair(AcuteFan, Fan);
            }
            CarpetFixed => {
                traits.angle = Pair(24, 31);
                traits.length = Pair(31, 42);
                traits.quality = Pair(12, 21);
            }
            BroadFan => {
                traits.angle = Pair(92, 105);
                traits.length = Pair(83, 95);
                traits.quality = Pair(83, 95);
            }
            // Young described elongated outer rays in one branch. The two
            // starting lines supply alternate silhouettes for selection in F2.
            BlueTopaz => {
                traits.form = Pair(Fan, DoubleSword);
            }
            CobaltSail => {
                traits.length = Pair(54, 66);
                traits.angle = Pair(99, 109);
            }
            ShortfinTangerine => {
                traits.length = Pair(30, 42);
                traits.angle = Pair(68, 80);
            }
            GoldenLace | OrangeSnakeskin | IridescentBlue => {
                traits.length = Pair(55, 71);
                traits.angle = Pair(70, 84);
            }
            ScarletFan => {
                traits.length = Pair(63, 77);
                traits.angle = Pair(91, 101);
            }
            SpottedTurquoise => {
                traits.length = Pair(55, 69);
                traits.angle = Pair(91, 105);
            }
            AmberDorsalZebra => {
                traits.length = Pair(53, 65);
                traits.angle = Pair(86, 98);
                traits.edge = Pair::same(0);
            }
            RedBlond => {
                traits.length = Pair(43, 53);
                traits.angle = Pair(76, 88);
            }
            GreenCobra => {
                traits.length = Pair(46, 58);
                traits.angle = Pair(69, 80);
            }
            BlueSapphire => {
                traits.length = Pair(51, 63);
                traits.angle = Pair(70, 84);
            }
            BlueScissortail => {
                traits.length = Pair(75, 91);
                traits.angle = Pair(32, 42);
            }
            SnowWhite => {
                traits.length = Pair(50, 60);
                traits.angle = Pair(81, 94);
            }
            Black => {
                traits.length = Pair(48, 62);
                traits.angle = Pair(72, 84);
            }
            WhiteGhost => {
                traits.length = Pair(27, 37);
                traits.angle = Pair(49, 63);
            }
            RedCoral => {
                traits.length = Pair(35, 47);
                traits.angle = Pair(62, 76);
            }
            Endler => {
                traits.length = Pair(41, 55);
                traits.angle = Pair(32, 40);
            }
            TuxedoKoi => {
                traits.length = Pair(44, 55);
                traits.angle = Pair(72, 86);
            }
            BlueCobra | RedCobra => {
                traits.length = Pair(53, 65);
                traits.angle = Pair(76, 88);
            }
            Carnation => {
                traits.length = Pair(58, 70);
                traits.angle = Pair(89, 102);
            }
            GoldenCobra => {
                traits.length = Pair(40, 52);
                traits.angle = Pair(68, 82);
            }
            Albino => {
                traits.length = Pair(42, 54);
                traits.angle = Pair(59, 71);
            }
            BlueGrass | RedGrass | SmoothBlue => {
                (traits.length, traits.angle) = match sex {
                    // Founders follow the proportions visible in the reference.
                    Sex::Dam => (Pair(44, 56), Pair(56, 70)),
                    Sex::Sire => (Pair(55, 71), Pair(77, 99)),
                };
                traits.quality = Pair(63, 88);
            }
            _ => {}
        }
        traits
    }

    pub(super) fn rose_half_black_strength(self, sex: Sex, dose: u8) -> u8 {
        let rose_body = Some(regional::WORKSHOP_RED_ROSE_BODY);
        let copies = u8::from(self.body.0 == rose_body) + u8::from(self.body.1 == rose_body);
        match sex {
            Sex::Dam => 60 + 25 * dose + 18 * copies,
            Sex::Sire => 135 + 55 * copies,
        }
    }

    pub(super) fn reference(form: TailForm) -> Self {
        let mut traits = Self::founder(Strain::Wild, Sex::Sire);
        let (length, angle, edge) = form.reference();
        traits.form = Pair::same(form);
        traits.length = Pair::same(length);
        traits.angle = Pair::same(angle);
        traits.edge = Pair::same(edge);
        traits
    }

    pub(super) fn cross(self, sire: Self, rng: &mut impl Rng) -> Self {
        let mut fin_rays = RayLoci::default();
        let mut fin_ray_bends = BendLoci::default();
        Self {
            body: self.body.cross(sire.body, rng),
            fin: self.fin.cross(sire.fin, rng),
            contrast: self.contrast.cross(sire.contrast, rng),
            markings: std::array::from_fn(|i| self.markings[i].cross(sire.markings[i], rng)),
            form: self.form.cross(sire.form, rng),
            dorsal_form: cross_dorsal_forms(self.dorsal_form, sire.dorsal_form, rng),
            explicit_tail_form: cross_explicit_tail_form(self.explicit_tail_form, sire.explicit_tail_form, rng),
            length: self.length.cross(sire.length, rng),
            angle: self.angle.cross(sire.angle, rng),
            edge: self.edge.cross(sire.edge, rng),
            quality: self.quality.cross(sire.quality, rng),
            fin_details: self.fin_details.cross(sire.fin_details, rng),
            popular_markings: cross_optional_markings(
                self.popular_markings,
                sire.popular_markings,
                rng,
            ),
            crown: cross_optional_markings(self.crown, sire.crown, rng),
            tail_spots: cross_optional_markings(self.tail_spots, sire.tail_spots, rng),
            extensions: cross_optional_markings(self.extensions, sire.extensions, rng),
            surface_patterns: cross_optional_markings(
                self.surface_patterns,
                sire.surface_patterns,
                rng,
            ),
            regional_markings: cross_optional_markings(
                self.regional_markings,
                sire.regional_markings,
                rng,
            ),
            workshop_coat: if lacks_workshop_coat(&self.workshop_coat)
                && lacks_workshop_coat(&sire.workshop_coat)
            {
                no_workshop_coat()
            } else {
                self.workshop_coat.cross(sire.workshop_coat, rng)
            },
            fin_variation: self.fin_variation.cross(sire.fin_variation, rng),
            fin_contours: std::array::from_fn(|i| {
                let (a, b) = (self.fin_copies(i), sire.fin_copies(i));
                let Pair((dam, left, bend_left), (father, right, bend_right)) = if a.0 == a.1 && b.0 == b.1 {
                    Pair(a.0, b.0)
                } else {
                    a.cross(b, rng)
                };
                fin_rays.0[i] = Pair(*left, *right);
                fin_ray_bends.0[i] = Pair(*bend_left, *bend_right);
                Pair(*dam, *father)
            }),
            fin_rays,
            fin_ray_bends,
            body_contour: if self.body_contour.0 == self.body_contour.1
                && sire.body_contour.0 == sire.body_contour.1
            {
                Pair(self.body_contour.0, sire.body_contour.0)
            } else {
                self.body_contour.cross(sire.body_contour, rng)
            },
            spots: std::array::from_fn(|i| {
                let (a, b) = (self.spots[i], sire.spots[i]);
                if a.0 == a.1 && b.0 == b.1 {
                    Pair(a.0, b.0)
                } else {
                    a.cross(b, rng)
                }
            }),
        }
    }

    pub(super) fn inherited(self, dam: Self, sire: Self, recorded: Option<FinCopyChange>) -> bool {
        self.body.inherited(dam.body, sire.body)
            && self.body_contour.inherited(dam.body_contour, sire.body_contour)
            && self.fin.inherited(dam.fin, sire.fin)
            && self.contrast.inherited(dam.contrast, sire.contrast)
            && (0..MOTIFS.len())
                .all(|i| inherited_locus(self.markings[i], dam.markings[i], sire.markings[i]))
            && self.form.inherited(dam.form, sire.form)
            && self.dorsal_form.inherited(dam.dorsal_form, sire.dorsal_form)
            && self.explicit_tail_form.inherited(dam.explicit_tail_form, sire.explicit_tail_form)
            && self.length.inherited(dam.length, sire.length)
            && self.angle.inherited(dam.angle, sire.angle)
            && self.edge.inherited(dam.edge, sire.edge)
            && self.quality.inherited(dam.quality, sire.quality)
            && (0..self.fin_contours.len()).all(|i| {
                self.fin_copies(i).inherited(dam.fin_copies(i), sire.fin_copies(i))
            })
            && self.spots.iter().enumerate().all(|(i, spot)| {
                spot.inherited(dam.spots[i], sire.spots[i])
            })
            && self
                .fin_variation
                .possible_child(dam.fin_variation, sire.fin_variation, recorded)
            && self
                .fin_details
                .dorsal
                .inherited(dam.fin_details.dorsal, sire.fin_details.dorsal)
            && self.fin_details.caudal_accent.inherited(
                dam.fin_details.caudal_accent,
                sire.fin_details.caudal_accent,
            )
            && self.fin_details.region_colors.inherited(
                dam.fin_details.region_colors,
                sire.fin_details.region_colors,
            )
            && (0..FIN_MOTIFS.len()).all(|i| {
                inherited_locus(
                    self.fin_details.markings[i],
                    dam.fin_details.markings[i],
                    sire.fin_details.markings[i],
                )
            })
            && (0..VIDEO_MOTIFS.len()).all(|i| {
                inherited_locus(
                    self.fin_details.video_markings[i],
                    dam.fin_details.video_markings[i],
                    sire.fin_details.video_markings[i],
                )
            })
            && (0..POPULAR_MOTIFS.len()).all(|i| {
                inherited_locus(
                    self.popular_markings[i],
                    dam.popular_markings[i],
                    sire.popular_markings[i],
                )
            })
            && inherited_locus(self.crown[0], dam.crown[0], sire.crown[0])
            && inherited_locus(self.tail_spots[0], dam.tail_spots[0], sire.tail_spots[0])
            && self
                .workshop_coat
                .inherited(dam.workshop_coat, sire.workshop_coat)
            && (0..FIN_EXTENSIONS.len())
                .all(|i| inherited_locus(self.extensions[i], dam.extensions[i], sire.extensions[i]))
            && (0..SURFACE_PATTERNS.len()).all(|i| {
                inherited_locus(
                    self.surface_patterns[i],
                    dam.surface_patterns[i],
                    sire.surface_patterns[i],
                )
            })
            && (0..REGIONAL_MOTIFS.len()).all(|i| {
                inherited_locus(
                    self.regional_markings[i],
                    dam.regional_markings[i],
                    sire.regional_markings[i],
                )
            })
    }

    pub(super) fn valid(self) -> bool {
        [
            self.contrast.0,
            self.contrast.1,
            self.quality.0,
            self.quality.1,
        ]
        .into_iter()
        .all(|x| x <= 100)
            && [self.length.0, self.length.1]
                .into_iter()
                .all(|x| VisualMeasure::TailLength.range().contains(&x))
            && [self.angle.0, self.angle.1]
                .into_iter()
                .all(|x| VisualMeasure::TailAngle.range().contains(&x))
            && [self.edge.0, self.edge.1]
                .into_iter()
                .all(|x| (-1..=1).contains(&x))
            && self.markings.into_iter().all(valid_locus)
            && self.fin_details.markings.into_iter().all(valid_locus)
            && self.fin_details.video_markings.into_iter().all(valid_locus)
            && self.popular_markings.into_iter().all(valid_locus)
            && valid_locus(self.crown[0])
            && valid_locus(self.tail_spots[0])
            && self.extensions.into_iter().all(valid_locus)
            && self.surface_patterns.into_iter().all(valid_locus)
            && self.regional_markings.into_iter().all(valid_locus)
            && self.fin_variation.valid()
            && self.spots.iter().all(|p| {
                p.0.is_none_or(DecorativeSpot::valid) && p.1.is_none_or(DecorativeSpot::valid)
            })
    }

    fn cover_pigments(self, background: Background) -> CoverPigments {
        let (body, fin) = (self.body.0, self.fin.0);
        // Background demonstrations already get their colour from the background swatch.
        // There is no ornamental palette to adjust when both of their copies are present.
        let reference = if self.body.1 == body && self.fin.1 == fin {
            match (body, fin) {
                (None, BACKGROUND_FIN) => return CoverPigments::default(),
                (Some(PEARL_LEMON_BODY), PEARL_LEMON_FIN) => Strain::PearlLemon,
                (Some(PEARL_GOLD_BODY), PEARL_GOLD_FIN) => Strain::PearlGold,
                (Some(MOSCOW_BLACK_BODY), MOSCOW_BLACK_FIN) => Strain::MoscowBlack,
                (Some(atlas::WHITE_BODY), atlas::WHITE_FIN) => Strain::HalfBlackWhite,
                _ => Strain::BackgroundGrey,
            }
        } else {
            Strain::BackgroundGrey
        };
        CoverPigments::relative_to(background, Background::founder(reference))
    }

    // Keep the mapping shared by the editor and phenotype expression.
    fn motif_loci(&mut self) -> impl Iterator<Item = (u32, &mut Locus)> {
        MOTIFS
            .into_iter()
            .zip(&mut self.markings)
            .chain(FIN_MOTIFS.into_iter().zip(&mut self.fin_details.markings))
            .chain(
                VIDEO_MOTIFS
                    .into_iter()
                    .zip(&mut self.fin_details.video_markings),
            )
            .chain(POPULAR_MOTIFS.into_iter().zip(&mut self.popular_markings))
            .chain([
                (CROWNTAIL, &mut self.crown[0]),
                (SPARSE_TAIL_SPOTS, &mut self.tail_spots[0]),
            ])
            .chain(FIN_EXTENSIONS.into_iter().zip(&mut self.extensions))
            .chain(SURFACE_PATTERNS.into_iter().zip(&mut self.surface_patterns))
            .chain(REGIONAL_MOTIFS.into_iter().zip(&mut self.regional_markings))
    }

    fn pattern_flags(mut self) -> u32 {
        self.motif_loci()
            .filter(|(_, locus)| locus.dose() > 0)
            .fold(0, |flags, (bit, _)| flags | bit)
    }

    pub(super) fn express(
        self,
        sex: Sex,
        background: Background,
        blond: bool,
        mut ornaments: u32,
        grass: Option<GrassColour>,
        [
            body_length_mm,
            body_depth_pct,
            dorsal_height_pct,
            dorsal_length_pct,
        ]: [u8; 4],
    ) -> Appearance {
        ornaments |= self.pattern_flags();
        ornaments = regional::specimen_ornaments(self.body, self.fin, sex, ornaments);
        match grass {
            Some(GrassColour::Red | GrassColour::Blue) => ornaments |= GRASS_STIPPLE,
            Some(GrassColour::SmoothBlue) => ornaments |= SHEER_FINS,
            None => {}
        }
        let workshop_mix = grass.is_none()
            && self.workshop_coat.has(Some(WorkshopCoat::IvoryMosaic))
            && self.workshop_coat.has(Some(WorkshopCoat::BlueMetal));
        if workshop_mix {
            ornaments &= !(METAL_HEAD | MOSAIC | GOLD_PEDUNCLE);
            ornaments |= COBRA | FINE_LACE;
        }
        let backdrop = background.swatch();
        let female = (sex == Sex::Dam).then(|| &*dam_palette::SWATCHES);
        let body_copy = |copy: Option<[u8; 3]>| {
            if copy == Some(atlas::WHITE_BODY) {
                return (atlas::white_pigment(sex), 255);
            }
            if sex == Sex::Sire {
                let half = match copy {
                    Some([91, 142, 201]) => 46,   // Carnation has a pale rear flank.
                    Some([165, 186, 197]) => 175, // MS55 retains a dark hilt below the cyan back.
                    _ => 255,
                };
                let pigment = copy.map(|rgb| atlas::male_body(rgb, self.body.0 == self.body.1));
                return (body_pigment(pigment, backdrop), half);
            }
            female
                .and_then(|paints| copy.and_then(|rgb| paints.body.get(&rgb).copied()))
                .unwrap_or_else(|| (body_pigment(copy, backdrop), 255))
        };
        let (a, half_a) = body_copy(self.body.0);
        let (b, half_b) = body_copy(self.body.1);
        let caudal_copy = |rgb| {
            if rgb == atlas::WHITE_FIN {
                return (atlas::white_pigment(sex), false);
            }
            // Khoo et al. (1999), fig. 1A–B: the sire has an amber fan and
            // the dam a blue-grey one. The Var locus alone specifies the spots.
            if sex == Sex::Sire && rgb == VARIEGATED_CAUDAL {
                return ([224, 159, 73], false);
            }
            if sex == Sex::Sire {
                return (atlas::male_fin(rgb), false);
            }
            female
                .and_then(|paints| paints.caudal.get(&rgb).copied())
                .unwrap_or((rgb, false))
        };
        let (fin_a, sheer_a) = caudal_copy(self.fin.0);
        let (fin_b, sheer_b) = caudal_copy(self.fin.1);
        if sheer_a && sheer_b && grass.is_none() {
            ornaments |= SHEER_FINS;
        }
        // The platinum fan scatters light over most of its web in both the
        // cool MS21 tank and the warmer Moscow pair. The thin edge still shows rays.
        if self.fin == Pair::same(regional::PLATINUM_CAUDAL)
            && self.fin_details.dorsal == Pair::same(Some(regional::PLATINUM_DORSAL))
            && grass.is_none()
        {
            ornaments &= !SHEER_FINS;
        }
        if sex == Sex::Dam && ornaments & MOSAIC != 0 {
            // MS2 and the Moscow pair show an unstriped silver female flank.
            if ornaments & DUMBO != 0 && self.body == Pair::same(Some(regional::RED_MOSAIC_BODY)) {
                ornaments &= !TIGER_BANDS;
            }
            // In MS2 and MS19 the dam's open caudal has pale islands on dark web.
            let pale_spots = |tail, dorsal| {
                self.fin == Pair::same(tail) && self.fin_details.dorsal == Pair::same(Some(dorsal))
            };
            if (ornaments & DUMBO != 0
                && pale_spots(regional::RED_MOSAIC_TAIL, regional::RED_MOSAIC_DORSAL))
                || (ornaments & DUMBO != 0
                    && pale_spots(
                        regional::DUMBO_RED_MOSAIC_TAIL,
                        regional::DUMBO_RED_MOSAIC_DORSAL,
                    ))
                || pale_spots(regional::WHITE_MOSAIC_CAUDAL, regional::WHITE_MOSAIC_DORSAL)
            {
                ornaments |= FIN_SPOTS;
            }
        }
        // The filmed Berlin females have a pale flank and a compact red tail.
        // Express each inherited copy, including in crosses with other stocks.
        let berlin_dose = if sex == Sex::Dam {
            u8::from(self.body.0 == Some(BERLIN_BODY)) + u8::from(self.body.1 == Some(BERLIN_BODY))
        } else {
            0
        };
        let body = mean_rgb(a, b);
        let vivid_body = if chroma(a) >= chroma(b) { a } else { b };
        let accent_body = chroma(vivid_body) >= 50 && chroma(body) * 4 < chroma(vivid_body) * 3;
        let grass_fins = grass.map(|colour| {
            let (tail, dorsal) = colour.fin_colours();
            if colour != GrassColour::Blue || sex != Sex::Dam {
                return (tail, dorsal);
            }
            // Blue Grass females at Fish Keeping Tips 6:45 and Moscow 2:19
            // range from bright blue to silver-blue, both with dark flecks.
            let swatch = |copy, base, blue| if copy == GRASS_CAUDAL { blue } else { base };
            let caudal = mean_rgb(
                swatch(self.fin.0, tail, [102, 159, 190]),
                swatch(self.fin.1, tail, [102, 159, 190]),
            );
            let dorsal_copy = |copy: Option<[u8; 3]>, caudal| {
                swatch(copy.unwrap_or(caudal), dorsal, [124, 169, 187])
            };
            let dorsal = mean_rgb(
                dorsal_copy(self.fin_details.dorsal.0, self.fin.0),
                dorsal_copy(self.fin_details.dorsal.1, self.fin.1),
            );
            (caudal, dorsal)
        });
        let (fin, accent) =
            grass_fins.map_or_else(|| fin_pigments(fin_a, fin_b), |(tail, _)| (tail, None));
        let accent_copy = |explicit: Option<[u8; 3]>, rgb| {
            explicit.or_else(|| {
                if sex == Sex::Sire && rgb == VARIEGATED_CAUDAL {
                    Some([180, 163, 129])
                } else if sex == Sex::Sire {
                    regional::sire_caudal_accent(rgb)
                } else {
                    female.and_then(|paints| paints.caudal_accent.get(&rgb).copied())
                }
            })
        };
        let accents = Pair(
            accent_copy(self.fin_details.caudal_accent.0, self.fin.0),
            accent_copy(self.fin_details.caudal_accent.1, self.fin.1),
        );
        let accent = match (grass, accents) {
            (None, Pair(Some(a), Some(b))) => Some(mean_rgb(a, b)),
            (None, Pair(Some(a), None) | Pair(None, Some(a))) => {
                Some(mean_rgb(a, accent.unwrap_or(fin)))
            }
            _ => accent,
        };
        let (fin, accent) = if workshop_mix {
            ([216, 214, 188], Some([187, 179, 128]))
        } else {
            (fin, accent)
        };
        let contrast = mean(self.contrast);
        let albino = ornaments & ALBINO != 0;
        if albino {
            ornaments &= !(HALF_BLACK
                | CARPET
                | DARK_RIM
                | FIN_SPOTS
                | SPARSE_TAIL_SPOTS
                | FINE_LACE
                | BOLD_RAYS
                | TIGER_BANDS);
        }
        // Use the inherited palette copies so fish already saved from C7 can
        // participate. The named paint effect is a rule of this game model.
        let saddleback_fins = self.fin == Pair::same(regional::WORKSHOP_SADDLEBACK_TAIL)
            && self.fin_details.dorsal == Pair::same(Some(regional::WORKSHOP_SADDLEBACK_DORSAL));
        if saddleback_fins {
            // C7 at 2:27: the black saddle ends before the yellow unstriped caudal.
            ornaments &= !BOLD_RAYS;
        }
        if ornaments & HALF_BLACK != 0 && self.fin.has(regional::WORKSHOP_SADDLEBACK_TAIL) {
            ornaments &= !HALF_BLACK;
            // The two-copy C7 dam in the breeder's paired shot has a plain
            // flank. Her pigment and marking copies still pass to offspring.
            if sex == Sex::Sire || self.fin != Pair::same(regional::WORKSHOP_SADDLEBACK_TAIL) {
                ornaments |= SADDLEBACK_BAND;
            }
            if sex == Sex::Sire && self.fin.has(regional::WORKSHOP_SILVERADO_TAIL) {
                ornaments |= BLUE_CAP;
            }
        }
        let male_patches = ENDLER_PATCHES | WILD_PATCHES | RED_FLANK;
        let mute_female_body = sex == Sex::Dam && ornaments & (ENDLER_PATCHES | WILD_PATCHES) != 0;
        let sword_female = sex == Sex::Dam && ornaments & male_patches != 0;
        if sword_female {
            ornaments &= !male_patches;
        }
        let paint = |rgb| {
            let rgb = colour(rgb, contrast, sex, blond && !albino);
            if albino { albino_colour(rgb) } else { rgb }
        };
        // The blond koi and MS33 keep orange fin pigment against a pale trunk.
        // Count each of MS33's existing caudal/dorsal copies in a saved cross.
        let warm_glass_dose = |left, right| {
            let warm = |copy: [u8; 3]| matches!(copy, [236, 142, 52] | [230, 162, 85]);
            u8::from(warm(left)) + u8::from(warm(right))
        };
        let caudal_warm = warm_glass_dose(self.fin.0, self.fin.1);
        let dorsal_warm = warm_glass_dose(
            self.fin_details.dorsal.0.unwrap_or(self.fin.0),
            self.fin_details.dorsal.1.unwrap_or(self.fin.1),
        );
        let paint_fin = |rgb, dose| {
            if !blond || albino {
                return paint(rgb);
            }
            if ornaments & KOI_CAP != 0 || dose == 2 {
                return colour(rgb, contrast, sex, false);
            }
            if dose == 1 {
                return mean_rgb(paint(rgb), colour(rgb, contrast, sex, false));
            }
            paint(rgb)
        };
        let dorsal_copy = |dye, original_caudal, caudal| match dye {
            Some(atlas::WHITE_FIN) => atlas::white_pigment(sex),
            Some(rgb) if sex == Sex::Sire => atlas::male_fin(rgb),
            Some(rgb) => female
                .and_then(|paints| paints.dorsal.get(&rgb).copied())
                .unwrap_or(rgb),
            None if sex == Sex::Sire && original_caudal == [55, 157, 107] => [71, 92, 83],
            None if original_caudal == VARIEGATED_CAUDAL => [141, 156, 149],
            None => caudal,
        };
        let dorsal = if workshop_mix {
            Some(paint_fin([191, 196, 186], 0))
        } else if let Some((_, dorsal)) = grass_fins {
            Some(paint(dorsal))
        } else {
            match self.fin_details.dorsal {
                Pair(None, None)
                    if !self.fin.has(VARIEGATED_CAUDAL)
                        && !(sex == Sex::Sire && self.fin.has([55, 157, 107])) =>
                {
                    None
                }
                Pair(a, b) => Some(paint_fin(
                    mean_rgb(
                        dorsal_copy(a, self.fin.0, fin_a),
                        dorsal_copy(b, self.fin.1, fin_b),
                    ),
                    dorsal_warm,
                )),
            }
        };
        let dim = |pair, percent| {
            let value = u16::from(mean(pair));
            if sex == Sex::Dam {
                (value * percent / 100) as u8
            } else {
                value as u8
            }
        };
        let (form_a, edge_a) =
            regional::fin_proportions::outline(self.form.0, self.edge.0, self.fin.0, sex);
        let (form_b, edge_b) =
            regional::fin_proportions::outline(self.form.1, self.edge.1, self.fin.1, sex);
        let tail_form = TailForm::intermediate(form_a, form_b);
        // The parent females in Khoo fig. 1B and Workshop C7 (2:55) have
        // short rounded fans. Keep the separately inherited form in outcrosses.
        let compact_dam = sex == Sex::Dam
            && self.fin.0 == self.fin.1
            && matches!(
                (self.fin.0, tail_form),
                (VARIEGATED_CAUDAL, TailForm::Triangle)
                    | (regional::WORKSHOP_SADDLEBACK_TAIL, TailForm::Lyre)
            );
        // The red Endler dam at 00:59 has a short, open, rounded caudal.
        // Retain selection on length and spread, and grade the change in crosses.
        let red_sword_dose = if sex == Sex::Dam && tail_form == TailForm::DoubleSword {
            self.surface_patterns[1].dose() as u16
        } else {
            0
        };
        // MS19 side view: the dam's open delta spans about a third of her body.
        let white_mosaic_dose =
            if sex == Sex::Dam && tail_form == TailForm::Triangle && ornaments & MOSAIC != 0 {
                u16::from(self.fin.0 == regional::WHITE_MOSAIC_CAUDAL)
                    + u16::from(self.fin.1 == regional::WHITE_MOSAIC_CAUDAL)
            } else {
                0
            };
        let tail_length = dim(
            self.length,
            76 - u16::from(berlin_dose) * 10
                - (35 * red_sword_dose).div_ceil(2)
                - u16::from(compact_dam) * 24
                - white_mosaic_dose * 13,
        );
        let tail_length = if sex == Sex::Sire && saddleback_fins && tail_form == TailForm::Lyre {
            (u16::from(tail_length) * 58 / 100) as u8
        } else {
            tail_length
        };
        let tail_angle = dim(self.angle, 92 - u16::from(berlin_dose) * 7);
        let tail_angle =
            (u16::from(tail_angle) + (37 * red_sword_dose).div_ceil(2) + white_mosaic_dose * 14)
                .min(if sex == Sex::Sire { 122 } else { 120 }) as u8;
        let [
            base_tail_length,
            tail_angle,
            dorsal_height_pct,
            dorsal_length_pct,
        ] = regional::fin_proportions::expressed(
            sex,
            grass,
            tail_form,
            self.fin,
            self.fin_details.dorsal,
            [
                tail_length,
                tail_angle,
                dorsal_height_pct,
                dorsal_length_pct,
            ],
        );
        let tail_length = self.fin_variation.tail_length(base_tail_length);
        // Use the same length limits as the caudal renderer for both tails.
        let tail_length_delta =
            i16::from(tail_length.clamp(12, 120)) - i16::from(base_tail_length.clamp(12, 120));
        let tail_form = if !(self.explicit_tail_form.0 || self.explicit_tail_form.1)
            && (compact_dam
            || (sword_female && matches!(tail_form, TailForm::DoubleSword | TailForm::LowerSword))
        ) {
            TailForm::Round
        } else {
            tail_form
        };
        let body = if mute_female_body {
            mean_rgb(body, [156, 150, 122])
        } else {
            body
        };
        let pectoral = if sex == Sex::Sire && ornaments & DUMBO != 0 {
            let tint = |copy: Option<[u8; 3]>| copy.and_then(regional::pectoral_colour).map(paint);
            let ordinary = |body| {
                if ornaments & HALF_BLACK != 0 {
                    [22, 29, 44]
                } else {
                    paint(body).map(|c| c / 2)
                }
            };
            match (tint(self.body.0), tint(self.body.1)) {
                (Some(left), Some(right)) => Some(mean_rgb(left, right)),
                (Some(left), None) => Some(mean_rgb(left, ordinary(b))),
                (None, Some(right)) => Some(mean_rgb(ordinary(a), right)),
                (None, None) => None,
            }
        } else {
            None
        };
        let side_colour = |copy: Option<[u8; 3]>| {
            copy.and_then(|rgb| match rgb {
                [85, 153, 114] => Some([83, 148, 153]), // Green Delta, behind its silver shoulder
                [112, 189, 146] => Some([196, 159, 86]), // Green Cobra, ochre peduncle
                _ => regional::sire_body_accent(rgb),
            })
        };
        let body_accent = if sex == Sex::Sire {
            atlas::expressed_tint(side_colour(self.body.0), side_colour(self.body.1)).map(
                |(rgb, strength)| {
                    paint(if strength == 255 {
                        rgb
                    } else {
                        mean_rgb(body, rgb)
                    })
                },
            )
        } else {
            None
        };
        let painted_body = paint(body);
        let painted_fin = paint_fin(fin, caudal_warm);
        let body = self
            .fin_details
            .region_colors
            .resolve(ColorRegion::Body, painted_body)
            .unwrap_or(painted_body);
        let tail_color = self
            .fin_details
            .region_colors
            .resolve(ColorRegion::Tail, painted_fin);
        let dorsal_base = dorsal.unwrap_or(painted_fin);
        let dorsal = self
            .fin_details
            .region_colors
            .resolve(ColorRegion::Dorsal, dorsal_base)
            .or(dorsal);
        let anal_color = self
            .fin_details
            .region_colors
            .resolve(ColorRegion::Anal, painted_fin);
        let pectoral = self
            .fin_details
            .region_colors
            .resolve(ColorRegion::Pectoral, pectoral.unwrap_or(painted_fin))
            .or(pectoral);
        let pelvic_color = self
            .fin_details
            .region_colors
            .resolve(ColorRegion::Pelvic, painted_fin);
        let head_color = self.fin_details.region_colors.resolve(ColorRegion::Head, body);
        let dorsal_form = DorsalForm::intermediate(self.dorsal_form.0, self.dorsal_form.1);
        Appearance {
            extended_dimensions: [0; VisualMeasure::ALL.len()],
            fin_contours: self.fin_contours.map(express_contour),
            fin_rays: self.fin_rays.express(),
            fin_ray_bends: self.fin_ray_bends.express(),
            body_contour: body::express(self.body_contour),
            spots: self.spots.map(DecorativeSpot::express),
            head_length_pct: 100,
            head_depth_pct: 100,
            head_width_pct: 100,
            body_width_pct: 100,
            peduncle_pct: 100,
            anal_spread_pct: 100,
            pectoral_spread_pct: 100,
            pelvic_spread_pct: 100,
            anal_scale_pct: 100,
            pectoral_scale_pct: 100,
            pelvic_scale_pct: 100,
            fin_folds: FinFolds::from_copies(sex, self.fin, self.fin_details.dorsal),
            grass,
            body,
            head_color,
            half_black_strength: mean(Pair(half_a, half_b)),
            cover_pigments: self.cover_pigments(background),
            line_pigments: LinePigments::from_copies(
                sex,
                self.body,
                self.fin,
                self.fin_details.dorsal,
            ),
            caudal_cobra_strength: if ornaments & COBRA == 0 {
                255
            } else {
                let strength = |copy| {
                    if regional::plain_cobra_caudal(copy, sex) {
                        0u16
                    } else if sex == Sex::Sire && copy == RED_COBRA_CAUDAL {
                        90
                    } else {
                        255
                    }
                };
                (strength(self.fin.0) + strength(self.fin.1)).div_ceil(2) as u8
            },
            albino_caudal_print: albino_caudal_print(self.fin, sex, ornaments),
            silverado_red: false,
            body_accent: body_accent.or_else(|| accent_body.then(|| paint(vivid_body))),
            fin: tail_color.unwrap_or(painted_fin),
            tail_color,
            fin_accent: accent.map(|rgb| paint_fin(rgb, caudal_warm)),
            dorsal,
            anal_color,
            pelvic_color,
            dorsal_tint: self.fin_variation.dorsal_tint(),
            flank_spot: self.fin_variation.flank_spot(),
            pectoral,
            lower_ribbon_pct: {
                let profile = |copy| regional::fin_proportions::lower_ribbon(sex, ornaments, copy);
                let (a, b) = (profile(self.fin.0), profile(self.fin.1));
                std::array::from_fn(|i| (a[i] + b[i]).div_ceil(2))
            },
            narrow_dumbo_copies: if sex == Sex::Sire {
                u8::from(self.fin.0 == [201, 211, 88]) + u8::from(self.fin.1 == [201, 211, 88])
            } else {
                0
            },
            ornaments,
            show_reference: false,
            tail_form,
            dorsal_form,
            tail_length,
            tail_length_delta,
            tail_angle,
            tail_edge: (edge_a + edge_b).signum(),
            tail_quality: mean(self.quality),
            tail_notch: self.fin_variation.tail_notch(),
            blond,
            body_length_mm,
            // Side views of adult males. Keep the inherited depth variation
            // within each stock and apportion the difference in an outcross.
            body_depth_pct: body_depth_pct
                + if sex == Sex::Sire {
                    let deep = |copy: Option<[u8; 3]>| match copy {
                        Some([219, 155, 116]) => 6,   // Fish UA short koi, photo 10.
                        Some([59, 102, 146]) => 4,    // Gulfstream photo 1 and Fish UA Moscow Blue.
                        Some(atlas::WHITE_BODY) => 3, // ZK-009 and DM-03: fuller male trunk behind the gill.
                        _ => 0,
                    };
                    deep(self.body.0) + deep(self.body.1)
                } else {
                    0
                },
            dorsal_height_pct,
            dorsal_length_pct,
        }
    }
}

impl Appearance {
    pub fn region_color(self, region: ColorRegion) -> [u8; 3] {
        match region {
            ColorRegion::Head => self.head_color.unwrap_or(self.body),
            ColorRegion::Body => self.body,
            ColorRegion::Tail => self.tail_color.unwrap_or(self.fin),
            ColorRegion::Dorsal => self.dorsal.unwrap_or(self.fin),
            ColorRegion::Anal => self.anal_color.unwrap_or(self.fin),
            ColorRegion::Pectoral => self.pectoral.unwrap_or(self.fin),
            ColorRegion::Pelvic => self.pelvic_color.unwrap_or(self.fin),
        }
    }
}

impl super::GenotypeSpec {
    /// Replace both copies of one spot. Passing None clears only this slot.
    pub fn set_spot(&mut self, index: usize, spot: Option<DecorativeSpot>) -> bool {
        let Some(slot) = self.selection.spots.get_mut(index) else {
            return false;
        };
        if !spot.is_none_or(DecorativeSpot::valid) {
            return false;
        }
        *slot = Pair::same(spot);
        true
    }

    pub fn spot_changed(&self, index: usize, saved: &Self) -> bool {
        self.selection.spots.get(index) != saved.selection.spots.get(index)
    }

    /// Restore both inherited copies, including an empty slot.
    pub fn restore_spot(&mut self, index: usize, saved: &Self) {
        if let Some(slot) = self.selection.spots.get_mut(index) {
            *slot = saved.selection.spots[index];
        }
    }

    /// Inherited motifs before sex, strain and background modify their expression.
    pub fn pattern_flags(&self) -> u32 {
        self.selection.pattern_flags()
    }

    /// Set both copies of a single decorative locus. Other loci are untouched.
    pub fn set_pattern(&mut self, bit: u32, enabled: bool) -> bool {
        let Some((_, locus)) = self.selection.motif_loci().find(|&(flag, _)| flag == bit) else {
            return false;
        };
        *locus = Locus::from_copies([enabled; 2]);
        true
    }

    pub fn flank_spot_pattern(&self) -> i8 {
        self.selection.fin_variation.flank_spot_pattern()
    }

    /// Zero removes the spot. Positive values select an existing inherited variant.
    pub fn set_flank_spot_pattern(&mut self, pattern: i8) -> bool {
        self.selection.fin_variation.set_flank_spot_pattern(pattern)
    }

    pub fn set_body_color(&mut self, rgb: [u8; 3]) {
        self.selection.fin_details.region_colors.set(ColorRegion::Body, rgb);
    }
    pub fn set_fin_color(&mut self, rgb: [u8; 3]) {
        self.selection.fin = Pair::same(rgb);
    }
    pub fn set_tail_form(&mut self, form: TailForm) {
        self.set_fin_contour(4, None);
        self.selection.form = Pair::same(form);
        self.selection.explicit_tail_form = Pair::same(true);
    }
    pub fn set_fin_contour(&mut self, index: usize, contour: Option<FinContour>) {
        if let Some(slot) = self.selection.fin_contours.get_mut(index) {
            *slot = Pair::same(contour);
            if contour.is_none() {
                self.selection.fin_rays.0[index] = Pair::same(Default::default());
                self.selection.fin_ray_bends.0[index] = Pair::same(Default::default());
            }
        }
    }

    pub fn set_dorsal_form(&mut self, form: DorsalForm) {
        self.set_fin_contour(3, None);
        self.selection.dorsal_form = Pair::same(form);
    }
    /// Restore the original alleles, including an unset colour inherited from the base.
    pub fn restore_region_color(&mut self, region: ColorRegion, saved: &Self) {
        let pair = saved.selection.fin_details.region_colors.pair(region);
        self.selection.fin_details.region_colors.set_pair(region, pair);
    }

    pub fn region_color_changed(&self, region: ColorRegion, saved: &Self) -> bool {
        self.selection.fin_details.region_colors.pair(region)
            != saved.selection.fin_details.region_colors.pair(region)
    }

    pub fn set_region_color(&mut self, region: ColorRegion, rgb: [u8; 3]) {
        self.selection.fin_details.region_colors.set(region, rgb);
    }
}

fn mean(pair: Pair<u8>) -> u8 {
    ((u16::from(pair.0) + u16::from(pair.1)) / 2) as u8
}

fn mean_rgb(a: [u8; 3], b: [u8; 3]) -> [u8; 3] {
    std::array::from_fn(|i| mean(Pair(a[i], b[i])))
}

fn albino_colour(rgb: [u8; 3]) -> [u8; 3] {
    let vivid = chroma(rgb) >= 54;
    let pale = if vivid && rgb[2] > rgb[0] {
        [222, 235, 255]
    } else {
        [255, 237, 221]
    };
    // Bright red and yellow pigments remain visible in a red-eyed fish.
    if vivid {
        std::array::from_fn(|i| ((u16::from(rgb[i]) * 3 + u16::from(pale[i])) / 4) as u8)
    } else {
        mean_rgb(rgb, pale)
    }
}

fn chroma([r, g, b]: [u8; 3]) -> u16 {
    u16::from(r.max(g).max(b) - r.min(g).min(b))
}

fn fin_pigments(a: [u8; 3], b: [u8; 3]) -> ([u8; 3], Option<[u8; 3]>) {
    let mixed = mean_rgb(a, b);
    let (a_chroma, b_chroma) = (chroma(a), chroma(b));
    let weaker = a_chroma.min(b_chroma);
    // In the decorative model, sharply contrasting pigments are expressed in
    // neighbouring areas when an even mix would wash out both colours.
    if weaker >= 42 && chroma(mixed) * 4 < weaker * 3 {
        if a_chroma >= b_chroma {
            (a, Some(b))
        } else {
            (b, Some(a))
        }
    } else {
        (mixed, None)
    }
}

fn colour(rgb: [u8; 3], contrast: u8, sex: Sex, blond: bool) -> [u8; 3] {
    fn mix(a: u8, b: u8, percent_b: u16) -> u8 {
        ((u16::from(a) * (100 - percent_b) + u16::from(b) * percent_b) / 100) as u8
    }
    let grey = ((u16::from(rgb[0]) * 3 + u16::from(rgb[1]) * 6 + u16::from(rgb[2])) / 10) as u8;
    let mut result = rgb.map(|channel| mix(grey, channel, u16::from(contrast)));
    if blond {
        result = std::array::from_fn(|i| mix(result[i], [229, 211, 157][i], 58));
    }
    if sex == Sex::Dam {
        result = std::array::from_fn(|i| mix(result[i], [155, 159, 145][i], 32));
    }
    result
}
