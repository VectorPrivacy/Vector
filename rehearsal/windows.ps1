# Vector 0.5.2 installed by its NSIS and then by its MSI installer, each holding a 0.5.2 profile and
# running, then upgraded as the 0.5.2 updater does it: ShellExecute of the new installer with the
# updater's arguments while the old app exits.
#   windows.ps1 <work dir>
param([string]$w)
$ErrorActionPreference = 'Continue'
$out = "$w\out\windows"; $report = "$w\out\report.jsonl"
New-Item -ItemType Directory -Force -Path $out | Out-Null
function Log($label, $step, $ok, $detail = '') {
  $line = (@{ label = $label; step = $step; ok = [bool]$ok; detail = "$detail" } | ConvertTo-Json -Compress)
  Write-Host $line; Add-Content -Path $report -Value $line
}
$data = "$env:APPDATA\io.vectorapp"
$seed = Get-Content "$w\seed\seed.json" | ConvertFrom-Json
$newExe = (Get-ChildItem "$w\new\*-setup.exe")[0].FullName
$newMsi = (Get-ChildItem "$w\new\*.msi")[0].FullName
$gpuiHash = (Get-FileHash "$w\new\Vector.exe").Hash
function Seed { Remove-Item -Recurse -Force $data -ErrorAction SilentlyContinue; New-Item -ItemType Directory -Force $data | Out-Null; Copy-Item -Recurse "$w\seed\data\*" $data }
function Entries {
  @('HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*', 'HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*', 'HKLM:\Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*') |
    ForEach-Object { Get-ItemProperty $_ -ErrorAction SilentlyContinue } | Where-Object { $_.DisplayName -eq 'Vector' }
}
function Running($path) { Get-Process -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $path } }
function Drive($label, $exe) {
  $answer = "$env:TEMP\vector-devctl.json"
  function Dev($c) { Remove-Item $answer -ErrorAction SilentlyContinue; & $exe "dev:$c" | Out-Null; foreach ($i in 1..20) { if (Test-Path $answer) { break }; Start-Sleep -Milliseconds 500 }; if (Test-Path $answer) { Get-Content -Raw $answer | ConvertFrom-Json } else { $null } }
  $before = 'none'
  foreach ($i in 1..60) { $s = Dev 'state'; if ($s -and $s.screen -ne 'booting') { $before = $s.screen; break }; Start-Sleep 2 }
  Dev 'shot' | Out-Null; Copy-Item "$env:TEMP\vector-devctl.png" "$out\$label-1-lock.png" -ErrorAction SilentlyContinue
  Dev "pin:$($seed.pin)" | Out-Null
  $after = $before
  foreach ($i in 1..45) { Start-Sleep 2; $s = Dev 'state'; if ($s) { $after = $s.screen }; if ($after -eq 'main') { break } }
  Dev "chat:$($seed.chat)" | Out-Null; Start-Sleep 6
  $s = Dev 'state'
  Dev 'shot' | Out-Null; Copy-Item "$env:TEMP\vector-devctl.png" "$out\$label-3-notes.png" -ErrorAction SilentlyContinue
  $line = (@{ label = $label; screen_before = "$before"; screen_after = "$after"; timeline_items = "$($s.timeline_items)" } | ConvertTo-Json -Compress)
  Write-Host $line; Add-Content -Path $report -Value $line
}

# ---- NSIS ----
$old = "$w\old\Vector_0.5.2_x64-setup.exe"
Start-Process $old -ArgumentList '/S' -Wait
$dir = (Get-ItemProperty 'HKCU:\Software\vectorapp\Vector' -ErrorAction SilentlyContinue).'(default)'
if (-not $dir) { $dir = "$env:LOCALAPPDATA\Vector" }
$exe = "$dir\Vector.exe"
Log nsis old-installed ((Test-Path $exe) -and ((Entries).DisplayVersion -contains '0.5.2')) "$dir; $((Get-ChildItem -Recurse $dir | Select-Object -ExpandProperty Name) -join ' ')"
Seed
$p = Start-Process $exe -PassThru; Start-Sleep 20
Log nsis old-ran (-not $p.HasExited)
# The updater: ShellExecute "<setup> /P /R /UPDATE /ARGS" (passive mode), then exit(0) at once.
$inst = Start-Process $newExe -ArgumentList '/P', '/R', '/UPDATE', '/ARGS' -PassThru
Stop-Process -Id $p.Id -Force
$inst.WaitForExit(180000) | Out-Null
Start-Sleep 15
$e = @(Entries)
Log nsis installer-exit ($inst.ExitCode -eq 0) "exit $($inst.ExitCode)"
Log nsis replaced ((Get-FileHash $exe).Hash -eq $gpuiHash) "$((Get-ChildItem $dir | Select-Object -ExpandProperty Name) -join ' ')"
Log nsis one-entry (($e.Count -eq 1) -and ($e[0].DisplayVersion -eq '0.6.0')) (($e | ForEach-Object { "$($_.PSPath -replace '.*::','') $($_.DisplayVersion)" }) -join '; ')
Log nsis relaunched ([bool](Running $exe))
Drive 'nsis' $exe
Get-Process -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $exe } | Stop-Process -Force; Start-Sleep 3
python "$w\rehearsal\check_db.py" $data "$w\seed\seed.json" $env:EXPECT_SCHEMA nsis $report
Start-Process "$dir\uninstall.exe" -ArgumentList '/S' -Wait; Start-Sleep 5

# ---- MSI ----
$msiOld = "$w\old\Vector_0.5.2_x64_en-US.msi"
Start-Process msiexec.exe -ArgumentList '/i', "`"$msiOld`"", '/qn', '/l*v', "`"$out\msi-old.log`"" -Wait
$pf = "$env:ProgramFiles\Vector"; $exe = "$pf\Vector.exe"
Log msi old-installed ((Test-Path $exe) -and ((Entries).DisplayVersion -contains '0.5.2')) ((@(Entries) | ForEach-Object { "$($_.PSPath -replace '.*::','') $($_.DisplayVersion)" }) -join '; ')
Seed
$p = Start-Process $exe -PassThru; Start-Sleep 20
Log msi old-ran (-not $p.HasExited)
# The updater: ShellExecute msiexec "/i <msi> /passive /promptrestart AUTOLAUNCHAPP=True LAUNCHAPPARGS=""", then exit(0).
$inst = Start-Process "$env:SystemRoot\System32\msiexec.exe" -ArgumentList '/i', "`"$newMsi`"", '/passive', '/promptrestart', 'AUTOLAUNCHAPP=True', 'LAUNCHAPPARGS=""', '/l*v', "`"$out\msi-new.log`"" -PassThru
Stop-Process -Id $p.Id -Force
$inst.WaitForExit(300000) | Out-Null
Start-Sleep 15
$e = @(Entries)
Log msi installer-exit ($inst.ExitCode -eq 0) "exit $($inst.ExitCode)"
Log msi replaced ((Get-FileHash $exe).Hash -eq $gpuiHash) "$((Get-ChildItem -Recurse $pf | Select-Object -ExpandProperty Name) -join ' ')"
Log msi one-entry (($e.Count -eq 1) -and ($e[0].DisplayVersion -like '0.6.0*')) (($e | ForEach-Object { "$($_.PSPath -replace '.*::','') $($_.DisplayVersion)" }) -join '; ')
Log msi no-second-install (-not (Test-Path "$env:LOCALAPPDATA\Vector\Vector.exe"))
Log msi relaunched ([bool](Running $exe))
Drive 'msi' $exe
Get-Process -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $exe } | Stop-Process -Force; Start-Sleep 3
python "$w\rehearsal\check_db.py" $data "$w\seed\seed.json" $env:EXPECT_SCHEMA msi $report
