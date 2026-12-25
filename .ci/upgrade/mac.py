# macOS: the installed v0.5.2 updates itself to v0.6 through Beta Updates, then v0.5.2 goes back over it.
import glob, os, shutil, sqlite3, subprocess, sys, tarfile, time
import lib

repo = sys.argv[1]
RUN = lib.RUN
here = os.path.dirname(os.path.abspath(__file__))
home = os.path.expanduser('~')
appdata = f'{home}/Library/Application Support/io.vectorapp'
app = '/Applications/Vector.app'
pub = lib.key()
lib.channel(glob.glob('v06/*.app.tar.gz'), 'v052/latest.json', repo)
lib.ca()
RUN('swiftc', '-O', os.path.join(here, 'ocr.swift'), '-o', 'ocr')
subprocess.run(['sudo', 'security', 'authorizationdb', 'write', 'com.apple.trust-settings.admin', 'allow'])
RUN('sudo', 'security', 'add-trusted-cert', '-d', '-r', 'trustRoot', '-k', '/Library/Keychains/System.keychain', 'ca.crt', timeout=60)
RUN('sudo', 'sh', '-c', 'echo "127.0.0.1 github.com objects.githubusercontent.com" >> /etc/hosts')
server = subprocess.Popen(['sudo', sys.executable, os.path.join(here, 'lib.py'), 'serve'],
                          stdout=open('serve.log', 'w'), stderr=subprocess.STDOUT)
os.makedirs('out', exist_ok=True)

def version():
    return RUN('defaults', 'read', f'{app}/Contents/Info', 'CFBundleShortVersionString', capture_output=True, text=True).stdout.strip()

def install():
    subprocess.run(['rm', '-rf', app])
    RUN('tar', '-xzf', glob.glob('v052/*.app.tar.gz')[0], '-C', '/Applications')

def binary():
    return glob.glob(f'{app}/Contents/MacOS/*')[0]

def launch():
    RUN('open', app)

def kill():
    subprocess.run(['pkill', '-9', '-f', f'{app}/Contents/MacOS'])
    time.sleep(3)

def shot(name):
    subprocess.run(['screencapture', '-x', f'out/{name}.png'])

def click(*texts, tries=20):
    for _ in range(tries):
        shot('ocr')
        r = subprocess.run(['./ocr', 'out/ocr.png', *texts], capture_output=True, text=True)
        if r.returncode == 0:
            x, y, what = r.stdout.split(' ', 2)
            scale = int(RUN('osascript', '-l', 'JavaScript', '-e', "ObjC.import('AppKit'); $.NSScreen.mainScreen.backingScaleFactor", capture_output=True, text=True).stdout.strip() or 1)
            print('click', what.strip(), x, y, flush=True)
            subprocess.run(['cliclick', f'c:{int(x) // scale},{int(y) // scale}'])
            return what.strip()
        time.sleep(3)
    return None

install()
print('installed', version())
lib.patch(binary(), lib.release_pubkey(repo), pub)
RUN('codesign', '--force', '--deep', '-s', '-', app)
os.makedirs(appdata, exist_ok=True)
tarfile.open(os.path.join(here, 'fixture.tar.gz')).extractall(appdata)
lib.state(appdata, 'v0.5.2 data')

# First run creates the webview's storage; the Beta Updates switch is a key in it.
launch()
time.sleep(30)
shot('1-v052')
subprocess.run(['osascript', '-e', 'tell application id "io.vectorapp" to quit'])
time.sleep(8)
kill()
stores = glob.glob(f'{home}/Library/WebKit/io.vectorapp/**/localstorage.sqlite3', recursive=True) + \
    glob.glob(f'{home}/Library/WebKit/io.vectorapp/**/*.localstorage', recursive=True)
print('webview stores', stores)
for s in stores:
    c = sqlite3.connect(s)
    c.execute('insert or replace into ItemTable (key, value) values (?, ?)', ('beta_updates', 'true'.encode('utf-16-le')))
    c.commit()
    c.close()

launch()
time.sleep(30)
shot('2-offered')
first = click('Download Now')
time.sleep(5)
click('Download Update', 'Restart Now', tries=10)
time.sleep(45)
shot('3-downloaded')
click('Restart Now', tries=5)
time.sleep(60)
shot('4-after-update')
print('installed now', version())
lib.state(appdata, 'after update')
kill()
launch()
time.sleep(40)
shot('5-v06-relaunch')
kill()
lib.state(appdata, 'v0.6 second launch')

install()
print('went back to', version())
launch()
time.sleep(30)
shot('6-went-back')
kill()
lib.state(appdata, 'after going back')
lib.boot_log(appdata)
print(open('serve.log').read()[-3000:])
for log in glob.glob(f'{appdata}/**/vector.log', recursive=True)[:1]:
    shutil.copy(log, 'out/vector.log')
def unpack(pattern):
    subprocess.run(['rm', '-rf', app])
    RUN('tar', '-xzf', glob.glob(pattern)[0], '-C', '/Applications')
    print(pattern.split('/')[0], 'version', version(), flush=True)

alive = lambda: subprocess.run(['pgrep', '-f', f'{app}/Contents/MacOS'], capture_output=True).returncode == 0
lib.from_preview7(appdata, lambda: unpack('p7/*.app.tar.gz'), lambda: unpack('v06/*.app.tar.gz'), launch, kill, alive, shot)
os.remove('out/ocr.png')
subprocess.run(['sudo', 'pkill', '-f', 'lib.py serve'])
