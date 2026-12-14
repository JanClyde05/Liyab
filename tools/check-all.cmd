@echo off
rem Builds every example and every program of every lesson, for every board that builds.
rem A first build for a board takes minutes. It needs the internet once, for the crates.
rem The boards with the kit and the crates of their own chip come first: they are quick.
for %%B in (rp2040-zero pico bluepill blackpill-f411) do (
    target\release\liyab-check.exe examples --board %%B
    if errorlevel 1 exit /b 1
    target\release\liyab-check.exe lessons --board %%B
    if errorlevel 1 exit /b 1
    target\release\liyab-check.exe libraries --board %%B
    if errorlevel 1 exit /b 1
)
for %%B in (esp32-c3-supermini esp32-devkit-v1 esp32-c3-devkitm-1 esp32-c6-devkitc-1 esp32-s3-devkitc-1 esp32-s2-mini) do (
    target\release\liyab-check.exe examples --board %%B
    if errorlevel 1 exit /b 1
    target\release\liyab-check.exe lessons --board %%B
    if errorlevel 1 exit /b 1
    target\release\liyab-check.exe libraries --board %%B
    if errorlevel 1 exit /b 1
)
