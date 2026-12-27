#!/usr/bin/env python3
"""Cuts assets/fonts/VectorArabic-*.ttf from Noto Naskh Arabic.

    python3 scripts/arabic_face.py /usr/share/fonts/truetype/noto assets/fonts

GPUI only loads a face that has an `m`, so Rubik's is added. The family is renamed so a system
copy of Noto can't be picked in its place. Naskh's letters are small beside Rubik's Arabic at
the same size; the smaller em brings their height level.
"""

import sys
from pathlib import Path

from fontTools.ttLib import TTFont

FAMILY = "Vector Arabic"


def main():
    source, out = Path(sys.argv[1]), Path(sys.argv[2])
    for weight in ("Regular", "Bold"):
        face = TTFont(source / f"NotoNaskhArabic-{weight}.ttf")
        rubik = TTFont(out / f"Rubik-{weight}.ttf")
        name = rubik.getBestCmap()[ord("m")]
        order = face.getGlyphOrder() + ["m"]
        face.setGlyphOrder(order)
        face["glyf"].glyphOrder = order
        face["glyf"].glyphs["m"] = rubik["glyf"][name]
        face["hmtx"]["m"] = rubik["hmtx"][name]
        for table in face["cmap"].tables:
            if table.isUnicode():
                table.cmap[ord("m")] = "m"
        for record in face["name"].names:
            new = {1: FAMILY, 3: f"VectorArabic-{weight}", 4: f"{FAMILY} {weight}", 6: f"VectorArabic-{weight}", 16: FAMILY}
            if record.nameID in new:
                record.string = new[record.nameID]
        face["head"].unitsPerEm = 893
        face.save(out / f"VectorArabic-{weight}.ttf")


if __name__ == "__main__":
    main()
