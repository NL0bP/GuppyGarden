use super::*;
use crate::Sex::{Dam, Sire};
use rand::{SeedableRng, rngs::StdRng};

#[test]
fn body_contour_and_ray_bends_survive_exchange_and_parental_segregation() {
    use crate::breeding_room::{BreedingRoom, FishFile, RoeError};
    let mut room = BreedingRoom::default();
    room.set_nursery_owner("Marina").unwrap();
    let mut rng = StdRng::seed_from_u64(58);
    let contours = [
        [[0, 0], [-420, 290], [-510, 0], [-400, -310]],
        [[0, 0], [-610, 230], [-740, 0], [-550, -170]],
    ];
    let bodies = [120, 200].map(|depth| {
        std::array::from_fn(|side| {
            std::array::from_fn(|i| [i as i32 * 125, if side == 0 { depth } else { -depth }])
        })
    });
    let bends = [[40, -80], [-20, 120]];
    for (i, sex) in [Dam, Sire].into_iter().enumerate() {
        let mut spec = GenotypeSpec::from_strain(Strain::Wild, sex);
        spec.set_body_contour(Some(bodies[i]));
        spec.set_fin_contour(3, Some(contours[i]));
        spec.set_fin_ray(3, 14, Some([[0, 0], bends[i]]));
        spec.set_fin_ray_bend(3, 14, Some(bends[i]));
        let id = room.create_founder("Curved", spec.build().unwrap()).unwrap();
        room.select(id).unwrap();
    }
    let brood = room.cross_with_count(3, &mut rng).unwrap();
    let first = room.broods[brood].first;
    let child = room.fish(first).unwrap();
    let look = child.look();
    assert_eq!(look.body_contour.unwrap()[0][4], [500, 160]);
    assert_eq!(look.body_contour.unwrap()[1][4], [500, -160]);
    assert_eq!(look.fin_ray_bend(3, 14), Some([10, 20]));
    assert!(room.valid());

    let mut fsh = room.export_fsh(first).unwrap().encode().unwrap();
    let mut roe = room.export_roe(brood, false).unwrap().encode().unwrap();
    assert!(fsh.starts_with(b"GGFSH 15\n"));
    assert!(roe.starts_with(b"GGROE 14\n"));
    let FishFile::Fsh(file) = FishFile::decode(&fsh).unwrap() else { panic!() };
    let FishFile::Roe(fry) = FishFile::decode(&roe).unwrap() else { panic!() };
    assert_eq!(file.genome(), child.genome);
    let mut recipient = BreedingRoom::default();
    let received = recipient.import_roe(fry).unwrap();
    assert_eq!(recipient.fish(received.start).unwrap().genome, child.genome);
    fsh[7] = b'4';
    roe[7] = b'3';
    for bytes in [&fsh, &roe] {
        assert!(matches!(FishFile::decode(bytes), Err(RoeError::Version)));
    }

    let mate = Genome::founder(Strain::Wild, if child.sex == Dam { Sire } else { Dam });
    let (dam, sire) = if child.sex == Dam { (file.genome(), mate) } else { (mate, file.genome()) };
    let mut seen_body = [false; 2];
    let mut seen_fin = [false; 2];
    for _ in 0..64 {
        let grandchild = Genome::offspring(dam, sire, Dam, &mut rng);
        assert!(grandchild.possible_child(dam, sire, Dam));
        let look = grandchild.appearance(Dam);
        let body = bodies.iter().position(|&body| Some(body) == look.body_contour).unwrap();
        let fin = contours.iter().position(|&c| Some(c) == look.fin_contours[3]).unwrap();
        assert_eq!(look.fin_ray(3, 14), Some([[0, 0], bends[fin]]));
        assert_eq!(look.fin_ray_bend(3, 14), Some(bends[fin]));
        let mut wrong = grandchild.genotype();
        wrong.set_fin_ray_bend(3, 14, Some(bends[1 - fin]));
        assert!(!wrong.build().unwrap().possible_child(dam, sire, Dam));
        seen_body[body] = true;
        seen_fin[fin] = true;
    }
    assert_eq!(seen_body, [true, true]);
    assert_eq!(seen_fin, [true, true]);
}

#[test]
fn body_and_bend_edits_are_optional_and_reject_malformed_records() {
    let original = Genome::founder(Strain::Wild, Dam);
    let legacy = serde_json::to_value(original.genotype()).unwrap();
    assert!(legacy["selection"].get("body_contour").is_none());
    assert!(legacy["selection"].get("fin_ray_bends").is_none());
    let restored: GenotypeSpec = serde_json::from_value(legacy).unwrap();
    assert_eq!(restored.build().unwrap(), original);
    let mut spec = restored;
    spec.set_fin_ray_bend(5, 0, Some([5, 6]));
    spec.set_fin_ray_bend(0, 15, Some([5, 6]));
    assert_eq!(spec.build().unwrap(), original);
    let mut body = [[[0, 0]; 9]; 2];
    body[0][0] = [i32::MIN, i32::MAX];
    spec.set_body_contour(Some(body));
    spec.set_fin_ray_bend(2, 14, Some([i32::MIN, i32::MAX]));
    let encoded = serde_json::to_value(spec).unwrap();
    let restored: GenotypeSpec = serde_json::from_value(encoded.clone()).unwrap();
    assert_eq!(restored, spec);
    assert_eq!(restored.build().unwrap().appearance(Dam).body_contour, Some(body));
    assert_eq!(restored.build().unwrap().exchange_version(), 15);
    for bad in [
        serde_json::json!([[5, 0, [[1, 2], [1, 2]]]]),
        serde_json::json!([[0, 15, [[1, 2], [1, 2]]]]),
        serde_json::json!([[0, 0, [[0, 0], [0, 0]]]]),
        serde_json::json!([[0, 0, [[1, 2], [1, 2]]], [0, 0, [[2, 3], [2, 3]]]]),
    ] {
        let mut invalid = encoded.clone();
        invalid["selection"]["fin_ray_bends"] = bad;
        assert!(serde_json::from_value::<GenotypeSpec>(invalid).is_err());
    }
    spec.set_body_contour(None);
    assert_eq!(spec.build().unwrap().exchange_version(), 15);
    spec.set_fin_contour(2, None);
    assert_eq!(spec.build().unwrap(), original);
    spec.set_body_contour(Some(body));
    assert_eq!(spec.build().unwrap().exchange_version(), 15);
    spec.set_body_contour(None);
    assert_eq!(spec.build().unwrap(), original);
}

#[test]
fn fin_rays_follow_the_parental_contour_and_survive_both_exchange_formats() {
    use crate::breeding_room::{BreedingRoom, FishFile, RoeError};
    let mut room = BreedingRoom::default();
    room.set_nursery_owner("Marina").unwrap();
    let mut rng = StdRng::seed_from_u64(42);
    let contours = [
        [[0, 0], [-420, 290], [-510, 0], [-400, -310]],
        [[0, 0], [-610, 230], [-740, 0], [-550, -170]],
    ];
    let offsets = [[[12, -6], [-28, 4]], [[-8, 24], [8, 8]]];
    for (i, sex) in [Dam, Sire].into_iter().enumerate() {
        let mut spec = GenotypeSpec::from_strain(Strain::Wild, sex);
        spec.set_fin_contour(4, Some(contours[i]));
        spec.set_fin_ray(4, 8, Some(offsets[i]));
        spec.set_fin_ray(4, 14, Some(offsets[i]));
        if sex == Dam {
            spec.set_fin_ray(4, 0, Some([[0, 0], [-100_000, 2]]));
        }
        let id = room.create_founder("Fan", spec.build().unwrap()).unwrap();
        room.select(id).unwrap();
    }
    let brood = room.cross_with_count(3, &mut rng).unwrap();
    let first = room.broods[brood].first;
    let child = room.fish(first).unwrap();
    assert_eq!(child.look().fin_ray(4, 8), Some([[2, 9], [-10, 6]]));
    assert_eq!(child.look().fin_ray(4, 14), Some([[2, 9], [-10, 6]]));
    assert_eq!(child.look().fin_ray(4, 0), Some([[0, 0], [-100_000, 2]]));
    assert_eq!(child.look().fin_ray(4, 1), None);
    assert!(room.valid());

    let mut fsh = room.export_fsh(first).unwrap().encode().unwrap();
    let mut roe = room.export_roe(brood, false).unwrap().encode().unwrap();
    assert!(fsh.starts_with(b"GGFSH 14\n"));
    assert!(roe.starts_with(b"GGROE 13\n"));
    let FishFile::Fsh(file) = FishFile::decode(&fsh).unwrap() else { panic!() };
    let FishFile::Roe(fry) = FishFile::decode(&roe).unwrap() else { panic!() };
    assert_eq!(file.genome(), child.genome);
    let mut recipient = BreedingRoom::default();
    let received = recipient.import_roe(fry).unwrap();
    assert_eq!(recipient.fish(received.start).unwrap().genome, child.genome);
    fsh[7] = b'2';
    roe[7] = b'1';
    for bytes in [&fsh, &roe] {
        assert!(matches!(FishFile::decode(bytes), Err(RoeError::Version)));
    }

    let mate = Genome::founder(Strain::Wild, if child.sex == Dam { Sire } else { Dam });
    let (dam, sire) = if child.sex == Dam { (file.genome(), mate) } else { (mate, file.genome()) };
    let mut seen = [false; 2];
    for _ in 0..32 {
        let grandchild = Genome::offspring(dam, sire, Dam, &mut rng);
        assert!(grandchild.possible_child(dam, sire, Dam));
        let look = grandchild.appearance(Dam);
        let i = contours.iter().position(|&c| Some(c) == look.fin_contours[4]).unwrap();
        assert_eq!(look.fin_ray(4, 8), Some(offsets[i]));
        assert_eq!(look.fin_ray(4, 14), Some(offsets[i]));
        let mut wrong = grandchild.genotype();
        wrong.set_fin_ray(4, 8, Some(offsets[1 - i]));
        assert!(!wrong.build().unwrap().possible_child(dam, sire, Dam));
        seen[i] = true;
    }
    assert_eq!(seen, [true, true]);
}

#[test]
fn fin_ray_reset_restores_the_original_file_and_rejects_bad_indices() {
    let original = Genome::founder(Strain::Wild, Dam);
    let mut spec = original.genotype();
    let change = [[-50, 40], [4, 58]];
    spec.set_fin_ray(0, 15, Some(change));
    spec.set_fin_ray(5, 0, Some(change));
    assert_eq!(spec.build().unwrap(), original);
    for fin in 0..5 {
        spec.set_fin_contour(fin, Some([[0, 0], [100, 40], [50, 80], [25, 30]]));
        for ray in 0..15 {
            spec.set_fin_ray(fin, ray, Some(change));
        }
    }
    let encoded = serde_json::to_value(spec).unwrap();
    let restored: GenotypeSpec = serde_json::from_value(encoded.clone()).unwrap();
    assert_eq!(restored, spec);
    for i in [0, 1] {
        let mut invalid = encoded.clone();
        invalid["selection"]["fin_rays"][0][i] = serde_json::json!(15);
        assert!(serde_json::from_value::<GenotypeSpec>(invalid).is_err());
    }
    spec.set_fin_ray(1, 0, None);
    let look = spec.build().unwrap().appearance(Dam);
    assert_eq!(look.fin_ray(1, 0), None);
    assert_eq!(look.fin_ray(1, 1), Some(change));
    for i in 0..5 {
        spec.set_fin_contour(i, None);
    }
    assert_eq!(spec.build().unwrap(), original);
    assert!(serde_json::to_value(spec).unwrap()["selection"].get("fin_rays").is_none());
}

#[test]
fn extended_shape_decorative_spots_mix_within_a_region_and_keep_parental_copies() {
    let mut dam = Genome::founder(Strain::Wild, Dam).genotype();
    let mut sire = Genome::founder(Strain::Wild, Sire).genotype();
    let a = DecorativeSpot {
        region: ColorRegion::Tail,
        center: [10, 90],
        radii: [60, 2],
        rgb: [220, 100, 8],
    };
    let b = DecorativeSpot {
        region: ColorRegion::Tail,
        center: [70, 30],
        radii: [20, 6],
        rgb: [180, 130, 210],
    };
    let c = DecorativeSpot { region: ColorRegion::Dorsal, ..b };
    assert!(dam.set_spot(0, Some(a)) && sire.set_spot(0, Some(b)));
    assert!(dam.set_spot(1, Some(a)) && sire.set_spot(1, Some(c)));
    assert!(dam.set_spot(4, Some(a)) && sire.set_spot(5, Some(c)));
    let (dam, sire) = (dam.build().unwrap(), sire.build().unwrap());
    let mut rng = StdRng::seed_from_u64(42);
    let child = Genome::offspring(dam, sire, Sire, &mut rng);
    assert!(child.possible_child(dam, sire, Sire));
    let mixed = DecorativeSpot {
        region: ColorRegion::Tail,
        center: [40, 60],
        radii: [40, 4],
        rgb: [200, 115, 109],
    };
    assert_eq!(
        child.appearance(Sire).spots,
        [Some(mixed), Some(a), None, None, Some(a), Some(c)]
    );
    let mut edited = child.genotype();
    assert!(edited.set_spot(0, None));
    assert!(!edited.build().unwrap().possible_child(dam, sire, Sire));
    let plain = Genome::founder(Strain::Wild, Dam);
    assert!((0..32).any(|_| {
        let fry = Genome::offspring(plain, child, Dam, &mut rng);
        fry.appearance(Dam).spots[1] == Some(c)
    }));
}

#[test]
fn extended_shape_decorative_spots_validate_each_copy_and_clear_cleanly() {
    let original = Genome::founder(Strain::Wild, Sire);
    let mut spec = original.genotype();
    let spot = DecorativeSpot {
        region: ColorRegion::Head,
        center: [100, 0],
        radii: [1, 60],
        rgb: [0, 100, 255],
    };
    assert!(!spec.set_spot(6, Some(spot)));
    assert!(!spec.set_spot(0, Some(DecorativeSpot { center: [101, 0], ..spot })));
    assert!(!spec.set_spot(0, Some(DecorativeSpot { radii: [0, 1], ..spot })));
    assert!(!spec.set_spot(0, Some(DecorativeSpot { radii: [2, 0], ..spot })));
    assert_eq!(spec.build().unwrap(), original);
    assert!(spec.set_spot(0, Some(spot)));
    let value = serde_json::to_value(spec.build().unwrap()).unwrap();
    for copy in 0..2 {
        let mut bad = value.clone();
        bad["selection"]["spots"][0][copy]["radii"][0] = serde_json::json!(0);
        assert!(!serde_json::from_value::<Genome>(bad).unwrap().valid());
    }
    assert!(spec.set_spot(0, None));
    let restored = spec.build().unwrap();
    assert_eq!(restored, original);
    assert!(serde_json::to_value(restored).unwrap()["selection"].get("spots").is_none());
}

#[test]
fn visual_measure_edits_set_both_copies_and_cross_by_parent() {
    let mut dam = Genome::founder(Strain::Wild, Dam).genotype();
    let mut sire = Genome::founder(Strain::Wild, Sire).genotype();
    dam.set_visual_measure(VisualMeasure::AnalScale, 80)
        .unwrap();
    sire.set_visual_measure(VisualMeasure::AnalScale, 150)
        .unwrap();
    assert_eq!(dam.visual_measure(VisualMeasure::AnalScale), [80, 80]);
    assert_eq!(sire.visual_measure(VisualMeasure::AnalScale), [150, 150]);
    let dam = dam.build().unwrap();
    let sire = sire.build().unwrap();
    let child = Genome::offspring(dam, sire, Sire, &mut StdRng::seed_from_u64(7));
    assert_eq!(
        child.genotype().visual_measure(VisualMeasure::AnalScale),
        [80, 150]
    );
    assert!(child.possible_child(dam, sire, Sire));
}

#[test]
fn old_genomes_default_new_fin_scales_to_neutral() {
    let mut value = serde_json::to_value(Genome::founder(Strain::Wild, Dam)).unwrap();
    value["morphology"]
        .as_object_mut()
        .unwrap()
        .remove("anal_scale");
    value["morphology"]
        .as_object_mut()
        .unwrap()
        .remove("pectoral_scale");
    value["morphology"]
        .as_object_mut()
        .unwrap()
        .remove("pelvic_scale");
    let loaded: Genome = serde_json::from_value(value).unwrap();
    assert_eq!(
        loaded.genotype().visual_measure(VisualMeasure::AnalScale),
        [100, 100]
    );
    assert_eq!(
        loaded
            .genotype()
            .visual_measure(VisualMeasure::PectoralScale),
        [100, 100]
    );
    assert_eq!(
        loaded.genotype().visual_measure(VisualMeasure::PelvicScale),
        [100, 100]
    );
}

#[test]
fn visual_measure_setter_rejects_values_outside_supported_ranges() {
    let mut spec = Genome::founder(Strain::Wild, Dam).genotype();
    let before = spec;
    for measure in VisualMeasure::ALL {
        let range = measure.range();
        for value in [range.start() - 1, range.end() + 1] {
            assert!(spec.set_visual_measure(measure, value).is_err());
            assert_eq!(spec, before);
        }
    }
}

#[test]
fn visual_measures_remain_valid_for_both_sexes_at_range_endpoints() {
    for sex in [Dam, Sire] {
        for &strain in Strain::ALL {
            let mut spec = Genome::founder(strain, sex).genotype();
            for upper in [false, true] {
                for measure in VisualMeasure::ALL {
                    let (lo, hi) = measure.range().into_inner();
                    spec.set_visual_measure(measure, if upper { hi } else { lo }).unwrap();
                }
                let look = spec.build().unwrap().appearance(sex);
                assert!(look.dorsal_length_pct > 0 && look.dorsal_height_pct > 0);
                assert_eq!(
                    [look.anal_scale_pct, look.pectoral_scale_pct, look.pelvic_scale_pct],
                    [if upper { 250 } else { 20 }; 3],
                );
            }
        }
    }
}

#[test]
fn visual_measures_inherit_each_shape_locus_and_validate_both_copies() {
    let mut dam = Genome::founder(Strain::Wild, Dam).genotype();
    let mut sire = Genome::founder(Strain::Wild, Sire).genotype();
    let shape = [
        VisualMeasure::HeadLength, VisualMeasure::HeadDepth, VisualMeasure::HeadWidth,
        VisualMeasure::BodyWidth, VisualMeasure::Peduncle, VisualMeasure::AnalSpread,
        VisualMeasure::PectoralSpread, VisualMeasure::PelvicSpread,
    ];
    let old = serde_json::to_value(dam.build().unwrap()).unwrap();
    assert!(old["morphology"].get("shape").is_none());
    let loaded: Genome = serde_json::from_value(old).unwrap();
    for (i, measure) in shape.into_iter().enumerate() {
        assert_eq!(loaded.genotype().visual_measure(measure), [100; 2]);
        dam.set_visual_measure(measure, 60 + i as u8).unwrap();
        sire.set_visual_measure(measure, 141 + i as u8).unwrap();
    }
    let (dam, sire) = (dam.build().unwrap(), sire.build().unwrap());
    let child = Genome::offspring(dam, sire, Sire, &mut StdRng::seed_from_u64(42));
    assert!(child.possible_child(dam, sire, Sire));
    let look = child.appearance(Sire);
    let expressed = [
        look.head_length_pct, look.head_depth_pct, look.head_width_pct,
        look.body_width_pct, look.peduncle_pct, look.anal_spread_pct,
        look.pectoral_spread_pct, look.pelvic_spread_pct,
    ];
    for (i, measure) in shape.into_iter().enumerate() {
        assert_eq!(child.genotype().visual_measure(measure), [60 + i as u8, 141 + i as u8]);
        assert_eq!(expressed[i], 101 + i as u8);
        let mut changed = child.genotype();
        changed.set_visual_measure(measure, 100).unwrap();
        assert!(!changed.build().unwrap().possible_child(dam, sire, Sire));
        for copy in 0..2 {
            let mut bad = serde_json::to_value(child).unwrap();
            bad["morphology"]["shape"][i][copy] = serde_json::json!(0);
            assert!(!serde_json::from_value::<Genome>(bad).unwrap().valid());
        }
    }
}

#[test]
fn visual_color_form_and_measure_values_remain_parental_in_crosses() {
    let mut mother = Genome::founder(Strain::Wild, Dam).genotype();
    let mut father = Genome::founder(Strain::Wild, Sire).genotype();
    mother.set_body_color([220, 180, 130]);
    mother.set_fin_color([240, 80, 20]);
    mother.set_tail_form(TailForm::Fan);
    mother
        .set_visual_measure(VisualMeasure::AnalScale, 75)
        .unwrap();
    father.set_body_color([80, 160, 220]);
    father.set_fin_color([20, 90, 240]);
    father.set_tail_form(TailForm::Spade);
    father
        .set_visual_measure(VisualMeasure::AnalScale, 160)
        .unwrap();
    let mother = mother.build().unwrap();
    let father = father.build().unwrap();
    let child = Genome::offspring(mother, father, Sire, &mut StdRng::seed_from_u64(41));
    assert!(child.possible_child(mother, father, Sire));
}

#[test]
fn workshop_cross1_tracks_the_two_chromosomes_and_preserves_genomes_on_reload() {
    let mut rng = StdRng::seed_from_u64(44);
    let rose = Genome::founder(Strain::WorkshopHalfBlackRedRose, Sex::Dam);
    let silverado = Genome::founder(Strain::WorkshopSilveradoRed, Sex::Sire);
    let daughter = Genome::offspring(rose, silverado, Sex::Dam, &mut rng);
    let son = Genome::offspring(rose, silverado, Sex::Sire, &mut rng);
    assert_eq!(daughter.genotype().rose_half_black, [true, false]);
    assert!(!daughter.genotype().silverado_red);
    assert_eq!(son.genotype().rose_half_black, [true, false]);
    assert!(son.genotype().silverado_red);
    let mut darkening = std::collections::BTreeSet::new();
    let mut plain = 0;
    for _ in 0..64 {
        let grandson = Genome::offspring(daughter, son, Sex::Sire, &mut rng);
        assert!(grandson.possible_child(daughter, son, Sex::Sire));
        let look = grandson.appearance(Sex::Sire);
        assert!(grandson.genotype().silverado_red && look.silverado_red);
        assert!(!grandson.genotype().rose_half_black[1]);
        if grandson.genotype().rose_half_black[0] {
            assert!(look.ornaments & HALF_BLACK != 0);
            darkening.insert(look.half_black_strength);
        } else {
            assert_eq!(look.ornaments & HALF_BLACK, 0);
            plain += 1;
        }
        let loaded: Genome =
            serde_json::from_str(&serde_json::to_string(&grandson).unwrap()).unwrap();
        assert_eq!(loaded, grandson);
        assert_eq!(loaded.genotype().build().unwrap(), grandson);
        let backcross = Genome::offspring(rose, grandson, Sex::Sire, &mut rng);
        assert_eq!(backcross.genotype().rose_half_black, [true, false]);
        assert!(backcross.genotype().silverado_red);
    }
    assert!(plain > 0 && darkening.len() > 1);
}

#[test]
fn khoo_parental_fans_have_separate_palettes_and_the_inherited_pigments_mix() {
    let mother = Genome::founder(Strain::Variegated, Dam);
    let father = Genome::founder(Strain::Variegated, Sire);
    let dam = mother.appearance(Dam);
    let sire = father.appearance(Sire);
    assert!(sire.fin[0].saturating_sub(sire.fin[2]) > 75);
    assert!(dam.fin[2].saturating_sub(dam.fin[0]) > 12);
    assert!(
        sire.dorsal
            .is_some_and(|d| d[0] < sire.fin[0] && d[2] > sire.fin[2])
    );
    assert!(dam.ornaments & VAR != 0 && sire.ornaments & VAR != 0);
    assert_eq!(dam.tail_form, TailForm::Round);
    assert!(dam.tail_length < sire.tail_length * 2 / 3);

    let wild = Genome::founder(Strain::Wild, Dam);
    let mut rng = StdRng::seed_from_u64(1999);
    let son = Genome::offspring(wild, father, Sire, &mut rng);
    let mixed = son.appearance(Sire);
    assert!(mixed.fin[0] < sire.fin[0] && mixed.fin[2] > sire.fin[2]);
    let saved: Genome = serde_json::from_str(&serde_json::to_string(&son).unwrap()).unwrap();
    assert_eq!(saved.appearance(Sire), mixed);
}

#[test]
fn khoo_allele_notation_and_recombination_parameter_follow_the_paternal_chromosome() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let mut rng = StdRng::seed_from_u64(431);
    for (mother, father, x_allele, y_allele) in [
        (Strain::Variegated, Strain::Wild, "X(Var,", "Y(Var⁺,"),
        (Strain::Wild, Strain::Variegated, "X(Var⁺,", "Y(Var,"),
    ] {
        let dam = Genome::founder(mother, Dam);
        let sire = Genome::founder(father, Sire);
        let daughter = Genome::offspring(dam, sire, Dam, &mut rng);
        let son = Genome::offspring(dam, sire, Sire, &mut rng);
        let formula = son.genotype_description(Sire);
        assert!(
            formula.contains(x_allele) && formula.contains(y_allele),
            "{formula}"
        );
        let f1 = forecast(dam, sire);
        assert!(
            f1.iter()
                .any(|r| r.contains("дочери 100%") && r.contains("сыновья 100%"))
        );
        let f2 = forecast(daughter, son);
        assert!(f2.iter().any(|r| r.contains("1,9%") && r.contains("Var")));
    }
}

#[test]
fn a_hidden_carrier_can_look_identical_but_cannot_be_invented_in_a_saved_pedigree() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let mut rng = StdRng::seed_from_u64(1947);
    let mother = Genome::founder(Strain::Wild, Dam);
    let father = Genome::founder(Strain::Wild, Sire);
    let son = Genome::offspring(mother, father, Sire, &mut rng);
    let forged = son.with_blond_locus(Locus(0, 1));
    assert_eq!(forged.appearance(Sire), son.appearance(Sire));
    assert!(!forged.possible_child(mother, father, Sire));
    assert!(!son.with_blond_locus(Locus(0, 4)).valid());
    let blond = Genome::founder(Strain::Blond, Dam);
    let prediction = forecast(blond, forged);
    assert!(
        prediction
            .iter()
            .any(|r| r.contains("blond") && r.contains("дочери 50%") && r.contains("сыновья 50%"))
    );
}

#[test]
fn blond_hides_the_y_linked_dorsal_spot_and_crossing_back_restores_it() {
    let mut rng = StdRng::seed_from_u64(45);
    let blond = Genome::founder(Strain::Blond, Dam);
    let marked = Genome::founder(Strain::Maculatus, Sire);
    let wild = Genome::founder(Strain::Wild, Dam);
    assert_ne!(marked.appearance(Sire).ornaments & MACULATUS, 0);
    let f1_son = Genome::offspring(blond, marked, Sire, &mut rng);
    let hidden = (0..50)
        .map(|_| Genome::offspring(blond, f1_son, Sire, &mut rng))
        .find(|f| f.appearance(Sire).blond)
        .unwrap();
    assert_eq!(hidden.appearance(Sire).ornaments & MACULATUS, 0);
    let recovered = Genome::offspring(wild, hidden, Sire, &mut rng);
    assert_ne!(recovered.appearance(Sire).ornaments & MACULATUS, 0);
    let daughter = Genome::offspring(wild, hidden, Dam, &mut rng);
    assert_eq!(daughter.appearance(Dam).ornaments & MACULATUS, 0);
    assert!(!recovered.possible_child(wild, hidden, Dam));
}

#[test]
fn reciprocal_var_crosses_have_opposite_rare_classes_in_f2() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let mut rng = StdRng::seed_from_u64(1999);
    for (mother, father, rare_sex) in [
        (Strain::Variegated, Strain::Wild, Dam),
        (Strain::Wild, Strain::Variegated, Sire),
    ] {
        let dam = Genome::founder(mother, Dam);
        let sire = Genome::founder(father, Sire);
        let sister = Genome::offspring(dam, sire, Dam, &mut rng);
        let brother = Genome::offspring(dam, sire, Sire, &mut rng);
        assert_ne!(sister.appearance(Dam).ornaments & VAR, 0);
        assert_ne!(brother.appearance(Sire).ornaments & VAR, 0);
        let forecast = forecast(sister, brother);
        let row = forecast.iter().find(|row| row.contains("Var")).unwrap();
        let a = row.find("99,05%").unwrap();
        let b = row.find("50,95%").unwrap();
        assert_eq!(a < b, rare_sex == Dam, "{row}");
        let mut plain = [0; 2];
        for _ in 0..4000 {
            for sex in [Dam, Sire] {
                let fry = Genome::offspring(sister, brother, sex, &mut rng);
                assert!(fry.possible_child(sister, brother, sex));
                plain[sex.slot()] += usize::from(fry.appearance(sex).ornaments & VAR == 0);
            }
        }
        assert!((12..72).contains(&plain[rare_sex.slot()]), "{plain:?}");
        assert!(
            (1780..2180).contains(&plain[1 - rare_sex.slot()]),
            "{plain:?}"
        );
    }
}

#[test]
fn malinka_returns_in_grandsons_of_an_unmarked_daughter() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let mut rng = StdRng::seed_from_u64(1970);
    let dam = Genome::founder(Strain::MoscowVeil, Dam);
    let sire = Genome::founder(Strain::Malinka, Sire);
    assert_ne!(sire.appearance(Sire).ornaments & MALINKA, 0);
    let sister = Genome::offspring(dam, sire, Dam, &mut rng);
    let brother = Genome::offspring(dam, sire, Sire, &mut rng);
    assert_eq!(sister.appearance(Dam).ornaments & MALINKA, 0);
    assert_eq!(brother.appearance(Sire).ornaments & MALINKA, 0);
    let marked = (0..400)
        .map(|_| Genome::offspring(sister, sire, Sire, &mut rng))
        .filter(|f| f.appearance(Sire).ornaments & MALINKA != 0)
        .count();
    assert!((155..245).contains(&marked));
    let row = forecast(sister, sire)
        .into_iter()
        .find(|r| r.contains("Малинка"))
        .unwrap();
    assert!(row.contains("0%") && row.contains("50%"));
}

#[test]
fn two_indistinguishable_silver_lines_have_a_uniform_double_heterozygous_f1() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let mut rng = StdRng::seed_from_u64(575);
    let dam = Genome::founder(Strain::SilverA, Dam);
    let sire = Genome::founder(Strain::SilverB, Sire);
    assert_eq!(
        dam.appearance(Dam),
        Genome::founder(Strain::SilverB, Dam).appearance(Dam)
    );
    assert_eq!(dam.background_formula(), "MM GG EE xx");
    assert_eq!(sire.background_formula(), "MM GG ee XX");
    assert_eq!(dam.background_name(), Some("Серебряный"));
    for sex in [Dam, Sire] {
        let fry = Genome::offspring(dam, sire, sex, &mut rng);
        assert_eq!(fry.background_formula(), "MM GG Ee Xx");
        assert_eq!(fry.background_name(), None);
    }
    assert!(
        forecast(dam, sire)
            .iter()
            .any(|r| r.contains("MM GG Ee Xx") && r.contains("100%"))
    );
}

#[test]
fn video_cross_yields_six_genotype_classes_and_the_dosages_in_its_slides() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let sire = Genome::founder(Strain::MoscowBlack, Sire);
    let dam = Genome::founder(Strain::HalfBlackWhite, Dam);
    assert_eq!(sire.background_formula(), "MM Gg ee xx");
    assert_eq!(dam.background_formula(), "MM Gg Ee xx");
    let rows = forecast(dam, sire);
    for (middle, probability) in [
        ("GG Ee", "12,5%"),
        ("GG ee", "12,5%"),
        ("Gg Ee", "25%"),
        ("Gg ee", "25%"),
        ("gg Ee", "12,5%"),
        ("gg ee", "12,5%"),
    ] {
        assert!(
            rows.iter()
                .any(|r| r.contains(&format!("MM {middle} xx")) && r.contains(probability)),
            "{rows:?}"
        );
    }
    let silver = Genome::founder(Strain::SilverA, Dam);
    assert!(!silver.possible_child(dam, sire, Dam));
}

#[test]
fn a_partial_background_forecast_shows_only_loci_known_in_both_parents() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let mut dam = Genome::founder(Strain::Flamenco, Dam).genotype();
    let mut sire = Genome::founder(Strain::Wild, Sire).genotype();
    dam.background = [
        [None; 2],
        [Some(false), Some(true)],
        [Some(true), None],
        [None; 2],
    ];
    sire.background[1] = [Some(false), Some(true)];
    let dam = dam.build().unwrap();
    let rows = forecast(dam, sire.build().unwrap());

    assert!(
        rows.iter().any(|r| r.contains("фон неизвестен")),
        "{rows:?}"
    );
    for (genotype, probability) in [("GG", 25), ("Gg", 50), ("gg", 25)] {
        assert!(
            rows.contains(&format!("{genotype} — {probability}%")),
            "{rows:?}"
        );
    }
    assert!(
        !rows
            .iter()
            .any(|r| r.starts_with("MM") || r.starts_with("Ee"))
    );
    assert!(rows.iter().any(|r| r.contains("оценённые по внешности")));

    sire.background[1] = [Some(true); 2];
    assert!(!sire.has_estimated_background_at(1));
    assert!(sire.has_estimated_background_at(2));
    assert!(
        !forecast(dam, sire.build().unwrap())
            .iter()
            .any(|r| r.contains("оценённые по внешности"))
    );
}

#[test]
fn all_sixteen_author_backgrounds_have_the_original_table_names() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let expected = [
        "Серый",
        "Серебряный",
        "Серебряный",
        "Синий",
        "Оранжевый",
        "Красный",
        "Жёлтый",
        "Дымчатый",
        "Светлый",
        "Светлый",
        "Светлый",
        "Супер светлый",
        "Светлый",
        "Супер светлый",
        "Супер светлый",
        "Прозрачный",
    ];
    for (mask, name) in expected.into_iter().enumerate() {
        let doses = [8, 4, 2, 1].map(|bit| if mask & bit == 0 { 0 } else { 2 });
        assert_eq!(background::Background::known(doses).name(), Some(name));
    }
    assert!(
        Genome::founder(Strain::Flamenco, Sire)
            .background_name()
            .is_none()
    );
}

#[test]
fn the_table_endpoints_open_all_eighty_one_f2_genotypes_in_an_actual_cross() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let mut rng = StdRng::seed_from_u64(81);
    let dam = Genome::founder(Strain::BackgroundGrey, Dam);
    let sire = Genome::founder(Strain::BackgroundClear, Sire);
    let daughter = Genome::offspring(dam, sire, Dam, &mut rng);
    let son = Genome::offspring(dam, sire, Sire, &mut rng);
    assert_eq!(daughter.background_formula(), "Mm Gg Ee Xx");
    let counts = forecast(daughter, son);
    assert_eq!(
        counts
            .iter()
            .filter(|r| r.starts_with("MM ") || r.starts_with("Mm ") || r.starts_with("mm "))
            .count(),
        81
    );
    assert!(
        counts
            .iter()
            .any(|r| r.contains("mm gg ee xx") && r.contains("0,390625%"))
    );
    assert_ne!(
        dam.appearance(Dam).body,
        Genome::founder(Strain::BackgroundClear, Dam)
            .appearance(Dam)
            .body
    );
}

#[test]
fn siblings_from_the_carpet_family_can_be_selected_for_both_goals() {
    let mut rng = StdRng::seed_from_u64(184);
    let dam = Genome::founder(Strain::Carpet, Dam);
    let fixed = Genome::founder(Strain::CarpetFixed, Dam);
    let sire = Genome::founder(Strain::BroadFan, Sire);
    let mut broad_carpet = None;
    let mut unpatterned = false;
    for _ in 0..120 {
        let fry = Genome::offspring(dam, sire, Sire, &mut rng);
        let a = fry.appearance(Sire);
        if a.ornaments & CARPET != 0 && a.tail_angle >= 75 && a.tail_quality >= 60 {
            broad_carpet = Some(fry);
        }
        unpatterned |= a.ornaments & CARPET == 0;
        let other = Genome::offspring(fixed, sire, Sire, &mut rng).appearance(Sire);
        assert_ne!(other.ornaments & CARPET, 0);
        assert!(other.tail_angle < 75 && other.tail_quality < 60);
    }
    assert!(unpatterned);
    let son = broad_carpet.unwrap();
    let backcross = (0..120).map(|_| Genome::offspring(dam, son, Sire, &mut rng));
    assert!(backcross.into_iter().any(|f| {
        let a = f.appearance(Sire);
        a.ornaments & CARPET != 0 && a.tail_angle >= 75 && a.tail_quality >= 60
    }));
}

#[test]
fn pearl_uses_the_same_marking_on_three_different_visible_backgrounds() {
    let _locale = guppy_garden::localization::scoped_language(guppy_garden::localization::Language::Russian);
    let fish = [Strain::PearlLemon, Strain::PearlGold, Strain::PearlGrey]
        .map(|s| Genome::founder(s, Sire).appearance(Sire));
    for a in fish {
        assert_ne!(a.ornaments & PEARL, 0);
        assert!(a.description().contains("перламутр"));
        assert!((30..=45).contains(&a.tail_length));
    }
    assert_ne!(fish[0].body, fish[1].body);
    assert_ne!(fish[0].body, fish[2].body);
    assert_ne!(fish[1].body, fish[2].body);
}

#[test]
fn the_historical_lines_pass_their_visible_regions_through_the_recorded_pairs() {
    let mut rng = StdRng::seed_from_u64(2005);
    let moscow = Genome::founder(Strain::MoscowBlue, Dam);
    let pearl = Genome::founder(Strain::YellowPearl, Sire);
    let daughter = Genome::offspring(moscow, pearl, Dam, &mut rng);
    let marlboro = Genome::founder(Strain::Marlboro, Sire);
    for sex in [Dam, Sire] {
        assert!((0..36).any(|_| {
            let fry = Genome::offspring(daughter, marlboro, sex, &mut rng);
            fry.appearance(sex).ornaments & GOLD_PEDUNCLE != 0
        }));
    }
    let flamenco = Genome::founder(Strain::Flamenco, Sire);
    let green = Genome::founder(Strain::GreenDelta, Dam);
    assert_ne!(
        Genome::offspring(green, flamenco, Sire, &mut rng)
            .appearance(Sire)
            .ornaments
            & STREAKS,
        0
    );
}

#[test]
fn gulfstream_starting_pair_keeps_the_short_soft_caudal_outlines_of_photos_one_and_two() {
    let dam = Genome::founder(Strain::MoscowBlue, Dam).appearance(Dam);
    let sire = Genome::founder(Strain::YellowPearl, Sire).appearance(Sire);
    for fish in [dam, sire] {
        assert!((30..=48).contains(&fish.tail_length));
        assert!(fish.tail_edge >= 0);
    }
    assert!(sire.body[2] > 155 && sire.fin[0] > sire.fin[2] + 50);
    assert_ne!(sire.ornaments & GOLD_PEDUNCLE, 0);
}

#[test]
fn all_thirteen_reference_forms_breed_true_and_two_swords_segregate_in_f2() {
    let mut rng = StdRng::seed_from_u64(2007);
    assert_eq!(TailForm::ALL.len(), 13);
    for &form in TailForm::ALL {
        let dam = Genome::form_founder(form, Dam);
        let sire = Genome::form_founder(form, Sire);
        assert_eq!(sire.appearance(Sire).tail_form, form);
        assert_eq!(
            Genome::offspring(dam, sire, Dam, &mut rng)
                .appearance(Dam)
                .tail_form,
            form
        );
    }
    let lower = Genome::form_founder(TailForm::LowerSword, Dam);
    let upper = Genome::form_founder(TailForm::UpperSword, Sire);
    let daughter = Genome::offspring(lower, upper, Dam, &mut rng);
    let son = Genome::offspring(lower, upper, Sire, &mut rng);
    let mut types = std::collections::HashSet::new();
    for _ in 0..120 {
        types.insert(
            Genome::offspring(daughter, son, Sire, &mut rng)
                .appearance(Sire)
                .tail_form,
        );
    }
    assert!(types.contains(&TailForm::UpperSword) && types.contains(&TailForm::LowerSword));
    let triangle = Genome::form_founder(TailForm::Triangle, Sire).appearance(Sire);
    assert_eq!(
        (
            triangle.tail_length,
            triangle.tail_angle,
            triangle.tail_edge
        ),
        (80, 70, 0)
    );
    let fan = Genome::form_founder(TailForm::Fan, Sire).appearance(Sire);
    assert_eq!(
        (fan.tail_length, fan.tail_angle, fan.tail_edge),
        (80, 90, 1)
    );
}

#[test]
fn founders_saved_before_the_translucent_body_annotation_remain_valid() {
    for strain in [
        Strain::RedEndler,
        Strain::RedKoiAlbino,
        Strain::GoldenLace,
        Strain::DragonSnakeskinRibbon,
        Strain::AlbinoYellowMetalLace,
        Strain::WildShortKoiRibbon,
        Strain::SkyBlueAlbino,
        Strain::PinkAlbino,
        Strain::YellowCobraAlbino,
    ] {
        for sex in [Sex::Dam, Sex::Sire] {
            let current = Genome::founder(strain, sex);
            assert_ne!(
                current.appearance(sex).ornaments & SHEER_BODY,
                0,
                "{strain:?}"
            );
            let mut saved = serde_json::to_value(current).unwrap();
            saved["selection"]["surface_patterns"][0] = serde_json::json!([0, 0]);
            let original: Genome = serde_json::from_value(saved.clone()).unwrap();
            assert!(
                original.valid() && original.matches_founder_loci(current),
                "{strain:?}"
            );
            assert_eq!(
                original.appearance(sex).ornaments & SHEER_BODY,
                0,
                "{strain:?}"
            );

            saved["selection"]["surface_patterns"][2] = serde_json::json!([1, 1]);
            let unrelated: Genome = serde_json::from_value(saved).unwrap();
            assert!(!unrelated.matches_founder_loci(current), "{strain:?}");
        }
    }
}

#[test]
fn every_founder_can_cross_and_offspring_survive_serialization_and_parentage_validation() {
    let mut rng = StdRng::seed_from_u64(2026);
    for &dam_line in Strain::ALL {
        let dam = Genome::founder(dam_line, Dam);
        assert!(dam.valid(), "invalid founder dam: {dam_line:?}");
        for &sire_line in Strain::ALL {
            let sire = Genome::founder(sire_line, Sire);
            assert!(
                sire.valid(),
                "invalid founder sire: {sire_line:?}; selection={}, morphology={}, secondary marks={:?}, Y markers=({}, {})",
                sire.selection.valid(),
                sire.morphology.valid(),
                sire.chromosomes.1,
                sire.y_maculatus,
                sire.y_silverado_red,
            );
            for sex in [Dam, Sire] {
                let fry = Genome::offspring(dam, sire, sex, &mut rng);
                let decoded: Genome =
                    serde_json::from_str(&serde_json::to_string(&fry).unwrap()).unwrap();
                assert!(decoded.valid() && decoded.possible_child(dam, sire, sex));
                assert_eq!(decoded.appearance(sex), fry.appearance(sex));
            }
        }
    }
}
