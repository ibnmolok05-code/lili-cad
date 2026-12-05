@echo off
rem Lili CAD Windows build. Needs Rust (rustup, stable, MSVC toolchain) on PATH.
rem Output: target\release\cadcraft.exe
setlocal
where cargo >nul 2>nul || (echo Install Rust from https://rustup.rs first & exit /b 1)
cargo build --release -p cadcraft || exit /b 1
echo Built target\release\cadcraft.exe
rem Web build (optional): rustup target add wasm32-unknown-unknown ^&^& cargo install trunk --locked
rem   cd apps\cadcraft-web ^&^& trunk build --release   (output: dist\web)
endlocal
