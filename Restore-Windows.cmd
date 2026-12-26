@echo off
start "" /wait "%~dp0RustShell.exe" --restore
if errorlevel 1 (
    echo RustShell could not confirm recovery. Close RustShell in Task Manager and retry.
    pause
)
