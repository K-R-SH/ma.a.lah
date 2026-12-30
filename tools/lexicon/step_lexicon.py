#!/usr/bin/env python3
"""Make STEP's brief Greek and Hebrew lexicons from STEPBible-Data's TBESG and TBESH.

    python3 tools/lexicon/step_lexicon.py <STEPBible-Data checkout> crates/step-core/data

Writes `lexicon-greek.json.gz` and `lexicon-hebrew.json.gz`. Each number has its senses in the
order of the file: the extended number, gloss, headword, transliteration, part of speech and, for
Greek, the definition as runs of text. Nothing is reworded.

TBESH's definitions are Abridged BDB by Online Bible, and the file says that permission must be
gained from Online Bible before they are used in a project. They are left out. `HEBREW_MEANINGS`
turns them on; do that only once the permission is recorded in THIRD-PARTY-NOTICES.md.
"""
import collections
import glob
import gzip
import html
import json
import os
import re
import sys

HEBREW_MEANINGS = False

# STEP's book abbreviations in `<ref=...>`, in the order of OSIS's names below.
STEP_BOOKS = """Gen Exo Lev Num Deu Jos Jdg Rut 1Sa 2Sa 1Ki 2Ki 1Ch 2Ch Ezr Neh Est Job Psa Pro
Ecc Sng Isa Jer Lam Ezk Dan Hos Jol Amo Oba Jon Mic Nam Hab Zep Hag Zec Mal Mat Mrk Luk Jhn Act
Rom 1Co 2Co Gal Eph Php Col 1Th 2Th 1Ti 2Ti Tit Phm Heb Jas 1Pe 2Pe 1Jn 2Jn 3Jn Jud Rev""".split()
OSIS_BOOKS = """Gen Exod Lev Num Deut Josh Judg Ruth 1Sam 2Sam 1Kgs 2Kgs 1Chr 2Chr Ezra Neh Esth
Job Ps Prov Eccl Song Isa Jer Lam Ezek Dan Hos Joel Amos Obad Jonah Mic Nah Hab Zeph Hag Zech Mal
Matt Mark Luke John Acts Rom 1Cor 2Cor Gal Eph Phil Col 1Thess 2Thess 1Tim 2Tim Titus Phlm Heb
Jas 1Pet 2Pet 1John 2John 3John Jude Rev""".split()
BOOKS = dict(zip(STEP_BOOKS, OSIS_BOOKS))
assert len(STEP_BOOKS) == len(OSIS_BOOKS) == 66
BOOKS.update({"Matt": "Matt", "Mark": "Mark", "Luke": "Luke", "John": "John", "Acts": "Acts",
              "Jude": "Jude", "1Cor": "1Cor", "1Tim": "1Tim", "1Pet": "1Pet"})
ONE_CHAPTER = {"Obad", "Phlm", "2John", "3John", "Jude"}

TAG = re.compile(r"<(/?)([A-Za-z]+)([^<>]*)>")
REF = re.compile(r"""\s*=\s*(?:'([^']*)'|"([^"]*)"|([^\s>]+))""")
FIRST_VERSE = re.compile(r"\s*([1-4]?[A-Za-z]+)\.(\d+)(?:\.(\d+))?")
NUMBER = re.compile(r"([GH])0*(\d+)[A-Za-z]?$")


def osis(ref):
    """The first verse of `Heb.11.4; 12.24` as `Heb.11.4`. None for a book outside the list (the
    Apocrypha) or for a whole chapter."""
    found = FIRST_VERSE.match(ref)
    book = found and BOOKS.get(found[1])
    if not book:
        return None
    if found[3]:
        return "%s.%s.%s" % (book, found[2], found[3])
    return "%s.1.%s" % (book, found[2]) if book in ONE_CHAPTER else None


def runs(markup, report):
    """The markup as runs: a string is plain text, 0 a line break, ["b"|"i"|"bi", text] styled
    text and ["r", osisRef, text] a verse reference."""
    out = []
    style = collections.Counter()
    target = None  # the OSIS reference the text belongs to

    def add(text):
        text = re.sub(r"\s+", " ", html.unescape(text))
        if not text:
            return
        if target:
            run = ["r", target, text]
        else:
            key = ("b" if style["b"] > 0 else "") + ("i" if style["i"] > 0 else "")
            run = [key, text] if key else text
        last = out[-1] if out else None
        if isinstance(run, str) and isinstance(last, str):
            out[-1] = last + run
        elif isinstance(run, list) and isinstance(last, list) and last[:-1] == run[:-1]:
            last[-1] += text
        else:
            out.append(run)

    at = 0
    for tag in TAG.finditer(markup):
        add(markup[at : tag.start()])
        at = tag.end()
        closing, name, rest = tag[1], tag[2].lower(), tag[3]
        if name in ("b", "i"):
            style[name] += -1 if closing else 1
        elif name in ("br", "lb"):
            out.append(0)
        elif name == "ref":
            found = None if closing else REF.match(rest)
            value = next(g for g in found.groups() if g is not None) if found else None
            target = osis(value) if value else None
            if value and not target:
                report["reference kept as text: " + value.split(".")[0]] += 1
        else:
            report["tag dropped, its text kept: " + name] += 1
    add(markup[at:])
    # No space or empty line at either end or beside a break.
    for i, run in enumerate(out):
        start, end = i == 0 or out[i - 1] == 0, i + 1 == len(out) or out[i + 1] == 0
        if isinstance(run, str):
            run = run.lstrip() if start else run
            run = run.rstrip() if end else run
            # STEP writes `__` before each numbered sense to set it in; it is not part of the text.
            out[i] = run.lstrip("_ ") if start else run
    out = [r for r in out if r != ""]
    while out and out[0] == 0:
        del out[0]
    while out and out[-1] == 0:
        del out[-1]
    return out


def lexicon(path, letter, with_meaning, report):
    numbers, meanings, seen = {}, [], {}
    with open(path, encoding="utf-8-sig") as f:
        for line in f:
            row = line.rstrip("\r\n").split("\t")
            if len(row) < 8 or not row[0].startswith(letter):
                continue
            base = NUMBER.match(row[0].strip())
            extended = row[1].split()[0] if row[1].split() else ""
            if not base or not NUMBER.match(extended):
                continue
            n = int(base[2])
            # H9000 and above are prefixes, suffixes and punctuation, which no text tags.
            if letter == "H" and n >= 9000:
                continue
            sense = {"n": extended, "g": row[6].strip(), "w": row[3].strip(),
                     "t": row[4].strip(), "p": row[5].strip()}
            if with_meaning:
                text = runs(row[7], report)
                if text:
                    key = json.dumps(text, ensure_ascii=False)
                    if key not in seen:
                        seen[key] = len(meanings)
                        meanings.append(text)
                    sense["m"] = seen[key]
            numbers.setdefault(letter + str(n), []).append(sense)
    return numbers, meanings


def main():
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    data, out = sys.argv[1:]
    for letter, table, language, with_meaning in (
        ("G", "TBESG", "greek", True),
        ("H", "TBESH", "hebrew", HEBREW_MEANINGS),
    ):
        (path,) = glob.glob(os.path.join(data, "Lexicons", table + " - *.txt"))
        report = collections.Counter()
        numbers, meanings = lexicon(path, letter, with_meaning, report)
        doc = {
            "source": "STEP Bible (%s), based on work at Tyndale House Cambridge" % table,
            "link": "https://github.com/STEPBible/STEPBible-Data",
            "licence": "CC BY 4.0, see THIRD-PARTY-NOTICES.md",
            "changes": "Reformatted as JSON; markup turned into runs of text, `__` indent marks removed."
            + ("" if with_meaning else " The definitions are left out."),
            "numbers": numbers,
            "meanings": meanings,
        }
        text = json.dumps(doc, ensure_ascii=False, separators=(",", ":")).encode()
        target = os.path.join(out, "lexicon-%s.json.gz" % language)
        with open(target, "wb") as f:
            # no time or file name in the header, so the same source gives the same bytes
            with gzip.GzipFile(filename="", mode="wb", fileobj=f, mtime=0, compresslevel=9) as z:
                z.write(text)
        print("%s: %d numbers, %d senses, %d definitions, %d bytes (%d as text)" % (
            os.path.basename(target), len(numbers), sum(map(len, numbers.values())),
            len(meanings), os.path.getsize(target), len(text)))
        for what, count in report.most_common():
            print("  %5d %s" % (count, what))


if __name__ == "__main__":
    main()
