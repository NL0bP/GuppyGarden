"""Build 104 comparison plates from game exports and the registered Atlas photographs.

Run from the repository root with --before and --after pointing at the two
audit directories. Each contains after/, after-top/, after-week5/ and
after-week8/. The new audit also contains motion/ from the game renderer.
"""
import argparse
from functools import lru_cache
import json
import math
from pathlib import Path

import cv2
import numpy as np
from PIL import Image, ImageDraw, ImageFont, ImageOps


ROOT = Path(__file__).resolve().parents[2]
PREVIOUS = ROOT / "docs/visual-review/atlas-103"
OUTPUT = ROOT / "docs/visual-review/atlas-104"
BG = (46, 59, 64)
FONT = str(ROOT / "assets/fonts/open-sans-regular.ttf")
SEXES = {"sire": "Самец", "dam": "Самка"}
FOCUS = {
    ("HalfBlackWhite", "sire"): ("zW5DSPOut1g", 61, 0.24, [(248, 220), (360, 266)], (241, 199, 447, 359)),
    ("HalfBlackWhite", "dam"): ("y4_nitoDnZw", 114, 3.30, [(913, 94), (555, 168)], (475, 45, 925, 270)),
    ("HalfBlackBlue", "sire"): ("zW5DSPOut1g", 55, 0.24, [(70, 112), (185, 174)], None),
    ("Zeke(MoscowGreen)", "sire"): ("zW5DSPOut1g", 36, 0.24, [(512, 284), (421, 273)], None),
    ("Zeke(AlbinoBlueTopaz)", "sire"): ("zW5DSPOut1g", 341, 0.24, [(21, 145), (108, 134)], None),
}


def frame(series, start, offset):
    clip = cv2.VideoCapture(str(ROOT / f"web/media/{series}/{start}.mp4"))
    try:
        clip.set(cv2.CAP_PROP_POS_MSEC, offset * 1000)
        okay, pixels = clip.read()
        if not okay:
            raise ValueError(f"{series} {start} + {offset}")
        return Image.fromarray(cv2.cvtColor(pixels, cv2.COLOR_BGR2RGB))
    finally:
        clip.release()


@lru_cache(maxsize=12)
def manifest(directory):
    data = json.loads((directory / "manifest.json").read_text("utf-8"))
    return {(r["key"], r["sex"]): r for r in data}


def register(picture, points, size, mouth, length, border=BG):
    points = np.array(points, np.float64)
    if points[0, 0] < points[1, 0]:
        picture = ImageOps.mirror(picture)
        points[:, 0] = picture.width - 1 - points[:, 0]
    dx, dy = points[0] - points[1]
    standard = math.hypot(dx, dy)
    if standard < 3:
        raise ValueError(points)
    a, b = length * dx / standard**2, length * dy / standard**2
    matrix = np.array([[a, b, 0], [-b, a, 0]], np.float64)
    matrix[:, 2] = mouth - matrix[:, :2] @ points[0]
    if picture.mode == "RGBA":
        background = Image.new("RGBA", picture.size, (*BG, 255))
        picture = Image.alpha_composite(background, picture)
    pixels = np.asarray(picture.convert("RGB"))
    if length / standard < 0.58:
        pixels = cv2.GaussianBlur(pixels, (0, 0), 0.40 * standard / length)
    return Image.fromarray(cv2.warpAffine(pixels, matrix, size, flags=cv2.INTER_CUBIC, borderValue=border))


def fit_to_panel(picture, points, size, mouth, length):
    """Keep both editions' fin tips in the frame, using one scale for the triptych."""
    origin, joint = np.asarray(points, np.float64)
    axis = origin - joint
    axis /= axis @ axis
    y, x = np.where(np.asarray(picture.getchannel("A")) >= 8)
    offset = np.stack((x - origin[0], y - origin[1]))
    axial = axis @ offset
    radial = np.array([-axis[1], axis[0]]) @ offset
    if origin[0] < joint[0]:
        radial = -radial
    margins = (mouth[0] - 4, size[0] - mouth[0] - 4, mouth[1] - 4, size[1] - mouth[1] - 4)
    extents = (-axial.min(), axial.max(), -radial.min(), radial.max())
    return min([length] + [m / e for m, e in zip(margins, extents) if e > 0])


def proof(old, new, line, sex, reference, category):
    pair = (line["key"], sex)
    focus = FOCUS.get(pair) if category == "matched" else None
    week = reference.get("week")
    projection = reference.get("projection", "side")
    subdir = f"after-week{week}" if week else "after-top" if projection == "top" else "after"
    size = (480, 306) if focus else (380, 190)
    if focus:
        mouth = np.array((size[0] * (0.76 if sex == "dam" else 0.84), 0.45 * size[1]))
    else:
        mouth = np.array((0.78 * size[0], 0.49 * size[1]))
    original_length = 210 if focus else reference.get("length_px", 135)
    length = original_length
    portraits = []
    for folder in (old / subdir, new / subdir):
        record = manifest(folder)[pair]
        with Image.open(folder / record["file"]) as fish:
            portrait = fish.convert("RGBA")
        length = fit_to_panel(portrait, record["body"], size, mouth, length)
        portraits.append((portrait, record["body"]))
    length = round(length, 2)
    image = Image.new("RGB", (size[0] * 3, size[1] + 35), BG)
    draw = ImageDraw.Draw(image)
    if focus:
        series, start, offset, points, crop = focus
        original = frame(series, start, offset)
        if crop:
            original = original.crop(crop)
            points = np.asarray(points) - crop[:2]
        first = register(original, points, size, mouth, length, border=(2, 4, 6) if crop else BG)
    elif reference.get("row"):
        with Image.open(PREVIOUS / reference["image"]) as old_strip:
            first = old_strip.crop((0, 32, 380, 222)).convert("RGB")
        if length < original_length:
            first = register(first, [mouth, mouth - [original_length, 0]], size, mouth, length)
    else:
        first = Image.new("RGB", size, BG)
        ImageDraw.Draw(first).multiline_text((20, 72), "Для этого пола в данном ракурсе\nсопоставимый кадр отсутствует",
                                             font=ImageFont.truetype(FONT, 16), fill="#cfdddd", spacing=5)
    image.paste(first, (0, 32))
    changed = portraits[0][0].tobytes() != portraits[1][0].tobytes()
    for column, (portrait, points) in enumerate(portraits, start=1):
        normalized = register(portrait, points, size, mouth, length)
        image.paste(normalized, (column * size[0], 32))
    for n, label in enumerate(["Образец Атласа", "До · сборка 103", "После · сборка 104"]):
        x = n * size[0]
        draw.text((x + 12, 4), label, font=ImageFont.truetype(FONT, 17), fill="#f3f6f7")
        if n:
            draw.line((x, 0, x, image.height), fill="#819095")
    suffix = f"-week{week}" if week else ""
    name = f"profiles/{line['index']:03}-{sex}{suffix}.webp"
    image.save(OUTPUT / name, quality=91 if focus else 84, method=5)
    source_label = reference.get("reference") or reference.get("row")
    if focus:
        _, start, offset, _, _ = focus
        seconds = f"{start % 60 + offset:05.2f}".replace(".", ",")
        source_label = f"{reference['row']} · {start // 60}:{seconds}"
    return {"sex": sex, "image": name, "length": length, "changed": changed,
            "row": reference.get("row"), "source": source_label,
            "category": category, "week": week, "projection": projection,
            "evidence": reference.get("evidence"), "series": reference.get("samples")}


def filmstrip(directory, line):
    board = Image.new("RGB", (960, 314), BG)
    draw = ImageDraw.Draw(board)
    for i, caption in enumerate(["5 недель · осмотр", "Взрослая · осмотр", "Плавание · 0,3 с", "Плавание · 1,1 с"]):
        draw.text((i * 240 + 8, 3), caption, font=ImageFont.truetype(FONT, 15), fill="white")
    for i, (sex, title) in enumerate(SEXES.items()):
        record = manifest(directory / "after")[line["key"], sex]
        with Image.open(directory / "motion" / record["file"]) as fish:
            board.paste(fish, (0, 26 + 144 * i), fish.getchannel("A"))
        draw.text((7, 27 + 144 * i), title, font=ImageFont.truetype(FONT, 14), fill="#d2dfe3")
    name = f"motion/{line['index']:03}.webp"
    board.save(OUTPUT / name, quality=84, method=5)
    return name


def pair_sheet():
    images = [Image.open(OUTPUT / f"profiles/013-{sex}.webp").convert("RGB") for sex in SEXES]
    width, height = images[0].size
    pair = Image.new("RGB", (width, 2 * (height + 32)), (25, 40, 45))
    for i, (image, name) in enumerate(zip(images, ("Самец · ZK-009", "Самка · DM-03"))):
        y = i * (height + 32)
        ImageDraw.Draw(pair).text((12, y + 3), name, font=ImageFont.truetype(FONT, 18), fill="white")
        pair.paste(image, (0, y + 32))
    pair.save(OUTPUT / "pair.webp", quality=94, method=5)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--before", type=Path, required=True)
    parser.add_argument("--after", type=Path, required=True)
    args = parser.parse_args()
    for subdir in ["profiles", "motion"]:
        (OUTPUT / subdir).mkdir(parents=True, exist_ok=True)
    lines = []
    for line in json.loads((PREVIOUS / "catalogue.json").read_text("utf-8"))["lines"]:
        plates = []
        for sex in SEXES:
            matched = next((r for r in line["comparison"] if r["sex"] == sex and r.get("row")), None)
            uncertain = next((r for r in line["unsexed"] if r["model_sex"] == sex), None)
            ref, category = (matched, "matched") if matched else (uncertain, "unsexed") if uncertain else ({}, "missing")
            plates.append(proof(args.before, args.after, line, sex, ref, category))
        for ref in line["unsexed_juveniles"]:
            plates.append(proof(args.before, args.after, line, ref["model_sex"], ref, "unsexed"))
        lines.append({k: line[k] for k in ("key", "label", "index", "records")} |
                     {"profiles": plates, "motion": filmstrip(args.after, line)})
    (OUTPUT / "catalogue.js").write_text("const catalogue = " + json.dumps(lines, ensure_ascii=False, separators=(",", ":")) + ";\n", encoding="utf-8")
    pair_sheet()
    print(f"{len(lines)} lines, {sum(p['changed'] for l in lines for p in l['profiles'])} changed views")


if __name__ == "__main__":
    main()
