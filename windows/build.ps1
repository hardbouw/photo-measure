# Builds the Windows app, on Windows: needs Rust (x86_64-pc-windows-msvc) and the Visual Studio C++ build tools.
#   powershell -ExecutionPolicy Bypass -File windows\build.ps1
# Runs the tests, then writes releases\windows\PhotoMeasure-<version>-windows-x64.exe
$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
$target = 'x86_64-pc-windows-msvc'
function Run { param([string]$exe, [string[]]$a) & $exe @a; if ($LASTEXITCODE) { throw "$exe failed ($LASTEXITCODE)" } }

# files.rs uses only the standard library, so its tests build in seconds, without Tauri
New-Item -ItemType Directory -Force target | Out-Null
Run rustc @('--edition', '2021', '--test', '-A', 'dead_code', 'src/files.rs', '-o', 'target/files-test.exe')
Run '.\target\files-test.exe' @('--quiet')

Run cargo @('build', '--release', '--locked', '--target', $target)
$version = (Select-String -Path Cargo.toml -Pattern '^version = "(\d+\.\d+(\.[1-9]\d*)?)').Matches[0].Groups[1].Value
$out = '..\releases\windows'
New-Item -ItemType Directory -Force $out | Out-Null
Remove-Item "$out\PhotoMeasure-*.exe" -ErrorAction SilentlyContinue
Copy-Item "target\$target\release\PhotoMeasure.exe" "$out\PhotoMeasure-$version-windows-x64.exe"
Get-ChildItem $out | Format-Table Name, Length
