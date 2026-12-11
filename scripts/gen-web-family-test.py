#!/usr/bin/env python3
"""Fast source-independent checks for the GEN web family gate."""
import gzip
import hashlib
import importlib.util
import json
from pathlib import Path
import tempfile
import unittest

here=Path(__file__).parent
spec=importlib.util.spec_from_file_location("gen_web_family",here / "gen-web-family.py")
family=importlib.util.module_from_spec(spec)
spec.loader.exec_module(family)

class GateTests(unittest.TestCase):
    def test_matrix_has_every_sibling_once_and_blocks_art_and_solid(self):
        matrix,suite=family.validate_matrix(here.parent)
        self.assertEqual(len(matrix),16)
        self.assertEqual(len(suite),17)
        self.assertEqual(sum(r["mode"]=="trunk" for r in matrix.values()),11)
        self.assertEqual(sum(r["mode"]=="xtask" for r in matrix.values()),3)
        self.assertEqual(matrix["GenArt"]["mode"],"native")
        self.assertEqual(matrix["GenSolid"]["mode"],"blocked")

    def test_bundle_rejects_placeholder_and_invalid_wasm(self):
        with tempfile.TemporaryDirectory() as d:
            root=Path(d)
            (root/"index.html").write_text("<html>empty fixture</html>")
            with self.assertRaises(ValueError): family.validate_bundle(root)
            (root/"test.js").write_text("// fixture")
            (root/"main.wasm").write_bytes(b"not wasm")
            with self.assertRaises(ValueError): family.validate_bundle(root)
            (root/"main.wasm").write_bytes(b"\x00asm\x01\x00\x00\x00\x00\x01\x00")
            self.assertEqual(family.validate_bundle(root),["main.wasm"])

    def test_texture_gzip_is_scoped_and_checked_through_eof(self):
        with tempfile.TemporaryDirectory() as d:
            root=Path(d)
            index=root/"index.html"
            entry=root/"gentexture-web-f68208c7043fcc7f_bg.wasm"
            raw=family.WASM_HEADER+b"\x00\x01\x00"
            body=gzip.compress(raw, mtime=0)
            (root/"test.js").write_text("// fixture")
            index.write_text(f"<script>const resp = await fetch('./{entry.name}'); new DecompressionStream('gzip');</script>")
            entry.write_bytes(body)
            self.assertEqual(family.validate_bundle(root,app_name="GenTexture"),[entry.name])
            with self.assertRaises(ValueError): family.validate_bundle(root,app_name="GenPhoto")
            for bad in (raw, body[:-4], gzip.compress(b"not wasm", mtime=0), gzip.compress(family.WASM_HEADER, mtime=0)):
                entry.write_bytes(bad)
                with self.assertRaises(ValueError): family.validate_bundle(root,app_name="GenTexture")
            entry.write_bytes(body)
            index.write_text("<html>wrong loader path and no decoder</html>")
            with self.assertRaises(ValueError): family.validate_bundle(root,app_name="GenTexture")

    def test_source_checks_revisions_and_unchanged_legal_documents(self):
        with tempfile.TemporaryDirectory() as d:
            root=Path(d)
            a=root/"apps"/"GenDeck"
            a.mkdir(parents=True)
            expected={"name":"GenDeck","upstream":"storytold/deckcraft","revision":"a"*40}
            legal=("LICENSE-MIT","LICENSE-APACHE","NOTICE")
            for name in legal: (a/name).write_bytes(b"original")
            p={"app":expected["name"],"upstream":expected["upstream"],"commit":expected["revision"],
               "legal_sha256":{n:hashlib.sha256(b"original").hexdigest() for n in legal}}
            meta=a/"GEN-IMPORT.json"
            meta.write_text(json.dumps(p))
            self.assertEqual(family.verify_source(root,"GenDeck",expected,p["legal_sha256"]),(a,False,"GEN-IMPORT.json"))
            with self.assertRaises(ValueError):
                family.verify_source(root,"GenDeck",{**expected,"revision":"b"*40},p["legal_sha256"])
            (a/"GEN-PROVENANCE.json").write_text(json.dumps(expected))
            self.assertEqual(family.verify_source(root,"GenDeck",expected,p["legal_sha256"]),(a,True,"GEN-PROVENANCE.json"))
            (a/"NOTICE").write_text("changed")
            with self.assertRaises(ValueError):
                family.verify_source(root,"GenDeck",expected,p["legal_sha256"])

if __name__=="__main__":
    unittest.main()
