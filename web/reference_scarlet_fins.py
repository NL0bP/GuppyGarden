"""Rebuild the Scarlet Fan's radial pigment map from the Arowanafishfarm frame.

The two panels run from the first to the last ray in x, and from insertion to
rim in y. The renderer reads the two PNG L/A channels as independent
measurements of relative red density and amber pigment.
"""
import argparse
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[1]
# Pixel-exact crop from the 1280 x 720 Arowanafishfarm colour-study frame.
CROP = (166, 299, 530, 718)
DORSAL = ((518, 456), (
    (510, 331), (495, 319), (468, 311), (446, 312), (423, 306), (398, 328),
    (371, 341), (357, 369), (345, 395), (344, 425), (346, 459), (355, 485),
    (365, 508), (384, 543), (400, 563), (427, 580), (449, 572), (473, 552),
    (487, 535),
))
CAUDAL = ((364, 542), (
    (332, 370), (292, 376), (248, 404), (232, 435), (212, 472), (185, 505),
    (177, 543), (183, 584), (195, 624), (220, 666), (246, 692), (282, 708),
    (321, 709),
))


def bilinear(photo, x, y):
    ix, iy = x.astype(int), y.astype(int)
    fx, fy = (x - ix)[..., None], (y - iy)[..., None]
    top = photo[iy, ix] * (1 - fx) + photo[iy, ix + 1] * fx
    bottom = photo[iy + 1, ix] * (1 - fx) + photo[iy + 1, ix + 1] * fx
    return top * (1 - fy) + bottom * fy


def restore_rays(field, valid):
    rows = np.arange(len(field))
    # Subtract the measured radial median first. A gap at the edge should
    # follow the local change toward amber even when that ray ends in a caption.
    measured = [np.median(row[good], axis=0) if good.any() else (np.nan, np.nan)
                for row, good in zip(field, valid)]
    profile = np.array(measured)
    for channel in range(2):
        good = np.isfinite(profile[:, channel])
        profile[:, channel] = np.interp(rows, rows[good], profile[good, channel])
    residual = field - profile[:, None, :]
    for column in range(field.shape[1]):
        good = valid[:, column]
        if not good.any():
            raise ValueError(f"No fin pigment at ray {column} in the supplied frame")
        for channel in range(2):
            residual[:, column, channel] = np.interp(
                rows, rows[good], residual[good, column, channel]
            )
    # Couple neighbouring rays across long missing intervals. The intact
    # pigment anchors the fill; the greater weight along each ray preserves
    # its direction without repeating another ray's pattern.
    missing = ~valid
    for _ in range(180):
        pad = np.pad(residual, ((1, 1), (1, 1), (0, 0)), mode="edge")
        blend = (.40 * (pad[:-2, 1:-1] + pad[2:, 1:-1])
                 + .10 * (pad[1:-1, :-2] + pad[1:-1, 2:]))
        residual[missing] = blend[missing]
    return np.clip(profile[:, None, :] + residual, 0, 1)


def panel(photo, landmarks, caudal, origin):
    root, outline = (np.array(points, dtype=float) for points in landmarks)
    rays = outline - root
    angles = -np.unwrap(np.arctan2(rays[:, 1], rays[:, 0]))
    if caudal:
        # The caudal mesh distributes its rays by angle.
        q = np.linspace(angles[0], angles[-1], 192)
    else:
        # The dorsal mesh follows the traced rim from station to station.
        q = np.interp(np.linspace(0, len(angles) - 1, 192), np.arange(len(angles)), angles)
    t = np.linspace(0, 1, 112)[:, None]
    # Stay just inside the photographed edge. The animated mesh supplies its outline.
    radius = np.interp(q, angles, np.linalg.norm(rays, axis=1))
    radius = 3 + t * (radius - 6)
    x = root[0] + np.cos(q) * radius
    y = root[1] - np.sin(q) * radius
    r, g, b = bilinear(photo, x - origin[0], y - origin[1]).transpose(2, 0, 1)

    # Unpigmented pixels at folded insertions and beyond irregular tips are
    # water or underlying body. Restore missing values along the same ray.
    valid = (r - np.maximum(g, b) > 18) & (r > 43)
    if caudal:
        # The lower caption and small reflections cross the caudal. Interior
        # gaps have clean tissue on either side along each affected ray.
        valid &= ~((x > 211) & (y > 611) & (y < 649))
        for cx, cy, rx, ry in ((272, 542, 6, 9), (327, 555, 22, 18),
                              (253, 611, 6, 9), (368, 685, 10, 10)):
            valid &= ((x - cx) / rx)**2 + ((y - cy) / ry)**2 > 1
    # Red and amber measure different structures: the darkest burgundy folds
    # can still carry warm edging independently of the light on their faces.
    red = np.clip((r - .12 * b - 27) / 202, 0, 1)
    amber = np.clip((g - .70 * b - 9) / 115, 0, 1)
    field = restore_rays(np.stack((red, amber), axis=-1), valid)
    if caudal:
        # The dorsal lobe partly covers the insertion. The visible rays emerge
        # together from its shadow, then separate as their individual folds open.
        blend = np.clip(t / .37, 0, 1)
        blend = (blend * blend * (3 - 2 * blend))[..., None]
        field = np.array([.095, .014]) * (1 - blend) + field * blend
    return np.round(field * 255).astype(np.uint8)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("frame", type=Path, nargs="?", default=ROOT / "docs/visual-review/scarlet-fan-fin-source.webp")
    parser.add_argument("--out", type=Path, default=ROOT / "assets/scarlet-fin-pigment.png")
    args = parser.parse_args()
    photo = np.array(Image.open(args.frame).convert("RGB"), dtype=float)
    if photo.shape[:2] == (720, 1280):
        origin = (0, 0)
    elif photo.shape[:2] == (CROP[3] - CROP[1], CROP[2] - CROP[0]):
        origin = CROP[:2]
    else:
        raise ValueError("Use the surveyed 1280 by 720 frame or its original fin crop")
    fields = np.concatenate((panel(photo, DORSAL, False, origin), panel(photo, CAUDAL, True, origin)))
    Image.fromarray(fields).save(args.out, optimize=True)


if __name__ == "__main__":
    main()
