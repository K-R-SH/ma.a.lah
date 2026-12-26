#!/usr/bin/env python3
"""Make the table of related Strong's numbers from STEP's lexicon files.

    python3 tools/lexicon/related_words.py <STEPBible/step checkout> crates/step-core/data

For each number it keeps STEP's `@StepRelatedNos2` list, without the numbers STEP flags as stop
words (`@StopWord`), as STEP does when it shows related words. Only numbers are written.
"""
import json
import os
import re
import sys

LEXICONS = "step-core-data/src/main/resources/com/tyndalehouse/step/core/data/create/lexicon"
NUMBER = re.compile(r"([GH])0*(\d+)")


def entries(path):
    """Each entry of a lexicon file as its `@Field=` lines."""
    entry = {}
    with open(path, encoding="utf-8-sig") as f:
        for line in f:
            if line.startswith("$="):
                yield entry
                entry = {}
            elif line.startswith("@") and "=\t" in line:
                key, value = line.rstrip("\r\n").split("=\t", 1)
                entry[key] = value
    yield entry


def main():
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    step, out = sys.argv[1:]
    related, stop, seen = {}, set(), set()
    for name in ("lexicon_greek.txt", "lexicon_hebrew.txt"):
        for entry in entries(os.path.join(step, LEXICONS, name)):
            number = NUMBER.match(entry.get("@StrNo", "").strip())
            if not number:
                continue
            own = number[1] + number[2]
            # A number has one entry per sense; STEP reads the flag of the first one only.
            if own not in seen and entry.get("@StopWord", "").strip() == "true":
                stop.add(own)
            seen.add(own)
            for letter, digits in NUMBER.findall(entry.get("@StepRelatedNos2", "")):
                if letter + digits != own:
                    related.setdefault(own, set()).add(letter + digits)
    order = lambda n: (n[0], int(n[1:]))
    numbers = {
        n: sorted(related[n] - stop, key=order)
        for n in sorted(related, key=order)
        if related[n] - stop
    }
    doc = {
        "source": "STEP's lexicon files (STEPBible/step), by STEP Bible",
        "link": "https://github.com/STEPBible/step",
        "licence": "BSD-3-Clause, see THIRD-PARTY-NOTICES.md",
        "changes": "Only each number and its related numbers, without the stop words.",
        "numbers": numbers,
    }
    path = os.path.join(out, "related-strongs.json")
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        json.dump(doc, f, ensure_ascii=False, separators=(",", ":"))
        f.write("\n")
    print("related-strongs.json: %d numbers, %d bytes" % (len(numbers), os.path.getsize(path)))


if __name__ == "__main__":
    main()
