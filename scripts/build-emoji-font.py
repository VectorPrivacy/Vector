#!/usr/bin/env python3
"""Build assets/fonts/VectorEmoji.ttf: Twemoji's newest emoji as a colour font.

Names and other plain text are drawn by the system's emoji font, which lags Unicode by a year
or more. COLR version 0 is the one colour format all four text systems draw.

Needs `pip install fonttools`. Keep NEWEST in step with `lang.rs`'s list.
"""
import pathlib
import xml.etree.ElementTree as ET

from fontTools.colorLib.builder import buildCOLR, buildCPAL
from fontTools.fontBuilder import FontBuilder
from fontTools.misc.transform import Identity, Transform
from fontTools.pens.cu2quPen import Cu2QuPen
from fontTools.pens.transformPen import TransformPen
from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.svgLib.path import parse_path
from fontTools.svgLib.path.shapes import PathBuilder

# Emoji 16, 17 and 18, the single code points.
NEWEST = [
    0x1F6D8, 0x1F6D9, 0x1FA89, 0x1FA8A, 0x1FA8B, 0x1FA8C, 0x1FA8D, 0x1FA8E, 0x1FA8F, 0x1FABE,
    0x1FAC6, 0x1FAC8, 0x1FACC, 0x1FACD, 0x1FADC, 0x1FADD, 0x1FADF, 0x1FAE9, 0x1FAEA, 0x1FAEB,
    0x1FAEF, 0x1FAF9, 0x1FAFA,
]

ROOT = pathlib.Path(__file__).resolve().parent.parent / "crates" / "vector-app"
SVG = ROOT / "shared" / "ui" / "twemoji" / "svg"
OUT = ROOT / "assets" / "fonts" / "VectorEmoji.ttf"

# A 36-unit Twemoji square, a little over an em, sitting on the baseline like the system's.
SCALE, LEFT, TOP, ADVANCE = 32, 24, 950, 1200
ASCENT, DESCENT = 950, 250


def numbers(text):
    return [float(n) for n in text.replace(",", " ").split()]


def transform_of(text):
    t = Identity
    for part in filter(None, (p.strip() for p in (text or "").split(")"))):
        name, args = part.split("(")
        name, a = name.strip(), numbers(args)
        if name == "matrix":
            t = t.transform(a)
        elif name == "translate":
            t = t.translate(*a)
        elif name == "scale":
            t = t.scale(*a)
        elif name == "rotate":
            cx, cy = a[1:] if len(a) == 3 else (0, 0)
            t = t.translate(cx, cy).rotate(a[0] * 3.141592653589793 / 180).translate(-cx, -cy)
        else:
            raise ValueError(f"transform {name}")
    return t


def shapes(node, matrix, fill, alpha):
    """(path data, matrix, fill, alpha) for everything `node` paints, back to front."""
    tag = node.tag.split("}")[-1]
    if node.get("stroke") not in (None, "none"):
        raise ValueError("strokes are not converted")
    matrix = matrix.transform(transform_of(node.get("transform")))
    fill = node.get("fill", fill)
    alpha *= float(node.get("opacity", 1)) * float(node.get("fill-opacity", 1))
    if tag in ("svg", "g"):
        for child in node:
            yield from shapes(child, matrix, fill, alpha)
        return
    builder = PathBuilder()
    # Its own transform is already in `matrix`.
    bare = ET.Element(node.tag, {k: v for k, v in node.attrib.items() if k != "transform"})
    if not builder.add_path_from_element(bare):
        raise ValueError(f"element {tag}")
    if fill != "none":
        for d in builder.paths:
            yield d, matrix, fill, alpha


def colour(fill, alpha):
    h = fill.lstrip("#")
    if len(h) == 3:
        h = "".join(c * 2 for c in h)
    return tuple(int(h[i : i + 2], 16) / 255 for i in (0, 2, 4)) + (round(alpha, 3),)


def main():
    empty = TTGlyphPen(None).glyph()
    glyphs, metrics, cmap = {".notdef": empty, "m": empty}, {".notdef": (ADVANCE, 0), "m": (ADVANCE, 0)}, {ord("m"): "m"}
    layers, palette = {}, []
    to_font = Transform(SCALE, 0, 0, -SCALE, LEFT, TOP)
    for cp in NEWEST:
        name = f"u{cp:X}"
        root = ET.parse(SVG / f"{cp:x}.svg").getroot()
        glyphs[name], metrics[name], cmap[cp] = empty, (ADVANCE, 0), name
        layers[name] = []
        for i, (d, matrix, fill, alpha) in enumerate(shapes(root, Identity, "#000000", 1.0)):
            pen = TTGlyphPen(None)
            # The flip to y-up reverses every contour together, so non-zero filling holds.
            parse_path(d, TransformPen(Cu2QuPen(pen, 1.0), to_font.transform(matrix)))
            layer = f"{name}.{i}"
            glyphs[layer] = pen.glyph()
            c = colour(fill, alpha)
            if c not in palette:
                palette.append(c)
            layers[name].append((layer, palette.index(c)))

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
                       "copyright": "Art: Twemoji, CC-BY 4.0, and Vector's own for Emoji 18"})
    fb.setupOS2(sTypoAscender=ASCENT, sTypoDescender=-DESCENT, usWinAscent=ASCENT, usWinDescent=DESCENT)
    fb.setupPost(keepGlyphNames=False)
    fb.font["COLR"] = buildCOLR(layers, version=0)
    fb.font["CPAL"] = buildCPAL([palette])
    fb.font["head"].created = fb.font["head"].modified = 0
    fb.font.recalcTimestamp = False
    fb.save(OUT)
    print(f"{len(NEWEST)} emoji, {len(palette)} colours, {OUT.stat().st_size} bytes")


if __name__ == "__main__":
    main()
