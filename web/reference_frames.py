"""Extract stills for the atlas from the bundled offline clips (requires FFmpeg)."""

from concurrent.futures import ThreadPoolExecutor
import json
from pathlib import Path
import subprocess

WEB = Path(__file__).resolve().parent
MEDIA = WEB / "media"
OUTPUT = WEB.parent / "assets" / "field_guide"
FISH_UA = "ZY_k185YS0Q"
NON_ATLAS = {"BcnC5Hkjads", "WHAE2P4s5Yo", "aSx37uRPa7M"}
# Time within each local clip. Some chapters start before the named fish
# appears or before its labelled photograph is overlaid on a mixed tank.
FRAME_OFFSETS = {
    ("O8d7w4lJSq0", 23): 3.5,  # Past the subscription animation.
    ("O8d7w4lJSq0", 456): 3.5,  # Red Coral tank, after White Ghost.
    ("V_yGPiStv1M", 64): 3.5,  # Moscow Blue Green example.
    ("V_yGPiStv1M", 233): 3.5,  # Red Lutino, after Yellow Cobra Albino.
    ("V_yGPiStv1M", 262): 3.5,  # Green Cobra, after Red Lace Metal Head.
    ("G6lnOorAsa0", 60): 2.0,  # Blue Cobra photograph.
    ("G6lnOorAsa0", 82): 2.0,  # Carnation photograph.
}


def extract(item: tuple[str, int]) -> bytes:
    source, second = item
    clip = MEDIA / source / f"{second}.mp4"
    duration = float(subprocess.check_output([
        "ffprobe", "-v", "error", "-show_entries", "format=duration", "-of", "csv=p=0", clip
    ]))
    # Fish UA charts stay centred. Keep their full clip resolution for the
    # individual photo crops, and take the live comparison shots at the cue.
    time = min(0.65, duration * 0.22) if source != FISH_UA else 0.10
    time = FRAME_OFFSETS.get((source, second), time)
    limit = 960 if source == FISH_UA else 640
    return subprocess.check_output([
        "ffmpeg", "-v", "error", "-nostdin", "-threads", "1", "-ss", str(time),
        "-i", clip, "-map", "0:v:0", "-frames:v", "1", "-an",
        "-vf", f"scale={limit}:{limit}:force_original_aspect_ratio=decrease:force_divisible_by=2",
        "-c:v", "mjpeg", "-q:v", "4", "-f", "image2pipe", "-"
    ])


def main() -> None:
    clips = json.loads((MEDIA / "clips.json").read_text(encoding="utf-8"))
    items = [
        (source, second)
        for source, seconds in sorted(clips.items())
        if source not in NON_ATLAS
        for second in sorted(seconds)
    ]
    frames = bytearray()
    index: dict[str, dict[int, list[int]]] = {}
    with ThreadPoolExecutor(max_workers=6) as pool:
        for (source, second), still in zip(items, pool.map(extract, items), strict=True):
            if not still.startswith(b"\xff\xd8") or not still.endswith(b"\xff\xd9"):
                raise ValueError(f"Missing still for {source} at {second}")
            start = len(frames)
            frames.extend(still)
            index.setdefault(source, {})[second] = [start, len(frames)]
    (OUTPUT / "reference-frames.bin").write_bytes(frames)
    (OUTPUT / "reference-frames.json").write_text(json.dumps(index, separators=(",", ":")) + "\n", encoding="utf-8")
    print(f"{len(items)} frames, {len(frames):,} bytes")


if __name__ == "__main__":
    main()
