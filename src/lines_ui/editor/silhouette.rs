use image::RgbImage;

pub(super) fn plain_background(img: &RgbImage) -> Option<[u8; 3]> {
    let (w, h) = img.dimensions();
    if w == 0 || h == 0 {
        return None;
    }
    let mut rim: Vec<_> = (0..w)
        .flat_map(|x| [[x, 0], [x, h - 1]])
        .chain((0..h).flat_map(|y| [[0, y], [w - 1, y]]))
        .map(|[x, y]| img.get_pixel(x, y).0)
        .collect();
    let bg: [u8; 3] = std::array::from_fn(|i| {
        rim.sort_unstable_by_key(|rgb| rgb[i]);
        rim[rim.len() / 2][i]
    });
    let contrast = |rgb: &[u8; 3]| (0..3).any(|i| rgb[i].abs_diff(bg[i]) > 40);
    if rim.iter().filter(|rgb| contrast(rgb)).count() * 3 > rim.len() {
        return None;
    }

    Some(bg)
}

/// Approximate, editable landmarks for one side-on fish on a plain background.
/// Coordinates stay in source pixels, including for a left-facing fish.
pub(super) fn detect(img: &RgbImage) -> Option<[[f32; 2]; 11]> {
    let (w, h) = img.dimensions();
    if w < 64 || h < 24 {
        return None;
    }
    let bg = plain_background(img)?;
    let contrast = |rgb: &[u8; 3]| (0..3).any(|i| rgb[i].abs_diff(bg[i]) > 40);

    // Keep the dominant connected component, ignoring stray pixels and captions.
    let mut mask: Vec<_> = img.pixels().map(|p| contrast(&p.0)).collect();
    let width = w as usize;
    let mut fish = Vec::new();
    let mut part = Vec::new();
    let mut runner_up = 0;
    for seed in 0..mask.len() {
        if !mask[seed] {
            continue;
        }
        mask[seed] = false;
        part.clear();
        part.push(seed);
        let mut next = 0;
        while next < part.len() {
            let i = part[next];
            next += 1;
            let x = i % width;
            for j in [
                i.wrapping_sub(width),
                i + width,
                i - usize::from(x > 0),
                i + usize::from(x + 1 < width),
            ] {
                if j < mask.len() && mask[j] {
                    mask[j] = false;
                    part.push(j);
                }
            }
        }
        if part.len() > fish.len() {
            std::mem::swap(&mut part, &mut fish);
        }
        runner_up = runner_up.max(part.len());
    }
    if fish.len() < mask.len() / 40 || runner_up * 3 > fish.len() {
        return None;
    }
    let mut bounds = vec![[h, 0]; width];
    for i in fish {
        let [top, bottom] = &mut bounds[i % width];
        let y = (i / width) as u32;
        *top = (*top).min(y);
        *bottom = (*bottom).max(y);
    }
    let left = bounds.iter().position(|b| b[0] < h)?;
    let right = bounds.iter().rposition(|b| b[0] < h)?;
    let span = right - left;
    if span < 60 {
        return None;
    }
    // Work in 1% slices from caudal edge to snout. The broader end is the tail.
    let x = |p: usize| left + (span * p + 50) / 100;
    let depth = |p| {
        let [top, bottom] = bounds[x(p)];
        bottom - top
    };
    let a: u32 = (4..=11).map(depth).sum();
    let b: u32 = (89..=96).map(depth).sum();
    if a.max(b) * 4 < a.min(b) * 5 {
        return None;
    }
    let column = |p: usize| x(if a > b { p } else { 100 - p });
    let top = |p| bounds[column(p)][0] as f32;
    let bottom = |p| bounds[column(p)][1] as f32;
    let point = |p, y| [column(p) as f32, y];
    let mouth = (top(100) + bottom(100)) * 0.5;
    let upper = (1..=15).min_by_key(|&p| bounds[column(p)][0])?;
    let lower = (1..=15).max_by_key(|&p| bounds[column(p)][1])?;
    let mid = (top(upper) + bottom(lower)) * 0.5;
    let axis = |p: usize| mid + (mouth - mid) * (p as f32 - 8.) / 92.;
    // A long dorsal may overlap the entire peduncle. Use the lower contour
    // to find the start of the waist, then bound its centre by the body axis.
    let radius = |p| bottom(p) - axis(p);
    let min = (14..=49).map(radius).fold(f32::INFINITY, f32::min);
    let unit = span as f32 / 100.;
    let root = (14..=49).find(|&p| radius(p) <= min + 1.5 * unit)?;
    let centre = (top(root) + bottom(root)) * 0.5;
    let waist = if centre < axis(root) - 1.5 * unit {
        // A trailing sail hides the upper contour. Estimate the centre
        // from the exposed ventral edge, averaging beyond the tail flare.
        let belly = (root+2..=root+5).map(bottom).sum::<f32>() * 0.25;
        belly - 0.064 * (100-root) as f32 * unit
    } else { centre };
    let body = (100 + root) / 2;
    let depth = (bottom(body) - top(body)) / ((100 - root) as f32 * unit);
    if !(0.12..=0.46).contains(&depth) || min < 0.5 * unit || min > 11. * unit {
        return None;
    }
    let apex = (root + 3..body).min_by_key(|&p| bounds[column(p)][0])?;
    // A long sail can extend behind the peduncle. Locate the notch between
    // tail and sail, then trim the shallowest 10% of each rise to ignore noise.
    let notch = (upper..apex).max_by_key(|&p| bounds[column(p)][0])?;
    let rise = |p| top(p) - top(apex);
    if rise(body) < 1.5 * unit || rise(notch) < unit {
        return None;
    }
    let rear = (notch..apex)
        .find(|&p| rise(p).max(rise(p + 1)) < 0.9 * rise(notch))
        .unwrap_or(apex);
    let front = (apex..body).rev().find(|&p| rise(p) < 0.9 * rise(body))? + 1;
    let shoulder = (apex + front) / 2;
    Some([
        point(100, mouth),
        point(root, waist),
        point(body, top(body)),
        point(body, bottom(body)),
        point(upper, top(upper)),
        point(lower, bottom(lower)),
        // The silhouette gives the outer leading edge. The first ray
        // inserts just inside the back, below that edge.
        point(front, top(front).max(axis(front) - 0.29 * (bottom(body) - top(body)))),
        point(rear, top(rear)),
        point(0, mid),
        point(apex, top(apex)),
        point(shoulder, top(shoulder)),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn photo_landmarks_follow_both_guppy_profiles_and_their_reflections() {
        for (png, root, dorsal, span) in [
            (
                include_bytes!("../../../assets/guppy-female.png").as_slice(),
                220.,
                495.,
                175.,
            ),
            (
                include_bytes!("../../../assets/guppy-male.png").as_slice(),
                420.,
                680.,
                350.,
            ),
        ] {
            let mut img = image::load_from_memory(png).unwrap().to_rgb8();
            for flipped in [false, true] {
                let [nose, joint, back, belly, upper, lower, base, tip, edge, apex, _] =
                    detect(&img).unwrap();
                let x = |v| {
                    if flipped {
                        (img.width() - 1) as f32 - v
                    } else {
                        v
                    }
                };
                assert!(x(nose[0]) > 995.);
                assert!(x(edge[0]) < 10.);
                assert!((x(joint[0]) - root).abs() < 45., "{joint:?}");
                assert!((x(base[0]) - dorsal).abs() < 50., "{base:?}");
                assert!(
                    (x(base[0]) - x(tip[0]) - span).abs() < 30.,
                    "{base:?} {tip:?}"
                );
                assert!(x(upper[0]) < x(joint[0]) && x(lower[0]) < x(joint[0]));
                assert!(upper[1] < joint[1] && joint[1] < lower[1]);
                assert!(apex[1] < back[1] && back[1] < belly[1]);
                image::imageops::flip_horizontal_in_place(&mut img);
            }
        }
        assert!(detect(&RgbImage::new(240, 120)).is_none());
    }
}
