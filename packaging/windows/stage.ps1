# Collects the finished programs in dist/stage: "app" for the installer, and "portable" for
# the ZIP, which has one program and one folder.
param([string]$Binaries = 'target/release')
$ErrorActionPreference = 'Stop'
Set-Location "$PSScriptRoot/../.."
$stage = 'dist/stage'
Remove-Item $stage -Recurse -Force -ErrorAction SilentlyContinue
$app = New-Item -ItemType Directory "$stage/app"

foreach ($name in 'DABoxide', 'daboxide-cli', 'daboxide-usb') { Copy-Item "$Binaries/$name.exe" $app }
Copy-Item "$Binaries/*.dll", "$Binaries/*.pri" $app
Copy-Item "$Binaries/Microsoft.UI.Xaml" $app -Recurse
Copy-Item LICENSE "$app/LICENSE.txt"
if (Test-Path target/licences.html) { Copy-Item target/licences.html $app }

# The toolkit's own texts, in the languages that DABoxide has.
$languages = (Get-ChildItem crates/i18n/locales -Directory).Name + 'nb'
Get-ChildItem $Binaries -Directory | Where-Object {
    (Test-Path "$($_.FullName)/*.mui") -and ($_.Name -split '-')[0] -in $languages
} | ForEach-Object { Copy-Item $_.FullName $app -Recurse }

$portable = New-Item -ItemType Directory "$stage/portable"
Copy-Item "$Binaries/daboxide-starter.exe" "$portable/DABoxide.exe"
Copy-Item $app "$portable/DABoxide" -Recurse
# Settings stay in this folder instead of the user's profile.
$data = New-Item -ItemType Directory "$portable/DABoxide/DABoxide-data"
Set-Content "$data/README.txt" 'DABoxide keeps your stations and settings here.'
'{0:n0} MB, {1} files' -f ((Get-ChildItem $app -Recurse -File | Measure-Object Length -Sum).Sum / 1MB), (Get-ChildItem $app -Recurse -File).Count

# What the uninstaller removes. It must not touch anything else in its folder.
$root = $app.FullName.Length + 1
$files = Get-ChildItem $app -Recurse -File | ForEach-Object { 'Delete "$INSTDIR\' + $_.FullName.Substring($root) + '"' }
$folders = Get-ChildItem $app -Recurse -Directory | Sort-Object { $_.FullName.Length } -Descending |
    ForEach-Object { 'RMDir "$INSTDIR\' + $_.FullName.Substring($root) + '"' }
Set-Content "$stage/files.nsh" (@($files) + @($folders))
