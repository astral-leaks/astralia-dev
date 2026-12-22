@echo off
setlocal DisableDelayedExpansion
pushd "%~dp0.." || exit /b 1
if exist "unique\mizuki\pending-deployment.json" if /i not "%~1"=="--check" if /i not "%~1"=="--recover" if /i not "%~1"=="--help" (
    call "commands\Astralia-update.cmd" --build mizuki-update -- --resume || goto :failed
)
call "commands\Astralia-update.cmd" --build official-start >nul 2>&1 || goto :failed
"target\commands\astralia-official-start.exe" --root "%CD%" %*
set "result=%errorlevel%"
goto :done
:failed
set "result=1"
:done
popd
exit /b %result%
