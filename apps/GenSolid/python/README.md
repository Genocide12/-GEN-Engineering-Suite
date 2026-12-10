# gensolid (Python)

Drive [GenSolid](https://github.com/tangency-labs/solidcraft) from Python. Every engine command
and every MCP tool is a typed method, generated from the build, and NumPy, SciPy or pandas values
can be passed straight in.

```python
import numpy as np
import gensolid as sc

with sc.session() as d:
    d.cmd.solid.box(length=60, width=40, height=8, body_name="Plate")
    a = np.linspace(0, 2 * np.pi, 6, endpoint=False)
    for p in np.column_stack([30 + 15 * np.cos(a), 20 + 15 * np.sin(a), np.full(6, 8.0)]):
        d.cmd.solid.hole(position=p, diameter=4)
    print(d.changes())
```

`sc.session()` uses a running session daemon (`gensolid-session serve`) when there is one, so
several scripts work on one design, and otherwise starts its own headless GenSolid. It talks to
`gensolid-cli mcp --structured`, the same MCP server agents use. Design notes: `docs/python-api.md`.

```sh
pip install gensolid
uvx gensolid mcp     # the MCP server over stdio: command "uvx", args ["gensolid", "mcp"]
```

The `gensolid` command runs `gensolid-cli` with the same arguments and exit code
(`uvx gensolid --version`).

The package is pure Python and carries no binary. The first run downloads this version's
`gensolid-cli` for your platform (100 to 250 MB, once) from the GitHub release, checks
it against the release's `SHA256SUMS.txt`, and keeps it in your user cache. An installed
GenSolid of the same minor version or newer is used instead, with no second copy: a
`gensolid-cli` on `PATH`, or the one the app installs beside itself (a small launcher that
runs the app as the CLI, `GenSolid --cli`). The places it looks: `/Applications` and `~/Applications` on macOS;
`/usr/bin`, `/usr/local/bin`, `/snap/bin/gensolid.cli`, `~/.local/bin` (the AppImage's
wrapper) and `~/.nix-profile/bin` on Linux and FreeBSD; `Program Files\GenSolid` and
`%LocalAppData%\Programs\GenSolid` on Windows. `GENSOLID_CLI` overrides all of them.
Offline: `gensolid install-cli --from <archive>` puts a
downloaded archive in the cache; `GENSOLID_NO_DOWNLOAD=1` turns the download off.
`gensolid install-cli` also copies the CLI to `~/.local/bin` (it never edits `PATH`).

The generated bindings come from `cargo xtask python` and are not committed.
