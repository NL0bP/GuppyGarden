//! Additional skin patches used only by the adult volume mesh.
use super::{Template, body_section, iris, show_sails, skin, smooth, tail_root};
use bevy_egui::egui::{Color32, ColorImage, Pos2, Rect, pos2};
use guppy_garden::Sex;
use image::RgbaImage;

// The caudal has its own strip. Its former position in the body photo
// (before the female peduncle at u=0.186) is free for one continuous wrap.
// The centre row is the crown. The only seam is underneath the jaw.
const HEAD: Rect = Rect::from_min_max(pos2(0.010, 0.014), pos2(0.112, 0.648));
const NAPE: f32 = 0.66;
const NOSE: f32 = 0.98;
// Extra longitudinal space for the underside of the projecting lower jaw.
const CHIN: f32 = 1.07;

// Spend more texels on the short turn from the brow to the underside
// of the jaw. Both branches meet at the same column.
const BROW: f32 = 0.875;
const BROW_COLUMN: f32 = 0.35;

pub(in crate::fish_art) fn cheek_uv(u: f32, arc: f32) -> Pos2 {
    let t = if u < BROW {
        BROW_COLUMN * (u - NAPE) / (BROW - NAPE)
    } else {
        BROW_COLUMN + (1. - BROW_COLUMN) * (u - BROW) / (CHIN - BROW)
    };
    HEAD.lerp_inside(bevy_egui::egui::vec2(t, 0.5 + 0.5 * arc))
}

// Give the two rolls separate rows even on small cards. Leave a gutter
// between this patch, the show caudal strip and the peduncle.
pub(in crate::fish_art) const LIPS: Rect =
    Rect::from_min_max(pos2(0.873, 0.774), pos2(0.991, 0.928));

// Rotate the short peduncle strip under the lips. The longer dimension
// follows the rays. The original flank and caudal UVs stay independent.
pub(in crate::fish_art) const JOINT: Rect =
    Rect::from_min_max(pos2(0.873, 0.948), pos2(0.951, 0.988));
pub(in crate::fish_art) const JOINT_LENGTH: f32 = 0.035;

pub(super) fn pack_joint(
    image: &mut ColorImage,
    source: &Template,
    sex: Sex,
    sail: Option<show_sails::Sail>,
    scale: usize,
) {
    let (w, h) = (image.width() as f32, image.height() as f32);
    let width = (source.width*scale) as f32;
    let height = (source.height*scale) as f32;
    let rays = crate::fish_art::line_motion::source_rays(sex, false);
    let root = tail_root(sex);
    for y in (JOINT.top() * h) as usize - 1..=(JOINT.bottom() * h) as usize + 1 {
        let reach = (((y as f32 + 0.5) / h - JOINT.top()) / JOINT.height()).clamp(0., 1.);
        let u = root + JOINT_LENGTH * reach;
        let (top, bottom) = body_section(sex, u);
        for x in (JOINT.left() * w) as usize - 1..=(JOINT.right() * w) as usize + 1 {
            let across = (((x as f32 + 0.5) / w - JOINT.left()) / JOINT.width()).clamp(0., 1.);
            let v = top + (bottom - top) * across;
            let bx = (u * source.width as f32) as usize;
            let by = (v * source.height as f32) as usize;
            let body = image[((u*width) as usize,(v*height) as usize)];
            let fraction = ((across - 0.055) / 0.89).clamp(0., 1.);
            let ray = rays[(fraction * (rays.len() - 1) as f32).round() as usize];
            // Continue the individual ray roots a short way under the scales.
            // Let the longer central rays and the outer shoulders fade unevenly.
            let t = (if scale>1 { 0.17 } else {0.045}) * (1. - reach);
            let web = if let Some(uv) = sail.and_then(|tile| tile.uv(false, fraction, t)) {
                image[((uv.x * w) as usize, (uv.y * h) as usize)]
            } else {
                let uv = ray.start.lerp(ray.end, t);
                image[(
                    ((1. + uv.x) * width) as usize,
                    (uv.y * height) as usize,
                )]
            };
            let q = fraction * 2. - 1.;
            let (crest, _, _) = crate::fish_art::fins::web_relief(fraction, t, 14., 1.);
            let extent = 0.75 + 0.18 * crest - 0.12 * q * q;
            let amount = if scale > 1 {
                let root_fibre = (fraction * 94. + 0.5 * (fraction*13.).sin()).cos();
                1.-smooth(0., (extent+0.15*root_fibre).min(1.),reach)
            } else { 1.-smooth(0.,extent,reach) };
            let [r, g, b, _] = web.to_srgba_unmultiplied();
            // Flecks of reflected light remain visible through the pigment.
            let relief = source.samples[by * source.width + bx].tissue.relief();
            let sparkle = (relief * 0.48 * smooth(0., 0.38, reach)).clamp(-18., 30.);
            let [r, g, b] = [r, g, b].map(|c| (f32::from(c) + sparkle) as u8);
            // Thin the outermost layer where a translucent web begins, too.
            let tint = Color32::from_rgba_unmultiplied(r, g, b, web.a().min(body.a()));
            image[(x, y)] = body.lerp_to_gamma(tint, amount);
        }
    }
}

// Diffuse pigment from the narrow strip between the eye and the upper jaw.
// Averaging here prevents a single bright scale from circling the whole chin.
fn jaw_colour(image: &ColorImage, [w, h]: [usize; 2], sex: Sex, lower: bool) -> Color32 {
    let mut sum = [0u32; 3];
    let mut weight = 0;
    for x in w * 960 / 1000..w * 977 / 1000 {
        let (top, bottom) = body_section(sex, x as f32 / w as f32);
        for step in if lower { 4..8 } else { 1..5 } {
            let v = top + (bottom - top) * step as f32 / 8.;
            let [r, g, b, a] = image[(x, (v * h as f32) as usize)].to_array();
            for (s, c) in sum.iter_mut().zip([r, g, b]) {
                *s += u32::from(c);
            }
            weight += u32::from(a);
        }
    }
    let [r, g, b] = sum.map(|s| (255 * s / weight.max(1)) as u8);
    Color32::from_rgb(r, g, b)
}

// High-frequency reflections without the broad stripes of the reduced flank.
// The patch spans the preopercular scales, clear of the iris and fins.
fn face_detail(photo: &RgbaImage, u: f32, v: f32) -> f32 {
    let x = (u * photo.width() as f32) as u32;
    let y = (v * photo.height() as f32) as u32;
    let light = |x, y| f32::from(photo.get_pixel(x, y)[1]);
    let avg = (light(x - 2, y) + light(x + 2, y) + light(x, y - 2) + light(x, y + 2)) * 0.25;
    let diffuse =
        (light(x - 6, y - 6) + light(x + 6, y + 6) + light(x - 6, y + 6) + light(x + 6, y - 6))
            * 0.25;
    light(x, y) - (0.60 * avg + 0.40 * diffuse)
}

fn pack_lips(image: &mut ColorImage, photo: &RgbaImage, upper: Color32, lower: Color32) {
    let (w, h) = (image.width() as f32, image.height() as f32);
    for y in (LIPS.top() * h) as usize - 1..=(LIPS.bottom() * h) as usize + 1 {
        let v = ((y as f32 + 0.5) / h - LIPS.center().y) * 2. / LIPS.height();
        let jaw = upper.lerp_to_gamma(lower, smooth(-0.4, 0.4, v));
        for x in (LIPS.left() * w) as usize - 1..=(LIPS.right() * w) as usize + 1 {
            let u = ((x as f32 + 0.5) / w - LIPS.center().x) * 2. / LIPS.width();
            // Sample relief across the face, preserving different flecks on
            // either side. The two rolled edges meet at the central slit.
            let relief = face_detail(photo, 0.806 + 0.054 * u + 0.011 * v, 0.49 + 0.072 * v);
            let centre = 1. - smooth(0.44, 1., u.abs());
            let fold = (1. - smooth(0., 0.12 + 0.08 * centre, v.abs()))
                * (1. - smooth(0.68, 0.99, u.abs()));
            let flesh = centre * (1. - smooth(0.27, 0.94, v.abs()));
            let tint = jaw.lerp_to_gamma(Color32::from_rgb(201, 127, 92), 0.26 * flesh);
            let roll = 1. - smooth(0., 0.39, (v - 0.43).abs());
            let detail = (0.29 * relief).clamp(-12., 22.) + centre * (12. * roll - 2.);
            let [r, g, b, _] = tint.to_array().map(|c| (f32::from(c) + detail) as u8);
            image[(x, y)] = Color32::from_rgb(r, g, b)
                .lerp_to_gamma(Color32::from_rgb(52, 26, 19), 0.84 * fold);
        }
    }
}

// Sample the inherited pigment in the side photograph, continuing the
// temple across the eye socket. The real iris is drawn on the cornea.
fn profile(image: &ColorImage, size: [usize; 2], sex: Sex, u: f32, across: f32) -> Color32 {
    let [w, h] = size.map(|n| n as f32);
    let (cx, cy, radius) = iris(sex);
    let (top, bottom) = body_section(sex, u);
    let v = top + (bottom - top) * across;
    let dx = u - cx;
    let dy = (v - cy) * h / w;
    let d2 = (dx * dx + dy * dy) / (radius * radius);
    let y = v * h - 0.5;
    let row = y as usize;
    let column = |x| image[(x, row)].lerp_to_gamma(image[(x, row + 1)], y.fract());
    let x = u * w - 0.5;
    let mut colour = column(x as usize).lerp_to_gamma(column(x as usize + 1), x.fract());
    if d2 < 2.6 {
        let temple = (w * (cx - 1.94 * radius + dx * 0.25)) as usize;
        colour = colour.lerp_to_gamma(column(temple), 1. - smooth(1.06, 2.6, d2));
    }
    colour
}

pub(super) fn pack_cheek(image: &mut ColorImage, size: [usize; 2], sex: Sex) {
    let (w, h) = (image.width() as f32, image.height() as f32);
    let (cx, _, _) = iris(sex);
    let upper = jaw_colour(image, size, sex, false);
    let lower = jaw_colour(image, size, sex, true);
    let photo = skin::reference(sex, false);
    pack_lips(image, photo, upper, lower);
    for y in (HEAD.top() * h) as usize - 1..=(HEAD.bottom() * h) as usize + 1 {
        let signed = ((y as f32 + 0.5) / h - HEAD.center().y) * 2. / HEAD.height();
        let arc = signed.abs().min(1.);
        let (lateral, up) = (signed * std::f32::consts::PI).sin_cos();
        let pole = smooth(0.45, 0.93, up.abs());
        let jaw = upper.lerp_to_gamma(lower, smooth(0.30, 0.74, arc));
        for x in (HEAD.left() * w) as usize - 1..=(HEAD.right() * w) as usize + 1 {
            let t = (((x as f32 + 0.5) / w - HEAD.left()) / HEAD.width()).clamp(0., 1.);
            let along = if t < BROW_COLUMN {
                NAPE + (BROW - NAPE) * t / BROW_COLUMN
            } else {
                BROW + (CHIN - BROW) * (t - BROW_COLUMN) / (1. - BROW_COLUMN)
            };
            let u = along.min(NOSE);
            let front = smooth(cx, 0.975, u);
            let inset = 0.055 + 0.09 * front;
            let across = inset + (1. - 2. * inset) * (0.55 * arc + 0.225 * (1. - up));
            let mut colour = profile(image, size, sex, u, across);
            // Separate the broad colour of the cap from photographic detail.
            // At grazing incidence a single flank column would otherwise
            // become a bright stripe all the way across the forehead.
            let crown = pole * smooth(NAPE, 0.76, u);
            if crown > 0. {
                let at = |du: f32| profile(image, size, sex, (u + du).clamp(NAPE, NOSE), across);
                let near = at(-0.006).lerp_to_gamma(at(0.006), 0.5);
                let far = at(-0.014).lerp_to_gamma(at(0.014), 0.5);
                colour = colour.lerp_to_gamma(near.lerp_to_gamma(far, 0.36), crown * 0.72);
            }
            colour = colour.lerp_to_gamma(jaw, front * 0.91);
            // Signed distance across the head keeps the relief continuous,
            // including at the sagittal line. Only brightness comes from the
            // reference patch, so changing a cap or a spot still recolours it.
            let sx = 0.738 + (0.128 - 0.065 * front) * lateral + 0.016 * up;
            let sy = 0.382 + 0.202 * t + 0.038 * lateral - 0.026 * up;
            let grain = face_detail(photo, sx, sy);
            let weight = crown.max(front).max(0.37 * smooth(0.83, cx, u));
            let nx = (along - 0.971) / 0.008;
            let ny = (arc - 0.275) / 0.043;
            let pit = 1. - smooth(0., 1., nx * nx + ny * ny);
            let rim = 1. - smooth(0., 1., nx * nx + (ny + 0.76).powi(2));
            let detail = (grain * weight * 0.53).clamp(-25., 38.) + 29. * rim - 54. * pit;
            let [r, g, b, a] = colour.to_srgba_unmultiplied();
            let [r, g, b] = [r, g, b].map(|c| (f32::from(c) + detail) as u8);
            let density = a.saturating_add(((255 - a) as f32 * 0.76 * front) as u8);
            image[(x, y)] = Color32::from_rgba_unmultiplied(r, g, b, density);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fish_art::{
        BroodAge,
        line_skin::{atlas, pigments},
    };
    use bevy_egui::egui::vec2;
    use guppy_garden::lineage::{Appearance, Genome, Strain};

    #[test]
    fn volume_skin_wrap_uses_empty_space_and_preserves_the_flat_portrait() {
        for sex in [Sex::Dam, Sex::Sire] {
            let fish = Genome::founder(Strain::BackgroundGrey, sex).appearance(sex);
            for small in [false, true] {
                let key = pigments(sex, fish, small, BroodAge::ADULT);
                let flat = atlas(
                    sex,
                    super::super::Pigment {
                        volume: false,
                        ..key
                    },
                );
                let wrapped = atlas(sex, key);
                let (w, h) = (flat.width() as f32, flat.height() as f32);
                for y in (HEAD.top() * h) as usize - 1..=(HEAD.bottom() * h) as usize + 1 {
                    for x in (HEAD.left() * w) as usize - 1..=(HEAD.right() * w) as usize + 1 {
                        assert_eq!(flat[(x, y)].a(), 0, "{sex:?} occupied at {x},{y}");
                    }
                }
                let brow = cheek_uv(0.94, 0.);
                assert!(wrapped[((brow.x * w) as usize, (brow.y * h) as usize)].a() > 128);
            }
        }
    }

    #[test]
    fn volume_skin_keeps_head_and_caudal_edits_local_at_both_resolutions() {
        for sex in [Sex::Dam, Sex::Sire] {
            let fish = Genome::founder(Strain::BackgroundGrey, sex).appearance(sex);
            for small in [false, true] {
                let red = [242, 40, 18];
                let blue = [18, 75, 235];
                let make = |head, fin| {
                    let look = Appearance {
                        head_color: Some(head),
                        fin,
                        ..fish
                    };
                    atlas(sex, pigments(sex, look, small, BroodAge::ADULT))
                };
                let base = make(red, blue);
                let changed_head = make(blue, blue);
                let changed_fin = make(red, red);
                let sample = |image: &ColorImage, tile: Rect, v| {
                    let uv = tile.lerp_inside(vec2(0.5, v));
                    image[(
                        (uv.x * image.width() as f32) as usize,
                        (uv.y * image.height() as f32) as usize,
                    )]
                };
                let lip = |image| sample(image, LIPS, 0.22);
                assert!(lip(&base).r().saturating_sub(lip(&changed_head).r()) > 30);
                assert_eq!(lip(&base), lip(&changed_fin));
                assert!(sample(&base, LIPS, 0.5).r() < lip(&base).r());
                let root = |image| sample(image, JOINT, 0.04);
                assert_eq!(root(&base), root(&changed_head));
                assert!(root(&base).b().saturating_sub(root(&changed_fin).b()) > 30);
                assert_eq!(
                    sample(&base, JOINT, 0.94),
                    sample(&changed_fin, JOINT, 0.94)
                );
            }
        }
    }
}
