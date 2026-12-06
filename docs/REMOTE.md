# 远程接入（agent + frpc 隧道）

> 目标：新机器装一次，之后开机能被 AI 直接调用，不用再手工开黑窗口、复制 token。

## 组成

```text
ai-tool serve      本地执行器，只监听 127.0.0.1:8766（token 鉴权 + 白名单）
ai-tool tunnel     出站隧道（内置 frp 客户端，等价 frpc），把 127.0.0.1:8766 暴露成 <relay-host>:7200
ai-tool-gui       本机控制台：状态 / 连接信息 / 启停 / 自启 / 权限
ai-tool-setup     一次性安装：拷文件、写 token、写 frpc.toml、启动、装自启
```

隧道不再外挂 `frpc.exe`：`ai-tool tunnel` 在进程内跑 nfrp 的 frp 客户端（详见
`docs/decisions/0007-vendor-frp-client.md`），`frpc.toml` 仍然直接用 frpc v2 的语法。

agent 用 `%APPDATA%\ai-tool` 存状态（token、frpc.toml、agent.json、logs）。二进
制可以在任意目录（桌面、快捷方式），数据位置固定。

## 安装

```powershell
# 目录里需要：ai-tool.exe ai-tool-gui.exe ai-tool-setup.exe frpc.base.toml
.\ai-tool-setup.exe install --yes --remote-port 7018 --frpc-config .\frpc.base.toml
```

安装完成后：

- `%APPDATA%\ai-tool\serve.token` — 接入 token
- `%APPDATA%\ai-tool\frpc.toml` — 隧道配置（`remotePort` 即公网端口）
- `%APPDATA%\Microsoft\Windows\Start Menu\Programs\Startup\ai-tool-agent.vbs` — 登录自启（隐藏窗口，无管理员权限）

## 日常命令

```powershell
ai-tool agent status                 # 总览（serve / 隧道 / 自启 / shell 权限）
ai-tool agent up [--allow-shell]     # 幂等启动
ai-tool agent down                   # 停止（只停自己记录的 PID）
ai-tool agent restart                # 重启 serve（改权限后用）
ai-tool agent autostart on|off|status
ai-tool tunnel                       # 隐藏入口：读 frpc.toml 跑隧道，由 agent 拉起，不要手工常驻
```

GUI 的「连接」页等价于这些命令，并多一个「复制连接信息」按钮，内容就是以前黑窗口里要抄的地址 + token。
GUI 也能单文件分发：exe 尾部自带 `ai-tool.exe` + token + `frpc.toml` 的 payload，第一次打开时
解压到 `%APPDATA%\ai-tool\bin`；打开时会先 `agent down` 再 `agent up`，确保换过的配置替换掉旧进程。

## AI 侧调用

```http
POST http://<relay-host>:7200/run
Authorization: Bearer <token>
Content-Type: application/json

{"args":["desktop","windows"]}
```

`GET /health` 无鉴权，只返回 pid；`GET /events` 返回本次会话调用环。

## 端口与安全

- 公网端口默认 **7200**。宿主 frps 的 7010–7017 已被 mesh/视频业务占用，7200 起需要在
  阿里云安全组放行；未放行时 GUI 会显示「公网未连通」。
- 不想在安全组开端口时，`frpc.toml` 写 `type = "stcp"`（配 `secretKey`）：frps 侧用
  `[[visitors]]` 接入，不占公网端口。此时 GUI 显示「隧道 <name>」而不是公网地址。
- 隧道是 frp `tcp` 代理：frpc↔frps 走 TLS，但暴露出来的端口本身仍是 **HTTP 明文**。
  token 是高熵 Bearer，能挡误扫，挡不住链路窃听。下一步应给 `serve` 加 TLS（自签证书），
  在那之前不要把 `--allow-shell` 常开。
- `serve` 默认只绑 127.0.0.1，不写防火墙规则、不提权；远程只经出站隧道进去。

## 回滚

```powershell
ai-tool agent down
ai-tool agent autostart off
```

删除 `%APPDATA%\ai-tool` 即清空 token 与配置。
