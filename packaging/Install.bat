@echo off
setlocal
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0Install.ps1" %*
if errorlevel 1 (
    echo.
    echo DriftDock installation failed. See message above.
    pause
    exit /b 1
)
timeout /t 3 /nobreak >nul
