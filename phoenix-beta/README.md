# Vencord Phoenix beta

This directory contains two separate pieces:

- `crates/runtime`: the initial Rust/QuickJS plugin runtime prototype, with lifecycle tests and a CLI harness.
- `native-plugins`: 33 native Phoenix WebAssembly plugin packages matching existing Vencord features, built against the Sunbird plugin SDK at a pinned revision.

## Current scope

The native packages are real Phoenix-native implementations of the corresponding features; they are not a translation of the original Vencord TypeScript source. The original Vencord renderer depends on React, the DOM, Webpack module discovery, Flux stores, Electron main-process hooks, and browser-extension APIs. Those features need individual reimplementations using Phoenix-native hooks.

This branch currently covers 33 of the 168 Vencord user-plugin folders. One additional feature has an upstream Sunbird equivalent that is not vendored here, and 134 folders remain to port. The repository does not yet ship its own Phoenix injector/loader, and the native WebAssembly components are not loaded by the standalone QuickJS prototype. They require a compatible Sunbird/Phoenix host.

See [PORTING_STATUS.md](PORTING_STATUS.md) for the itemized coverage and [native-plugins/README.md](native-plugins/README.md) for building and installing the native components.

## QuickJS prototype

```powershell
cargo fmt --manifest-path phoenix-beta/Cargo.toml --all -- --check
cargo test --manifest-path phoenix-beta/Cargo.toml --workspace
cargo run --manifest-path phoenix-beta/Cargo.toml -- phoenix-beta/plugins/hello-world.js
```

## Native Phoenix components

```powershell
cd phoenix-beta/native-plugins
.\build.ps1
```

This uses the pinned Sunbird component packer, the pinned nightly Rust toolchain, and Binaryen's `wasm-opt`.
