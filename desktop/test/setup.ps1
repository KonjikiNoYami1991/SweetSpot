# The Windows installer, as a person would meet it. For a throw-away machine.
# setup.ps1 NEW OLD: OLD is an installer that knows only "for this user", as the first ones did.
param($new, $old)
$ErrorActionPreference = "Stop"
$name = "Sweet Spot"; $exe = "sweet-spot.exe"
$all = "$env:ProgramFiles\$name"; $run = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Run"; $once = "HKCU:\Software\Microsoft\Windows\CurrentVersion\RunOnce"
$key = "Software\Microsoft\Windows\CurrentVersion\Uninstall\$name"
$settings = "$env:APPDATA\io.github.konjikinoyami1991.sweetspot\settings.json"
$script:bad = 0
function Check($what, $ok, $detail) { if ($ok) { Write-Host "ok   $what" } else { Write-Host "FAIL $what $detail"; $script:bad++ } }
function Go($file, $with) { $p = Start-Process $file -ArgumentList $with -PassThru; if (-not $p.WaitForExit(120000)) { $p.Kill(); throw "$file $with hangs" } }
function Where-Is($hive) { $k = Get-ItemProperty "${hive}:\$key" -ErrorAction SilentlyContinue; if ($k) { Split-Path $k.UninstallString.Trim('"') } }
function Start-It($dir) { $p = Start-Process "$dir\$exe" -ArgumentList "--hidden" -PassThru; Start-Sleep 6; if ($p.HasExited) { throw "the app closed by itself" }; $p }
function Links() { @("$env:APPDATA", "$env:ProgramData" | ForEach-Object { Get-ChildItem "$_\Microsoft\Windows\Start Menu\Programs" -Recurse -Filter "$name.lnk" }) }
function Icons() { @("$env:USERPROFILE\Desktop", "$env:PUBLIC\Desktop" | ForEach-Object { Get-ChildItem $_ -Filter "$name*.lnk" }) }
function Target($l) { (New-Object -ComObject WScript.Shell).CreateShortcut($l.FullName).TargetPath }
function One-Copy($what, $here, $hive, $other) {
  $l = Links
  Check "$what`: one copy, in its place" ((Test-Path "$here\$exe") -and (Where-Is $hive) -eq $here -and -not (Where-Is $other)) "$(Where-Is HKLM) / $(Where-Is HKCU)"
  $d = Icons; Check "$what`: one icon on the desktop" ($d.Count -eq 1 -and (Target $d[0]) -eq "$here\$exe") ($d | ForEach-Object { "$($_.FullName) to $(Target $_)" })
  Check "$what`: one link in the start menu" ($l.Count -eq 1 -and (Target $l[0]) -eq "$here\$exe") ($l | ForEach-Object { "$($_.FullName) to $(Target $_)" })
}

Write-Host "-- the first installer, then the new one for all users"
Go $old "/S"; $mine = Where-Is HKCU; One-Copy "old" $mine HKCU HKLM
New-Item (Split-Path $settings) -ItemType Directory -Force | Out-Null; Set-Content $settings '{"on":false,"mark":7}' -NoNewline
$p = Start-It $mine; Set-ItemProperty $run $name "`"$mine\$exe`" --hidden"
New-Item $once -Force | Out-Null; Set-ItemProperty $once "Sweet Spot volumes" "left behind"
Go $new "/S /AllUsers"; One-Copy "for all" $all HKLM HKCU
Check "the running one was closed" $p.HasExited; Check "nothing left of the old one" (-not (Test-Path "$mine\$exe") -and -not (Test-Path "$mine\uninstall.exe"))
Check "settings kept" ((Get-Content $settings -Raw | ConvertFrom-Json).mark -eq 7) (Get-Content $settings -Raw)
$r = (Get-ItemProperty $run).$name; Check "starts with the computer from the new place" ($r -eq "`"$all\$exe`" --hidden") $r
Check "volumes given back" (-not (Get-ItemProperty $once)."Sweet Spot volumes")
(Start-It $all).Kill()

Write-Host "-- an update keeps the choice"
$p = Start-It $all; Go $new "/S"; One-Copy "update" $all HKLM HKCU; Check "the running one was closed" $p.HasExited

Write-Host "-- back to this user only"
Go $new "/S /CurrentUser"; $mine = Where-Is HKCU; One-Copy "for me" $mine HKCU HKLM; Check "nothing in Program Files" (-not (Test-Path $all))
$r = (Get-ItemProperty $run).$name; Check "starts from the new place" ($r -eq "`"$mine\$exe`" --hidden") $r; (Start-It $mine).Kill()
Go $new "/S"; One-Copy "update" $mine HKCU HKLM

Write-Host "-- removed"
foreach ($m in "/CurrentUser", "/AllUsers") {
  Go $new "/S $m"; $d = if ($m -eq "/AllUsers") { Where-Is HKLM } else { Where-Is HKCU }
  Set-ItemProperty $once "Sweet Spot volumes" "left behind"; Set-ItemProperty $run $name "x"
  Start-Process "$d\uninstall.exe" "/S" -Wait; for ($i = 0; $i -lt 30 -and (Test-Path "$d\uninstall.exe"); $i++) { Start-Sleep 1 }
  Check "$m`: nothing left" (-not (Test-Path "$d\$exe") -and -not (Test-Path "$d\uninstall.exe") -and -not (Where-Is HKCU) -and -not (Where-Is HKLM) -and (Links).Count -eq 0 -and (Icons).Count -eq 0 -and -not (Get-ItemProperty $run).$name) "$d, $(Links) $(Icons)"
  Check "$m`: volumes given back, settings kept" (-not (Get-ItemProperty $once)."Sweet Spot volumes" -and (Test-Path $settings))
}

Write-Host "-- the page with the choice"
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
$p = Start-Process $new -PassThru; Start-Sleep 5
foreach ($i in 1..2) { [Windows.Forms.SendKeys]::SendWait("{ENTER}"); Start-Sleep 2 }
$b = [Windows.Forms.Screen]::PrimaryScreen.Bounds; $i = [Drawing.Bitmap]::new($b.Width, $b.Height)
[Drawing.Graphics]::FromImage($i).CopyFromScreen(0, 0, 0, 0, $i.Size); $i.Save("$pwd\setup.png")
if (-not $p.HasExited) { $p.Kill() }
Write-Host "$script:bad failed"; exit $script:bad
