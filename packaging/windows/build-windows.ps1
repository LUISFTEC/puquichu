# Arma el instalador .exe de Puquichu para Windows (PyInstaller + ffmpeg + Inno Setup).
# Uso (desde la raíz del proyecto):
#   powershell -ExecutionPolicy Bypass -File packaging/windows/build-windows.ps1
# Variables opcionales:
#   $env:PYTHON     = ruta al ejecutable de Python (por defecto: python)
#   $env:FFMPEG_DIR = carpeta que ya contiene ffmpeg.exe y ffprobe.exe
$ErrorActionPreference = "Stop"

$Root = (Resolve-Path (Join-Path $PSScriptRoot "..\..")).Path
Set-Location $Root

$Python = if ($env:PYTHON) { $env:PYTHON } else { "python" }
$CorePy = Get-Content (Join-Path $Root "core.py") -Raw -Encoding UTF8
if ($CorePy -notmatch 'APP_VERSION\s*=\s*"([^"]+)"') {
    throw "No se pudo leer APP_VERSION desde core.py"
}
$Version = $Matches[1]

Write-Host "==> Empaquetando Puquichu $Version (Windows x64) con PyInstaller"
& $Python -m PyInstaller --noconfirm --clean `
    --distpath build/dist --workpath build/work packaging/puquichu.spec
if ($LASTEXITCODE -ne 0) {
    throw "PyInstaller falló con código $LASTEXITCODE"
}

$DistDir = Join-Path $Root "build\dist\puquichu"
$BundledFfmpegDir = Join-Path $DistDir "ffmpeg"
New-Item -ItemType Directory -Force -Path $BundledFfmpegDir | Out-Null

# Obtener ffmpeg.exe y ffprobe.exe (estáticos, sin conflictos de DLL con PyQt6)
$FfmpegSource = $env:FFMPEG_DIR
if (-not $FfmpegSource) {
    $CacheDir = Join-Path $Root "build\ffmpeg-win64"
    $CachedExe = Join-Path $CacheDir "ffmpeg.exe"
    $CachedProbe = Join-Path $CacheDir "ffprobe.exe"
    if (-not ((Test-Path $CachedExe) -and (Test-Path $CachedProbe))) {
        New-Item -ItemType Directory -Force -Path $CacheDir | Out-Null
        $ZipPath = Join-Path $Root "build\ffmpeg-win64.zip"
        $ExtractDir = Join-Path $Root "build\ffmpeg-extract"
        Remove-Item -Recurse -Force -ErrorAction SilentlyContinue $ExtractDir, $ZipPath

        $Urls = @(
            "https://www.gyan.dev/ffmpeg/builds/ffmpeg-release-essentials.zip",
            "https://github.com/BtbN/FFmpeg-Builds/releases/download/latest/ffmpeg-master-latest-win64-gpl.zip"
        )
        $Downloaded = $false
        foreach ($Url in $Urls) {
            try {
                Write-Host "==> Descargando FFmpeg para Windows desde $Url"
                Invoke-WebRequest -Uri $Url -OutFile $ZipPath -UseBasicParsing -TimeoutSec 180
                $Downloaded = $true
                break
            } catch {
                Write-Warning "No se pudo descargar desde $Url : $_"
            }
        }
        if (-not $Downloaded) {
            throw "No se pudo descargar FFmpeg para Windows desde ninguna fuente."
        }

        Write-Host "==> Extrayendo ffmpeg.exe y ffprobe.exe"
        Expand-Archive -Path $ZipPath -DestinationPath $ExtractDir -Force
        $FoundFfmpeg = Get-ChildItem -Path $ExtractDir -Recurse -Filter "ffmpeg.exe" | Select-Object -First 1
        $FoundFfprobe = Get-ChildItem -Path $ExtractDir -Recurse -Filter "ffprobe.exe" | Select-Object -First 1
        if (-not $FoundFfmpeg -or -not $FoundFfprobe) {
            throw "No se encontraron ffmpeg.exe y ffprobe.exe dentro del archivo descargado."
        }
        Copy-Item $FoundFfmpeg.FullName $CachedExe -Force
        Copy-Item $FoundFfprobe.FullName $CachedProbe -Force
        Remove-Item -Recurse -Force -ErrorAction SilentlyContinue $ExtractDir, $ZipPath
    }
    $FfmpegSource = $CacheDir
}

Write-Host "==> Incluyendo ffmpeg.exe y ffprobe.exe en el paquete"
Copy-Item (Join-Path $FfmpegSource "ffmpeg.exe") (Join-Path $BundledFfmpegDir "ffmpeg.exe") -Force
Copy-Item (Join-Path $FfmpegSource "ffprobe.exe") (Join-Path $BundledFfmpegDir "ffprobe.exe") -Force

# Verificaciones previas al instalador
foreach ($Req in @(
    (Join-Path $DistDir "Puquichu.exe"),
    (Join-Path $BundledFfmpegDir "ffmpeg.exe"),
    (Join-Path $BundledFfmpegDir "ffprobe.exe")
)) {
    if (-not (Test-Path $Req)) {
        throw "Falta archivo requerido en el paquete: $Req"
    }
}

# Localizar Inno Setup Compiler (ISCC.exe)
$Iscc = Get-Command "ISCC.exe" -ErrorAction SilentlyContinue
if (-not $Iscc) {
    $Candidates = @(
        "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe",
        "${env:ProgramFiles}\Inno Setup 6\ISCC.exe",
        "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe"
    )
    foreach ($Cand in $Candidates) {
        if (Test-Path $Cand) {
            $Iscc = $Cand
            break
        }
    }
} else {
    $Iscc = $Iscc.Source
}
if (-not $Iscc) {
    throw "No se encontró Inno Setup 6 (ISCC.exe). Instálalo con: winget install JRSoftware.InnoSetup"
}

Write-Host "==> Compilando instalador con Inno Setup ($Iscc)"
& $Iscc "/DAppVersion=$Version" (Join-Path $Root "packaging\windows\puquichu.iss")
if ($LASTEXITCODE -ne 0) {
    throw "Inno Setup falló con código $LASTEXITCODE"
}

$Installer = Join-Path $Root "build\Puquichu-$Version-Setup.exe"
if (-not (Test-Path $Installer)) {
    throw "No se generó el instalador esperado: $Installer"
}
$SizeMb = [Math]::Round((Get-Item $Installer).Length / 1MB, 1)
Write-Host "==> Instalador listo: $Installer ($SizeMb MB)"
