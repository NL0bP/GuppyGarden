"""Rebuild three dorsal pigment panels from surveyed Arowanafishfarm fin crops.

Horizontal position follows the rays from the leading to the trailing edge.
Vertical position follows each ray from insertion to tip. PNG L/A stores
pigment concentration and the lighter membrane tone as two independent fields.
"""
import argparse
from pathlib import Path

import numpy as np
from PIL import Image, ImageFilter

from reference_scarlet_fins import bilinear

ROOT = Path(__file__).resolve().parents[1]
SOURCES = (
    ("cobalt", (416, 84, 516, 184), (498, 156), (
        (508,145),(508,129),(505,114),(497,101),(486,94),(474,92),(462,94),
        (452,99),(444,107),(436,118),(431,128),(426,138),(428,149),
        (432,156),(437,163),(443,169),(450,173),(456,171),(461,167),
    )),
    ("turquoise", (1047, 510, 1214, 637), (1108, 622), (
        (1086,611),(1077,606),(1070,597),(1064,584),(1062,571),(1065,558),
        (1071,549),(1082,542),(1093,540),(1105,536),(1116,525),(1128,524),
        (1141,527),(1154,528),(1168,529),(1181,534),(1190,546),(1197,561),
        (1198,580),(1188,594),(1174,599),
    )),
    ("leopard", (497, 8, 618, 111), (595, 101), (
        (606,86),(605,74),(602,62),(598,51),(593,41),(588,33),(582,26),
        (574,23),(568,24),(560,26),(552,29),(543,33),(535,38),(527,45),
        (521,52),(516,60),(512,70),(513,80),(519,88),
    )),
)


def source_crops(directory):
    return [Image.open(directory / f"colour-study-{name}.jpg").convert("RGB").crop(rect)
            for name, rect, _, _ in SOURCES]


def join_crops(crops):
    strip = Image.new("RGB", (sum(im.width for im in crops), max(im.height for im in crops)))
    left = 0
    for crop in crops:
        strip.paste(crop, (left, 0))
        left += crop.width
    return strip


def split_crops(strip):
    left = 0
    crops = []
    for _, (x0, y0, x1, y1), _, _ in SOURCES:
        crops.append(strip.crop((left, 0, left + x1 - x0, y1 - y0)))
        left += x1 - x0
    return crops


def panel(crop, survey):
    name, (x0, y0, _, _), pivot, rim = survey
    root = np.asarray(pivot)
    outline = np.asarray(rim)
    q = np.linspace(0, len(rim) - 1, 144)
    t = np.linspace(0, 1, 96)[:, None]
    rx, ry = (np.interp(q, np.arange(len(rim)), points) for points in outline.T)
    # Avoid sampling water at a photographed rim. The mesh animates the edge.
    x = root[0] + (rx - root[0]) * (.018 + .965 * t)
    y = root[1] + (ry - root[1]) * (.018 + .965 * t)
    rgb = bilinear(np.asarray(crop, dtype=float), x - x0, y - y0)
    r, g, b = rgb.transpose(2, 0, 1)
    luma = rgb @ np.array([.25, .55, .20])
    if name == "cobalt":
        # Navy concentrations include the uneven edge and finer mottling
        # between rays. Isolated white glints in the water carry no blue dye.
        blurred = bilinear(np.asarray(crop.filter(ImageFilter.GaussianBlur(2.2)), dtype=float),
                           x - x0, y - y0) @ np.array([.25, .55, .20])
        bounded = np.minimum(luma, blurred + 14)
        ink = np.clip((143 - bounded) / 113 + (blurred - bounded) / 105, 0, 1)
        light = np.clip((bounded - 40) / 158, 0, 1)
    elif name == "turquoise":
        # The lower-right fish resolves the separate oval spots, which blur
        # together when the central individual turns. Their local contrast
        # separates the ink from the cream tissue and its shallow folds.
        bounded = bilinear(np.asarray(crop.filter(ImageFilter.GaussianBlur(4.5)), dtype=float),
                           x - x0, y - y0) @ np.array([.25, .55, .20])
        ink = np.clip((bounded - luma - 7) / 79, 0, 1) ** 1.3
        light = np.clip((bounded - 105) / 144, .12, 1)
    else:
        # The dark rays in the surveyed amber sail have very little red or
        # green. Warm inter-ray tissue varies from copper to pale gold.
        ink = np.clip((137 - (.72 * r + .28 * g)) / 93, 0, 1)
        light = np.clip((g - 34) / 153, 0, 1)
        # The rays merge into two black insertion patches in the source.
        # Continue their separately resolved distal widths toward that shared
        # insertion. Otherwise each basal patch wraps around the spread mesh.
        rows = np.arange(len(t))
        stations = (.76 + .20 * t[:, 0]) * (len(t) - 1)
        distal = np.column_stack([np.interp(stations, rows, col) for col in ink.T])
        expose = np.clip((t - .36) / .46, 0, 1)
        expose *= expose * (3 - 2 * expose)
        ink = distal * (1 - expose) + ink * expose
        root_weight = np.clip(t / .16, 0, 1)
        ink = .12 + (ink - .12) * root_weight
    return np.round(np.stack((ink, light), axis=-1) * 255).astype(np.uint8)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--frames", type=Path, help="directory with the three full colour-study JPEGs")
    parser.add_argument("--source-strip", type=Path, default=ROOT / "docs/visual-review/show-sail-fin-sources.webp")
    parser.add_argument("--out", type=Path, default=ROOT / "assets/show-sail-pigment.png")
    args = parser.parse_args()
    if args.frames:
        crops = source_crops(args.frames)
        join_crops(crops).save(args.source_strip, lossless=True, method=6, exact=True)
    else:
        crops = split_crops(Image.open(args.source_strip).convert("RGB"))
    panels = [panel(crop, survey) for crop, survey in zip(crops, SOURCES)]
    Image.fromarray(np.concatenate(panels)).save(args.out, optimize=True)


if __name__ == "__main__":
    main()
