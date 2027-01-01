# Real video players on Windows, told of the delay. For a throw-away machine, after windows.ps1's devices
# are in place: it installs mpv, VLC, MPC-HC and Jellyfin's desktop app.
$ErrorActionPreference = "Stop"; $ProgressPreference = "SilentlyContinue"
$exe = "target\release\examples\headless.exe"; $probe = "target\release\examples\probe.exe"; $tmp = "$env:TEMP\players"; New-Item $tmp -ItemType Directory -Force | Out-Null
$script:bad = 0
function Check($name, $ok, $detail) { if ($ok) { Write-Host "ok   $name $detail" } else { Write-Host "FAIL $name $detail"; $script:bad++ } }
foreach ($p in "ffmpeg", "mpvio", "vlc", "mpc-hc-clsid2") { choco install $p -y --no-progress --limit-output | Select-Object -Last 3 | ForEach-Object { Write-Host "     $_" } }
Import-Module "$env:ChocolateyInstall\helpers\chocolateyProfile.psm1"; Update-SessionEnvironment
function Find($name) { $c = Get-Command $name -ErrorAction SilentlyContinue; if ($c -and $c.Source -notmatch "chocolatey\\bin") { return $c.Source }; (Get-ChildItem "C:\Program Files", "C:\Program Files (x86)", "$env:ChocolateyInstall\lib", "$env:LOCALAPPDATA\Programs", "C:\tools" -Recurse -Filter $name -ErrorAction SilentlyContinue | Select-Object -First 1).FullName }
gh release download -R jellyfin/jellyfin-desktop -p "*x64*.exe" -D $tmp\jf --clobber; $setup = Get-ChildItem $tmp\jf\*.exe | Where-Object Name -notmatch "portable|arm" | Select-Object -First 1; Write-Host "     $($setup.Name)"
if ($setup) { $i = Start-Process $setup.FullName -ArgumentList "/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART" -PassThru; if (-not $i.WaitForExit(120000)) { $i.Kill() } }
$mpv = Find "mpv.exe"; $vlc = Find "vlc.exe"; $mpc = Find "mpc-hc64.exe"; $jf = (Get-ChildItem "C:\Program Files", "$env:LOCALAPPDATA\Programs" -Recurse -Filter "*.exe" -ErrorAction SilentlyContinue | Where-Object { $_.Name -match "^jellyfin" -and $_.Name -notmatch "unins|helper" } | Select-Object -First 1).FullName
Write-Host "     $mpv | $vlc | $mpc | $jf"
& ffmpeg -v error -y -f lavfi -i "testsrc=s=320x240:r=25:d=90" -f lavfi -i "sine=440:d=90" -c:v mpeg4 -c:a aac -ac 2 $tmp\film.mkv; & ffmpeg -v error -y -i $tmp\film.mkv -vn -c:a flac $tmp\music.flac

& $probe default "Hi-Fi"
$psi = [Diagnostics.ProcessStartInfo]::new((Resolve-Path $exe)); $psi.RedirectStandardInput = $true; $psi.RedirectStandardOutput = $true; $psi.UseShellExecute = $false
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

Write-Host "-- mpv"
if ($mpv) {
  New-Item "$env:APPDATA\mpv" -ItemType Directory -Force | Out-Null
  Check "connects" ((Connect "mpv" $true) -eq "null") (Players | ConvertTo-Json -Compress)
  $p = Start-Process $mpv -ArgumentList "--vo=null", "--ao=wasapi", "--input-ipc-server=\\.\pipe\t1", $tmp\film.mkv -PassThru; Start-Sleep 8; Show | Out-Null
  $d = Mpv "t1" @("get_property", "audio-delay"); Check "a film starts its sound earlier" (& $early $d) "$d"
  Say @{ setup = @{ on = $true; rules = @{ others = $true; apps = @{ mpv = $false } } } }; Start-Sleep 3
  $d = Mpv "t1" @("get_property", "audio-delay"); Check "not when it is left out" ([Math]::Abs($d) -lt 0.001) "$d"; On $true; $p.Kill()
  $p = Start-Process $mpv -ArgumentList "--vo=null", "--ao=wasapi", "--input-ipc-server=\\.\pipe\t2", $tmp\music.flac -PassThru; Start-Sleep 6
  $d = Mpv "t2" @("get_property", "audio-delay"); Check "music is left alone" ($d -eq 0) "$d"; $p.Kill()
} else { Check "mpv installed" $false "" }

Write-Host "-- VLC"
if ($vlc) {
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
} else { Check "VLC installed" $false "" }

Write-Host "-- MPC-HC"
if ($mpc) {
  Check "connects" ((Connect "mpc" $true) -eq "null") ""
  $p = Start-Process $mpc -ArgumentList "`"$tmp\film.mkv`"", "/new" -PassThru; Start-Sleep 10; Show | Out-Null; $p.Refresh(); Write-Host "     $($p.MainWindowTitle)"
  $d = (Players | Where-Object id -eq "mpc").ms; Check "a film starts its sound earlier" ($d -ge 20 -and $d -le 150) "$d"
  On $false; Start-Sleep 3; $d = (Players | Where-Object id -eq "mpc").ms; Check "off: as it was" ($null -eq $d) "$d"; On $true; Start-Sleep 4
  $d = (Players | Where-Object id -eq "mpc").ms; Check "on again" ($d -ge 20 -and $d -le 150) "$d"
  Add-Type -AssemblyName System.Windows.Forms, System.Drawing; $b = [Windows.Forms.Screen]::PrimaryScreen.Bounds; $i = [Drawing.Bitmap]::new($b.Width, $b.Height); [Drawing.Graphics]::FromImage($i).CopyFromScreen(0, 0, 0, 0, $i.Size); $i.Save("$pwd\players.png")
  $p.Kill(); Start-Sleep 2; $p = Start-Process $mpc -ArgumentList "`"$tmp\music.flac`"", "/new" -PassThru; Start-Sleep 7
  $d = (Players | Where-Object id -eq "mpc").ms; Check "music is left alone" ($null -eq $d) "$d"; $p.Kill()
} else { Check "MPC-HC installed" $false "" }

Write-Host "-- Jellyfin"
if ($jf) {
  $p = Start-Process $jf -PassThru; Start-Sleep 15; Get-Process | Where-Object Name -match "jellyfin" | Stop-Process -Force; Start-Sleep 3
  Get-ChildItem $env:LOCALAPPDATA -Filter "*ellyfin*" | ForEach-Object { Get-ChildItem $_.FullName -Recurse -Filter "*.conf" -ErrorAction SilentlyContinue } | ForEach-Object { Write-Host "     $($_.FullName)" }
  $r = Connect "jellyfin" $true; Check "connects" ($r -eq "null") "$r $(Players | ConvertTo-Json -Compress)"
  $p = Start-Process $jf -PassThru; Start-Sleep 15
  try {
    Mpv "sweetspot-jellyfin" @("set_property", "vo", "null") | Out-Null; Mpv "sweetspot-jellyfin" @("loadfile", "$tmp\film.mkv") | Out-Null; Start-Sleep 8; Show | Out-Null
    $d = Mpv "sweetspot-jellyfin" @("get_property", "audio-delay"); Check "a film starts its sound earlier" (& $early $d) "$d $((Players | Where-Object id -eq "jellyfin").ms)"
    On $false; Start-Sleep 3; $d = Mpv "sweetspot-jellyfin" @("get_property", "audio-delay"); Check "off: as it was" ([Math]::Abs($d) -lt 0.001) "$d"
  } catch { Check "its player answers" $false "$_" }
  Get-Process | Where-Object Name -match "jellyfin" | Stop-Process -Force
} else { Check "Jellyfin installed" $false "" }
Say @{ quit = 1 }; $app.WaitForExit(5000) | Out-Null
Check "nothing left behind" (-not (Test-Path "$env:LOCALAPPDATA\Sweet Spot\lag.txt")) ""
Write-Host "$bad failed"; exit [int]($bad -gt 0)
