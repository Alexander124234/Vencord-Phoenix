# Native Phoenix plugin ports

This workspace contains **33 native Phoenix plugin packages** matching features in Vencord. They target the Sunbird Phoenix plugin SDK, pinned to commit `845094a992bf85e1c770d7ac5abdb2f1b6c977e2`.

They are native Phoenix ports, not the original Vencord Electron/Webpack bundles. Each Rust plugin is compiled to a core Wasm module and then wrapped as a component using Sunbird's `plugin-pack` tool. The resulting `.wasm` components are suitable for a Phoenix host compatible with this SDK revision.

## Build on Windows

Prerequisites: Git, Rustup/Cargo, and a working internet connection. Run PowerShell from this directory or any other location:

```powershell
.\build.ps1
```

The script automatically downloads and verifies the official Binaryen `134.a` Windows release if no existing `wasm-opt` supports the required `--enable-bulk-memory-opt` option. It then obtains the exact pinned Sunbird revision into `%LOCALAPPDATA%\VencordPhoenix\sunbird-845094a`, builds the 33 plugin crates with the workspace's pinned nightly toolchain, and packages the components into `dist\`.

The workspace uses the upstream `wasm32-unknown-unknown` target, Rust nightly, and `rust-src` build-std setup. It is not a `wasm32-wasip2` workspace.

## Build manually

The exact packaging flow used in CI is:

```powershell
$env:WASM_OPT = "<path to Binaryen 134.a>\bin\wasm-opt.exe"
cargo run --release --manifest-path <SUNBIRD_CHECKOUT>\Cargo.toml -p plugin-pack -- <plugin-folder-1> <plugin-folder-2> ... --out <output-folder>
```

Use the Sunbird checkout at the pinned revision above. The packer invokes Cargo in this workspace (which selects the pinned plugin toolchain) and then runs `wasm-opt` and the WebAssembly component encoder.

## Install

In a compatible Sunbird host, open Settings → Sunbird → install plugin from file and select a generated `.wasm` component in `dist\`. The native plugin artifacts are **not** loaded by the separate QuickJS CLI prototype in `phoenix-beta/crates/runtime`.

## Port coverage

See [PORTING_STATUS.md](../PORTING_STATUS.md) and [catalog.json](../catalog.json). The catalog records all 168 Vencord user-plugin folders. A matching native package is an initial Phoenix feature port; it does not guarantee every Vencord setting and UI detail is identical. Test each feature inside Phoenix before considering it complete.
