#!/usr/bin/env python3
"""Make the table that gives a Bible without morphology codes the codes of the Hebrew and Greek.

    python3 tools/morphology/matched.py <STEPBible-Data checkout> crates/step-core/data

Reads STEPBible-Data's amalgamated texts, TAHOT and TAGNT, whose references are in English (KJV)
numbering and which give every word a Strong's number and a morphology code. For each verse and
each number it keeps the code only when every word with that number in the verse has the same one,
and the extended number (`G2424I`) only when they all have the same one. A verse and number with
neither is left out.

The data is by STEP Bible (www.STEPBible.org), based on work at Tyndale House Cambridge, licensed
CC BY 4.0. Its owners ask that the raw files are not reposted, so only the derived file is kept.

The output is `matched-morphology.json.gz`; the same checkout gives the same bytes.
"""
import glob
import gzip
import json
import os
import re
import sys

# The books as TAHOT and TAGNT abbreviate them, and their OSIS names in the same order.
STEP_BOOKS = """Gen Exo Lev Num Deu Jos Jdg Rut 1Sa 2Sa 1Ki 2Ki 1Ch 2Ch Ezr Neh Est Job Psa Pro
Ecc Sng Isa Jer Lam Ezk Dan Hos Jol Amo Oba Jon Mic Nam Hab Zep Hag Zec Mal Mat Mrk Luk Jhn Act
Rom 1Co 2Co Gal Eph Php Col 1Th 2Th 1Ti 2Ti Tit Phm Heb Jas 1Pe 2Pe 1Jn 2Jn 3Jn Jud Rev""".split()
OSIS_BOOKS = """Gen Exod Lev Num Deut Josh Judg Ruth 1Sam 2Sam 1Kgs 2Kgs 1Chr 2Chr Ezra Neh Esth
Job Ps Prov Eccl Song Isa Jer Lam Ezek Dan Hos Joel Amos Obad Jonah Mic Nah Hab Zeph Hag Zech Mal
Matt Mark Luke John Acts Rom 1Cor 2Cor Gal Eph Phil Col 1Thess 2Thess 1Tim 2Tim Titus Phlm Heb
Jas 1Pet 2Pet 1John 2John 3John Jude Rev""".split()
BOOKS = dict(zip(STEP_BOOKS, OSIS_BOOKS))
assert len(STEP_BOOKS) == len(OSIS_BOOKS) == 66

# `Psa.3.1(3.2)#01=L`: the first reference is the English one.
ROW = re.compile(r"([1-3A-Za-z]{3})\.(\d+)\.(\d+)[^\t#]*#")
NUMBER = re.compile(r"([GH])0*(\d+)([A-Za-z]?)")


def number(text):
    """`{H0430G}` as ("H430", "H430G"), or None for no number."""
    found = NUMBER.search(text)
    if not found:
        return None
    base = found[1] + str(int(found[2]))
    return base, base + found[3].upper()


def greek(columns):
    """The words of a TAGNT row: `G1473=P-1NS + G2532=CONJ` is two."""
    for word in columns[3].split("+"):
        tag, _, code = word.strip().partition("=")
        found = number(tag)
        if found and code.strip():
            yield found, code.strip()


def hebrew(columns):
    """The words of a TAHOT row, whose parts are joined by `/`: `H9003/{H7225G}`, `HR/Ncfsa`.
    Punctuation (after a backslash), prefixes and suffixes (H9000 and above) are left out. The
    language letter of the first part belongs to all of them. A Kethiv and Qere row can have an
    empty part, `{H0559}/ /{H0413}` against `HVqi2fs//Rd`, so the parts are paired by place. A
    row whose parts cannot be paired gives its numbers no code, so none is claimed for the
    verse."""
    tags = re.sub(r"\\[^/]*", "", columns[4]).split("/")
    codes = columns[5].strip().split("/")
    language = codes[0][:1]
    paired = len(tags) == len(codes) and language != ""
    for i, tag in enumerate(tags):
        found = number(tag)
        if not found or int(found[0][1:]) >= 9000:
            continue
        code = codes[i].strip() if paired else ""
        yield found, code if i == 0 or not code else language + code


def read(data):
    """{verse: {number: (set of codes, set of extended numbers)}}"""
    verses = {}
    paths = sorted(glob.glob(os.path.join(data, "Translators Amalgamated OT+NT", "TA[GH]*.txt")))
    if len(paths) != 6:
        sys.exit("expected the four TAHOT and two TAGNT files, found %d" % len(paths))
    for path in paths:
        words = greek if "TAGNT" in os.path.basename(path) else hebrew
        with open(path, encoding="utf-8-sig") as f:
            for line in f:
                row = ROW.match(line)
                if not row or row[1] not in BOOKS:
                    continue
                verse = "%s.%s.%s" % (BOOKS[row[1]], int(row[2]), int(row[3]))
                for (base, extended), code in words(line.rstrip("\r\n").split("\t")):
                    codes, senses = verses.setdefault(verse, {}).setdefault(base, (set(), set()))
                    # an empty code is a word whose code could not be read: it stops any other
                    codes.add(code)
                    senses.add(extended)
    return verses


def only(codes):
    """The one code of a set, or "" when there is none or there are several."""
    return next(iter(codes)) if len(codes) == 1 else ""


def main():
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    data, out = sys.argv[1:]
    verses = read(data)
    codes = sorted({one for v in verses.values() for c, _ in v.values() if (one := only(c))})
    index = {code: i for i, code in enumerate(codes)}
    table, one, several = {}, 0, 0
    for verse, numbers in verses.items():
        entries = []
        for base in sorted(numbers, key=lambda n: (n[0], int(n[1:]))):
            found, senses = numbers[base]
            code = str(index[only(found)]) if only(found) else ""
            one, several = one + bool(only(found)), several + (len(found) > 1)
            sense = next(iter(senses)) if len(senses) == 1 else base
            # `H430G=12`: the number with its letter when there is one, then which code.
            if code or sense != base:
                entries.append("%s=%s" % (sense, code))
        if entries:
            table[verse] = " ".join(entries)
    doc = {
        "source": "STEP Bible (TAHOT and TAGNT), based on work at Tyndale House Cambridge",
        "link": "https://github.com/STEPBible/STEPBible-Data",
        "licence": "CC BY 4.0, see THIRD-PARTY-NOTICES.md",
        "changes": "Only each verse's Strong's numbers with their one morphology code and extended number.",
        "codes": codes,
        "verses": table,
    }
    text = json.dumps(doc, ensure_ascii=False, separators=(",", ":")).encode()
    target = os.path.join(out, "matched-morphology.json.gz")
    with open(target, "wb") as f:
        with gzip.GzipFile(filename="", mode="wb", fileobj=f, mtime=0, compresslevel=9) as z:
            z.write(text)
    print("%s: %d verses, %d pairs with one code, %d with several, %d codes, %d bytes (%d as text)"
          % (os.path.basename(target), len(table), one, several, len(codes),
             os.path.getsize(target), len(text)))


if __name__ == "__main__":
    main()
