@echo off
setlocal DisableDelayedExpansion
call "%~dp0Astralia-update.cmd" --with-db %*
exit /b %errorlevel%
