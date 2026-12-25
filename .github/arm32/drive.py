"""Runs the 32-bit APKs on the emulator: v0.5.2, the upgrade over it, then v0.6 alone."""
import os, re, subprocess, time, xml.etree.ElementTree as ET

APP = "io.vectorapp"
MAIN = APP + "/.MainActivity"
os.makedirs("out", exist_ok=True)

def sh(*a, timeout=120):
    try:
        r = subprocess.run(["adb", *a], capture_output=True, timeout=timeout)
    except subprocess.TimeoutExpired:
        return "TIMEOUT"
    return (r.stdout + r.stderr).decode("utf-8", "replace")

def say(*a):
    print(*a, flush=True)

def shot(name):
    with open(f"out/{name}.png", "wb") as f:
        f.write(subprocess.run(["adb", "exec-out", "screencap", "-p"], capture_output=True, timeout=60).stdout)

def nodes():
    sh("shell", "rm", "-f", "/sdcard/ui.xml")
    sh("shell", "uiautomator", "dump", "/sdcard/ui.xml")
    try:
        root = ET.fromstring(sh("shell", "cat", "/sdcard/ui.xml"))
    except ET.ParseError:
        return []
    out = []
    for n in root.iter("node"):
        label = (n.get("text") or n.get("content-desc") or "").strip()
        m = re.match(r"\[(\d+),(\d+)\]\[(\d+),(\d+)\]", n.get("bounds", ""))
        if label and m:
            x1, y1, x2, y2 = map(int, m.groups())
            out.append((label, (x1 + x2) // 2, (y1 + y2) // 2))
    return out

def tap(pattern, wait=60):
    end = time.time() + wait
    while time.time() < end:
        for label, x, y in nodes():
            if re.fullmatch(pattern, label, re.I):
                sh("shell", "input", "tap", str(x), str(y))
                say("tapped", label)
                return True
        time.sleep(2)
    say("not found:", pattern)
    return False

def labels():
    return [l for l, _, _ in nodes()]

def state(name):
    time.sleep(2)
    shot(name)
    say(f"== {name}: pid={sh('shell', 'pidof', APP).strip() or 'NOT RUNNING'}")
    say("   screen:", " | ".join(labels())[:700])

def mem(name):
    text = sh("shell", "dumpsys", "meminfo", APP)
    open(f"out/{name}-meminfo.txt", "w").write(text)
    for line in text.splitlines():
        if re.search(r"TOTAL PSS|TOTAL:|Native Heap|Graphics|TOTAL SWAP", line):
            say("  ", line.strip())

def crashes(name):
    text = sh("logcat", "-d", "-b", "crash")
    log = sh("logcat", "-d")
    open(f"out/{name}-logcat.txt", "w").write(log)
    say(f"-- crash buffer after {name}:", text.strip()[-3000:] or "empty")
    for line in log.splitlines():
        if re.search(r"FATAL|SIGSEGV|SIGILL|SIGABRT|SIGBUS|panicked|UnsatisfiedLink|OutOfMemory|lowmemorykiller.*vectorapp|\[devctl\]", line):
            say("  ", line[:300])

def start(*extra):
    out = sh("shell", "am", "start", "-W", "-n", MAIN, *extra)
    m = re.search(r"TotalTime: (\d+)", out)
    return int(m.group(1)) if m else None

def permissions():
    sh("shell", "pm", "grant", APP, "android.permission.POST_NOTIFICATIONS")

say("abilist:", sh("shell", "getprop", "ro.product.cpu.abilist").strip())
say(sh("shell", "cat", "/proc/meminfo").splitlines()[0])

say("\n##### v0.5.2, 32-bit")
say(sh("install", "--abi", "armeabi-v7a", "apks/old.apk", timeout=600).strip())
permissions()
sh("logcat", "-c")
say("start ms:", start())
time.sleep(20)
state("old-login")
if tap("Create Account"):
    time.sleep(8)
    state("old-after-create")
    tap("Skip Encryption")
    time.sleep(30)
state("old-home")
mem("old-home")
crashes("old")

say("\n##### upgrade to v0.6, 32-bit, over the same data")
sh("shell", "am", "force-stop", APP)
say(sh("install", "-r", "--abi", "armeabi-v7a", "apks/new.apk", timeout=600).strip())
say(sh("shell", f"dumpsys package {APP} | grep -E 'primaryCpuAbi|versionName|versionCode'").strip())
sh("logcat", "-c")
say("start ms:", start())
time.sleep(40)
state("upgraded")
mem("upgraded")
crashes("upgrade")

def fresh():
    sh("uninstall", APP)
    say(sh("install", "--abi", "armeabi-v7a", "apks/new.apk", timeout=600).strip())
    permissions()

say("\n##### v0.6 fresh account")
fresh()
sh("logcat", "-c")
say("first start ms:", start())
time.sleep(30)
state("new-login")
if tap("Create Account"):
    time.sleep(8)
    state("new-after-create")
    tap("Skip Encryption")
    time.sleep(30)
state("new-home")
mem("new-home")
times = []
for _ in range(5):
    sh("shell", "am", "force-stop", APP)
    time.sleep(3)
    times.append(start())
    time.sleep(8)
say("cold start TotalTime ms x5:", times)
state("new-restarted")
crashes("new")

say("\n##### fixtures: benchmark drives chats and scrolling")
sh("shell", "am", "force-stop", APP)
sh("shell", "setprop", "debug.vector.fixtures", "1")
sh("logcat", "-c")
start("--ez", "io.vectorapp.BENCH", "true")
for _ in range(72):
    time.sleep(5)
    if "perf report: since launch" in sh("logcat", "-d"):
        break
shot("bench")
for line in sh("logcat", "-d").splitlines():
    if "perf report:" in line:
        say(line.split("perf report:", 1)[1])
mem("bench")
crashes("bench")

say("\n##### transcription (downloads the smallest model) and Mini App")
sh("shell", "am", "force-stop", APP)
sh("shell", "setprop", "debug.vector.fixtures", "1")
subprocess.run("espeak-ng --version >/dev/null 2>&1 || sudo apt-get install -y -q espeak-ng >/dev/null", shell=True)
subprocess.run(["espeak-ng", "-w", "out/speech.wav", "Vector runs on thirty two bit phones."])
sh("push", "out/speech.wav", "/data/local/tmp/speech.wav")
sh("shell", f"cat /data/local/tmp/speech.wav | run-as {APP} sh -c 'cat > cache/speech.wav'")
sh("logcat", "-c")
start()
time.sleep(20)
start("--es", "io.vectorapp.DEV", f"'dev:whisper:/data/user/0/{APP}/cache/speech.wav'")
for _ in range(60):
    time.sleep(5)
    if "[devctl] whisper:" in sh("logcat", "-d"):
        break
state("whisper")
mem("whisper")
crashes("whisper")

sh("shell", "am", "force-stop", APP)
sh("shell", "setprop", "debug.vector.fixtures", "0")
start()
time.sleep(10)
import zipfile
with zipfile.ZipFile("out/smoke.xdc", "w") as z:
    z.writestr("manifest.toml", 'name = "Smoke"\n')
    z.writestr("index.html", "<!doctype html><body><h1>XDC</h1><script src=webxdc.js></script><script>console.error('XDC-SMOKE bridge '+typeof window.webxdc)</script>")
sh("push", "out/smoke.xdc", "/data/local/tmp/smoke.xdc")
sh("shell", f"cat /data/local/tmp/smoke.xdc | run-as {APP} sh -c 'cat > cache/smoke.xdc'")
sh("logcat", "-c")
start("--es", "io.vectorapp.XDC", f"/data/user/0/{APP}/cache/smoke.xdc")
time.sleep(25)
state("miniapp")
for line in sh("logcat", "-d").splitlines():
    if "XDC-SMOKE" in line:
        say(line[-120:])
crashes("miniapp")
say("\nDONE")
