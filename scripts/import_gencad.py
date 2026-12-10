import pathlib, re, subprocess, shutil, tempfile, json
ROOT=pathlib.Path(__file__).resolve().parents[1]
DEST=ROOT/"apps"/"GenCAD"
REV="451f8477974a2019cc66e16d7375fcc7abdd5007"
def run(*args, cwd=None):
    subprocess.run(args,cwd=cwd,check=True)
if DEST.exists():
    raise SystemExit("GenCAD already exists; refusing to overwrite")
with tempfile.TemporaryDirectory() as tmp:
    src=pathlib.Path(tmp)/"source"
    run("git","init",str(src))
    run("git","fetch","--depth=1","https://github.com/storytold/cadcraft.git",REV,cwd=src)
    run("git","checkout","--detach","FETCH_HEAD",cwd=src)
    if subprocess.check_output(["git","rev-parse","HEAD"],cwd=src,text=True).strip()!=REV:
        raise RuntimeError("Revision mismatch")
    shutil.copytree(src,DEST,ignore=shutil.ignore_patterns(".git"))
# Retain copyright notices and original package IDs for dependency compatibility.
chrome=DEST/"crates/ui-egui/src/chrome.rs"
s=chrome.read_text(encoding="utf-8")
s=s.replace('format!("CADCraft      ', 'format!("GenCAD      ')
# Reorder existing native toolbar groups, preserving every existing button.
start=s.index("const TOOLBAR:")
end=s.index("\n];",start)+3
block=s[start:end]
groups=re.findall(r'&\[(?:[^\[\]]|\[[^\]]*\])*\]',block[block.index("= &[")+4:],re.S)
# Use original command entries as the authority, not guessed IDs.
entries=re.findall(r'\(Icon::\w+,\s*"[^"]+",\s*"[^"]+",\s*(?:None|Some\("[^"]+"\))\)',block)
by_id={re.search(r'"([^"]+)"',e).group(1):e for e in entries}
order=[["new","open","qsave","saveas","plot","preview","publish","pagesetup"],["u","redo"],["pan","zoom.window","zoom.extents","3dorbit"],["ui.dialog.layers","ui.toggle.palettes","ui.dialog.blocks"],["dist","list","area"],["import","export","attach","share"],["ui.dialog.about"]]
flat=[x for g in order for x in g]
assert len(flat)==len(set(flat)) and set(flat)==set(by_id), "Upstream toolbar changed"
new="const TOOLBAR: &[&[(Icon, &str, &str, Option<&str>)]] = &[\n"+''.join("    &["+ ", ".join(by_id[x] for x in g)+"],\n" for g in order)+"];"
chrome.write_text(s[:start]+new+s[end:],encoding="utf-8")
p=DEST/"crates/ui-egui/src/palettes.rs"
s=p.read_text(encoding="utf-8")
# Classic order for existing Draw and Modify tools; keep extra controls.
orders={"Draw":"line xline pline polygon rectang arc circle revcloud spline ellipse point.multiple donut ray region wipeout","Modify":"erase copy mirror offset arrayrect arraypolar move rotate scale stretch lengthen trim extend break chamfer fillet explode join matchprop"}
for group,seq in orders.items():
    pattern=r'(\(\s*"'+group+r'",\s*)(&\[.*?\])\s*,\s*(&\[.*?\])\s*,\s*\)'
    m=re.search(pattern,s,re.S)
    if not m: raise RuntimeError(group+" group missing")
    items=re.findall(r'\(Icon::\w+,\s*"[^"]+",\s*"[^"]+"\)',m.group(2)+m.group(3))
    lookup={re.search(r'"([^"]+)"',e).group(1):e for e in items}
    wanted=seq.split()
    assert set(wanted)==set(lookup),group+" inventory mismatch"
    replacement=m.group(1)+"&[], &["+ ", ".join(lookup[x] for x in wanted)+"],)"
    s=s[:m.start()]+replacement+s[m.end():]
p.write_text(s,encoding="utf-8")
(ROOT/"source-import.json").write_text(json.dumps({"GenCAD":{"upstream":"https://github.com/storytold/cadcraft","revision":REV,"license":"MIT OR Apache-2.0","changes":["title bar branding","standard toolbar order","Draw and Modify tool order"],"limitations":["not a complete classic workspace","remaining branding and other apps pending"]}},indent=2)+"\n")
print("Imported pinned GenCAD sources and applied initial native toolbar ordering.")
