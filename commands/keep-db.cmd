@echo off
setlocal DisableDelayedExpansion
call "%~dp0Astralia-update.cmd" --keep-db %*
exit /b %errorlevel%
