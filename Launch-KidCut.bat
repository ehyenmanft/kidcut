@echo off
title KidCut - 8-Bit Pixel Video Studio (Rust Edition)
cd /d "%~dp0"
if exist "KidCut.exe" (
    start "" "KidCut.exe"
) else (
    echo [ERROR] No se encontro KidCut.exe. Ejecuta package.ps1 para compilar.
    pause
)
