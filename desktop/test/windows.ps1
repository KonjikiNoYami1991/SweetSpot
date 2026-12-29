# End-to-end check on Windows, meant for a throw-away machine: it installs VB-CABLE, and Scream
# (an output with nothing behind it) to stand in for the speakers.
$ErrorActionPreference = "Stop"
$exe = "target\release\examples\headless.exe"; $probe = "target\release\examples\probe.exe"
Start-Service Audiosrv
if (-not ((& $probe list) -match "CABLE")) {
  Invoke-WebRequest https://download.vb-audio.com/Download_CABLE/VBCABLE_Driver_Pack46.zip -OutFile $env:TEMP\vb.zip
  Expand-Archive $env:TEMP\vb.zip $env:TEMP\vb -Force
  Get-ChildItem $env:TEMP\vb\*win10.cat | ForEach-Object {
    $c = (Get-AuthenticodeSignature $_).SignerCertificate
    if ($c) { Export-Certificate -Cert $c -FilePath $env:TEMP\vb.cer | Out-Null; Import-Certificate $env:TEMP\vb.cer -CertStoreLocation Cert:\LocalMachine\TrustedPublisher | Out-Null }
  }
  Start-Process $env:TEMP\vb\VBCABLE_Setup_x64.exe -ArgumentList "-i", "-h" -Wait -NoNewWindow
  Invoke-WebRequest https://github.com/duncanthrax/scream/releases/download/4.0/Scream4.0.zip -OutFile $env:TEMP\sc.zip
  Expand-Archive $env:TEMP\sc.zip $env:TEMP\sc -Force
  $dir = (Get-ChildItem $env:TEMP\sc -Recurse -Filter Scream.inf | Where-Object { $_.FullName -match "x64" } | Select-Object -First 1).DirectoryName
  Export-Certificate -Cert (Get-AuthenticodeSignature "$dir\Scream.sys").SignerCertificate -FilePath $env:TEMP\sc.cer | Out-Null
  Import-Certificate $env:TEMP\sc.cer -CertStoreLocation Cert:\LocalMachine\TrustedPublisher | Out-Null
  $devcon = (Get-ChildItem $env:TEMP\sc -Recurse -Filter "devcon*x64*.exe" | Select-Object -First 1).FullName
  & $devcon install "$dir\Scream.inf" "*Scream"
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
$speak = $s.devices | Where-Object { $_.name -like "*Scream*" } | Select-Object -First 1
Check "two outputs" ($cable -and $speak) "$($cable.name) / $($speak.name), $($speak.channels) channels"
if (-not ($cable -and $speak)) { $app.Kill(); exit 1 }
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
Write-Host "-- off"
Say @{ setup = @{ on = $false } }; Start-Sleep 2; $s, $st = Show; Check "off" (-not $s.running) ""
Say @{ quit = 1 }; $app.WaitForExit(5000) | Out-Null
$p, $q | ForEach-Object { try { $_.Kill() } catch {} }
Write-Host "$script:bad failed"; exit $script:bad
