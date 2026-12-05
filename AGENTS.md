# AGENTS.md

## What this repo is

`dsh-ai-tools` gives AI agents stable, auditable Windows tools instead of ad-hoc generated scripts.

```text
Core:      ai-tool.exe
Adapters:  ai-tool-<product>.exe (only on machines that need them)
Installer: ai-tool-setup.exe
```

This repo is **Windows-only for now**. Public repository. Company business logic, credentials, tokens and internal endpoints must not be committed here.

## Build and test

```text
cargo test --workspace
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
```

Builds run on a Windows machine with the MSVC linker. GitHub Actions also runs a Windows test job.

## Hard rules

1. Output is JSON. Errors use non-zero exit codes.
2. Mutating actions default to dry-run; real writes require `--yes`.
3. No arbitrary shell by default. `shell` exists only behind explicit `--allow-shell` on `serve`, or direct local invocation.
4. No plaintext credentials, tokens, subscription URLs, internal IPs or company endpoints in the repo or commit history.
5. Company-specific business adapters stay in a private repository.
6. Keep the generic core generic: product-specific code (e.g. FlClash) goes in a separate adapter binary.
7. Every new CLI flag or output change updates `docs/TOOL-CONTRACT.md` in the same change.
8. Decisions that are not obvious go in `docs/decisions/` with alternatives considered.
9. Do not push directly without tests for the changed crate; do not rewrite public history without explicit user approval.
10. Do not add a dependency without a reason and a lockfile update.

## Versioning and releases

```text
One workspace version.
Tags: vX.Y.Z
GitHub Releases carry the built binaries and release notes.
```

Breaking changes get a `### Breaking` section and a short migration note. Do not publish npm/cargo packages automatically.

## Review and AI usage

External pull requests are accepted.

PR description must state:

```text
Motivation / Changes / Testing / AI Usage
```

`AI Usage` is one line, for example:

```text
AI: copilot (design: assist, implementation: auto, tests: auto)
```

Testing must show evidence (command + output), not only "tests pass".

## Documentation map

- `docs/TOOL-CONTRACT.md` — CLI and JSON contract
- `docs/ROADMAP.md` — direction, not a promise
- `docs/RUST-FIRST.md` — why tools replace scripts
- `docs/JS-REGISTRY.md` — reusable scripts that still need migration
- `docs/BOOTSTRAP.md` — setup/update/remote execution
- `docs/GUI.md` — GUI pages and displayed data
- `docs/decisions/` — ADR-lite decision records
- `SECURITY.md` — threat model and trust boundaries
- `CHANGELOG.md` — user-visible changes

## Current implementation notes

- `serve` is token-authenticated and allowlisted; `--allow-shell` is a deliberate high-risk opt-in.
- `update` downloads a new exe, verifies SHA-256, and replaces via `ai-tool-setup`.
- `ai-tool-flclash` is a separate read-only adapter; it must not be merged into the core.
- `ai-tool-gui` is a separate read-only GPUI native console; it reads the serve memory ring and must not execute shell or mutate permissions in P0.
- `desktop` uses native Win32/UIA; `ocr --window` still uses the local desktop-vision sidecar.
