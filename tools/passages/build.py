#!/usr/bin/env python3
"""Make the table of related passages from three of STEP's JSON files.

    python3 tools/passages/build.py <STEPBible/step checkout> crates/step-core/data

The files are the Old Testament passages used in the New Testament, the Old Testament parallels
and the Harmony of the Gospels. The quotation column of the first one is left out. Each passage is
written as ranges such as `Gen.10.2-10.29`, separated by spaces, in KJV numbering. A verse of `$`
is the last one of its chapter. A reference the script cannot read stops it.
"""
import json
import os
import re
import sys

TABLES = "step-web/src/main/webapp/html/json"
ALIASES = {"Act": "Acts"}
# Slips in STEP's files. The verses of 2 Chronicles 11 about Jeroboam's calves are 13 to 17.
FIXES = {"2Chr.11:5-13-17": "2Chr.11:13-17"}
# The column of each Gospel in the harmony, which names no book.
GOSPELS = ("Matt", "Mark", "Luke", "John")

BOOK = re.compile(r"([1-3]?[A-Za-z]+)\.(?=\d)")
# a whole chapter, or chapter and verse, then "-verse" or "-chapter:verse", then "ff"
WHOLE = re.compile(r"\d+")
FIRST = re.compile(r"(\d+)[.:](\d+)(?:\s*-\s*(\d+)(?:[.:](\d+))?)?(\s*ff)?")
# A later item of a list: a verse or a verse range of the same chapter.
MORE = re.compile(r"(\d+)(?:-(\d+))?(\s*ff)?")


def ranges(text, column_book=None):
    """The ranges of one cell, as `Book.c.v[-c.v]`."""
    out = []
    # A part that names no book keeps the one before it.
    book = column_book
    for segment in filter(None, (s.strip() for s in text.split(";"))):
        segment = FIXES.get(segment, segment)
        named = BOOK.match(segment)
        if named:
            book = ALIASES.get(named[1], named[1])
            segment = segment[named.end() :]
        items = [i.strip() for i in segment.split(",")]
        if book and len(items) == 1 and WHOLE.fullmatch(items[0]):
            out.append(span(book, items[0], "1", items[0], "$"))
            continue
        first = FIRST.fullmatch(items[0])
        if not book or not first:
            sys.exit(f"cannot read the reference {text!r}")
        chapter, verse, end, end_verse, ff = first.groups()
        if end_verse:
            out.append(span(book, chapter, verse, end, "$" if ff else end_verse))
            chapter = end
        else:
            out.append(span(book, chapter, verse, chapter, "$" if ff else end or verse))
        for item in items[1:]:
            more = MORE.fullmatch(item)
            if not more:
                sys.exit(f"cannot read the reference {text!r}")
            verse, end, ff = more.groups()
            out.append(span(book, chapter, verse, chapter, "$" if ff else end or verse))
    return " ".join(out)


def span(book, chapter, verse, end_chapter, end_verse):
    start = f"{book}.{chapter}.{verse}"
    if (chapter, verse) == (end_chapter, end_verse):
        return start
    return f"{start}-{end_chapter}.{end_verse}"


def load(step, name):
    with open(os.path.join(step, TABLES, name), encoding="utf-8-sig") as f:
        return json.load(f)


def main():
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    step, out = sys.argv[1:]
    quotations = [[ranges(new), ranges(old)] for new, old, _ in load(step, "ot_in_nt_refs.json")]
    parallels = [
        [title, *(ranges(cell) for cell in cells if cell)]
        for title, *cells in load(step, "ot_parallel.json")
    ]
    harmony = [
        [title, *(ranges(cell, book) for cell, book in zip(cells, GOSPELS, strict=True) if cell)]
        for title, *cells in load(step, "gospel_harmony.json")
    ]
    doc = {
        "source": "STEP (STEPBible/step), by STEP Bible",
        "link": "https://github.com/STEPBible/step",
        "licence": "BSD-3-Clause, see THIRD-PARTY-NOTICES.md",
        "changes": "References rewritten in one form; the quotation column is left out.",
        "quotations": quotations,
        "parallels": parallels,
        "harmony": harmony,
    }
    with open(os.path.join(out, "passage-tables.json"), "w", encoding="utf-8") as f:
        json.dump(doc, f, ensure_ascii=False, separators=(",", ":"))
        f.write("\n")


if __name__ == "__main__":
    main()
