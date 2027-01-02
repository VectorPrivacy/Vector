"""Kill the upgrade at random moments, let it finish on the next unlock, and compare.
   python3 interrupt.py OPEN_BINARY SEEDED_DIR ROUNDS"""
import gc, sys, os, shutil, subprocess, random, time, json, io, contextlib
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.argv, args = [sys.argv[0], 'noop'], sys.argv[1:]
def noop(): pass
import builtins; builtins.noop = noop
src = open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'up.py')).read().split("cmd, *args = sys.argv[1:]")[0]
exec(src)

binary, seeded, rounds = args[0], args[1], int(args[2])
work = seeded + '.kill'
def start():
    p = subprocess.Popen([binary, '--nocapture', '--test-threads=1'], env={**os.environ, 'UP_DIR': work}, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    return p
def fresh():
    gc.collect()  # Windows can't delete a database a dropped connection still holds.
    shutil.rmtree(work, ignore_errors=True); shutil.copytree(seeded, work)

# When each stage is reached, from launch.
fresh(); launched = time.time(); p = start(); at = {}
for line in p.stdout:
    for mark in ('UPGRADE START', 'UPGRADE DONE'):
        if mark in line: at[mark] = time.time() - launched
p.wait(); assert p.returncode == 0
begin, end = at['UPGRADE START'], at['UPGRADE DONE']
total = time.time() - launched
print(f'migrations and unlock end at {begin:.2f}s, upgrade ends at {end:.2f}s, exit at {total:.2f}s')
mode = args[3] if len(args) > 3 else 'any'
windows = {'any': (0, total), 'early': (0, begin), 'late': (end - (end - begin) * 0.25, total)}
failures, states = 0, {'before commit': 0, 'after commit': 0, 'finished first': 0}
for n in range(rounds):
    fresh(); launched = time.time(); p = start()
    wait = random.uniform(*windows[mode]); time.sleep(max(0, wait - (time.time() - launched)))
    p.kill(); rest = p.stdout.read(); p.wait()
    try:
        c = sqlite3.connect(db_path(work))
        sealed = c.execute("SELECT 1 FROM settings WHERE key='identities_sealed'").fetchone(); c.close()
    except sqlite3.OperationalError: sealed = None
    states['finished first' if 'UPGRADE DONE' in rest else 'after commit' if sealed else 'before commit'] += 1
    p = start(); out = p.communicate()[0]
    buf = io.StringIO()
    with contextlib.redirect_stdout(buf):
        if p.returncode == 0:
            dump(work, work + '.json'); compare(seeded + '.old.json', work + '.json'); scan(work)
    res = buf.getvalue()
    ok = p.returncode == 0 and 'DIFFERING TABLES: 0' in res and 'FILES NAMING A CONTACT: none' in res and 'CELLS NAMING A CONTACT: none' in res
    if not ok:
        failures += 1
        print(f'ROUND {n} FAILED (killed after {wait:.2f}s, {"sealed" if sealed else "clear"}):', out[-1500:] if p.returncode else res[-1500:])
print(f'{rounds} kills, {failures} failures, landed: {states}')
