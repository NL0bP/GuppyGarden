use super::*;
use bevy_egui::egui::{Pos2, TextureId};
use image::{GrayImage, imageops};
use std::sync::OnceLock;

const PANORAMA_SIZE: [usize; 2] = [1536, 512];

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Scenery {
    pub(crate) backdrop: Backdrop,
    frame: Rect,
    crop: Option<Rect>,
}

impl Scenery {
    pub(crate) fn planted(frame: Rect) -> Self {
        Self {
            frame,
            backdrop: Backdrop::FIRST,
            crop: Some(cover_uv(frame, PANORAMA_SIZE)),
        }
    }

    pub(crate) fn full(frame: Rect, backdrop: Backdrop) -> Self {
        Self {
            frame,
            backdrop,
            crop: None,
        }
    }

    // The widescreen scene preserves the scale of the top and bottom bands and
    // stretches only the open water between them. Its plants follow the same warp.
    fn bands(self) -> [(f32, f32); 4] {
        let height = (self.frame.width() / 3.).min(self.frame.height());
        [
            (0., self.frame.top()),
            (0.16, self.frame.top() + height * 0.16),
            (0.81, self.frame.bottom() - height * 0.19),
            (1., self.frame.bottom()),
        ]
    }

    pub(super) fn point(self, uv: Pos2) -> Pos2 {
        if let Some(crop) = self.crop {
            return self.frame.min + (uv - crop.min) / crop.size() * self.frame.size();
        }
        let bands = self.bands();
        let row = if uv.y <= bands[1].0 {
            0
        } else if uv.y < bands[2].0 {
            1
        } else {
            2
        };
        let (v0, y0) = bands[row];
        let (v1, y1) = bands[row + 1];
        pos2(
            self.frame.left() + uv.x * self.frame.width(),
            y0 + (y1 - y0) * (uv.y - v0) / (v1 - v0),
        )
    }

    pub(super) fn paint(self, painter: &Painter, texture: TextureId, color: Color32) {
        if let Some(crop) = self.crop {
            painter.image(texture, self.frame, crop, color);
            return;
        }
        let mut mesh = Mesh::with_texture(texture);
        for (v, y) in self.bands() {
            for (u, x) in [(0., self.frame.left()), (1., self.frame.right())] {
                mesh.vertices.push(Vertex {
                    pos: pos2(x, y),
                    uv: pos2(u, v),
                    color,
                });
            }
        }
        for i in [0, 2, 4] {
            mesh.add_triangle(i, i + 1, i + 2);
            mesh.add_triangle(i + 1, i + 3, i + 2);
        }
        painter.add(mesh);
    }

    pub(crate) fn shelters(self, reachable: Rect) -> [Option<Pos2>; 2] {
        let mask = silhouette();
        let height = mask.height() / Backdrop::COUNT as u32;
        BACKDROPS[self.backdrop.0].banks.map(|(x, y)| {
            // Choose the nearest substantial leaf or rock to the marked pocket
            // that the fish's centre can actually reach in this window.
            let mut best = None;
            let mut score = f32::INFINITY;
            for row in -12..=12 {
                for col in -11..=11 {
                    let dx = col as f32 * 0.012;
                    let dy = row as f32 * 0.024;
                    let uv = pos2(x + dx, y + dy);
                    if !(0.0..1.).contains(&uv.x) || !(0.15..0.925).contains(&uv.y) {
                        continue;
                    }
                    let p = self.point(uv);
                    if !reachable.contains(p) {
                        continue;
                    }
                    let mx = (uv.x * mask.width() as f32) as u32;
                    let my = (uv.y * height as f32) as u32 + self.backdrop.0 as u32 * height;
                    if mask.get_pixel(mx, my)[0] < 168 {
                        continue;
                    }
                    let distance = dx * dx * 5. + dy * dy;
                    if distance < score {
                        best = Some(p);
                        score = distance;
                    }
                }
            }
            best
        })
    }

    pub(crate) fn occlude(self, painter: &Painter, bounds: Rect, depth: f32) {
        // The bank has thickness. A fish gradually passes behind individual
        // leaves on the way in, and the same edges reveal it on the way out.
        let amount = ((depth - 0.65) / 0.21).clamp(0., 1.);
        if amount <= 0. {
            return;
        }
        let clip = bounds.intersect(painter.clip_rect()).intersect(self.frame);
        if !clip.is_positive()
            || (clip.left() > self.point(pos2(0.40, 0.)).x
                && clip.right() < self.point(pos2(0.60, 0.)).x)
        {
            return;
        }
        let opacity = (amount * amount * (3. - 2. * amount) * 255.).round() as u8;
        // bevy_egui applies the vertex tint in sRGB, then blends in linear
        // light. Encode the RGB weight in sRGB while keeping alpha linear.
        let weight = bevy_egui::egui::ecolor::gamma_u8_from_linear_f32(f32::from(opacity) / 255.);
        let tint = Color32::from_rgba_premultiplied(weight, weight, weight, opacity);
        self.paint(
            &painter.with_clip_rect(clip),
            foreground(painter, self.backdrop).id(),
            tint,
        );
    }
}

// Each row of the atlas contains a half-resolution alpha matte traced from the
// corresponding panorama. Reuse the original photograph for its leaf colours.
fn silhouette() -> &'static GrayImage {
    static ATLAS: OnceLock<GrayImage> = OnceLock::new();
    ATLAS.get_or_init(|| {
        image::load_from_memory(include_bytes!("../../assets/aquarium-cover.png"))
            .expect("bundled aquarium silhouettes")
            .into_luma8()
    })
}

fn foreground(painter: &Painter, backdrop: Backdrop) -> TextureHandle {
    let ctx = painter.ctx();
    let key = Id::new("aquarium foreground");
    if let Some((_, texture)) = ctx
        .data(|d| d.get_temp::<(Backdrop, TextureHandle)>(key))
        .filter(|(cached, _)| *cached == backdrop)
    {
        return texture;
    }
    let mut photo = image::load_from_memory(BACKDROPS[backdrop.0].bytes)
        .expect("bundled aquarium")
        .into_rgba8();
    let atlas = silhouette();
    let height = atlas.height() / Backdrop::COUNT as u32;
    let bank = imageops::crop_imm(atlas, 0, backdrop.0 as u32 * height, atlas.width(), height);
    let mask = imageops::resize(
        &*bank,
        photo.width(),
        photo.height(),
        imageops::FilterType::Triangle,
    );
    for (pixel, alpha) in photo.pixels_mut().zip(mask.pixels()) {
        pixel[3] = alpha[0];
    }
    let image = ColorImage::from_rgba_unmultiplied(
        [photo.width() as usize, photo.height() as usize],
        photo.as_raw(),
    );
    let texture = ctx.load_texture("aquarium foreground", image, TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(key, (backdrop, texture.clone())));
    texture
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy_egui::egui::{Context, LayerId, RawInput, Shape};

    #[test]
    fn every_panorama_has_two_submerged_shelters_reachable_in_both_aspects() {
        for index in 0..Backdrop::COUNT {
            for (w, h) in [(1200., 430.), (410., 810.)] {
                let frame = Rect::from_min_size(pos2(29., 37.), vec2(w, h));
                let scene = Scenery::full(frame, Backdrop(index));
                let reachable = frame.shrink2(vec2(0.09 * w, 0.07 * h));
                let [Some(left), Some(right)] = scene.shelters(reachable) else {
                    panic!("missing a reachable bank in backdrop {index} at {w} by {h}");
                };
                assert!(reachable.contains(left) && reachable.contains(right));
                assert!(left.x < frame.left() + 0.24 * w && right.x > frame.right() - 0.24 * w);
            }
        }
        let frame = Rect::from_min_size(pos2(9., 11.), vec2(320., 175.));
        let site = Scenery::planted(frame).shelters(frame.shrink2(vec2(37., 20.)))[0].unwrap();
        assert!(site.x < frame.center().x);
    }

    #[test]
    fn foliage_samples_the_same_photograph_and_crossing_its_depth_is_gradual() {
        for (w, h, full) in [(320., 175., false), (440., 790., true)] {
            let frame = Rect::from_min_size(Pos2::ZERO, vec2(w, h));
            let scene = if full {
                Scenery::full(frame, Backdrop(7))
            } else {
                Scenery::planted(frame)
            };
            let bank = scene.shelters(frame)[0].unwrap();
            let body = Rect::from_center_size(bank, vec2(80., 36.));
            let ctx = Context::default();
            let output = ctx.run(
                RawInput {
                    screen_rect: Some(frame),
                    ..Default::default()
                },
                |ctx| {
                    let painter = ctx.layer_painter(LayerId::background());
                    scene.paint(
                        &painter,
                        scene.backdrop.texture(&painter).id(),
                        Color32::WHITE,
                    );
                    for z in [0.36, 0.755, 0.90] {
                        scene.occlude(&painter, body, z);
                    }
                },
            );
            let meshes: Vec<_> = output
                .shapes
                .iter()
                .filter_map(|s| match &s.shape {
                    Shape::Mesh(mesh) => Some((s.clip_rect, mesh)),
                    _ => None,
                })
                .collect();
            assert_eq!(meshes.len(), 3); // The foreground fish received no occluding layer.
            let (original, midway, behind) = (meshes[0].1, meshes[1].1, meshes[2].1);
            assert!(meshes[1].0.width() <= body.width() && meshes[1].0.contains(bank));
            assert_eq!(midway.texture_id, behind.texture_id);
            assert_ne!(original.texture_id, behind.texture_id);
            for ((photo, half), opaque) in original
                .vertices
                .iter()
                .zip(&midway.vertices)
                .zip(&behind.vertices)
            {
                assert_eq!((photo.pos, photo.uv), (opaque.pos, opaque.uv));
                assert!((124..=131).contains(&half.color.a()));
                assert_eq!(opaque.color.a(), 255);
            }
            // A bank drawn over its own background should retain the same colour.
            // Match the renderer's sRGB tint, followed by linear alpha blending.
            use bevy_egui::egui::ecolor::{gamma_from_linear, linear_from_gamma};
            let tint = midway.vertices[0].color.to_normalized_gamma_f32();
            for channel in [38., 104., 172., 215.] {
                let background = linear_from_gamma(channel / 255.);
                for mask in [0.25, 0.55, 1.] {
                    let leaf = gamma_from_linear(background * mask);
                    let blended = linear_from_gamma(leaf * tint[0])
                        + background * (1. - mask * tint[3]);
                    let error = (255. * gamma_from_linear(blended) - channel).abs();
                    assert!(error <= 3., "foliage patch changes background by {error:.1}/255");
                }
            }
            let textures = &output.textures_delta.set;
            let source = |id| {
                let (_, delta) = textures.iter().find(|(key, _)| *key == id).unwrap();
                let bevy_egui::egui::ImageData::Color(image) = &delta.image;
                image
            };
            let photo = source(original.texture_id);
            let foreground = source(behind.texture_id);
            let (u, v) = BACKDROPS[scene.backdrop.0].banks[0];
            let sample = (
                (u * photo.width() as f32) as usize,
                (v * photo.height() as f32) as usize,
            );
            let leaf = foreground[sample];
            assert!(leaf.a() > 160);
            for (a, b) in leaf.to_srgba_unmultiplied()[..3]
                .iter()
                .zip(&photo[sample].to_array()[..3])
            {
                assert!(a.abs_diff(*b) <= 2);
            }
            assert_eq!(foreground[(photo.width() / 2, photo.height() / 2)].a(), 0);
        }
    }
}
