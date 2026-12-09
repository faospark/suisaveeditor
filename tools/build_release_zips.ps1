$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent $PSScriptRoot
Set-Location $Root

$ReleaseDir = Join-Path $Root "release"
$StagingRust = Join-Path $ReleaseDir "_stage_rust"

New-Item -ItemType Directory -Force -Path $ReleaseDir | Out-Null

Write-Host "`nBuilding Bright Shield (Suikoden II) release binary..." -ForegroundColor Cyan
cargo build --release --bin BrightShield

if (Test-Path $StagingRust) { Remove-Item -Recurse -Force $StagingRust }
New-Item -ItemType Directory -Force -Path $StagingRust | Out-Null

Copy-Item (Join-Path $Root "target\release\BrightShield.exe") (Join-Path $StagingRust "BrightShield.exe")
Copy-Item (Join-Path $Root "crates\brightshield\README.txt") (Join-Path $StagingRust "README.txt")
Copy-Item (Join-Path $Root "assets\fonts\OFL.txt") (Join-Path $StagingRust "OFL.txt")
Copy-Item (Join-Path $Root "assets\fonts\LICENSE-APACHE.txt") (Join-Path $StagingRust "LICENSE-APACHE.txt")

$RustZip = Join-Path $ReleaseDir "BrightShield-win64.zip"
if (Test-Path $RustZip) { Remove-Item -Force $RustZip }
Compress-Archive -Path (Join-Path $StagingRust "*") -DestinationPath $RustZip -CompressionLevel Optimal
Remove-Item -Recurse -Force $StagingRust
Write-Host "  Created: $RustZip ($(([math]::Round((Get-Item $RustZip).Length / 1MB, 2))) MB)" -ForegroundColor Green
