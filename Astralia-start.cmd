@echo off
setlocal DisableDelayedExpansion
pushd "%~dp0" || exit /b 1
if /i "%~1"=="--standalone" goto :standalone
if not exist "local\client-runtime.json" (
    if "%~1"=="" goto :standalone
    if /i "%~1"=="--server-only" goto :standalone
)
set "ASTRALIA_LAYOUT=%CD%\commands\astralia.paths"
if not exist "local\runtime" mkdir "local\runtime" >nul 2>&1
if not exist "target\host-tools" mkdir "target\host-tools" >nul 2>&1
if not exist "target\logs" mkdir "target\logs" >nul 2>&1

cargo build --manifest-path "commands\src\Cargo.toml" --release --bin astralia-staging-start --target-dir "target" >nul 2>&1 || goto :failed
copy /y "target\release\astralia-staging-start.exe" "target\host-tools\astralia-staging-start.exe" >nul 2>&1 || goto :failed

if "%~1"=="--build-launcher" goto :ok

if not "%~1"=="--prune-target" if not "%~1"=="--warm-wine" if not "%~1"=="--check" if not "%~1"=="--server-only" if not "%~1"=="--build-server" (
    if not exist "target\host-tools\astralia-bag-read-prefs.exe" (
        g++ -std=c++20 -O2 -static -municode "update\bag.cpp" -o "target\host-tools\astralia-bag-read-prefs.exe" >nul 2>&1 || goto :failed
    )
)

"target\host-tools\astralia-staging-start.exe" "%CD%" %*
set "result=%errorlevel%"
goto :done

:standalone
if not exist "config\local.json" (
    copy /-y "config\config.json" "config\local.json" <nul >nul 2>&1 || goto :failed
)
if exist "bin\server.exe" (
    "bin\server.exe" --config "config\local.json" >nul 2>&1
) else (
    cd /d server >nul 2>&1 || goto :failed
    cargo run --quiet --locked --features astralia-infra/vendored-crypto --bin astralia-server -- --config "..\config\local.json" >nul 2>&1
)
set "result=%errorlevel%"
goto :done

:ok
set "result=0"
goto :done

:failed
set "result=1"

:done
popd
exit /b %result%
