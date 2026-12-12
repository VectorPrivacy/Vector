# mem_windows.ps1 <exe> <out dir>: Task Manager's Memory column (private working set), private
# bytes and GPU process memory, through near-real use on the fixtures mem_fixtures.py writes.
param([string]$Exe, [string]$Out)
$ErrorActionPreference = "Continue"
New-Item -ItemType Directory -Force -Path $Out | Out-Null
Add-Type -AssemblyName System.Drawing
Add-Type -AssemblyName System.Windows.Forms
Add-Type @"
using System; using System.Runtime.InteropServices;
public static class D {
  [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Ansi)]
  public struct DEVMODE {
    [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 32)] public string dmDeviceName;
    public short dmSpecVersion, dmDriverVersion, dmSize, dmDriverExtra; public int dmFields;
    public int dmPositionX, dmPositionY, dmDisplayOrientation, dmDisplayFixedOutput;
    public short dmColor, dmDuplex, dmYResolution, dmTTOption, dmCollate;
    [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 32)] public string dmFormName;
    public short dmLogPixels; public int dmBitsPerPel, dmPelsWidth, dmPelsHeight, dmDisplayFlags, dmDisplayFrequency;
    public int dmICMMethod, dmICMIntent, dmMediaType, dmDitherType, dmReserved1, dmReserved2, dmPanningWidth, dmPanningHeight;
  }
  [DllImport("user32.dll")] public static extern bool EnumDisplaySettings(string d, int m, ref DEVMODE dm);
  [DllImport("user32.dll")] public static extern int ChangeDisplaySettings(ref DEVMODE dm, int f);
  public static string Set(int w, int h) {
    var dm = new DEVMODE(); dm.dmSize = (short)Marshal.SizeOf(typeof(DEVMODE));
    EnumDisplaySettings(null, -1, ref dm);
    dm.dmPelsWidth = w; dm.dmPelsHeight = h; dm.dmFields = 0x80000 | 0x100000;
    return ChangeDisplaySettings(ref dm, 0).ToString();
  }
}
"@
"resolution change: $([D]::Set(1920, 1080))" | Tee-Object "$Out\display.txt"
$b = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
"screen $($b.Width)x$($b.Height)" | Tee-Object -Append "$Out\display.txt"
Get-CimInstance Win32_VideoController | Select-Object Name, AdapterRAM, DriverVersion | Format-List | Out-File -Append "$Out\display.txt"

$ids = Get-Content -Raw "$PWD\mem-ids.json" | ConvertFrom-Json
$results = [System.Collections.ArrayList]::new()

function Shot($name) {
  $b = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
  $bmp = New-Object System.Drawing.Bitmap $b.Width, $b.Height
  $g = [System.Drawing.Graphics]::FromImage($bmp)
  $g.CopyFromScreen($b.Location, [System.Drawing.Point]::Empty, $b.Size)
  $bmp.Save("$Out\$name.png", [System.Drawing.Imaging.ImageFormat]::Png)
  $g.Dispose(); $bmp.Dispose()
}

function Counters($procId) {
  $inst = "vector-app:$procId"
  $paths = @("\Process V2($inst)\Working Set - Private", "\Process V2($inst)\Private Bytes", "\Process V2($inst)\Working Set")
  $s = (Get-Counter -Counter $paths -ErrorAction SilentlyContinue).CounterSamples
  $pws = ($s | Where-Object { $_.Path -like "*working set - private" }).CookedValue
  if (-not $pws) {
    # Older counter set: find the instance whose ID Process is ours.
    $ix = (Get-Counter "\Process(vector-app*)\ID Process" -ErrorAction SilentlyContinue).CounterSamples | Where-Object { $_.CookedValue -eq $procId } | Select-Object -First 1
    if ($ix) { $pws = (Get-Counter ($ix.Path -replace 'id process$', 'working set - private')).CounterSamples[0].CookedValue }
  }
  $gpu = (Get-Counter "\GPU Process Memory(pid_$($procId)_*)\*" -ErrorAction SilentlyContinue).CounterSamples
  $ded = ($gpu | Where-Object { $_.Path -like "*dedicated usage" } | Measure-Object CookedValue -Sum).Sum
  $sha = ($gpu | Where-Object { $_.Path -like "*shared usage" } | Measure-Object CookedValue -Sum).Sum
  $p = Get-Process -Id $procId
  [ordered]@{
    private_ws = [math]::Round($pws / 1MB, 1)
    private_bytes = [math]::Round($p.PrivateMemorySize64 / 1MB, 1)
    working_set = [math]::Round($p.WorkingSet64 / 1MB, 1)
    peak_ws = [math]::Round($p.PeakWorkingSet64 / 1MB, 1)
    gpu_dedicated = [math]::Round($ded / 1MB, 1)
    gpu_shared = [math]::Round($sha / 1MB, 1)
    handles = $p.HandleCount
    threads = $p.Threads.Count
  }
}

function Run($tag, $fixtures, $body) {
  $data = "$env:RUNNER_TEMP\vd-$tag"
  $app = Start-Process -FilePath $Exe -WorkingDirectory $PWD -PassThru `
    -ArgumentList "--fixtures", "$PWD\$fixtures", "--data-dir", $data, "--size", "1400x900" `
    -RedirectStandardOutput "$Out\$tag-app.log" -RedirectStandardError "$Out\$tag-app.err"
  $script:app = $app
  $script:data = $data
  # A sample a second for the whole run, so peaks between the named points show too.
  $sampler = Start-Job -ArgumentList $app.Id, "$Out\$tag-timeline.csv" -ScriptBlock {
    param($procId, $csv)
    "t,private_ws_mb,private_bytes_mb" | Out-File $csv
    $t0 = Get-Date
    while (Get-Process -Id $procId -ErrorAction SilentlyContinue) {
      $s = (Get-Counter "\Process V2(vector-app:$procId)\Working Set - Private" -ErrorAction SilentlyContinue).CounterSamples
      $p = Get-Process -Id $procId -ErrorAction SilentlyContinue
      if ($s -and $p) { "{0:N1},{1:N1},{2:N1}" -f ((Get-Date) - $t0).TotalSeconds, ($s[0].CookedValue / 1MB), ($p.PrivateMemorySize64 / 1MB) | Out-File -Append $csv }
      Start-Sleep -Milliseconds 700
    }
  }
  try { & $body } catch { "scenario $tag failed: $_" | Tee-Object -Append "$Out\errors.txt" }
  Stop-Process -Id $app.Id -Force -ErrorAction SilentlyContinue
  Start-Sleep 3
  Stop-Job $sampler -ErrorAction SilentlyContinue
}

function T($c) { & $Exe --data-dir $script:data "dev:$c" | Out-Null; Start-Sleep -Milliseconds 300 }

function Snap($tag, $label, $settle = 3) {
  Start-Sleep $settle
  $a = Counters $script:app.Id; Start-Sleep 1
  $b2 = Counters $script:app.Id
  $row = [ordered]@{ run = $tag; scenario = $label }
  foreach ($k in $a.Keys) { $row[$k] = if ($a[$k] -is [double]) { [math]::Round(($a[$k] + $b2[$k]) / 2, 1) } else { $b2[$k] } }
  [void]$results.Add([pscustomobject]$row)
  ($row | ConvertTo-Json -Compress) | Tee-Object -Append "$Out\points.jsonl"
  T "caches"; Copy-Item "$env:TEMP\vector-devctl.json" "$Out\$tag-$($label -replace '[^a-z0-9]+','-')-caches.json" -ErrorAction SilentlyContinue
  Shot "$tag-$($label -replace '[^a-z0-9]+','-')"
}

function Scroll($steps, $dy, $ms) { foreach ($i in 1..$steps) { T "scroll:$dy"; Start-Sleep -Milliseconds $ms } }

Run "everyday" "mem-fixtures.json" {
  Start-Sleep 25; T "raise"
  Snap "everyday" "just booted" 5
  T "chat:$($ids.text)"; T "bottom"; Start-Sleep 2
  Scroll 40 -700 250
  T "bottom"
  Snap "everyday" "400-msg text chat"
  T "chat:$($ids.photos)"; T "bottom"; Start-Sleep 3
  Scroll 90 -500 300
  Snap "everyday" "60-photo chat, scrolled through"
  T "bottom"
  Snap "everyday" "60-photo chat, back at bottom" 5
  T "chat:$($ids.gifs)"; T "raise"; T "bottom"
  Snap "everyday" "10-GIF chat, playing" 10
  Scroll 20 -300 400
  Snap "everyday" "10-GIF chat, scrolled through" 5
  Start-Process taskmgr.exe; Start-Sleep 6; Shot "taskmgr-everyday"; Stop-Process -Name Taskmgr -Force -ErrorAction SilentlyContinue
  T "raise"
  Snap "everyday" "settled after 2 min at rest" 120
}

Run "heavy" "mem-heavy.json" {
  Start-Sleep 35; T "raise"
  Snap "heavy" "heavy account, booted" 5
  T "community:$($ids.big)"; Start-Sleep 2; T "channel:$($ids.big_general)"
  Snap "heavy" "3,000-member list open" 8
  Scroll 30 -600 250
  Snap "heavy" "300-msg channel scrolled" 3
  Snap "heavy" "heavy, settled after 2 min at rest" 120
}

$results | ConvertTo-Json | Out-File "$Out\results.json"
$md = "| run | scenario | Task Manager (private WS) | private bytes (commit) | working set | peak WS | GPU dedicated | GPU shared |`n|---|---|---|---|---|---|---|---|`n"
foreach ($r in $results) { $md += "| $($r.run) | $($r.scenario) | $($r.private_ws) | $($r.private_bytes) | $($r.working_set) | $($r.peak_ws) | $($r.gpu_dedicated) | $($r.gpu_shared) |`n" }
$md | Out-File "$Out\table.md"
$md | Out-File -Append $env:GITHUB_STEP_SUMMARY
$md
