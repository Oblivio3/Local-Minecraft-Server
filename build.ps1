$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot

$cargoCommand = Get-Command cargo -ErrorAction SilentlyContinue
$cargoExe = if ($cargoCommand) { $cargoCommand.Source } else { Join-Path $env:USERPROFILE '.cargo\bin\cargo.exe' }
if (-not (Test-Path $cargoExe)) {
    throw 'Rust/Cargo is not available. Install Rust or add cargo to PATH.'
}

& $cargoExe build --release
if ($LASTEXITCODE -ne 0) {
    throw "cargo build failed with exit code $LASTEXITCODE"
}

$loaderCandidates = Get-ChildItem -Path (Join-Path $PSScriptRoot 'target\release\build\webview2-com-sys\*\out\x64\WebView2Loader.dll') -File -ErrorAction SilentlyContinue
$loader = $loaderCandidates | Select-Object -First 1
if (-not $loader) {
    throw 'The x64 WebView2Loader.dll build output was not found.'
}
Copy-Item -LiteralPath $loader.FullName -Destination (Join-Path $PSScriptRoot 'target\release\WebView2Loader.dll') -Force

$exe = Join-Path $PSScriptRoot 'target\release\minecraftserverstudiorust.exe'
if (-not (Test-Path $exe)) {
    throw "Build output not found: $exe"
}

Write-Host "Built: $exe"
Write-Host "WebView2 loader: $(Join-Path $PSScriptRoot 'target\release\WebView2Loader.dll')"
