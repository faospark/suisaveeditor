$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent $PSScriptRoot
Set-Location $Root

$ReleaseDir = Join-Path $Root "release"
New-Item -ItemType Directory -Force -Path $ReleaseDir | Out-Null

function Package-Editor {
    param(
        [string]$DisplayName,
        [string]$BinName,
        [string]$ReadmeRelPath,
        [string]$ZipName
    )

    Write-Host "`nBuilding $DisplayName release binary..." -ForegroundColor Cyan
    cargo build --release --bin $BinName

    $Stage = Join-Path $ReleaseDir "_stage_$BinName"
    if (Test-Path $Stage) { Remove-Item -Recurse -Force $Stage }
    New-Item -ItemType Directory -Force -Path $Stage | Out-Null

    Copy-Item (Join-Path $Root "target\release\$BinName.exe") (Join-Path $Stage "$BinName.exe")
    Copy-Item (Join-Path $Root $ReadmeRelPath) (Join-Path $Stage "README.txt")
    Copy-Item (Join-Path $Root "assets\fonts\OFL.txt") (Join-Path $Stage "OFL.txt")
    Copy-Item (Join-Path $Root "assets\fonts\LICENSE-APACHE.txt") (Join-Path $Stage "LICENSE-APACHE.txt")

    $ZipPath = Join-Path $ReleaseDir $ZipName
    if (Test-Path $ZipPath) { Remove-Item -Force $ZipPath }
    Compress-Archive -Path (Join-Path $Stage "*") -DestinationPath $ZipPath -CompressionLevel Optimal
    Remove-Item -Recurse -Force $Stage
    Write-Host "  Created: $ZipPath ($(([math]::Round((Get-Item $ZipPath).Length / 1MB, 2))) MB)" -ForegroundColor Green
}

Package-Editor -DisplayName "Bright Shield (Suikoden II)" -BinName "BrightShield" -ReadmeRelPath "crates\brightshield\README.txt" -ZipName "BrightShield-win64.zip"
Package-Editor -DisplayName "Soul Eater (Suikoden I)" -BinName "SoulEater" -ReadmeRelPath "crates\souleater\README.txt" -ZipName "SoulEater-win64.zip"
