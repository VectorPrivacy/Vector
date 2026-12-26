# Shared by the upgrade checks: a test-signed preview channel, a stand-in github.com, data digests.
import datetime, glob, hashlib, http.server, json, os, shutil, sqlite3, ssl, subprocess, sys, tarfile, time, functools

RUN = lambda *a, **k: subprocess.run(a, check=True, **k)

def tauri(*a):
    return RUN('npx', '--no-install', 'tauri', *a, shell=os.name == 'nt', capture_output=True, text=True).stdout

def key():
    """A throwaway updater key; returns the public half in the form the app embeds."""
    tauri('signer', 'generate', '--ci', '-f', '-w', 'test.key', '-p', 'x')
    return open('test.key.pub').read().strip()

def patch(path, old, new):
    old, new = old.encode(), new.encode()
    b = open(path, 'rb').read()
    assert len(old) == len(new) and b.count(old) == 1, (b.count(old), len(old), len(new))
    open(path, 'wb').write(b.replace(old, new))

def release_pubkey(repo):
    conf = json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'v052.conf.json')))
    return conf['plugins']['updater']['pubkey']

def channel(real, stable_json, repo_root, tag='v0.6.0-19'):
    """site/: stable is the real v0.5.2 manifest; preview offers the files in `real`, test-signed."""
    base = 'site/VectorPrivacy/Vector/releases'
    for d in (f'download/{tag}', 'download/preview', 'latest/download'):
        os.makedirs(f'{base}/{d}', exist_ok=True)
    os.makedirs('assets', exist_ok=True)
    v = tag[1:]
    names = ['Vector_aarch64.app.tar.gz', 'Vector_x64.app.tar.gz']
    for arch, deb, rpm, win in (('amd64', 'amd64', 'x86_64', 'x64'), ('aarch64', 'arm64', 'aarch64', 'arm64')):
        names += [f'Vector_{v}_{arch}.AppImage', f'Vector_{v}_{deb}.deb', f'Vector-{v}-1.{rpm}.rpm',
                  f'Vector_{v}_{win}_en-US.msi', f'Vector_{v}_{win}-setup.exe']
    for n in names:
        open(f'assets/{n}', 'w').write('unused')
    for f in real:
        shutil.copy(f, f'assets/{os.path.basename(f)}')
    for n in names:
        tauri('signer', 'sign', '-f', 'test.key', '-p', 'x', f'assets/{n}')
    out = RUN('node', os.path.join(repo_root, 'scripts/updater-manifest.mjs'), 'assets', tag,
              'VectorPrivacy/Vector', capture_output=True, text=True).stdout
    open(f'{base}/download/preview/latest.json', 'w').write(out)
    shutil.copy(stable_json, f'{base}/latest/download/latest.json')
    for f in real:
        shutil.copy(f, f'{base}/download/{tag}/')

def ca():
    """A CA that shares ISRG Root X1's name and key size, so it can stand in for it in a binary."""
    subj = '/C=US/O=Internet Security Research Group/CN=ISRG Root X1'
    env = dict(os.environ, MSYS_NO_PATHCONV='1')
    o = lambda *a: RUN('openssl', *a, env=env, capture_output=True)
    o('req', '-x509', '-newkey', 'rsa:4096', '-nodes', '-days', '3', '-subj', subj, '-keyout', 'ca.key',
      '-out', 'ca.crt', '-addext', 'basicConstraints=critical,CA:TRUE', '-addext', 'keyUsage=critical,keyCertSign')
    o('req', '-newkey', 'rsa:2048', '-nodes', '-subj', '/CN=github.com', '-keyout', 'gh.key', '-out', 'gh.csr')
    open('ext', 'w').write('subjectAltName=DNS:github.com,DNS:objects.githubusercontent.com\n'
                           'basicConstraints=CA:FALSE\nextendedKeyUsage=serverAuth\n')
    o('x509', '-req', '-in', 'gh.csr', '-CA', 'ca.crt', '-CAkey', 'ca.key', '-CAcreateserial', '-days', '3',
      '-extfile', 'ext', '-out', 'gh.crt')

def serve():
    H = functools.partial(http.server.SimpleHTTPRequestHandler, directory='site')
    s = http.server.ThreadingHTTPServer(('0.0.0.0', 443), H)
    c = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
    c.load_cert_chain('gh.crt', 'gh.key')
    s.socket = c.wrap_socket(s.socket, server_side=True)
    s.serve_forever()

def state(root, label):
    for db in sorted(glob.glob(os.path.join(root, '**', 'npub*', 'vector.db'), recursive=True)):
        c = sqlite3.connect(db)
        q = lambda s: c.execute(s).fetchone()
        h = hashlib.sha256()
        for r in c.execute("select id,content,created_at,chat_id from events where id not like 'timer-%' "
                           "and id not like 'pins-mod-%' and not(kind=30078 and length(id)=64) order by id"):
            # Schema 138 keeps ids and sealed text as bytes: compare the text they stand for.
            h.update(repr(tuple(v.hex() if isinstance(v, bytes) else v for v in r)).encode())
        st = dict(c.execute("select key,substr(value,1,60) from settings where key in "
                            "('security_type','encryption_enabled','device_protect_failed','last_app_version')"))
        print(f'STATE[{label}]', os.path.basename(os.path.dirname(db))[:12], 'schema',
              q('select max(id) from schema_migrations')[0], 'events', q('select count(*) from events')[0],
              'chats', q('select count(*) from chats')[0], 'digest', h.hexdigest()[:10], st,
              q('pragma quick_check')[0], flush=True)
        c.close()

def boot_log(root):
    """What the launches so far logged: how each started, what loaded, and anything that panicked."""
    for log in glob.glob(os.path.join(root, '**', 'vector.log'), recursive=True):
        for line in open(log, errors='replace'):
            if any(w in line for w in ('[Boot] Vector', 'loaded ', 'could not read', 'panicked', 'Device protection', '[db]')):
                print('LOG', line.strip()[:200], flush=True)

def from_preview7(appdata, install_old, install_new, launch, kill, alive, shot):
    """A profile 0.6.0-7 has already upgraded and sealed, then the new build over it."""
    shutil.rmtree(appdata, ignore_errors=True)
    os.makedirs(appdata, exist_ok=True)
    tarfile.open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'fixture.tar.gz')).extractall(appdata)
    for step, install, label in ((1, install_old, '0.6.0-7 data'), (2, install_new, '0.6.0-7 to new'), (3, None, 'new second launch')):
        if install:
            install()
        launch()
        time.sleep(45)
        shot(f'p7-{step}')
        print(f'RUNNING[{label}]', alive(), flush=True)
        kill()
        state(appdata, label)
    boot_log(appdata)

def grow(root, account, factor):
    """Copies of every message under new ids, so the upgrade takes long enough to be watched."""
    db, = glob.glob(os.path.join(root, account + '*', 'vector.db'))
    c = sqlite3.connect(db)
    cols = [r[1] for r in c.execute('pragma table_info(events)')]
    new = {'id': 'lower(hex(randomblob(32)))', 'wrapper_event_id': 'NULL'}
    c.execute('create temp table seed as select * from events')
    for _ in range(factor):
        c.execute(f"insert into events ({','.join(cols)}) select {','.join(new.get(n, n) for n in cols)} from seed")
    c.commit()
    c.execute('pragma wal_checkpoint(truncate)')
    print('grown to', c.execute('select count(*) from events').fetchone()[0], 'events', os.path.getsize(db) >> 20, 'MB')
    c.close()

def kept(before, after):
    """Every message of every account before is still there after, under the same id."""
    def read(root):
        out = {}
        for db in glob.glob(os.path.join(root, '**', 'npub*', 'vector.db'), recursive=True):
            c = sqlite3.connect(db)
            out[os.path.basename(os.path.dirname(db))[:12]] = {
                (r[0].hex() if isinstance(r[0], bytes) else r[0]): (r[1].hex() if isinstance(r[1], bytes) else r[1])
                for r in c.execute('select id, content from events')}
            c.close()
        return out
    a, b = read(before), read(after)
    for account, rows in a.items():
        new = b.get(account, {})
        print(f'KEPT {account}: {len(rows)} before, {len(rows.keys() & new.keys())} still there, '
              f'{sum(1 for k in rows.keys() & new.keys() if rows[k] == new[k])} with the same stored bytes', flush=True)

if __name__ == '__main__':
    if sys.argv[1] == 'serve':
        serve()
    elif sys.argv[1] == 'state':
        state(sys.argv[2], sys.argv[3])
    elif sys.argv[1] == 'grow':
        grow(sys.argv[2], sys.argv[3], int(sys.argv[4]))
    elif sys.argv[1] == 'kept':
        kept(sys.argv[2], sys.argv[3])
