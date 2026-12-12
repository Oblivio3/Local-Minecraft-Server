param([switch]$KeepServerFiles)

$ErrorActionPreference = 'Stop'
$AppName = 'minecraftserverstudiorust'
$InstallDir = 'C:\Program Files\MinecraftServerStudio'
$Shortcut = Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs\Minecraft Server Studio.lnk'

Get-Process $AppName -ErrorAction SilentlyContinue |
    Stop-Process -Force -ErrorAction SilentlyContinue

Remove-Item -LiteralPath $Shortcut -Force -ErrorAction SilentlyContinue
Remove-Item -LiteralPath $InstallDir -Recurse -Force -ErrorAction SilentlyContinue

if (-not $KeepServerFiles) {
    $ServerDir = Join-Path $env:USERPROFILE 'servers'
    if (Test-Path $ServerDir) {
        Write-Warning "Server files remain at $ServerDir"
    }
}

Write-Host 'Minecraft Server Studio has been uninstalled.'
