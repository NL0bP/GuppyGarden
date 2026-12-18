"""Export both rest meshes from the repository root, without rendering.

PowerShell:
& 'D:\\Program Files\\Blender Foundation\\Blender 4.5.17\\blender.exe' --background --factory-startup --python-exit-code 1 --python examples/blender/export_game_mesh.py

The game mirrors the near flank and applies its own phenotype dimensions.
Layout (no header): male, female, fan, delta; 41 body and 6 lip rings per fish; each ring is the
longitudinal UV coordinate followed by 17 (x, half-width, z) triples.
The additional inspector mesh contains the male and female at all 217
stations, with all 49 points on the near half of each cross-section.
All components are little-endian float32 in units of standard length.
"""
import json
from pathlib import Path
from struct import Struct
import sys

HERE = Path(__file__).resolve().parent
sys.dont_write_bytecode = True
sys.path.insert(0, str(HERE))
from guppy_studio import Guppy


# Pick the coarse LOD first, keeping the gill, orbit, jaw and muzzle dense.
# Interleave extra stations so dropping odd records retains both endpoints.
COARSE = (0, 13, 24, 34, 44, 54, 64, 74, 84, 94, 104, 114, 124, 132,
          139, 145, 151, 159, 168, 177, 184)
RINGS = [i for a, b in zip(COARSE, COARSE[1:]) for i in (a, (a + b) // 2)] + [184, 188, 192, 196, 204, 212, 216]
RECORD = Struct("<52f")


def export_body(fish, output, detail=None):
    mesh = fish.body.data
    if len(mesh.vertices) != 217 * 96:
        raise ValueError("Body loft topology changed; update the game sampling indices")
    # Read the original u, not vertex.x: the peduncle projects into the tail.
    surface = mesh.uv_layers["Surface"].data
    stations = {}
    for loop in mesh.loops:
        i, j = divmod(loop.vertex_index, 96)
        if j == 24:
            stations[i] = surface[loop.index].uv.x
    if detail is not None:
        full_ring = Struct("<148f")
        for i in range(217):
            values = [stations[i]]
            for j in range(24, 73):
                x, y, z = mesh.vertices[i * 96 + j].co
                values.extend((x / fish.L, abs(y) / fish.L, z / fish.L))
            detail.extend(full_ring.pack(*values))
    for i in RINGS:
        values = [stations[i]]
        for j in range(24, 73, 3):
            x, y, z = mesh.vertices[i * 96 + j].co
            values.extend((x / fish.L, abs(y) / fish.L, z / fish.L))
        output.extend(RECORD.pack(*values))


def main():
    source = json.loads((HERE / "guppy_video.json").read_text(encoding="utf-8-sig"))
    profiles = {item["sex"]: item for item in source["fish"]}
    output = bytearray()
    detail = bytearray()
    for sex, depth, width in (("male", 24.5, 17.4), ("female", 30.5, 22.6)):
        data = dict(profiles[sex], body_depth_pct=depth, body_width_pct=width,
                    head_width_pct=100, eye_pct=100)
        export_body(Guppy(data), output, detail)
    drawings = []
    for form in ("outline", "delta"):
        outline = json.loads((HERE / f"guppy_{form}.json").read_text(encoding="utf-8"))
        drawing = Guppy(outline["fish"][0])
        export_body(drawing, output)
        drawings.append(drawing)
    if len(output) != len(RINGS) * 4 * RECORD.size:
        raise ValueError(f"Unexpected game mesh size: {len(output)}")
    path = HERE.parents[1] / "assets" / "guppy-body-detail.bin"
    path.write_bytes(detail)
    print(f"Exported {path} ({path.stat().st_size} bytes)")
    path = path.with_name("guppy-body-3d.bin")
    path.write_bytes(output)
    print(f"Exported {path} ({path.stat().st_size} bytes)")
    # Nine nodes on every sampled ray. Extra columns preserve scallops.
    output = bytearray()
    for drawing in drawings:
        export_fins(drawing, output)
    path = path.with_name("guppy-outline-fins.bin")
    path.write_bytes(output)
    print(f"Exported {path} ({path.stat().st_size} bytes)")


def export_fins(drawing, output):
    xyz = Struct("<3f")
    for name, columns in (("Caudal",49), ("Dorsal",25), ("Anal",17),
                          ("Pectoral.L",25), ("Pectoral.R",25),
                          ("Pelvic.L",13), ("Pelvic.R",13)):
        obj,_,nu,nv = drawing.fins[name]
        for i in range(columns):
            for j in range(9):
                index = round(i*nu/(columns-1))*(nv+1)+round(j*nv/8)
                output.extend(xyz.pack(*(obj.data.vertices[index].co/drawing.L)))


if __name__ == "__main__":
    main()
