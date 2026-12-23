#!/usr/bin/env python3
"""Writes ../licenses/third-party-windows.txt: the licence texts of every Rust library in the Windows app.
Run it after changing Cargo.toml or Cargo.lock, then sync AboutKit (about-page.json links the file)."""
import json, pathlib, re, subprocess

HERE = pathlib.Path(__file__).resolve().parent
TARGET = "x86_64-pc-windows-msvc"


def run(*args):
    return subprocess.run(["cargo", *args], cwd=HERE, check=True, capture_output=True, text=True).stdout


tree = run("tree", "--locked", "--target", TARGET, "-e", "normal,no-proc-macro", "--prefix", "none", "-f", "{p}")
used = {tuple(line.split()[:2]) for line in tree.splitlines() if line}
packages = json.loads(run("metadata", "--locked", "--format-version", "1", "--filter-platform", TARGET))["packages"]
libs = sorted((p for p in packages if p["source"] and (p["name"], "v" + p["version"]) in used), key=lambda p: p["name"])

texts, missing = {}, []   # licence text -> the libraries that carry it
for p in libs:
    folder, name = pathlib.Path(p["manifest_path"]).parent, f"{p['name']} {p['version']}"
    files = sorted(f for f in folder.iterdir() if f.is_file() and re.match(r"(?i)(licen[cs]e|copying|notice|unlicense)", f.name))
    # where a library offers a choice, MIT (or else the first licence) is enough
    if len(files) > 1 and " AND " not in (p["license"] or ""):
        files = [f for f in files if "mit" in f.name.lower()] or files
    if not files:
        missing.append(name)
    for f in files:
        texts.setdefault(f.read_text("utf-8", "replace").replace("\r\n", "\n").strip(), []).append(name)

for f in sorted((HERE / "licences").glob("*.txt")):   # texts that don't come with the crates
    texts.setdefault(f.read_text("utf-8").strip(), []).append(f.stem)
    missing = [m for m in missing if not m.startswith(f.stem)]

rule = "=" * 78
out = ["Open-source libraries in Photo Measure for Windows", "",
       "Source code of each: https://crates.io/crates/<name>", ""]
out += [f"{p['name']} {p['version']}  ({p['license']})" for p in libs]
if missing:
    out += ["", "No licence file comes with these; the licence named above applies: " + ", ".join(missing)]
for text, names in sorted(texts.items(), key=lambda t: t[1][0]):
    out += ["", rule, ", ".join(names), rule, "", text]
path = HERE.parent / "licenses" / "third-party-windows.txt"
path.parent.mkdir(exist_ok=True)
path.write_text("\n".join(out) + "\n", "utf-8")
print(f"{len(libs)} libraries, {len(texts)} texts, {path.stat().st_size // 1024} KB; without a file: {missing}")
