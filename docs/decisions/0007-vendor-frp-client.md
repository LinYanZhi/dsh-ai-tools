# 0007 内置 frp 客户端（vendor frp-client），不再外挂 frpc.exe

Status: accepted (2026-12-06)

## Context

第一版远程接入靠同目录的 `frpc.exe` + `frpc.toml`：agent 用 `Command::new(frpc)` 拉起
外部进程，按 PID 管理，setup 要把 `frpc.exe` 一起拷进安装目录。三个后果：

- **分发不是一个文件**：`ai-tool.exe` 自己会 serve，但隧道得靠第二个 exe，放到别的机器上容易只拷一半。
- **进程模型多一层**：agent 管的是别人的进程（`frpc.exe`），`agent down` 要按进程名判断存活。
- **公网端口依赖 frps 侧放行**：`tcp` 代理必须让 frps 的 `remotePort`（默认 7200）可从外网访问，
  阿里云安全组与 firewalld 是两层，历史上反复踩坑（开了 SG 没开 firewalld、开了 firewalld 没开 SG）。

## Decision

```text
crates/frp-client        vendor 的 nfrp frp 客户端 0.7.11（Apache-2.0，见该目录 PROVENANCE.md）
ai-tool tunnel           隐藏子命令：读 frpc.toml，进程内跑隧道
ai-tool agent up/down    serve 与 tunnel 都由 ai-tool.exe 承担，PID 判断统一按 ai-tool.exe
ai-tool-gui              可单文件分发：exe 尾部自带 payload，启动时自解压到 %APPDATA%\ai-tool\bin
```

- `frpc.toml` 语法不变（仍是 frpc v2 兼容格式），老配置照用。
- `type = "stcp"` 时没有公网端口，GUI 显示「隧道 <name>」而不是公网地址；`stcp` 只需要
  frps 侧配 `[[visitors]]`，不必在安全组放行 7200。
- 不再需要 `frpc.exe`：setup 只拷 `ai-tool*.exe` 与 `frpc.base.toml`。

## Alternatives considered

- **继续外挂 frpc.exe**：多一个二进制、多一层外部进程、单文件分发做不了，还要人工对齐
  frpc 与 frps 的版本。拒绝。
- **用官方 Go frpc 的 Rust 重写（其他实现）**：评估到的 nfrp 客户端已经把协议跑通，且
  它的测试里带「与官方 frpc 抓包逐字节一致」的用例；换一个未验证的实现收益为负。
- **自己写 frp 客户端**：QUIC + yamux + TLS + 各类 plugin，属于典型重复造轮子。拒绝。

## Consequences

- 仓库多了约 490 KB 第三方源码，升级要按 `crates/frp-client/PROVENANCE.md` 的步骤整体替换。
- CI 的 `cargo clippy --workspace -- -D warnings` 会把 vendor 代码一起 lint；目前只对上游
  那一处 deprecated 调用关掉 lint，其余保持上游原样。
- 任务管理器里隧道进程显示为 `ai-tool.exe tunnel`，不再有 `frpc.exe`；旧文档/脚本里
  按 `frpc.exe` 找进程的判断要改成 `ai-tool.exe`。
- 单文件 GUI 打开时会 `agent down` 再 `agent up`，让新的内置配置替换掉旧进程——这是
  有意的，避免旧隧道进程继续用老 `frpc.toml`。
