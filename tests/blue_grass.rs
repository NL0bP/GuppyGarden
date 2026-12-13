use guppy_garden::Sex::{Dam, Sire};
use guppy_garden::breeding_room::{BreedingRoom, Origin, Study};
use guppy_garden::lineage::{GRASS_STIPPLE, Genome, GrassColour, Strain, forecast};
use rand::{SeedableRng, rngs::StdRng};

#[test]
fn grass_experiment_produces_blue_f1_and_three_colour_classes_in_f2() {
    let mut room = BreedingRoom::default();
    room.open_study(Study::BlueGrass);
    let parents = room.family().pair.map(|id| room.fish(id).unwrap().genome);
    assert_eq!(
        parents.map(Genome::grass_colour),
        [Some(GrassColour::Blue); 2]
    );
    for (strain, sex) in [(Strain::SmoothBlue, Dam), (Strain::RedGrass, Sire)] {
        let id = room.founders(Origin::Stock(strain), sex).unwrap();
        room.select(id).unwrap();
    }
    let mut rng = StdRng::seed_from_u64(942);
    let f1 = room.cross_with_count(24, &mut rng).unwrap();
    let mut siblings = [None; 2];
    for id in room.broods[f1].ids() {
        let fish = room.fish(id).unwrap();
        assert_eq!(fish.genome.genotype().asian_blau, [true, false]);
        assert_eq!(fish.genome.grass_colour(), Some(GrassColour::Blue));
        assert_eq!(fish.generation, Some(1));
        siblings[fish.sex.slot()] = Some(id);
    }
    for id in siblings.map(Option::unwrap) {
        room.select(id).unwrap();
    }
    let f2 = room.cross_with_count(120, &mut rng).unwrap();
    let mut observed = [false; 3];
    for id in room.broods[f2].ids() {
        let fish = room.fish(id).unwrap();
        let colour = fish.genome.grass_colour().unwrap();
        let look = fish.look();
        match colour {
            GrassColour::Red => {
                observed[0] = true;
                assert!(look.fin[0] > look.fin[2]);
                assert_ne!(look.ornaments & GRASS_STIPPLE, 0);
            }
            GrassColour::Blue => {
                observed[1] = true;
                assert!(look.fin[2] > look.fin[0]);
                assert_ne!(look.ornaments & GRASS_STIPPLE, 0);
            }
            GrassColour::SmoothBlue => {
                observed[2] = true;
                assert_eq!(look.ornaments & GRASS_STIPPLE, 0);
            }
        }
        assert_eq!(fish.generation, Some(2));
    }
    assert_eq!(observed, [true; 3]);
    let restored: BreedingRoom =
        serde_json::from_str(&serde_json::to_string(&room).unwrap()).unwrap();
    assert!(restored.valid());
    assert_eq!(restored.family().pair, room.family().pair);
    assert_eq!(restored.broods[f2].count, 120);
}

#[test]
fn the_blue_grass_sire_passes_gra_to_daughters_but_not_to_sons_of_a_wild_dam() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let dam = Genome::founder(Strain::Wild, Dam);
    let sire = Genome::founder(Strain::BlueGrass, Sire);
    let mut rng = StdRng::seed_from_u64(228);
    for _ in 0..24 {
        let daughter = Genome::offspring(dam, sire, Dam, &mut rng);
        assert_eq!(daughter.genotype().grass, [false, true]);
        assert!(daughter.grass_colour().is_some());
        let son = Genome::offspring(dam, sire, Sire, &mut rng);
        assert_eq!(son.genotype().grass, [false, false]);
        assert_eq!(son.grass_colour(), None);
    }
    let forecast = forecast(dam, sire);
    assert!(
        forecast
            .iter()
            .any(|row| row.contains("Rr") && row.contains("50%"))
    );
    assert!(
        forecast
            .iter()
            .any(|row| row.contains("Голубая трава") && row.contains("дочери 50% · сыновья 0%"))
    );
}

#[test]
fn editing_the_asian_blau_dose_preserves_gra_when_its_dots_are_hidden() {
    let mut design = Genome::founder(Strain::BlueGrass, Dam).genotype();
    design.asian_blau = [true, true];
    let smooth = design.build().unwrap();
    assert_eq!(smooth.grass_colour(), Some(GrassColour::SmoothBlue));
    assert!(smooth.genotype_description(Dam).contains("Asian Blau rr"));
    assert_eq!(smooth.genotype().grass, [true, true]);
    design.set_sex(Sire);
    assert_eq!(design.build().unwrap().genotype().grass, [true, false]);

    let wild = Genome::founder(Strain::Wild, Sire);
    let legacy = serde_json::to_value(wild).unwrap();
    assert!(legacy.get("asian_blau").is_none());
    let restored: Genome = serde_json::from_value(legacy).unwrap();
    assert_eq!(restored, wild);
    assert_eq!(restored.grass_colour(), None);
}
