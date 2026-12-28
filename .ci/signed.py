# The signed release APK used as a person would: over the last preview, then from nothing.
# On the new version text goes in only by touching the on-screen keyboard's keys.
import re, subprocess, sys, time
PKG, n, bad = 'io.vectorapp', 0, []

def adb(*a, raw=False):
    r = subprocess.run(['adb', *a], capture_output=True)
    return r.stdout if raw else r.stdout.decode(errors='replace') + r.stderr.decode(errors='replace')

def shot(name):
    global n
    n += 1
    open(f'out/{n:02}-{name}.png', 'wb').write(adb('exec-out', 'screencap', '-p', raw=True))

def dump(windows=False):
    adb('shell', 'rm', '-f', '/sdcard/ui.xml')
    adb('shell', 'uiautomator', 'dump', *(['--windows'] if windows else []), '/sdcard/ui.xml')
    out = []
    for m in re.findall(r'<node [^>]*>', adb('shell', 'cat', '/sdcard/ui.xml')):
        a = dict(re.findall(r'([\w-]+)="([^"]*)"', m))
        b = list(map(int, re.findall(r'\d+', a.get('bounds', '')[:60])))
        if len(b) == 4:
            out.append((a.get('text', ''), a.get('content-desc', ''), a.get('package', ''), (b[0] + b[2]) // 2, (b[1] + b[3]) // 2))
    return out

def find(pattern, wait=45, nudge=True):
    end = time.time() + wait
    while True:
        nodes = dump()
        if nudge and len([x for x in nodes if x[0] or x[1]]) < 3:
            print('EMPTY TREE, nudging', flush=True)
            adb('shell', 'input', 'tap', '20', '1500')
        hit = [x for x in nodes if re.search(pattern, x[0] + ' | ' + x[1], re.I)]
        if hit or time.time() > end:
            if not hit:
                print(f'NOT FOUND {pattern!r}; on screen:', [x[0] or x[1] for x in nodes if x[0] or x[1]][:40], flush=True)
            return hit[-1] if hit else None
        time.sleep(1.5)

# At rest the app has no tree for a dump that asks once and leaves, so the first screens also have places.
PLACES = {'create account': (0.5, 0.393), 'create pin': (0.5, 0.578)}

def tap(pattern, wait=45):
    hit = find(pattern, 12 if pattern in PLACES else wait)
    if not hit and pattern in PLACES:
        w, h = map(int, re.findall(r'(\d+)x(\d+)', adb('shell', 'wm', 'size'))[-1])
        x, y = PLACES[pattern]
        print(f'TAP BY PLACE {pattern}', flush=True)
        hit = ('', '', '', int(w * x), int(h * y))
    if hit:
        adb('shell', 'input', 'tap', str(hit[3]), str(hit[4]))
        time.sleep(1.5)
    return hit

def keys():
    k = {}
    for t, d, p, x, y in dump(windows=True):
        if 'inputmethod' in p and (d or t):
            k.setdefault((d or t).lower(), (x, y))
    return k

def touch(text):
    k = keys()
    print('KEYBOARD', sorted(k)[:60], flush=True)
    miss = [c for c in text if c not in k]
    if miss:
        check(f'keyboard has {miss}', False)
        return k
    for c in text:
        adb('shell', 'input', 'tap', *map(str, k[c]))
        time.sleep(0.15)
    return k

def done(k):
    for name in ('done', 'enter', 'go'):
        if name in k:
            adb('shell', 'input', 'tap', *map(str, k[name]))
            return
    check('keyboard has Done', False)

def check(name, ok):
    print(('PASS ' if ok else 'FAIL ') + name, flush=True)
    if not ok:
        bad.append(name)
        shot('fail')

def launch():
    adb('shell', 'monkey', '-p', PKG, '-c', 'android.intent.category.LAUNCHER', '1')

def stop():
    adb('shell', 'am', 'force-stop', PKG)

def version():
    return ' '.join(re.findall(r'(?:versionName|versionCode)=\S+', adb('shell', 'dumpsys', 'package', PKG))[:2])

def inside():
    """The chat list is up: no unlock title left, and its own controls are there."""
    return find(r'search|settings|new chat|chats', 60) and not find(r'enter your|incorrect|decrypting', 1)

adb('shell', 'settings', 'put', 'global', 'hide_error_dialogs', '1')
adb('shell', 'am', 'broadcast', '-a', 'android.intent.action.CLOSE_SYSTEM_DIALOGS')
time.sleep(20)
adb('logcat', '-c')
adb('uninstall', PKG); print(adb('install', '-g', 'old.apk').strip()[-60:]); print('OLD', version())
launch(); tap('create account'); tap('create pin'); time.sleep(3)
touch('135790'); time.sleep(4); touch('135790')
check('the last preview: a PIN account made by touch', inside()); stop()
print(adb('install', '-r', '-g', 'new.apk').strip()[-60:]); print('NEW', version())
launch(); time.sleep(15); shot('updated-unlock')
touch('135791'); time.sleep(75); shot('pin-wrong'); print('WRONG', find('incorrect|wrong', 6, False))
touch('135790'); time.sleep(75); check('updated: the right PIN after a wrong one', inside()); shot('updated-in'); stop()
adb('uninstall', PKG); print(adb('install', '-g', 'new.apk').strip()[-60:])
launch(); tap('create account'); tap('create pin'); time.sleep(3); shot('pin-new')
touch('135790'); time.sleep(4); shot('pin-repeat'); touch('135790')
check('new: a PIN account made by touch', inside()); shot('pin-in'); stop()
launch(); time.sleep(15); shot('pin-unlock')
touch('135790'); time.sleep(75); check('new: unlocks', inside()); shot('pin-back')
print('RUNNING', adb('shell', 'pidof', PKG).strip())
log = adb('logcat', '-d'); open('out/logcat.txt', 'w').write(log)
fatal = [l for l in log.splitlines() if re.search(r'FATAL EXCEPTION|Fatal signal|panicked at|NoSuchMethod|ClassNotFound', l) and 'vector' in log]
print('\n'.join(fatal[:20])); check('no crash in the log', not [l for l in fatal if 'FATAL' in l or 'Fatal' in l or 'panicked' in l])
print('RESULT', 'FAILED: ' + '; '.join(bad) if bad else 'all passed')
sys.exit(bool(bad))
