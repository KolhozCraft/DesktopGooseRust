@echo off
REM Builds the mod. If GOOSE_MODS is set (path to goose's "mods" folder) the dll is copied there.
cargo build --release || exit /b 1
echo.
echo Built: %~dp0target\release\my_mod.dll
if defined GOOSE_MODS (
  if not exist "%GOOSE_MODS%" mkdir "%GOOSE_MODS%"
  copy /Y "%~dp0target\release\my_mod.dll" "%GOOSE_MODS%\" >nul && echo Copied to %GOOSE_MODS%
) else (
  echo Tip: set GOOSE_MODS=C:\path\to\goose\mods  to auto-copy after build.
)
