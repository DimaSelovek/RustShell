@echo off
if "%~1"=="" (
  powershell -NoLogo -NoProfile -ExecutionPolicy Bypass -File "%~dp0Config-Tools.ps1" -Action Import
) else (
  powershell -NoLogo -NoProfile -ExecutionPolicy Bypass -File "%~dp0Config-Tools.ps1" -Action Import -File "%~1"
)
pause
