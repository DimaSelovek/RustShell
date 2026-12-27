param([switch]$Offline)
$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
& .\build.ps1 -Offline:$Offline
$name = 'RustShell-0.3.7-Expressive'
$output = Join-Path $PSScriptRoot "dist/$name"
New-Item -ItemType Directory -Force $output | Out-Null
Add-Type -AssemblyName System.IO.Compression.FileSystem
function Add-ArchiveFile($Zip, [string]$Path, [string]$Entry) {
    [void][IO.Compression.ZipFileExtensions]::CreateEntryFromFile($Zip, (Resolve-Path -LiteralPath $Path).Path, $Entry)
}
function New-ReleaseArchive([string]$Kind, [scriptblock]$Write) {
    $target = "$output/$name-$Kind.zip"
    $tmp = "$target.$([guid]::NewGuid()).tmp"
    $zip = [IO.Compression.ZipFile]::Open($tmp, 'Create')
    try { & $Write $zip } finally { $zip.Dispose() }
    Move-Item -LiteralPath $tmp -Destination $target -Force
    (Get-FileHash -LiteralPath $target -Algorithm SHA256).Hash.ToLowerInvariant() + "  $name-$Kind.zip"
}
$checksums = @(
    New-ReleaseArchive 'source' {
        param($zip)
        foreach ($path in @('README.md','SOURCE.md','LICENSE','.gitignore','.gitattributes','build.ps1','package.ps1','Preview.cmd','Restore-Windows.cmd','docs/panel.png','docs/appearance.png','docs/expressive-bar.png','docs/player.png','docs/start.png','docs/classic-bar.png','docs/classic-bar-light.png','licenses/LICENSE-MIT','licenses/LICENSE-APACHE','patches/smooth.patch','patches/WinRust.patch','cfg-tools/CFG-README.txt','cfg-tools/Config-Tools.ps1','cfg-tools/Export-CFG.cmd','cfg-tools/Import-CFG.cmd','cfg-tools/RustShell.cfg')) {
            Add-ArchiveFile $zip $path "$name-source/$path"
        }
        $files = git -c core.quotepath=false ls-files -- sources
        if ($LASTEXITCODE -ne 0 -or !$files) { throw 'Package from a Git checkout of RustShell.' }
        foreach ($path in $files) {
            Add-ArchiveFile $zip $path "$name-source/$path"
        }
    }
    New-ReleaseArchive 'win64' {
        param($zip)
        foreach ($path in @('RustShell.exe','README.md','SOURCE.md','Preview.cmd','Restore-Windows.cmd','docs/panel.png','docs/appearance.png','docs/expressive-bar.png','docs/player.png','docs/start.png','docs/classic-bar.png','docs/classic-bar-light.png','licenses/GPL-3.0.txt','licenses/LICENSE-MIT','licenses/LICENSE-APACHE','CFG-README.txt','Config-Tools.ps1','Export-CFG.cmd','Import-CFG.cmd','RustShell.cfg')) {
            Add-ArchiveFile $zip "$name/$path" "$name/$path"
        }
    }
)
Copy-Item -LiteralPath "$PSScriptRoot/$name/RustShell.exe" -Destination "$output/RustShell.exe" -Force
$checksums += (Get-FileHash -LiteralPath "$output/RustShell.exe" -Algorithm SHA256).Hash.ToLowerInvariant() + "  RustShell.exe"
$checksums | Set-Content "$output/SHA256SUMS.txt" -Encoding ascii
$checksums
