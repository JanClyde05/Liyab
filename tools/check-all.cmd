@echo off
setlocal
set "check=%~dp0..\target\release\liyab-check.exe"
if defined CARGO_TARGET_DIR set "check=%CARGO_TARGET_DIR%\release\liyab-check.exe"
if not defined LIYAB_HOME set "LIYAB_HOME=%~dp0..\scratch\home"
rem Builds every example and every program of every lesson, for every board that builds.
rem A first build for a board takes minutes. It needs the internet once, for the crates.
rem The boards with the kit and the crates of their own chip come first: they are quick.
for %%B in (rp2040-zero pico bluepill blackpill-f411) do (
    "%check%" examples --board %%B
    if errorlevel 1 exit /b 1
    "%check%" lessons --board %%B
    if errorlevel 1 exit /b 1
    "%check%" recipes --board %%B
    if errorlevel 1 exit /b 1
    "%check%" libraries --board %%B
    if errorlevel 1 exit /b 1
)
for %%B in (esp32-c3-supermini esp32-devkit-v1 esp32-c3-devkitm-1 esp32-c6-devkitc-1 esp32-s3-devkitc-1 esp32-s2-mini) do (
    "%check%" examples --board %%B
    if errorlevel 1 exit /b 1
    "%check%" lessons --board %%B
    if errorlevel 1 exit /b 1
    "%check%" recipes --board %%B
    if errorlevel 1 exit /b 1
    "%check%" libraries --board %%B
    if errorlevel 1 exit /b 1
)
