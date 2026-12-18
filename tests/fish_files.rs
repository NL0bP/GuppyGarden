use guppy_garden::{
    Sex,
    breeding_room::{BreedingRoom, FishFile, FshExchange, RoeError},
    lineage::{Genome, Strain},
};
use rand::{SeedableRng, rngs::StdRng};
use std::{fs, path::Path};

fn original_roe() -> Vec<u8> {
    let mut bytes = vec![0_u8; 1548];
    bytes[0] = 0x20;
    for (field, byte) in bytes[4..].iter_mut().zip(b"MAXINE MAXIS") {
        *field = byte.rotate_left(4);
    }
    bytes[0x26C] = 91;
    bytes
}

fn original_fsh(indices: &[u8]) -> Vec<u8> {
    let payload = 0xA0_usize;
    let frame = payload + 16 + 1528;
    let mut bytes = vec![0_u8; frame + 30];
    bytes[..4].copy_from_slice(&[0x1A, 0xAA, 0x55, 0x5A]);
    bytes[10..14].copy_from_slice(b"TEST");
    bytes[0x83..0x87].copy_from_slice(&(payload as u32).to_le_bytes());
    bytes[0x8B..0x8F].copy_from_slice(&(frame as u32).to_le_bytes());
    bytes[payload..payload + 4].copy_from_slice(&1528_u32.to_le_bytes());
    bytes[payload + 16..frame].copy_from_slice(&original_roe()[20..]);
    let width = indices.len() as u16 + 1;
    bytes[frame + 26..frame + 28].copy_from_slice(&width.to_le_bytes());
    bytes[frame + 28..frame + 30].copy_from_slice(&1_u16.to_le_bytes());
    bytes.extend_from_slice(&(indices.len() as u16).to_le_bytes());
    bytes.extend_from_slice(&(-1_i16).to_le_bytes());
    bytes.extend_from_slice(indices);
    let length = (bytes.len() - frame - 16) as u32;
    bytes[frame..frame + 4].copy_from_slice(&length.to_le_bytes());
    bytes
}

#[test]
fn original_files_expose_metadata_and_the_fsh_raster() {
    let FishFile::LegacyRoe(roe) = FishFile::decode(&original_roe()).unwrap() else {
        panic!("expected an original roe");
    };
    assert_eq!(roe.author(), "MAXINE MAXIS");
    assert!(roe.sterile());
    assert_eq!(roe.scale(), 91);

    let FishFile::LegacyFsh(fish) = FishFile::decode(&original_fsh(&[23, 16, 22])).unwrap() else {
        panic!("expected an original fsh");
    };
    assert_eq!(fish.name(), "TEST");
    assert_eq!(fish.scale(), roe.scale());
    assert_eq!(fish.image().size(), [4, 1]);
    assert_eq!(
        fish.image().rgba(),
        &[0, 0, 0, 0, 40, 0, 0, 255, 0, 0, 0, 255, 248, 248, 248, 255,]
    );
}

#[test]
fn original_files_reject_truncation_and_invalid_ranges() {
    assert!(FishFile::decode(&original_fsh(&[])).is_err());
    let mut fsh = original_fsh(&[23, 16, 22]);
    assert!(FishFile::decode(&fsh[..fsh.len() - 1]).is_err());
    fsh[0x8B..0x8F].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(FishFile::decode(&fsh).is_err());
    let mut roe = original_roe();
    roe[0x3C..0x3E].copy_from_slice(&64_i16.to_le_bytes());
    assert!(FishFile::decode(&roe).is_err());
    assert!(FishFile::accepts_extension("fish"));
    assert!(FishFile::accepts_extension("FSH"));
    assert!(FishFile::accepts_extension("ROE"));
    assert!(!FishFile::accepts_extension("png"));
}

fn sample_png() -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, 2, 1);
    encoder.set_color(png::ColorType::Rgba);
    let mut writer = encoder.write_header().unwrap();
    writer
        .write_image_data(&[245, 239, 226, 255, 20, 132, 197, 91])
        .unwrap();
    writer.finish().unwrap();
    bytes
}

fn distinctive_genome() -> Genome {
    let mut value = serde_json::to_value(Genome::founder(Strain::BackgroundGrey, Sex::Sire)).unwrap();
    let selection = &mut value["selection"];
    selection["body"] = serde_json::json!([[20, 131, 197], [20, 132, 197]]);
    selection["fin"] = serde_json::json!([[245, 239, 226], [245, 240, 226]]);
    selection["length"] = serde_json::json!([42, 69]);
    selection["quality"] = serde_json::json!([23, 86]);
    selection["fin_details"] = serde_json::json!({
        "markings": [[0, 0], [0, 0], [0, 0], [0, 0]],
        "dorsal": [[20, 131, 197], [20, 132, 197]],
        "caudal_accent": [[245, 239, 226], [245, 240, 226]],
    });
    serde_json::from_value(value).unwrap()
}

#[test]
fn native_fsh_reopens_with_exact_genome_and_translucent_snapshot() {
    let genome = distinctive_genome();
    let png = sample_png();
    let packet = FshExchange::new("Молочная", genome, Some(&png)).unwrap();
    let bytes = packet.encode().unwrap();
    assert!(bytes.starts_with(b"GGFSH 3\n"));
    let FishFile::Fsh(decoded) = FishFile::decode(&bytes).unwrap() else {
        panic!("expected a Guppy Garden fsh");
    };
    assert_eq!(decoded.name(), "Молочная");
    assert_eq!(decoded.genome(), genome);
    let image = decoded.image().unwrap().unwrap();
    assert_eq!(image.size(), [2, 1]);
    assert_eq!(image.rgba(), &[245, 239, 226, 255, 20, 132, 197, 91]);
    let mut previous_bytes = bytes.clone();
    previous_bytes[6] = b'1';
    let FishFile::Fsh(previous) = FishFile::decode(&previous_bytes).unwrap() else {
        panic!("expected a version 1 fish");
    };
    assert_eq!(previous.genome(), genome);

    let mut room = BreedingRoom::default();
    let pair = room.family().pair;
    let id = room.import_fsh(&decoded).unwrap();
    assert_eq!(room.family().pair, pair);
    assert!(room.valid());
    let reopened: BreedingRoom =
        serde_json::from_slice(&serde_json::to_vec(&room).unwrap()).unwrap();
    assert!(reopened.valid());
    assert_eq!(reopened.fish(id).unwrap().genome, genome);
    assert_eq!(reopened.name(id), format!("Молочная №{id}"));
    let saved = reopened.fsh_snapshot(id).unwrap();
    assert_eq!(saved.size(), image.size());
    assert_eq!(saved.rgba(), image.rgba());
}

#[test]
fn native_fsh_exports_only_fish_from_the_players_broods() {
    let mut room = BreedingRoom::default();
    let standard = room.family().pair[0];
    let genome = distinctive_genome();
    let designed = room.create_founder("Editor fish", genome).unwrap();
    let received_fish = room
        .import_fsh(&FshExchange::new("Received fish", genome, None).unwrap())
        .unwrap();

    let mut rng = StdRng::seed_from_u64(42);
    let mut sender = BreedingRoom::default();
    sender.set_nursery_owner("Marina").unwrap();
    let brood = sender.cross_with_count(2, &mut rng).unwrap();
    let received_roe = room
        .import_roe(sender.export_roe(brood, false).unwrap())
        .unwrap();

    let editor_export = room.export_fsh(designed).unwrap();
    assert_eq!(editor_export.genome(), genome);

    for (id, description) in [
        (standard, "standard fish"),
        (received_fish, "imported .fsh"),
        (received_roe.start, "imported .roe"),
    ] {
        assert_eq!(
            room.export_fsh(id).unwrap_err(),
            RoeError::FishNotBred,
            "exported {description}",
        );
    }

    room.select(received_fish).unwrap();
    let brood = room.cross_with_count(2, &mut rng).unwrap();
    let fry = room.broods[brood].first;
    let fish = room.fish(fry).unwrap();
    assert!(!fish.marked);
    let packet = room.export_fsh(fry).unwrap();
    assert_eq!(packet.name(), fish.name(fry));
    assert_eq!(packet.genome(), fish.genome);
}

#[test]
fn native_fsh_rejects_bad_snapshot_and_wrong_version() {
    let genome = distinctive_genome();
    assert!(FshExchange::new("A", genome, Some(b"not a PNG")).is_err());
    let unsupported = format!("GGFSH {}\n{{}}", u8::MAX);
    assert!(matches!(
        FishFile::decode(unsupported.as_bytes()),
        Err(RoeError::Version)
    ));
    let mut png = sample_png();
    png.truncate(png.len() - 5);
    assert!(FshExchange::new("A", genome, Some(&png)).is_err());
}

#[test]
fn extended_shape_spots_roundtrip_without_custom_dimensions() {
    use guppy_garden::lineage::{ColorRegion, DecorativeSpot};
    let mut spec = Genome::founder(Strain::Wild, Sex::Sire).genotype();
    for (i, region) in ColorRegion::ALL.into_iter().skip(1).enumerate() {
        let spot = DecorativeSpot {
            region,
            center: [10 * i as u8, 40],
            radii: [6, 9],
            rgb: [233, 255, 170],
        };
        assert!(spec.set_spot(i, Some(spot)));
    }
    let genome = spec.build().unwrap();
    let mut bytes = FshExchange::new("Spots", genome, None).unwrap().encode().unwrap();
    assert!(bytes.starts_with(b"GGFSH 8\n"));
    let FishFile::Fsh(file) = FishFile::decode(&bytes).unwrap() else { panic!("expected FSH") };
    assert_eq!(file.genome(), genome);
    bytes[6] = b'7';
    assert!(matches!(FishFile::decode(&bytes), Err(RoeError::Version)));
}

#[test]
fn extended_shape_fsh_roundtrips_and_rejects_downgraded_headers() {
    use guppy_garden::lineage::VisualMeasure;
    let stock = Genome::founder(Strain::Wild, Sex::Sire);
    for measure in VisualMeasure::ALL {
        let mut spec = stock.genotype();
        spec.set_visual_measure(measure, *measure.range().end()).unwrap();
        let edited = spec.build().unwrap();
        let mut bytes = FshExchange::new("Studio", edited, None).unwrap().encode().unwrap();
        assert!(bytes.starts_with(b"GGFSH 8\n"), "{measure:?}");
        let FishFile::Fsh(file) = FishFile::decode(&bytes).unwrap() else { panic!("expected FSH") };
        assert_eq!(file.genome(), edited);
        bytes[6] = b'7';
        assert!(matches!(FishFile::decode(&bytes), Err(RoeError::Version)));
    }
}

#[test]
#[ignore = "requires the original El-Fish installation next to Guppy Garden"]
fn original_installation_fish_and_eggs() {
    let game = Path::new(env!("CARGO_MANIFEST_DIR")).join("../ElFish");
    let exe = fs::read(game.join("ELFISH.EXE")).unwrap();
    let source = exe[0xF130..0xF400].chunks_exact(3);
    let FishFile::LegacyFsh(palette) =
        FishFile::decode(&original_fsh(&(16..=255).collect::<Vec<_>>())).unwrap()
    else {
        panic!("expected a legacy image");
    };
    for (rgb, rgba) in source.zip(palette.image().rgba()[4..].chunks_exact(4)) {
        assert_eq!(rgba, [rgb[0] * 4, rgb[1] * 4, rgb[2] * 4, 255]);
    }

    let mut counts = [0, 0];
    for file in fs::read_dir(game.join("FISH")).unwrap() {
        let path = file.unwrap().path();
        let name = path.file_name().unwrap().to_str().unwrap();
        let entry = match path.extension().and_then(|ext| ext.to_str()) {
            Some("FSH") => 0,
            Some("ROE") => 1,
            _ => continue,
        };
        let result = FishFile::decode(&fs::read(&path).unwrap());
        match (entry, name, result) {
            (0, _, Ok(FishFile::LegacyFsh(_))) | (1, _, Ok(FishFile::LegacyRoe(_))) => {
                counts[entry] += 1
            }
            (1, "DRAGON.ROE", Err(RoeError::InvalidFile)) => (),
            (_, _, result) => panic!("{name}: {result:?}"),
        }
    }
    assert_eq!(counts, [13, 278]);
}
