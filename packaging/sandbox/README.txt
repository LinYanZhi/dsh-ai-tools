ai-tool sandbox bootstrap
=======================

Contents:
  ai-tool.exe
  ai-tool-setup.exe
  start.cmd

Run:
  Double-click start.cmd.

What it does:
  1. Copies ai-tool.exe to %LOCALAPPDATA%\ai-tool
  2. Generates a local serve token
  3. Starts ai-tool serve on 0.0.0.0:8766
  4. Starts frpc public tunnel (see frpc.toml remotePort)
  5. Writes %LOCALAPPDATA%\ai-tool\install-result.json

Public health:
  http://<public-host>:<remote-port>/health

It does NOT:
  - install a hidden service
  - evade antivirus
  - steal credentials
  - open an unrestricted shell

Token:
  %LOCALAPPDATA%\ai-tool\serve-token.txt

Health:
  http://<this-machine>:8766/health

Remote call:
  POST /run
  Authorization: Bearer <token>
  {"args":["files","stat","C:\\path"]}
