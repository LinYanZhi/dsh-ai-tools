# Changelog

## [Unreleased]

### Added

- `proxy status` for WinINET/system proxy.
- `archive zip/unzip` with safe extraction.
- `dsh list/rename` native local RPC.
- `shell` and `serve --allow-shell` explicit opt-in.
- `update` staged self-update via `ai-tool-setup`.
- `ai-tool-flclash` separate read-only adapter.
- `ai-tool-gui` Tauri/WebView2 read-only console (memory-only event ring).

### Changed

- FlClash removed from the generic `ai-tool` binary and moved to `ai-tool-flclash`.
- Shell/serve child processes use `CREATE_NO_WINDOW`.
- Public docs and history sanitized of internal addresses and local user paths.

### Security

- `serve` requires a token and an allowlist; `shell` requires `--allow-shell`.
- `update` requires a SHA-256 and preserves the existing serve token.
- `SECURITY.md` documents trust boundaries.

## [0.1.0] - 2026-12-05

Initial public Rust toolbox.
