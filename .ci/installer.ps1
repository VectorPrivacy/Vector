# Preview 21 installed, then the draft's installer over it: exit codes, version, launch, uninstall.
$ErrorActionPreference = 'Continue'
$arch = $env:ARCH
$fail = @()
New-Item -ItemType Directory -Force -Path out, old, new | Out-Null
foreach ($n in "Vector_0.6.0-21_$arch-setup.exe", "Vector_0.6.0-21_${arch}_en-US.msi") {
  gh release download v0.6.0-21 -R $env:GITHUB_REPOSITORY -D old -p $n
}
$assets = gh api "repos/$env:GITHUB_REPOSITORY/releases/501567042/assets?per_page=100" | ConvertFrom-Json
foreach ($n in "Vector_0.6.0-22_$arch-setup.exe", "Vector_0.6.0-22_${arch}_en-US.msi") {
  $id = ($assets | Where-Object name -eq $n).id
  cmd /c "gh api -H `"Accept: application/octet-stream`" repos/$env:GITHUB_REPOSITORY/releases/assets/$id > new\$n"
}
Get-FileHash old\*, new\* | ForEach-Object { "$($_.Hash)  $(Split-Path -Leaf $_.Path)" }

function Find-App {
  foreach ($r in $env:LOCALAPPDATA, $env:ProgramFiles) {
    $p = Join-Path $r 'Vector\Vector.exe'
    if (Test-Path $p) { return $p }
  }
}
function Shot($name) {
  Add-Type -AssemblyName System.Windows.Forms, System.Drawing
  $b = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
  $i = New-Object System.Drawing.Bitmap $b.Width, $b.Height
  [System.Drawing.Graphics]::FromImage($i).CopyFromScreen($b.Location, [System.Drawing.Point]::Empty, $b.Size)
  $i.Save("$PWD\out\$name.png")
}
function Run($file, $argv) {
  $p = Start-Process $file -ArgumentList $argv -PassThru
  if (-not $p.WaitForExit(300000)) { $p.Kill(); return 'timeout' }
  return $p.ExitCode
}
function Install($dir, $kind) {
  if ($kind -eq 'setup') { $f = (Get-Item "$dir\*-setup.exe").FullName; $code = Run $f '/S' }
  else { $f = (Get-Item "$dir\*.msi").FullName; $code = Run 'msiexec' "/i `"$f`" /qn /norestart /l*v out\$dir-msi.log" }
  Start-Sleep 8
  Stop-Process -Name Vector -Force -ErrorAction SilentlyContinue
  Start-Sleep 3
  return $code
}
function Launch($label) {
  Start-Process (Find-App)
  Start-Sleep 30
  $p = Get-Process Vector -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq (Find-App) }
  Shot $label
  if (-not $p) { $script:fail += "$label did not stay running" ; return }
  "$label running, window '$($p.MainWindowTitle -join ',')'"
  $p | ForEach-Object { $_.CloseMainWindow() | Out-Null }
  Start-Sleep 8
  Stop-Process -Name Vector -Force -ErrorAction SilentlyContinue
  Start-Sleep 3
}

foreach ($kind in 'setup', 'msi') {
  "=== $kind $arch"
  $c = Install old $kind
  if ($c -ne 0 -and $c -ne 3010) { $fail += "$kind 20 install exit $c" }
  $app = Find-App
  if (-not $app) { $fail += "$kind 20 left no app"; continue }
  $was = (Get-FileHash $app).Hash
  "20 installed at $app version $((Get-Item $app).VersionInfo.ProductVersion)"
  Launch "$kind-20"

  $c = Install new $kind
  if ($c -ne 0 -and $c -ne 3010) { $fail += "$kind 21 upgrade exit $c" }
  $app = Find-App
  if (-not $app) { $fail += "$kind 21 left no app"; continue }
  $v = (Get-Item $app).VersionInfo.ProductVersion
  "21 installed at $app version $v"
  if ((Get-FileHash $app).Hash -eq $was) { $fail += "$kind 21 did not replace the app" }
  if ($v -notmatch '0\.6\.0\D+21') { $fail += "$kind version is $v" }
  Launch "$kind-21"

  if ($kind -eq 'setup') {
    # The window a double-click shows, which silent mode never draws.
    $p = Start-Process (Get-Item "new\*-setup.exe").FullName -PassThru
    Start-Sleep 12
    Shot "$kind-window"
    if ($p.HasExited) { $fail += "setup window exited early with $($p.ExitCode)" }
    Stop-Process -Name 'Vector*' -Force -ErrorAction SilentlyContinue
    Start-Sleep 3
    $u = Join-Path (Split-Path $app) 'uninstall.exe'
    if (Test-Path $u) { "uninstall exit $(Run $u '/S')"; Start-Sleep 20 } else { "no uninstall.exe: $(Get-ChildItem (Split-Path $app) -Name)" }
  } else {
    $f = (Get-Item "new\*.msi").FullName
    $c = Run 'msiexec' "/x `"$f`" /qn /norestart"
    "uninstall exit $c"
    Start-Sleep 8
  }
  if (Find-App) { $fail += "$kind uninstall left the app" }
}

Get-WinEvent -FilterHashtable @{LogName = 'Application'; Id = 1000, 1001, 1026 } -MaxEvents 20 -ErrorAction SilentlyContinue |
  Where-Object { $_.Message -match 'vector' } | ForEach-Object { $_.Message }
if ($fail.Count) { "FAILED:"; $fail; exit 1 }
'ALL PASSED'
