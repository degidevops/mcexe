@echo off
REM Thin launcher — the real logic lives in verify_execution.ps1 (validated PS 5.1 syntax).
REM Usage: scripts\verify_execution.bat [-Debug]
setlocal
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0verify_execution.ps1" %*
endlocal
exit /b %errorlevel%
