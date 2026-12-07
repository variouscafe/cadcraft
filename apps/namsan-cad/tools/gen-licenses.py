#!/usr/bin/env python3
"""Builds assets/licenses.txt, the text of the in-app "Open-source licenses" screen, the way
cargo-about does: the licence texts found in each shipped crate are grouped (same text, copyright
lines removed), each group lists the crates that use it with their own copyright lines, and the
text follows once.

Usage: tools/gen-licenses.sh. Input: argv[1] repo root, argv[2] NanumGothic OFL.txt, argv[3]
`cargo tree` output (name vVERSION|licence), argv[4] `cargo metadata` JSON, argv[5] output.
"""
import hashlib
import json
import re
import sys
from collections import OrderedDict
from pathlib import Path

root, ofl, tree, meta, out = (Path(a) for a in sys.argv[1:6])

want = {}
for line in tree.read_text(encoding="utf-8").splitlines():
    m = re.match(r"([^ ]+) v([^ |]+)[^|]*\|(.*)", line)
    if m and m.group(1) != "namsan-cad":
        want[(m.group(1), m.group(2))] = m.group(3).strip()
packages = {(p["name"], p["version"]): p for p in json.loads(meta.read_text(encoding="utf-8"))["packages"]}

LICENSE_FILE = re.compile(r"^(licen[cs]e|copying|unlicense)", re.I)
NOTICE_FILE = re.compile(r"^notice", re.I)
COPYRIGHT = re.compile(r"^\s*(copyright\b|\(c\)|©)", re.I)


def find_files(d):
    """Licence and notice files of the crate: in its folder, else in the workspace root above it."""
    for _ in range(4):
        fs = sorted(f for f in d.iterdir() if f.is_file())
        lic = [f for f in fs if LICENSE_FILE.match(f.name)]
        if lic:
            return lic, [f for f in fs if NOTICE_FILE.match(f.name)]
        if (d / "Cargo.lock").exists():
            break
        d = d.parent
    return [], []


def norm(text):
    body = "\n".join(l for l in text.splitlines() if not COPYRIGHT.match(l))
    return re.sub(r"\s+", " ", body).strip().lower()


def title(text):
    t = text.lower()
    for needle, name in [
        ("mozilla public license", "Mozilla Public License 2.0"), ("apache license", "Apache License 2.0"),
        ("permission is hereby granted, free of charge", "MIT License"), ("open font license", "SIL Open Font License 1.1"),
        ("ubuntu font licence", "Ubuntu Font Licence 1.0"), ("zlib", "zlib License"), ("this is free and unencumbered", "The Unlicense"),
        ("permission to use, copy, modify, and/or distribute", "ISC License"), ("permission to use, copy, modify, and distribute", "ISC-style License"),
        ("unicode", "Unicode License"), ("neither the name", "BSD 3-Clause License"), ("redistribution and use in source and binary forms", "BSD-style License"),
        ("independent jpeg group", "IJG License"), ("boost software license", "Boost Software License 1.0"),
    ]:
        if needle in t:
            return name
    return "License"


groups = OrderedDict()   # key -> {"title", "text", "users": [(label, repo, [copyright lines])]}
notices = OrderedDict()  # text -> labels of the crates shipping it
no_file = []


def add(label, repo, files, authors):
    for f in files:
        text = f.read_text(encoding="utf-8", errors="replace").strip().replace("\r\n", "\n")
        key = hashlib.sha1(norm(text).encode()).hexdigest()
        lines = []
        for l in text.splitlines():
            if COPYRIGHT.match(l):
                l = l.strip()
                if l not in lines:
                    lines.append(l)
        g = groups.setdefault(key, {"title": title(text), "text": "\n".join(l for l in text.splitlines() if not COPYRIGHT.match(l)).strip(), "users": OrderedDict()})
        u = g["users"].setdefault(label, [repo, []])
        for l in lines[:6]:
            if l not in u[1]:
                u[1].append(l)


for (name, version), lic in sorted(want.items(), key=lambda kv: (kv[0][0].lower(), kv[0][1])):
    p = packages.get((name, version))
    if not p:
        no_file.append((name, version, lic, "package metadata not found"))
        continue
    files, notes = find_files(Path(p["manifest_path"]).parent)
    label = f"{name} {version}"
    if not files:
        no_file.append((name, version, lic, ", ".join(p.get("authors") or [])))
        continue
    add(label, p.get("repository") or "", files, p.get("authors") or [])
    for n in notes:
        notices.setdefault(n.read_text(encoding="utf-8", errors="replace").strip(), []).append(label)

# CADCraft itself (the workspace root's notice and licences), and the fonts egui embeds.
add("CADCraft (cadcraft-*, craft-*, vectorcraft-* and namsan-cad)", "https://github.com/storytold/cadcraft", [root / "LICENSE-MIT", root / "LICENSE-APACHE"], [])
egui_fonts = Path(packages[("epaint_default_fonts", "0.37.0")]["manifest_path"]).parent / "fonts"
font_files = [("Hack (egui default font)", egui_fonts / "Hack-Regular.txt"), ("Noto Emoji (egui default font)", egui_fonts / "OFL.txt"),
              ("Ubuntu-Light (egui default font)", egui_fonts / "UFL.txt"), ("emoji-icon-font (egui default font)", egui_fonts / "emoji-icon-font-mit-license.txt"),
              ("NanumGothic (embedded Korean font, subset)", ofl)]
for label, f in font_files:
    add(label, "", [f], [])


def read(p):
    text = Path(p).read_text(encoding="utf-8").strip()
    return re.sub(r"(?m)^[-=_*]{20,}\s*$", "-" * 24, text)


parts = ["""NAMSAN CAD - OPEN-SOURCE NOTICES

Namsan CAD is built on CADCraft (MIT OR Apache-2.0) and on the open-source libraries and fonts
listed here. Thank you to all of their authors. This app collects no data and has no analytics.

Layout: 1. the CADCraft notice, 2. the libraries with their licences, 3. each licence text once with
the libraries that use it and their copyright lines, 4. notices that libraries ship.
"""]
parts.append("== 1. CADCraft notice ==\n\n" + read(root / "NOTICE") + "\n")
parts.append(f"== 2. Rust libraries ({len(want)}) ==\n\nEach library is used under the licence shown (where it offers a choice, under any one of\nthem). The text of each licence is in part 3.\n")
parts.append("\n".join(f"{n} {v} - {lic}" for (n, v), lic in sorted(want.items(), key=lambda kv: (kv[0][0].lower(), kv[0][1]))) + "\n")
parts.append("""Libraries under the Mozilla Public License 2.0 (file-level copyleft; they are used unmodified
and as separate libraries): acadrust 0.6.9, source at
https://github.com/storytold/acadrust/tree/468b9d8e317755209020d5d3f2f1c8a76210c47f ; option-ext 0.2.0,
source at https://github.com/soc/option-ext . self_cell 1.3.0 is used under Apache-2.0 (it offers
Apache-2.0 OR GPL-2.0-only).
""")
parts.append("== 3. Licence texts ==\n")
n = 0
for g in sorted(groups.values(), key=lambda g: (-len(g["users"]), g["title"])):
    n += 1
    block = [f"---- {n}. {g['title']} ----", f"Used by ({len(g['users'])}):"]
    for label, (repo, lines) in g["users"].items():
        block.append(f"  {label}" + (f"  <{repo}>" if repo else ""))
        block.extend(f"      {l}" for l in lines)
    block += ["", g["text"], ""]
    parts.append("\n".join(block))
if no_file:
    parts.append("== Libraries without a licence file in their package ==\n\nLicensed as shown in part 2 (the standard text is in part 3); copyright holders from the package metadata.\n")
    parts.append("\n".join(f"{nm} {v} - {lic} - {au}" for nm, v, lic, au in no_file) + "\n")
root_notice = read(root / "NOTICE")
shown = [(labels, t) for t, labels in notices.items() if t != root_notice]
parts.append(f"== 4. Notices shipped with libraries ({len(shown)}) ==\n\n(CADCraft's own NOTICE, shipped by its crates, is part 1.)\n")
parts.append("\n\n".join(f"-- {', '.join(labels)} --\n{t}" for labels, t in shown) + "\n")
dwg = root / "licenses" / "dwg" / "acadrust-THIRD_PARTY_NOTICES.md"
if dwg.exists():
    parts.append("== acadrust third-party notices ==\n\n" + dwg.read_text(encoding="utf-8").strip() + "\n")
text = "\n".join(parts) + "\n"
out.parent.mkdir(parents=True, exist_ok=True)
out.write_text(text, encoding="utf-8")
print(f"{out}: {len(text)} bytes, {len(want)} libraries, {len(groups)} licence texts, {len(no_file)} without a file")
