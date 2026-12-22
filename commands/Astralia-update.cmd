@echo off
setlocal DisableDelayedExpansion
if "%~1"=="" exit /b 1
pushd "%~dp0.." || exit /b 1
set "ASTRALIA_LAYOUT=%CD%\commands\astralia.paths"
if "%~1"=="--keep-db" goto :distribution
if "%~1"=="--with-db" goto :distribution
if "%~1"=="--compile-only" goto :distribution
set "CMAKE_GENERATOR=Ninja"
set "out=target\commands"
set "ASTRALIA_UPDATE_BUILD_COMMAND=%CD%\%out%\astralia-tools.exe"
cmake -S commands/src -B "%out%" -DCMAKE_BUILD_TYPE=Release >nul 2>&1 || goto :failed
cmake --build "%out%" --target astralia-tools >nul 2>&1 || goto :failed
if "%~1"=="--build" goto :build
"%ASTRALIA_UPDATE_BUILD_COMMAND%" --prepare-update %* >nul 2>&1 || goto :failed
"target\update\bin\astralia-update.exe" "%CD%" %*
goto :done
:build
"%ASTRALIA_UPDATE_BUILD_COMMAND%" %*
goto :done
:distribution
set "WSLENV=FULL_VERIFY:WINDOWS_SDK_ROOT/p:%WSLENV%"
wsl.exe --exec bash commands/Astralia-update.command %* >nul 2>&1
:done
set "result=%errorlevel%"
popd
exit /b %result%
:failed
popd
exit /b 1
