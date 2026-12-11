# Vencord Phoenix beta

This directory contains two development tracks:

- `crates/runtime`: the initial isolated Rust/QuickJS plugin runtime prototype, with lifecycle tests and a CLI harness.
- `native-plugins`: 33 Phoenix-native WebAssembly plugin packages corresponding to existing Vencord features. These are built against the Sunbird Phoenix plugin SDK at a pinned commit and are loadable by a compatible Sunbird host.

## Important scope

The native plugin packages are not loaded by the standalone QuickJS prototype yet, and this repository does not yet include its own Phoenix process injector/loader. The packages can be built and tested in CI, then installed into a Sunbird-compatible Phoenix host. The full Vencord renderer bundle still cannot be loaded as-is: its React, Webpack, Flux, Electron, and browser-extension APIs need feature-by-feature native replacements.

See [PORTING_STATUS.md](PORTING_STATUS.md) for the feature coverage and [native-plugins/README.md](native-plugins/README.md) for build/install instructions.

## QuickJS prototype

```powershell
cargo fmt --manifest-path phoenix-beta/Cargo.toml --all -- --check
cargo test --manifest-path phoenix-beta/Cargo.toml --workspace
cargo run --manifest-path phoenix-beta/Cargo.toml -- phoenix-beta/plugins/hello-world.js
```

## Native Phoenix plugin pack

```powershell
rustup target add wasm32-wasip2
cargo fmt --manifest-path phoenix-beta/native-plugins/Cargo.toml --all -- --check
cargo build --manifest-path phoenix-beta/native-plugins/Cargo.toml --workspace --target wasm32-wasip2 --release
```
