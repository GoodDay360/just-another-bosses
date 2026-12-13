@echo off
rem Build the wasm mod and install it into the "Just Another Bosses Dev" instance of Easy Horizon.
rem Windows counterpart of build.sh: cargo horizon-mod packs target\horizon-mod\<id>.hmod, which is
rem copied into the instance's horizon-mods\ and turned on in its horizon-mods.txt.
rem Extra arguments are passed to `cargo horizon-mod build`, as build.sh does.
setlocal EnableExtensions
cd /d "%~dp0"

rem This project's tools live on D:\Tool; a normal terminal already has them on PATH.
where cargo >nul 2>nul || set "PATH=D:\Tool\cargo\bin;%PATH%"
if not defined CARGO_HOME if exist "D:\Tool\cargo" set "CARGO_HOME=D:\Tool\cargo"
if not defined RUSTUP_HOME if exist "D:\Tool\rustup" set "RUSTUP_HOME=D:\Tool\rustup"
where cargo >nul 2>nul || (
  echo Could not find cargo. Install Rust or put its bin folder on PATH.
  exit /b 1
)

set "INSTANCE_ID=just-another-bosses-dev"
set "INSTANCE_NAME=Just Another Bosses Dev"
rem The Horizon build the SDK in Cargo.toml is pinned to.
set "HORIZON_VERSION=nightly-2026-12-06-11cd443"

rem The Easy Horizon launcher; EASY_HORIZON overrides the search.
set "HORIZON=%EASY_HORIZON%"
if not defined HORIZON if exist "D:\Tool\easy-horizon\app\horizon-launcher.exe" set "HORIZON=D:\Tool\easy-horizon\app\horizon-launcher.exe"
if not defined HORIZON if exist "D:\Games\Easy Horizon\horizon-launcher.exe" set "HORIZON=D:\Games\Easy Horizon\horizon-launcher.exe"
if not defined HORIZON for /f "delims=" %%I in ('where horizon-launcher.exe 2^>nul') do if not defined HORIZON set "HORIZON=%%I"
if not defined HORIZON (
  echo Could not find horizon-launcher.exe. Set EASY_HORIZON to its full path.
  exit /b 1
)

rem The mod id: the id = "..." line in the manifest.
for /f "tokens=2 delims== " %%A in ('findstr /b /c:"id = " horizon-mod.toml') do if not defined MOD_ID set "MOD_ID=%%~A"
if not defined MOD_ID (
  echo Could not read the mod id from horizon-mod.toml.
  exit /b 1
)

cargo horizon-mod build --wasm %*
if errorlevel 1 exit /b %errorlevel%

set "JSON=%TEMP%\just-another-bosses-instances.json"
"%HORIZON%" instance list --json > "%JSON%"
if errorlevel 1 exit /b %errorlevel%
call :instance_home
if not defined INSTANCE_HOME (
  "%HORIZON%" instance create "%INSTANCE_NAME%" >nul
  if errorlevel 1 exit /b %errorlevel%
  "%HORIZON%" instance version "%INSTANCE_ID%" "%HORIZON_VERSION%" >nul
  if errorlevel 1 exit /b %errorlevel%
  "%HORIZON%" instance list --json > "%JSON%"
  if errorlevel 1 exit /b %errorlevel%
  call :instance_home
)
if not defined INSTANCE_HOME (
  echo Could not find the "%INSTANCE_NAME%" instance.
  exit /b 1
)

if not exist "%INSTANCE_HOME%\horizon-mods" mkdir "%INSTANCE_HOME%\horizon-mods"
copy /Y "target\horizon-mod\%MOD_ID%.hmod" "%INSTANCE_HOME%\horizon-mods\%MOD_ID%.hmod" >nul
if errorlevel 1 exit /b %errorlevel%

set "LIST=%INSTANCE_HOME%\horizon-mods.txt"
if not exist "%LIST%" type nul > "%LIST%"
powershell -NoProfile -Command "$p = '%LIST%'; $id = '%MOD_ID%'; $line = 'mod.' + $id + ':true'; $lines = @(Get-Content -LiteralPath $p); $hit = $false; $lines = $lines | ForEach-Object { if ($_ -match ('^mod\.' + [regex]::Escape($id) + ':')) { $hit = $true; $line } else { $_ } }; if (-not $hit) { $lines += $line }; Set-Content -LiteralPath $p -Value $lines -Encoding ASCII"
if errorlevel 1 exit /b %errorlevel%

echo Installed %MOD_ID% into %INSTANCE_NAME% (%INSTANCE_HOME%)
exit /b 0

:instance_home
rem Put the instance's home in INSTANCE_HOME, or leave it empty when it doesn't exist.
set "INSTANCE_HOME="
for /f "usebackq delims=" %%A in (`powershell -NoProfile -Command "$id = '%INSTANCE_ID%'; $i = Get-Content -Raw -LiteralPath '%JSON%' | ConvertFrom-Json | Where-Object { $_.id -eq $id }; if ($i) { $i.home }"`) do set "INSTANCE_HOME=%%A"
exit /b 0
