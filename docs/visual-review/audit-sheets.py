"""Contact sheets: source frame vs current game portraits for every catalogue record.

Reads the build-79 observation tables (dat-moscow.tsv, zeke.tsv, other.tsv),
the exported model portraits in target/visual-audit (manifest.json), bundled
reference frames and, when needed, FFmpeg stills from web/media. Writes sheets
and a row index to target/visual-audit/sheets. Run from any directory:

    python docs/visual-review/audit-sheets.py
"""
from pathlib import Path
import csv
import json
import re
import subprocess

from PIL import Image, ImageDraw, ImageFont

REPO = Path(__file__).resolve().parents[2]
DOC = Path(__file__).resolve().parent
AUDIT = REPO / "target" / "visual-audit"
SHEETS = AUDIT / "sheets"
FRAMES = REPO / "assets" / "field_guide" / "reference-frames.bin"
INDEX = REPO / "assets" / "field_guide" / "reference-frames.json"
MEDIA = REPO / "web" / "media"
CACHE = AUDIT / "frames"

ROW_W, ROW_H = 1060, 300
FRAME_BOX = (380, 230)
MODEL_BOX = (310, 165)
PER_SHEET = 10
BG = (23, 35, 39)
MODEL_BG = (128, 128, 128)


def font(size):
    for name in ("arial.ttf", "DejaVuSans.ttf"):
        try:
            return ImageFont.truetype(name, size)
        except OSError:
            continue
    return ImageFont.load_default()


F_TITLE, F_SMALL = font(15), font(12)


def load_manifest():
    entries = json.loads((AUDIT / "manifest.json").read_text(encoding="utf-8"))
    return {(e["key"], e["sex"]): AUDIT / e["file"] for e in entries}


def zeke_map():
    text = (REPO / "src" / "field_guide" / "zeke" / "catalogue.rs").read_text(encoding="utf-8")
    result = {}
    for group, name, second, strain in re.findall(
        r'Entry::new\(Group::(\w+),\s*"([^"]+)",\s*(\d+),\s*Strain::([A-Za-z0-9_:()]+)\)', text
    ):
        key = strain.replace("ZekeLine::", "")
        result[int(second)] = key
        result[f"{group} / {name}"] = key
    return result


def fish_ua_crops():
    text = (REPO / "src" / "field_guide" / "fish_ua" / "crops.rs").read_text(encoding="utf-8")
    parts = re.split(r"(\d+) => &\[", text)
    result = {}
    for i in range(1, len(parts) - 1, 2):
        second, body = int(parts[i]), parts[i + 1]
        result[second] = [tuple(map(int, m)) for m in re.findall(r"\[(\d+),\s*(\d+),\s*(\d+),\s*(\d+)\]", body)]
    return result


def tsv(name):
    with open(DOC / name, encoding="utf-8-sig", newline="") as f:
        return list(csv.DictReader(f, delimiter="\t"))


def frame_index():
    return json.loads(INDEX.read_text(encoding="utf-8"))


def bundled_frame(idx, source, second):
    entry = idx.get(source, {}).get(str(second))
    if not entry:
        return None
    start, end = entry
    import io
    return Image.open(io.BytesIO(FRAMES.read_bytes()[start:end])).convert("RGB")


def ffmpeg_frame(source, second):
    CACHE.mkdir(parents=True, exist_ok=True)
    cached = CACHE / f"{source}-{second}.png"
    if cached.exists():
        return Image.open(cached).convert("RGB")
    clip = MEDIA / source / f"{second}.mp4"
    offset = 0.65
    if not clip.exists():
        folder = MEDIA / source
        if not folder.exists():
            return None
        for candidate in sorted(folder.glob("*.mp4"), key=lambda p: int(p.stem)):
            start = int(candidate.stem)
            duration = float(subprocess.check_output([
                "ffprobe", "-v", "error", "-show_entries", "format=duration",
                "-of", "csv=p=0", str(candidate),
            ]))
            if start <= second < start + duration:
                clip, offset = candidate, second - start + 0.65
                break
        else:
            return None
    raw = subprocess.check_output([
        "ffmpeg", "-v", "error", "-nostdin", "-ss", str(offset), "-i", str(clip),
        "-frames:v", "1", "-vf", "scale=640:-2", "-pix_fmt", "rgb24", "-f", "rawvideo", "-",
    ])
    import numpy as np
    probe = subprocess.check_output([
        "ffprobe", "-v", "error", "-select_streams", "v:0", "-show_entries",
        "stream=width,height", "-of", "csv=p=0", str(clip),
    ]).decode().strip().split(",")
    w = 640
    h = int(round(int(probe[1]) * w / int(probe[0]) / 2)) * 2
    img = Image.fromarray(np.frombuffer(raw, np.uint8).reshape((h, w, 3)))
    img.save(cached)
    return img


def fit(img, box):
    img = img.copy()
    img.thumbnail(box, Image.Resampling.LANCZOS)
    return img


def model_portrait(models, key, sex):
    path = models.get((key, sex))
    if not path or not path.exists():
        return None
    img = Image.open(path).convert("RGBA")
    bg = Image.new("RGBA", img.size, MODEL_BG + (255,))
    bg.alpha_composite(img)
    return fit(bg.convert("RGB"), MODEL_BOX)


def parse_other_ref(ref):
    m = re.match(r"^([A-Za-z0-9_-]{11})\s+(\d+):(\d\d)", ref)
    if m:
        source = m.group(1)
        second = int(m.group(2)) * 60 + int(m.group(3))
        photo = re.search(r"№(\d+)", ref)
        return source, second, int(photo.group(1)) if photo else None
    m = re.match(r"^(background|gulfstream|colortables|flamenco|species|fins|drawings|palette)", ref)
    if m:
        return f"gallery:{m.group(1)}", None, None
    return None, None, None


def records():
    zeke = zeke_map()
    rows = []
    for i, r in enumerate(tsv("dat-moscow.tsv")):
        rows.append({
            "id": f"DM-{i+1:02}", "key": r["Ключ линии"], "line": r["Линия игры"],
            "source": r["Источник"], "second": int(r["Секунда"]), "photo": None,
            "note": f"{r['Карточка']} · {r['Подпись источника']}",
            "male": r["Самец на видео и пределы наблюдения"],
            "female": r["Самка на видео и пределы наблюдения"],
        })
    for i, r in enumerate(tsv("zeke.tsv")):
        second = int(r["Секунда zW5DSPOut1g"])
        key = zeke.get(second) or zeke.get(r["Группа / подпись автора"], "?")
        rows.append({
            "id": f"ZK-{i+1:03}", "key": key, "line": r["Линия игры"],
            "source": "zW5DSPOut1g", "second": second, "photo": None,
            "note": r["Группа / подпись автора"],
            "male": r["Самец на кадре и уверенность"],
            "female": r["Самка на кадре и уверенность"],
        })
    for i, r in enumerate(tsv("other.tsv")):
        source, second, photo = parse_other_ref(r["Кадр или снимок"])
        rows.append({
            "id": f"OT-{i+1:03}", "key": r["Идентификатор линии"], "line": r["Линия игры"],
            "source": source, "second": second, "photo": photo,
            "note": r["Кадр или снимок"],
            "male": r["Самец на источнике"], "female": r["Самка на источнике"],
        })
    return rows


def source_image(row, idx, crops):
    source, second, photo = row["source"], row["second"], row["photo"]
    if not source:
        return None, "нет локального кадра (книга/PDF)"
    if source.startswith("gallery:"):
        path = REPO / "assets" / "field_guide" / f"{source.split(':')[1]}.png"
        if path.exists():
            return Image.open(path).convert("RGB"), "галерея целиком"
        return None, "галерея не найдена"
    img = bundled_frame(idx, source, second)
    origin = "кадр атласа"
    if img is None:
        img = ffmpeg_frame(source, second)
        origin = "кадр из клипа"
    if img is None:
        return None, "клип недоступен"
    if source == "ZY_k185YS0Q" and photo and second in crops:
        regions = crops[second]
        if 1 <= photo <= len(regions):
            x1, y1, x2, y2 = regions[photo - 1]
            k = img.width / 400
            img = img.crop((int(x1 * k), int(y1 * k), int(x2 * k), int(y2 * k)))
            origin = f"таблица, фото №{photo}"
    return img, origin


def shorten(text, limit=150):
    text = (text or "").strip()
    return text if len(text) <= limit else text[: limit - 1] + "…"


def draw_row(canvas, y, row, src_img, origin, models):
    draw = ImageDraw.Draw(canvas)
    title = f"{row['id']} · {row['line']} · {row['key']}"
    where = f"{row['source'] or '—'} {row['second'] if row['second'] is not None else ''} · {row['note']} · {origin}"
    draw.text((10, y + 4), title, font=F_TITLE, fill="white")
    draw.text((10, y + 24), shorten(where, 160), font=F_SMALL, fill=(170, 190, 200))
    top = y + 44
    if src_img is not None:
        canvas.paste(fit(src_img, FRAME_BOX), (10, top))
    else:
        draw.rectangle((10, top, 10 + FRAME_BOX[0], top + FRAME_BOX[1]), outline=(90, 100, 110))
        draw.text((20, top + 100), origin, font=F_SMALL, fill=(150, 160, 170))
    for j, (sex, label) in enumerate((("sire", "Самец модели"), ("dam", "Самка модели"))):
        x = 400 + j * 330
        img = model_portrait(models, row["key"], sex)
        if img is not None:
            canvas.paste(img, (x, top))
        else:
            draw.rectangle((x, top, x + MODEL_BOX[0], top + MODEL_BOX[1]), outline=(90, 100, 110))
            draw.text((x + 10, top + 80), "модель не найдена", font=F_SMALL, fill=(150, 160, 170))
        draw.text((x, top + MODEL_BOX[1] + 4), label, font=F_SMALL, fill=(170, 190, 200))
    notes = f"♂ {shorten(row['male'], 130)}   ♀ {shorten(row['female'], 130)}"
    draw.text((10, y + ROW_H - 22), notes, font=F_SMALL, fill=(200, 205, 210))
    draw.line((0, y + ROW_H - 1, ROW_W, y + ROW_H - 1), fill=(50, 62, 70))


def main():
    SHEETS.mkdir(parents=True, exist_ok=True)
    models = load_manifest()
    idx = frame_index()
    crops = fish_ua_crops()
    rows = records()
    known = {k for k, _ in models}
    missing = sorted({r["key"] for r in rows if r["key"] not in known})
    if missing:
        print("Ключи без модели:", ", ".join(missing))
    groups = {}
    for row in rows:
        groups.setdefault(row["source"] or "books", []).append(row)
    index_out = []
    for source, group in sorted(groups.items()):
        safe = source.replace(":", "_").replace("/", "_")
        for part in range(0, len(group), PER_SHEET):
            chunk = group[part : part + PER_SHEET]
            canvas = Image.new("RGB", (ROW_W, ROW_H * len(chunk) + 30), BG)
            draw = ImageDraw.Draw(canvas)
            draw.text((10, 6), f"Источник: {source} · строки {part+1}–{part+len(chunk)} из {len(group)}", font=F_TITLE, fill="white")
            for i, row in enumerate(chunk):
                img, origin = source_image(row, idx, crops)
                draw_row(canvas, 30 + i * ROW_H, row, img, origin, models)
                index_out.append({**row, "origin": origin, "has_frame": img is not None,
                                  "sheet": f"{safe}-{part//PER_SHEET+1:02}.png", "row": i})
            canvas.save(SHEETS / f"{safe}-{part//PER_SHEET+1:02}.png")
    (SHEETS / "index.json").write_text(json.dumps(index_out, ensure_ascii=False, indent=1), encoding="utf-8")
    with_frame = sum(1 for r in index_out if r["has_frame"])
    print(f"{len(index_out)} строк, {with_frame} с кадром, {len(list(SHEETS.glob('*.png')))} листов")


if __name__ == "__main__":
    main()
