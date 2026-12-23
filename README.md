<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/wordmark-dark.svg" />
  <source media="(prefers-color-scheme: light)" srcset="assets/wordmark-light.svg" />
  <img alt="Yggdrasil" src="assets/wordmark-light.svg" height="44" />
</picture>

An agent development environment that keeps the trace of every agent session, across harnesses and
projects, in one graph of sessions, forks and merges, and mounts sessions into a harness (Claude Code,
Cursor…) to run them. See [DESIGN.md](DESIGN.md). Rust, atomic architecture checked by bloup.

Rust comes from rustup, pinned by `rust-toolchain.toml`.

```sh
npm install        # links bloup, from ../Bloup for now
cargo run --bin yggdrasil   # the desktop window
cargo run --bin ygg
npm run check      # fmt, clippy, tests, architecture, atom coverage, typecheck
                   # (cargo install --locked cargo-llvm-cov)
npm run coverage:html   # browsable report: target/llvm-cov/html/index.html
npm run verify     # Kani proofs, occasionally: slow (cargo install --locked kani-verifier && cargo kani setup)
```

See [ARCHITECTURE.md](ARCHITECTURE.md).
