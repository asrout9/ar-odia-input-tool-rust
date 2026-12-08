# AR Odia Input Tool - Windows Release & Installer Build Script
# Builds odia-desktop, odia-cli, and 64-bit TSF DLL (ar_odia_tsf.dll),
# optionally builds 32-bit TSF DLL (ar_odia_tsf32.dll) if a 32-bit target is installed,
# stages portable binaries in bin\, and builds dist\AR_Odia_Input_Tool_Setup_v1.0.0.exe via NSIS.

param(
    [switch]$NoBuild,
    [switch]$PortableOnly
)

$ErrorActionPreference = "Stop"

$ScriptDir = Split-Path -Parent $MyInvocation.MyCommand.Definition
$RootDir = Split-Path -Parent $ScriptDir
$Version = "1.0.0"

$TargetDir = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $RootDir "target" }
$BinDir = Join-Path $RootDir "bin"
$DistDir = Join-Path $RootDir "dist"
$StageDir = Join-Path $DistDir "stage-windows"
$OutInstaller = Join-Path $DistDir "AR_Odia_Input_Tool_Setup_v$Version.exe"
$IconFile = Join-Path $RootDir "crates\odia-desktop\icons\icon.ico"
$NsiScript = Join-Path $RootDir "packaging\windows\installer.nsi"

Write-Host "==> Project:   $RootDir" -ForegroundColor Cyan
Write-Host "==> Target:    $TargetDir" -ForegroundColor Cyan
Write-Host "==> Installer: $OutInstaller" -ForegroundColor Cyan
Write-Host ""

Push-Location $RootDir
try {
    $ReleaseDir = Join-Path $TargetDir "release"

    if (-not $NoBuild) {
        Write-Host "[1/4] Building 64-bit Windows crates (odia-core, odia-cli, odia-tsf, odia-desktop)..." -ForegroundColor Cyan
        cargo build --release -p odia-core -p odia-cli -p odia-tsf
        if ($LASTEXITCODE -ne 0) { throw "64-bit workspace build failed" }
        cargo build --release -p odia-desktop --features custom-protocol
        if ($LASTEXITCODE -ne 0) { throw "odia-desktop release build failed" }
    } else {
        Write-Host "[1/4] Skipping 64-bit cargo build (-NoBuild)..." -ForegroundColor Yellow
    }

    $DesktopExe = Join-Path $ReleaseDir "odia-desktop.exe"
    $CliExe = Join-Path $ReleaseDir "odia-cli.exe"
    $TsfDll = Join-Path $ReleaseDir "ar_odia_tsf.dll"
    $WebView2Dll = Join-Path $ReleaseDir "WebView2Loader.dll"
    $BundleFile = Join-Path $RootDir "data\odia_bundle.bin"

    foreach ($req in @($DesktopExe, $CliExe, $TsfDll, $BundleFile)) {
        if (-not (Test-Path $req)) {
            throw "Required build artifact not found: $req"
        }
    }

    # Optional 32-bit TSF DLL for legacy 32-bit Windows applications
    $Tsf32Dll = $null
    $InstalledTargets = (& cmd /c "rustup target list --installed 2>nul") -join "`n"
    if ($InstalledTargets -match "i686-pc-windows-msvc") {
        if (-not $NoBuild) {
            Write-Host "[2/4] Building 32-bit TSF COM Server (i686-pc-windows-msvc)..." -ForegroundColor Cyan
            cargo build -p odia-tsf --release --target i686-pc-windows-msvc
            if ($LASTEXITCODE -ne 0) { throw "32-bit odia-tsf (msvc) build failed" }
        }
        $Candidate32 = Join-Path $TargetDir "i686-pc-windows-msvc\release\ar_odia_tsf.dll"
        if (Test-Path $Candidate32) { $Tsf32Dll = $Candidate32 }
    } elseif ($InstalledTargets -match "i686-pc-windows-gnu") {
        if (-not $NoBuild) {
            Write-Host "[2/4] Building 32-bit TSF COM Server (i686-pc-windows-gnu)..." -ForegroundColor Cyan
            $Self32 = "$env:USERPROFILE\.rustup\toolchains\stable-i686-pc-windows-gnu\lib\rustlib\i686-pc-windows-gnu\lib\self-contained"
            $PrevRustFlags = $env:RUSTFLAGS
            try {
                if (Test-Path $Self32) {
                    $env:RUSTFLAGS = "-L native=$Self32 -C link-arg=-m32 -C link-arg=-Wl,--kill-at -C link-self-contained=yes"
                } else {
                    $env:RUSTFLAGS = "-C link-arg=-m32 -C link-arg=-Wl,--kill-at"
                }
                cargo build -p odia-tsf --release --target i686-pc-windows-gnu
                if ($LASTEXITCODE -ne 0) { throw "32-bit odia-tsf (gnu) build failed" }
            } finally {
                $env:RUSTFLAGS = $PrevRustFlags
            }
        }
        $Candidate32 = Join-Path $TargetDir "i686-pc-windows-gnu\release\ar_odia_tsf.dll"
        if (Test-Path $Candidate32) { $Tsf32Dll = $Candidate32 }
    } else {
        Write-Host "[2/4] Skipping optional 32-bit TSF DLL (no i686-pc-windows-* target installed)." -ForegroundColor Yellow
    }

    Write-Host "[3/4] Staging portable binaries (bin\) and installer payload (dist\stage-windows\)..." -ForegroundColor Cyan
    foreach ($dir in @($BinDir, (Join-Path $BinDir "data"), $DistDir)) {
        New-Item -ItemType Directory -Force -Path $dir | Out-Null
    }
    if (Test-Path $StageDir) {
        Remove-Item -Path $StageDir -Recurse -Force
    }
    New-Item -ItemType Directory -Force -Path $StageDir | Out-Null
    New-Item -ItemType Directory -Force -Path (Join-Path $StageDir "data") | Out-Null
    New-Item -ItemType Directory -Force -Path (Join-Path $StageDir "scripts") | Out-Null

    # Stage into bin\ (portable)
    Copy-Item $DesktopExe (Join-Path $BinDir "ar_odia_app.exe") -Force
    Copy-Item $CliExe (Join-Path $BinDir "odia-cli.exe") -Force
    Copy-Item $TsfDll (Join-Path $BinDir "ar_odia_tsf.dll") -Force
    if (Test-Path $WebView2Dll) {
        Copy-Item $WebView2Dll (Join-Path $BinDir "WebView2Loader.dll") -Force
    }
    if ($Tsf32Dll) {
        Copy-Item $Tsf32Dll (Join-Path $BinDir "ar_odia_tsf32.dll") -Force
    }
    Copy-Item $BundleFile (Join-Path $BinDir "data\odia_bundle.bin") -Force

    # Stage into dist\stage-windows\ (installer payload)
    Copy-Item $DesktopExe (Join-Path $StageDir "ar_odia_app.exe") -Force
    Copy-Item $CliExe (Join-Path $StageDir "odia-cli.exe") -Force
    Copy-Item $TsfDll (Join-Path $StageDir "ar_odia_tsf.dll") -Force
    if (Test-Path $WebView2Dll) {
        Copy-Item $WebView2Dll (Join-Path $StageDir "WebView2Loader.dll") -Force
    }
    if ($Tsf32Dll) {
        Copy-Item $Tsf32Dll (Join-Path $StageDir "ar_odia_tsf32.dll") -Force
    }
    Copy-Item $BundleFile (Join-Path $StageDir "data\odia_bundle.bin") -Force
    Copy-Item (Join-Path $RootDir "scripts\install_tsf.bat") (Join-Path $StageDir "scripts\install_tsf.bat") -Force
    Copy-Item (Join-Path $RootDir "scripts\uninstall_tsf.bat") (Join-Path $StageDir "scripts\uninstall_tsf.bat") -Force
    Copy-Item (Join-Path $RootDir "USER_GUIDE.md") (Join-Path $StageDir "USER_GUIDE.md") -Force
    Copy-Item (Join-Path $RootDir "README.md") (Join-Path $StageDir "README.md") -Force

    if ($PortableOnly) {
        Write-Host "[4/4] Portable staging complete (-PortableOnly)." -ForegroundColor Green
        return
    }

    Write-Host "[4/4] Compiling NSIS Windows installer..." -ForegroundColor Cyan
    $MakensisPath = $null
    $MakensisCmd = Get-Command "makensis.exe" -ErrorAction SilentlyContinue
    if ($MakensisCmd) {
        $MakensisPath = $MakensisCmd.Source
    } elseif (Test-Path "C:\Program Files (x86)\NSIS\makensis.exe") {
        $MakensisPath = "C:\Program Files (x86)\NSIS\makensis.exe"
    } elseif (Test-Path "C:\Program Files\NSIS\makensis.exe") {
        $MakensisPath = "C:\Program Files\NSIS\makensis.exe"
    } else {
        $TauriNsis = Get-ChildItem -Path (Join-Path $env:LOCALAPPDATA "tauri\NSIS") -Filter "makensis.exe" -Recurse -ErrorAction SilentlyContinue | Select-Object -First 1
        if ($TauriNsis) {
            $MakensisPath = $TauriNsis.FullName
        } else {
            throw "makensis.exe (NSIS) not found. Install NSIS or run Tauri bundler once."
        }
    }

    & $MakensisPath `
        "/DAPP_VERSION=$Version" `
        "/DSTAGE_DIR=$StageDir" `
        "/DOUT_FILE=$OutInstaller" `
        "/DICON_FILE=$IconFile" `
        $NsiScript
    if ($LASTEXITCODE -ne 0) { throw "makensis failed with exit code $LASTEXITCODE" }

    Remove-Item -Path $StageDir -Recurse -Force -ErrorAction SilentlyContinue

    $InstallerItem = Get-Item $OutInstaller
    Write-Host ""
    Write-Host "==> DONE!" -ForegroundColor Green
    Write-Host "    Installer: $($InstallerItem.FullName)" -ForegroundColor Green
    Write-Host "    Size:      $([math]::Round($InstallerItem.Length / 1MB, 2)) MB" -ForegroundColor Green
} finally {
    Pop-Location
}
