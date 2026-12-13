@echo off
rem Start the "Just Another Bosses Dev" instance in Easy Horizon.
rem Windows counterpart of play.sh. Extra arguments go to `play`, such as
rem `--world Test --creative` or `--server 127.0.0.1:25565`.
setlocal EnableExtensions
cd /d "%~dp0"

set "INSTANCE_ID=just-another-bosses-dev"

rem The Easy Horizon launcher; EASY_HORIZON overrides the search.
set "HORIZON=%EASY_HORIZON%"
if not defined HORIZON if exist "D:\Tool\easy-horizon\app\horizon-launcher.exe" set "HORIZON=D:\Tool\easy-horizon\app\horizon-launcher.exe"
if not defined HORIZON if exist "D:\Games\Easy Horizon\horizon-launcher.exe" set "HORIZON=D:\Games\Easy Horizon\horizon-launcher.exe"
if not defined HORIZON for /f "delims=" %%I in ('where horizon-launcher.exe 2^>nul') do if not defined HORIZON set "HORIZON=%%I"
if not defined HORIZON (
  echo Could not find horizon-launcher.exe. Set EASY_HORIZON to its full path.
  exit /b 1
)

"%HORIZON%" play --instance "%INSTANCE_ID%" %*
exit /b %errorlevel%
