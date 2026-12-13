param([switch]$Uninstall)

$AppName = 'MinecraftServerStudio'
$InstallDir = 'C:\Program Files\MinecraftServerStudio'
$ExeName = 'minecraftserverstudiorust.exe'
$SourceExe = Join-Path $PSScriptRoot "target\release\$ExeName"
$StartFolder = Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs'
$Shortcut = Join-Path $StartFolder 'Minecraft Server Studio.lnk'

if ($Uninstall) {
    Get-Process $ExeName.Replace('.exe','') -ErrorAction SilentlyContinue |
        Stop-Process -Force

    Remove-Item -LiteralPath $Shortcut -Force -ErrorAction SilentlyContinue
    Remove-Item -LiteralPath $InstallDir -Recurse -Force -ErrorAction SilentlyContinue
    Write-Host 'Minecraft Server Studio removed.'
    exit 0
}

if (-not (Test-Path $SourceExe)) {
    throw "Built executable not found: $SourceExe"
}

$SourceWebView2Loader = Join-Path $PSScriptRoot 'target\release\WebView2Loader.dll'
if (-not (Test-Path $SourceWebView2Loader)) {
    throw "WebView2Loader.dll not found: $SourceWebView2Loader. Run build.ps1 first."
}

New-Item -ItemType Directory -Force $InstallDir | Out-Null
Copy-Item -LiteralPath $SourceExe -Destination (Join-Path $InstallDir $ExeName) -Force
Copy-Item -LiteralPath $SourceWebView2Loader -Destination (Join-Path $InstallDir 'WebView2Loader.dll') -Force

$ws = New-Object -ComObject WScript.Shell
$link = $ws.CreateShortcut($Shortcut)
$link.TargetPath = Join-Path $InstallDir $ExeName
$link.WorkingDirectory = $InstallDir
$link.Description = 'Create and manage Minecraft Java servers'
$link.Save()

Write-Host "Installed to $InstallDir"
Write-Host "Start Menu: $Shortcut"
