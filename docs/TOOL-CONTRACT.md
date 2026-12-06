# Tool Contract

Every tool is a stable command surface for an AI agent. The agent must not need to read or write code to use it.

## CLI

```text
ai-tool <tool> <action> [arguments] [--json]
```

Current output is always JSON. A future `--json` flag is reserved for compatibility.

## Required properties

- Deterministic arguments and output.
- No interactive prompts.
- `--dry-run` for mutations; `--yes` required to execute.
- Exit code `0` success, `1` runtime error, `2` usage error, `3` not found.
- Errors to stderr; machine-readable output to stdout.
- No arbitrary shell execution.
- No secrets printed or persisted.

## Response shape

Success:

```json
{"ok":true,"tool":"files.find","count":1,"items":["C:/path/a.md"]}
```

Failure (stderr is allowed to be human-readable; stdout should stay empty):

```text
files.find failed: root not found
```

## Adding a tool

1. Add a crate under `crates/tool-<name>`.
2. Keep it dependency-light unless justified.
3. Add tests and at least one end-to-end command example.
4. Register it in `describe`.
5. Update README and ROADMAP.

## Naming

```text
tool: files, download, memory, ocr, desktop, browser
action: find, stat, start, search, read, click, ...
```

Actions should be verbs and stable.

## serve

```text
ai-tool serve --bind 127.0.0.1:8766 --token-file <file> [--allow-shell] [--no-event-file]
```

- `GET /health` — liveness only.
- `GET /events` — current-session in-memory call ring, max 2,000.
- `POST /run` — bearer token + allowlist.
- `--no-event-file` disables the optional JSONL audit file; the GUI still reads only the memory ring.

## agent

```text
ai-tool agent status|up|down|restart|autostart on|off|status
```

Owns the lifecycle of `serve` and the tunnel (`ai-tool tunnel`), both children of
`ai-tool.exe`. `up` is idempotent; `--allow-shell` keeps the existing permission when the
serve process is already running. `status` prints `serve` (`online`/`pid`/`addr`),
`tunnel` (`running`/`pid`/`public`/`name`/`stcp`/`configured`), `autostart`,
`allow_shell` and the token file path. For `type = "stcp"` proxies `public` stays empty
and `name` carries the proxy name. See `docs/REMOTE.md`.

## tunnel

```text
ai-tool tunnel
```

Hidden entry point, started by `agent` and not meant to be run by hand: reads
`%APPDATA%\ai-tool\frpc.toml` and runs the vendored frp client in-process
(`docs/decisions/0007-vendor-frp-client.md`). Exit code `2` when the config is missing or
the client fails to start; the process then stays alive for the lifetime of the tunnel.
