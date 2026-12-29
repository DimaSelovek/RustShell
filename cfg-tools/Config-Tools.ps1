param(
 [Parameter(Mandatory=$true)][ValidateSet('Export','Import')][string]$Action,
 [string]$File,
 [string]$ConfigPath = (Join-Path $env:LOCALAPPDATA 'RustShell\Preview\config.toml')
)
$ErrorActionPreference='Stop'
$allowed=[ordered]@{
 general=@('auto_sleep','greeting','sleep_seconds','language','size','replace_taskbar','win_key','alt_tab','win_e','task_manager_key','media_keys','clips_key','clock','week_starts_monday')
 look=@('design','theme','glass','material_blur','mica_closed','mica_open','mica_files','mica_tasks','tint','accent','style','speed','marquee','album_colour')
 bar=@('classic','bar_search','edge_gap','edge_blur','blur_strength','blur_direction','level_popup','anchor_start','combine_meters','free_position','edge','show_desktop','show_rustshell','all_screens','apps_on','floating_panels','hide','reserve_space','icon_size','magnify','middle_click_closes','labels','disk')
 'bar.island_positions'=@('rust-shell','status','pill','apps','memory','cpu','disk','network','ai','github','screen-time','wallpaper','tray','desktop')
 'bar.islands_placement'=@('edge','free_position')
 'bar.classic_placement'=@('edge','free_position')
 'bar.islands_placement.island_positions'=@('rust-shell','status','pill','apps','memory','cpu','disk','network','ai','github','screen-time','wallpaper','tray','desktop')
 'bar.classic_placement.island_positions'=@('rust-shell','status','pill','apps','memory','cpu','disk','network','ai','github','screen-time','wallpaper','tray','desktop')
 home=@('media','timer','stash','todo','notifications','calendar','focus_minutes')
 search=@('engine','files','recent','all_apps')
 games=@('step_aside')
}
function Read-Allowed([string]$path){
 $map=[ordered]@{}; $section=''
 foreach($line in [IO.File]::ReadAllLines($path)){
   if($line -match '^\s*\[([A-Za-z0-9_.-]+)\]\s*$'){ $section=$Matches[1]; continue }
   if(!$allowed.Contains($section)){continue}
   if($line -match '^\s*([a-z_][a-z_0-9-]*)\s*=\s*(.+?)\s*$'){
     $key=$Matches[1]; $val=$Matches[2]
     if($allowed[$section] -contains $key -and $val -cmatch '^(?:true|false|-?[0-9]+(?:\.[0-9]+)?|"[A-Za-z0-9#_-]*")$'){
       if(!$map.Contains($section)){ $map[$section]=[ordered]@{} }
       $map[$section][$key]=$val
     }
   }
 }
 return ,$map
}
function Add-Missing($out,$map,$section,$seen){
 if($map.Contains($section)){
   foreach($key in $map[$section].Keys){
     if(!$seen.ContainsKey("$section.$key")){ $out.Add("$key = $($map[$section][$key])"); $seen["$section.$key"]=$true }
   }
 }
}
if($Action -eq 'Export'){
 if(!$File){$File=Join-Path $PSScriptRoot 'RustShell-export.cfg'}
 if(!(Test-Path -LiteralPath $ConfigPath -PathType Leaf)){throw 'Start RustShell once to create its configuration.'}
 $map=Read-Allowed $ConfigPath
 if($map.Count -eq 0){throw 'No portable settings found.'}
 if(Test-Path -LiteralPath $File){$File=Join-Path (Split-Path -Parent ([IO.Path]::GetFullPath($File))) ('RustShell-export-'+(Get-Date -Format yyyyMMdd-HHmmss)+'.cfg')}
 $out=[Collections.Generic.List[string]]::new()
 $out.Add('# RustShell 0.4.1 portable settings; personal data excluded.')
 foreach($section in $map.Keys){$out.Add('');$out.Add("[$section]");foreach($key in $map[$section].Keys){$out.Add("$key = $($map[$section][$key])")}}
 [IO.File]::WriteAllLines($File,$out,[Text.UTF8Encoding]::new($false))
 Write-Host "Exported: $File"
} else {
 if(!$File){$File=Join-Path $PSScriptRoot 'RustShell.cfg'}
 if(!(Test-Path -LiteralPath $File -PathType Leaf)){throw 'CFG file not found. Drag a CFG onto Import-CFG.cmd or place RustShell.cfg next to it.'}
 $normal=[IO.Path]::GetFullPath((Join-Path $env:LOCALAPPDATA 'RustShell\Preview\config.toml'))
 if([IO.Path]::GetFullPath($ConfigPath) -eq $normal -and (Get-Process -Name RustShell -ErrorAction SilentlyContinue)){throw 'Close RustShell (including its file manager/task manager) using its Exit button before importing. Restart it afterwards.'}
 $map=Read-Allowed $File
 if($map.Count -eq 0){throw 'No valid portable settings found.'}
 $out=[Collections.Generic.List[string]]::new(); $seen=@{}; $sections=@{}; $section=''
 if(Test-Path -LiteralPath $ConfigPath -PathType Leaf){
   foreach($line in [IO.File]::ReadAllLines($ConfigPath)){
     if($line -match '^\s*\[([A-Za-z0-9_.-]+)\]\s*$'){
       $next=$Matches[1]; Add-Missing $out $map $section $seen; $section=$next; $sections[$section]=$true; $out.Add($line); continue
     }
     if($map.Contains($section) -and $line -match '^\s*([a-z_][a-z_0-9-]*)\s*='){
       $key=$Matches[1]; if($map[$section].Contains($key)){ $out.Add("$key = $($map[$section][$key])");$seen["$section.$key"]=$true;continue }
     }
     $out.Add($line)
   }
   Add-Missing $out $map $section $seen
 } 
 foreach($section in $map.Keys){if(!$sections.ContainsKey($section)){$out.Add('');$out.Add("[$section]");Add-Missing $out $map $section $seen}}
 $dir=Split-Path -Parent ([IO.Path]::GetFullPath($ConfigPath));[void][IO.Directory]::CreateDirectory($dir)
 if(Test-Path -LiteralPath $ConfigPath){$backup=$ConfigPath+'.before-import-'+(Get-Date -Format yyyyMMdd-HHmmss)+'.bak';}
 $tmp=$ConfigPath+'.import-'+[guid]::NewGuid().ToString('N')+'.tmp'
 [IO.File]::WriteAllLines($tmp,$out,[Text.UTF8Encoding]::new($false))
 if(Test-Path -LiteralPath $ConfigPath){[IO.File]::Replace($tmp,$ConfigPath,$backup); Write-Host "Backup: $backup"}else{[IO.File]::Move($tmp,$ConfigPath)}
 Write-Host 'Imported portable settings. Start RustShell.exe.'
}

