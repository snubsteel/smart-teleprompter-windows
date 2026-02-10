# smart-teleprompter-windows

Windows teleprompter with classic auto-scroll and planned voice-follow support.

## Repo layout
- teleprompter-ui/     WPF UI
- teleprompter-core/   Rust core (audio + alignment)
- docs/               design notes
- scripts/            dev scripts

## Rust core quickstart
From `teleprompter-core/`:

```powershell
cargo fmt
cargo clippy --all-targets --all-features -- -D warnings
cargo test
```

Build all Rust crates:

```powershell
cargo build
```

Run the smoke-test CLI:

```powershell
cargo run -p engine-cli
```

Build the FFI DLL:

```powershell
cargo build -p engine-ffi
```
