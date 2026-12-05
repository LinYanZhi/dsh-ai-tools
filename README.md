# dsh-ai-tools

A small, deterministic Rust tool binary for AI agents that should **use tools**, not generate ad-hoc code.

## Why

AI-generated scripts are hard to test, audit and roll back. This repo provides stable CLI tools with:

- JSON-only output
- stable exit codes
- explicit arguments
- dry-run for destructive actions
- no arbitrary shell execution

The agent chooses and calls tools; the tool performs the operation.

## Status

```text
MVP: files (find / stat / fingerprint / search), download (start / hash), memory (add / search / list / archive), OCR (window / image), desktop (windows / screenshot / focus / uia / uia-click / click), browser (tabs / open / navigate / screenshot / click), archive (zip / unzip), proxy (status)

Specialized adapters are separate binaries, e.g. `ai-tool-flclash`.
Remote: ai-tool serve (token-authenticated, allowlisted subcommands; `--allow-shell` opt-in)
Shell: ai-tool shell -- <command...> (raw cmd.exe; use only on disposable/sandbox targets)
Update: ai-tool update --url <new.exe> --sha256 <hash> (staging + setup replace/restart)
DSH: ai-tool dsh list / rename (native local RPC, rename dry-run by default)
Bootstrap: ai-tool-setup plan / preflight / install (sandbox)
```

## Bootstrap

`ai-tool-setup.exe` is a separate, one-time admin installer. See [docs/BOOTSTRAP.md](docs/BOOTSTRAP.md).

It is deliberately visible, allowlisted and uninstallable; it is not a stealth persistence tool.

This is a **generic public toolbox**. Company-specific business adapters must live in a separate private repository.

Policy: [Rust-first](docs/RUST-FIRST.md) and [reusable script registry](docs/JS-REGISTRY.md).

## Build

```bash
cargo build --release
./target/release/ai-tool --help
```

## Usage

```bash
ai-tool describe
ai-tool files find --root C:\workspace --name ".md" --limit 20
ai-tool files stat C:\workspace\README.md
ai-tool files fingerprint C:\workspace\README.md
```

All commands print one JSON object to stdout.

## Tool contract

See [docs/TOOL-CONTRACT.md](docs/TOOL-CONTRACT.md).

## Roadmap

See [docs/ROADMAP.md](docs/ROADMAP.md).

## Security

- No arbitrary shell execution.
- Paths are passed explicitly; future tools add allowlisted roots.
- No credentials in this repository.
- Company-specific scripts and credentials must not be contributed here.

## License

MIT
