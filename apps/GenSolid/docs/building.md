# Building and running

Use Rust and Cargo 1.95 or newer, as declared in the workspace manifest. Check
which tools your shell will run with `rustc --version` and `cargo --version`.
If Cargo reports that resolver `3` is invalid, it is too old to read the
workspace manifest. When using rustup on Linux or macOS, check that
`$HOME/.cargo/bin` comes before the system Cargo directory in `PATH`.

For a headless build, run `cargo build --locked --release -p gensolid-cli`
from the repository root.

```sh
cargo run --release -p gensolid -- --sample          # desktop app with a sample part
cargo run --release -p gensolid-cli -- commands      # the command registry
cargo run --release -p gensolid-cli -- run examples/bracket.json --out bracket.step
cargo run --release -p gensolid-cli -- snapshot examples/bracket.json --out bracket.png
cargo run --release -p gensolid-cli -- snapshot part.sc --out preview.png --tool Pin --section z=12
cargo run --release -p gensolid-cli -- render examples/render-studio.json --out product.png
cargo run --release -p gensolid -- part.step          # open a STEP file as a new design
cargo run --release -p gensolid-cli -- eval part.step # measure an imported STEP file
cargo xtask ci                                          # before pushing: runs what your change needs
```

UI artwork changes follow the [icon specification](../crates/look/icons/STYLE_GUIDE.md).
The [included review tool](../crates/look/icons/README.md) discovers new icons and keeps
unaccepted artwork Open; run `cargo xtask icons` to check the collection.

Windows builds: `cargo xwin build --release --target x86_64-pc-windows-msvc -p gensolid`.


In the browser: `cd apps/gensolid-web && trunk build --release --public-url ./` (WebGPU, or
WebGL2 with `?webgl`; `?sample` opens the sample part).

The release web build uses Cargo's `web-release` profile (root `Cargo.toml`), which builds most
crates for size so that the WebAssembly file is smaller to download. The geometry, sketch solver
and drawing crates stay built for speed.

To build the documentation, put `mdbook` on `PATH` and run `cargo xtask book`
from the repository root. This command generates the command reference and
screenshots before building the book into `target/book`. A fresh checkout needs
this generation step before `mdbook build docs/book` can read every chapter.

Agents can control the document open in a browser tab through `window.gensolid.execute(...)`
and `window.gensolid.request(...)`; see the [browser command API](browser-api.md).

See [CONTRIBUTING](../CONTRIBUTING.md) for the test and review workflow.
