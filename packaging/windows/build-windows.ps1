# Arma el instalador .exe de Puquichu en Rust para Windows (Cargo + ffmpeg + yt-dlp + Inno Setup).
# Uso (desde la raíz del proyecto):
#   powershell -ExecutionPolicy Bypass -File packaging/windows/build-windows.ps1
$ErrorActionPreference = "Stop"

$Root = (Resolve-Path (Join-Path $PSScriptRoot "..\..")).Path
Set-Location $Root

$CargoToml = Get-Content (Join-Path $Root "Cargo.toml") -Raw -Encoding UTF8
if ($CargoToml -notmatch 'version\s*=\s*"([^"]+)"') {
    throw "No se pudo leer version desde Cargo.toml"
}
$Version = $Matches[1]

Write-Host "==> Compilando Puquichu $Version (Windows x64) en Rust (--release)"
cargo build --release
if ($LASTEXITCODE -ne 0) {
    throw "cargo build --release falló con código $LASTEXITCODE"
}

$DistDir = Join-Path $Root "build\dist\puquichu"
Remove-Item -Recurse -Force -ErrorAction SilentlyContinue $DistDir
New-Item -ItemType Directory -Force -Path $DistDir | Out-Null
New-Item -ItemType Directory -Force -Path (Join-Path $DistDir "assets") | Out-Null
$BundledFfmpegDir = Join-Path $DistDir "ffmpeg"
New-Item -ItemType Directory -Force -Path $BundledFfmpegDir | Out-Null

Copy-Item (Join-Path $Root "target\release\puquichu.exe") (Join-Path $DistDir "Puquichu.exe") -Force
Copy-Item (Join-Path $Root "assets\*") (Join-Path $DistDir "assets\") -Force

# Descargar yt-dlp.exe independiente
$YtdlpExe = Join-Path $DistDir "yt-dlp.exe"
Write-Host "==> Descargando yt-dlp.exe oficial"
Invoke-WebRequest -Uri "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp.exe" `
    -OutFile $YtdlpExe -UseBasicParsing -TimeoutSec 120

# Obtener ffmpeg.exe y ffprobe.exe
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

Copy-Item (Join-Path $FfmpegSource "ffmpeg.exe") (Join-Path $BundledFfmpegDir "ffmpeg.exe") -Force
Copy-Item (Join-Path $FfmpegSource "ffprobe.exe") (Join-Path $BundledFfmpegDir "ffprobe.exe") -Force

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
    throw "No se encontró Inno Setup 6 (ISCC.exe)."
}

Write-Host "==> Compilando instalador con Inno Setup ($Iscc)"
& $Iscc "/DAppVersion=$Version" (Join-Path $Root "packaging\windows\puquichu.iss")
if ($LASTEXITCODE -ne 0) {
    throw "Inno Setup falló con código $LASTEXITCODE"
}

$Installer = Join-Path $Root "build\Puquichu-$Version-Setup.exe"
$SizeMb = [Math]::Round((Get-Item $Installer).Length / 1MB, 1)
Write-Host "==> Instalador listo: $Installer ($SizeMb MB)"
