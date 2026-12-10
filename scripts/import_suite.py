import pathlib, subprocess, json, shutil, tempfile, re, sys
root=pathlib.Path(__file__).resolve().parents[1]
apps=json.loads((root/"suite.json").read_text())
def run(*a,cwd=None): subprocess.run(a,cwd=cwd,check=True)
for app in apps:
    dest=root/"apps"/app["name"]
    if dest.exists(): continue
    with tempfile.TemporaryDirectory() as tmp:
        src=pathlib.Path(tmp)/"source"
        run("git","init",str(src))
        run("git","fetch","--depth=1","https://github.com/"+app["upstream"]+".git",app["revision"],cwd=src)
        run("git","checkout","--detach","FETCH_HEAD",cwd=src)
        if subprocess.check_output(["git","rev-parse","HEAD"],cwd=src,text=True).strip()!=app["revision"]: raise RuntimeError("Revision mismatch")
        if not (src/"LICENSE-MIT").exists() or not (src/"LICENSE-APACHE").exists(): raise RuntimeError("License review required")
        # Preserve source and legal notices. Brand-restricted assets are quarantined from public builds.
        shutil.copytree(src,dest,ignore=shutil.ignore_patterns(".git"))
        (dest/"GEN-PROVENANCE.json").write_text(json.dumps(app,indent=2))
    print("Imported",app["name"],flush=True)
