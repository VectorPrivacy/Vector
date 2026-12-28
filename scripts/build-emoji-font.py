#!/usr/bin/env python3
"""Build assets/fonts/VectorEmoji.ttf: the newest emoji as a colour font.

Names and other plain text are drawn by the system's emoji font, which lags Unicode by a year
or more. COLR version 0 is the one colour format all four text systems draw.

The art is Twemoji's, or Noto's where Twemoji has none yet. Version 0 has no gradients, so
each is cut into flat steps.

Writes the list it covers to src/new_emoji.rs: what that holds, plus every single code point
Noto stands in for. Drop one from the list once system fonts have it.

Needs `pip install fonttools picosvg skia-pathops`. build-emoji.mjs runs this.
"""
import pathlib
import re
import xml.etree.ElementTree as ET

import pathops
from fontTools.colorLib.builder import buildCOLR, buildCPAL
from fontTools.fontBuilder import FontBuilder
from fontTools.misc.transform import Transform
from fontTools.pens.cu2quPen import Cu2QuPen
from fontTools.pens.transformPen import TransformPen
from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.svgLib.path import parse_path
from picosvg.svg import SVG as Pico
from picosvg.svg_transform import Affine2D as SVGTransform

ROOT = pathlib.Path(__file__).resolve().parent.parent / "crates" / "vector-app"
ART = [ROOT / "shared" / "ui" / "twemoji" / "svg", ROOT / "shared" / "ui" / "noto-emoji"]
OUT = ROOT / "assets" / "fonts" / "VectorEmoji.ttf"
LIST = ROOT / "src" / "new_emoji.rs"

# The picture's square, a little over an em, sitting on the baseline like the system's.
SIDE, LEFT, TOP, ADVANCE = 1152, 24, 950, 1200
ASCENT, DESCENT = 950, 250


def rgba(colour, alpha=1.0):
    h = {"black": "000", "white": "fff"}.get(colour, colour.lstrip("#"))
    if len(h) == 3:
        h = "".join(c * 2 for c in h)
    return tuple(int(h[i : i + 2], 16) / 255 for i in (0, 2, 4)) + (round(alpha, 3),)


def path_of(d):
    path = pathops.Path()
    parse_path(d, path.getPen())
    return path


def mixed(stops, t):
    """The gradient's colour at `t`, padded past its end stops."""
    before = [s for s in stops if s[0] <= t] or stops[:1]
    after = [s for s in stops if s[0] >= t] or stops[-1:]
    a, b = before[-1], after[0]
    k = 0 if b[0] == a[0] else min(max((t - a[0]) / (b[0] - a[0]), 0), 1)
    ca, cb = a[1], b[1]
    return tuple(round(x + (y - x) * k, 2) for x, y in zip(ca, cb))


def circle(x, y, r):
    return path_of(f"M{x - r},{y}A{r},{r} 0 1 0 {x + r},{y}A{r},{r} 0 1 0 {x - r},{y}Z")


def slab(x, y, dx, dy, t0, t1):
    """What lies across the axis from (x, y) by (dx, dy), between `t0` and `t1` of it."""
    far = 4096 / (dx * dx + dy * dy) ** 0.5
    nx, ny = -dy * far, dx * far
    (ax, ay), (bx, by) = (x + dx * t0, y + dy * t0), (x + dx * t1, y + dy * t1)
    return path_of(f"M{ax + nx},{ay + ny}L{bx + nx},{by + ny}L{bx - nx},{by - ny}L{ax - nx},{ay - ny}Z")


def flat(shape, gradient, alpha, steps=8):
    """(path, colour) layers that stand for `gradient` filling `shape`."""
    g = gradient.attrib
    if g.get("gradientUnits") != "userSpaceOnUse":
        raise ValueError("gradients in box units are not converted")
    stops = [(float(s.get("offset", 0)), rgba(s.get("stop-color", "#000"), float(s.get("stop-opacity", 1)))) for s in gradient]
    matrix = SVGTransform.fromstring(g["gradientTransform"]) if "gradientTransform" in g else SVGTransform.identity()
    first, last = stops[0][0], stops[-1][0]
    edges = [first + (last - first) * i / steps for i in range(steps + 1)]
    mids = [mixed(stops, (edges[i] + edges[i + 1]) / 2) for i in range(steps)]
    # Opaque steps overlap, each to the far end, so no seam shows between them.
    opaque = all(c[3] == 1 for _, c in stops)
    if "r" in g:
        cx, cy, r = (float(g[k]) for k in ("cx", "cy", "r"))
        outer = mixed(stops, last)
        if opaque:
            # Inner discs paint over outer ones.
            bands = [(None, outer)] + [(circle(cx, cy, r * edges[i + 1]), mids[i]) for i in reversed(range(steps))]
        else:
            disc = lambda i: circle(cx, cy, max(r * edges[i], 0.01))
            bands = [(pathops.op(circle(cx, cy, 4096), disc(steps), pathops.PathOp.DIFFERENCE), outer), (disc(0), mids[0])]
            bands += [(pathops.op(disc(i + 1), disc(i), pathops.PathOp.DIFFERENCE), mids[i]) for i in range(steps)]
    else:
        x, y = float(g["x1"]), float(g["y1"])
        axis = x, y, float(g["x2"]) - x, float(g["y2"]) - y
        far = 8
        if opaque:
            bands = [(None, mids[0])] + [(slab(*axis, edges[i], far), mids[i]) for i in range(1, steps)]
        else:
            bands = [(slab(*axis, -far, first), mixed(stops, first)), (slab(*axis, last, far), mixed(stops, last))]
            bands += [(slab(*axis, edges[i], edges[i + 1]), mids[i]) for i in range(steps)]
    for area, c in bands:
        c = c[:3] + (round(c[3] * alpha, 2),)
        if c[3] == 0:
            continue
        if area is not None:
            pen = pathops.Path()
            area.draw(TransformPen(pen.getPen(), Transform(*matrix)))
            area = pathops.op(shape, pen, pathops.PathOp.INTERSECTION)
            if not list(area.segments):
                continue
        yield (shape if area is None else area), c


def shapes(file):
    """(path, colour) for everything the picture paints, back to front, and its size."""
    root = ET.fromstring(Pico.parse(str(file)).topicosvg().tostring())
    size = float(root.get("viewBox").split()[2])
    gradients = {e.get("id"): e for e in root.iter() if e.tag.endswith("Gradient")}
    out = []
    for e in root.iter("{http://www.w3.org/2000/svg}path"):
        path, fill = path_of(e.get("d")), e.get("fill", "#000000")
        alpha = float(e.get("opacity", 1)) * float(e.get("fill-opacity", 1))
        if fill.startswith("url("):
            out += flat(path, gradients[fill[5:-1]], alpha)
        elif fill != "none":
            out.append((path, rgba(fill, alpha)))
    return out, size


def newest():
    held = {int(h, 16) for h in re.findall(r"\\u\{([0-9A-F]+)\}", LIST.read_text())}
    stood_in = {int(f.stem, 16) for f in ART[1].glob("*.svg") if "-" not in f.stem}
    every = sorted(held | stood_in)
    chars = "".join(f"    '\\u{{{cp:X}}}',\n" for cp in every)
    LIST.write_text("// Written by scripts/build-emoji-font.py: what `VectorEmoji.ttf` holds, in order.\n"
                    f"pub const NEW_EMOJI: [char; {len(every)}] = [\n{chars}];\n")
    return every


def main():
    empty = TTGlyphPen(None).glyph()
    glyphs, metrics, cmap = {".notdef": empty, "m": empty}, {".notdef": (ADVANCE, 0), "m": (ADVANCE, 0)}, {ord("m"): "m"}
    layers, palette = {}, []
    covered = newest()
    for cp in covered:
        name = f"u{cp:X}"
        painted, size = shapes(next(d / f"{cp:x}.svg" for d in ART if (d / f"{cp:x}.svg").exists()))
        scale = SIDE / size
        to_font = Transform(scale, 0, 0, -scale, LEFT, TOP)
        glyphs[name], metrics[name], cmap[cp] = empty, (ADVANCE, 0), name
        layers[name] = []
        for i, (path, c) in enumerate(painted):
            pen = TTGlyphPen(None)
            # The flip to y-up reverses every contour together, so non-zero filling holds.
            path.draw(TransformPen(Cu2QuPen(pen, 1.5), to_font))
            layer = f"{name}.{i}"
            glyphs[layer] = pen.glyph()
            if c not in palette:
                palette.append(c)
            layers[name].append((layer, palette.index(c)))

    # CoreText sizes a colour glyph by its base outline, so an empty one draws nothing there: a
    # line from corner to corner of the layers has their box and no ink.
    for name, stack in layers.items():
        boxes = []
        for layer, _ in stack:
            glyphs[layer].recalcBounds(None)
            boxes.append((glyphs[layer].xMin, glyphs[layer].yMin, glyphs[layer].xMax, glyphs[layer].yMax))
        pen = TTGlyphPen(None)
        pen.moveTo((min(b[0] for b in boxes), min(b[1] for b in boxes)))
        pen.lineTo((max(b[2] for b in boxes), max(b[3] for b in boxes)))
        pen.closePath()
        glyphs[name] = pen.glyph()

    order = list(glyphs)
    fb = FontBuilder(1000, isTTF=True)
    fb.setupGlyphOrder(order)
    fb.setupCharacterMap(cmap)
    fb.setupGlyf(glyphs)
    glyf = fb.font["glyf"]
    for name in order:
        glyf[name].recalcBounds(glyf)
        metrics[name] = (ADVANCE, getattr(glyf[name], "xMin", 0))
    fb.setupHorizontalMetrics(metrics)
    fb.setupHorizontalHeader(ascent=ASCENT, descent=-DESCENT)
    fb.setupNameTable({"familyName": "Vector Emoji", "styleName": "Regular", "psName": "VectorEmoji-Regular",
                       # CoreText panics on a face with no full name.
                       "fullName": "Vector Emoji", "uniqueFontIdentifier": "VectorEmoji-Regular", "version": "Version 1.000",
                       "copyright": "Art: Twemoji, CC-BY 4.0; Noto Emoji, Apache 2.0"})
    fb.setupOS2(sTypoAscender=ASCENT, sTypoDescender=-DESCENT, usWinAscent=ASCENT, usWinDescent=DESCENT)
    fb.setupPost(keepGlyphNames=False)
    fb.font["COLR"] = buildCOLR(layers, version=0)
    fb.font["CPAL"] = buildCPAL([palette])
    fb.font["head"].created = fb.font["head"].modified = 0
    fb.font.recalcTimestamp = False
    fb.save(OUT)
    print(f"{len(covered)} emoji, {len(palette)} colours, {OUT.stat().st_size} bytes")


if __name__ == "__main__":
    main()
