#!/usr/bin/env python3
"""Writes licences/licences.json, the credits the Open Source Licences window shows: every crate a
macOS release links (both architectures), plus the hand-listed components in licences/extra.json.

Run it after a dependency change:   scripts/licences.py
Only compare, for a release check:  scripts/licences.py --check

It needs every crate's source on disk (a build or `cargo fetch` leaves it there), and stops on a
crate whose licence it can't tell.
"""
import json
import os
import re
import subprocess
import sys

HERE = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
OUT = os.path.join(HERE, "licences", "licences.json")
TARGETS = ["aarch64-apple-darwin", "x86_64-apple-darwin"]
# As .github/workflows/desktop.yaml builds the macOS releases.
FEATURES = ["--no-default-features", "--features", "whisper,video-static,tor,i2p"]
CARGO = os.environ.get("CARGO", "cargo")

# Of an "A OR B" licence, the first of these: the shortest text that carries its authors' notice.
PREFER = ["MIT", "ISC", "BSD-2-Clause", "BSD-3-Clause", "Zlib", "Apache-2.0", "MPL-2.0", "BSL-1.0", "CC0-1.0", "Unlicense", "0BSD"]
# Crates shown under the name of the project they carry, and listed first.
MAIN = {
    "gpui": ("GPUI (Zed Industries)", "https://github.com/zed-industries/zed"),
    "vector-rav1d": ("rav1d", "https://github.com/memorysafety/rav1d"),
    "nostr-sdk": ("nostr-sdk", None),
    "iroh": ("iroh", None),
    "arti-client": ("Arti (The Tor Project)", None),
    "symphonia": ("Symphonia", None),
    "openh264-sys2": ("OpenH264", None),
    "mozjpeg-sys": ("MozJPEG", None),
    "secp256k1-sys": ("libsecp256k1", None),
}
FIRST = ["GPUI (Zed Industries)", "FFmpeg"]
RENAME = {"vector-jpeg": "jpeg-decoder"}
# Patched MPL crates: the source this build uses is Vector's copy.
SOURCES = {"fxtranslate": "https://github.com/VectorPrivacy/Vector/tree/master/crates/vector-translate/vendor/fxtranslate"}

KINDS = [
    ("Apache-2.0", r"Apache License"),
    ("MPL-2.0", r"Mozilla Public License"),
    ("MIT", r"Permission is hereby granted, free of charge, to any person obtaining"),
    ("ISC", r"Permission to use, copy, modify,? and(/or)? distribute this software for any purpose with or without fee"),
    ("Zlib", r"This software is provided ['\"`]as-is['\"`]"),
    ("BSL-1.0", r"Boost Software License"),
    ("CC0-1.0", r"CC0 1\.0|Creative Commons Legal Code"),
    ("Unlicense", r"free and unencumbered software"),
    ("BSD-3-Clause", r"Neither the name|names of (its|the) contributors|may not be used to endorse"),
    ("BSD-2-Clause", r"Redistributions of source code must retain"),
]
FILES = re.compile(r"^(licen[cs]e|copying|copyright|notice|unlicen[cs]e|patents)", re.I)
# Sources a -sys crate carries but doesn't link.
UNLINKED = re.compile(r"/(tests?|testdata|benches|examples?|docs?|doc|bazel|bindings|sqlcipher|kleidiai)(/|$)", re.I)


def cargo(*args):
    return subprocess.run([CARGO, *args], cwd=HERE, check=True, stdout=subprocess.PIPE, universal_newlines=True).stdout


def read(path):
    with open(path, encoding="utf-8", errors="replace") as f:
        text = f.read().replace("\r\n", "\n").replace("\f", "\n").replace("\t", "    ")
    return re.sub(r"\n{3,}", "\n\n", "\n".join(line.rstrip() for line in text.split("\n"))).strip("\n")


def kind(text):
    flat = " ".join(text.split())
    return next((k for k, pat in KINDS if re.search(pat, flat)), None)


def alternatives(expr):
    return [p.strip(" ()") for p in re.split(r"\s+OR\s+|/", expr)]


def licence_files(crate_dir, nested):
    found = []
    for root, dirs, names in os.walk(crate_dir):
        here = root[len(crate_dir):]
        if UNLINKED.search(here + "/") or os.sep + ".git" in here:
            dirs[:] = []
            continue
        dirs.sort()
        found += [os.path.join(root, n) for n in sorted(names) if FILES.match(n) and not n.endswith((".rs", ".svg", ".py"))]
        if not nested:
            # REUSE keeps the texts in a folder named for them.
            dirs[:] = [d for d in dirs if FILES.match(d)]
    return found


def template(spdx):
    path = os.path.join(HERE, "licences", "texts", spdx + ".txt")
    return read(path) if os.path.exists(path) else None


def texts_of(pkg):
    """The texts to show for a crate, and the credit line a text without one needs."""
    expr = pkg["license"] or ""
    where = os.path.dirname(pkg["manifest_path"])
    # A crate that compiles C or C++ carries its licences in the folders below.
    compiles = any(d["kind"] == "build" and d["name"] in ("cc", "cmake") for d in pkg["dependencies"])
    files = licence_files(where, bool(pkg["links"]) or compiles)
    if pkg["license_file"]:
        own = os.path.normpath(os.path.join(where, pkg["license_file"]))
        files += [own] if own not in files else []
    texts = [(os.path.relpath(f, where), read(f)) for f in files if os.path.isfile(f)]
    top = [(f, t) for f, t in texts if os.sep not in f or FILES.match(f)]
    below = [t for f, t in texts if (f, t) not in top]
    notices = [t for f, t in top if f.upper().startswith("NOTICE")]
    who = ", ".join(re.sub(r"\s*<[^>]*>", "", a) for a in pkg["authors"])
    credit = "Copyright (c) " + (who or "the {} authors".format(pkg["name"]))
    if not expr:
        if not top:
            sys.exit("{} {} names no licence and carries no text".format(pkg["name"], pkg["version"]))
        return [t for _, t in top] + below, None
    if " AND " in expr:
        if not top:
            sys.exit("{}: no text for {}".format(pkg["name"], expr))
        return [t for _, t in top] + below, None
    options = [o for o in PREFER if o in alternatives(expr)] or alternatives(expr)
    for o in options:
        hit = [t for _, t in top if kind(t) == o]
        if hit:
            return hit + [n for n in notices if n not in hit] + below, None
    if top and len(alternatives(expr)) == 1:
        return [t for _, t in top] + below, None
    for o in options:
        text = template(o)
        if text:
            return [text] + notices + below, credit
    sys.exit("{} {}: add licences/texts/{}.txt".format(pkg["name"], pkg["version"], options[0]))


def collect():
    shipped = set()
    for target in TARGETS:
        for line in cargo("tree", "--locked", "-e", "normal", "--target", target, *FEATURES, "--prefix", "none", "-f", "{p}").splitlines():
            if line.strip():
                name, version = line.split()[:2]
                shipped.add((name, version[1:]))
    packages = {}
    for target in TARGETS:
        meta = json.loads(cargo("metadata", "--locked", "--format-version", "1", "--filter-platform", target, *FEATURES))
        packages.update({(p["name"], p["version"]): p for p in meta["packages"]})
    by_name = {}
    for (name, _), p in sorted(packages.items()):
        by_name[name] = p
    repo = os.path.normpath(os.path.join(HERE, "..", ".."))

    texts, index, items = [], {}, {}

    def text_id(text):
        key = " ".join(text.split())
        if key not in index:
            index[key] = len(texts)
            texts.append(text)
        return index[key]

    def own(p):
        return p["source"] is None and p["manifest_path"].startswith(repo) and "/vend" not in p["manifest_path"][len(repo):]

    for key in sorted(shipped):
        pkg = packages[key]
        if own(pkg):
            continue
        name, version = key
        found, credit = texts_of(pkg)
        main = MAIN.get(name)
        item = {
            "crate": name,
            "name": main[0] if main else RENAME.get(name, name),
            "version": version,
            "licence": re.sub(r"\s*/\s*", " OR ", pkg["license"] or "") or "See text",
            "url": (main and main[1]) or SOURCES.get(name) or pkg["repository"] or pkg["homepage"] or "https://crates.io/crates/" + name,
            "credit": credit,
            "texts": list(dict.fromkeys(text_id(t) for t in found)),
            "main": bool(main),
        }
        # Versions of one crate under one licence are one entry.
        same = items.get((name, item["licence"], tuple(item["texts"])))
        if same:
            same["version"] += ", " + version
        else:
            items[(name, item["licence"], tuple(item["texts"]))] = item

    with open(os.path.join(repo, "scripts", "build-ffmpeg.sh")) as f:
        ffmpeg = re.search(r'^FFMPEG_VERSION="(.+)"', f.read(), re.M).group(1)
    with open(os.path.join(HERE, "licences", "extra.json"), encoding="utf-8") as f:
        extra = json.loads(f.read().replace("{ffmpeg}", ffmpeg))

    def extra_text(ref):
        if ref.startswith("crate:"):
            name, rest = ref[6:].split("/", 1)
            return read(os.path.join(os.path.dirname(by_name[name]["manifest_path"]), rest))
        if ref.startswith("texts/"):
            ref = "licences/" + ref
        return read(os.path.join(HERE, ref))

    for e in extra:
        items[e["name"]] = dict(e, texts=[text_id(extra_text(r)) for r in e["texts"]])

    out = []
    for i in sorted(items.values(), key=lambda i: (not i.get("main"), i["name"] not in FIRST, i["name"].lower(), i.get("version", ""))):
        out.append({k: v for k, v in i.items() if v})
    return json.dumps({"items": out, "texts": texts}, ensure_ascii=False, indent=1) + "\n"


def main():
    made = collect()
    if "--check" in sys.argv[1:]:
        with open(OUT, encoding="utf-8") as f:
            if f.read() != made:
                sys.exit("licences/licences.json is out of date: run scripts/licences.py")
        return
    with open(OUT, "w", encoding="utf-8") as f:
        f.write(made)
    data = json.loads(made)
    print("{} components, {} licence texts".format(len(data["items"]), len(data["texts"])))


main()
