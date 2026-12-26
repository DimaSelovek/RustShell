@echo off
powershell -NoLogo -NoProfile -ExecutionPolicy Bypass -File "%~dp0Config-Tools.ps1" -Action Export
pause
