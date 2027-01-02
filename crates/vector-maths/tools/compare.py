#!/usr/bin/env python3
"""Draws every formula in formulas.txt with vector-maths and with KaTeX, side by side.

    npm install katex playwright   # in the output folder
    python3 tools/compare.py <output folder>

Writes compare.html there; screenshot it in any browser.
"""
import io, json, os, struct, subprocess, sys
import brotli
from fontTools.ttLib import TTFont
from fontTools.pens.svgPathPen import SVGPathPen

here = os.path.dirname(os.path.abspath(__file__))
out = sys.argv[1]
font_file = sys.argv[2] if len(sys.argv) > 2 else os.path.join(here, "formulas.txt")
data = open(os.path.join(here, "..", "font", "vector-maths.otf.br"), "rb").read()
font = TTFont(io.BytesIO(brotli.decompress(data[4:])))
order, glyphs = font.getGlyphOrder(), font.getGlyphSet()
paths = {}

def path(i):
    if i not in paths:
        pen = SVGPathPen(glyphs)
        glyphs[order[i]].draw(pen)
        paths[i] = pen.getCommands()
    return paths[i]

EM = int(os.environ.get("EM", 28))

def svg(pieces):
    asc = max(p["a"] for p in pieces) + 0.1
    desc = max(p["d"] for p in pieces) + 0.1
    body, x = [], 0.0
    for p in pieces:
        x += p["s"]
        for op in p["ops"]:
            color = op[-1]
            fill = "#eee" if color < 0 else "#%06x" % color
            if op[0] == "g":
                _, i, gx, gy, s, _c = op
                k = s / 1000 * EM
                body.append(f'<path fill="{fill}" transform="translate({(x+gx)*EM},{(asc-gy)*EM}) scale({k},{-k})" d="{path(i)}"/>')
            elif op[0] == "r":
                _, rx, ry, w, h, _c = op
                body.append(f'<rect fill="{fill}" x="{(x+rx)*EM}" y="{(asc-ry-h)*EM}" width="{w*EM}" height="{h*EM}"/>')
            else:
                _, x0, y0, x1, y1, t, _c = op
                body.append(f'<line stroke="{fill}" stroke-width="{t*EM}" x1="{(x+x0)*EM}" y1="{(asc-y0)*EM}" x2="{(x+x1)*EM}" y2="{(asc-y1)*EM}"/>')
        x += p["w"]
    return f'<svg width="{(x+0.2)*EM}" height="{(asc+desc)*EM}" overflow="visible">{"".join(body)}</svg>'

lines = [l for l in open(font_file).read().split("\n") if "|" in l]
root = os.path.join(here, "..")
dumped = subprocess.run(["cargo", "run", "-q", "--release", "--example", "dump"], cwd=root, input="\n".join(lines) + "\n",
                        capture_output=True, text=True, check=True).stdout.split("\n")
rows = []
for n, (line, result) in enumerate(zip(lines, dumped)):
    mode, src = line.split("|", 1)
    ours = json.loads(result)
    esc = src.replace("&", "&amp;").replace("<", "&lt;")
    left = svg(ours) if ours else '<b style="color:#f66">not typeset</b>'
    rows.append(f'<tr><td colspan=2 class=src>{n}: {esc}</td></tr><tr><td class=ours>{left}</td>'
                f'<td class=k data-d="{int(mode == "D")}" data-s="{esc.replace(chr(34), "&quot;")}"></td></tr>')

page = f"""<!doctype html><meta charset=utf-8><link rel=stylesheet href=node_modules/katex/dist/katex.min.css>
<script src=node_modules/katex/dist/katex.min.js></script>
<style>body{{background:#111;color:#eee;font:13px monospace;margin:12px}}td{{padding:6px 16px;vertical-align:middle;border-bottom:1px solid #222;width:600px}}
.src{{color:#888;border:0}} .katex{{font-size:{EM}px !important}} .katex-display{{margin:0;text-align:left}} .katex-display>.katex{{text-align:left}}</style>
<table><tr><th>Vector</th><th>KaTeX</th></tr>{''.join(rows)}</table>
<script>for (const c of document.querySelectorAll('.k')) katex.render(c.dataset.s, c, {{displayMode: c.dataset.d === '1', throwOnError: false, strict: false}});</script>"""
open(os.path.join(out, "compare.html"), "w").write(page)
