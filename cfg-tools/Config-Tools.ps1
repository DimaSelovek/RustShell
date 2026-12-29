param(
 [Parameter(Mandatory=$true)][ValidateSet('Export','Import')][string]$Action,
 [string]$File,
 [string]$ConfigPath = (Join-Path $env:LOCALAPPDATA 'RustShell\Preview\config.toml')
)
$ErrorActionPreference='Stop'
# Fixed setting names and typed values only. Arbitrary strings, paths, IDs,
# URLs, screen keys, and machine-local privacy/automatic-update flags never move.
$islands='rust-shell,status,pill,apps,memory,cpu,gpu,disk,network,ai,github,screen-time,wallpaper,tray,desktops,show-desktop,desktop'
$positions=[ordered]@{}
foreach($k in $islands.Split(',')){$positions[$k]='num:0:1'}
$placement=[ordered]@{edge='enum:bottom,top,left,right';free_position='bool';order="array:$islands";left="array:$islands";right="array:$islands"}
$rules=[ordered]@{
 general=[ordered]@{
  auto_sleep='bool';greeting='bool';sleep_seconds='one-int:10,30,120'
  language='enum:auto,ar,bg,bn,ca,cs,da,de,el,en,es,et,fa,fi,fr,hi,hr,hu,id,it,ja,kk,ko,lt,lv,nb,nl,pl,pt,ro,ru,sk,sl,sr,sv,th,tr,uk,vi,zh-cn,zh-tw'
  size='size';replace_taskbar='bool';win_key='bool';alt_tab='bool';win_e='bool';task_manager_key='bool';media_keys='bool';clips_key='bool';search_key='bool';clock='enum:auto,h24,h12'
  week='enum:auto,monday,saturday,sunday';week_starts_monday='bool';calendar='enum:gregorian,persian,islamic,hebrew';second_calendar='enum:off,gregorian,persian,islamic,hebrew,chinese,vietnamese,korean'
 }
 look=[ordered]@{
  design='enum:material,liquid';theme='enum:dark,light,auto';glass='enum:live,clear,wallpaper,solid';material_blur='enum:off,light,medium';mica_closed='int:0:100';mica_open='int:0:100';mica_files='int:0:100';mica_tasks='int:0:100';tint='num:0.3:0.95';accent='accent';style='enum:springy,calm';speed='enum:normal,relaxed,snappy';marquee='bool';album_colour='bool';shadows='num:0:100';corners='num:0:100';border='enum:normal,clear,off';animations='enum:windows,on,off';saving='enum:windows,always,never'
 }
 bar=[ordered]@{
  classic='bool';bar_search='enum:off,icon,short,long';edge_gap='enum:normal,small,large';edge_blur='bool';blur_strength='int:0:100';blur_direction='enum:edge,inward';level_popup='bool';anchor_start='bool';combine_meters='bool';gpu_in_group='bool';free_position='bool';edge='enum:bottom,top,left,right';show_desktop='bool';show_rustshell='bool';all_screens='bool';apps_on='enum:everywhere,main-and-own,own';floating_panels='bool';hide='enum:never,covered,always';reserve_space='bool';icon_size='num:16:32';magnify='bool';middle_click_closes='bool';labels='bool';disk='enum:free,activity'
  order="array:$islands";left="array:$islands";right="array:$islands";hidden_islands="array:$islands";locked='bool';edge_glow='bool';line='bool';on_alert='bool';distance='num:0:24';backing='enum:off,filled,always';growth='num:1.1:1.8';hop='bool';round_icons='bool';recycle_bin='bool';several='enum:next,show,apart';wheel='enum:nothing,windows,volume';marks='enum:dots,lines,none';recent='int:0:5';titles='bool';jumps='bool';badges='bool';previews='enum:always,several,never';peek='bool';meters='enum:full,compact,number';bits='bool';desktops='enum:dots,numbers';scrolling='enum:volume,desktops';gpu='enum:load,memory,temperature';start_button='enum:smooth,squares,picture,hidden';tray_arrow='bool'
 }
 'bar.island_positions'=$positions
 'bar.islands_placement'=$placement
 'bar.classic_placement'=$placement
 'bar.islands_placement.island_positions'=$positions
 'bar.classic_placement.island_positions'=$positions
 switcher=[ordered]@{place='enum:middle,bar';by_click='bool';this_screen='bool';same_app='bool'}
 status=[ordered]@{seconds='bool';date='enum:day,windows,full,off';two_lines='bool';calendar='bool';hidden='array:clock,weather,network,sound,battery,microphone,camera';battery_percent='enum:always,low,never';devices='bool';keyboard='enum:auto,always,never';keyboard_pill='bool'}
 pill=[ordered]@{at_rest='enum:greeting,date,weather,words,dot,nothing';brightness='bool';changes='bool';music='bool';keys='bool';progress='bool';player='bool'}
 home=[ordered]@{media='bool';new_songs='bool';timer='bool';stash='bool';todo='bool';notifications='bool';calendar='bool';focus_minutes='int:1:240';break_minutes='int:0:60';remind_minutes='int:0:1440';ring='bool'}
 weather=[ordered]@{units='enum:celsius,fahrenheit';air='bool'}
 search=[ordered]@{engine='enum:google,duck-duck-go,bing,brave,qwant,startpage,ecosia,kagi,own';files='bool';everything='bool';windows_start='bool';start_at='enum:pill,middle,button';start_size='enum:small,normal,large';pinned='bool';recent='bool';places='bool';all_apps='bool';apps_as='enum:grid,list';folders='bool'}
 quick=[ordered]@{tiles='array:network,bluetooth,sound,power,vpn,quiet,focus,theme,screenshot,colour-picker,night-light,dark-mode,airplane,hotspot,battery-saver,microphones,cast,project,accessibility';percent='bool';all_screens='bool';chime='bool';drives='bool'}
 alerts=[ordered]@{do_not_disturb='bool';quiet_shared='bool';in_pill='bool';card='enum:off,top-left,top-right,bottom-left,bottom-right';only_ours='bool';flashing='bool';screen='enum:all,main,used';over_full='bool';seconds='int:2:60'}
 ai=[ordered]@{number='enum:fullest,session,week';both='bool';count='enum:left,used';detail='enum:rings,apart,numbers,marks,names';grouped='bool';warn='bool'}
 feeds=[ordered]@{forget_days='int:0:3650';remember='int:10:1000'}
}
function Normalize-Value([string]$v,[string]$rule) {
 $v=$v.Trim(); if(!$v -or $v.Length -gt 4096){return $null}
 if($rule -eq 'bool'){if($v -cmatch '^(true|false)$'){return $v};return $null}
 if($rule -eq 'accent'){if($v -cmatch '^"(?:|windows|#[0-9a-fA-F]{6})"$'){return $v};return $null}
 if($rule -eq 'size'){if($v -cmatch '^"(?:small|normal|large|larger)"$'){return $v};$rule='num:70:150'}
 if($rule.StartsWith('enum:')) {
   if($v -cmatch '^"([a-z0-9-]+)"$' -and ($rule.Substring(5).Split(',') -ccontains $Matches[1])){return $v}
   return $null
 }
 if($rule.StartsWith('one-int:')) {
   if($v -cmatch '^[0-9]+$' -and ($rule.Substring(8).Split(',') -ccontains $v)){return $v}
   return $null
 }
 if($rule -match '^(int|num):([^:]+):([^:]+)$') {
   $kind=$Matches[1];$min=[double]::Parse($Matches[2],[Globalization.CultureInfo]::InvariantCulture);$max=[double]::Parse($Matches[3],[Globalization.CultureInfo]::InvariantCulture)
   if($v.Length -gt 20 -or $v -cnotmatch '^-?(?:0|[1-9][0-9]*)(?:\.[0-9]+)?$' -or ($kind -eq 'int' -and $v.Contains('.'))){return $null}
   $number=0.0
   if(![double]::TryParse($v,[Globalization.NumberStyles]::AllowLeadingSign -bor [Globalization.NumberStyles]::AllowDecimalPoint,[Globalization.CultureInfo]::InvariantCulture,[ref]$number) -or [double]::IsNaN($number) -or [double]::IsInfinity($number) -or $number -lt $min -or $number -gt $max){return $null}
   if($kind -eq 'num'){return $number.ToString('0.0#########',[Globalization.CultureInfo]::InvariantCulture)}
   return $v
 }
 if($rule.StartsWith('array:')) {
   if($v -cnotmatch '^\[\s*(?:"[a-z0-9-]+"(?:\s*,\s*"[a-z0-9-]+")*\s*,?)?\s*\]$'){return $null}
   $choices=$rule.Substring(6).Split(',');$seen=@{};$out=[Collections.Generic.List[string]]::new()
   foreach($match in [regex]::Matches($v,'"([a-z0-9-]+)"')){
     $item=$match.Groups[1].Value
     if($choices -cnotcontains $item){return $null}
     if($item -eq 'desktop'){$item='show-desktop'}
     if(!$seen.ContainsKey($item)){$seen[$item]=$true;$out.Add('"' + $item + '"')}
   }
   return '[' + ($out -join ', ') + ']'
 }
 return $null
}
# This conservative scanner preserves comments and unknown values in the local
# file, and never reads a table/key from inside a multiline string or array.
function Scan-Value([string]$s) {
 $buf=[Text.StringBuilder]::new();$quote='';$depth=0;$braces=0
 for($i=0;$i -lt $s.Length;$i++){
   $c=[string]$s[$i]
   if($quote){
     if($quote[0] -eq [char]34 -and $c -eq [string][char]92){
       [void]$buf.Append($c);if($i+1 -lt $s.Length){$i++;[void]$buf.Append($s[$i])};continue
     }
     if($i+$quote.Length -le $s.Length -and $s.Substring($i,$quote.Length) -ceq $quote){[void]$buf.Append($quote);$i+=$quote.Length-1;$quote='';continue}
     [void]$buf.Append($c);continue
   }
   if($c -eq '#'){while($i -lt $s.Length -and $s[$i] -ne [char]10){$i++};[void]$buf.Append(' ');continue}
   if($c -eq [string][char]34 -or $c -eq [string][char]39){
     $three=$c*3
     if($i+3 -le $s.Length -and $s.Substring($i,3) -ceq $three){$quote=$three;$i+=2}else{$quote=$c}
     [void]$buf.Append($quote);continue
   }
   if($c -eq '['){$depth++}elseif($c -eq ']'){$depth--}elseif($c -eq '{'){$braces++}elseif($c -eq '}'){$braces--}
   if($depth -lt 0 -or $braces -lt 0){throw 'Malformed TOML array/table value.'}
   [void]$buf.Append($c)
 }
 return [pscustomobject]@{Complete=(!$quote -and $depth -eq 0 -and $braces -eq 0);Value=$buf.ToString()}
}
function Read-Records([string]$path) {
 if((Get-Item -LiteralPath $path).Length -gt 4194304){throw 'Configuration is too large.'}
 $lines=[IO.File]::ReadAllLines($path);$section=''
 for($i=0;$i -lt $lines.Count;$i++){
   $line=$lines[$i]
   if($line -cmatch '^\s*\['){
     $section=''
     if($line -cmatch '^\s*\[([A-Za-z0-9_.-]+)\]\s*(?:#.*)?$'){$section=$Matches[1]}
     elseif($line -cmatch '^\s*\["([A-Za-z0-9_.-]+)"\]\s*(?:#.*)?$'){$section=$Matches[1]}
     [pscustomobject]@{Kind='Section';Section=$section;Lines=@($line)}
   } elseif($line -cmatch '^\s*([^#=]+?)\s*=\s*(.*)$') {
     $key=$Matches[1].Trim();$value=$Matches[2]
     $raw=[Collections.Generic.List[string]]::new();$raw.Add($line)
     $scan=Scan-Value $value
     while(!$scan.Complete){
       if(++$i -ge $lines.Count){throw 'Unterminated TOML value.'}
       $raw.Add($lines[$i]);$value+=[char]10+$lines[$i];$scan=Scan-Value $value
     }
     [pscustomobject]@{Kind='Entry';Section=$section;Key=$key;Value=$scan.Value;Lines=$raw.ToArray()}
   } else {[pscustomobject]@{Kind='Other';Section=$section;Lines=@($line)}}
 }
}
function Portable-Key([string]$section,[string]$key) {
 if($key -eq 'desktop' -and $section.EndsWith('.island_positions')){return 'show-desktop'}
 return $key
}
function Read-Allowed([string]$path){
 $map=[ordered]@{}
 foreach($record in @(Read-Records $path)){
   $section=$record.Section
   if($record.Kind -ne 'Entry' -or $rules.Keys -cnotcontains $section){continue}
   $key=Portable-Key $section $record.Key
   if($rules[$section].Keys -cnotcontains $key){continue}
   $value=Normalize-Value $record.Value $rules[$section][$key]
   if($null -eq $value){continue}
   if(!$map.Contains($section)){$map[$section]=[ordered]@{}}
   $map[$section][$key]=$value
 }
 # 0.4.x compatibility: translate the two superseded preferences rather than
 # adding a legacy key that would be ignored by the current target config.
 if($map.Contains('general') -and $map.general.Contains('week_starts_monday')){
   if(!$map.general.Contains('week')){$map.general.week=if($map.general.week_starts_monday -eq 'true'){'"monday"'}else{'"sunday"'}}
   $map.general.Remove('week_starts_monday')
 }
 if($map.Contains('bar') -and $map.bar.Contains('edge_gap') -and !$map.bar.Contains('distance')){
   $map.bar.distance=switch($map.bar.edge_gap){'"small"'{'3.0'};'"large"'{'16.0'};default{'8.0'}}
 }
 return ,$map
}
function Add-Missing($out,$map,$section,$seen){
 if($map.Contains($section)){
   foreach($key in $map[$section].Keys){
     if(!$seen.ContainsKey("$section.$key")){$out.Add("$key = $($map[$section][$key])");$seen["$section.$key"]=$true}
   }
 }
}
if($Action -eq 'Export'){
 if(!$File){$File=Join-Path $PSScriptRoot 'RustShell-export.cfg'}
 if(!(Test-Path -LiteralPath $ConfigPath -PathType Leaf)){throw 'Start RustShell once to create its configuration.'}
 $map=Read-Allowed $ConfigPath
 if($map.Count -eq 0){throw 'No portable settings found.'}
 if(Test-Path -LiteralPath $File){$File=Join-Path (Split-Path -Parent ([IO.Path]::GetFullPath($File))) ('RustShell-export-'+(Get-Date -Format yyyyMMdd-HHmmss)+'-'+[guid]::NewGuid().ToString('N').Substring(0,8)+'.cfg')}
 $out=[Collections.Generic.List[string]]::new()
 $out.Add('# RustShell 0.5.0 portable settings; personal data and local opt-ins excluded.')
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
 $out=[Collections.Generic.List[string]]::new();$seen=@{};$sections=@{};$section=''
 if(Test-Path -LiteralPath $ConfigPath -PathType Leaf){
   foreach($record in @(Read-Records $ConfigPath)){
     if($record.Kind -eq 'Section'){
       Add-Missing $out $map $section $seen;$section=$record.Section;$sections[$section]=$true
     } elseif($record.Kind -eq 'Entry' -and $map.Contains($section)){
       $key=Portable-Key $section $record.Key
       if($map[$section].Contains($key)){
         if(!$seen.ContainsKey("$section.$key")){$out.Add("$key = $($map[$section][$key])");$seen["$section.$key"]=$true}
         continue
       }
     }
     foreach($line in $record.Lines){$out.Add($line)}
   }
   Add-Missing $out $map $section $seen
 }
 foreach($section in $map.Keys){if(!$sections.ContainsKey($section)){$out.Add('');$out.Add("[$section]");Add-Missing $out $map $section $seen}}
 $dir=Split-Path -Parent ([IO.Path]::GetFullPath($ConfigPath));[void][IO.Directory]::CreateDirectory($dir)
 if(Test-Path -LiteralPath $ConfigPath){$backup=$ConfigPath+'.before-import-'+(Get-Date -Format yyyyMMdd-HHmmss)+'-'+[guid]::NewGuid().ToString('N').Substring(0,8)+'.bak'}
 $tmp=$ConfigPath+'.import-'+[guid]::NewGuid().ToString('N')+'.tmp'
 [IO.File]::WriteAllLines($tmp,$out,[Text.UTF8Encoding]::new($false))
 if(Test-Path -LiteralPath $ConfigPath){[IO.File]::Replace($tmp,$ConfigPath,$backup);Write-Host "Backup: $backup"}else{[IO.File]::Move($tmp,$ConfigPath)}
 Write-Host 'Imported portable settings. Start RustShell.exe.'
}
