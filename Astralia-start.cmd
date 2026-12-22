@echo off
setlocal DisableDelayedExpansion
pushd "%~dp0" || exit /b 1
if /i "%~1"=="--setup" goto :standalone
if /i "%~1"=="--standalone" goto :standalone
if not exist "unique\client-runtime.json" (
    if "%~1"=="" if not defined ASTRALIA_GAME_DIR goto :standalone
    if /i "%~1"=="--server-only" goto :standalone
)
set "ASTRALIA_LAYOUT=%CD%\commands\astralia.paths"
if not exist "target\host-tools" mkdir "target\host-tools" >nul 2>&1
if not exist "target\logs" mkdir "target\logs" >nul 2>&1

if not "%~1"=="--check" if not "%~1"=="--check-server" if exist "unique\mizuki\pending-deployment.json" if /i not "%~1"=="--prune-target" if /i not "%~1"=="--warm-wine" if /i not "%~1"=="--server-only" if /i not "%~1"=="--build-server" if /i not "%~1"=="--build-launcher" if /i not "%~1"=="--mark-bags-read" (
    call "commands\Astralia-update.cmd" --build mizuki-update -- --resume || goto :failed
)
cargo build --locked --manifest-path "commands\src\Cargo.toml" --release --bin astralia-staging-start --target-dir "target" >nul 2>&1 || goto :failed
copy /y "target\release\astralia-staging-start.exe" "target\host-tools\astralia-staging-start.exe" >nul 2>&1 || goto :failed

if "%~1"=="--build-launcher" goto :ok

if not "%~1"=="--prune-target" if not "%~1"=="--warm-wine" if not "%~1"=="--check" if not "%~1"=="--check-server" if not "%~1"=="--server-only" if not "%~1"=="--build-server" (
    if not exist "target\host-tools\astralia-bag-read-prefs.exe" (
        g++ -std=c++20 -O2 -static -municode "update\bag.cpp" -o "target\host-tools\astralia-bag-read-prefs.exe" >nul 2>&1 || goto :failed
    )
)

"target\host-tools\astralia-staging-start.exe" "%CD%" %*
set "result=%errorlevel%"
goto :done

:standalone
set "settings=config\config.json"
if exist "config\local.json" set "settings=config\local.json"
if exist "unique\local.json" set "settings=unique\local.json"
set "mode=--config"
if /i "%~1"=="--setup" set "mode=--setup"
cd /d server >nul 2>&1 || goto :failed
cargo run --quiet --locked --features astralia-infra/vendored-crypto --bin astralia-server -- %mode% "..\%settings%" >nul 2>&1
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
