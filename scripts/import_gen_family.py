#!/usr/bin/env python3
"""Import checked-out pinned upstreams safely into apps/ without adding their Git histories.

Usage: python scripts/import_gen_family.py /path/to/checkouts [GenName ...]
The checkouts must contain Git repositories named by suite.json, each at its exact pin.
No upstream code is executed; the only additional dependency is Pillow for new icon artwork.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import re
import shutil
import stat
import subprocess
import tempfile
from pathlib import Path, PurePosixPath

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[1]
LEGAL = re.compile(r"^(LICENSE|COPYING|NOTICE|ATTRIBUTION|COPYRIGHT|OFL|THIRD.PARTY.LICENSE)", re.I)
ART_RESOURCES = "frontend/apps/artcraft/app/public/resources/"
ART_RIGHTS_EXCLUSIONS = (
    "sound/", "memes/", "skybox/gray/", "skybox/night/",
    "pose/Lumine Idle cycle.vmd", "characters_gif/",
)
BRAND_IMAGES = {".svg", ".png", ".ico", ".icns", ".gif", ".webp", ".jpg", ".jpeg"}
SVG = """<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 128 128">
<title>{name}</title><rect x="7" y="7" width="114" height="114" rx="26" fill="#121d35"/>
<path d="M92 39H51L36 54V76L51 91H87V67H66" fill="none" stroke="#64e3c9" stroke-width="14" stroke-linecap="round" stroke-linejoin="round"/>
</svg>
"""

NATIVE_NAMES = {
    nest: file for file, names in {
        "crates/ui-egui/src/os_window.rs": ("GenPhoto", "GenVector", "GenFilm", "GenWord", "GenSound", "GenDeck", "GenTexture"),
        "crates/ui-egui/src/channel.rs": ("GenLight", "GenEffect", "GenDesign", "GenFig", "GenGrid"),
    }.items() for nest in names
}

DISPLAY_NAMES = {
    "GenPhoto": "PhotoCraft", "GenVector": "VectorCraft", "GenFilm": "FilmCraft",
    "GenLight": "LightCraft", "GenPDF": "PdfCraft", "GenEffect": "EffectCraft",
    "GenDesign": "DesignCraft", "GenFig": "FigCraft", "GenWord": "WordCraft",
    "GenSound": "SoundCraft", "GenDeck": "DeckCraft", "GenGrid": "GridCraft",
    "GenTexture": "TextureCraft", "GenAnything": "Craft Anything",
    "GenSolid": "SolidCraft", "GenArt": "ArtCraft",
}

def git(folder: Path, *args: str) -> bytes:
    return subprocess.check_output(["git", "-C", str(folder), *args])

def write_icon(src: Path, out: Path, app: str) -> None:
    w = h = 128
    if src.suffix.lower() == ".svg":
        header = src.read_text(errors="replace")[:32768]
        size = re.search(r'<svg[^>]*\bwidth="(\d+)(?:px)?"[^>]*\bheight="(\d+)(?:px)?"', header)
        if size:
            w, h = map(int, size.groups())
        out.write_text(SVG.format(name=app, w=w, h=h), encoding="utf-8")
        return
    with Image.open(src) as original:
        w, h = original.size
    k = 3
    if src.suffix.lower() == ".icns":
        w = h = 1024
        k = 1
    im = Image.new("RGBA", (w*k, h*k))
    draw = ImageDraw.Draw(im)
    n = min(w, h) * k
    offx, offy = (w*k-n)/2, (h*k-n)/2
    pts = lambda p: (int(offx+p[0]*n/128),int(offy+p[1]*n/128))
    draw.rounded_rectangle([pts((7,7)),pts((121,121))], radius=int(26*n/128), fill="#121d35")
    glyph = [(92,39),(51,39),(36,54),(36,76),(51,91),(87,91),(87,67),(66,67)]
    draw.line([pts(p) for p in glyph], width=max(1,int(14*n/128)), fill="#64e3c9", joint="curve")
    im = im.resize((w,h), Image.Resampling.LANCZOS)
    if src.suffix.lower() in {".jpg", ".jpeg"}:
        im = im.convert("RGB")
    im.save(out)

def is_notice(p: PurePosixPath) -> bool:
    return bool(LEGAL.match(p.name)) or p.suffix.lower() == ".attribution"

def decision(app: str, p: PurePosixPath, open_solid_icons: set[str]) -> tuple[str, str] | None:
    s = str(p)
    if is_notice(p):
        return None
    if p.parts[:2] == ("docs", "brand"):
        return ("replace", "Upstream brand mark") if p.suffix.lower() in BRAND_IMAGES else ("exclude", "Upstream brand kit")
    if p.parts[:2] == ("assets", "app-icon"):
        if p.suffix.lower() in BRAND_IMAGES:
            return ("replace", "Independent application icon")
        if p.name.startswith("icon-source.") or p.name == "nightly-provenance.json":
            return ("exclude", "Upstream icon-authoring source or stale icon provenance metadata")
    if app == "GenArt":
        if s.startswith(ART_RESOURCES) and any(s[len(ART_RESOURCES):].startswith(x) for x in ART_RIGHTS_EXCLUSIONS):
            return "exclude", "Third-party media expressly excluded from the license in NOTICE"
        if s.startswith(ART_RESOURCES + "images/services/") and p.suffix.lower() in BRAND_IMAGES:
            return "replace", "Provider trademark artwork outside project license"
        if s.startswith("crates/desktop/artcraft/icons/") or ("artcraft" in p.name.lower() and p.suffix.lower() in BRAND_IMAGES):
            if p.suffix.lower() in BRAND_IMAGES:
                return "replace", "Independent application icon/brand mark"
    if app == "GenSolid":
        if s.startswith("crates/look/icons/design/svg/") and s not in open_solid_icons:
            return "exclude", "Interface icon artwork not licensed for redistribution under MIT/Apache"
        if s.startswith(("assets/icons/app/", "assets/branding/", "assets/styles/web/loading-logo.svg")):
            if p.suffix.lower() in BRAND_IMAGES:
                return "replace", "Independent application icon/brand mark"
            if p.suffix in {".car", ".json"} or ".icon" in s:
                return "exclude", "Upstream compiled/Apple authoring brand asset covered by LICENSE-BRAND"
    return None

def promote(source: Path, app: dict) -> dict:
    name = app["name"]
    assert re.fullmatch(r"Gen[A-Za-z]+", name)
    revision = git(source, "rev-parse", "HEAD").decode().strip()
    if revision != app["revision"]:
        raise ValueError(f"{name}: wrong revision {revision}")
    if git(source, "status", "--porcelain", "--untracked-files=no"):
        raise ValueError(f"{name}: checkout has modified tracked files")
    legal_files = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")
    for f in legal_files:
        if not (source/f).is_file():
            raise ValueError(f"{name}: missing {f}")
    notice = (source/"NOTICE").read_text()
    if not re.search(r"MIT License or the Apache License", notice, re.I):
        raise ValueError(f"{name}: dual license not identified in NOTICE")
    open_solid_icons: set[str] = set()
    if name == "GenSolid":
        for row in (source/"ATTRIBUTION.md").read_text().splitlines():
            columns = [cell.strip() for cell in row.strip("|").split("|")]
            if len(columns) == 4 and columns[0].startswith("crates/look/icons/design/svg/") and columns[3] == "MIT OR Apache-2.0":
                open_solid_icons.add(columns[0])
        if not open_solid_icons:
            raise ValueError("GenSolid: attribution did not identify dual-licensed interface assets")
    path = ROOT/"apps"/name
    if path.exists():
        raise FileExistsError(path)
    path.parent.mkdir(exist_ok=True)
    exclusions: list[dict] = []
    replaced: list[dict] = []
    titles: list[str] = []
    tracked = git(source, "ls-tree", "-r", "-z", "HEAD").split(b"\x00")
    with tempfile.TemporaryDirectory(prefix=f".{name}-", dir=path.parent) as tmp:
        target = Path(tmp)/name
        target.mkdir()
        upstream_files = 0
        for line in filter(None, tracked):
            fields, rel = line.split(b"\t", 1)
            mode, kind, oid = fields.decode().split()
            p = PurePosixPath(rel.decode())
            if p.is_absolute() or ".." in p.parts or ".git" in p.parts:
                raise ValueError(f"{name}: unsafe tracked path {p}")
            upstream_files += 1
            if kind != "blob":
                raise ValueError(f"{name}: review submodule {p}")
            old = source / p
            if mode == "120000":
                link = old.readlink()
                resolved = (old.parent/link).resolve(strict=True)
                if link.is_absolute() or not resolved.is_relative_to(source.resolve()) or ".git" in resolved.relative_to(source.resolve()).parts:
                    raise ValueError(f"{name}: unsafe symlink {p}")
                out = target/p
                out.parent.mkdir(parents=True, exist_ok=True)
                out.symlink_to(link)
                continue
            with old.open("rb") as f:
                if f.read(48).startswith(b"version https://git-lfs.github.com/spec/v1"):
                    raise ValueError(f"{name}: materialize LFS object {p} after its license is reviewed")
            if old.stat().st_size >= 95*1024*1024:
                raise ValueError(f"{name}: GitHub size review required for {p}")
            rule = decision(name, p, open_solid_icons)
            out = target/p
            if rule and rule[0] == "exclude":
                exclusions.append({"path": str(p), "upstream_blob": oid, "reason": rule[1]})
                continue
            out.parent.mkdir(parents=True, exist_ok=True)
            if rule:
                write_icon(old, out, name)
                replaced.append({"path": str(p), "upstream_blob": oid, "reason": rule[1]})
                continue
            shutil.copyfile(old, out)
            if mode == "100755":
                out.chmod(out.stat().st_mode | stat.S_IXUSR | stat.S_IXGRP | stat.S_IXOTH)
            if p.name == "index.html" and p.parts[0] in {"apps", "frontend"}:
                data = old.read_bytes()
                changed, count = re.subn(
                    rb"(?<=<title>)"+re.escape(DISPLAY_NAMES[name].encode())+rb"(?=[ <])",
                    name.encode(), data, flags=re.I)
                if count:
                    out.write_bytes(changed)
                    titles.append(str(p))
        report = {
            "app": name, "upstream": app["upstream"], "commit": revision,
            "license": "MIT OR Apache-2.0 for upstream code; see unchanged NOTICE for exceptions",
            "legal_sha256": {f: hashlib.sha256((target/f).read_bytes()).hexdigest() for f in legal_files},
            "upstream_tree_files": upstream_files, "excluded": exclusions,
            "replaced_artwork": replaced, "web_title_changes": titles,
            "native_executables": "upstream compatibility identifiers preserved in the source snapshot",
            "verified_builds": [],
        }
        (target/"GEN-IMPORT.json").write_text(json.dumps(report,indent=2,ensure_ascii=False)+"\n", encoding="utf-8")
        (target/"GEN-IMPORT.md").write_text(
            f"# {name}\n\nIndependent source snapshot based on [{app['upstream']}](https://github.com/{app['upstream']}/tree/{revision}). "
            "Original legal notices and attribution remain with the source. "
            "GEN icons are independently drawn; historical asset notices still describe the upstream files.\n\n"
            f"See [GEN-IMPORT.json](GEN-IMPORT.json) for all {len(exclusions)} omitted files, "
            f"{len(replaced)} brand substitutions, and web title changes. "
            "Source import does not mean this is a tested desktop release or a deployed browser application.\n", encoding="utf-8")
        target.rename(path)
    return report

def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("upstreams", type=Path)
    parser.add_argument("names", nargs="*")
    ns = parser.parse_args()
    apps = [a for a in json.loads((ROOT/"suite.json").read_text()) if a["name"] != "GenCAD"]
    names = set(ns.names or [a["name"] for a in apps])
    if names - {a["name"] for a in apps}:
        parser.error("unrecognized app name(s): " + ", ".join(sorted(names-{a["name"] for a in apps})))
    for app in apps:
        name = app["name"]
        if name in names:
            r = promote(ns.upstreams/name, app)
            print(f"{name}: {r['upstream_tree_files']} files, {len(r['excluded'])} excluded, "
                  f"{len(r['replaced_artwork'])} brand replacements", flush=True)

if __name__ == "__main__":
    main()
