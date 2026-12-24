# Makes the installer and the portable ZIP in dist, after stage.ps1.
param([string]$Version)
$ErrorActionPreference = 'Stop'
Set-Location "$PSScriptRoot/../.."
$makensis = (Get-Command makensis -ErrorAction SilentlyContinue).Source
if (-not $makensis) { $makensis = "${env:ProgramFiles(x86)}\NSIS\makensis.exe" }
& $makensis /V2 /WX /INPUTCHARSET UTF8 "/DVERSION=$Version" packaging/windows/installer.nsi
if ($LASTEXITCODE) { exit 1 }
$zip = "dist/DABoxide-$Version-windows-x64-portable.zip"
Remove-Item $zip -ErrorAction SilentlyContinue
Compress-Archive dist/stage/portable/* $zip -CompressionLevel Optimal
Remove-Item dist/stage -Recurse -Force
Get-ChildItem dist | ForEach-Object { '{0} {1:n1} MB' -f $_.Name, ($_.Length / 1MB) }
