use super::*;
use bevy_egui::egui::{Pos2, TextureId};
use image::{GenericImageView, GrayImage, SubImage, imageops};
use std::sync::OnceLock;

const PANORAMA_SIZE: [usize; 2] = [1536, 512];

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Scenery {
    pub(crate) backdrop: Backdrop,
    frame: Rect,
    crop: Option<Rect>,
    variant: Option<adaptive::Variant>,
}

impl Scenery {
    pub(crate) fn planted(frame: Rect) -> Self {
        Self {
            frame,
            backdrop: Backdrop::FIRST,
            crop: Some(cover_uv(frame, PANORAMA_SIZE)),
            variant: None,
        }
    }

    pub(crate) fn full(frame: Rect, backdrop: Backdrop) -> Self {
        if !backdrop.is_panorama() {
            return Self {
                variant: None,
                ..Self::adapted(frame, backdrop, adaptive::Variant::bundled(backdrop))
            };
        }
        Self {
            frame,
            backdrop,
            crop: (backdrop == Backdrop::EMERALD_BAMBOO).then(|| plant_motion::crop(frame)),
            variant: None,
        }
    }

    pub(super) fn adapted(frame: Rect, backdrop: Backdrop, variant: adaptive::Variant) -> Self {
        let source = variant.source_rect();
        let visible = centered_cover_uv(frame, variant.dimensions());
        Self {
            frame,
            backdrop,
            crop: Some(Rect::from_min_size(
                source.min + visible.min.to_vec2() * source.size(),
                visible.size() * source.size(),
            )),
            variant: Some(variant),
        }
    }

    // The widescreen scene preserves the scale of the top and bottom bands and
    // stretches only the open water between them. Its plants follow the same warp.
    fn bands(self) -> [(f32, f32); 4] {
        let height = (self.frame.width() / 3.).min(self.frame.height());
        let [top, upper, lower, bottom] = PANORAMA_ROWS;
        [
            (top, self.frame.top()),
            (upper, self.frame.top() + height * upper),
            (lower, self.frame.bottom() - height * (bottom - lower)),
            (bottom, self.frame.bottom()),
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
        if self.frame.is_positive() {
            let painter = painter.with_clip_rect(self.frame);
            plant_motion::paint(self, &painter, texture, color);
        }
    }

    pub(super) fn raster_variant(self) -> Option<adaptive::Variant> {
        self.variant.or_else(|| {
            (!self.backdrop.is_panorama()).then(|| adaptive::Variant::bundled(self.backdrop))
        })
    }

    pub(super) fn generated_source(self) -> Option<usize> {
        self.raster_variant()
            .and_then(adaptive::Variant::generated_frame)
            .map(|frame| frame.source)
    }

    pub(super) fn feeding_lines(self) -> (f32, f32) {
        if let Some(source) = self.generated_source() {
            let art = &generated_motion::SOURCES[source];
            (art.surface, art.gravel)
        } else {
            let art = &BACKDROPS[self.backdrop.0];
            (art.surface, art.gravel)
        }
    }

    pub(crate) fn shelters(self, reachable: Rect) -> [Option<Pos2>; 2] {
        let reachable = reachable.intersect(self.frame);
        if !reachable.is_positive() {
            return [None, None];
        }
        let mask = cover_tile(self);
        let (width, height) = mask.dimensions();
        let banks = self.generated_source().map_or_else(
            || BACKDROPS[self.backdrop.0].banks,
            |source| generated_motion::SOURCES[source].banks,
        );
        banks.map(|(x, y)| {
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
                    let mx = (uv.x * width as f32) as u32;
                    let my = (uv.y * height as f32) as u32;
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
        let mut clip = bounds.intersect(painter.clip_rect()).intersect(self.frame);
        if let Some(source) = self.generated_source() {
            let [left, top, right, bottom] = generated_motion::SOURCES[source].cover_bounds;
            // Include the furthest sway displacement and the mask's filter edge.
            clip = clip.intersect(Rect::from_min_max(
                self.point(pos2(left - 0.006, top - 0.006)),
                self.point(pos2(right + 0.006, bottom + 0.006)),
            ));
        } else if clip.left() > self.point(pos2(0.40, 0.)).x
            && clip.right() < self.point(pos2(0.60, 0.)).x
        {
            return;
        }
        if !clip.is_positive() {
            return;
        }
        let opacity = (amount * amount * (3. - 2. * amount) * 255.).round() as u8;
        // bevy_egui applies the vertex tint in sRGB, then blends in linear
        // light. Encode the RGB weight in sRGB while keeping alpha linear.
        let weight = bevy_egui::egui::ecolor::gamma_u8_from_linear_f32(f32::from(opacity) / 255.);
        let tint = Color32::from_rgba_premultiplied(weight, weight, weight, opacity);
        if let Some(texture) = foreground(painter, self) {
            self.paint(&painter.with_clip_rect(clip), texture.id(), tint);
        }
    }
}

// Each row of the atlas contains a half-resolution alpha matte traced from the
// corresponding panorama. Reuse the original photograph for its leaf colours.
fn cover_tile(scenery: Scenery) -> SubImage<&'static GrayImage> {
    static PANORAMA: OnceLock<GrayImage> = OnceLock::new();
    static GENERATED: OnceLock<GrayImage> = OnceLock::new();
    let (cache, bytes, index, count) = match scenery.generated_source() {
        Some(source) => (
            &GENERATED,
            include_bytes!("../../assets/aquariums/generated-cover.png").as_slice(),
            source,
            generated_motion::SOURCES.len(),
        ),
        None => (
            &PANORAMA,
            include_bytes!("../../assets/aquarium-cover.png").as_slice(),
            scenery.backdrop.0,
            BACKDROPS.len(),
        ),
    };
    let atlas = cache.get_or_init(|| {
        image::load_from_memory(bytes)
            .expect("bundled aquarium silhouettes")
            .into_luma8()
    });
    let height = atlas.height() / count as u32;
    imageops::crop_imm(atlas, 0, index as u32 * height, atlas.width(), height)
}

fn foreground(painter: &Painter, scenery: Scenery) -> Option<TextureHandle> {
    let ctx = painter.ctx();
    let key = Id::new("aquarium foreground");
    let scene = (scenery.backdrop, scenery.variant);
    if let Some((_, texture)) = ctx
        .data(|d| d.get_temp::<((Backdrop, Option<adaptive::Variant>), TextureHandle)>(key))
        .filter(|(cached, _)| *cached == scene)
    {
        return Some(texture);
    }
    let adaptive_photo = match scenery.variant {
        Some(variant) => Some(adaptive::photo(painter, variant)?),
        None => None,
    };
    let bytes = adaptive_photo
        .as_ref()
        .map_or(scenery.backdrop.bundled_photo(), |photo| &*photo.bytes);
    let mut photo = image::load_from_memory(bytes)
        .expect("bundled aquarium")
        .into_rgba8();
    let bank = cover_tile(scenery);
    let mask = if let Some(variant) = scenery.raster_variant() {
        crop_cover(&*bank, variant.source_rect(), photo.width(), photo.height())
    } else {
        imageops::resize(
            &*bank,
            photo.width(),
            photo.height(),
            imageops::FilterType::Triangle,
        )
    };
    for (pixel, alpha) in photo.pixels_mut().zip(mask.pixels()) {
        pixel[3] = alpha[0];
    }
    let texture = upload_texture(painter, "aquarium foreground", &photo);
    ctx.data_mut(|d| d.insert_temp(key, (scene, texture.clone())));
    Some(texture)
}

fn crop_cover(
    mask: &impl GenericImageView<Pixel = image::Luma<u8>>,
    source: Rect,
    width: u32,
    height: u32,
) -> GrayImage {
    let grid = vec2(mask.width() as f32, mask.height() as f32);
    let step = source.size() * grid / vec2(width as f32, height as f32);
    let origin = source.min.to_vec2() * grid + (step - vec2(1., 1.)) * 0.5;
    GrayImage::from_fn(width, height, |x, y| {
        let p = origin + vec2(x as f32, y as f32) * step;
        imageops::interpolate_bilinear(mask, p.x.clamp(0., grid.x - 1.), p.y.clamp(0., grid.y - 1.))
            .expect("mask sample inside its tile")
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy_egui::egui::{Context, LayerId, RawInput, Shape};
    use std::sync::Arc;

    #[test]
    fn generated_backdrops_have_a_synchronised_foreground_even_with_the_bundled_jpeg() {
        let frame = Rect::from_min_size(Pos2::ZERO, vec2(1024., 768.));
        for index in BACKDROPS.len()..Backdrop::COUNT {
            let backdrop = Backdrop(index);
            let scene = Scenery::full(frame, backdrop);
            let refuge = scene
                .shelters(frame.shrink2(frame.size() * 0.1))
                .into_iter()
                .flatten()
                .next()
                .unwrap_or_else(|| panic!("missing generated foreground in {backdrop:?}"));
            let ctx = Context::default();
            let output = ctx.run(
                RawInput {
                    screen_rect: Some(frame),
                    time: Some(0.7),
                    ..Default::default()
                },
                |ctx| {
                    let painter = ctx.layer_painter(LayerId::background());
                    scene.paint(&painter, backdrop.texture(&painter).id(), Color32::WHITE);
                    let body = Rect::from_center_size(refuge, vec2(48., 34.));
                    scene.occlude(&painter, body, 0.50);
                    scene.occlude(&painter, body, 0.95);
                },
            );
            let photos: Vec<_> = output
                .shapes
                .iter()
                .filter_map(|shape| match &shape.shape {
                    Shape::Mesh(mesh) => Some((shape.clip_rect, mesh)),
                    _ => None,
                })
                .collect();
            assert_eq!(photos.len(), 2, "{backdrop:?}");
            let (background, (clip, leaves)) = (photos[0].1, photos[1]);
            assert!(clip.contains(refuge), "{backdrop:?}");
            assert_ne!(background.texture_id, leaves.texture_id);
            assert_eq!(background.vertices, leaves.vertices);
            assert_eq!(background.indices, leaves.indices);
            let (_, delta) = output
                .textures_delta
                .set
                .iter()
                .find(|(id, _)| *id == leaves.texture_id)
                .unwrap();
            let bevy_egui::egui::ImageData::Color(image) = &delta.image;
            assert!(
                image[(refuge.x as usize, refuge.y as usize)].a() >= 100,
                "{backdrop:?}"
            );
        }
    }

    #[test]
    fn generated_backdrops_keep_visible_motion_and_cover_at_each_exported_size() {
        fn render(ctx: &Context, scene: Scenery, time: f64) -> Arc<Mesh> {
            let output = ctx.run(
                RawInput {
                    screen_rect: Some(scene.frame),
                    time: Some(time),
                    ..Default::default()
                },
                |ctx| {
                    scene.paint(
                        &ctx.layer_painter(LayerId::background()),
                        TextureId::default(),
                        Color32::WHITE,
                    );
                },
            );
            match &output.shapes[0].shape {
                Shape::Mesh(mesh) => Arc::clone(mesh),
                _ => panic!("expected a textured plant mesh"),
            }
        }

        for (index, (name, _)) in adaptive::NEW_SCENES.iter().enumerate() {
            let backdrop = Backdrop(BACKDROPS.len() + index);
            let ctx = Context::default();
            for (i, (width, height)) in adaptive::SIZES.into_iter().enumerate() {
                let frame = Rect::from_min_size(Pos2::ZERO, vec2(width.into(), height.into()));
                let variant = adaptive::Variant::select(backdrop, frame, 1.).unwrap();
                assert_eq!(
                    variant.dimensions(),
                    [usize::from(width), usize::from(height)]
                );
                let scene = Scenery::adapted(frame, backdrop, variant);
                let reach = frame.shrink2(frame.size() * 0.1);
                assert!(
                    scene.shelters(reach).into_iter().any(|site| site.is_some()),
                    "no refuge in {name} at {width} x {height}"
                );

                let start = i as f64 * 8.;
                let a = render(&ctx, scene, start);
                let b = render(&ctx, scene, start + 1.4);
                let c = render(&ctx, scene, start + 3.);
                let source = variant.source_rect();
                let mut visible_sway = false;
                for ((initial, second), third) in
                    a.vertices.iter().zip(&b.vertices).zip(&c.vertices)
                {
                    assert_eq!((initial.uv, initial.pos.y), (second.uv, second.pos.y));
                    let y = source.min.y + initial.uv.y * source.height();
                    if y <= 0.03 || y >= 0.91 {
                        assert_eq!(initial.pos, second.pos, "substrate or waterline in {name}");
                        assert_eq!(initial.pos, third.pos, "substrate or waterline in {name}");
                    }
                    if frame.contains(initial.pos) {
                        visible_sway |= initial
                            .pos
                            .distance(second.pos)
                            .max(initial.pos.distance(third.pos))
                            > 0.1;
                    }
                }
                assert!(
                    visible_sway,
                    "no visible sway in {name} at {width} x {height}"
                );
            }
        }
    }

    #[test]
    fn adaptive_photo_and_foliage_share_the_same_crop() {
        let seiryu = BACKDROPS.len()
            + adaptive::NEW_SCENES
                .iter()
                .position(|(name, _)| *name == "seiryu-terrace")
                .unwrap();
        for (backdrop, size) in [
            (Backdrop::EMERALD_BAMBOO, [540, 960]),
            (Backdrop(seiryu), [540, 960]),
            (Backdrop(seiryu), [1680, 720]),
        ] {
            let frame = Rect::from_min_size(Pos2::ZERO, vec2(size[0] as f32, size[1] as f32));
            let ctx = Context::default();
            let output = ctx.run(
                RawInput {
                    screen_rect: Some(frame),
                    ..Default::default()
                },
                |ctx| {
                    let painter = ctx.layer_painter(LayerId::background());
                    let (_, scene) = full_water(&painter, frame, 0., backdrop);
                    assert!(scene.variant.is_some());
                    let refuge = scene.shelters(frame).into_iter().flatten().next().unwrap();
                    scene.occlude(
                        &painter,
                        Rect::from_center_size(refuge, vec2(50., 30.)),
                        0.9,
                    );
                },
            );
            let mut meshes = output.shapes.iter().filter_map(|s| match &s.shape {
                Shape::Mesh(mesh) => Some(mesh),
                _ => None,
            });
            let (background, leaves) = (meshes.next().unwrap(), meshes.next().unwrap());
            assert_ne!(background.texture_id, leaves.texture_id);
            assert_eq!(background.vertices, leaves.vertices);
            for id in [background.texture_id, leaves.texture_id] {
                let (_, texture) = output
                    .textures_delta
                    .set
                    .iter()
                    .find(|(key, _)| *key == id)
                    .unwrap();
                assert_eq!(texture.image.size(), size);
            }
        }
    }

    #[test]
    fn emerald_bamboo_matches_the_exported_crop_at_each_aspect() {
        for (size, origin, source_size) in [
            ([1680., 720.], [97., 1.], [1190., 510.]),
            ([1600., 900.], [10., 4.], [896., 504.]),
            ([1440., 900.], [11., 1.], [816., 510.]),
            ([1200., 900.], [13., 1.], [680., 510.]),
            ([540., 960.], [64., 0.], [288., 512.]),
        ] {
            let frame = Rect::from_min_size(pos2(12., 22.), vec2(size[0], size[1]));
            let scene = Scenery::full(frame, Backdrop::EMERALD_BAMBOO);
            let start = pos2(origin[0] / 1536., origin[1] / 512.);
            let end = start + vec2(source_size[0] / 1536., source_size[1] / 512.);
            assert!(scene.point(start).distance(frame.min) < 0.01, "{size:?}");
            assert!(scene.point(end).distance(frame.max) < 0.01, "{size:?}");

            let inside = frame.shrink2(frame.size() * 0.09);
            let [left, right] = scene.shelters(inside);
            assert!(left.is_some() || right.is_some(), "{size:?}");
        }
    }

    #[test]
    fn every_backdrop_moves_visible_leaves_and_the_occluder_together() {
        fn render(ctx: &Context, backdrop: Backdrop, frame: Rect, time: f64) -> Arc<Mesh> {
            let scene = Scenery::full(frame, backdrop);
            let bank = scene.shelters(frame).into_iter().flatten().next().unwrap();
            let body = Rect::from_center_size(bank, vec2(52., 34.)).intersect(frame);
            let output = ctx.run(
                RawInput {
                    screen_rect: Some(frame),
                    time: Some(time),
                    ..Default::default()
                },
                |ctx| {
                    let painter = ctx.layer_painter(LayerId::background());
                    scene.paint(&painter, backdrop.texture(&painter).id(), Color32::WHITE);
                    scene.occlude(&painter, body, 0.4);
                    scene.occlude(&painter, body, 0.9);
                },
            );
            let mut meshes = output.shapes.into_iter().filter_map(|shape| {
                if let Shape::Mesh(mesh) = shape.shape {
                    Some((shape.clip_rect, mesh))
                } else {
                    None
                }
            });
            let (_, photo) = meshes.next().unwrap();
            let (clip, foreground) = meshes.next().unwrap();
            assert!(meshes.next().is_none());
            assert_eq!(clip, body);
            assert_ne!(photo.texture_id, foreground.texture_id);
            assert_eq!(photo.indices, foreground.indices);
            assert_eq!(photo.vertices.len(), foreground.vertices.len());
            for (background, occluder) in photo.vertices.iter().zip(&foreground.vertices) {
                assert_eq!((background.pos, background.uv), (occluder.pos, occluder.uv));
            }
            photo
        }

        let sizes = [
            [1680., 720.],
            [1600., 900.],
            [1440., 900.],
            [1200., 900.],
            [540., 960.],
        ];
        for index in 0..BACKDROPS.len() {
            let backdrop = Backdrop(index);
            let ctx = Context::default();
            for (i, size) in sizes.into_iter().enumerate() {
                let frame = Rect::from_min_size(Pos2::ZERO, vec2(size[0], size[1]));
                let time = i as f64 * 8.;
                let before = render(&ctx, backdrop, frame, time);
                let after = render(&ctx, backdrop, frame, time + 1.85);
                let mut moved_left = false;
                let mut moved_right = false;
                assert_eq!(before.indices, after.indices);
                for (a, b) in before.vertices.iter().zip(&after.vertices) {
                    assert_eq!(a.uv, b.uv);
                    assert_eq!(a.pos.y, b.pos.y);
                    let uv = a.uv;
                    if uv.y <= 0.05 || uv.y >= 0.89 || (0.35..=0.69).contains(&uv.x) {
                        assert_eq!(a.pos, b.pos, "static scenery in {backdrop:?} at {uv:?}");
                    }
                    if frame.contains(a.pos) && a.pos.distance(b.pos) > 0.1 {
                        moved_left |= uv.x < 0.35;
                        moved_right |= uv.x > 0.69;
                    }
                }
                assert!(
                    moved_left,
                    "left foliage does not sway in {backdrop:?} at {size:?}"
                );
                if i == 0 {
                    assert!(
                        moved_right,
                        "right foliage does not sway in {backdrop:?} at {size:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn every_panorama_has_two_submerged_shelters_reachable_in_both_aspects() {
        for index in 0..BACKDROPS.len() {
            for (w, h) in [(1200., 430.), (410., 810.)] {
                let frame = Rect::from_min_size(pos2(29., 37.), vec2(w, h));
                let scene = Scenery::full(frame, Backdrop(index));
                let reachable = frame.shrink2(vec2(0.09 * w, 0.07 * h));
                if scene.backdrop == Backdrop::EMERALD_BAMBOO && w < h {
                    let [Some(left), None] = scene.shelters(reachable) else {
                        panic!("the portrait crop should keep the left bank");
                    };
                    assert!(reachable.contains(left));
                    continue;
                }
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
                    let blended =
                        linear_from_gamma(leaf * tint[0]) + background * (1. - mask * tint[3]);
                    let error = (255. * gamma_from_linear(blended) - channel).abs();
                    assert!(
                        error <= 3.,
                        "foliage patch changes background by {error:.1}/255"
                    );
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
