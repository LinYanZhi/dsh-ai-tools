# dsh-ai-tools

面向 AI Agent 的 Windows Rust 工具集：让 AI **调用稳定工具**，而不是每次临时生成脚本。

- 仓库：https://github.com/LinYanZhi/dsh-ai-tools
- 平台：Windows 10/11 x64
- 许可证：MIT

## 为什么

AI 临时生成的脚本难测试、难审计、难回滚，还容易重复踩坑。

这个仓库提供：

- JSON 输出
- 稳定退出码
- 明确参数
- 破坏性操作默认 dry-run
- 可远程调用、可自更新
- 可测试、可回滚的单文件工具

AI 负责选择工具；工具负责稳定执行。

## 当前工具

```text
ai-tool
  files       查找 / 信息 / 指纹 / 内容搜索
  download    下载 / 校验
  memory      记忆写入 / 检索 / 归档
  ocr         窗口 OCR / 图片 OCR
  desktop     窗口 / 截图 / 聚焦 / UIA / 点击
  browser     CDP 标签页 / 打开 / 导航 / 截图 / 点击
  archive     zip / unzip
  proxy       Windows 系统代理状态
  dsh         本机 DSH 会话列表 / 改名
  shell       显式调用的原生命令
  serve       token 鉴权 + 白名单 HTTP 执行器
  update      SHA-256 校验 + setup 替换 + 重启
  gui         本地只读控制台（ai-tool-gui）
```

`ai-tool-gui` 是独立 GPUI native 控制台，读取 serve 的内存事件环，展示调用、工具和权限状态；P0 只读，不直接执行命令，不保存历史。`serve --no-event-file` 可关闭可选的 JSONL 审计文件。

特化适配器独立发布，例如：

```text
ai-tool-flclash   FlClash 只读状态 / 订阅 / 节点
```

通用核心不塞产品特化逻辑。

## 安装与构建

```powershell
cargo build --release
.\target\release\ai-tool.exe --help
```

固定工具链见 `rust-toolchain.toml`。

## 远程执行

```powershell
ai-tool serve --port 8766 --allow-shell
```

`serve` 需要 token，并且只放行白名单子命令。`--allow-shell` 是高危选项，只应在可信网络或一次性沙盒里使用。

## 自更新

```powershell
ai-tool update --url https://example.com/ai-tool.exe --sha256 <hash>
```

流程：

```text
下载到 staging
校验 SHA-256
调用 ai-tool-setup 停止旧进程、替换、保留 token、重启
```

## 文档

- [工具契约](docs/TOOL-CONTRACT.md)
- [路线图](docs/ROADMAP.md)
- [Rust-first 原则](docs/RUST-FIRST.md)
- [脚本登记](docs/JS-REGISTRY.md)
- [安装与更新](docs/BOOTSTRAP.md)
- [决策记录](docs/decisions/)
- [安全边界](SECURITY.md)
- [变更记录](CHANGELOG.md)

## GUI 与远程接入

```powershell
ai-tool agent up         # 启动 serve + 公网隧道（幂等）
ai-tool-gui.exe          # 打开控制台：状态 / 连接信息 / 启停 / 权限
```

- 「连接」页可以直接**复制地址 + token** 给 AI；等价于以前从黑窗口里抄的内容。
- 关闭 GUI 不会停止 serve/隧道；`agent up` 由登录自启脚本在后台拉起（无窗口、无管理员权限）。
- 首次安装：`ai-tool-setup install --yes --remote-port 7018 --frpc-config .\frpc.base.toml`。
- 细节与安全边界：[远程接入](docs/REMOTE.md)。

## 安全

- 默认不开放任意 shell。
- 路径显式传入。
- 仓库不保存 token、订阅链接、公司内网信息。
- 公司业务适配器放私有仓库。

## 版本与发布

```text
一个 workspace 版本号
tag：vX.Y.Z
GitHub Releases 提供二进制和发布说明
```

## 贡献

接受外部 PR。提交前请跑：

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

PR 描述请包含 Motivation / Changes / Testing / AI Usage。

## English

A small, deterministic Rust toolbox for Windows AI agents. See the Chinese sections above and [docs/TOOL-CONTRACT.md](docs/TOOL-CONTRACT.md) for the contract.
