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
# Keep the checkout and Cargo cache paths out of Rust panic messages in distributed builds.
$flagsForRust = @()
if ($env:CARGO_ENCODED_RUSTFLAGS) {
    $flagsForRust += $env:CARGO_ENCODED_RUSTFLAGS.Split([char]31)
} elseif ($env:RUSTFLAGS) {
    $flagsForRust += $env:RUSTFLAGS -split '\s+'
}
if ($env:USERPROFILE) { $flagsForRust += "--remap-path-prefix=$env:USERPROFILE=/build/home" }
if ($env:CARGO_HOME) { $flagsForRust += "--remap-path-prefix=$env:CARGO_HOME=/build/cargo" }
$flagsForRust += "--remap-path-prefix=$PSScriptRoot=/build/RustShell"
$env:CARGO_ENCODED_RUSTFLAGS = $flagsForRust -join [char]31
function Initialize-Source([string]$Owner, [string]$Project, [string]$Revision) {
    $path = "upstream/$Project"
    $patch = "$PSScriptRoot/patches/$Project.patch"
    if (!(Test-Path "$path/.git") -and (Test-Path "$path/Cargo.toml") -and (Test-Path "$path/RUSTSHELL_REVISION")) {
        if ((Get-Content "$path/RUSTSHELL_REVISION" -Raw).Trim() -ne $Revision) { throw "Unexpected source revision in $path" }
        return
    }
    if (!(Test-Path "$path/.git")) {
        if ($Offline) { throw "Missing $path" }
        Invoke-Checked git @('init', $path)
        Invoke-Checked git @('-C', $path, 'remote','add','origin',"https://github.com/$Owner/$Project.git")
    }
    $head = git -C $path rev-parse --verify --quiet HEAD
    if (!$head) {
        if ($Offline) { throw "Missing $Revision in $path" }
        Invoke-Checked git @('-C',$path,'fetch','--depth','1','origin',$Revision)
        if ($Project -eq 'WinRust') {
            # The moderation test data is unrelated to the two Windows modules.
            Invoke-Checked git @('-C',$path,'sparse-checkout','set','--no-cone','/*','!/tests/moderation/')
        }
        Invoke-Checked git @('-C',$path,'checkout','--detach','FETCH_HEAD')
    } elseif ($head -ne $Revision) { throw "Unexpected revision in $path" }
    if (!(git -C $path status --porcelain -- Cargo.toml Cargo.lock crates plugins common)) {
        Invoke-Checked git @('-C',$path,'apply','--whitespace=nowarn',$patch)
    } elseif ($Project -eq 'smooth' -and !(Test-Path "$path/crates/shell/src/rustshell.rs")) {
        throw 'Found a modified Smooth checkout without RustShell. Preserve it and build in a fresh directory.'
    }
}
Initialize-Source fursonek smooth 54532c464760170e32c128003fa35e560bff170e
Initialize-Source HuhDept WinRust 6c141464bc0a1adb63ffa5019b7eaadcb4c51c10
$flags = @('--locked','--release')
if ($Offline) { $flags += '--offline' }
$wr = @('--manifest-path','upstream/WinRust/Cargo.toml','-p','rust-explorer','-p','rtaskmgr-win32')
$sm = @('--manifest-path','upstream/smooth/Cargo.toml')
Invoke-Checked cargo (@('build')+$flags+$sm+@('-p','smooth-shell'))
if ($Test) {
    Invoke-Checked cargo (@('test')+$flags+$sm+@('--workspace','--no-fail-fast'))
    Invoke-Checked cargo (@('test')+$flags+$wr+@('--','--test-threads=1'))
}
$dest = "$PSScriptRoot\RustShell-0.3.3"
New-Item -ItemType Directory -Force "$dest\licenses" | Out-Null
Copy-Item upstream\smooth\target\release\RustShell.exe "$dest\RustShell.exe"
Copy-Item upstream\WinRust\LICENSE-MIT,upstream\WinRust\LICENSE-APACHE "$dest\licenses"
Copy-Item upstream\smooth\LICENSE "$dest\licenses\GPL-3.0.txt"
Copy-Item README.md,SOURCE.md $dest
if (Test-Path docs/panel.png) {
    New-Item -ItemType Directory -Force "$dest\docs" | Out-Null
    Copy-Item docs/panel.png "$dest\docs"
}
Copy-Item Preview.cmd,Restore-Windows.cmd $dest
if (Test-Path cfg-tools) { Copy-Item cfg-tools\Config-Tools.ps1,cfg-tools\Export-CFG.cmd,cfg-tools\Import-CFG.cmd,cfg-tools\CFG-README.txt,cfg-tools\RustShell.cfg $dest }
Get-ChildItem "$dest\*.exe" | Select-Object Name,Length
