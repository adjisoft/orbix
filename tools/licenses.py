#!/usr/bin/env python3
"""Collects the licence texts of the Rust crates inside the APK -> assets/licenses/rust-crates.txt.

Run it after a change to Cargo.lock.
"""
import json, subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TARGET = "aarch64-linux-android"
def cargo(*args): return subprocess.run(["cargo", *args], cwd=ROOT, check=True, capture_output=True, text=True).stdout

used = {tuple(l.split()[:2]) for l in cargo("tree", "--target", TARGET, "-e", "normal", "--prefix", "none").splitlines() if l}
out = ["Orbix contains the following Rust crates. Where a crate offers a choice of licences, each text it ships is given.\n"]
for p in sorted(json.loads(cargo("metadata", "--format-version", "1", "--filter-platform", TARGET))["packages"], key=lambda p: (p["name"], p["version"])):
    if p["name"] == "orbix" or (p["name"], "v" + p["version"]) not in used: continue
    texts = sorted(f for f in Path(p["manifest_path"]).parent.iterdir() if f.is_file() and f.name.upper().startswith(("LICENSE", "LICENCE", "COPYING", "UNLICENSE", "NOTICE")))
    out.append(f"{'=' * 80}\n{p['name']} {p['version']}\nLicence: {p['license']}\nSource: {p['repository'] or 'https://crates.io/crates/' + p['name']}\n")
    if not texts: print("no licence text shipped:", p["name"], p["version"], p["license"], p["authors"])
    if not texts: out.append(f"Authors: {', '.join(p['authors']) or 'see the source'}\n")
    # The long Apache text is the same everywhere, so it is given once, at the end
    out += [f"--- {f.name}\n{f.read_text(errors='replace').strip()}\n" for f in texts if "APACHE" not in f.name.upper()]
    apache = next((f for f in texts if "APACHE" in f.name.upper()), None)
    if apache: last = apache.read_text(errors="replace").strip()
out.append(f"{'=' * 80}\nApache License 2.0, for the crates above that offer it\n\n{last}\n")
(ROOT / "assets/licenses/rust-crates.txt").write_text("\n".join(out))
