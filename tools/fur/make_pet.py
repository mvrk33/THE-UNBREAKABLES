"""Renders every pose of one character and packs them into art/pets/NAME.pack.

    python tools/fur/make_pet.py NAME WORK_FOLDER [SIZE]

Needs Rust and Pillow; takes several minutes. Pictures already in WORK_FOLDER are
kept, so use one folder for each character, and an empty one after changing its shape.
"""
import math, os, struct, subprocess, sys
from io import BytesIO
from pathlib import Path
from PIL import Image

here = Path(__file__).resolve().parent
who = sys.argv[1]
work = Path(sys.argv[2]); work.mkdir(parents=True, exist_ok=True)
HEROES = ("jetstride", "farglow", "skyline", "stormwell", "daybreak", "timeout")
size = int(sys.argv[3]) if len(sys.argv) > 3 else 440 if who in HEROES else 360
high = size * 156 // 190
VIEW = 0.75   # from where a sitting animal is seen; yaw = VIEW looks at the viewer
TURNS, TILTS = [-1.1, -0.75, -0.4, 0.0, 0.4, 0.75, 1.1], [-0.15, 0.12, 0.45]
ANIMALS = ("dog", "cat", "elephant", "eagle", "paperweight")   # these have no hand to wave
# Eyes and mouth while it is happy or talking, and pictures of its power. The Dog and the Commuter have none: their power is their run. The six superheroes use the last line.
OPEN, MOUTH, POWER = {"dog": (0.3, 0.8, 0), "cat": (0.12, 0.35, 10), "elephant": (0.55, 0.7, 8), "eagle": (0.7, 0.45, 8), "commuter": (0.88, 0.7, 0), "longview": (0.9, 0.7, 8), "porter": (0.9, 0.7, 8), "tomorrow": (0.9, 0.7, 8), "refill": (0.9, 0.7, 8), "voltage": (0.9, 0.7, 8), "reach": (0.9, 0.7, 8), "paperweight": (0.6, 0.5, 8)}.get(who, (0.92, 0.7, 8))
sets = [
    [f"walk:{i}/16" for i in range(16)],
    [f"run:{i}/10" for i in range(10)],
    [f"down:{t}" for t in (0.25, 0.5, 0.75, 0.92)],
    [f"sit:{VIEW + y:.2f},{p},1,0,0" for p in TILTS for y in TURNS],
    [f"sit:{VIEW + y:.2f},{p},0,0,0" for p in TILTS for y in TURNS],
    [f"{'sit' if who in ANIMALS else 'wave'}:{VIEW:.2f},0.2,{OPEN},{0.16 * math.sin(i / 6 * math.tau):.3f},{MOUTH + 0.15 * math.sin(i / 3 * math.tau):.2f}" for i in range(6)],
    [f"power:{i / (POWER - 1):.3f}" for i in range(POWER)],
]
# The power of a superhero goes on in a loop once it is there.
if who in HEROES:
    sets[6] += [f"hold:{i}/8" for i in range(8)]
names = [n for s in sets for n in s]
file = lambda n: work / (n.replace(":", "_").replace("/", "_").replace(",", "_") + ".rgba")
todo = [n for n in names if not file(n).exists()]
if todo:
    exe = work / "fur.exe"
    subprocess.run(["rustc", "--edition", "2021", "-C", "opt-level=3", "-C", "target-cpu=native", "-A", "warnings", "-o", str(exe), str(here / "fur.rs")], check=True)
    subprocess.run([str(exe), who, str(work), str(size), *todo], check=True, env={**os.environ, "SAMPLES": "3"})

out, body = b"PET2" + struct.pack("<HH", size, high) + struct.pack("<7H", *map(len, sets)), b""
for n in names:
    im = Image.frombytes("RGBa", (size, high), file(n).read_bytes()).convert("RGBA")
    box = im.getchannel("A").point(lambda a: 255 if a > 6 else 0).getbbox()
    b = BytesIO(); im.crop(box).save(b, "WEBP", quality=86, alpha_quality=90, method=6)
    body += struct.pack("<4HI", box[0], box[1], box[2] - box[0], box[3] - box[1], b.tell()) + b.getvalue()
dest = here.parent.parent / "art" / "pets"; dest.mkdir(parents=True, exist_ok=True)
(dest / f"{who}.pack").write_bytes(out + body)
print(who, len(names), "pictures,", len(out + body) // 1024, "KB")
