# Contributing to SilkDesk

Thanks for helping improve an independent, local-first Windows desktop companion.

## Build and check

Use 64-bit Windows 10/11, Rust stable with the MSVC toolchain, and the Visual Studio C++ Build Tools. From the checkout:

```powershell
cargo fetch --locked
cargo fmt --all -- --check
cargo clippy --locked --offline --all-targets -- -D warnings
cargo test --locked --offline
cargo build --release --locked --offline
```

The first dependency fetch requires internet access; regular builds/tests thereafter can be offline. Blender is only needed to edit or regenerate art, not to build or run the Rust executable.

The tests exercise deterministic simulation, physical silk, native hidden-window behavior, and consent logic. Do not modify test code to move the actual cursor. If you manually test the desktop overlay, close an already-running copy first. Choose the dedicated Settings window with Ctrl+Shift+P; when reporting visual issues, capture the application only, not private desktop content.

## Before a pull request

- Keep patches focused; explain the behavior changed and the checks run.
- Keep original art reproducible; include source generator changes and provenance for new assets. Never add someone else's model, textures, branding, or proprietary SDK without compatible terms. See [materials](../assets/MATERIAL_REFERENCES.md) and [setae](../assets/SETAE.md).
- Preserve click-through default and local settings behavior. Cursor play is visual only; the applied simulation may react to proximity but never moves the operating-system pointer or injects clicks. Feeding and web touching are explicit temporary local operations that must remain cancellable. No input hooks, network control, hidden persistence, or telemetry.
- Add regression tests for new simulation/renderer behavior. No screenshots of private accounts, real desktop input histories, or credentials in commits/issues.
- Changes to original code and assets are contributed under the project's MIT license; dependency licenses remain separate.

GitHub Actions automatically checks the source and produces a portable unsigned test artifact. It does not publish an official release. An artifact or build is not a guarantee of security or correctness.
