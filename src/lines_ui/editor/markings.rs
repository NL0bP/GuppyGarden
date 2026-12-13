use super::egui;
use guppy_garden::lineage::{
    BOLD_RAYS, CARPET, COBRA, CROWNTAIL, DARK_RIM, DUMBO, ENDLER_PATCHES, FIN_SPOTS, FINE_LACE,
    GOLD_PEDUNCLE, GRASS_STIPPLE, GenotypeSpec, HALF_BLACK, KOI_CAP, METAL_HEAD, MOSAIC, PEARL,
    RED_FLANK, RIBBON, SHEER_BODY, SHEER_FINS, SPARSE_TAIL_SPOTS, STREAKS, SWALLOW, TIGER_BANDS,
    WILD_PATCHES,
};
use guppy_garden::localization::pick;

type Motif = (u32, &'static str, &'static str);

const BODY: &[Motif] = &[
    (HALF_BLACK, "Тёмная задняя половина", "Half-black"),
    (TIGER_BANDS, "Тигровые полосы", "Tiger bands"),
    (COBRA, "Кобра", "Cobra"),
    (FINE_LACE, "Кружево", "Lace"),
    (RED_FLANK, "Красная полоса", "Red stripe"),
    (ENDLER_PATCHES, "Пятна Эндлера", "Endler patches"),
    (WILD_PATCHES, "Дикие пятна", "Wild patches"),
    (PEARL, "Перламутр", "Pearl"),
    (KOI_CAP, "Шапочка кои", "Koi cap"),
    (METAL_HEAD, "Металлическая голова", "Metal head"),
    (GOLD_PEDUNCLE, "Золото у хвоста", "Gold peduncle"),
    (SHEER_BODY, "Прозрачный корпус", "Sheer body"),
];

const FINS: &[Motif] = &[
    (MOSAIC, "Мозаика", "Mosaic"),
    (FIN_SPOTS, "Пятна", "Spots"),
    (
        SPARSE_TAIL_SPOTS,
        "Редкие пятна на хвосте",
        "Scattered tail spots",
    ),
    (GRASS_STIPPLE, "Мелкий крап", "Grass stipple"),
    (CARPET, "Ковёр", "Carpet"),
    (STREAKS, "Штрихи", "Streaks"),
    (BOLD_RAYS, "Полосатые лучи", "Bold rays"),
    (DARK_RIM, "Тёмная кайма", "Dark rim"),
    (SHEER_FINS, "Прозрачные плавники", "Sheer fins"),
];

const EXTENSIONS: &[Motif] = &[
    (DUMBO, "Дамбо", "Dumbo"),
    (RIBBON, "Лента", "Ribbon"),
    (CROWNTAIL, "Корона", "Crowntail"),
    (SWALLOW, "Ласточка", "Swallow"),
];

pub(super) fn controls(ui: &mut egui::Ui, spec: &mut GenotypeSpec) {
    let flags = spec.pattern_flags();
    let visible = spec
        .build()
        .map_or(flags, |g| g.appearance(spec.sex).ornaments);
    for (title, motifs) in [
        (pick("Рисунок корпуса", "Body pattern"), BODY),
        (pick("Рисунок плавников", "Fin pattern"), FINS),
        (pick("Форма плавников", "Fin features"), EXTENSIONS),
    ] {
        ui.horizontal_wrapped(|ui| {
            ui.strong(title);
            for &(bit, ru, en) in motifs {
                let selected = flags & bit != 0;
                let label = pick(ru, en);
                let text = if selected && visible & bit == 0 {
                    egui::RichText::new(format!("{label} *"))
                } else {
                    egui::RichText::new(label)
                };
                if ui.selectable_label(selected, text).clicked() {
                    spec.set_pattern(bit, !selected);
                }
            }
        });
    }
    if flags & !visible != 0 {
        ui.weak(pick(
            "* Рыбка несёт этот признак, но при таком сочетании генов он не проявляется.",
            "* The fish carries this trait, but this combination of genes masks it.",
        ));
    }
    ui.horizontal_wrapped(|ui| {
        ui.strong(pick("Пятно на боку", "Flank spot"));
        let current = spec.flank_spot_pattern();
        for (index, label) in [
            (0, pick("Нет", "None")),
            (1, pick("Тёмное впереди", "Dark, forward")),
            (2, pick("Рыжее в центре", "Rust, middle")),
            (3, pick("Тёмное у хвоста", "Dark, rear")),
            (4, pick("Рыжее ближе к хвосту", "Rust, rear")),
        ] {
            if ui.selectable_label(current == index, label).clicked() && current != index {
                spec.set_flank_spot_pattern(index);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use guppy_garden::{
        Sex,
        breeding_room::{BreedingRoom, FishFile},
        lineage::{Genome, Strain},
    };
    use rand::{SeedableRng, rngs::StdRng};

    #[test]
    fn appearance_editor_motifs_are_independent_and_reversible() {
        let original = GenotypeSpec::from_strain(Strain::BackgroundGrey, Sex::Sire);
        let mut spec = original;
        assert_eq!(spec.pattern_flags(), 0);
        for &(bit, _, _) in BODY.iter().chain(FINS).chain(EXTENSIONS) {
            assert!(spec.set_pattern(bit, true));
            assert_eq!(spec.pattern_flags(), bit);
            assert_ne!(
                spec.build().unwrap().appearance(spec.sex).ornaments & bit,
                0
            );
            assert!(spec.set_pattern(bit, false));
            assert_eq!(spec, original);
        }
        assert!(!spec.set_pattern(COBRA | MOSAIC, true));
        for spot in 1..=4 {
            assert!(spec.set_flank_spot_pattern(spot));
            assert_eq!(spec.flank_spot_pattern(), spot);
            assert!(
                spec.build()
                    .unwrap()
                    .appearance(spec.sex)
                    .flank_spot
                    .is_some()
            );
        }
        assert!(!spec.set_flank_spot_pattern(5));
        assert_eq!(spec.flank_spot_pattern(), 4);
        assert!(spec.set_flank_spot_pattern(0));
        assert_eq!(spec, original);
    }

    #[test]
    fn appearance_editor_markings_survive_export_and_crossing() {
        let mut spec = GenotypeSpec::from_strain(Strain::BackgroundGrey, Sex::Sire);
        spec.set_pattern(MOSAIC, true);
        spec.set_pattern(TIGER_BANDS, true);
        spec.set_flank_spot_pattern(3);
        let mut room = BreedingRoom::default();
        let id = room
            .create_founder("Contrast", spec.build().unwrap())
            .unwrap();
        let bytes = room.export_fsh(id).unwrap().encode().unwrap();
        let FishFile::Fsh(file) = FishFile::decode(&bytes).unwrap() else {
            panic!("expected FSH");
        };
        assert_eq!(file.genome(), spec.build().unwrap());
        let dam = Genome::founder(Strain::BackgroundGrey, Sex::Dam);
        let sire = file.genome();
        let fry = Genome::offspring(dam, sire, Sex::Sire, &mut StdRng::seed_from_u64(42));
        assert!(fry.possible_child(dam, sire, Sex::Sire));
        let mut child = fry.genotype();
        assert_eq!(child.pattern_flags(), MOSAIC | TIGER_BANDS);
        assert_eq!(child.flank_spot_pattern(), 3);
        child.set_pattern(FIN_SPOTS, true);
        child.set_pattern(FIN_SPOTS, false);
        assert_eq!(child.build().unwrap(), fry);
    }
}
