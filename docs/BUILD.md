# Build

## Requirements

- Rust stable (tested with 1.100.1)
- Windows: MSVC linker (`link.exe`) from Visual Studio Build Tools, or use the GNU target with MinGW

`cargo check` works without a linker. A full `cargo build` needs the linker.

The workspace pins `+crt-static` for `x86_64-pc-windows-msvc` in `.cargo/config.toml`, so the resulting exe does not require the VC++ redistributable (`vcruntime140.dll`).

## Commands

```bash
cargo check
cargo build --release
```

Binary: `target/release/ai-tool`

## Current machine

Rust was installed with `--no-modify-path` at:

```text
%USERPROFILE%\.cargo\bin\cargo.exe
```

The machine currently lacks the MSVC linker, so `cargo build` fails at link time until Build Tools are installed or a GNU/MinGW target is configured.
