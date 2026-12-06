# 0006 agent 拥有守护进程，GUI 只是控制台

Status: accepted (2026-12-06)

## Context

第一个 GUI 版本在窗口里直接 `spawn serve`，并在窗口关闭时 kill 掉它；它还包含
`netsh` 加防火墙规则、`Start-Process -Verb RunAs` 自提权，以及写死的开发机路径。
结果是：关掉控制台就断远端控制、提权路径不可测、代码把「进程生命周期」和「界面」绑死。

## Decision

```text
ai-tool agent up/down/restart/status   拥有 serve + frpc 生命周期
ai-tool-gui                            只读状态 + 调 agent 命令
ai-tool-setup                          拷文件/写配置/启动/装自启
```

- `serve` 只绑 `127.0.0.1:8766`，不碰防火墙、不提权；公网靠 frpc 出站隧道。
- 自启用当前用户的 Startup 脚本（隐藏窗口、无管理员权限），不用计划任务：
  避免 `schtasks /TR` 的引号解析问题和跨机 XML/SID 坑。
- GUI 不再持有子进程句柄；关闭 GUI 不停止远端控制。

## Alternatives considered

- GUI 托管全部进程：关闭窗口即失联，且 GUI 崩溃会带走执行器。拒绝。
- Windows 服务（Session 0）：桌面点击/截图会落在不可见会话，需要额外 helper。暂时拒绝。
- 计划任务 ONLOGON：可行，但 `/TR` 引号在 schtasks 里不可靠，且要处理 SID/权限。拒绝。

## Consequences

- 两个入口：GUI（人）与 `agent`（脚本/安装器），行为一致。
- 自启脚本指向安装时的 exe 路径；移动目录需重装自启。
- 权限开关（shell）需要重启 serve，GUI 用两步确认触发。
