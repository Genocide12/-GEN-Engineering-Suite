"""Rebrand first-party GenCAD files and paths, retaining upstream legal provenance."""
from pathlib import Path
import re, json, os
root=Path(__file__).resolve().parents[1]
src=root/"apps"/"GenCAD"
if not (src/"Cargo.toml").is_file(): raise SystemExit("Source missing")
legal=re.compile(r"^(LICENSE|COPYING|NOTICE|ATTRIBUTION|COPYRIGHT)",re.I)
skip={"vendor","licenses","contributors",".git","target"}
def protected(p):
    rel=p.relative_to(src)
    return bool(set(rel.parts)&skip) or bool(legal.match(p.name))
def replacement(m):
    s=m.group()
    if s.isupper(): return "GENCAD"
    if s.islower(): return "gencad"
    return "GenCAD"
brand=re.compile(r"cadcraft",re.I)
# Keep upstream links and original copyright/attribution lines.
url=re.compile(r'https?://[^\s"<>\)]+|git@[^\s"<>]+')
def transform(s):
    def line(t):
        if re.search(r'copyright|SPDX|attribution|licensed under',t,re.I): return t
        chunks=url.split(t); links=url.findall(t)
        return ''.join(brand.sub(replacement,c)+(links[i] if i<len(links) else '') for i,c in enumerate(chunks))
    return ''.join(line(x) for x in s.splitlines(keepends=True))
changed=[]; binary=[]; remaining=[]
for p in sorted(src.rglob("*")):
    if not p.is_file() or protected(p) or p.is_symlink(): continue
    raw=p.read_bytes()
    try:
        if b'\x00' in raw: raise UnicodeError("binary")
        s=raw.decode("utf-8")
    except UnicodeError:
        if brand.search(p.name) or b'cadcraft' in raw.lower(): binary.append(str(p.relative_to(src)))
        continue
    t=transform(s)
    if t!=s:
        p.write_bytes(t.encode("utf-8")); changed.append(str(p.relative_to(src)))
    if brand.search(t):
        remaining.append(str(p.relative_to(src)))
# Deepest paths first so all references and internal Cargo package IDs agree.
renamed=[]
for p in sorted(src.rglob("*"),key=lambda x:len(x.parts),reverse=True):
    if protected(p) or not brand.search(p.name): continue
    dest=p.with_name(brand.sub(replacement,p.name))
    if dest.exists(): raise RuntimeError(f"Rename collision: {dest}")
    renamed.append([str(p.relative_to(src)),str(dest.relative_to(src))])
    p.rename(dest)
report={"changed_files":changed,"renamed_paths":renamed,"binary_assets_requiring_review":binary,"files_with_retained_upstream_references":remaining,"exceptions":"Legal notices, third-party vendor files, upstream URLs and shared external library identifiers must remain accurate."}
(root/"branding-report.json").write_text(json.dumps(report,indent=2)+"\n")
print(f"Rebranded {len(changed)} files and {len(renamed)} paths; {len(binary)} binary assets require review.")
