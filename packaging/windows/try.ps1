# Installs, starts and removes DABoxide, and starts the portable version, like people do.
param([string]$Version)
$ErrorActionPreference = 'Stop'
trap { Fail "$_ $($_.ScriptStackTrace)" }
Set-Location "$PSScriptRoot/../.."
function Fail($text) { Write-Host "::error title=Windows::$($text -replace '\r?\n', ' ')"; exit 1 }
function Try-App($program, $log) {
    Start-Process $program -RedirectStandardError $log
    for ($i = 0; $i -lt 60; $i++) {
        Start-Sleep -Milliseconds 500
        $all = Get-Process DABoxide -ErrorAction SilentlyContinue
        $app = $all | Where-Object MainWindowTitle -eq 'DABoxide'
        if ($app) { break }
    }
    if (-not $app) {
        $crash = Get-WinEvent -MaxEvents 1 -ErrorAction SilentlyContinue -FilterHashtable @{
            LogName = 'Application'; ProviderName = 'Application Error'; StartTime = (Get-Date).AddMinutes(-2) }
        Fail ("$program shows no window. Running: $($all.Path -join ' '). " +
            "$(Get-Content $log -Raw -ErrorAction SilentlyContinue) $($crash.Message)")
    }
    $app
}
$work = New-Item -ItemType Directory (Join-Path ([IO.Path]::GetTempPath()) "daboxide-try")

$setup = "dist/DABoxide-$Version-windows-x64-setup.exe"
$folder = "$env:LOCALAPPDATA\Programs\DABoxide"
# Opened by hand, it has to wait for an answer before it does anything.
function Try-Waiting($text) {
    $before = (Get-ChildItem $folder -Recurse -File -ErrorAction SilentlyContinue | Measure-Object).Count
    $running = (Get-Process DABoxide -ErrorAction SilentlyContinue | Measure-Object).Count
    $process = Start-Process $setup -PassThru
    Start-Sleep 8
    $after = (Get-ChildItem $folder -Recurse -File -ErrorAction SilentlyContinue | Measure-Object).Count
    if ($process.HasExited -or $before -ne $after) { Fail "the installer does not ask first ($text)" }
    if ((Get-Process DABoxide -ErrorAction SilentlyContinue | Measure-Object).Count -ne $running) {
        Fail "the installer closes the app without asking ($text)"
    }
    $process | Stop-Process -Force
}
Try-Waiting 'nothing installed'

Start-Process $setup /S -Wait
$menu = "$env:APPDATA\Microsoft\Windows\Start Menu\Programs\DABoxide.lnk"
if (-not (Test-Path $menu)) { Fail 'the start menu has no entry' }
$app = Try-App "$folder\DABoxide.exe" "$work\installed.txt"
if ((Get-Item "$folder\DABoxide.exe").VersionInfo.ProductName -ne 'DABoxide') { Fail 'the program has no name' }
& "$folder\daboxide-cli.exe" --version
if ($LASTEXITCODE) { Fail 'the command line version does not start' }
& "$folder\daboxide-usb.exe" list
if ($LASTEXITCODE) { Fail 'the program for the stick does not start' }

Try-Waiting 'installed and running'

# An update replaces the running app. Files of other programs stay.
Set-Content "$folder\other.txt" 'not from DABoxide'
Start-Process $setup /S -Wait
if (Get-Process -Id $app.Id -ErrorAction SilentlyContinue) { Fail 'the installer does not close the app' }
$null = Try-App "$folder\DABoxide.exe" "$work\updated.txt"
# The uninstaller goes on in a copy of itself.
Start-Process "$folder\uninstall.exe" /S -Wait
for ($i = 0; $i -lt 40 -and (Test-Path "$folder\uninstall.exe"); $i++) { Start-Sleep -Milliseconds 500 }
Start-Sleep 1
$left = (Get-ChildItem $folder -ErrorAction SilentlyContinue).Name -join ' '
if ($left -ne 'other.txt') { Fail "the uninstaller should leave only other.txt, but there is: $left" }
if (Test-Path $menu) { Fail 'the uninstaller leaves the entry in the start menu' }
Remove-Item $folder -Recurse

Expand-Archive "dist/DABoxide-$Version-windows-x64-portable.zip" $work
$top = Get-ChildItem $work -Exclude *.txt
if (($top.Name | Sort-Object) -join ' ' -ne 'DABoxide DABoxide.exe') { Fail "the portable version is untidy: $top" }
$app = Try-App "$work\DABoxide.exe" "$work\portable.txt"
if (-not (Test-Path "$work\DABoxide\DABoxide-data\tray-black.ico")) { Fail 'the portable version keeps its data elsewhere' }
$app | Stop-Process
$size = { param($file) '{0:n1} MB' -f ((Get-Item $file).Length / 1MB) }
Write-Output "::notice title=Windows::installer $(& $size $setup), ZIP $(& $size "dist/DABoxide-$Version-windows-x64-portable.zip"), both start"
