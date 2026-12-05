# AI-tool GUI

Native GPUI console. Read-only P0; it never executes a command itself.

## Pages and data

Top navigation: 概览 / 功能 / 调用 / 连接 / 权限 / 关于.

The window uses a custom dark title row: product mark on the left, pin
control next to the native minimize / maximize / close buttons on the right.
Pinning calls `SetWindowPos(HWND_TOPMOST)` on the real Win32 HWND.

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
Click a card to copy its example command to the clipboard.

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

### 连接

- serve endpoint `127.0.0.1:8766`.
- Local IP and listen mode.
- Auth/events mode.
- Remote entry placeholder (frpc / deployment package).
- Explicit note that GUI never holds the token.

### 关于

- Workspace version.
- Repository URL with an "打开 GitHub" action.
- MIT license with a "MIT 许可证" action.
- Runtime: GPUI + GPUI Kit.
- Toolchain, platform, data mode and license.
- Design reference: Argus 0.7.0, design tokens only; no AGPL code copied.

### 引导与置顶

- First launch shows a three-step guide (serve, calls, read-only).
- Header "置顶" toggles Windows `HWND_TOPMOST`; it is a window-level toggle, not a persistence setting.

## Data source

```text
ai-tool serve --no-event-file
  GET /events -> current in-memory ring (max 2,000)
```

The GUI polls every 0.9 s. No SQLite, no history file, no WebView.
