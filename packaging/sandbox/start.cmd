@echo off
setlocal
cd /d "%~dp0"
echo Starting ai-tool sandbox bootstrap...
ai-tool-setup.exe install --yes --allow-shell
if errorlevel 1 (
  echo.
  echo Bootstrap failed. See the console output above.
  pause
  exit /b 1
)
echo.
echo Result: %LOCALAPPDATA%\ai-tool\install-result.json
echo Token file: %LOCALAPPDATA%\ai-tool\serve-token.txt
echo.
echo ============================================
echo TOKEN:
type "%LOCALAPPDATA%\ai-tool\serve-token.txt"
echo.
echo ============================================
echo.
if exist "%~dp0frpc.exe" if exist "%~dp0frpc.toml" (
  echo Starting public tunnel...
  start "" /b "%~dp0frpc.exe" -c "%~dp0frpc.toml" > "%~dp0frpc.log" 2>&1
  echo Public: http://<public-host>:7014
) else (
  echo No frpc.exe/frpc.toml; local-only mode.
)
echo.
echo Keep this window open only for logs; the serve process runs in the background.
pause
