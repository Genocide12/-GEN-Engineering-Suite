"""Audit every imported application and rename first-party brand identifiers consistently."""
import json, re, os, hashlib
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
APPS=json.loads((ROOT/"suite.json").read_text())
PAIRS={a["upstream"].split("/")[-1]:a["name"] for a in APPS}
PAIRS.update({k.replace("-","_"):v for k,v in list(PAIRS.items())})
PAT=re.compile("|".join(re.escape(k) for k in sorted(PAIRS,key=len,reverse=True)),re.I)
CRAFT=re.compile("craft",re.I)
LEGAL=re.compile(r"^(LICENSE|COPYING|NOTICE|ATTRIBUTION|COPYRIGHT|THIRD.PARTY.LICENSE|GEN-PROVENANCE)",re.I)
EXTERNAL=re.compile(r"""https?://[^\s"'<>]+|git@[^\s"'<>]+|(?:\bcraft[-_][a-zA-Z0-9_-]+)""")
def replacement(m):
    s=m.group(); n=PAIRS[s.lower()]
    if s.isupper(): return n.upper()
    if s.islower(): return n.lower()
    return n
def transform_line(line):
    if re.search(r"copyright|SPDX-License|all rights reserved|attribution|licensed under",line,re.I):
        return line
    # Preserve real remote URLs and shared third-party crate names. First-party names
    # (including craft-anything) are renamed even inside compound identifiers.
    out=[]; pos=0
    for m in EXTERNAL.finditer(line):
        out.append(PAT.sub(replacement,line[pos:m.start()]))
        t=m.group()
        if t.startswith(("http://","https://","git@")): out.append(t)
        elif PAT.match(t): out.append(PAT.sub(replacement,t))
        else: out.append(t)
        pos=m.end()
    out.append(PAT.sub(replacement,line[pos:]))
    return "".join(out)
def excluded(p,base):
    rel=p.relative_to(base)
    return bool(set(rel.parts)&{"vendor","licenses","contributors","attribution",".git","target","node_modules"}) or LEGAL.match(p.name)
report={}
for a in APPS:
    base=ROOT/"apps"/a["name"]
    if not base.is_dir(): raise SystemExit("Missing "+a["name"])
    stats={"scanned":0,"changed":0,"renamed":0,"exceptions":[],"remaining":[],"binary_review":[]}
    paths=sorted(base.rglob("*"))
    for p in paths:
        if p.is_symlink() or not p.is_file(): continue
        stats["scanned"]+=1
        raw=p.read_bytes()
        if excluded(p,base):
            if CRAFT.search(str(p.relative_to(base))) or b"craft" in raw.lower(): stats["exceptions"].append(str(p.relative_to(base)))
            continue
        try:
            if b"\x00" in raw: raise UnicodeError("binary")
            s=raw.decode("utf-8")
        except UnicodeError:
            if CRAFT.search(p.name) or b"craft" in raw.lower(): stats["binary_review"].append(str(p.relative_to(base)))
            continue
        if not CRAFT.search(s): continue
        t="".join(transform_line(l) for l in s.splitlines(keepends=True))
        if t!=s:
            p.write_bytes(t.encode("utf-8")); stats["changed"]+=1
        if CRAFT.search(t): stats["remaining"].append(str(p.relative_to(base)))
    for p in sorted(paths,key=lambda p:len(p.parts),reverse=True):
        if not p.exists() or p.is_symlink() or excluded(p,base): continue
        name=PAT.sub(replacement,p.name)
        if name==p.name: continue
        target=p.with_name(name)
        if target.exists(): raise RuntimeError("Rename collision: "+str(target))
        p.rename(target); stats["renamed"]+=1
    # Re-scan paths after renaming, including exceptions; do not claim zero residuals.
    stats["remaining_paths"]=[str(p.relative_to(base)) for p in base.rglob("*") if CRAFT.search(str(p.relative_to(base)))]
    report[a["name"]]=stats
    print(a["name"],{k:v if isinstance(v,int) else len(v) for k,v in stats.items()},flush=True)
(ROOT/"suite-branding-report.json").write_text(json.dumps(report,indent=2,ensure_ascii=False)+"\n")
