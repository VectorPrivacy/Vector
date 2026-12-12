#!/usr/bin/env python3
"""gif_chats.py <out dir>: the parity fixtures plus chats of animated pictures, for checking
compositor layers against the window's own drawing. The first chat becomes one of a 480x270 GIF;
the chat of six takes its id with the last letter made `a`. The GIFs are drawn here, opaque.
"""
import copy, hashlib, json, math, os, sys
from PIL import Image, ImageDraw

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = sys.argv[1]
os.makedirs(f'{OUT}/media', exist_ok=True)
d = json.load(open(f'{HERE}/fixtures.json'))
base = d['chats'][0]
template = base['messages'][0]


def gif(name, w, h, frames=24):
    path = f'media/{name}-{w}x{h}.gif'
    out = []
    for n in range(frames):
        t = n / frames
        im = Image.new('RGB', (w, h))
        px = im.load()
        for y in range(h):
            for x in range(w):
                px[x, y] = (int(127 + 127 * math.sin(6.28 * (x / w + t))), int(255 * y / max(h - 1, 1)),
                            int(127 + 127 * math.cos(6.28 * (y / h - t))))
        g = ImageDraw.Draw(im)
        r = min(w, h) // 4
        cx, cy = int(w / 2 + (w / 3) * math.cos(6.28 * t)), int(h / 2 + (h / 4) * math.sin(6.28 * t))
        g.ellipse([cx - r, cy - r, cx + r, cy + r], fill=(250, 250, 240))
        out.append(im.quantize(colors=255, dither=Image.Dither.NONE))
    out[0].save(f'{OUT}/{path}', save_all=True, append_images=out[1:], duration=80, loop=0, disposal=1)
    return path


def chat(cid, paths):
    msgs = []
    for i, p in enumerate(paths):
        w, h = Image.open(f'{OUT}/{p}').size
        m = copy.deepcopy(template)
        m.update({"id": hashlib.sha256(f'{cid}{i}'.encode()).hexdigest(), "content": "", "replied_to": "",
                  "at": template['at'] - (len(paths) - i) * 1000,
                  "attachments": [{"id": hashlib.sha256((cid + p + str(i)).encode()).hexdigest(), "key": "",
                                   "nonce": "", "extension": "gif", "name": "", "url": "https://example.invalid/" + p,
                                   "path": p, "size": os.path.getsize(f'{OUT}/{p}'),
                                   "img_meta": {"thumbhash": "U(^ /twg4<&F@NQS~xhD@CSA", "width": w, "height": h},
                                   "downloading": False, "downloaded": True}]})
        msgs.append(m)
    hello = copy.deepcopy(template)
    hello.update({"id": hashlib.sha256(f'{cid}hello'.encode()).hexdigest(), "content": "hi", "replied_to": "",
                  "attachments": [], "at": template['at'] - (len(paths) + 1) * 1000, "mine": True})
    msgs.insert(0, hello)
    c = copy.deepcopy(base)
    c.update({'id': cid, 'participants': [cid], 'messages': msgs, 'last_read': msgs[-1]['id']})
    return c


one = chat(base['id'], [gif('big', 480, 270)])
six = chat(base['id'][:-1] + 'a', [gif(f'small{i}', 176, 99 if i % 2 else 132, 12) for i in range(6)])
d['chats'] = [one, six] + d['chats'][1:]
json.dump(d, open(f'{OUT}/fixtures.json', 'w'))
for c in (one, six):
    print(c['id'], len(c['messages']) - 1, 'GIFs')
