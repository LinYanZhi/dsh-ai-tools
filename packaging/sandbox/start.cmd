@echo off
setlocal
cd /d "%~dp0"
echo Starting ai-tool sandbox bootstrap...
ai-tool-setup.exe install --yes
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
echo Keep this window open only for logs; the serve process runs in the background.
pause
