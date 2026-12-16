# Master of Fate

A gothic, fatalistic philosophical sentence generator — shipped as one
shared engine with **two editions**:

| Edition | Crate | Target | Result |
|---|---|---|---|
| **App** | `crates/app` | `x86_64-pc-windows-msvc` | native executable |
| **Website** | `crates/web` | `wasm32-unknown-unknown` | fully static site |

`crates/core` holds everything both editions share: the fate dimensions,
intensity profiles, template composition, and the curated lexicon. It is
pure logic — no UI, no I/O — so it compiles unchanged to wasm.

## Structure

```
crates/
  core/   master-of-fate-core   engine, fate machinery, curated vocabulary
  app/    master-of-fate        GPUI interface, SQLite ledger, dictionary API
  web/    master-of-fate-web    wasm facade + index.html + styles.css
```

## Building

### App (exe)

```sh
cargo build --release -p master-of-fate
# → target/release/master-of-fate.exe
```

Run tests (engine, app, integration arc):

```sh
cargo test -p master-of-fate-core -p master-of-fate
```

### Website (static)

Requires the wasm target and [Trunk](https://trunkrs.dev):

```sh
rustup target add wasm32-unknown-unknown
cargo install trunk --locked

cd crates/web
trunk serve              # dev server with live reload
trunk build --release    # static site in dist/
```

`dist/` is a self-contained static site — deploy it to any static host
(GitHub Pages, Netlify, a plain web server).

## Edition parity

Both editions drive the identical `GenerationEngine` from the core crate:
seven styles, three lengths, six fate dimensions, and the same curated
lexicon. The desktop edition adds what a browser cannot have — the SQLite
ledger, favorites, exports, and dictionary-API enrichment.
