$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot

if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    throw 'Rust/Cargo is not available on PATH.'
}

cargo build --release

$exe = Join-Path $PSScriptRoot 'target\release\minecraftserverstudiorust.exe'
if (-not (Test-Path $exe)) {
    throw "Build output not found: $exe"
}

Write-Host "Built: $exe"
