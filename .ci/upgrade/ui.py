# Taps the first accessibility node whose text or description matches, keeping each dump.
import re, subprocess, sys, time

def adb(*a):
    return subprocess.run(['adb', *a], capture_output=True, text=True, errors='replace').stdout

def dump(name):
    adb('shell', 'uiautomator', 'dump', '/sdcard/ui.xml')
    xml = adb('shell', 'cat', '/sdcard/ui.xml')
    open(f'out/{name}.xml', 'w').write(xml)
    open(f'out/{name}.png', 'wb').write(subprocess.run(['adb', 'exec-out', 'screencap', '-p'], capture_output=True).stdout)
    return xml

def nodes(xml):
    for n in re.findall(r'<node [^>]*>', xml):
        a = dict(re.findall(r'([\w-]+)="([^"]*)"', n))
        x1, y1, x2, y2 = map(int, re.findall(r'\d+', a['bounds']))
        yield (a.get('text', '') + ' | ' + a.get('content-desc', '')), (x1 + x2) // 2, (y1 + y2) // 2

name, pattern = sys.argv[1], sys.argv[2]
# GPUI builds its accessibility tree on first ask, so early dumps come back empty.
for _ in range(14):
    found = [(t, x, y) for t, x, y in nodes(dump(name)) if re.search(pattern, t, re.I)]
    if found:
        # Last drawn is on top: a sheet over a list, the newest message under older ones.
        t, x, y = found[-1]
        print(f'TAP[{name}] {t!r} at {x},{y}', flush=True)
        adb('shell', 'input', 'tap', str(x), str(y))
        sys.exit(0)
    time.sleep(3)
print(f'NOTHING[{name}] matches {pattern!r}; on screen:', [t for t, _, _ in nodes(dump(name))][:60], flush=True)
sys.exit(1)
