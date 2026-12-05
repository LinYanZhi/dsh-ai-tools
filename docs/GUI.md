# AI-tool GUI

Native GPUI console. Read-only P0; it never executes a command itself.

## Pages and data

### 概览

- Total calls, success rate, average duration, denied count.
- Recent calls from the in-memory `/events` ring.
- serve online/offline and current session only.

### 功能

Every tool as a card:

```text
name
kind: read / write / danger / adapter
subcommands
one runnable example
```

This is the discoverability page; it is static metadata, not a call log.

### 调用

One row per `POST /run`:

```text
time        2026-12-06 02:02:46  (local, second precision)
tool        proxy
args        proxy status         (tokens/passwords redacted)
status      成功 / 拒绝 / 失败
duration    milliseconds
exit code   process exit code
error class denied / child_failed / spawn_failed
```

Clicking a row opens the detail below the table.

### 权限

- serve allowlist.
- Dangerous capabilities: shell, desktop/browser, update, dsh rename.
- Read-only notice: switches are deliberately absent in P0.

### 关于

- Workspace version.
- Repository URL.
- Runtime: GPUI + GPUI Kit.
- Toolchain, platform, data mode and license.
- Design reference: Argus 0.7.0, design tokens only; no AGPL code copied.

## Data source

```text
ai-tool serve --no-event-file
  GET /events -> current in-memory ring (max 2,000)
```

The GUI polls every 0.9 s. No SQLite, no history file, no WebView.
