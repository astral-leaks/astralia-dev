@echo off
setlocal DisableDelayedExpansion
pushd "%~dp0.." >nul 2>&1 || exit /b 1
if exist "bin\keygen.exe" (
    "bin\keygen.exe" init --output "config\keys" >nul 2>&1
) else (
    cd /d server >nul 2>&1 || exit /b 1
    cargo run --quiet --locked --features astralia-infra/vendored-crypto --bin astralia-keygen -- init --output "..\config\keys" >nul 2>&1
)
set "rc=%errorlevel%"
popd
exit /b %rc%
