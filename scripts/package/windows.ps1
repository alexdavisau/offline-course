# Windows: a per-user .msi and a .zip into dist\<version>\. Runs on a Windows CI runner (Task 12);
# not run on Linux. Usage: pwsh scripts/package/windows.ps1 [-Runtime <dir>]
# The Python sandbox runtime is -Runtime, else $env:PYTHON_WASI_RUNTIME, else
# third_party/python-wasi/runtime. Needs: Rust (x86_64-pc-windows-msvc) and the WiX CLI v4 or
# later (`dotnet tool install --global wix`).
param([string]$Runtime = $(if ($env:PYTHON_WASI_RUNTIME) { $env:PYTHON_WASI_RUNTIME } else { 'third_party/python-wasi/runtime' }))
$ErrorActionPreference = 'Stop'
Set-Location (Join-Path $PSScriptRoot '..\..')
$version = (Select-String -Path Cargo.toml -Pattern '^version = "(.*)"' | Select-Object -First 1).Matches.Groups[1].Value
$out = Join-Path (Get-Location) "dist\$version"
New-Item -ItemType Directory -Force $out | Out-Null
$runtimeDir = (Resolve-Path $Runtime).Path
if (-not (Test-Path (Join-Path $runtimeDir 'python.wasm'))) { throw "no python.wasm in $runtimeDir" }

cargo build --release --locked --bin trainer --target x86_64-pc-windows-msvc
if ($LASTEXITCODE -ne 0) { throw 'cargo build failed' }
$exe = (Resolve-Path 'target\x86_64-pc-windows-msvc\release\trainer.exe').Path

# zip: trainer.exe with python-wasi\runtime and modules beside it (the lookups).
$zipName = "trainer-$version-windows-x86_64"
$stage = Join-Path ([System.IO.Path]::GetTempPath()) ([System.Guid]::NewGuid().ToString())
New-Item -ItemType Directory -Force (Join-Path $stage "$zipName\python-wasi") | Out-Null
Copy-Item $exe (Join-Path $stage "$zipName\trainer.exe")
Copy-Item $runtimeDir (Join-Path $stage "$zipName\python-wasi\runtime") -Recurse
Copy-Item (Resolve-Path modules).Path (Join-Path $stage "$zipName\modules") -Recurse
# Collect first, deepest paths first, so nothing is deleted while it is being listed.
$junk = @(Get-ChildItem (Join-Path $stage "$zipName\modules") -Recurse -Force | Where-Object { $_.Name -in @('__pycache__', '.progress.json') -or $_.Extension -eq '.pyc' } | Sort-Object { $_.FullName.Length } -Descending)
foreach ($j in $junk) { if (Test-Path -LiteralPath $j.FullName) { Remove-Item -LiteralPath $j.FullName -Recurse -Force -ErrorAction Stop } }
Copy-Item LICENSE, README.md (Join-Path $stage $zipName)
$zip = Join-Path $out "$zipName.zip"
if (Test-Path $zip) { Remove-Item $zip }
Compress-Archive -Path (Join-Path $stage $zipName) -DestinationPath $zip

# msi: per-user. WiX v4's `wix build` runs no ICE validation (that is `wix msi validate`, which
# this script does not run), so it takes no -sice switch: ci-measure-2 failed on
# "WIX0118: Additional argument '-sice' was unexpected". ICE38 and ICE64 (per-user registry key
# paths, directory clean-up) would not matter for a plain copy-in install anyway.
# The modules are the zip's staged copy, already stripped of __pycache__, *.pyc and .progress.json.
# The .wixpdb (WiX's debug file, written beside the msi by default) is for building, never for
# shipping: -pdb puts it in the stage, which is deleted, and any left in dist is removed, so it
# reaches neither the release nor SHA256SUMS (0.10.0 shipped one).
$modulesDir = Join-Path $stage "$zipName\modules"
$msi = Join-Path $out "trainer-$version-windows-x86_64.msi"
wix build packaging\trainer.wxs -arch x64 -d "Version=$version" -d "ExeFile=$exe" -d "RuntimeDir=$runtimeDir" -d "ModulesDir=$modulesDir" -pdb (Join-Path $stage 'trainer.wixpdb') -o $msi
$wixExit = $LASTEXITCODE
Remove-Item $stage -Recurse -Force
if ($wixExit -ne 0) { throw 'wix build failed' }
Get-ChildItem $out -Filter '*.wixpdb' | Remove-Item -Force
Get-ChildItem $out | Format-Table Name, Length
