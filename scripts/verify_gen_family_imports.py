#!/usr/bin/env python3
"""Verify GEN source imports against exact upstream checkouts or only the vendored manifests."""

from __future__ import annotations

import argparse
import hashlib
import json
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[1]
META = {"GEN-IMPORT.md","GEN-IMPORT.json"}

def git(path: Path, *args: str) -> bytes:
    return subprocess.check_output(["git", "-C", str(path), *args])

def read_tree(repo: Path, ref: str) -> dict[str, tuple[str, str]]:
    out = {}
    for entry in git(repo,"ls-tree","-r","-z",ref).split(b"\x00"):
        if entry:
            head, path = entry.split(b"\t",1)
            mode, kind, oid = head.decode().split()
            if kind != "blob":
                raise ValueError(f"{repo}: unexpected object type {kind}")
            out[path.decode()] = mode, oid
    return out

def read_index() -> dict[str, dict[str, tuple[str, str]]]:
    index: dict[str, dict[str, tuple[str, str]]] = {}
    for entry in git(ROOT,"ls-files","-s","-z","--","apps/").split(b"\x00"):
        if entry:
            head, path = entry.split(b"\t",1)
            mode, oid, stage = head.decode().split()
            _, app, rel = path.decode().split("/",2)
            if stage != "0":
                raise ValueError(f"Unmerged {app}/{rel}")
            index.setdefault(app,{})[rel] = mode, oid
    return index

def verify(app: dict, index: dict[str, tuple[str, str]], upstreams: Path | None) -> None:
    name = app["name"]
    src = ROOT/"apps"/name
    m = json.loads((src/"GEN-IMPORT.json").read_text())
    for key, v in [("app",name),("upstream",app["upstream"]),("commit",app["revision"])]:
        assert m[key]==v, (name,key,m[key],v)
    excluded = {x["path"] for x in m["excluded"]}
    changed = {x["path"] for x in m["replaced_artwork"]} | set(m["web_title_changes"]) | set(m["native_display_title_changes"])
    assert not (set(index) & excluded), (name,"Excluded content staged")
    assert META | changed <= set(index), (name,"Missing import metadata/changed files")
    assert len(set(index)-META) == m["upstream_tree_files"] - len(excluded), (name,"Wrong file count")
    for f,expected in m["legal_sha256"].items():
        actual = hashlib.sha256(git(ROOT,"show",f":apps/{name}/{f}")).hexdigest()
        assert actual == expected, (name,f,"Legal text changed")
    if upstreams:
        original = read_tree(upstreams/name, app["revision"])
        assert set(index)-META == set(original)-excluded, (name,"Source tree file mismatch")
        altered = {p for p in set(index)-META if index[p] != original[p]}
        assert altered == changed, (name,"Undeclared file changes",sorted(altered-changed),sorted(changed-altered))
    print(f"{name}: {len(index)-len(META)} files, {len(changed)} reviewed modifications, licences verified")

def main() -> None:
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--upstreams",type=Path)
    p.add_argument("names",nargs="*")
    ns=p.parse_args()
    idx=read_index()
    apps=[a for a in json.loads((ROOT/"suite.json").read_text()) if a["name"]!="GenCAD"]
    names=set(ns.names or [a["name"] for a in apps])
    assert names <= {a["name"] for a in apps}, ("unknown applications",names)
    for a in apps:
        if a["name"] in names:
            verify(a,idx[a["name"]],ns.upstreams)

if __name__=="__main__":
    main()
