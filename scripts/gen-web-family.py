#!/usr/bin/env python3
"""Build a verified pinned GEN web source entry without promoting it to the portal."""
import argparse
import gzip
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
import tomllib
import zlib

TOOL = Path(__file__).resolve()
DEFAULT_ROOT = TOOL.parent.parent
MATRIX_FILE = TOOL.with_suffix(".json")
WASM_TARGET = "wasm32-unknown-unknown"
TRUNK = "0.22.2"
WASM_HEADER = bytes.fromhex("0061736d01000000")
TEXTURE_STORED_LIMIT = 24 * 1024 * 1024
TEXTURE_DECODED_LIMIT = 512 * 1024 * 1024

def read_json(path: Path):
    return json.loads(path.read_text(encoding="utf-8"))

def digest(path: Path):
    with path.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()

def validate_matrix(root: Path):
    matrix = read_json(MATRIX_FILE)
    suite = {a["name"]: a for a in read_json(root / "suite.json")}
    if set(matrix) != set(suite) - {"GenCAD"}:
        raise ValueError("Web matrix must cover exactly the suite other than GenCAD")
    for name, row in matrix.items():
        for entry in ("entry","legacyEntry"):
            path = Path(row[entry])
            if not re.fullmatch(r"Gen[A-Za-z]+", name) or path.is_absolute() or ".." in path.parts:
                raise ValueError(f"{name}: unsafe entry")
        if row["mode"] not in ("trunk", "xtask", "native", "blocked"):
            raise ValueError(f"{name}: unknown mode")
    return matrix, suite

def verify_source(root: Path, name: str, expected: dict, hashes: dict):
    app = root / "apps" / name
    modern = (app / "GEN-PROVENANCE.json").is_file()
    provenance_name = "GEN-PROVENANCE.json" if modern else "GEN-IMPORT.json"
    provenance = read_json(app / provenance_name)
    keys = ("name","revision") if modern else ("app","commit")
    if (provenance[keys[0]] != expected["name"] or
        provenance["upstream"] != expected["upstream"] or
        provenance[keys[1]] != expected["revision"]):
        raise ValueError(f"{name}: source provenance does not match suite.json")
    if not {"LICENSE-MIT","LICENSE-APACHE","NOTICE"} <= hashes.keys():
        raise ValueError(f"{name}: mandatory legal hashes are missing")
    if not modern and provenance["legal_sha256"] != hashes:
        raise ValueError(f"{name}: local import records do not match audited hashes")
    for filename, sha in hashes.items():
        if Path(filename).name != filename or digest(app / filename) != sha:
            raise ValueError(f"{name}: original legal record changed: {filename}")
    return app, modern, provenance_name


def run(args, cwd, env):
    print("+", *map(str,args), flush=True)
    subprocess.run(args,cwd=cwd,env=env,check=True)

def validate_texture_gzip(path: Path, entry_html: str):
    # GenTexture's Trunk config deliberately stores gzip in the .wasm file.
    # Require the pinned generated loader to fetch and decode that exact file.
    if f"await fetch('./{path.name}')" not in entry_html:
        raise ValueError(f"No GenTexture loader fetch for gzip WASM: {path.name}")
    if "new DecompressionStream('gzip')" not in entry_html:
        raise ValueError("Missing GenTexture Trunk gzip decoder")
    if path.stat().st_size > TEXTURE_STORED_LIMIT:
        raise ValueError(f"Gzip WASM exceeds GenTexture's 24 MiB transfer budget: {path.name}")
    try:
        # Read through EOF to verify the gzip footer/CRC, without allocating a
        # whole uncompressed module in memory. Do not accept a magic prefix alone.
        with gzip.open(path, "rb") as stream:
            if stream.read(len(WASM_HEADER)) != WASM_HEADER:
                raise ValueError(f"Gzip body is not WebAssembly v1: {path.name}")
            size = len(WASM_HEADER)
            while chunk := stream.read(1024 * 1024):
                size += len(chunk)
                if size > TEXTURE_DECODED_LIMIT:
                    raise ValueError(f"Decoded GenTexture WASM exceeds 512 MiB: {path.name}")
            if size == len(WASM_HEADER):
                raise ValueError(f"Gzip body has no WebAssembly sections: {path.name}")
    except (OSError, EOFError, zlib.error) as error:
        raise ValueError(f"Invalid GenTexture gzip WASM: {path.name}") from error

def validate_bundle(bundle: Path, *, app_name: str | None = None):
    if not (bundle / "index.html").is_file() or not (bundle / "index.html").stat().st_size:
        raise ValueError("Real browser entry missing")
    files = sorted(bundle.rglob("*"))
    if any(p.is_symlink() for p in files):
        raise ValueError("Unexpected symbolic link in generated bundle")
    wasm = []
    texture_decoders = 0
    for path in files:
        if path.suffix == ".wasm":
            with path.open("rb") as stream:
                header = stream.read(len(WASM_HEADER))
            if (app_name == "GenTexture" and path.parent == bundle
                    and re.fullmatch(r"gentexture-web-[0-9a-f]+_bg\.wasm", path.name)):
                if not header.startswith(b"\x1f\x8b\x08"):
                    raise ValueError(f"Expected GenTexture gzip WASM: {path.name}")
                validate_texture_gzip(path, (bundle / "index.html").read_text(encoding="utf-8"))
                texture_decoders += 1
            elif header != WASM_HEADER or path.stat().st_size <= len(WASM_HEADER):
                raise ValueError(f"Invalid WebAssembly file: {path.name}")
            wasm.append(path.relative_to(bundle).as_posix())
    if app_name == "GenTexture" and texture_decoders != 1:
        raise ValueError("Expected one GenTexture loader-compressed WASM module")
    if not wasm or not any(p.is_file() and p.suffix in (".js",".mjs") for p in files):
        raise ValueError("Expected WebAssembly and browser loader")
    return wasm

def install_tools(row, bindgen, app, env):
    run(["rustup","toolchain","install",row["rust"],"--profile","minimal","--target",WASM_TARGET], app, env)
    if row["mode"] == "xtask":
        run(["cargo","install","--locked","wasm-bindgen-cli","--version",bindgen],app,env)

def build(root: Path, name: str, out: Path, row: dict, expected: dict, install: bool):
    if row["mode"] not in ("xtask","trunk"):
        raise ValueError(f"{name}: {row['notes']}")
    if out.exists():
        raise ValueError(f"Refusing to overwrite: {out}")
    app, modern, provenance = verify_source(root,name,expected,row["legal"])
    entry_path = row["entry" if modern else "legacyEntry"]
    package = row.get("package" if modern else "legacyPackage")
    env = dict(os.environ, RUSTUP_TOOLCHAIN=row["rust"], CARGO_NET_GIT_FETCH_WITH_CLI="true")
    env.pop("CRAFT_FONTS_DIR",None)
    env.pop("CRAFT_FONTS_REQUIRED",None)
    lock = app / "Cargo.lock"
    lock_sha = digest(lock)
    lock_data = tomllib.loads(lock.read_text(encoding="utf-8"))
    choices = {p["version"] for p in lock_data["package"] if p["name"] == "wasm-bindgen"}
    if len(choices) != 1:
        raise ValueError(f"{name}: cannot determine a unique wasm-bindgen version")
    bindgen = choices.pop()
    if install: install_tools(row,bindgen,app,env)

    out.parent.mkdir(parents=True,exist_ok=True)
    with tempfile.TemporaryDirectory(prefix=f".gen-web-{name}-", dir=out.parent) as tmp:
        temp = Path(tmp)
        # Keep every generated artifact and compiler output out of source directories.
        env["CARGO_TARGET_DIR"] = str(temp / "target")
        if row["mode"] == "trunk":
            trunk = subprocess.check_output(["trunk","--version"],env=env,text=True).strip()
            if trunk != f"trunk {TRUNK}":
                raise ValueError(f"Expected trunk {TRUNK}; found {trunk}")
            entry = app / entry_path
            if not (entry / "Trunk.toml").is_file():
                raise ValueError(f"{name}: missing Trunk entry")
            # Trunk 0.22.2 invokes Cargo metadata without --locked before its
            # locked build. Reject an inconsistent lock before that can rewrite it.
            cmd = ["cargo","metadata","--locked","--format-version=1",
                   "--manifest-path",str(entry / "Cargo.toml")]
            print("+", *cmd, flush=True)
            subprocess.run(cmd,cwd=entry,env=env,stdout=subprocess.DEVNULL,check=True)
            if digest(lock) != lock_sha:
                raise ValueError(f"{name}: Cargo.lock changed in preflight")
            dist = temp / "bundle"
            run(["trunk","build","--release","--locked","--dist",str(dist)],entry,env)
        else:
            if not (app / entry_path).is_file():
                raise ValueError(f"{name}: missing web entry")
            # Lock the Rust compilation before the upstream packaging program runs.
            run(["cargo","build","--locked","--target",WASM_TARGET,"-p",package,
                 "--profile",row.get("profile","release")],app,env)
            run(["cargo","run","--locked","--package","xtask","--","web"],app,env)
            dist = temp / "target" / row["output"]
        if digest(lock) != lock_sha:
            raise ValueError(f"{name}: Cargo.lock changed in the build")
        wasm = validate_bundle(dist, app_name=name)
        legal = dist / "GEN-LICENSES"
        legal.mkdir()
        for file in ("LICENSE-MIT","LICENSE-APACHE","NOTICE","ATTRIBUTION.md",provenance):
            source = app / file
            if source.is_file(): shutil.copy2(source,legal / file)
        if (app / "licenses").is_dir():
            shutil.copytree(app / "licenses",legal / "licenses")
        metadata = {
            "app":name,"upstreamRevision":expected["revision"],"cargoLockSha256":lock_sha,
            "rust":row["rust"],"wasmBindgen":bindgen,"wasm":wasm,"sourceVariant":"gen" if modern else "verified-snapshot",
            "result":"compiled-not-approved-for-publication",
        }
        (dist / "GEN-WEB-BUILD.json").write_text(json.dumps(metadata,indent=2)+"\n",encoding="utf-8")
        dist.rename(out)
    print(json.dumps(metadata),flush=True)

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root",type=Path,default=DEFAULT_ROOT,help="Repository checkout with the imported sources")
    choices = parser.add_subparsers(dest="action",required=True)
    query = choices.add_parser("matrix")
    query.add_argument("app",nargs="?",default="all")
    compile_app = choices.add_parser("build")
    compile_app.add_argument("app")
    compile_app.add_argument("output",type=Path)
    compile_app.add_argument("--install",action="store_true",help="Install the pinned Rust target and xtask CLI")
    args = parser.parse_args()
    root = args.root.resolve()
    try:
        matrix,suite = validate_matrix(root)
        if args.action == "matrix":
            if args.app != "all" and args.app not in matrix:
                raise ValueError(f"Unknown app: {args.app}")
            rows = [{"app":k,**v} for k,v in matrix.items() if args.app in ("all",k)]
            if args.app != "all" and rows[0]["mode"] in ("blocked","native"):
                raise ValueError(f"{args.app}: {rows[0]['notes']}")
            print(json.dumps({"include":[r for r in rows if r["mode"] in ("xtask","trunk")]}))
        else:
            build(root,args.app,args.output.resolve(),matrix[args.app],suite[args.app],args.install)
    except (OSError,ValueError,KeyError,subprocess.CalledProcessError) as error:
        print(f"GEN Web: {error}",file=sys.stderr)
        return 1
    return 0

if __name__ == "__main__":
    sys.exit(main())
