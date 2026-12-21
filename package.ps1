# KidCut Windows Packaging Script (Rust Native Edition)
Write-Host "==================================================" -ForegroundColor Yellow
Write-Host "  KIDCUT - EMPAQUETADOR DE PRODUCCION WINDOWS (RUST)" -ForegroundColor Cyan
Write-Host "==================================================" -ForegroundColor Yellow

$baseDir = $PSScriptRoot
Set-Location $baseDir

# 1. Compilar Frontend con Vite
Write-Host "`n[1/4] Compilando frontend web (Vite)..." -ForegroundColor Green
& npm run build
if ($LASTEXITCODE -ne 0) {
    Write-Error "Fallo la compilacion de Vite."
    exit 1
}

# 2. Compilar binarios nativos Rust (kidcut.exe + kidnoez.exe)
Write-Host "`n[2/4] Compilando binarios nativos Rust (release)..." -ForegroundColor Green
Push-Location (Join-Path $baseDir "kidcut-rs")
& cargo build --release
$cargoExit = $LASTEXITCODE
Pop-Location
if ($cargoExit -ne 0) {
    Write-Error "Fallo la compilacion de Rust."
    exit 1
}

# 3. Preparar carpeta de distribucion Portable
Write-Host "`n[3/4] Preparando carpeta de distribucion 'release\KidCut-Windows'..." -ForegroundColor Green
$releaseDir = Join-Path $baseDir "release\KidCut-Windows"
if (Test-Path $releaseDir) {
    Remove-Item $releaseDir -Recurse -Force
}
New-Item -ItemType Directory -Path $releaseDir -Force | Out-Null

# Copiar ejecutables nativos y recursos necesarios
Copy-Item (Join-Path $baseDir "kidcut-rs\target\release\kidcut.exe") (Join-Path $releaseDir "KidCut.exe") -Force
if (Test-Path (Join-Path $baseDir "voz\KidNoez.exe")) {
    Copy-Item (Join-Path $baseDir "voz\KidNoez.exe") (Join-Path $releaseDir "KidNoez.exe") -Force
} else {
    Copy-Item (Join-Path $baseDir "kidcut-rs\target\release\kidnoez.exe") (Join-Path $releaseDir "KidNoez.exe") -Force
}
Copy-Item (Join-Path $baseDir "icon.ico") $releaseDir -Force
Copy-Item (Join-Path $baseDir "dist") $releaseDir -Recurse -Force
Copy-Item (Join-Path $baseDir "public") $releaseDir -Recurse -Force
Copy-Item (Join-Path $baseDir "runtime") $releaseDir -Recurse -Force

# Crear archivo LEEME.txt de instrucciones
$readmeLines = @(
    "====================================================================",
    "     * KIDCUT - 8-BIT RETRO PIXEL VIDEO STUDIO (RUST EDITION) *",
    "====================================================================",
    "",
    "COMO EJECUTAR:",
    "1. Haz doble clic sobre 'KidCut.exe'.",
    "2. Se abrira automaticamente la barra flotante de grabacion y el",
    "   editor en tu navegador en modo aplicacion.",
    "3. Incluye 'KidNoez.exe' (CLI de EQ de 5 bandas y analisis de voz).",
    "",
    "REQUISITOS DEL SISTEMA:",
    "- Windows 10 u 11 (64-bit)",
    "- No requiere .NET Framework, Node.js ni Electron.",
    "- No requiere permisos de Administrador.",
    "",
    "====================================================================",
    "               Desarrollado para KidCut Studios",
    "===================================================================="
)
$readmeLines | Out-File -FilePath (Join-Path $releaseDir "LEEME.txt") -Encoding UTF8

# 4. Crear archivo ZIP portable
Write-Host "`n[4/4] Comprimiendo paquete ZIP 'release\KidCut-v1.0-Windows-Portable.zip'..." -ForegroundColor Green
$zipPath = Join-Path $baseDir "release\KidCut-v1.0-Windows-Portable.zip"
if (Test-Path $zipPath) {
    Remove-Item $zipPath -Force
}
Compress-Archive -Path "$releaseDir\*" -DestinationPath $zipPath -Force

Write-Host "`n==================================================" -ForegroundColor Yellow
Write-Host "  EMPAQUETADO COMPLETADO EXITOSAMENTE" -ForegroundColor Green
Write-Host "  KidCut.exe (Rust):   $releaseDir\KidCut.exe" -ForegroundColor White
Write-Host "  KidNoez.exe (Rust):  $releaseDir\KidNoez.exe" -ForegroundColor White
Write-Host "  Archivo ZIP:         $zipPath" -ForegroundColor White
Write-Host "==================================================" -ForegroundColor Yellow
