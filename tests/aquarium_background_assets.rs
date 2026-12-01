#![cfg(feature = "desktop")]

use std::{collections::BTreeSet, fs, path::Path};

const SIZES: [(u32, u32); 14] = [
    (540, 960),
    (1024, 768),
    (1200, 900),
    (1280, 960),
    (1280, 1024),
    (1360, 768),
    (1366, 768),
    (1440, 900),
    (1440, 1080),
    (1600, 900),
    (1600, 1024),
    (1680, 720),
    (1680, 1050),
    (1920, 1080),
];

#[test]
fn adaptive_backgrounds_cover_every_original_and_twenty_new_scenes() {
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/aquariums");
    let adaptive = assets.join("adaptive");
    let mut scene_count = 0;
    let mut originals = BTreeSet::from([String::from("planted-aquarium")]);

    for entry in fs::read_dir(&assets).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|extension| extension == "jpg") {
            originals.insert(path.file_stem().unwrap().to_str().unwrap().to_owned());
        }
    }
    let original_count = originals.len();

    for entry in fs::read_dir(&adaptive).unwrap() {
        let entry = entry.unwrap();
        if !entry.file_type().unwrap().is_dir() {
            continue;
        }
        let name = entry.file_name().into_string().unwrap();
        originals.remove(&name);
        scene_count += 1;

        let path = entry.path();
        assert_eq!(fs::read_dir(&path).unwrap().count(), SIZES.len(), "{name}");
        for (width, height) in SIZES {
            let variant = path.join(format!("{name}_{width}x{height}.jpg"));
            let dimensions = image::image_dimensions(&variant)
                .unwrap_or_else(|error| panic!("{}: {error}", variant.display()));
            assert_eq!(dimensions, (width, height), "{}", variant.display());
        }
    }

    assert!(originals.is_empty(), "missing originals: {originals:?}");
    assert_eq!(scene_count, original_count + 20);
}
