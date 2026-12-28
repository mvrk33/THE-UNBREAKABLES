"""Writes app/assets/licences.txt: the licence texts that must travel with the app.

    python tools/make_licences.py        (from any folder; needs cargo, no network)

Run it again after changing Cargo.toml or Cargo.lock. The app shows the file with the
button "Licences" on the Privacy page.
"""
import html, json, os, re, subprocess
from pathlib import Path

app = Path(__file__).resolve().parent.parent / "app"
cargo = Path.home() / ".cargo" / "bin" / "cargo.exe"
cargo = str(cargo) if cargo.exists() else "cargo"
TARGET = "x86_64-pc-windows-gnu"
run = lambda *a: subprocess.run([cargo, *a], cwd=app, check=True, capture_output=True, text=True, encoding="utf-8").stdout
used = {tuple(l.split("|")[0].split()[:2]) for l in run("tree", "--offline", "-e", "normal", "--target", TARGET, "--prefix", "none", "-f", "{p}|").splitlines() if "|" in l and "proc-macro)" not in l}
packages = [p for p in json.loads(run("metadata", "--offline", "--format-version", "1", "--filter-platform", TARGET))["packages"] if (p["name"], "v" + p["version"]) in used and p["name"] != "unbreakables"]

texts, missing = {}, []
for p in sorted(packages, key=lambda p: p["name"]):
    folder = Path(p["manifest_path"]).parent
    files = sorted(f for f in folder.iterdir() if f.is_file() and f.name.upper().startswith(("LICENSE", "LICENCE", "COPYING", "COPYRIGHT", "NOTICE")))
    # Where we may choose, the MIT licence is the short one.
    if "MIT" in p["license"]:
        files = [f for f in files if "MIT" in f.name.upper()] or [f for f in files if "APACHE" not in f.name.upper()] or files
    if not files:
        missing.append(f"{p['name']} {p['version']} ({p['license']})")
    for f in files:
        texts.setdefault(f.read_text(encoding="utf-8", errors="replace").replace("\r\n", "\n").strip(), []).append(f"{p['name']} {p['version']}")

line = "\n" + "-" * 78 + "\n"
out = """THE UNBREAKABLES: LICENCES OF THE PARTS IT IS MADE WITH

The app itself, its characters, pictures and words are our own work. It also
contains the software and the lettering below. Their authors allow this and ask
that these texts come with the app.
"""
for t, names in texts.items():
    out += line + ", ".join(names) + "\n\n" + t + "\n"
rust = Path(subprocess.run([str(Path(cargo).with_name("rustc.exe")) if os.sep in cargo else "rustc", "--print", "sysroot"], check=True, capture_output=True, text=True, cwd=app).stdout.strip())
mit = rust / "share" / "doc" / "rust" / "licenses" / "MIT.txt"
out += line + "The Rust standard library (MIT or Apache-2.0)\nCopyright (c) The Rust Project Contributors\n\n" + mit.read_text(encoding="utf-8").strip() + "\n"
# The parts of other people inside the standard library, as Rust's own list gives them.
page = (rust / "share" / "doc" / "rust" / "COPYRIGHT-library.html").read_text(encoding="utf-8")
inside = {}
for part in re.split(r"<h3>", page)[1:]:
    name = re.match(r"\W*([\w-]+?)-(\d[^<]*)</h3>", part)
    if not name or name[1] not in ("addr2line", "adler2", "cfg-if", "gimli", "hashbrown", "memchr", "miniz_oxide", "object", "rustc-demangle", "rustc-literal-escaper"):
        continue
    notes = [(html.unescape(f), html.unescape(t).strip()) for f, t in re.findall(r"<summary><code>(.*?)</code></summary>\s*<pre>(.*?)</pre>", part, re.S)]
    for f, t in [n for n in notes if "MIT" in n[0].upper()] or notes:
        inside.setdefault(t, []).append(f"{name[1]} {name[2]}")
for t, names in inside.items():
    out += line + "Inside the Rust standard library: " + ", ".join(names) + "\n\n" + t + "\n"
print("inside the standard library:", sorted(n for v in inside.values() for n in v))
out += line + """Runtime parts of the GNU compiler for Windows (libgcc and MinGW-w64)

libgcc is under the GNU General Public License, version 3, with the GCC Runtime
Library Exception, version 3.1, which follows. The exception allows it to be part of
programs under any licence.
The MinGW-w64 runtime is under permissive licences.
See https://www.mingw-w64.org

""" + (rust / "share" / "doc" / "COPYING.RUNTIME").read_text(encoding="utf-8").strip() + "\n"
out += line + "Headline letters: the bold Latin part of Baloo 2, renamed\n\n" + (app / "assets" / "Baloo2-OFL.txt").read_text(encoding="utf-8").strip() + "\n"
(app / "assets" / "licences.txt").write_text(out, encoding="utf-8", newline="\r\n")
print(len(packages), "packages,", len(texts), "texts,", len(out) // 1024, "KB")
print("without a licence file of their own:", missing or "none")
