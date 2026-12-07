#!/usr/bin/env python3
"""Builds assets/licenses.txt, the text of the in-app "Open-source licenses" screen.

Usage: tools/gen-licenses.sh   (calls `cargo tree` for the Android dependency tree, reads the
repo's NOTICE / LICENSE-* files and the NanumGothic OFL from the craft-fonts checkout).
Input: argv[1] repo root, argv[2] craft-fonts OFL.txt, argv[3] cargo-tree output, argv[4] output.
"""
import re
import sys
from pathlib import Path

root, ofl, tree, out = Path(sys.argv[1]), Path(sys.argv[2]), Path(sys.argv[3]), Path(sys.argv[4])

crates = {}
for line in tree.read_text(encoding="utf-8").splitlines():
    if "|" not in line:
        continue
    pkg, lic = line.split("|", 2)[:2]
    m = re.match(r"([^ ]+) v([^ ]+)", pkg)
    if not m or m.group(1) == "namsan-cad" or m.group(1).startswith("cadcraft-"):
        continue
    crates[(m.group(1), m.group(2))] = lic.strip() or "see the crate"

def read(p, reflow=False):
    text = Path(p).read_text(encoding="utf-8").strip()
    text = re.sub(r"(?m)^[-=_*]{20,}\s*$", "-" * 24, text)
    if not reflow:
        return text
    # Prose hard-wrapped at 80 columns: join the lines of each paragraph (the app wraps to the screen).
    out = []
    for line in text.split("\n"):
        if out and out[-1] and line.strip() and not line.startswith((" ", "\t")) and not re.match(r"^(\d+\)|\(\w\)|[-*] )", line) and out[-1] != "-" * 24 and line != "-" * 24 and not (out[-1].isupper() and len(out[-1]) < 40):
            out[-1] += " " + line.strip()
        else:
            out.append(line)
    return "\n".join(out)

parts = []
parts.append("""NAMSAN CAD - OPEN-SOURCE NOTICES

Namsan CAD is built on CADCraft (MIT OR Apache-2.0) and on the open-source libraries and fonts
listed here. Thank you to all of their authors. This app collects no data and has no analytics.
""")
parts.append("== Fonts ==\n")
parts.append("""NanumGothic - Copyright (c) 2010, NAVER Corporation (https://www.nhncorp.com), with Reserved
Font Name Nanum. A subset of the Regular face is embedded. SIL Open Font License 1.1:

""" + read(ofl, reflow=True) + """

Also embedded through egui: Hack (MIT, Bitstream Vera licence), Ubuntu-Light (Ubuntu Font
Licence 1.0), Noto Emoji (SIL OFL 1.1) and emoji-icon-font (MIT, John Slegers).
""")
parts.append(f"== Rust libraries ({len(crates)}) ==\n")
parts.append("Each library is used under the licence shown (where it offers a choice, under any one of\nthem). The licence texts of the common ones follow at the end.\n")
by_name = sorted(crates.items(), key=lambda kv: (kv[0][0].lower(), kv[0][1]))
parts.append("\n".join(f"{n} {v} - {lic}" for (n, v), lic in by_name) + "\n")
parts.append("== CADCraft notice (NOTICE) ==\n")
parts.append(read(root / "NOTICE") + "\n")
parts.append("== MIT License (CADCraft, LICENSE-MIT) ==\n")
parts.append(read(root / "LICENSE-MIT", reflow=True) + "\n")
parts.append("== Apache License 2.0 (CADCraft, LICENSE-APACHE) ==\n")
parts.append(read(root / "LICENSE-APACHE") + "\n")
text = "\n".join(parts) + "\n"
out.parent.mkdir(parents=True, exist_ok=True)
out.write_text(text, encoding="utf-8")
print(f"{out}: {len(text)} bytes, {len(crates)} libraries")
