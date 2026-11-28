# Yggdrasil

An agent development environment whose main view is one big graph of every agent's prompts,
sessions and forks, across all projects. Rust, atomic architecture checked by bca.

Rust comes from rustup, pinned by `rust-toolchain.toml`.

```sh
npm install        # links bca, from ../Bloup for now
cargo run --bin yggdrasil   # the desktop window
cargo run --bin ygg
npm run check      # fmt, clippy, tests, architecture, atom coverage, typecheck
                   # (cargo install --locked cargo-llvm-cov)
npm run coverage:html   # browsable report: target/llvm-cov/html/index.html
npm run verify     # Kani proofs, occasionally: slow (cargo install --locked kani-verifier && cargo kani setup)
```

See [ARCHITECTURE.md](ARCHITECTURE.md).
