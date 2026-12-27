#!/usr/bin/env python3
"""Adds the Latin letters Rubik 2.300 lacks (Vietnamese, Azeri, Hausa, Yoruba,
Pinyin, ...) to the
bundled instances, so no word is drawn from two fonts. Built from Rubik's own letters and marks.

    pip install fonttools skia-pathops
    python3 scripts/rubik_extend.py assets/fonts

Run it on freshly cut instances; letters a font already has are left alone.
"""

import copy
import math
import sys
import unicodedata
from pathlib import Path

import pathops
from fontTools.pens.cu2quPen import Cu2QuPen
from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.ttLib import TTFont
from fontTools.ttLib.tables._g_l_y_f import Glyph, GlyphComponent, GlyphCoordinates

HOOK, HORN, DOT_BELOW = 0x0309, 0x031B, 0x0323
ABOVE = {
    0x0300: "grave", 0x0301: "acute", 0x0302: "circumflex", 0x0303: "tilde", 0x0304: "macron",
    0x0306: "breve", 0x0307: "dotaccent", 0x0308: "dieresis", 0x030C: "caron", HOOK: "uni0309",
}
RANGES = [(0x00C0, 0x0250), (0x1E00, 0x1F00)]


def rectangle(x0, y0, x1, y1):
    path = pathops.Path()
    path.moveTo(x0, y0)
    path.lineTo(x0, y1)
    path.lineTo(x1, y1)
    path.lineTo(x1, y0)
    path.close()
    return path


class Face:
    def __init__(self, path, family):
        self.font = TTFont(path)
        self.glyf = self.font["glyf"]
        self.hmtx = self.font["hmtx"]
        self.cmap = self.font.getBestCmap()
        self.family = family
        self.slant = math.tan(math.radians(-self.font["post"].italicAngle))
        self.stem = self.box("l")[2] - self.box("l")[0] if not self.slant else family.upright_stem(path)
        self.added = {}

    def name(self, ch):
        return self.cmap[ord(ch)]

    def bounds(self, glyph):
        g = self.glyf[glyph]
        g.recalcBounds(self.glyf)
        return (g.xMin, g.yMin, g.xMax, g.yMax)

    def box(self, ch):
        return self.bounds(self.name(ch))

    def upright_box(self, glyph, dx=0, dy=0):
        """Bounds with the italic slant taken out, so marks are placed as on the upright."""
        g = self.glyf[glyph]
        coords, _, _ = g.getCoordinates(self.glyf)
        xs = [x - self.slant * y for x, y in coords]
        ys = [y for _, y in coords]
        return (min(xs) + dx - self.slant * dy, min(ys) + dy, max(xs) + dx - self.slant * dy, max(ys) + dy)

    def parts(self, glyph):
        g = self.glyf[glyph]
        if not g.isComposite():
            return [(glyph, 0, 0, 1.0)]
        return [(c.glyphName, c.x, c.y, c.transform[0][0] if hasattr(c, "transform") else 1.0) for c in g.components]

    def add(self, name, glyph, advance, cp=None, gdef=1):
        order = self.font.getGlyphOrder()
        if name not in order:
            order.append(name)
            self.font.setGlyphOrder(order)
            self.glyf.glyphOrder = order
        self.glyf.glyphs[name] = glyph
        glyph.recalcBounds(self.glyf)
        self.hmtx[name] = (advance, getattr(glyph, "xMin", 0))
        if cp is not None:
            for table in self.font["cmap"].tables:
                if table.isUnicode():
                    table.cmap[cp] = name
            self.cmap[cp] = name
        if "GDEF" in self.font and self.font["GDEF"].table.GlyphClassDef:
            self.font["GDEF"].table.GlyphClassDef.classDefs[name] = gdef

    def composite(self, name, parts, advance, cp, gdef=1):
        g = Glyph()
        g.numberOfContours = -1
        g.components = []
        for i, (glyph, dx, dy, scale) in enumerate(parts):
            c = GlyphComponent()
            c.glyphName, c.x, c.y = glyph, round(dx), round(dy)
            c.flags = 0x0004 | (0x0400 if i == 0 else 0)  # round to grid; contours may overlap
            if scale != 1.0:
                c.transform = [[scale, 0], [0, scale]]
            g.components.append(c)
        self.add(name, g, round(advance), cp, gdef)

    def placed(self, glyph, scale, cx, y0):
        """A part for `glyph` scaled, centred on upright x `cx`, its bottom at `y0`."""
        x_min, y_min, x_max, _ = self.upright_box(glyph)
        dy = y0 - y_min * scale
        dx = cx - (x_min + x_max) / 2 * scale + self.slant * dy
        return (glyph, dx, dy, scale)

    def part_box(self, part):
        glyph, dx, dy, scale = part
        coords, _, _ = self.glyf[glyph].getCoordinates(self.glyf)
        xs = [x * scale + dx - self.slant * (y * scale + dy) for x, y in coords]
        ys = [y * scale + dy for _, y in coords]
        return (min(xs), min(ys), max(xs), max(ys))

    # ---- drawn marks ----

    def draw_hook(self):
        """The hook above: the head of a question mark, drawn at the face's own stem weight."""
        # Heavy faces need a lighter stroke and a wider bowl, or the hook closes into a blob.
        width = min(self.stem * 0.80, 40 + self.stem * 0.30)
        w, h = 60 + self.stem * 0.70, 96 + self.stem * 0.34
        x, y = 0, 598 + width / 2
        path = pathops.Path()
        path.moveTo(x, y + h * 0.92)
        path.cubicTo(x + w * 0.16, y + h * 1.14, x + w, y + h * 1.16, x + w, y + h * 0.76)
        path.cubicTo(x + w, y + h * 0.46, x + w * 0.42, y + h * 0.46, x + w * 0.42, y)
        path.stroke(width, pathops.LineCap.ROUND_CAP, pathops.LineJoin.ROUND_JOIN, 4)
        path.convertConicsToQuads()
        path.simplify(clockwise=True)
        pen = TTGlyphPen(None)
        path.draw(Cu2QuPen(pen, 1.0))
        g = pen.glyph()
        if self.slant:
            g.coordinates = GlyphCoordinates([(a + self.slant * b, b) for a, b in g.coordinates])
        g.coordinates.toInt()
        self.add("uni0309", g, 0, gdef=3)

    def rotated(self, source_coords, glyph, scale=1.0):
        """`glyph`'s outline turned half a turn (a schwa from an e, an open o from a c)."""
        src = self.glyf[glyph]
        coords = [(x * scale, y * scale) for x, y in source_coords]
        xs, ys = [c[0] for c in coords], [c[1] for c in coords]
        sx = min(xs) + max(xs)
        sy = min(ys) + max(ys)
        g = Glyph()
        g.numberOfContours = src.numberOfContours
        g.endPtsOfContours = list(src.endPtsOfContours)
        g.flags = src.flags.copy()
        g.coordinates = GlyphCoordinates([(sx - x, sy - y) for x, y in coords])
        g.coordinates.toInt()
        from fontTools.ttLib.tables import ttProgram

        g.program = ttProgram.Program()
        g.program.fromBytecode(b"")
        return g

    # ---- hooked letters (Hausa, Fula) ----

    def draw_hooked(self, cp, letter):
        """`letter` with an implosive's hook, stroked at the face's stem weight and joined to it."""
        source = self.name(letter)
        x_min, _, x_max, _ = self.upright_box(source)
        width = self.stem * 0.96
        r = width / 2
        base = pathops.Path()
        upright = self.glyf[source]
        saved = GlyphCoordinates(upright.coordinates)
        upright.coordinates = GlyphCoordinates([(x - self.slant * y, y) for x, y in saved])
        upright.draw(base.getPen(), self.glyf)
        upright.coordinates = saved
        hook = pathops.Path()
        cut = None
        if letter in "bkd":
            # An ascender bends over: its straight top is replaced by the curve.
            # The curve takes the stem's own width, or the join steps.
            left, _, right, _ = pathops.op(base, rectangle(-500, 640, 1500, 642), pathops.PathOp.INTERSECTION).bounds
            width, cx = right - left, (left + right) / 2
            r = width / 2
            top = 728 - r
            cut = (cx - r - 30, 575, cx + r + 30, 800)
            hook.moveTo(cx, 560)
            hook.lineTo(cx, top - 70)
            hook.cubicTo(cx, top + 8, cx + 48 + r * 0.3, top + 30, cx + 92 + r * 0.7, top - 16)
        elif letter in "yKY":
            height = 520 if letter == "y" else 700
            cx = x_max - r * 1.15
            hook.moveTo(cx - 8, height - r - 8)
            hook.cubicTo(cx + 22, height + 40, cx + 62 + r * 0.3, height + 66, cx + 100 + r * 0.6, height + 14)
        else:
            top = 700 - r
            hook.moveTo(x_min + r + 4, top)
            hook.lineTo(x_min - 22, top)
            hook.cubicTo(x_min - 70 - r * 0.3, top, x_min - 80 - r * 0.3, top - 40, x_min - 76 - r * 0.3, top - 92)
        hook.stroke(width, pathops.LineCap.ROUND_CAP, pathops.LineJoin.ROUND_JOIN, 4)
        hook.convertConicsToQuads()
        if cut:
            base = pathops.op(base, rectangle(*cut), pathops.PathOp.DIFFERENCE)
        joined = pathops.op(base, hook, pathops.PathOp.UNION, clockwise=True)
        left, _, right, _ = joined.bounds
        advance = self.hmtx[source][0]
        shift = max(0, x_min - left) if letter in "BD" else 0
        pen = TTGlyphPen(None)
        joined.draw(Cu2QuPen(pen, 1.0))
        g = pen.glyph()
        g.coordinates = GlyphCoordinates([(x + shift + self.slant * y, y) for x, y in g.coordinates])
        g.coordinates.toInt()
        self.add(f"uni{cp:04X}", g, round(max(advance + shift, right + shift + 10)), cp)
        self.added[cp] = letter

    # ---- composed letters ----

    def mark_glyph(self, mark, capital):
        name = ABOVE[mark]
        if capital:
            for alt in (f"uni{mark:04X}.case", f"{name}comb.case", f"{name}.case"):
                if alt in self.font.getGlyphOrder():
                    return alt
        return name

    def anchor(self, base):
        """Upright x over which `base` wears its marks, read from Rubik's own accented forms."""
        for mark in (0x0302, 0x0301, 0x030C, 0x0308):
            form = unicodedata.normalize("NFC", base + chr(mark))
            if len(form) == 1 and ord(form) in self.cmap and ord(form) not in self.added:
                parts = self.parts(self.name(form))
                if len(parts) == 2:
                    box = self.part_box(parts[1])
                    nudge = 0.0 if mark != 0x0301 else -(box[2] - box[0]) * 0.16
                    return (box[0] + box[2]) / 2 + nudge
        box = self.upright_box(self.name(base))
        return (box[0] + box[2]) / 2

    def compose(self, cp):
        decomposed = unicodedata.normalize("NFD", chr(cp))
        base, marks = decomposed[0], [ord(m) for m in decomposed[1:]]
        if not marks or ord(base) not in self.cmap or not base.isalpha():
            return False
        if any(m not in ABOVE and m not in (HORN, DOT_BELOW) for m in marks):
            return False
        above = [m for m in marks if m in ABOVE]
        capital = base.isupper()
        tall = capital or base in "bdfhklt"
        stem_base = "ı" if base == "i" and above else "ȷ" if base == "j" and above else base
        if ord(stem_base) not in self.cmap:
            return False
        parts = None
        done = 0
        if above:
            form = unicodedata.normalize("NFC", base + chr(above[0]))
            if len(form) == 1 and ord(form) in self.cmap and ord(form) not in self.added:
                parts, done = self.parts(self.name(form)), 1
        if parts is None:
            parts = [(self.name(stem_base), 0, 0, 1.0)]
        advance = self.hmtx[self.name(base)][0]
        base_box = self.upright_box(self.name(stem_base))
        cx = self.anchor(base)
        top = 710 if tall else 530
        previous = None
        for i, mark in enumerate(above):
            if i < done:
                previous = (mark, self.part_box(parts[-1]))
                continue
            glyph = self.mark_glyph(mark, capital)
            if previous is None:
                floor = top + (self.upright_box(self.mark_glyph(0x0301, capital))[1] - (710 if capital else 530))
                part = self.placed(glyph, 1.0, cx, floor)
            else:
                below, box = previous
                w, h = box[2] - box[0], box[3] - box[1]
                if below == 0x0302 and mark in (0x0300, 0x0301, HOOK):
                    # Vietnamese sets the tone beside the circumflex, not on top of it.
                    scale = 0.78 if mark == HOOK else 0.82
                    mb = self.upright_box(glyph)
                    mw = (mb[2] - mb[0]) * scale
                    part = self.placed(glyph, scale, box[2] + mw * 0.22, box[1] + h * 0.55)
                else:
                    scale = 0.82
                    gap = 8 if capital else 22
                    part = self.placed(glyph, scale, (box[0] + box[2]) / 2, box[3] + gap)
            parts.append(part)
            previous = (mark, self.part_box(part))
        if HORN in marks:
            horn = self.name("’")
            hb = self.upright_box(horn)
            scale = 0.9
            hh = (hb[3] - hb[1]) * scale
            hw = (hb[2] - hb[0]) * scale
            right = base_box[2]
            if base in "uU":
                x0 = right - self.stem * 0.72
                y0 = (710 if capital else 520) - hh * 0.56
            else:
                x0 = right - self.stem * 0.80 - (10 if capital else 4)
                y0 = (710 if capital else 530) - hh * 0.72
            parts.append(self.placed(horn, scale, x0 + hw / 2, y0))
            advance = max(advance, round(x0 + hw + 14))
        if DOT_BELOW in marks:
            db = self.upright_box("dotaccent")
            x = cx
            y0 = -70 - (db[3] - db[1])
            low = base_box[1] < -100
            if base in "yY" and low:
                x = base_box[0] + (base_box[2] - base_box[0]) * 0.80
            elif low:
                y0 = base_box[1] - 30 - (db[3] - db[1])
            elif base in "uUaAoO":
                x = (base_box[0] + base_box[2]) / 2
            parts.append(self.placed("dotaccent", 1.0, x, y0))
        self.composite(f"uni{cp:04X}", parts, advance, cp)
        self.added[cp] = base
        return True

    def build(self):
        if HOOK not in self.cmap:
            self.draw_hook()
            for table in self.font["cmap"].tables:
                if table.isUnicode():
                    table.cmap[HOOK] = "uni0309"
            self.cmap[HOOK] = "uni0309"
        # Zero-width combining forms, for text whose base has no composed letter.
        if DOT_BELOW not in self.cmap:
            db = self.upright_box("dotaccent")
            part = self.placed("dotaccent", 1.0, -280, -70 - (db[3] - db[1]))
            self.composite("uni0323", [part], 0, DOT_BELOW, gdef=3)
        if HORN not in self.cmap:
            hb = self.upright_box(self.name("’"))
            part = self.placed(self.name("’"), 0.9, -60, 530 - (hb[3] - hb[1]) * 0.6)
            self.composite("uni031B", [part], 0, HORN, gdef=3)

        for letter, turned, glyph in (("e", "ə", "uni0259"), ("c", "ɔ", "uni0254"), ("C", "Ɔ", "uni0186")):
            if ord(turned) not in self.cmap:
                src = self.name(letter)
                coords, _, _ = self.glyf[src].getCoordinates(self.glyf)
                self.add(glyph, self.rotated(coords, src), self.hmtx[src][0], ord(turned))
                self.added[ord(turned)] = letter
        if ord("Ə") not in self.cmap:
            # A capital schwa is a large one; scaled from a lighter e so its stem stays the face's.
            k = 720 / 540
            coords = self.family.e_at_stem(self.slant, self.stem / k)
            src = self.name("e")
            self.add("uni018F", self.rotated(coords, src, k), round(self.hmtx[src][0] * k), ord("Ə"))
            self.added[ord("Ə")] = "O"

        for hooked, letter in zip("ɓɗƙƴƁƊƘƳ", "bdkyBDKY"):
            if ord(hooked) not in self.cmap:
                self.draw_hooked(ord(hooked), letter)

        for lo, hi in RANGES:
            for cp in range(lo, hi):
                if cp not in self.cmap:
                    self.compose(cp)

        if ord("₫") not in self.cmap:
            d = self.name("đ")
            bar = self.name("−")
            bb = self.upright_box(bar)
            scale = 0.74
            advance = self.hmtx[d][0] * scale
            under = (bar, advance / 2 - (bb[0] + bb[2]) / 2 * 0.62, 70 - bb[1] * 0.62, 0.62)
            self.composite("uni20AB", [(d, self.slant * 190, 190, scale), under], advance, ord("₫"))
        self.anchors()
        self.kern()

    def anchors(self):
        """Combining marks sit on a new letter as on the one it is built on, where its top is bare."""
        if "GPOS" not in self.font:
            return
        bare = {
            self.cmap[cp]: self.name(base)
            for cp, base in self.added.items()
            if not any(ord(m) in ABOVE for m in unicodedata.normalize("NFD", chr(cp))[1:])
        }
        order = {g: i for i, g in enumerate(self.font.getGlyphOrder())}
        for lookup in self.font["GPOS"].table.LookupList.Lookup:
            for sub in lookup.SubTable:
                sub = getattr(sub, "ExtSubTable", sub)
                if sub.LookupType != 4:
                    continue
                records = dict(zip(sub.BaseCoverage.glyphs, sub.BaseArray.BaseRecord))
                records.update({new: copy.deepcopy(records[old]) for new, old in bare.items() if old in records})
                sub.BaseCoverage.glyphs = sorted(records, key=order.__getitem__)
                sub.BaseArray.BaseRecord = [records[g] for g in sub.BaseCoverage.glyphs]
                sub.BaseArray.BaseCount = len(records)

    def kern(self):
        """A new letter kerns as the letter it is built on."""
        if "GPOS" not in self.font:
            return
        twins = {}
        for cp, base in self.added.items():
            twins.setdefault(self.name(base), []).append(self.cmap[cp])
        order = {g: i for i, g in enumerate(self.font.getGlyphOrder())}
        gpos = self.font["GPOS"].table
        kerns = {i for r in gpos.FeatureList.FeatureRecord if r.FeatureTag == "kern" for i in r.Feature.LookupListIndex}
        for index in kerns:
            for sub in gpos.LookupList.Lookup[index].SubTable:
                sub = getattr(sub, "ExtSubTable", sub)
                if sub.LookupType != 2:
                    continue
                if sub.Format == 2:
                    covered = list(sub.Coverage.glyphs)
                    for base, news in twins.items():
                        for classes in (sub.ClassDef1.classDefs, sub.ClassDef2.classDefs):
                            if base in classes:
                                classes.update({n: classes[base] for n in news})
                        if base in covered:
                            covered += news
                    sub.Coverage.glyphs = sorted(set(covered), key=order.__getitem__)
                else:
                    firsts = dict(zip(sub.Coverage.glyphs, sub.PairSet))
                    for pair_set in firsts.values():
                        records = {r.SecondGlyph: r for r in pair_set.PairValueRecord}
                        for base, news in twins.items():
                            if base in records:
                                for n in news:
                                    r = type(records[base])()
                                    r.__dict__.update(records[base].__dict__)
                                    r.SecondGlyph = n
                                    records[n] = r
                        pair_set.PairValueRecord = sorted(records.values(), key=lambda r: order[r.SecondGlyph])
                        pair_set.PairValueCount = len(pair_set.PairValueRecord)
                    for base, news in twins.items():
                        if base in firsts:
                            firsts.update({n: firsts[base] for n in news})
                    sub.Coverage.glyphs = sorted(firsts, key=order.__getitem__)
                    sub.PairSet = [firsts[g] for g in sub.Coverage.glyphs]
                    sub.PairSetCount = len(sub.PairSet)


class Family:
    def __init__(self, folder):
        self.folder = folder
        # Read before any face is rewritten.
        self.es = {}
        for italic, names in ((False, ("Light", "Regular")), (True, ("Italic", "MediumItalic"))):
            pair = []
            for n in names:
                f = TTFont(folder / f"Rubik-{n}.ttf")
                cmap = f.getBestCmap()
                coords, _, _ = f["glyf"][cmap[ord("e")]].getCoordinates(f["glyf"])
                upright = n.replace("Italic", "") or "Regular"
                pair.append((self.stem_of(folder / f"Rubik-{upright}.ttf"), list(coords)))
            self.es[italic] = pair

    def stem_of(self, path):
        f = TTFont(path)
        g = f["glyf"][f.getBestCmap()[ord("l")]]
        g.recalcBounds(f["glyf"])
        return g.xMax - g.xMin

    def upright_stem(self, path):
        weight = path.stem.removeprefix("Rubik-").replace("Italic", "") or "Regular"
        return self.stem_of(self.folder / f"Rubik-{weight}.ttf")

    def e_at_stem(self, slant, stem):
        (s0, a), (s1, b) = self.es[bool(slant)]
        t = (stem - s0) / (s1 - s0)
        return [(ax + (bx - ax) * t, ay + (by - ay) * t) for (ax, ay), (bx, by) in zip(a, b)]


def main():
    folder = Path(sys.argv[1])
    family = Family(folder)
    for path in sorted(folder.glob("Rubik-*.ttf")):
        face = Face(path, family)
        face.build()
        before = path.stat().st_size
        face.font.save(path)
        print(f"{path.name}: +{len(face.added)} letters, +{path.stat().st_size - before} bytes")


if __name__ == "__main__":
    main()
