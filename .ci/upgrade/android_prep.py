# Android: trust the test CA inside v0.5.2, sign it with the test key, and publish v0.6 as the preview.
import glob, json, os, shutil, subprocess, sys, zipfile
import lib

RUN = lib.RUN
v052, v06, keystore = sys.argv[1], sys.argv[2], sys.argv[3]
here = os.path.dirname(os.path.abspath(__file__))
tools = sorted(glob.glob(os.environ['ANDROID_HOME'] + '/build-tools/*'))[-1]
lib.ca()
base = 'site/VectorPrivacy/Vector/releases'
for d in ('download/preview', 'latest/download'):
    os.makedirs(f'{base}/{d}', exist_ok=True)
shutil.copy(v06, f'{base}/download/preview/Vector-x86_64.apk')
json.dump({'version': '0.6.0-7', 'notes': ''}, open(f'{base}/download/preview/latest.json', 'w'))
json.dump({'version': '0.5.2', 'notes': ''}, open(f'{base}/latest/download/latest.json', 'w'))

patched = 0
with zipfile.ZipFile(v052) as src, zipfile.ZipFile('unaligned.apk', 'w') as dst:
    for info in src.infolist():
        if info.filename.startswith('META-INF/'):
            continue
        data = src.read(info)
        if info.filename.startswith('lib/') and info.filename.endswith('.so'):
            open('lib.so', 'wb').write(data)
            r = subprocess.run([sys.executable, os.path.join(here, 'swaproots.py'),
                                '/usr/share/ca-certificates/mozilla/ISRG_Root_X1.crt', 'ca.crt', 'lib.so'],
                               capture_output=True, text=True)
            if r.returncode == 0:
                patched += 1
                print(info.filename, r.stdout.strip())
                data = open('lib.so', 'rb').read()
        dst.writestr(info, data)
assert patched, 'no library carries the web roots'
RUN(f'{tools}/zipalign', '-f', '-p', '4', 'unaligned.apk', 'v052-test.apk')
RUN(f'{tools}/apksigner', 'sign', '--ks', keystore, '--ks-pass', 'pass:testtest', 'v052-test.apk')
