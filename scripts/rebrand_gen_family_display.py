#!/usr/bin/env python3
"""Change GUI display names, not package IDs, file formats, protocol names or engine APIs."""

from __future__ import annotations

import json
from pathlib import Path
import re

from import_gen_family import DISPLAY_NAMES, NATIVE_NAMES, ROOT

MAIN_CASES = {
    "GenPDF": ("apps/pdfcraft/src/main.rs", rb'(?<=\{ ")PdfCraft(?=(?: Nightly)?" \})'),
    "GenAnything": ("apps/craft-anything/src/main.rs", rb'(?<=\{ ")Craft Anything(?=(?: Nightly)?" \})'),
    "GenSolid": ("apps/solidcraft/src/main.rs", rb'(?<=eframe::run_native\(")SolidCraft(?=")'),
}
ART_CASES = {
    "crates/desktop/artcraft/tauri.conf.json": rb'(?<="productName": ")ArtCraft(?=")',
    "crates/desktop/artcraft/tauri-mac.conf.json": rb'(?<="productName": ")ArtCraft(?=")',
}

def rebrand(folder: Path) -> None:
    name = folder.name
    original = DISPLAY_NAMES[name].encode()
    report_path = folder/"GEN-IMPORT.json"
    cfg = json.loads(report_path.read_text(encoding="utf-8"))
    native_files: dict[str, int] = {}
    if name in NATIVE_NAMES:
        file = NATIVE_NAMES[name]
        # These x2 specialized modules hold label-only constants, assertions and comments;
        # camelcase branding is matched only within displayed string literals.
        candidates = {file: rb'(?<=")'+re.escape(original)+rb'(?=[ "])|(?<=\\u\{2014\} )'+re.escape(original)+rb'(?=[ "])'}
    elif name in MAIN_CASES:
        file, pattern = MAIN_CASES[name]
        candidates = {file: pattern}
    elif name == "GenArt":
        candidates = ART_CASES
    else:
        raise ValueError(f"No native title rule for {name}")
    for file, regex in candidates.items():
        path = folder / file
        raw = path.read_bytes()
        new, count = re.subn(regex, name.encode(), raw)
        if count:
            path.write_bytes(new)
            native_files[file] = count
        elif name.encode() not in raw:
            raise ValueError(f"Display title not found in {path}")
    if native_files:
        cfg["native_display_title_changes"] = native_files
        report_path.write_text(json.dumps(cfg,indent=2,ensure_ascii=False)+"\n", encoding="utf-8")
    print(f"{name}: {sum(native_files.values())} native title literals")

def main() -> None:
    import argparse
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("names", nargs="*", choices=None)
    ns = parser.parse_args()
    for name in ns.names or list(DISPLAY_NAMES):
        rebrand(ROOT/"apps"/name)

if __name__ == "__main__":
    main()
