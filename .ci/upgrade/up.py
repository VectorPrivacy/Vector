"""Upgrade proof: seed with an old release, upgrade with this branch, compare and scan.
   python3 up.py gen DIR | extra DIR | dump DIR OUT | compare A B | scan DIR"""
import sys, os, json, sqlite3, hashlib, hmac, secrets, base64, re
from cryptography.hazmat.primitives.ciphers.aead import ChaCha20Poly1305
from cryptography.hazmat.primitives.ciphers import Cipher, algorithms

P = 2**256 - 2**32 - 977
G = (0x79BE667EF9DCBBAC55A06295CE870B07029BFCDB2DCE28D959F2815B16F81798,
     0x483ADA7726A3C4655DA4FBFC0E1108A8FD17B448A68554199C47D08FFB10D4B8)

def add(a, b):
    if a is None: return b
    if a[0] == b[0] and (a[1] + b[1]) % P == 0: return None
    l = (3*a[0]*a[0] * pow(2*a[1], -1, P) if a == b else (b[1]-a[1]) * pow(b[0]-a[0], -1, P)) % P
    x = (l*l - a[0] - b[0]) % P
    return x, (l*(a[0]-x) - a[1]) % P

def pubkey(k=None):
    k, r, q = k or secrets.randbits(255), None, G
    while k:
        if k & 1: r = add(r, q)
        q, k = add(q, q), k >> 1
    return r[0].to_bytes(32, 'big')

CS = 'qpzry9x8gf2tvdw0s3jn54khce6mua7l'
def bech32(hrp, data):
    bits, n, five = 0, 0, []
    for b in data:
        n, bits = (n << 8) | b, bits + 8
        while bits >= 5:
            bits -= 5; five.append((n >> bits) & 31)
    if bits: five.append((n << (5 - bits)) & 31)
    def polymod(v):
        c = 1
        for x in v:
            t = c >> 25; c = ((c & 0x1ffffff) << 5) ^ x
            for i, g in enumerate([0x3b6a57b2, 0x26508e6d, 0x1ea119fa, 0x3d4233dd, 0x2a1462b3]):
                if (t >> i) & 1: c ^= g
        return c
    exp = [ord(c) >> 5 for c in hrp] + [0] + [ord(c) & 31 for c in hrp]
    m = polymod(exp + five + [0]*6) ^ 1
    return hrp + '1' + ''.join(CS[d] for d in five + [(m >> 5*(5-i)) & 31 for i in range(6)])

def person():
    raw = pubkey()
    return {'npub': bech32('npub', raw), 'hex': raw.hex()}

def gen(d, friends):
    os.makedirs(d, exist_ok=True)
    secret = secrets.randbits(255)
    raw = pubkey(secret)
    me = {'npub': bech32('npub', raw), 'hex': raw.hex()}
    json.dump({'me': me['npub'], 'me_hex': me['hex'], 'nsec': bech32('nsec', secret.to_bytes(32, 'big')), 'friends': [person() for _ in range(friends)]}, open(f'{d}/cast.json', 'w'))

def cast(d): return json.load(open(f'{d}/cast.json'))
def db_path(d): return f"{d}/{cast(d)['me']}/vector.db"

def extra(d):
    """Rows in the tables the seeder's API calls don't reach, written as the old release stores them."""
    c = sqlite3.connect(db_path(d))
    cols = {t: [(r[1], r[2], r[3], r[4]) for r in c.execute(f'PRAGMA table_info({t})')]
            for (t,) in c.execute("SELECT name FROM sqlite_master WHERE type='table'")}
    done = []
    def put(table, **row):
        if table not in cols: return
        for name, ty, notnull, default in cols[table]:
            if name not in row and notnull and default is None:
                row[name] = 0 if 'INT' in ty.upper() else (b'' if 'BLOB' in ty.upper() else '')
        row = {k: v for k, v in row.items() if k in [x[0] for x in cols[table]]}
        c.execute(f"INSERT OR IGNORE INTO {table} ({','.join(row)}) VALUES ({','.join('?'*len(row))})", list(row.values()))
        done.append(table)
    hid = lambda n, k: hashlib.sha256(f'{k}{n}'.encode()).hexdigest()
    for n, f in enumerate(cast(d)['friends'][:12]):
        npub, hx = f['npub'], f['hex']
        put('nip17_wrap_keys', wrap_event_id=hid(n,'w'), rumor_id=hid(n,'r'), recipient_pubkey=hx, role=0, secret=bytes(32), relay_urls='["wss://r.invalid"]', created_at=2000000000, wrap_json=json.dumps({'tags':[['p',hx]]}), rumor_json=json.dumps({'pubkey':hx}))
        put('wrap_outbox', wrap_id=hid(n,'o'), wrap_json=json.dumps({'tags':[['p',hx]]}), relays='["wss://r.invalid"]', next_at=0, created_at=n)
        put('inbox_relays', pubkey=hx, relays='["wss://r.invalid"]', fetched_at=1)
        put('pending_deletions', target=hid(n,'t'), requester=hx, expires_at=4000000000)
        put('thread_states', id=hid(n,'ts'), post=hid(n,'p'), npub=npub, at_ms=1, chat_id=1)
        put('dm_held_wallpapers', chat_id=npub, created_at=1, payload=json.dumps({'by': npub}))
        put('community_held_wraps', wrap_id=hid(n,'h'), community_id='c1', channel_id='ch1', wrap='{}', at_ms=1, author=hx, bytes=2)
        put('community_edition_heads', community_id='c1', entity_id=f'e{n}', version=1, self_hash=bytes(32), author=bytes.fromhex(hx))
        put('community_observed', community_id=f'c{n}', strict=0, gen=1, data=b'\x01' + bytes.fromhex(hx) + b'\x05\x00')
        put('community_bans', community_id='c1', npub=npub)
        put('community_invite_link_sets', community_id='c1', creator=hx, locators='[]')
        put('pending_community_invites', community_id=f'p{n}', bundle_json=json.dumps({'by': npub}), inviter_npub=npub, received_at=1)
        put('pending_channel_keys', community_id='c1', channel_id=f'ch{n}', epoch=1, channel_key=bytes(32), sender=hx, received_at=1)
        put('xdc_instances', topic=f't{n}', chat_id=npub, message_id=hid(n,'m'), app='app')
        put('xdc_updates', topic=f't{n}', uid='u', author=hx, ms=1, body='{}')
        put('xdc_controls', topic=f't{n}', wrap_id='w', t='open', author=hx, plane='p', at_ms=1, body='{}')
        put('xdc_guest', topic=f't{n}', invite='{}', chat_id=npub, message_id=hid(n,'m'), joined_at=1)
        put('miniapps_history', name=f'app{n}', src_url=f'/x/{n}', last_opened_at=1)
    for n, f in enumerate(cast(d)['friends'][:6]):
        cid, ch = hid(n, 'community'), hid(n, 'channel')
        put('communities', community_id=cid, server_root_key=bytes([n]) * 32, name=f'Community {n}', relays='["wss://r.invalid"]', created_at=1, owner_pubkey=f['hex'], banlist=json.dumps([f['hex']]), roles=json.dumps({f['npub']: 1}))
        put('community_channels', community_id=cid, channel_id=ch, channel_key=bytes([n]) * 32, name=f'general {n}', epoch=1, created_at=1)
        put('community_epoch_keys', community_id=cid, scope_id=ch, epoch=1, key=bytes([n]) * 32, created_at=1)
        put('community_guestbook', community_id=cid, events=json.dumps([{'pubkey': f['hex']}]))
        put('community_guestbook_events', community_id=cid, event_id=hid(n, 'g'), body=json.dumps({'by': f['npub']}))
        put('community_departures_seen', community_id=cid, body=json.dumps([f['hex']]))
        put('community_owed_authors', book=1, channel_id=ch, body=bytes.fromhex(f['hex']))
        put('chats', chat_identifier=ch, chat_type=1, participants=json.dumps([x['npub'] for x in cast(d)['friends'][:5]]), metadata='{}', last_read='', created_at=1)
        (chat_id,) = c.execute('SELECT id FROM chats WHERE chat_identifier = ?', [ch]).fetchone()
        for i, who in enumerate(cast(d)['friends'][:5]):
            put('events', id=bytes.fromhex(hid(n * 100 + i, 'cm')), kind=9, chat_id=chat_id, content=f'hello from member {i}', tags=json.dumps([['p', who['hex']]]), created_at=100 + i, received_at=100 + i, npub=who['npub'])
    c.commit()
    print('extra rows in', sorted(set(done)))

def derive(k, label): return hmac.new(k, label, hashlib.sha256).digest()
def chacha(k, nonce, data): return Cipher(algorithms.ChaCha20(k, bytes(4) + nonce), None).encryptor().update(data)

def open_token(k, raw):
    tag, body = raw[:16], raw[16:]
    plain = chacha(derive(k, b'vector/identity/stream'), tag[:12], body)
    return plain if hmac.compare_digest(hmac.new(derive(k, b'vector/identity/tag'), plain, hashlib.sha256).digest()[:16], tag) else None

def unaead(k, raw):
    try: return ChaCha20Poly1305(k).decrypt(raw[:12], raw[12:], None)
    except Exception: return None

TOKEN = re.compile(r'~([A-Za-z0-9_-]{22,})')
HEX = re.compile(r'^(?:[0-9a-f]{2}){28,}$')

def norm(k, v):
    """A cell as what it means, whatever form it is stored in."""
    if isinstance(v, bytes):
        if v[:1] == b'~' and (p := open_token(k, v[1:])) is not None: v = p
        elif (p := unaead(k, v)) is not None:
            try: return norm(k, p.decode())
            except UnicodeDecodeError: v = p
        return v.hex()
    if isinstance(v, str):
        if HEX.match(v) and (p := unaead(k, bytes.fromhex(v))) is not None:
            try: v = p.decode()
            except UnicodeDecodeError: return p.hex()
        def sub(m):
            raw = base64.urlsafe_b64decode(m[1] + '=' * (-len(m[1]) % 4))
            p = open_token(k, raw)
            return m[0] if p is None else p.decode()
        v = TOKEN.sub(sub, v)
        if v[:1] in '[{':
            try: v = json.dumps(json.loads(v), sort_keys=True)
            except Exception: pass
    return v

def dump(d, out):
    k = bytes.fromhex(open(f'{d}/key.hex').read())
    c = sqlite3.connect(db_path(d))
    res = {}
    for (t,) in c.execute("SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%'"):
        try: cur = c.execute(f'SELECT * FROM {t}')
        except sqlite3.OperationalError as e: res[t] = {'error': str(e)}; continue
        names = [x[0] for x in cur.description]
        res[t] = {'cols': names, 'rows': [{n: norm(k, v) for n, v in zip(names, r)} for r in cur]}
    json.dump(res, open(out, 'w'))

def compare(a, b):
    a, b = json.load(open(a)), json.load(open(b))
    bad = 0
    for t, old in sorted(a.items()):
        if 'rows' not in old: continue
        new = b.get(t)
        if new is None: print(f'TABLE GONE {t} ({len(old["rows"])} rows)'); bad += bool(old['rows']); continue
        common = [x for x in old['cols'] if x in new['cols']]
        key = lambda r: json.dumps([r[x] for x in common])
        have = {}
        for r in new['rows']: have[key(r)] = have.get(key(r), 0) + 1
        lost = []
        for r in old['rows']:
            if have.get(key(r), 0): have[key(r)] -= 1
            else: lost.append(r)
        added = sum(have.values())
        print(f'{t}: {len(old["rows"])} -> {len(new["rows"])}' + (f'  CHANGED/LOST {len(lost)}, new {added}' if lost or added else ''))
        if lost:
            bad += 1
            want = lost[0]
            best = max(new['rows'], key=lambda r: sum(r[x] == want[x] for x in common), default={})
            print('   e.g.', {x: (str(want[x])[:80], str(best.get(x))[:80]) for x in common if best.get(x) != want[x]})
    print('DIFFERING TABLES:', bad)

def scan(d):
    """Every byte of every file in the account folder, for each contact as npub, hex and raw key."""
    c = cast(d)
    needles = [(f['npub'], x) for f in c['friends'] for x in (f['npub'].encode(), f['hex'].encode(), bytes.fromhex(f['hex']))]
    hits = {}
    for root, _, files in os.walk(f"{d}/{c['me']}"):
        for name in files:
            blob = open(os.path.join(root, name), 'rb').read()
            n = sum(blob.count(x) for _, x in needles)
            if n: hits[name] = n
    print('FILES NAMING A CONTACT:', hits or 'none')
    db = sqlite3.connect(db_path(d))
    cells = {}
    for (t,) in db.execute("SELECT name FROM sqlite_master WHERE type='table'"):
        try:
            cur = db.execute(f'SELECT * FROM {t}')
        except sqlite3.OperationalError: continue
        names = [x[0] for x in cur.description]
        for r in cur:
            for n, v in zip(names, r):
                b = v if isinstance(v, bytes) else str(v).encode()
                if any(x in b for _, x in needles): cells[f'{t}.{n}'] = cells.get(f'{t}.{n}', 0) + 1
    print('CELLS NAMING A CONTACT:', cells or 'none')

cmd, *args = sys.argv[1:]
if cmd == 'gen': gen(args[0], int(args[1]))
else: globals()[cmd](*args)
