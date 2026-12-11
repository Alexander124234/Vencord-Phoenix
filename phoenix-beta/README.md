# Vencord Phoenix — Beta Runtime

This directory is the first Rust runtime milestone for the Phoenix rewrite. It is deliberately isolated from the existing Electron/Webpack Vencord build so the current project remains usable while the Phoenix backend is developed.

## What this beta milestone does

- Embeds QuickJS from Rust.
- Loads self-contained JavaScript plugin files.
- Reads plugin metadata from leading `// @key value` lines.
- Exposes a small `VencordPhoenix` registration API.
- Starts and stops registered plugins.
- Captures plugin logs through a Rust host trait.
- Caps plugin source size, QuickJS heap, stack size, and execution time.
- Includes a CLI harness and a sample plugin so the runtime can be tested before native Phoenix integration exists.

## Run the runtime smoke test

Install the stable Rust toolchain, then run this from the repository root:

```powershell
cargo test --manifest-path phoenix-beta/Cargo.toml
cargo run --manifest-path phoenix-beta/Cargo.toml -- phoenix-beta/plugins/hello-world.js
```

The sample should print a registration message from the Rust host.

## Current limitations — do not mistake this for an in-client beta

This milestone does **not** inject into Discord Phoenix, patch Phoenix functions, or change any Discord access controls. It is an executable runtime prototype and CI foundation only. The plugin API currently provides registration, lifecycle, and logging; gateway events, message interception, settings, storage, themes, and native UI are not wired up yet.

The next milestone is a Phoenix host adapter that connects this runtime to supported native hooks. Sunbird is an architectural reference for that integration, not a source dependency. This branch does not copy Sunbird's implementation.

## Plugin format for this milestone

A plugin is a self-contained JavaScript file. Its metadata must be at the top of the file:

```js
// @name Example
// @description A small Phoenix plugin
// @version 0.1.0
// @author You

VencordPhoenix.registerPlugin({
    name: "Example",
    start(api) {
        api.log.info("started");
    },
    stop(api) {
        api.log.info("stopped");
    }
});
```

The metadata name and registered plugin name must match. This is a temporary beta ABI, not a claim of compatibility with existing Vencord bundles. Existing Vencord plugins that depend on Electron, React internals, Webpack, or Discord's Flux implementation still need individual ports.

## Security model for the prototype

QuickJS receives no Node.js, filesystem, process, or network bindings. Plugin source is limited to 1 MiB; the JS heap is limited to 32 MiB; the stack is limited to 512 KiB; and each synchronous plugin evaluation is interrupted after 750 ms. This is an early sandbox boundary, not a substitute for a security review before distributing beta binaries.
