#!/usr/bin/env python3
"""media_parity_diff.py <dir>: each on-<case>.png against its off-<case>.png, the window's frame
shot with compositor layers and with the window drawing everything. Writes stats.json and a
diff-<case>.png (differences scaled up, so a single level shows), and prints a line per case."""
import glob, json, os, sys
import numpy as np
from PIL import Image

D = sys.argv[1]
stats = {}
for on in sorted(glob.glob(f'{D}/on-*.png')):
    case = os.path.basename(on)[3:-4]
    a = np.asarray(Image.open(on).convert('RGB')).astype(int)
    b = np.asarray(Image.open(f'{D}/off-{case}.png').convert('RGB')).astype(int)
    d = np.abs(a - b).max(axis=2)
    ys, xs = np.nonzero(d > 1)
    shown = None
    if os.path.exists(f'{D}/shown-{case}.json'):
        shown = json.load(open(f'{D}/shown-{case}.json', encoding='utf-8-sig')).get('shown')
    s = {'layers': shown, 'max': int(d.max()), 'over1': int((d > 1).sum()), 'eq1': int((d == 1).sum()),
         'worst': [int(ys.min()), int(ys.max()), int(xs.min()), int(xs.max())] if len(ys) else None}
    stats[case] = s
    Image.fromarray(np.clip(d * 32, 0, 255).astype(np.uint8)).save(f'{D}/diff-{case}.png')
    print(f"{case}: layers {shown} max {s['max']} px>1 {s['over1']} px=1 {s['eq1']} worst y,y,x,x {s['worst']}")
json.dump(stats, open(f'{D}/stats.json', 'w'), indent=1)
