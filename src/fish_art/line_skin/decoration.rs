//! Overlay inherited spots in anatomical coordinates after all membranes
//! have been packed, so the marks follow the moving rays in both views.
use super::{
    super::{fins, line_motion},
    *,
};
use guppy_garden::lineage::{ColorRegion, DecorativeSpot};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum DorsalMap {
    Ordinary,
    Reference,
    Folded,
}

impl DorsalMap {
    pub(super) fn select(look: &Appearance, uncoloured: bool) -> Self {
        if uncoloured
            || !look
                .spots
                .iter()
                .flatten()
                .any(|s| s.region == ColorRegion::Dorsal)
        {
            Self::Ordinary
        } else if look.show_reference {
            Self::Reference
        } else if look.dorsal_form == DorsalForm::Natural
            && look.fin_folds.shaped_dorsal_copies() > 0
        {
            Self::Folded
        } else {
            Self::Ordinary
        }
    }
}

struct Brush {
    center: [f32; 2],
    radii: [f32; 2],
    pigment: [u8; 3],
    density: f32,
}

impl Brush {
    fn dab(&self, pixel: &mut Color32, distance2: f32) {
        if distance2 >= 1. || pixel.a() == 0 {
            return;
        }
        let [r, g, b, a] = pixel.to_srgba_unmultiplied();
        // Keep local light and the underlying scale or ray texture even at
        // the centre. Work in straight RGB, then restore the original alpha.
        let light = (0.27 * f32::from(r) + 0.60 * f32::from(g) + 0.13 * f32::from(b)) / 255.;
        let pigment = self
            .pigment
            .map(|c| (f32::from(c) * (0.68 + 0.44 * light) + 25. * light.powi(3)).round() as u8);
        let coverage = byte(self.density * (1. - smooth(0.42, 1., distance2)));
        let [r, g, b] = mix([r, g, b], pigment, coverage);
        *pixel = Color32::from_rgba_unmultiplied(r, g, b, a);
    }
}

// Each strip is a set of columns. Along each column interpolate from the
// root to the visible tip, allowing the two edges to follow curved contours.
struct Canvas<'a> {
    image: &'a mut ColorImage,
    source: &'a Template,
    brush: Brush,
}

impl Canvas<'_> {
    fn strip(&mut self, x0: f32, x1: f32, radial: bool, span: impl Fn(usize, f32) -> (f32, f32)) {
        let i = usize::from(radial);
        let j = 1 - i;
        let radius = self.brush.radii[i].max(0.9 / (x1 - x0).abs());
        for x in pixels(x0, x1, self.image.width()) {
            let q = (x as f32 + 0.5 - x0) / (x1 - x0);
            let dx2 = ((q - self.brush.center[i]) / radius).powi(2);
            if dx2 >= 1. {
                continue;
            }
            let (y0, y1) = span(x, q);
            let ry = self.brush.radii[j].max(0.9 / (y1 - y0).abs());
            for y in pixels(y0, y1, self.image.height()) {
                if y < self.source.height
                    && x < self.source.width
                    && self.source.samples[y * self.source.width + x].eye > 0
                {
                    continue;
                }
                let t = (y as f32 + 0.5 - y0) / (y1 - y0);
                let dy = (t - self.brush.center[j]) / ry;
                self.brush.dab(&mut self.image[(x, y)], dx2 + dy * dy);
            }
        }
    }

    fn panel(&mut self, u: (f32, f32), v: (f32, f32)) {
        let (w, h) = (self.image.width() as f32, self.image.height() as f32);
        self.strip(u.0 * w, u.1 * w, true, |_, _| (v.0 * h, v.1 * h));
    }

    fn tail(&mut self, sex: Sex) {
        let (w, h) = (self.source.width as f32, self.source.height as f32);
        let rays = line_motion::source_rays(sex, true);
        let steps = (rays.len() - 1) as f32;
        // The photographed trailing edge is curved. Invert the interpolated
        // ray UVs, not the rectangular bounds of the caudal texture.
        for (i, pair) in rays.windows(2).enumerate() {
            let q = i as f32 / steps;
            if (q - self.brush.center[1]).abs() > self.brush.radii[1] + steps.recip() {
                continue;
            }
            let [a, b] = [pair[0], pair[1]];
            for x in pixels(
                w * (1. + a.end.x.min(b.end.x)),
                w * (1. + a.start.x),
                self.image.width(),
            ) {
                let u = (x as f32 + 0.5) / w - 1.;
                let at = |ray: line_motion::SourceRay| {
                    let t = (ray.start.x - u) / (ray.start.x - ray.end.x).max(0.001);
                    (t, h * (ray.start.y + (ray.end.y - ray.start.y) * t))
                };
                let (t0, y0) = at(a);
                let (t1, y1) = at(b);
                if y1 <= y0 {
                    continue;
                }
                for y in pixels(y0, y1, self.image.height()) {
                    let fraction = (y as f32 + 0.5 - y0) / (y1 - y0);
                    let t = t0 + (t1 - t0) * fraction;
                    if t > 1. {
                        continue;
                    }
                    let dx = (t - self.brush.center[0]) / self.brush.radii[0];
                    let dy = (q + fraction / steps - self.brush.center[1]) / self.brush.radii[1];
                    self.brush.dab(&mut self.image[(x, y)], dx * dx + dy * dy);
                }
            }
        }
    }
}

fn pixels(start: f32, end: f32, limit: usize) -> std::ops::Range<usize> {
    let edge = |p: f32| ((p - 0.5).ceil() as usize).min(limit);
    edge(start.min(end))..edge(start.max(end))
}

#[test]
fn editor_spots_reach_all_seven_regions_and_preserve_eyes_and_alpha() {
    use guppy_garden::lineage::{Genome, Strain};

    for sex in [Sex::Dam, Sex::Sire] {
        let standard = Genome::founder(Strain::Wild, sex).appearance(sex);
        let key = pigments(sex, standard, false, BroodAge::ADULT);
        let blank = atlas(sex, key);
        let source = template(sex, false);
        for (i, region) in ColorRegion::ALL.into_iter().enumerate() {
            let mut edited = standard;
            edited.spots[i % 6] = Some(DecorativeSpot {
                region,
                center: [50, 50],
                radii: [38, 42],
                rgb: [226, 10, 124],
            });
            let ink = pigments(sex, edited, false, BroodAge::ADULT);
            assert!(ink != key, "spot {i} must invalidate the skin cache");
            let image = atlas(sex, ink);
            let mut count = 0;
            for (p, (a, b)) in blank.pixels.iter().zip(&image.pixels).enumerate() {
                if a == b {
                    continue;
                }
                count += 1;
                let (x, y) = (p % image.width(), p / image.width());
                assert_eq!(a.a(), b.a(), "{sex:?} {region:?} changed alpha");
                if x < source.width && y < source.height {
                    assert_eq!(source.samples[y * source.width + x].eye, 0);
                }
                if region == ColorRegion::Anal && sex == Sex::Sire {
                    let u = (x as f32 + 0.5) / source.width as f32;
                    let v = (y as f32 + 0.5) / source.height as f32;
                    assert!((0.553..=0.594).contains(&u) && (0.632..=0.646).contains(&v));
                }
            }
            assert!(count > 0, "missing {sex:?} {region:?} spot");
        }
    }
}

pub(super) fn paint(
    image: &mut ColorImage,
    source: &Template,
    sex: Sex,
    key: &Pigment,
    spot: DecorativeSpot,
) {
    use ColorRegion::*;
    let brush = Brush {
        center: spot.center.map(|v| f32::from(v) / 100.),
        radii: spot.radii.map(|v| f32::from(v.max(1)) / 100.),
        pigment: spot.rgb,
        density: 0.91 * key.age.pigment(),
    };
    let mut canvas = Canvas {
        image,
        source,
        brush,
    };
    let (w, h) = (source.width as f32, source.height as f32);
    let male = sex == Sex::Sire;
    let column = |x: usize| (x as f32 + 0.5) / w;
    match spot.region {
        Body | Head => {
            let start = if spot.region == Head {
                0.80
            } else {
                tail_root(sex)
            };
            canvas.strip(w * start, w, false, |x, _| {
                let (top, bottom) = body_section(sex, column(x));
                (top * h, bottom * h)
            });
        }
        Pectoral => {
            let ((u0, u1), (v0, v1)) = (fins::TILE_U, fins::TILE_V);
            canvas.strip(u0 * w, u1 * w, false, |_, _| (v0 * h, v1 * h));
        }
        Pelvic => {
            let tile = pelvic::LINE_UV;
            canvas.panel((tile.left(), tile.right()), (tile.top(), tile.bottom()));
            if male {
                // Folded pelvic membrane of the flat source photograph.
                canvas.strip(0.708 * w, 0.636 * w, false, |x, _| {
                    let base = body_section(sex, column(x)).1;
                    (base * h, (base + 0.08) * h)
                });
            }
        }
        Anal if male => {
            // Inverse of volume::anal_uv(reach, 0.5 - 0.5 * across).
            canvas.strip(0.594 * w, 0.553 * w, false, |_, _| (0.632 * h, 0.646 * h));
        }
        Anal => {
            canvas.strip(0.446 * w, 0.33 * w, true, |x, _| {
                let base = body_section(sex, column(x)).1 * h;
                let tip = (base as usize..source.height)
                    .rev()
                    .find(|&y| source.samples[y * source.width + x].body_alpha > 24)
                    .map_or(base, |y| y as f32 + 1.);
                (base, tip)
            });
        }
        Tail if key.show_sail == Some(show_sails::Sail::Scarlet) => {
            canvas.panel(show_sails::CAUDAL_U, show_sails::RADIAL_V);
        }
        Tail => canvas.tail(sex),
        Dorsal => {
            if key.show_sail.is_some() {
                canvas.panel(show_sails::DORSAL_U, show_sails::RADIAL_V);
            }
            let edited = key.dorsal_form != DorsalForm::Natural;
            let (rear, front, depth) = if male {
                (0.285, 0.677, 0.19)
            } else {
                (0.304, 0.495, 0.115)
            };
            let (u0, u1) = match key.dorsal_map {
                DorsalMap::Reference if edited => (rear, front),
                DorsalMap::Reference if male => (0.628, 0.397),
                DorsalMap::Reference => (0.463, 0.341),
                DorsalMap::Folded => (0.615, 0.396),
                DorsalMap::Ordinary => (front, rear),
            };
            canvas.strip(u0 * w, u1 * w, true, |x, _| {
                let u = column(x);
                let base = dorsal_base(sex, u);
                let (start, end) = if edited {
                    let profile = key.dorsal_form.height_profile((u - rear) / (front - rear));
                    (base + 0.012, base + 0.012 - depth * profile)
                } else {
                    let edge = (0..source.height / 2)
                        .find(|&y| source.samples[y * source.width + x].dorsal_alpha > 24)
                        .map_or(base, |y| y as f32 / h);
                    (base, edge)
                };
                ((1. + start) * h, (1. + end) * h)
            });
        }
    }
}
