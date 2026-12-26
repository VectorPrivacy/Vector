"""Opens a chat of 12 MP JPEG XL photos in the 32-bit app and says whether Android kills it."""
import hashlib, json, os, re, subprocess, time
from PIL import Image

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

def start(*extra):
    return sh("shell", "am", "start", "-W", "-n", MAIN, *extra)

def dev(cmd):
    start("--es", "io.vectorapp.DEV", f"'dev:{cmd}'")

def colour(name):
    try:
        px = Image.open(f"out/{name}.png").convert("RGB").resize((64, 128)).getdata()
    except OSError:
        return -1
    return sum(max(p) - min(p) > 60 for p in px) * 100 // len(px)

def pid():
    return sh("shell", "pidof", APP).strip()

def fixtures(files):
    d = json.load(open("run/fixtures.json"))
    chat = d["chats"][0]
    base = chat["messages"][0]
    msgs = []
    count = len(files)
    for i, f in enumerate(files):
        side = {"p": (4000, 3000), "b": (8000, 6000), "h": (11000, 11000)}[f[0]]
        m = json.loads(json.dumps(base))
        m["id"] = hashlib.sha256(f"m{i}".encode()).hexdigest()
        m["content"] = ""
        m["reactions"] = []
        m["at"] = d["now"] - (count - i) * 60000
        m["attachments"] = [{
            "id": hashlib.sha256(open(f"photos/{f}", "rb").read()).hexdigest(), "key": "", "nonce": "",
            "extension": f.split(".")[1], "name": f, "url": f"https://example.invalid/{f}", "path": f"media/{f}",
            "size": os.path.getsize(f"photos/{f}"),
            "img_meta": {"thumbhash": base["attachments"][0]["img_meta"]["thumbhash"], "width": side[0], "height": side[1]},
            "downloading": False, "downloaded": True}]
        msgs.append(m)
    chat["messages"] = msgs
    return chat["id"], json.dumps(d).encode()

SAMPLER = """while true; do
p=$(pidof io.vectorapp)
if [ -n "$p" ]; then
r=$(grep -E 'VmRSS|VmHWM|VmSwap|VmPeak' /proc/$p/status | tr -s ' \\t' ' ' | tr '\\n' ' ')
else r=GONE; fi
echo "$(date +%s) pid=$p $r avail=$(grep MemAvailable /proc/meminfo | tr -dc 0-9)"
sleep 0.2
done"""

def num(line, key):
    m = re.search(key + r"[:=] ?(\d+)", line)
    return int(m.group(1)) // 1024 if m else 0

def one(chat, label, n):
    name = f"{label}-{n}"
    sh("shell", "am", "force-stop", APP)
    time.sleep(3)
    sh("logcat", "-c")
    start()
    time.sleep(15)
    before = pid()
    log = open(f"out/{name}-mem.txt", "wb")
    sampler = subprocess.Popen(["adb", "shell", SAMPLER], stdout=log)
    dev(f"chat:{chat}")
    seen_at = []
    for wait in (3, 5, 7, 10, 15):
        time.sleep(wait)
        shot(name + "-open")
        seen_at = seen_at + [colour(name + "-open")]
    shot(name + "-open")
    for dy in (-200, 200, -200, 200):
        dev(f"fling:{dy},60")
        time.sleep(6)
    time.sleep(10)
    shot(name + "-scrolled")
    after = pid()
    sampler.kill()
    log.close()
    lines = open(f"out/{name}-mem.txt").read().splitlines()
    seen = [l for l in lines if "VmRSS" in l]
    top = lambda f: max((f(l) for l in seen), default=0)
    text = sh("logcat", "-d", "-b", "all", timeout=300)
    open(f"out/{name}-logcat.txt", "w").write(text)
    alive = bool(before) and before == after and not any("GONE" in l for l in lines)
    say(f"{name}: {'SURVIVED' if alive else 'DIED'} pid {before} -> {after or 'gone'}; "
        f"peak {top(lambda l: num(l, 'VmRSS') + num(l, 'VmSwap'))} MB, HWM {top(lambda l: num(l, 'VmHWM'))} MB, "
        f"address space {top(lambda l: num(l, 'VmPeak'))} MB, least available {min((num(l, 'avail') for l in lines), default=0)} MB, "
        f"at the end {num(seen[-1], 'VmRSS') if seen else 0} MB; colour on screen as it opened {seen_at}, after scrolling {colour(name + '-scrolled')}%")
    for line in text.splitlines():
        if re.search(r"FATAL|SIGABRT|SIGSEGV|panicked|memory allocation|OutOfMemory|lowmemorykiller.*[Kk]ill|lmkd.*[Kk]ill|am_kill|fixtures", line):
            say("   ", line[:220])
    return alive

say("abilist:", sh("shell", "getprop", "ro.product.cpu.abilist").strip())
say(sh("root").strip())
time.sleep(5)
sh("wait-for-device")
say(sh("shell", "cat", "/proc/meminfo").splitlines()[0], "| cores:", sh("shell", "nproc").strip())
sh("uninstall", APP)
say(sh("install", "--abi", "armeabi-v7a", "apks/new.apk", timeout=600).strip())
start()
time.sleep(10)
sh("shell", "am", "force-stop", APP)
sh("shell", "setprop", "debug.vector.fixtures", "keep")
cache = f"/data/data/{APP}/cache"
owner = sh("shell", "stat", "-c", "%U:%G", cache).strip()
sh("shell", "mkdir", "-p", cache + "/media")
names = sorted(os.listdir("photos"))
for f in names:
    sh("push", f"photos/{f}", f"{cache}/media/{f}")
photos, big, huge = ([f for f in names if f[0] == k] for k in "pbh")

for label, files, rounds in (("huge", huge, 5), ("big", big, 4), ("photos", photos, 2)):
    chat, body = fixtures(files)
    open("out/fixtures.json", "wb").write(body)
    sh("push", "out/fixtures.json", cache + "/fixtures.json")
    sh("shell", "chown", "-R", owner, cache)
    sh("shell", "restorecon", "-R", cache)
    ok = [one(chat, label, n) for n in range(rounds)]
    say(f"== {label}: survived {sum(ok)} of {rounds}")
say(sh("shell", "dumpsys", "activity", "exit-info", APP)[:3000])
say("DONE")
