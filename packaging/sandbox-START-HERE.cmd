@echo off
rem Starts Liyab's clean-PC test inside Windows Sandbox, when the sandbox could not start it itself.
start "Liyab clean-PC test" powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0sandbox-inside.ps1"
