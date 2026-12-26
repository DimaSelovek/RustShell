param([switch]$Offline)
$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
& .\build.ps1 -Offline:$Offline
$name = 'RustShell-0.3.3'
$output = Join-Path $PSScriptRoot 'dist'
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
        foreach ($path in @('README.md','SOURCE.md','LICENSE','.gitignore','.gitattributes','build.ps1','package.ps1','Preview.cmd','Restore-Windows.cmd','docs/panel.png','licenses/LICENSE-MIT','licenses/LICENSE-APACHE','patches/smooth.patch','patches/WinRust.patch','cfg-tools/CFG-README.txt','cfg-tools/Config-Tools.ps1','cfg-tools/Export-CFG.cmd','cfg-tools/Import-CFG.cmd','cfg-tools/RustShell.cfg')) {
            Add-ArchiveFile $zip $path "$name-source/$path"
        }
        foreach ($project in 'smooth','WinRust') {
            $base = "upstream/$project"
            if (!(Test-Path "$base/.git")) { throw 'Package from a Git checkout of RustShell.' }
            $files = git -C $base -c core.quotepath=false ls-files -- . ':(exclude)tests/moderation'
            if ($LASTEXITCODE -ne 0) { throw "Cannot enumerate $base" }
            foreach ($path in $files) {
                Add-ArchiveFile $zip "$base/$path" "$name-source/$base/$path"
            }
            $meta = $zip.CreateEntry("$name-source/$base/RUSTSHELL_REVISION")
            $writer = [IO.StreamWriter]::new($meta.Open())
            try { $writer.WriteLine((git -C $base rev-parse HEAD)) } finally { $writer.Dispose() }
        }
    }
    New-ReleaseArchive 'win64' {
        param($zip)
        foreach ($path in @('RustShell.exe','README.md','SOURCE.md','Preview.cmd','Restore-Windows.cmd','docs/panel.png','licenses/GPL-3.0.txt','licenses/LICENSE-MIT','licenses/LICENSE-APACHE','CFG-README.txt','Config-Tools.ps1','Export-CFG.cmd','Import-CFG.cmd','RustShell.cfg')) {
            Add-ArchiveFile $zip "$name/$path" "$name/$path"
        }
    }
)
$checksums | Set-Content "$output/SHA256SUMS.txt" -Encoding ascii
$checksums
