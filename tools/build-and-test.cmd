@echo off
rem Builds Liyab and runs its tests. Three jobs at a time, so the laptop stays usable.
cargo build --release -j 3 --workspace
if errorlevel 1 exit /b 1
cargo test --release -j 3 --workspace
