@echo off
cd /d "%~dp0"
if exist "%USERPROFILE%\.cargo\bin" set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"
if not exist "target\release\desk-menu.exe" (
    echo Building Desk Menu, please wait...
    cargo build --release
    if errorlevel 1 pause
)
start "" "target\release\desk-menu.exe"
