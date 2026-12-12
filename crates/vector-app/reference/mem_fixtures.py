#!/usr/bin/env python3
"""mem_fixtures.py: fixtures for measuring memory in near-real use, written beside this script.

mem-fixtures.json: the parity fixtures plus a 400-message text chat, a 60-photo chat (phone-sized
JPEGs) and a 10-GIF chat. mem-heavy.json: 4,113 distinct profiles, 632 chats, 18 Communities, the
first with 3,000 members. mem-ids.json names the chats and Community the measuring run opens.
"""
import copy, hashlib, json, math, os, random
from PIL import Image, ImageDraw, ImageFilter

HERE = os.path.dirname(os.path.abspath(__file__))
os.makedirs(f'{HERE}/mem', exist_ok=True)
base = json.load(open(f'{HERE}/fixtures.json'))
NOW = base['now']
rng = random.Random(1212)

P = 2**256 - 2**32 - 977
CHARSET = 'qpzry9x8gf2tvdw0s3jn54khce6mua7l'


def bech32(hrp, data):
    def polymod(values):
        gen = [0x3b6a57b2, 0x26508e6d, 0x1ea119fa, 0x3d4233dd, 0x2a1462b3]
        chk = 1
        for v in values:
            b = chk >> 25
            chk = (chk & 0x1ffffff) << 5 ^ v
            for i in range(5):
                chk ^= gen[i] if (b >> i) & 1 else 0
        return chk
    acc, bits, five = 0, 0, []
    for b in data:
        acc = (acc << 8) | b
        bits += 8
        while bits >= 5:
            bits -= 5
            five.append((acc >> bits) & 31)
    if bits:
        five.append((acc << (5 - bits)) & 31)
    exp = [ord(c) >> 5 for c in hrp] + [0] + [ord(c) & 31 for c in hrp]
    pm = polymod(exp + five + [0] * 6) ^ 1
    return hrp + '1' + ''.join(CHARSET[d] for d in five + [(pm >> 5 * (5 - i)) & 31 for i in range(6)])


def npub(seed):
    n = 0
    while True:
        x = hashlib.sha256(f'{seed}/{n}'.encode()).digest()
        xi = int.from_bytes(x, 'big')
        if xi < P and pow((xi ** 3 + 7) % P, (P - 1) // 2, P) == 1:
            return bech32('npub', x)
        n += 1


def hid(*parts):
    return hashlib.sha256('/'.join(map(str, parts)).encode()).hexdigest()


WORDS = ('the a we it is was just think build ship relay key chat photo night tomorrow sure maybe '
         'love that idea sounds great lol yes no wait really nice fixed broke again test update '
         'coffee weekend train late early meeting call voice music game play stream link read '
         'later thanks sorry happy deal tonight morning cat dog rain sun window code rust fast').split()
EMOJI = ['😂', '🔥', '👍', '❤️', '🎉', '🤔', '😅', '🙏', '✨', '🚀']


def sentence():
    n = rng.choice([2, 3, 4, 6, 8, 12, 18, 30, 45])
    s = ' '.join(rng.choice(WORDS) for _ in range(n)).capitalize()
    if rng.random() < .25:
        s += ' ' + rng.choice(EMOJI)
    return s + rng.choice(['', '.', '!', '?'])


def name():
    syl = ['ka', 'ri', 'mo', 'zen', 'lu', 'tor', 'vel', 'an', 'is', 'ko', 'sha', 'dra', 'mi', 'el', 'ro', 'th']
    return ''.join(rng.choice(syl) for _ in range(rng.randint(2, 3))).capitalize()


tmpl_msg = next(m for c in base['chats'] for m in c['messages'] if not m['attachments'])
tmpl_att = next(a for c in base['chats'] for m in c['messages'] for a in m['attachments'] if a['extension'] == 'png')
tmpl_dm = base['chats'][0]
tmpl_ch = next(c for c in base['chats'] if c['chat_type'] == 'Community')
tmpl_prof = base['profiles'][1]
tmpl_comm = base['communities'][0]


def msg(chat, i, n, author, content, mine=False, att=None, reply=''):
    m = copy.deepcopy(tmpl_msg)
    m.update({'id': hid(chat, i), 'content': content, 'replied_to': reply, 'attachments': att or [],
              'at': NOW - (n - i) * 47_000, 'mine': mine, 'npub': base['npub'] if mine else author,
              'reactions': [], 'preview_metadata': None})
    return m


def dm(cid, msgs):
    c = copy.deepcopy(tmpl_dm)
    c.update({'id': cid, 'participants': [cid], 'messages': msgs, 'last_read': msgs[-1]['id'] if msgs else '',
              'unread_from': ''})
    return c


def attachment(cid, i, path, ext, w, h):
    a = copy.deepcopy(tmpl_att)
    a.update({'id': hid(cid, 'att', i), 'extension': ext, 'url': 'https://example.invalid/' + path, 'path': path,
              'size': os.path.getsize(f'{HERE}/{path}'), 'img_meta': {**tmpl_att['img_meta'], 'width': w, 'height': h}})
    return a


def photo(i):
    w, h = (4032, 3024) if i % 3 else (3024, 4032)
    path = f'mem/photo{i:02}.jpg'
    if not os.path.exists(f'{HERE}/{path}'):
        r = random.Random(i)
        small = Image.new('RGB', (64, 48) if w > h else (48, 64))
        px = small.load()
        a, b = [tuple(r.randrange(256) for _ in range(3)) for _ in range(2)]
        for y in range(small.height):
            for x in range(small.width):
                t = (x + y) / (small.width + small.height)
                px[x, y] = tuple(int(a[k] * (1 - t) + b[k] * t + r.randrange(-30, 30)) for k in range(3))
        im = small.resize((w, h), Image.BICUBIC)
        g = ImageDraw.Draw(im)
        for _ in range(12):
            x, y, s = r.randrange(w), r.randrange(h), r.randrange(80, 900)
            g.ellipse([x, y, x + s, y + s], fill=tuple(r.randrange(256) for _ in range(3)))
        im = im.filter(ImageFilter.GaussianBlur(6))
        noise = Image.effect_noise((w, h), 40).convert('RGB')
        Image.blend(im, noise, .12).save(f'{HERE}/{path}', quality=88)
    return path, w, h


def gif(i, w=480, h=270, frames=24):
    path = f'mem/gif{i}.gif'
    if not os.path.exists(f'{HERE}/{path}'):
        out = []
        for n in range(frames):
            t = n / frames
            im = Image.new('RGB', (w, h))
            px = im.load()
            for y in range(h):
                for x in range(w):
                    px[x, y] = (int(127 + 127 * math.sin(6.28 * (x / w + t + i / 10))), int(255 * y / (h - 1)),
                                int(127 + 127 * math.cos(6.28 * (y / h - t))))
            g = ImageDraw.Draw(im)
            r = min(w, h) // 4
            cx, cy = int(w / 2 + (w / 3) * math.cos(6.28 * t)), int(h / 2 + (h / 4) * math.sin(6.28 * t))
            g.ellipse([cx - r, cy - r, cx + r, cy + r], fill=(250, 250, 240))
            out.append(im.quantize(colors=255, dither=Image.Dither.NONE))
        out[0].save(f'{HERE}/{path}', save_all=True, append_images=out[1:], duration=80, loop=0, disposal=1)
    return path, w, h


def avatar(i):
    path = f'mem/av{i:03}.jpg'
    if not os.path.exists(f'{HERE}/{path}'):
        r = random.Random(10_000 + i)
        im = Image.new('RGB', (256, 256), tuple(r.randrange(256) for _ in range(3)))
        g = ImageDraw.Draw(im)
        for _ in range(5):
            x, y, s = r.randrange(256), r.randrange(256), r.randrange(40, 160)
            g.ellipse([x - s // 2, y - s // 2, x + s // 2, y + s // 2], fill=tuple(r.randrange(256) for _ in range(3)))
        im.save(f'{HERE}/{path}', quality=85)
    return path


def profile(np, i, avatars):
    p = copy.deepcopy(tmpl_prof)
    nm = name()
    p.update({'id': np, 'name': nm.lower(), 'display_name': nm, 'mine': False,
              'about': sentence() if rng.random() < .5 else '',
              'avatar_cached': avatars[i % len(avatars)] if rng.random() < .7 else '', 'avatar': ''})
    if p['avatar_cached']:
        p['avatar'] = 'https://example.invalid/' + p['avatar_cached']
    return p


# --- Everyday account: the parity fixtures plus three chats.
everyday = copy.deepcopy(base)
friends = [p['id'] for p in base['profiles'] if not p.get('mine')]
text_id, photo_id, gif_id = friends[0], friends[1], friends[2]
everyday['chats'] = [c for c in everyday['chats'] if c['id'] not in (text_id, photo_id, gif_id)]

msgs, mine = [], False
for i in range(400):
    if rng.random() < .3:
        mine = not mine
    reply = msgs[-rng.randint(1, min(len(msgs), 20))]['id'] if msgs and rng.random() < .08 else ''
    msgs.append(msg(text_id, i, 400, text_id, sentence(), mine, reply=reply))
everyday['chats'].append(dm(text_id, msgs))

msgs = []
for i in range(60):
    path, w, h = photo(i)
    msgs.append(msg(photo_id, i, 60, photo_id, sentence() if i % 4 == 0 else '', i % 5 == 0,
                    [attachment(photo_id, i, path, 'jpg', w, h)]))
everyday['chats'].append(dm(photo_id, msgs))

msgs = []
for i in range(10):
    path, w, h = gif(i)
    msgs.append(msg(gif_id, i, 10, gif_id, '', i % 3 == 0, [attachment(gif_id, i, path, 'gif', w, h)]))
everyday['chats'].append(dm(gif_id, msgs))
json.dump(everyday, open(f'{HERE}/mem-fixtures.json', 'w'))

# --- Heavy account.
heavy = copy.deepcopy(base)
avatars = [avatar(i) for i in range(400)]
people = [npub(f'heavy/{i}') for i in range(4113 - 1)]
heavy['profiles'] = [p for p in base['profiles'] if p.get('mine')] + [profile(n, i, avatars) for i, n in enumerate(people)]
me = heavy['npub']

communities, chats = [], []
for k in range(18):
    cid = hid('community', k)
    members = [me] + (people[:2999] if k == 0 else rng.sample(people, rng.randint(20, 400)))
    c = copy.deepcopy(tmpl_comm)
    chans = []
    for j, cname in enumerate(['general', 'chat', 'media']):
        ch = copy.deepcopy(tmpl_comm['channels'][0])
        ch.update({'channel_id': hid('channel', k, j), 'name': cname, 'category_id': None, 'topic': sentence()})
        chans.append(ch)
        n = 300 if k == 0 and j == 0 else rng.randint(5, 60)
        cm = [msg(ch['channel_id'], i, n, rng.choice(members[1:]), sentence()) for i in range(n)]
        chat = copy.deepcopy(tmpl_ch)
        chat.update({'id': ch['channel_id'], 'messages': cm, 'last_read': cm[-1]['id'], 'unread_from': ''})
        chat['metadata']['custom_fields'].update({'community_id': cid, 'name': f'{name()} Club',
                                                  'primary_channel': chans[0]['channel_id'], 'channel_name': cname,
                                                  'is_owner': 'false', 'owner_npub': members[1]})
        chats.append(chat)
    c.update({'community_id': cid, 'name': 'Big Server' if k == 0 else f'{name()} Club', 'is_owner': False,
              'channels': chans, 'categories': [], 'primary_channel': chans[0]['channel_id'],
              'owner_npub': members[1], 'members': members, 'has_icon': k % 3 == 0})
    if k % 3:
        c.pop('icon', None)
        c.pop('banner', None)
    communities.append(c)

for k, partner in enumerate(people[:632 - len(chats)]):
    n = rng.randint(1, 12)
    chats.append(dm(partner, [msg(partner, i, n + k, partner, sentence(), rng.random() < .4) for i in range(n)]))
heavy['chats'] = chats
heavy['communities'] = communities
heavy['invites'] = []
json.dump(heavy, open(f'{HERE}/mem-heavy.json', 'w'))

json.dump({'text': text_id, 'photos': photo_id, 'gifs': gif_id, 'big': communities[0]['community_id'],
           'big_general': communities[0]['channels'][0]['channel_id']}, open(f'{HERE}/mem-ids.json', 'w'))
print('profiles', len(heavy['profiles']), 'distinct', len({p['id'] for p in heavy['profiles']}),
      'chats', len(chats), 'communities', len(communities), 'big members', len(communities[0]['members']))
