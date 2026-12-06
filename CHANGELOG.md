# Changelog
## 0.1.0 (2026-12-06)

### Added

- `ai-tool agent up|down|restart|status|autostart`：托管 serve + frpc，登录自启（隐藏窗口、无管理员权限）。
- GUI「连接」页：复制公网地址 + token、启停、安装自启、两步确认开放 shell。
- `ai-tool-setup install`：一键拷 GUI/frpc、写 `frpc.toml`、启动 agent、装自启。

### Changed

- `serve` 默认只绑 127.0.0.1；远程走 frpc 出站隧道，不再靠防火墙放行。
- GUI 不再持有 serve 子进程，关闭窗口不会断开远端控制。

### Removed

- GUI 内的 firewall/netsh、自提权、写死的开发机路径与 4 个遗留页面。

## [Unreleased]

### Added

- `ai-tool tunnel`：内置 frp 客户端（vendor 的 nfrp `frp-client 0.7.11`），不再需要外挂 `frpc.exe`；`frpc.toml` 支持 `type = "stcp"`，不必在安全组开公网端口。
- GUI 可单文件分发：exe 尾部自带 `ai-tool.exe` + token + `frpc.toml` 的 payload，首次打开自解压到 `%APPDATA%\ai-tool\bin`。
- `proxy status` for WinINET/system proxy.
- `archive zip/unzip` with safe extraction.
- `dsh list/rename` native local RPC.
- `shell` and `serve --allow-shell` explicit opt-in.
- `update` staged self-update via `ai-tool-setup`.
- `ai-tool-flclash` separate read-only adapter.
- `ai-tool-gui` GPUI native read-only console (memory-only event ring).

### Changed

- 隧道进程改由 `ai-tool.exe tunnel` 承担，agent 统一按 `ai-tool.exe` 判断存活，进程名不再是 `frpc.exe`。
- 打开 GUI 时先 `agent down` 再 `agent up`，让自带的隧道配置替换掉可能残留的旧进程。
- FlClash removed from the generic `ai-tool` binary and moved to `ai-tool-flclash`.
- Shell/serve child processes use `CREATE_NO_WINDOW`.
- Public docs and history sanitized of internal addresses and local user paths.

### Security

- `serve` requires a token and an allowlist; `shell` requires `--allow-shell`.
- `update` requires a SHA-256 and preserves the existing serve token.
- `SECURITY.md` documents trust boundaries.

## [0.1.0] - 2026-12-05

Initial public Rust toolbox.
