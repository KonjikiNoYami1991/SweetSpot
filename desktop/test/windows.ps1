# End-to-end check on Windows, meant for a throw-away machine: it installs VB-CABLE
# and Hi-Fi Cable to stand in for the speakers.
$ErrorActionPreference = "Stop"
$exe = "target\release\examples\headless.exe"; $probe = "target\release\examples\probe.exe"
Start-Service Audiosrv
function Trust($dir) {
  Get-ChildItem $dir -Recurse -Include *.cat, *.sys | ForEach-Object {
    $sig = Get-AuthenticodeSignature $_; Write-Host "     $($_.Name): $($sig.Status)"
    if ($sig.SignerCertificate) { Export-Certificate -Cert $sig.SignerCertificate -FilePath $env:TEMP\t.cer | Out-Null; Import-Certificate $env:TEMP\t.cer -CertStoreLocation Cert:\LocalMachine\TrustedPublisher | Out-Null }
  }
}
# A driver Windows wants to ask about would wait for ever: nobody is there to answer.
function Install($exe, $with) {
  $i = Start-Process $exe -ArgumentList $with -PassThru -NoNewWindow
  if (-not $i.WaitForExit(60000)) { Write-Host "     $exe hangs"; $i.Kill() }
}
if (-not ((& $probe list) -match "CABLE")) {
  $ProgressPreference = "SilentlyContinue"
  Invoke-WebRequest https://download.vb-audio.com/Download_CABLE/VBCABLE_Driver_Pack46.zip -OutFile $env:TEMP\vb.zip
  Invoke-WebRequest https://download.vb-audio.com/Download_CABLE/HiFiCableAsioBridgeSetup_v1007.zip -OutFile $env:TEMP\hf.zip
  foreach ($z in "vb", "hf") { Expand-Archive $env:TEMP\$z.zip $env:TEMP\$z -Force; Trust $env:TEMP\$z }
  Install $env:TEMP\vb\VBCABLE_Setup_x64.exe @("-i", "-h")
  Install $env:TEMP\hf\HiFiCableAsioBridgeSetup.exe @("-i", "-h")
  Start-Sleep 4; Restart-Service Audiosrv -Force; Start-Sleep 3
}
Write-Host "-- devices"; & $probe list
if ($args[0] -eq "devices") { exit 0 } # for the other tests
$script:bad = 0
function Check($name, $ok, $detail) { if ($ok) { Write-Host "ok   $name $detail" } else { Write-Host "FAIL $name $detail"; $script:bad++ } }
# Levels as a table: [channel][frequency], 0 dB = as loud as it was played.
function Hear($dev, $freqs, $secs = 2) { $o = & $probe hear $dev $freqs $secs; Write-Host ("     " + ($o -join " | ")); $t = @{}; foreach ($l in $o) { if ($l -match "^(\d+): (.*)$") { $t[[int]$Matches[1]] = @($Matches[2].Split(" ") | ForEach-Object { [double]$_ }) } }; $t }
$psi = [Diagnostics.ProcessStartInfo]::new((Resolve-Path $exe)); $psi.RedirectStandardInput = $true; $psi.RedirectStandardOutput = $true; $psi.UseShellExecute = $false
function Open() { $script:app = [Diagnostics.Process]::Start($psi) }
function Close() { Say @{ quit = 1 }; $script:app.WaitForExit(5000) | Out-Null }
function Say($o) { $app.StandardInput.WriteLine(($o | ConvertTo-Json -Compress -Depth 6)); $app.StandardInput.Flush() }
function Show() { Say @{ show = 1 }; $s = $app.StandardOutput.ReadLine() | ConvertFrom-Json; $st = $app.StandardOutput.ReadLine(); Write-Host "     $([regex]::Match($st, 'src_n: \d+, kind: \w+')) $([regex]::Match($st, 'delay_ms.*'))"; @($s, $st) }
foreach ($n in "good", "other", "third") { Copy-Item $probe target\release\examples\$n.exe -Force }
function Play($who, $freqs, $secs, $more = @()) { Start-Process "target\release\examples\$who.exe" -ArgumentList (@("play", "default", $freqs, $secs) + $more) -PassThru -NoNewWindow }
function Near($x, $y, $by = 0.7) { [Math]::Abs($x - $y) -lt $by }

Write-Host "-- without a cable: the programs play on the speakers, and so do we"
& $probe default "Hi-Fi"; $down = @{ profile = "stereo"; upMode = "off"; volume = -12 }
$p = Play good "440,550" 300; Start-Sleep 1; Open
Say @{ params = $down }; Say @{ setup = @{ on = $true } }; Start-Sleep 4
$s, $st = Show
Check "runs, no cable, no complaint" ($s.running -and -not $s.capture -and -not $s.problem) ($s.problem | ConvertTo-Json -Compress)
$h = Hear "Hi-Fi" "440,550"; Check "sound 12 dB down, sides apart" ((Near $h[0][0] -12) -and (Near $h[1][1] -12) -and $h[0][1] -lt -45) ""
$q = Play other "1000,1100" 300; Start-Sleep 4
$h = Hear "Hi-Fi" "440,1000"; Check "a program that starts later, too" ((Near $h[0][0] -12) -and (Near $h[0][1] -12)) ""
Say @{ setup = @{ on = $true; rules = @{ others = $true; apps = @{ other = $false } } } }; Start-Sleep 2
$h = Hear "Hi-Fi" "440,1000"; Check "left out while it plays" ((Near $h[0][0] -12) -and (Near $h[0][1] 0 0.1)) ""
Say @{ setup = @{ on = $true; rules = @{ others = $false; apps = @{ other = $true } } } }; Start-Sleep 4
$s, $st = Show; $h = Hear "Hi-Fi" "440,1000"; Check "only that one" ((Near $h[0][0] 0 0.1) -and (Near $h[0][1] -12)) ""
& $probe session $p.Id simple 0.5; Say @{ setup = @{ on = $true } }; Start-Sleep 4
$h = Hear "Hi-Fi" "440,1000"; Check "the volume mixer still works" ((Near $h[0][0] -18) -and (Near $h[0][1] -12)) ""; & $probe session $p.Id simple 1
Write-Host "-- programs that fade in, the second one started by the first: nothing may be turned up by mistake"
$t = Play third "300,300" 40 @("2", "700,700"); $w = & $probe watch "Hi-Fi" "440,300,700" 12; Write-Host ("     " + ($w -join " | "))
$peak = [double]([regex]::Match($w[0], "peak ([\d.]+)").Groups[1].Value); Check "no blast" ($peak -gt 0.05 -and $peak -lt 0.45) "peak $peak"
$h = Hear "Hi-Fi" "300,700"; Check "both are processed" ((Near $h[0][0] -12) -and (Near $h[0][1] -12)) ""
Write-Host "-- killed: the programs must not stay silent"
$app.Kill(); Start-Sleep 2; $h = Hear "Hi-Fi" "440,1000"; Check "volume given back" ((Near $h[0][0] 0 0.1) -and (Near $h[0][1] 0 0.1)) ""
Open; Say @{ params = $down }; Say @{ setup = @{ on = $true } }; Start-Sleep 3; $q.Kill(); Start-Sleep 1; Say @{ setup = @{ on = $false } }; Start-Sleep 2
$q = Play other "1000,1100" 300; Start-Sleep 2; $h = Hear "Hi-Fi" "440,1000"; Check "off, also for a program closed in the meantime" ((Near $h[0][0] 0 0.1) -and (Near $h[0][1] 0 0.1)) ""
Write-Host "-- the computer is switched off: everything ends at once, and at the next login Windows runs us"
Say @{ setup = @{ on = $true } }; Start-Sleep 4
$once = (Get-ItemProperty HKCU:\Software\Microsoft\Windows\CurrentVersion\RunOnce -ErrorAction SilentlyContinue)."Sweet Spot volumes"; Check "asked for the next login" ($once -match "--restore") $once
Get-Process headless | Where-Object { $_.Id -ne $app.Id } | Stop-Process -Force; $app.Kill(); $q.Kill(); Start-Sleep 1
& $exe --restore; $q = Play other "1000,1100" 300; Start-Sleep 2; $h = Hear "Hi-Fi" "440,1000"; Check "volumes right again" ((Near $h[0][0] 0 0.1) -and (Near $h[0][1] 0 0.1)) ""
Open; Say @{ params = $down }; Say @{ setup = @{ on = $true } }; Start-Sleep 3; Close; Start-Sleep 1; $h = Hear "Hi-Fi" "440,1000"; Check "closed" ((Near $h[0][0] 0 0.1) -and (Near $h[0][1] 0 0.1)) ""
$p, $q | ForEach-Object { try { $_.Kill() } catch {} }
Write-Host "-- a program takes the output for itself, before us and then while we play"
function Take($secs) { Start-Process "target\release\examples\third.exe" -ArgumentList @("take", "Hi-Fi", "440,550", $secs) -PassThru -NoNewWindow }
& $probe default "Hi-Fi"; $x = Take 10; Start-Sleep 2;
$o = (& $probe play "Hi-Fi" "440,550" 1 2>&1 | Out-String); Check "Windows refuses the others" ($o -match "8889000A") $o.Trim()
Open; Say @{ params = $down }; Say @{ setup = @{ on = $true } }; Start-Sleep 3
$s, $st = Show; Check "says who it is" ($s.problem.what -eq "busy" -and $s.problem.detail -eq "third" -and -not $s.running) "$($x.HasExited) $($s.problem | ConvertTo-Json -Compress)";
$x.WaitForExit(20000) | Out-Null; $p = Play good "1000,1100" 300; Start-Sleep 5
$s, $st = Show; $h = Hear "Hi-Fi" "1000,1100"; Check "starts by itself once it is free" ($s.running -and -not $s.problem -and (Near $h[0][0] -12)) ($s.problem | ConvertTo-Json -Compress)
# While others play, Windows may say no: then nothing happened, and we ask again.
foreach ($i in 1..5) { $x = Take 12; Start-Sleep 4; if (-not $x.HasExited) { break } }
$s, $st = Show; Check "taken while we play" ($x.HasExited -or ($s.problem.what -eq "busy" -and -not $s.running)) "$($x.HasExited) $($s.problem | ConvertTo-Json -Compress)";
$x.WaitForExit(20000) | Out-Null; try { $p.Kill() } catch {}; $p = Play good "1000,1100" 300; Start-Sleep 5
$s, $st = Show; $h = Hear "Hi-Fi" "1000,1100"; Check "and back again" ($s.running -and -not $s.problem -and (Near $h[0][0] -12)) ($s.problem | ConvertTo-Json -Compress)
Write-Host "-- the output we were told to use is taken: programs on another one go on, untouched"
$hf = $s.devices | Where-Object { $_.name -match "Hi-?Fi" } | Select-Object -First 1
$p.Kill(); & $probe default "CABLE Input"; $p = Play good "1000,1100" 300; Say @{ setup = @{ on = $true; output = $hf.id } }; Start-Sleep 4
$s, $st = Show; $h = Hear "Hi-Fi" "1000,1100"; Check "plays on the other output" (Near $h[0][0] -12) ""
$x = Take 14; Start-Sleep 4; $w = & $probe watch "CABLE Input" "1000,1100" 5; Write-Host ("     " + ($w -join " | "))
Check "the program is not turned down meanwhile" (Near ([double]($w[1].Split(" ")[1])) 0 0.3) ""
$x.WaitForExit(20000) | Out-Null; Start-Sleep 4; $s, $st = Show; $h = Hear "Hi-Fi" "1000,1100"; Check "then on the other output again" (Near $h[0][0] -12) ""
Close; $p.Kill(); & $probe default "Hi-Fi"
Write-Host "-- the person wants no program to take the output: Windows refuses, and gets its setting back"
$none = & $probe exclusive "Hi-Fi"; Check "allowed before" ($none -eq "allowed") $none
Open; Say @{ params = $down }; Say @{ setup = @{ on = $true; share = $true } }; Start-Sleep 4; $s, $st = Show
$now = & $probe exclusive "Hi-Fi"; Check "refused while on" ($now -eq "refused" -and $s.running -and -not $s.problem) "$now $($s.problem | ConvertTo-Json -Compress)"
$o = (& $probe take "Hi-Fi" "440,550" 1 2>&1 | Out-String); Check "a program that tries is told no" ($o -match "8889000E" -or $o -match "8889000A" -or $o -match "UnsupportedFormat") $o.Trim()
$p = Play good "1000,1100" 300; Start-Sleep 4; $h = Hear "Hi-Fi" "1000,1100"; Check "the others play on" (Near $h[0][0] -12) ""
Say @{ setup = @{ on = $true } }; Start-Sleep 1; $now = & $probe exclusive "Hi-Fi"; Check "allowed again when the choice changes" ($now -eq "allowed") $now
Say @{ setup = @{ on = $true; share = $true } }; Start-Sleep 1; $app.Kill(); Start-Sleep 2; $now = & $probe exclusive "Hi-Fi"; Check "and after a crash" ($now -eq "allowed") $now
$x = Take 12; Start-Sleep 3; Open; Say @{ params = $down }; Say @{ setup = @{ on = $true; share = $true } }; Start-Sleep 5; $s, $st = Show
Write-Host "     chosen while a program has it: $($s.problem | ConvertTo-Json -Compress), program gone: $($x.HasExited)"
$x.WaitForExit(20000) | Out-Null; Close; $p.Kill(); $now = & $probe exclusive "Hi-Fi"; Check "and when we are closed" ($now -eq "allowed") $now
Write-Host "-- the same without an administrator's rights"
$pw = "Sw33t-" + [Guid]::NewGuid(); $who = "plain"; New-LocalUser $who -Password (ConvertTo-SecureString $pw -AsPlainText -Force) | Out-Null; Add-LocalGroupMember Users $who -ErrorAction SilentlyContinue
$dir = "C:\Users\Public\probe"; New-Item $dir -ItemType Directory -Force | Out-Null; Copy-Item $probe $dir
$cred = [PSCredential]::new($who, (ConvertTo-SecureString $pw -AsPlainText -Force))
foreach ($v in 0, 1) { try { Start-Process "$dir\probe.exe" -ArgumentList @("exclusive", "Hi-Fi", $v) -Credential $cred -WorkingDirectory $dir -Wait -RedirectStandardOutput "$dir\out.txt" -RedirectStandardError "$dir\err.txt"; Write-Host "     plain user, $v : $(Get-Content $dir\out.txt, $dir\err.txt)" } catch { Write-Host "     $_" } }
Write-Host "-- delay, in ms: what we add to a program, mode by mode"
& $probe layout "CABLE Input" 6; Start-Sleep 1; & $probe default "CABLE Input"; Start-Sleep 1
$own = @{ probe = $false }
function Delay($name, $params, $setup) {
  if ($params) { Say @{ params = $params }; Say @{ setup = $setup }; Start-Sleep 1 }
  $job = Start-Job { param($d, $p) Set-Location $d; & $p delay default 20 good.exe } -ArgumentList "$pwd", $probe
  if ($params) { Start-Sleep 9; Say @{ show = 1 }; $s = $app.StandardOutput.ReadLine() | ConvertFrom-Json; $st = $app.StandardOutput.ReadLine() }
  $o = $job | Receive-Job -Wait; $says = [regex]::Match("$st", "delay_ms: Some\(([\d.]+)").Groups[1].Value
  Write-Host ("     {0,-26} {1} | the app says {2} {3} {4}" -f $name, "$o", $says, ($s.problem | ConvertTo-Json -Compress), [regex]::Match("$st", "trouble.*"))
  @([double]([regex]::Match("$o", "added ([\d.]+)").Groups[1].Value), [double]([regex]::Match("$o", "windows ([\d.]+)").Groups[1].Value), [double]("0$says"))
}
& target\release\examples\third.exe taplag default 4 good.exe | ForEach-Object { Write-Host "     $_" }
$null = Delay "no app"; Open; $all = @{ on = $true; rules = @{ others = $true; apps = $own } }
$z = Delay "left out" @{ profile = "s51" } @{ on = $true; rules = @{ others = $true; apps = $own + @{ good = $false } } }; Check "a program left out is not delayed" ($z[0] -lt 0.1) "$($z[0])"
$worst = 0; foreach ($i in 1..12) { $o = & $probe delay default 10 good.exe | Out-String; $v = [double]([regex]::Match($o, "added ([\d.]+)").Groups[1].Value); $worst = [Math]::Max($worst, $v); if ($v -gt 0.1) { Write-Host "     again left out $i $($o.Trim())" } }
Check "never, 12 times" ($worst -lt 0.1) "$worst"
foreach ($m in "off", "copy", "surround", "freesurround") { $z = Delay "5.1, upmix $m" @{ profile = "s51"; upMode = $m } $all; Check "short, and the app knows" ($z[0] -gt 5 -and $z[0] -lt 75 -and (Near $z[0] $z[2] 14)) "$($z[0]) / $($z[2])" }
$mute = 0; foreach ($i in 1..30) { Say @{ params = @{ profile = "s51"; upMode = @("off", "copy", "surround", "freesurround")[$i % 4] } }; $o = & $probe delay default 9 good.exe | Out-String; if ($o -notmatch "level 0\.[1-9]" -or [double]([regex]::Match($o, "added ([\d.]+)").Groups[1].Value) -lt 5) { $mute++; Say @{ show = 1 }; $null = $app.StandardOutput.ReadLine(); Write-Host "     again $i $($o.Trim()) $($app.StandardOutput.ReadLine())" } }
Check "never silent and never forgotten, 30 times" ($mute -eq 0) "$mute"
$null = Delay "headphones, sound field" @{ profile = "headphones"; upMode = "freesurround" } $all
Close; & $probe layout "CABLE Input" 2; & $probe default "Hi-Fi"
Write-Host "-- 5.1, on the same device and on another"
$six = "440,550,660,770,880,990"; & $probe layout "CABLE Input" 6; Start-Sleep 1; & $probe default "CABLE Input"; & $probe list
$p = Play good $six 300; Start-Sleep 1; Open; Say @{ params = @{ profile = "s51"; upMode = "off"; volume = -12 } }; Say @{ setup = @{ on = $true } }; Start-Sleep 4
$s, $st = Show; $h = Hear "CABLE Input" $six
Check "six channels, each in its place" (@(0..5 | Where-Object { -not (Near $h[$_][$_] -12) }).Count -eq 0 -and $h[0][2] -lt -45 -and $h[2][0] -lt -45) ""
$hf = $s.devices | Where-Object { $_.name -match "Hi-?Fi" } | Select-Object -First 1
Say @{ params = @{ profile = "stereo"; upMode = "off" } }; Say @{ setup = @{ on = $true; output = $hf.id } }; Start-Sleep 4
$s, $st = Show; $h = Hear "Hi-Fi" "440,660,880"; Check "5.1 to stereo on another output" ($st -match "src_n: 6" -and $h[0][0] -gt -15 -and $h[0][1] -gt -20 -and $h[1][0] -lt -45) ""
Close; $p.Kill(); & $probe layout "CABLE Input" 2; & $probe default "Hi-Fi"; Start-Sleep 1

Write-Host "-- through a cable"
Open
Start-Sleep 2
$s, $st = Show; $s | ConvertTo-Json -Depth 5 | Write-Host
$cable = $s.devices | Where-Object { $_.name -like "CABLE Input*" } | Select-Object -First 1
$speak = $s.devices | Where-Object { $_.name -match "Hi-?Fi" } | Select-Object -First 1
Check "two outputs" ($cable -and $speak) "$($cable.name) / $($speak.name), $($speak.channels) channels"
if (-not ($cable -and $speak)) { $app.Kill(); Get-PnpDevice -Class MEDIA | Format-Table -AutoSize | Out-String | Write-Host; Get-Content C:\Windows\INF\setupapi.dev.log -Tail 25 | Write-Host; exit 1 }
$on = @{ on = $true; capture = $cable.id; output = $speak.id }
Say @{ params = @{ profile = "stereo"; upMode = "off" } }; Say @{ setup = $on }; Start-Sleep 3
$p = Play good "440,550" 120; Start-Sleep 2
$s, $st = Show
Check "runs, on the chosen devices" ($s.running -and $s.output -eq $speak.id -and $s.capture -eq $cable.id) ($s.problem | ConvertTo-Json -Compress)
Check "sees the program" ($s.apps | Where-Object { $_.id -eq "good" -and $_.playing }) ($s.apps | ConvertTo-Json -Compress)
$h = Hear $speak.name "440,550"
Check "sound arrives, sides apart" ([Math]::Abs($h[0][0]) -lt 1.5 -and $h[0][1] -lt -40 -and [Math]::Abs($h[1][1]) -lt 1.5) ""
Write-Host "-- one program left out"
Say @{ setup = $on + @{ rules = @{ others = $true; apps = @{ other = $false } } } }
Say @{ params = @{ profile = "stereo"; upMode = "off"; volume = -12 } }
# The probe never looks for a new output while it plays, as some programs do: it has to start again.
$q = Play other "1000,1100" 90; Start-Sleep 3; $q.Kill(); Start-Sleep 1; $q = Play other "1000,1100" 90; Start-Sleep 3
$s, $st = Show; Check "no complaint" (-not $s.problem) ($s.problem | ConvertTo-Json -Compress)
$h = Hear $speak.name "440,1000"
Check "left-out program untouched, the other 12 dB down" ([Math]::Abs($h[0][1]) -lt 0.5 -and [Math]::Abs($h[0][0] + 12) -lt 0.7) ""
# Let back in while it is not running: Windows would send it to the old output again.
$q.Kill(); Start-Sleep 1; Say @{ setup = $on }; $q = Play other "1000,1100" 90; Start-Sleep 3; $q.Kill(); Start-Sleep 1; $q = Play other "1000,1100" 90; Start-Sleep 3
$h = Hear $speak.name "440,1000"; Check "let back in" ([Math]::Abs($h[0][1] + 12) -lt 0.7) ""
Write-Host "-- volume keys: they move the cable's volume, and must count once"
Say @{ params = @{ profile = "stereo"; upMode = "off" } }; & $probe volume $cable.name -12; Start-Sleep 2
$h = Hear $cable.name "440,1000"; $h = Hear $speak.name "440,1000"; Check "12 dB down" ([Math]::Abs($h[0][0] + 12) -lt 0.7) ""
& $probe volume $cable.name 0
Write-Host "-- off"
Say @{ setup = @{ on = $false } }; Start-Sleep 2; $s, $st = Show; Check "off" (-not $s.running) ""
Close
$p, $q | ForEach-Object { try { $_.Kill() } catch {} }
Write-Host "$script:bad failed"; exit $script:bad
