# Real video players on Windows, told of the delay. For a throw-away machine, after windows.ps1's devices
# are in place: it installs the player named: mpv, vlc, mpc, smplayer or jellyfin.
$ErrorActionPreference = "Stop"; $ProgressPreference = "SilentlyContinue"
$exe = "target\release\examples\headless.exe"; $probe = "target\release\examples\probe.exe"; $tmp = "$env:TEMP\players"; New-Item $tmp -ItemType Directory -Force | Out-Null
$script:bad = 0
function Check($name, $ok, $detail) { if ($ok) { Write-Host "ok   $name $detail" } else { Write-Host "FAIL $name $detail"; $script:bad++ } }
$who = $args[0]
foreach ($p in @("ffmpeg") + @{ mpv = @("mpvio"); vlc = @("vlc"); mpc = @("mpc-hc-clsid2", "mpc-be"); smplayer = @("smplayer"); jellyfin = @(); steady = @() }[$who]) { choco install $p -y --no-progress --limit-output | Select-Object -Last 3 | ForEach-Object { Write-Host "     $_" } }
Import-Module "$env:ChocolateyInstall\helpers\chocolateyProfile.psm1"; Update-SessionEnvironment
function Find($name) { $c = Get-Command $name -ErrorAction SilentlyContinue; if ($c -and $c.Source -notmatch "chocolatey\\bin") { return $c.Source }; (Get-ChildItem "C:\Program Files", "C:\Program Files (x86)", "$env:ChocolateyInstall\lib", "$env:LOCALAPPDATA\Programs", "C:\tools" -Recurse -Filter $name -ErrorAction SilentlyContinue | Select-Object -First 1).FullName }
$mpv = Find "mpv.exe"; $vlc = Find "vlc.exe"; $mpc = Find "mpc-hc64.exe"; $be = Find "mpc-be64.exe"
Write-Host "     $mpv | $vlc | $mpc | $be"
& ffmpeg -v error -y -f lavfi -i "testsrc=s=320x240:r=25:d=90" -f lavfi -i "sine=440:d=90" -c:v mpeg4 -c:a aac -ac 2 $tmp\film.mkv; & ffmpeg -v error -y -i $tmp\film.mkv -vn -c:a flac $tmp\music.flac

& $probe default "Hi-Fi"
$psi = [Diagnostics.ProcessStartInfo]::new((Resolve-Path $exe)); $psi.RedirectStandardInput = $true; $psi.RedirectStandardOutput = $true; $psi.UseShellExecute = $false
if ($who -eq "steady") { $psi.Environment["SWEETSPOT_TIMES"] = "1" }
$app = [Diagnostics.Process]::Start($psi)
function Say($o) { $app.StandardInput.WriteLine(($o | ConvertTo-Json -Compress -Depth 6)); $app.StandardInput.Flush() }
function Ask($o) { Say $o; $app.StandardOutput.ReadLine() }
function Players() { Ask @{ players = 1 } | ConvertFrom-Json }
function Connect($id, $on) { Ask @{ connect = @($id, $on) } }
function Show() { Say @{ show = 1 }; $s = $app.StandardOutput.ReadLine() | ConvertFrom-Json; $st = $app.StandardOutput.ReadLine(); Write-Host "     $([regex]::Match($st, 'delay_ms.*')) $(Get-Content "$env:LOCALAPPDATA\Sweet Spot\lag.txt" -ErrorAction SilentlyContinue)"; $s }
# mpv's remote control, from outside.
function Mpv($name, $command) {
  $c = [IO.Pipes.NamedPipeClientStream]::new(".", $name, "InOut"); $c.Connect(3000); $w = [IO.StreamWriter]::new($c); $r = [IO.StreamReader]::new($c)
  $w.WriteLine((@{ command = $command; request_id = 9 } | ConvertTo-Json -Compress)); $w.Flush()
  while ($l = $r.ReadLine()) { $v = $l | ConvertFrom-Json; if ($v.request_id -eq 9) { $c.Dispose(); return $v.data } }
}
function On($on) { Say @{ setup = @{ on = $on } } }
Say @{ params = @{ profile = "stereo" } }; On $true; Start-Sleep 2
$early = { param($v) $v -le -0.02 -and $v -ge -0.15 }

if ($who -eq "steady") {
  # Is the figure players get the true one, and does it stay put? On a device that works in steps of 10 ms and on a faster one.
  Copy-Item $probe ($probe -replace "probe.exe", "good.exe") -Force
  foreach ($dev in "Hi-Fi", "CABLE Input") { foreach ($up in "off", "freesurround") {
    & $probe default $dev; Say @{ params = @{ profile = if ($dev -eq "Hi-Fi") { "stereo" } else { "s51" }; upMode = $up } }; Say @{ setup = @{ on = $true; rules = @{ others = $true; apps = @{ probe = $false } } } }; Start-Sleep 1
    $job = Start-Job { param($d, $p) Set-Location $d; & $p delay default 24 good.exe } -ArgumentList "$pwd", $probe; Start-Sleep 5; $seen = @()
    while ($job.State -eq "Running") { Say @{ show = 1 }; $null = $app.StandardOutput.ReadLine(); $m = [regex]::Match($app.StandardOutput.ReadLine(), "delay_ms: Some\(([\d.]+)\).*trouble: \((.*?)\)"); if ($m.Success) { $seen += "$([Math]::Round([double]$m.Groups[1].Value, 1))" + "/" + $m.Groups[2].Value.Replace(" ", "") }; Start-Sleep -Milliseconds 300 }
    $o = "$($job | Receive-Job)"; Write-Host "-- $dev, $up`: $o"; Write-Host "     $seen"
    $real = [double][regex]::Match($o, "added ([\d.]+)").Groups[1].Value; $last = $seen | Select-Object -Last 8 | ForEach-Object { [double]($_ -split "/")[0] }
    $far = ($last | ForEach-Object { [Math]::Abs($_ - $real) } | Measure-Object -Maximum).Maximum; Check "the app knows its delay" ($last.Count -eq 8 -and $far -le 5) "off by $([Math]::Round($far, 1)) at most"
  } }
}
if ($who -eq "mpv") {
  Write-Host "-- mpv"
  New-Item "$env:APPDATA\mpv" -ItemType Directory -Force | Out-Null
  Check "connects" ((Connect "mpv" $true) -eq "null") (Players | ConvertTo-Json -Compress)
  $p = Start-Process $mpv -ArgumentList "--vo=null", "--ao=wasapi", "--input-ipc-server=\\.\pipe\t1", $tmp\film.mkv -PassThru; Start-Sleep 8; Show | Out-Null
  $d = Mpv "t1" @("get_property", "audio-delay"); Check "a film starts its sound earlier" (& $early $d) "$d"
  Say @{ setup = @{ on = $true; rules = @{ others = $true; apps = @{ mpv = $false } } } }; Start-Sleep 3
  $d = Mpv "t1" @("get_property", "audio-delay"); Check "not when it is left out" ([Math]::Abs($d) -lt 0.001) "$d"; On $true; $p.Kill()
  $p = Start-Process $mpv -ArgumentList "--vo=null", "--ao=wasapi", "--input-ipc-server=\\.\pipe\t2", $tmp\music.flac -PassThru; Start-Sleep 6
  $d = Mpv "t2" @("get_property", "audio-delay"); Check "music is left alone" ($d -eq 0) "$d"; $p.Kill()
}
if ($who -eq "vlc") {
  Write-Host "-- VLC"
  New-Item "$env:APPDATA\vlc" -ItemType Directory -Force | Out-Null
  $r = Connect "vlc" $true; Check "connects" ($r -eq "null") $r
  $with = "--extraintf=http:luaintf", "--http-password=x", "--http-port=8099", "--no-qt-privacy-ask", "--aout=mmdevice"
  $p = Start-Process $vlc -ArgumentList ($with + "$tmp\film.mkv") -PassThru; Start-Sleep 9; Show | Out-Null
  $h = @{ Authorization = "Basic " + [Convert]::ToBase64String([Text.Encoding]::ASCII.GetBytes(":x")) }
  $d = (Invoke-RestMethod http://127.0.0.1:8099/requests/status.json -Headers $h).audiodelay; Check "a film starts its sound earlier" (& $early $d) "$d"
  $r = Connect "vlc" $false; Check "says to close it first" ($r -match "open") $r
  On $false; Start-Sleep 3; $d = (Invoke-RestMethod http://127.0.0.1:8099/requests/status.json -Headers $h).audiodelay; Check "off: as it was" ([Math]::Abs($d) -lt 0.001) "$d"; On $true; $p.Kill(); Start-Sleep 2
  # As a person opens it, from the settings file alone.
  $p = Start-Process $vlc -ArgumentList "--http-password=x", "--no-qt-privacy-ask", "--file-logging", "--logfile=$tmp\vlc.txt", "--log-verbose=2", "$tmp\film.mkv" -PassThru; Start-Sleep 8; $p.Kill(); Start-Sleep 1
  Check "the script starts from the settings" ((Get-Content $tmp\vlc.txt -Raw) -match "sweetspot\.lua") ""
}
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
function Look($name) { $b = [Windows.Forms.Screen]::PrimaryScreen.Bounds; $i = [Drawing.Bitmap]::new($b.Width, $b.Height); [Drawing.Graphics]::FromImage($i).CopyFromScreen(0, 0, 0, 0, $i.Size); $i.Save("$pwd\players-$name.png") }
if ($who -eq "mpc") {
  # Neither may ask about updates: nobody is there to answer.
  foreach ($k in "HKCU:\Software\MPC-HC\MPC-HC\Settings", "HKCU:\Software\MPC-BE\Settings") { New-Item $k -Force | Out-Null; foreach ($v in "UpdaterAutoCheck", "UpdaterDelay") { Set-ItemProperty $k $v 0 -Type DWord } }
  $r = Connect "mpc" $true; Check "connects" ($r -eq "null") $r
  function Ms() { (Players | Where-Object id -eq "mpc").ms }
  foreach ($x in @($mpc, $be)) {
    Write-Host "-- $x"; if (-not $x) { Check "installed" $false ""; continue }
    $p = Start-Process $x -ArgumentList "`"$tmp\film.mkv`"" -PassThru; Start-Sleep 10; Show | Out-Null; $p.Refresh(); Write-Host "     $($p.MainWindowTitle)"; Look (Split-Path $x -LeafBase)
    $d = Ms; Check "a film starts its sound earlier" ($d -ge 20 -and $d -le 150) "$d"
    Copy-Item $tmp\film.mkv $tmp\second.mkv -Force; Start-Process $x -ArgumentList "`"$tmp\second.mkv`""; Start-Sleep 6; $p.Refresh(); $d = Ms; Check "so does the next one" ($d -ge 20 -and $d -le 150) "$d $($p.MainWindowTitle)"; Look "$(Split-Path $x -LeafBase)-2"
    On $false; Start-Sleep 3; $d = Ms; Check "off: as it was" ($null -eq $d) "$d"; On $true; Start-Sleep 5
    $d = Ms; Check "on again" ($d -ge 20 -and $d -le 150) "$d"
    $p.Kill(); Start-Sleep 2; $p = Start-Process $x -ArgumentList "`"$tmp\music.flac`"" -PassThru; Start-Sleep 7
    $d = Ms; Check "music is left alone" ($null -eq $d) "$d"; $p.Kill(); Start-Sleep 2
  }
}
if ($who -eq "smplayer") {
  $sm = Find "smplayer.exe"; Write-Host "-- SMPlayer $sm"
  $r = Connect "smplayer" $true; Check "connects" ($r -eq "null") $r
  function Ms() { (Players | Where-Object id -eq "smplayer").ms }
  $p = Start-Process $sm -ArgumentList "`"$tmp\film.mkv`"" -PassThru; Start-Sleep 14; Show | Out-Null; Look "smplayer"
  [IO.Directory]::GetFiles("\\.\pipe\") | Where-Object { $_ -match "smplayer" } | ForEach-Object { Write-Host "     $_" }
  $d = Ms; Check "a film starts its sound earlier" ($d -ge 20 -and $d -le 150) "$d"
  Copy-Item $tmp\film.mkv $tmp\second.mkv -Force; Start-Process $sm -ArgumentList "`"$tmp\second.mkv`""; Start-Sleep 10; $d = Ms; Check "so does the next one" ($d -ge 20 -and $d -le 150) "$d"
  On $false; Start-Sleep 3; $d = Ms; Check "off: as it was" ($null -eq $d) "$d"; On $true
  Get-Process smplayer, mpv -ErrorAction SilentlyContinue | Stop-Process -Force
}
if ($who -eq "jellyfin") {
  $all = gh release list -R jellyfin/jellyfin-desktop -L 8 --json tagName,isPrerelease | ConvertFrom-Json; Write-Host "     $($all.tagName)"
  foreach ($tag in @($all.tagName | Select-Object -First 1) + "v1.12.0" | Select-Object -Unique) {
    Write-Host "-- Jellyfin $tag"; $dir = "$tmp\jf-$tag"
    gh release view $tag -R jellyfin/jellyfin-desktop --json assets -q ".assets[].name" | ForEach-Object { Write-Host "     $_" }
    gh release download $tag -R jellyfin/jellyfin-desktop -p "*indows*" -D $dir --clobber
    Get-ChildItem $dir\*installer*.zip | ForEach-Object { Expand-Archive $_ $dir -Force }
    $setup = Get-ChildItem $dir -Recurse -Include *.exe, *.msi | Where-Object Name -notmatch "portable|arm64|legacy" | Select-Object -First 1; Write-Host "     using $($setup.Name)"; if (-not $setup) { Check "installer" $false ""; continue }
    $with = if ((Get-Content $setup.FullName -Raw -Encoding Latin1) -match "Inno Setup") { "/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART" } else { "/quiet", "/norestart" }
    $i = Start-Process $setup.FullName -ArgumentList $with -PassThru; if (-not $i.WaitForExit(150000)) { Write-Host "     installer hangs"; Look "setup"; $i.Kill() }
    $jf = (Get-ChildItem "C:\Program Files", "C:\Program Files (x86)", "$env:LOCALAPPDATA\Programs" -Recurse -Filter "*.exe" -ErrorAction SilentlyContinue | Where-Object { $_.Name -match "^jellyfin" -and $_.Name -notmatch "unins|helper" -and $_.FullName -ne $before } | Sort-Object LastWriteTime | Select-Object -Last 1).FullName
    $before = $jf; Write-Host "     $jf"; if (-not $jf) { Check "installed" $false ""; continue }
    $p = Start-Process $jf -PassThru; Start-Sleep 15; Look "jellyfin-$tag-1"; Get-Process | Where-Object Name -match "jellyfin" | ForEach-Object { Write-Host "     running: $($_.Name)"; $_ | Stop-Process -Force }; Start-Sleep 3
    Get-ChildItem $env:LOCALAPPDATA -Filter "*ellyfin*" | ForEach-Object { Get-ChildItem $_.FullName -Recurse -Filter "*.conf" -ErrorAction SilentlyContinue } | ForEach-Object { Write-Host "     $($_.FullName)" }
    $r = Connect "jellyfin" $true; Check "connects" ($r -eq "null") "$r $(Players | ConvertTo-Json -Compress)"
    $p = Start-Process $jf -PassThru; Start-Sleep 15; Look "jellyfin-$tag-2"; $r = Connect "jellyfin" $false; Check "says to close it first" ($r -match "open") $r
    try {
      Mpv "sweetspot-jellyfin" @("set_property", "vo", "null") | Out-Null; Mpv "sweetspot-jellyfin" @("loadfile", "$tmp\film.mkv") | Out-Null; Start-Sleep 2
      # It opens films paused and without sound, until its page chooses a track.
      foreach ($x in @("aid", "auto"), @("vid", "auto"), @("pause", $false)) { Mpv "sweetspot-jellyfin" @("set_property", $x[0], $x[1]) | Out-Null }; Start-Sleep 7; Show | Out-Null
      foreach ($x in "time-pos", "pause", "aid", "current-ao", "audio-device", "current-tracks/video/codec") { Write-Host "     $x $(Mpv "sweetspot-jellyfin" @("get_property", $x))" }
      $d = Mpv "sweetspot-jellyfin" @("get_property", "audio-delay"); Check "a film starts its sound earlier" (& $early $d) "$d, shown $((Players | Where-Object id -eq "jellyfin").ms)"
      On $false; Start-Sleep 3; $d = Mpv "sweetspot-jellyfin" @("get_property", "audio-delay"); Check "off: as it was" ([Math]::Abs($d) -lt 0.001) "$d"; On $true
    } catch { Check "its player answers" $false "$_" }
    Get-Process | Where-Object Name -match "jellyfin" | Stop-Process -Force; Start-Sleep 2
  }
}
Say @{ quit = 1 }; $app.WaitForExit(5000) | Out-Null
Check "nothing left behind" (-not (Test-Path "$env:LOCALAPPDATA\Sweet Spot\lag.txt")) ""
Write-Host "$bad failed"; exit [int]($bad -gt 0)
