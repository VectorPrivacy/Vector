#!/usr/bin/env python3
"""Builds the embedded maths font and its metrics from Latin Modern Math.

    pip install fonttools brotli
    python3 tools/build-font.py latinmodern-math.otf

Writes font/vector-maths.otf.br (subset, no hints, renamed as the GUST Font License asks)
and font/metrics.bin.br (what layout reads; `src/font.rs` parses it).
"""
import io, os, struct, sys
import brotli
from fontTools.ttLib import TTFont
from fontTools.pens.boundsPen import BoundsPen
from fontTools import subset

RANGES = [(0x20, 0x7e), (0xa0, 0x17f), (0x2c6, 0x2dd), (0x300, 0x338), (0x391, 0x3f6),
          (0x2000, 0x214f), (0x2190, 0x23ff), (0x25a0, 0x27ff), (0x2900, 0x2aff),
          (0x2b00, 0x2b4f), (0x3008, 0x3009), (0x1d400, 0x1d7ff), (0x20d0, 0x20f0)]

CONSTANTS = [
    "ScriptPercentScaleDown", "ScriptScriptPercentScaleDown", "DelimitedSubFormulaMinHeight",
    "DisplayOperatorMinHeight", "AxisHeight", "AccentBaseHeight", "SubscriptShiftDown",
    "SubscriptTopMax", "SubscriptBaselineDropMin", "SuperscriptShiftUp",
    "SuperscriptShiftUpCramped", "SuperscriptBottomMin", "SuperscriptBaselineDropMax",
    "SubSuperscriptGapMin", "SuperscriptBottomMaxWithSubscript", "SpaceAfterScript",
    "UpperLimitGapMin", "UpperLimitBaselineRiseMin", "LowerLimitGapMin",
    "LowerLimitBaselineDropMin", "StackTopShiftUp", "StackTopDisplayStyleShiftUp",
    "StackBottomShiftDown", "StackBottomDisplayStyleShiftDown", "StackGapMin",
    "StackDisplayStyleGapMin", "StretchStackTopShiftUp", "StretchStackBottomShiftDown",
    "StretchStackGapAboveMin", "StretchStackGapBelowMin", "FractionNumeratorShiftUp",
    "FractionNumeratorDisplayStyleShiftUp", "FractionDenominatorShiftDown",
    "FractionDenominatorDisplayStyleShiftDown", "FractionNumeratorGapMin",
    "FractionNumDisplayStyleGapMin", "FractionRuleThickness", "FractionDenominatorGapMin",
    "FractionDenomDisplayStyleGapMin", "OverbarVerticalGap", "OverbarRuleThickness",
    "OverbarExtraAscender", "UnderbarVerticalGap", "UnderbarRuleThickness",
    "UnderbarExtraDescender", "RadicalVerticalGap", "RadicalDisplayStyleVerticalGap",
    "RadicalRuleThickness", "RadicalExtraAscender", "RadicalKernBeforeDegree",
    "RadicalKernAfterDegree", "RadicalDegreeBottomRaisePercent",
]

# What gets set small often enough to earn its own optical variants: digits, italic letters
# and Greek, the common signs and the primes.
SMALL = [*range(0x28, 0x40), *range(0x1d434, 0x1d468), 0x210e, *range(0x1d6fc, 0x1d71c),
         *range(0x391, 0x3aa), 0x2212, 0xb1, 0x2032, 0x221e, 0x2202]

def keep_optical_variants(font):
    cmap = font.getBestCmap()
    wanted = {cmap[c] for c in SMALL if c in cmap}
    for lookup in font["GSUB"].table.LookupList.Lookup:
        for st in lookup.SubTable:
            st = getattr(st, "ExtSubTable", st)
            for attr in ("alternates", "mapping"):
                if hasattr(st, attr):
                    setattr(st, attr, {k: v for k, v in getattr(st, attr).items() if k in wanted})

def main(src):
    here = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "font")
    o = subset.Options()
    o.layout_features = ["ssty"]
    o.hinting = False
    o.desubroutinize = True
    o.glyph_names = False
    o.notdef_outline = True
    o.drop_tables += ["GPOS", "GDEF", "DSIG", "FFTM"]
    font = TTFont(src, recalcTimestamp=False)
    keep_optical_variants(font)
    s = subset.Subsetter(o)
    s.populate(unicodes=[c for a, b in RANGES for c in range(a, b + 1)])
    s.subset(font)
    buf = io.BytesIO()
    font.save(buf)
    font = TTFont(io.BytesIO(buf.getvalue()), recalcTimestamp=False)

    order = font.getGlyphOrder()
    gid = {n: i for i, n in enumerate(order)}
    math = font["MATH"].table
    glyphs = font.getGlyphSet()
    italics = math.MathGlyphInfo.MathItalicsCorrectionInfo
    italic = dict(zip(italics.Coverage.glyphs, (v.Value for v in italics.ItalicsCorrection)))
    attach_t = math.MathGlyphInfo.MathTopAccentAttachment
    attach = dict(zip(attach_t.TopAccentCoverage.glyphs, (v.Value for v in attach_t.TopAccentAttachment)))

    out = bytearray(b"VMF1")
    for name in CONSTANTS:
        v = getattr(math.MathConstants, name)
        out += struct.pack("<h", v if isinstance(v, int) else v.Value)

    out += struct.pack("<H", len(order))
    for name in order:
        pen = BoundsPen(glyphs)
        glyphs[name].draw(pen)
        x0, y0, x1, y1 = (round(v) for v in (pen.bounds or (0, 0, 0, 0)))
        adv = font["hmtx"][name][0]
        out += struct.pack("<HhhhhhH", adv, x0, y0, x1, y1, italic.get(name, 0), attach.get(name, 0xffff) & 0xffff)

    cmap = sorted(font.getBestCmap().items())
    out += struct.pack("<H", len(cmap))
    for cp, name in cmap:
        out += struct.pack("<IH", cp, gid[name])

    # ssty: the optical variants TeX would take from its 7pt and 5pt fonts.
    ssty = {}
    if "GSUB" in font:
        gsub = font["GSUB"].table
        lookups = set()
        for fr in gsub.FeatureList.FeatureRecord:
            if fr.FeatureTag == "ssty":
                lookups.update(fr.Feature.LookupListIndex)
        for i in sorted(lookups):
            for st in gsub.LookupList.Lookup[i].SubTable:
                st = getattr(st, "ExtSubTable", st)
                if hasattr(st, "alternates"):
                    for k, v in st.alternates.items():
                        ssty.setdefault(k, (v[0], v[-1]))
                elif hasattr(st, "mapping"):
                    for k, v in st.mapping.items():
                        ssty.setdefault(k, (v, v))
    out += struct.pack("<H", len(ssty))
    for k, (a, b) in sorted(ssty.items(), key=lambda kv: gid[kv[0]]):
        out += struct.pack("<HHH", gid[k], gid[a], gid[b])

    mv = math.MathVariants
    out += struct.pack("<H", mv.MinConnectorOverlap)
    for cov, cons in ((mv.VertGlyphCoverage, mv.VertGlyphConstruction),
                      (mv.HorizGlyphCoverage, mv.HorizGlyphConstruction)):
        names = cov.glyphs if cov else []
        out += struct.pack("<H", len(names))
        for name, c in sorted(zip(names, cons), key=lambda p: gid[p[0]]):
            out += struct.pack("<HB", gid[name], len(c.MathGlyphVariantRecord))
            for r in c.MathGlyphVariantRecord:
                out += struct.pack("<HH", gid[r.VariantGlyph], r.AdvanceMeasurement)
            a = c.GlyphAssembly
            parts = a.PartRecords if a else []
            out += struct.pack("<B", len(parts))
            for p in parts:
                out += struct.pack("<HHHHB", gid[p.glyph], p.StartConnectorLength,
                                   p.EndConnectorLength, p.FullAdvance, p.PartFlags & 1)

    for t in ("MATH", "GSUB"):
        if t in font:
            del font[t]
    name = font["name"]
    name.names = []
    for nid, text in ((0, "Modified subset of Latin Modern Math 1.959, Copyright 2012-2014 B. Jackowski, "
                          "P. Strzelczyk and P. Pianowski (on behalf of TeX users groups). GUST Font License."),
                      (1, "Vector Maths"), (2, "Regular"), (3, "Vector Maths 1.959"),
                      (4, "Vector Maths"), (6, "VectorMaths-Regular")):
        name.setName(text, nid, 3, 1, 0x409)
        name.setName(text, nid, 1, 0, 0)
    cff = font["CFF "].cff
    cff.fontNames = ["VectorMaths-Regular"]
    top = cff.topDictIndex[0]
    top.FullName, top.FamilyName = "Vector Maths", "Vector Maths"
    buf = io.BytesIO()
    font.save(buf)

    for file, data in (("vector-maths.otf.br", buf.getvalue()), ("metrics.bin.br", bytes(out))):
        packed = brotli.compress(data, quality=11, lgwin=22)
        with open(os.path.join(here, file), "wb") as f:
            f.write(struct.pack("<I", len(data)) + packed)
        print(f"{file}: {len(data)} -> {len(packed)} bytes, {len(order)} glyphs")

if __name__ == "__main__":
    main(sys.argv[1])
