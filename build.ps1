param([switch]$Offline, [switch]$Test)
$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
function Invoke-Checked([string]$Tool, [string[]]$Arguments) {
    & $Tool @Arguments
    if ($LASTEXITCODE -ne 0) { throw "$Tool failed ($LASTEXITCODE)" }
}
if (Test-Path .cargo\bin\cargo.exe) {
    $env:RUSTUP_HOME = "$PSScriptRoot\.rustup"
    $env:CARGO_HOME = "$PSScriptRoot\.cargo"
    $env:PATH = "$env:CARGO_HOME\bin;$env:PATH"
}
$env:CARGO_PROFILE_RELEASE_LTO = 'off'
$env:CARGO_PROFILE_RELEASE_OPT_LEVEL = '1'
$env:CARGO_PROFILE_RELEASE_CODEGEN_UNITS = '16'
# Keep the checkout and Cargo cache paths out of Rust panic messages in distributed builds.
$flagsForRust = @()
if ($env:CARGO_ENCODED_RUSTFLAGS) {
    $flagsForRust += $env:CARGO_ENCODED_RUSTFLAGS.Split([char]31)
} elseif ($env:RUSTFLAGS) {
    $flagsForRust += $env:RUSTFLAGS -split '\s+'
}
$flagsForRust += '-Ctarget-feature=+crt-static'
if ($env:USERPROFILE) { $flagsForRust += "--remap-path-prefix=$env:USERPROFILE=/build/home" }
if ($env:CARGO_HOME) { $flagsForRust += "--remap-path-prefix=$env:CARGO_HOME=/build/cargo" }
$flagsForRust += "--remap-path-prefix=$PSScriptRoot=/build/RustShell"
$env:CARGO_ENCODED_RUSTFLAGS = $flagsForRust -join [char]31
$flags = @('--locked','--release')
if ($Offline) { $flags += '--offline' }
$wr = @('--manifest-path','sources/WinRust/Cargo.toml','-p','rust-explorer','-p','rtaskmgr-win32')
$sm = @('--manifest-path','sources/smooth/Cargo.toml')
Invoke-Checked cargo (@('build')+$flags+$sm+@('-p','smooth-shell'))
if ($Test) {
    Invoke-Checked cargo (@('test')+$flags+$sm+@('--workspace','--no-fail-fast'))
    Invoke-Checked cargo (@('test')+$flags+$wr+@('--','--test-threads=1'))
}
$dest = "$PSScriptRoot\RustShell-0.5.0-Expressive"
New-Item -ItemType Directory -Force "$dest\licenses" | Out-Null
$targetDir = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $PSScriptRoot "sources\smooth\target" }
Copy-Item (Join-Path $targetDir "release\RustShell.exe") "$dest\RustShell.exe"
Copy-Item sources\WinRust\LICENSE-MIT,sources\WinRust\LICENSE-APACHE "$dest\licenses"
Copy-Item sources\smooth\LICENSE "$dest\licenses\GPL-3.0.txt"
Copy-Item README.md,README.en.md,CHANGELOG.md,SOURCE.md $dest
if (Test-Path docs/panel.png) {
    New-Item -ItemType Directory -Force "$dest\docs" | Out-Null
    Copy-Item docs/panel.png,docs/appearance.png,docs/expressive-bar.png,docs/player.png,docs/start.png,docs/classic-bar.png,docs/classic-bar-light.png "$dest\docs"
}
Copy-Item Preview.cmd,Restore-Windows.cmd $dest
if (Test-Path cfg-tools) { Copy-Item cfg-tools\Config-Tools.ps1,cfg-tools\Export-CFG.cmd,cfg-tools\Import-CFG.cmd,cfg-tools\CFG-README.txt,cfg-tools\RustShell.cfg $dest }
Get-ChildItem "$dest\*.exe" | Select-Object Name,Length
