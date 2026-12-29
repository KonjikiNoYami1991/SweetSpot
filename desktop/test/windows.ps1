# End-to-end check on Windows, meant for a throw-away machine: it installs VB-CABLE
# twice, the second one to stand in for the speakers. Scream's package only brings devcon.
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
  Invoke-WebRequest https://github.com/duncanthrax/scream/releases/download/4.0/Scream4.0.zip -OutFile $env:TEMP\sc.zip
  & $probe list | Out-Null
  foreach ($z in "vb", "sc") { Expand-Archive $env:TEMP\$z.zip $env:TEMP\$z -Force; Trust $env:TEMP\$z }
  Install $env:TEMP\vb\VBCABLE_Setup_x64.exe @("-i", "-h")
  # A second cable, by hand: Windows tells them apart by their id.
  $devcon = (Get-ChildItem $env:TEMP\sc -Recurse -Filter "devcon*x64*.exe" | Select-Object -First 1).FullName
  Install $devcon @("install", "$env:TEMP\vb\vbMmeCable64_win10.inf", "VBAudioVACWDM")
  Start-Sleep 4; Restart-Service Audiosrv -Force; Start-Sleep 3
}
Write-Host "-- devices"; & $probe list
$script:bad = 0
function Check($name, $ok, $detail) { if ($ok) { Write-Host "ok   $name $detail" } else { Write-Host "FAIL $name $detail"; $script:bad++ } }
# Levels as a table: [channel][frequency], 0 dB = as loud as it was played.
function Hear($dev, $freqs, $secs = 2) { $o = & $probe hear $dev $freqs $secs; Write-Host ("     " + ($o -join " | ")); $t = @{}; foreach ($l in $o) { if ($l -match "^(\d+): (.*)$") { $t[[int]$Matches[1]] = @($Matches[2].Split(" ") | ForEach-Object { [double]$_ }) } }; $t }
$psi = [Diagnostics.ProcessStartInfo]::new((Resolve-Path $exe)); $psi.RedirectStandardInput = $true; $psi.RedirectStandardOutput = $true; $psi.UseShellExecute = $false
$app = [Diagnostics.Process]::Start($psi)
function Say($o) { $app.StandardInput.WriteLine(($o | ConvertTo-Json -Compress -Depth 6)); $app.StandardInput.Flush() }
function Show() { Say @{ show = 1 }; $s = $app.StandardOutput.ReadLine() | ConvertFrom-Json; $st = $app.StandardOutput.ReadLine(); Write-Host "     $st"; @($s, $st) }
Start-Sleep 2
$s, $st = Show; $s | ConvertTo-Json -Depth 5 | Write-Host
$cable = $s.devices | Where-Object { $_.name -like "CABLE Input*" } | Select-Object -First 1
$speak = $s.devices | Where-Object { $_.name -like "CABLE Input*" } | Select-Object -Skip 1 -First 1
Check "two outputs" ($cable -and $speak) "$($cable.name) / $($speak.name), $($speak.channels) channels"
if (-not ($cable -and $speak)) { $app.Kill(); Get-PnpDevice -Class MEDIA | Format-Table -AutoSize | Out-String | Write-Host; Get-Content C:\Windows\INF\setupapi.dev.log -Tail 60 | Write-Host; exit 1 }
Copy-Item $probe target\release\examples\good.exe -Force; Copy-Item $probe target\release\examples\other.exe -Force
function Play($who, $freqs, $secs) { Start-Process "target\release\examples\$who.exe" -ArgumentList "play", "default", $freqs, $secs -PassThru -NoNewWindow }
$on = @{ on = $true; capture = $cable.id; output = $speak.id }
Say @{ params = @{ profile = "stereo"; upMode = "off" } }; Say @{ setup = $on }; Start-Sleep 3
$p = Play good "440,550" 60; Start-Sleep 2
$s, $st = Show
Check "runs, on the chosen devices" ($s.running -and $s.output -eq $speak.id -and $s.capture -eq $cable.id) ($s.problem | ConvertTo-Json -Compress)
Check "sees the program" ($s.apps | Where-Object { $_.id -eq "good" -and $_.playing }) ($s.apps | ConvertTo-Json -Compress)
$h = Hear $speak.name "440,550"
Check "sound arrives, sides apart" ([Math]::Abs($h[0][0]) -lt 0.5 -and $h[0][1] -lt -60 -and [Math]::Abs($h[1][1]) -lt 0.5) ""
Write-Host "-- one program left out"
Say @{ setup = $on + @{ rules = @{ others = $true; apps = @{ other = $false } } } }
Say @{ params = @{ profile = "stereo"; upMode = "off"; volume = -12 } }
$q = Play other "1000,1100" 40; Start-Sleep 4
$s, $st = Show; Check "no complaint" (-not $s.problem) ($s.problem | ConvertTo-Json -Compress)
$h = Hear $speak.name "440,1000"
Check "left-out program untouched, the other 12 dB down" ([Math]::Abs($h[0][1]) -lt 0.5 -and [Math]::Abs($h[0][0] + 12) -lt 0.7) ""
Say @{ setup = $on }; Start-Sleep 3
$h = Hear $speak.name "440,1000"; Check "let back in" ([Math]::Abs($h[0][1] + 12) -lt 0.7) ""
Write-Host "-- volume keys: they move the cable's volume, and must count once"
Say @{ params = @{ profile = "stereo"; upMode = "off" } }; & $probe volume $cable.name -12; Start-Sleep 2
$h = Hear $cable.name "440,1000"; $h = Hear $speak.name "440,1000"; Check "12 dB down" ([Math]::Abs($h[0][0] + 12) -lt 0.7) ""
& $probe volume $cable.name 0
Write-Host "-- off"
Say @{ setup = @{ on = $false } }; Start-Sleep 2; $s, $st = Show; Check "off" (-not $s.running) ""
Say @{ quit = 1 }; $app.WaitForExit(5000) | Out-Null
$p, $q | ForEach-Object { try { $_.Kill() } catch {} }
Write-Host "$script:bad failed"; exit $script:bad
