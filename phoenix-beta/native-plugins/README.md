# Native Phoenix plugin ports

This workspace contains **33 Phoenix-native plugin modules** corresponding to Vencord plugins in the parent repository. They are built against the Sunbird Phoenix plugin SDK, pinned to commit `845094a992bf85e1c770d7ac5abdb2f1b6c977e2`.

These are native Phoenix ports, not the original Vencord Electron/Webpack plugin bundles. Each package builds as an independent WebAssembly component that the Sunbird host can load.

## Build on Windows

Install a current stable Rust toolchain and add the target:

```powershell
rustup target add wasm32-wasip2
cargo fmt --manifest-path phoenix-beta/native-plugins/Cargo.toml --all -- --check
cargo build --manifest-path phoenix-beta/native-plugins/Cargo.toml --workspace --target wasm32-wasip2 --release
```

The components are written to:

```text
phoenix-beta/native-plugins/target/wasm32-wasip2/release/
```

## Install

These components require a Phoenix plugin host compatible with the pinned Sunbird SDK. In Sunbird, use Settings → Sunbird → install a plugin from a file, and select the generated `.wasm` component. The standalone QuickJS CLI in `phoenix-beta/crates/runtime` does **not** load these WASM components yet.

## Port coverage

See [PORTING_STATUS.md](../PORTING_STATUS.md) and [catalog.json](../catalog.json). The catalog records every Vencord user-plugin directory. Vencord's `_api` and `_core` infrastructure is not counted as user plugins. A native counterpart does not mean every option or UI detail is identical; verify each plugin inside the Phoenix host before treating it as feature-complete.
