//! One-off visual audit export: adult side portraits of every catalogue line.
//! Writes PNGs and a manifest only when GUPPY_VISUAL_AUDIT_DIR is set.

use crate::fish_art::{BroodAge, line_portrait_at_age, line_portrait_limit};
use bevy_egui::egui::{self, ColorImage, Context, Rect, vec2};
use guppy_garden::{
    Sex,
    lineage::{Genome, Strain},
};

#[test]
fn visual_audit_exports_every_catalogue_portrait() {
    let Ok(dir) = std::env::var("GUPPY_VISUAL_AUDIT_DIR") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    std::fs::create_dir_all(&dir).unwrap();
    let view = vec2(420., 220.);
    let rect = Rect::from_min_size(egui::Pos2::ZERO, view);
    let mut manifest = Vec::new();
    for (index, &strain) in Strain::ALL.iter().enumerate() {
        for sex in [Sex::Sire, Sex::Dam] {
            let look = Genome::founder(strain, sex).appearance(sex);
            let size = (view.x * 0.31)
                .min(view.y * 0.74)
                .min(line_portrait_limit(sex, look, view) * 0.90);
            // A fresh context per portrait keeps every skin in textures_delta.
            let out = Context::default().run(Default::default(), |ctx| {
                let painter = ctx
                    .layer_painter(egui::LayerId::background())
                    .with_clip_rect(rect);
                line_portrait_at_age(&painter, sex, look, rect.center(), size, 0., BroodAge::ADULT);
            });
            let image = super::rasterized(&out, [420, 220]);
            let key = format!("{strain:?}");
            let sex_name = if sex == Sex::Sire { "sire" } else { "dam" };
            let file = format!("{index:03}-{key}-{sex_name}.png");
            save(&dir.join(&file), &image);
            manifest.push(serde_json::json!({
                "index": index,
                "key": key,
                "label": strain.label(),
                "sex": sex_name,
                "file": file,
            }));
        }
    }
    std::fs::write(
        dir.join("manifest.json"),
        serde_json::to_vec_pretty(&manifest).unwrap(),
    )
    .unwrap();
}

fn save(path: &std::path::Path, image: &ColorImage) {
    let rgba: Vec<u8> = image
        .pixels
        .iter()
        .flat_map(|pixel| pixel.to_srgba_unmultiplied())
        .collect();
    image::save_buffer(
        path,
        &rgba,
        image.width() as u32,
        image.height() as u32,
        image::ColorType::Rgba8,
    )
    .expect("save audit portrait");
}
