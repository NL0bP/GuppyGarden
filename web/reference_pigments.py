"""Rebuild the four Dat Guppy body pigment maps from the local eight-second clips.

Each station gives image x, back y and belly y, from peduncle to snout. Only
warm chroma inside the body enters the result. Source brightness, the water,
outlines, eyes and fin silhouettes are not texture inputs to the model.
"""
from io import BytesIO
from pathlib import Path
import subprocess

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[1]
SAMPLES = (
    (54, 5.60, [(673,279,347),(634,274,344),(565,249,333),(522,240,356),
                (470,239,369),(410,241,358),(353,244,333),(316,247,317),
                (277,254,294),(250,260,271)]),
    (54, 3.55, [(337,183,232),(300,168,224),(270,163,216),(242,153,211),
                (207,141,203),(174,137,190),(143,129,169),(121,123,155),(98,118,131)]),
    (144, 3.28, [(588,189,228),(618,183,223),(645,174,220),(677,162,226),
                 (705,159,238),(745,161,245),(776,161,235),(805,164,218),
                 (833,165,204),(851,168,183)]),
    (144, 5.20, [(429,83,123),(466,80,121),(511,62,113),(537,51,112),
                (570,42,110),(600,33,98),(631,25,76),(657,20,55),(676,18,30)]),
)


def pigment_map(file, time, stations):
    encoded = subprocess.check_output([
        "ffmpeg", "-v", "error", "-ss", str(time), "-i", str(file),
        "-frames:v", "1", "-f", "image2pipe", "-vcodec", "png", "-"
    ])
    photo = np.asarray(Image.open(BytesIO(encoded)).convert("RGB"), dtype=float)
    if photo.shape[:2] != (540, 960):
        raise ValueError(f"Expected the original 960 x 540 clip: {file}")
    x, back, belly = np.array(stations).T
    along = np.linspace(x[0], x[-1], 192)
    order = x.argsort()
    back, belly = [np.interp(along, x[order], edge[order]) for edge in (back, belly)]
    # Stay a little inside the outline to exclude water and fin rays.
    y = back + np.linspace(.075, .925, 64)[:, None] * (belly-back)
    r, g, b = photo[y.round().astype(int), along.round().astype(int)].transpose(2, 0, 1)
    amount = np.clip((r - g - 11) / 88, 0, 1) * np.clip((r - b + 8) / 58, 0, 1)
    # The neutral scale highlight is supplied by the game. Keep the hue of
    # warm pigment between the coral, vermilion and amber endpoints.
    amber = np.clip((g - b) / np.maximum(r - b, 25), 0, .74)
    rose = np.clip((b - g) / np.maximum(r - g, 25), 0, .90)
    rgb = np.stack((248 + 5*amber, 53 + 140*amber, 28 + 105*rose), axis=-1)
    # Premultiply for filtering so a clear pixel cannot bleed hue into a patch.
    layer = Image.fromarray(np.dstack((rgb * amount[:,:,None], 255 * amount)).round().astype("uint8"))
    layer = Image.frombytes("RGBa", layer.size, layer.tobytes())
    field = np.array(layer.resize((64, 24), Image.Resampling.LANCZOS).convert("RGBA"))
    field[field[:, :, 3] < 4, :3] = [248, 88, 43]
    return Image.fromarray(field)


if __name__ == "__main__":
    atlas = Image.new("RGBA", (64, 96))
    for row, (cue, time, stations) in enumerate(SAMPLES):
        atlas.paste(pigment_map(ROOT / f"web/media/y4_nitoDnZw/{cue}.mp4", time, stations), (0, row*24))
    atlas.save(ROOT / "assets/dat-guppy-pigment.png", optimize=True)
