# AI-tool GUI

原生 GPUI 控制台：看状态、复制接入信息、启停 agent、切换 shell 权限。它不托管
`serve`/`tunnel` 的进程生命周期（见 `docs/decisions/0006-agent-owned-daemon.md`），
状态来自 `%APPDATA%\ai-tool` 下的文件与 `GET /health`。

也可以单文件分发：exe 尾部自带 `ai-tool.exe` + token + `frpc.toml` 的 payload（magic
`AITOOLP1`，32 字节 footer 记三段长度），首次打开解压到 `%APPDATA%\ai-tool\bin`，
然后 `agent down` → `agent up`，用自带配置替换掉可能还在跑的旧进程。

## 页面

顶部导航：概览 / 工具目录 / 连接 / 权限 / 设置 / 关于。

### 概览

- 调用数、成功率、P50/P95、拒绝数、平均耗时（本次 serve 会话）。
- 最近 30 次耗时条（红 = 拒绝/失败）。
- 调用表：时间 / 工具 / 参数 / 状态 / 耗时；点击行看右侧详情与时间线。

### 工具目录

每个工具一张卡片：名称、类型（只读/写入/高危/适配器）、子命令、示例。
点击卡片复制示例命令。

### 连接

把「以前黑窗口里要抄的内容」搬到界面：

- **AI 接入信息**：公网地址（`stcp` 隧道则显示隧道名）、token（显示/复制）、**复制连接信息**（地址/隧道名 + token）。
- **运行状态**：serve 在线/PID、隧道连通、自启、shell 权限、数据目录。
- **操作**：启动 / 重启 / 停止 / 安装或取消自启。
- 页脚：本机地址与 token 文件路径。

「未连通（查安全组/端口）」表示隧道已连上 frps，但公网端口还没放行；`stcp` 隧道没有公网端口，不适用这条。

### 权限

- 白名单（固定策略，不随 GUI 改变）。
- `shell` 开关：两步确认后重启 serve 生效，并写入 `agent.json`。
- 审计说明：`/events` 内存环 + 可选 JSONL。

### 设置

刷新间隔、动效/透明背景、窗口尺寸与位置、事件文件路径。

### 关于

版本、仓库、运行时、数据位置、设计参考（Argus 0.7.0 的 design tokens，不复制 AGPL 代码）。

## 数据来源

```text
ai-tool agent status         serve / 隧道 / 自启 / 权限
GET  /events                 本次会话调用环（最多 2000）
GET  /health                 pid 与延迟
%APPDATA%\ai-tool\frpc.toml  公网地址（serverAddr + remotePort）或 stcp 隧道名
```

GUI 每 0.9 s 拉一次事件与健康状态，每 5 个周期探测一次公网 `/health`。
