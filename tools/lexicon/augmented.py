#!/usr/bin/env python3
"""Pack STEP's augmented Strong's table, which says which letter a number has in each verse.

Usage: python3 tools/lexicon/augmented.py <STEPBible/step checkout>

Writes crates/step-core/data/augmented-strongs.json.gz. The rules are those of STEP's
StrongAugmentationServiceImpl: a number's default letter is the entry marked `*`, or else the one
with most references (the first of equals), and its verses are left out. Every other letter lists
its verses, by English numbering and, for Hebrew, by Hebrew numbering too.
"""

import collections
import gzip
import json
import pathlib
import re
import sys

SOURCE = "step-core-data/src/main/resources/com/tyndalehouse/step/core/data/create/augmentedStrongs/augmented_strongs.txt"
TARGET = pathlib.Path(__file__).parents[2] / "crates/step-core/data/augmented-strongs.json.gz"
# `Exod.22.6(22.7)-A`: the Hebrew number, the English one, and the times of the word meant.
REFERENCE = re.compile(r"(\w+)\.(\d+)\.(\d+)(?:\((\d+)\.(\d+)\))?(-?)([A-Ia-i]*)")


def entries(text):
    """The lettered numbers with their references: {"H430G": {"References": [...]}}."""
    found, current = {}, None
    for line in text.splitlines():
        key, _, value = line.partition("\t")
        if key == "@AugmentedStrong=":
            current = found.setdefault(value.strip(), {})
        elif key in ("@References=", "@LXXRefs="):
            current[key[1:-1]] = value.split()
        elif not line.startswith("="):
            sys.exit(f"unexpected line: {line}")
    return found


def split(name):
    match = re.fullmatch(r"([GH])(\d+)([A-Za-z])", name)
    if not match:
        sys.exit(f"unexpected number: {name}")
    return f"{match[1]}{int(match[2])}", match[3]


def tokens(verses):
    """One string a verse. As in STEP, a letter named for certain times of a number takes the place
    of the same letter named for all of them."""
    out = {}
    for verse, listed in verses.items():
        timed = {token.split(":")[0] for token in listed if ":" in token}
        out[verse] = " ".join(token for token in listed if token not in timed)
    return out


def table(found, language, field, hebrew_numbering=False):
    """The default letters of one set of references, and the exceptions by verse."""
    numbers = collections.defaultdict(list)
    for name in sorted(found):
        if name.startswith(language) and field in found[name]:
            base, letter = split(name)
            numbers[base].append((letter, found[name][field]))
    defaults, english, hebrew = {}, collections.defaultdict(list), collections.defaultdict(list)
    for base, letters in numbers.items():
        default = max(letters, key=lambda e: 10**9 if "*" in e[1] else len(e[1]))[0]
        defaults[base] = default
        for letter, references in letters:
            if letter == default:
                continue
            for reference in references:
                match = REFERENCE.fullmatch(reference)
                if not match:
                    sys.exit(f"unexpected reference of {base}{letter}: {reference}")
                book, chapter, verse, c2, v2, negated, times = match.groups()
                token = base + letter
                if times:
                    places = "".join(sorted({str(ord(t) - ord("A") + 1) for t in times.upper()}))
                    token += f":{negated}{places}"
                english[f"{book}.{c2 or chapter}.{v2 or verse}"].append(token)
                hebrew[f"{book}.{chapter}.{verse}"].append(token)
    english, hebrew = tokens(english), tokens(hebrew)
    out = {"default": defaults, "verses": english}
    if hebrew_numbering:
        # Only where the Hebrew numbering says something else than the same name in English.
        out["hebrew"] = {
            k: hebrew.get(k, "")
            for k in hebrew.keys() | english.keys()
            if hebrew.get(k) != english.get(k)
        }
    return out


def main():
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    found = entries((pathlib.Path(sys.argv[1]) / SOURCE).read_text(encoding="utf-8"))
    data = {
        "ot": table(found, "H", "References", hebrew_numbering=True),
        "nt": table(found, "G", "References"),
        "lxx": table(found, "G", "LXXRefs"),
    }
    packed = json.dumps(data, separators=(",", ":"), sort_keys=True).encode()
    TARGET.write_bytes(gzip.compress(packed, 9, mtime=0))
    print(f"{len(found)} lettered numbers, {TARGET.stat().st_size} bytes")


if __name__ == "__main__":
    main()
