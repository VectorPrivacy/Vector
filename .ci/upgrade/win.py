# Windows: the installed v0.5.2 updates itself to v0.6 through Beta Updates, then v0.5.2 goes back over it.
import glob, json, os, shutil, subprocess, sys, tarfile, time
import lib

repo, kind = sys.argv[1], sys.argv[2]
RUN = lib.RUN
appdata = os.path.join(os.environ['APPDATA'], 'io.vectorapp')
arch = sys.argv[3]
old = f'v052/Vector_0.5.2_{arch}-setup.exe' if kind == 'nsis' else f'v052/Vector_0.5.2_{arch}_en-US.msi'
pub = lib.key()
lib.channel(glob.glob('v06/*.msi') + glob.glob('v06/*setup.exe'), 'v052/latest.json', repo)
lib.ca()
RUN('certutil', '-addstore', '-f', 'Root', 'ca.crt', stdout=subprocess.DEVNULL)
open(r'C:\Windows\System32\drivers\etc\hosts', 'a').write('\n127.0.0.1 github.com objects.githubusercontent.com\n')
server = subprocess.Popen([sys.executable, os.path.join(os.path.dirname(__file__), 'lib.py'), 'serve'],
                          stdout=open('serve.log', 'w'), stderr=subprocess.STDOUT)

def install():
    if kind == 'nsis':
        RUN(os.path.abspath(old), '/S')
    else:
        RUN('msiexec', '/i', os.path.abspath(old), '/qn', '/norestart', '/l*v', 'msi.log')

def exe():
    roots = [os.environ['LOCALAPPDATA'], os.environ['ProgramFiles']]
    found = [p for r in roots for p in glob.glob(os.path.join(r, 'Vector', 'Vector.exe'))]
    assert found, 'no installed Vector.exe'
    return found[0]

def version(p):
    return RUN('powershell', '-c', f"(Get-Item '{p}').VersionInfo.ProductVersion", capture_output=True, text=True).stdout.strip()

def kill():
    subprocess.run(['taskkill', '/F', '/IM', 'Vector.exe'], capture_output=True)
    time.sleep(3)

def shot(name):
    ps = ("Add-Type -AssemblyName System.Windows.Forms,System.Drawing;"
          "$b=[System.Windows.Forms.Screen]::PrimaryScreen.Bounds;$i=New-Object System.Drawing.Bitmap $b.Width,$b.Height;"
          "[System.Drawing.Graphics]::FromImage($i).CopyFromScreen($b.Location,[System.Drawing.Point]::Empty,$b.Size);"
          f"$i.Save('{os.path.abspath('out/' + name + '.png')}')")
    subprocess.run(['powershell', '-c', ps])

def launch(path, cdp=True):
    # As a double-click would; the debugging port is inherited from here.
    os.environ['WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS'] = '--remote-debugging-port=9222' if cdp else ''
    os.startfile(path)

def processes(label):
    ps = ("Get-Process Vector,msedgewebview2 -ErrorAction SilentlyContinue | Select Name,Id,MainWindowTitle | Format-Table | Out-String;"
          "Get-WinEvent -FilterHashtable @{LogName='Application';Id=1000,1001,1026} -MaxEvents 5 -ErrorAction SilentlyContinue |"
          " ?{$_.Message -match 'Vector'} | Select -Expand Message")
    print(label, subprocess.run(['powershell', '-c', ps], capture_output=True, text=True).stdout[:3000])

os.makedirs('out', exist_ok=True)
install()
path = exe()
print('installed', path, version(path))
lib.patch(path, lib.release_pubkey(repo), pub)
# v0.5.2 sets the webview's argument variable itself; point it elsewhere so the port can be set.
b = open(path, 'rb').read()
name = b'WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS'
print('argument variable named', b.count(name), 'times')
open(path, 'wb').write(b.replace(name, name[:-1] + b'X'))
os.makedirs(appdata, exist_ok=True)
tarfile.open(os.path.join(os.path.dirname(__file__), 'fixture.tar.gz')).extractall(appdata)
lib.state(appdata, 'v0.5.2 data')

# The policy reaches the webview however the app was started.
for hive in ('HKLM', 'HKCU'):
    RUN('reg', 'add', hive + r'\SOFTWARE\Policies\Microsoft\Edge\WebView2\AdditionalBrowserArguments', '/v', 'Vector.exe',
        '/d', '--remote-debugging-port=9222', '/f')
launch(path)
time.sleep(45)
shot('1-v052')
subprocess.run(['powershell', '-c', "netstat -ano | findstr 9222; Get-CimInstance Win32_Process -Filter \"name='msedgewebview2.exe'\" |"
                " ?{$_.CommandLine -match 'vector' -and $_.CommandLine -notmatch '--type='} | % CommandLine;"
                " try { (Invoke-WebRequest -UseBasicParsing http://127.0.0.1:9222/json).Content } catch { $_.Exception.Message }"])
processes('v0.5.2 running:')
drive = subprocess.run(['node', os.path.join(os.path.dirname(__file__), 'cdp.cjs'), 'check_channel_update'], timeout=400)
print('driver exit', drive.returncode)
time.sleep(60)
shot('2-after-update')
processes('after update:')
path = exe()
print('installed now', version(path))
print(subprocess.run(['tasklist', '/FI', 'IMAGENAME eq Vector.exe'], capture_output=True, text=True).stdout)
lib.state(appdata, 'after update')
kill()
launch(path, cdp=False)
time.sleep(40)
shot('3-v06-relaunch')
kill()
lib.state(appdata, 'v0.6 second launch')

# Going back: the v0.5.2 installer over v0.6.
if kind == 'msi':
    subprocess.run(['powershell', '-c', "Get-Package Vector -ErrorAction SilentlyContinue | Uninstall-Package -Force"])
install()
path = exe()
print('went back to', version(path))
launch(path)
time.sleep(30)
shot('4-went-back')
kill()
lib.state(appdata, 'after going back')
print(open('serve.log').read()[-3000:])
logs = glob.glob(os.path.join(appdata, '**', 'vector.log'), recursive=True)
if logs:
    shutil.copy(logs[0], 'out/vector.log')

def digest_exe():
    import hashlib
    return hashlib.sha256(open(exe(), 'rb').read()).hexdigest()[:12]

def silent(pattern):
    f = os.path.abspath(glob.glob(pattern)[0])
    if kind == 'msi':
        RUN('msiexec', '/i', f, '/qn', '/norestart')
    else:
        RUN(f, '/S')
    time.sleep(10)

def remove():
    kill()
    subprocess.run(['powershell', '-c', "Get-Package Vector -ErrorAction SilentlyContinue | Uninstall-Package -Force"])
    path = os.path.join(os.environ['LOCALAPPDATA'], 'Vector')
    if os.path.exists(os.path.join(path, 'uninstall.exe')):
        RUN(os.path.join(path, 'uninstall.exe'), '/S')
        time.sleep(15)
    shutil.rmtree(path, ignore_errors=True)

suffix = '*.msi' if kind == 'msi' else '*setup.exe'
def install_p7():
    remove()
    silent('p7/' + suffix)
    print('0.6.0-7 binary', digest_exe())

def install_new():
    was = digest_exe()
    silent('v06/' + suffix)
    # Both builds carry one version number, which an installer may take for already installed.
    if digest_exe() == was:
        print('same version not replaced in place; removing first')
        remove()
        silent('v06/' + suffix)
    print('new binary', digest_exe(), 'was', was)

alive = lambda: 'Vector.exe' in subprocess.run(['tasklist', '/FI', 'IMAGENAME eq Vector.exe'], capture_output=True, text=True).stdout
lib.from_preview7(appdata, install_p7, install_new, lambda: launch(exe(), cdp=False), kill, alive, shot)
server.kill()
