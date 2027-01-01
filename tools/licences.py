#!/usr/bin/env python3
"""Writes docs/licences/third-party.txt: the notices of the open-source
libraries inside the game, which Settings shows under Licences.

    python tools/licences.py          # write it, after a change of Cargo.lock
    python tools/licences.py --check  # fail if it is out of date (CI)

Only libraries that ship are listed: those the Android app, the iOS app and
the web version link, without build tools. Where a library offers a choice of
licences, the first of CHOICE is taken.
"""

import collections
import json
import os
import re
import subprocess
import sys
import unicodedata

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = os.path.join(ROOT, "docs", "licences", "third-party.txt")
SHIPPED = [
    ("emberbound", "wasm32-unknown-unknown"),
    ("emberbound", "aarch64-apple-ios"),
    ("emberbound_android", "aarch64-linux-android"),
]
CHOICE = ["MIT", "MIT-0", "0BSD", "ISC", "Zlib", "BSD-2-Clause", "BSD-3-Clause", "Unlicense", "CC0-1.0",
          "Unicode-3.0", "Apache-2.0", "Apache-2.0 WITH LLVM-exception"]
LICENCE_FILE = re.compile(r"(?i)^(licen[cs]e|copying|copyright|notice|unlicense)")
# Notices beside the licence itself, of code a library took from elsewhere.
EXTRA_FILE = re.compile(r"(?i)(notice|third|libm|unicode|copyright)")

UNSHIPPED = {"tests", "test", "examples", "benches", "benchmarks", "fuzz", "docs", "ci", "target"}

# Of a picture in the package that the game does not hold.
LOGOS = {("petgraph", "assets/images/LICENSE.md")}

INTRO = """Alazar: Dragon of Embers
Copyright (c) 2026 Berat Dalsuna. All rights reserved.

The game is built with the open-source software below. Thank you to everyone who made it. Each part keeps its own \
licence, and these are their notices.

"""
# What the Rust packages do not name.
BESIDE = """The Rust standard library is also part of the game, under the MIT licence:
Copyright (c) The Rust Project Contributors.

The Android app also holds the AndroidX libraries (Copyright The Android Open Source Project) and the Kotlin standard \
library and coroutines (Copyright JetBrains s.r.o. and Kotlin contributors), under the Apache License 2.0, which is \
printed below. Google's Play Games library in it (Copyright Google LLC) is under the Android Software Development Kit \
License Agreement (https://developer.android.com/studio/terms).

"""

# For a library that names this licence but holds no copy of it.
ZLIB = """This software is provided 'as-is', without any express or implied warranty. In no event will the authors be \
held liable for any damages arising from the use of this software.

Permission is granted to anyone to use this software for any purpose, including commercial applications, and to alter \
it and redistribute it freely, subject to the following restrictions:

1. The origin of this software must not be misrepresented; you must not claim that you wrote the original software. If \
you use this software in a product, an acknowledgment in the product documentation would be appreciated but is not \
required.
2. Altered source versions must be plainly marked as such, and must not be misrepresented as being the original software.
3. This notice may not be removed or altered from any source distribution."""


def run(*command):
    done = subprocess.run(command, cwd=ROOT, stdout=subprocess.PIPE, encoding="utf-8")
    if done.returncode:
        sys.exit("failed: " + " ".join(command))
    return done.stdout


def shipped():
    """(name, version) of every library that ships."""
    found = set()
    for package, target in SHIPPED:
        tree = run("cargo", "tree", "--locked", "-p", package, "--target", target, "-e", "normal",
                   "--prefix", "none", "-f", "{p}")
        for line in tree.splitlines():
            if line.strip() and "(proc-macro)" not in line:
                name, version = line.split()[:2]
                found.add((name, version[1:]))
    return found


def plain(text):
    """`text` in characters the pixel font draws."""
    for ours, theirs in {"(c)": "©", "'": "‘’`´", '"': "“”", "-": "–—‐", "*": "•", "l": "ł", "o": "ø"}.items():
        for char in theirs:
            text = text.replace(char, ours)
    text = unicodedata.normalize("NFKD", text)
    return "".join(char for char in text if char == "\n" or " " <= char <= "~")


def licence_files(folder):
    """The licence files of a package, those of code bundled in its folders
    too: path in the package -> text. What only its tests use does not ship."""
    files = {}
    for at, folders, names in os.walk(folder):
        folders[:] = sorted(name for name in folders if name not in UNSHIPPED and not name.startswith("."))
        for name in sorted(names):
            if LICENCE_FILE.match(name) and not name.endswith((".rs", ".py")):
                path = os.path.join(at, name)
                with open(path, encoding="utf-8", errors="replace") as text:
                    files[os.path.relpath(path, folder).replace(os.sep, "/")] = tidy(text.read())
    return files


def tidy(text):
    """Paragraphs on one line each, for the game to wrap anew."""
    text = plain(text.replace("\r\n", "\n").replace("\t", " "))
    paragraphs = []
    for block in re.split(r"\n\s*\n", text):
        lines = [re.sub(r"\s+", " ", line).strip(" #") for line in block.split("\n")]
        joined = ""
        for line in lines:
            if not line or not re.search(r"\w", line):
                continue
            starts = re.match(r"(?i)(copyright|\(?[a-z0-9]{1,2}[.)] |[*-] )", line)
            joined += ("\n" if starts else " ") + line if joined else line
        if joined:
            paragraphs.append(joined)
    return "\n\n".join(paragraphs)


def kind(text):
    """The licence `text` is, if it is that alone."""
    flat = re.sub(r"\s+", " ", text)
    marks = [
        ("Apache-2.0", "TERMS AND CONDITIONS FOR USE, REPRODUCTION"),
        ("Unicode-3.0", "UNICODE LICENSE V3"),
        ("Zlib", "This software is provided 'as-is'"),
        ("BSD", "Redistribution and use in source and binary forms"),
        ("ISC", "Permission to use, copy, modify, and/or distribute"),
        ("Unlicense", "This is free and unencumbered software"),
        ("CC0-1.0", "CC0 1.0 Universal"),
        ("MIT", "Permission is hereby granted, free of charge, to any person obtaining a copy of this software"),
    ]
    found = [name for name, mark in marks if mark.lower() in plain(flat).lower()]
    if found == ["MIT"] and "The above copyright notice" not in flat:
        return "MIT-0"
    if "Apache-2.0" in found and "LLVM Exceptions" in flat:
        return "Apache-2.0 WITH LLVM-exception"
    return found[0] if len(found) == 1 else None


def chosen(expression):
    """The licences to go by: one of each choice `expression` leaves."""
    picks = []
    for part in re.split(r"\s+AND\s+", expression):
        options = [option.strip(" ()") for option in re.split(r"\s+OR\s+|\s*/\s*", part)]
        known = [licence for licence in CHOICE if licence in options]
        if not known:
            sys.exit(f"tools/licences.py knows no licence in {expression!r}: look at it, then add it to CHOICE")
        picks.append(known[0])
    return picks


def split_mit(text):
    """Who holds the copyright, and the terms."""
    at = text.index("Permission is hereby granted")
    head = [line for line in text[:at].split("\n") if re.search(r"(?i)copyright", line)]
    return head, text[at:]


def makers(package):
    names = [re.sub(r"\s*<.*?>", "", author) for author in package["authors"]]
    return plain(", ".join(names) or package["repository"] or package["name"])


def notices():
    metadata = json.loads(run("cargo", "metadata", "--locked", "--format-version", "1"))
    packages = {(p["name"], p["version"]): p for p in metadata["packages"]}
    licence_of = {}
    mit_holders = collections.defaultdict(set)
    mit_terms = collections.Counter()
    mit_texts = []
    others = collections.defaultdict(set)
    apache = collections.Counter()
    unnamed = []
    for key in sorted(shipped()):
        package = packages[key]
        name = package["name"]
        folder = os.path.dirname(package["manifest_path"])
        if package["source"] is None and "third_party" not in folder:
            continue
        picks = chosen(package["license"] or "none")
        licence_of[name] = " and ".join(picks)
        files = {file: text for file, text in licence_files(folder).items() if (name, file) not in LOGOS}
        # Its own, rather than those of code it took from elsewhere.
        own = [file for file in files if "/" not in file and not EXTRA_FILE.search(file)]
        used = set()
        kinds = {file: kind(text) for file, text in files.items()}
        for pick in picks:
            wanted = "BSD" if pick.startswith("BSD") else pick
            # Failing that, one file for several licences, or one that says it
            # by another name.
            by = ([file for file in own if kinds[file] == wanted]
                  or [file for file in files if "/" not in file and kinds[file] == wanted]
                  or [file for file in own if kinds[file] is None])
            used.update(by)
            texts = [files[file] for file in by]
            if not texts:
                unnamed.append((name, pick, makers(package)))
            for text in texts:
                if pick == "MIT" and kind(text) == "MIT":
                    holders, terms = split_mit(text)
                    mit_terms[terms] += 1
                    mit_texts.append((name, holders or [f"By {makers(package)}"], terms, text))
                elif pick == "Apache-2.0" and kind(text) == "Apache-2.0":
                    apache[text] += 1
                else:
                    others[text].add(name)
        for file, text in files.items():
            if file not in used and file not in own and text not in (files[each] for each in used):
                others[text].add(name)

    usual = mit_terms.most_common(1)[0][0]
    same = lambda terms: re.sub(r"\W+", "", terms).lower()
    for name, holders, terms, text in mit_texts:
        if same(terms) == same(usual):
            for holder in holders:
                mit_holders[holder].add(name)
        else:
            others[text].add(name)
    for name, pick, by in unnamed:
        # The package holds no licence file, only the licence's name.
        if pick == "MIT":
            mit_holders[f"By {by}"].add(name)
        elif pick == "Zlib":
            others[f"By {by}\n\n{ZLIB}"].add(name)
        elif pick != "Apache-2.0":
            others[f"By {by}, under the licence {pick}."].add(name)

    out = [INTRO, "THE LIBRARIES\n\n"]
    out.append(", ".join(f"{name} ({licence_of[name]})" for name in sorted(licence_of)) + "\n\n" + BESIDE)
    out.append("THE MIT LICENCE\n\n")
    for holder in sorted(mit_holders, key=lambda holder: (min(mit_holders[holder]), holder)):
        out.append(f"{', '.join(sorted(mit_holders[holder]))}: {holder}\n")
    out.append(f"\n{usual}\n\n")
    for text in sorted(others, key=lambda text: (min(others[text]), text)):
        out.append(f"NOTICE OF: {', '.join(sorted(others[text]))}\n\n{text}\n\n")
    by_apache = [name for name in sorted(licence_of) if "Apache-2.0" in licence_of[name].split(" and ")]
    out.append(f"THE APACHE LICENSE 2.0: {', '.join(by_apache)}\n\n{apache.most_common(1)[0][0]}\n")
    return "".join(out)


def main():
    text = notices()
    if "--check" in sys.argv[1:]:
        with open(OUT, encoding="utf-8") as kept:
            if kept.read() != text:
                sys.exit("docs/licences/third-party.txt is out of date: run python tools/licences.py")
        print("licences: up to date")
        return
    os.makedirs(os.path.dirname(OUT), exist_ok=True)
    with open(OUT, "w", encoding="utf-8", newline="\n") as kept:
        kept.write(text)
    print(f"licences: {len(text)} characters written")


if __name__ == "__main__":
    main()
