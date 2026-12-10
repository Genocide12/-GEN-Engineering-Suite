#!/usr/bin/env python3
"""Read suite.json and fetch each pinned public upstream into a dedicated scratch directory."""
from __future__ import annotations

import argparse
from concurrent.futures import ThreadPoolExecutor
import json
import os
from pathlib import Path
import re
import subprocess

ROOT=Path(__file__).resolve().parents[1]
ALLOWLIST={"storytold","tangency-labs"}

def fetch_one(app: dict, base: Path) -> str:
    name,project,rev=(app[k] for k in ("name","upstream","revision"))
    if not re.fullmatch(r"Gen[A-Za-z]+",name) or not re.fullmatch(r"[a-z0-9-]+/[a-z0-9-]+",project) or project.split("/")[0] not in ALLOWLIST:
        raise ValueError(f"Unapproved upstream/app: {project!r}/{name!r}")
    if not re.fullmatch(r"[0-9a-f]{40}",rev):
        raise ValueError(f"Unpinned checkout for {name}")
    dest=base/name
    dest.mkdir()
    env={**os.environ,"GIT_TERMINAL_PROMPT":"0","GIT_LFS_SKIP_SMUDGE":"1","GIT_CONFIG_NOSYSTEM":"1"}
    def git(*args: str) -> str:
        # Explicitly avoid global credential/helpers and hooks when materializing upstreams.
        return subprocess.check_output(
            ["git","-c","credential.helper=","-c","core.hooksPath=/dev/null","-c","core.autocrlf=false",*args],
            cwd=dest,env={**env,"GIT_CONFIG_GLOBAL":os.devnull},text=True,timeout=600)
    git("init","-q")
    git("-c","protocol.version=2","fetch","--no-tags","--depth=1",f"https://github.com/{project}.git",rev)
    if git("rev-parse","FETCH_HEAD").strip() != rev:
        raise ValueError(f"Fetched revision mismatch: {project}")
    git("checkout","-q","--detach",rev)
    return f"{name}: {rev}"

def main() -> None:
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("upstreams",type=Path)
    p.add_argument("names",nargs="*")
    ns=p.parse_args()
    base=ns.upstreams.resolve()
    base.mkdir(parents=True,exist_ok=True)
    apps=[a for a in json.loads((ROOT/"suite.json").read_text()) if a["name"]!="GenCAD"]
    names=set(ns.names or [a["name"] for a in apps])
    if names-{a["name"] for a in apps}:
        p.error("Unrecognized app names")
    with ThreadPoolExecutor(max_workers=4) as pool:
        for report in pool.map(lambda app:fetch_one(app,base),[a for a in apps if a["name"] in names]):
            print(report,flush=True)

if __name__=="__main__":
    main()
