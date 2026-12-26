#!/usr/bin/env python3
"""Build the morphology tables the app ships, from checkouts of STEPBible-Data and morphhb.

    python3 tools/morphology/build.py <STEPBible-Data checkout> <morphhb checkout> \
        <HebrewLexicon checkout> crates/step-core/data

Reads the "Full morphology codes" part of TEGMC (Greek) and of TEHMC (Hebrew and Aramaic). The data is by STEP Bible
(www.STEPBible.org), based on work at Tyndale House Cambridge, licensed CC BY 4.0, from
https://github.com/STEPBible/STEPBible-Data. Its owners ask that the raw files are not reposted, so
only the derived file is committed.

Each record of the source is separated by a line holding only `$`, and has four lines:

    CODE <tab> Field=Value; Field=Value; ...
    <tab> a summary of the parsing
    <tab> a sentence about the meaning (capitalised words mark emphasis)
    <tab> an example sentence

The output keeps the code, the labelled fields, the summary and the sentence. It leaves out the
example sentences (the panel has no place for them) and the text that follows the last record.
TEHMC writes some fields inside a field, `Stem=Qal (hence Action=Simple; Voice=Active)`: they are
written as fields of their own.
Changes made to the text: the double quotes that enclose some sentences are removed, and runs of
white space are collapsed to one space. Nothing else is edited, so a typo in the source is a typo in
the output; send corrections to STEPBible@gmail.com as the licence asks.

The fallback table for Hebrew and Aramaic is made from `parsing/Oshm.xml` of the Open Scriptures
Hebrew Bible project (https://github.com/openscriptures/morphhb, CC BY 4.0), the source of
CrossWire's OSHM module. An entry there describes a whole code (`HC/Td/Ncmpa`), its parts separated
by `;`. The output holds one description for each part, with its language letter.

The Hebrew headwords of Strong's numbers are made from `HebrewStrong.xml` of the Open Scriptures
Hebrew Lexicon (https://github.com/openscriptures/HebrewLexicon, CC BY 4.0).

The output is deterministic: the same checkouts give the same bytes.
"""
import json
import os
import re
import sys
import xml.etree.ElementTree as ET

GREEK = "TEGMC - Translators Expansion of Greek Morphhology Codes - STEPBible.org CC BY.txt"
HEBREW = "TEHMC - Translators Expansion of Hebrew Morphology Codes - STEPBible.org CC BY.txt"
SECTION = "FULL MORPHOLOGY CODES"

CHANGES = "Reformatted as JSON by tools/morphology/build.py: kept the code, fields, summary and sentence of each full morphology code; left out the example sentences; removed enclosing double quotes and collapsed white space."


def header(name, extra=""):
    return {
        "source": name + ", by STEP Bible (www.STEPBible.org), based on work at Tyndale House Cambridge",
        "link": "https://github.com/STEPBible/STEPBible-Data",
        "licence": "CC BY 4.0, https://creativecommons.org/licenses/by/4.0/",
        "changes": CHANGES + extra,
    }


def clean(s):
    s = " ".join(s.split())
    if len(s) >= 2 and s[0] == '"' and s[-1] == '"':
        s = s[1:-1].strip()
    return s


def fields(s):
    out = []
    s = re.sub(r"\s*\(hence ([^()]*)\)", r"; \1", s)
    for part in s.split(";"):
        part = part.strip()
        if not part:
            continue
        label, sep, value = part.partition("=")
        if not sep:
            raise ValueError("field without '=': " + repr(part))
        out.append([label.strip(), value.strip()])
    return out


def read_records(path):
    text = open(path, encoding="utf-8-sig", newline="").read().replace("\r\n", "\n")
    start = text.index(SECTION)
    codes = {}
    for rec in re.split(r"\n\$\n", text[start:])[1:]:
        lines = rec.strip("\n").split("\n")
        if len(lines) < 4:
            continue
        head, _, rest = lines[0].partition("\t")
        if not head or "=" not in rest:
            continue
        if head in codes:
            raise ValueError("duplicate code " + head)
        codes[head] = {
            "fields": fields(rest),
            "summary": clean(lines[1]),
            "sentence": clean(lines[2]),
        }
    return codes


OSHM_HEADER = {
    "source": "Open Scriptures Hebrew Morphology (parsing/Oshm.xml), by the Open Scriptures Hebrew Bible Project",
    "link": "https://github.com/openscriptures/morphhb",
    "licence": "CC BY 4.0, https://creativecommons.org/licenses/by/4.0/",
    "changes": "Reformatted as JSON by tools/morphology/build.py: split each entry into one description for each part of its code, left out the language name, and collapsed white space.",
}


def read_oshm(path):
    text = open(path, encoding="utf-8-sig").read()
    codes = {}
    for code, entry in re.findall(r'<entryFree n="([^"]+)">(.*?)</entryFree>', text, re.S):
        _, sep, described = entry.partition(":")
        parts = code.split("/")
        descriptions = [" ".join(d.split()) for d in described.split(";")]
        if not sep or len(parts) != len(descriptions):
            raise ValueError("unexpected entry " + code)
        for i, (part, description) in enumerate(zip(parts, descriptions)):
            key = part if i == 0 else code[0] + part
            if codes.setdefault(key, description) != description:
                raise ValueError("two descriptions of " + key)
    if not codes:
        raise ValueError("no entries in " + path)
    return codes


HEADWORD_HEADER = {
    "source": "Open Scriptures Hebrew Lexicon (HebrewStrong.xml), by the Open Scriptures Hebrew Bible Project",
    "link": "https://github.com/openscriptures/HebrewLexicon",
    "licence": "CC BY 4.0, https://creativecommons.org/licenses/by/4.0/",
    "changes": "Reformatted as JSON by tools/morphology/build.py: kept only each Strong's number and its Hebrew or Aramaic headword.",
}


def read_headwords(path):
    ns = "{http://openscriptures.github.com/morphhb/namespace}"
    words = {}
    for entry in ET.parse(path).iter(ns + "entry"):
        word = entry.find(ns + "w")
        text = " ".join("".join(word.itertext()).split()) if word is not None else ""
        if text:
            words[entry.get("id")[1:]] = text
    if not words:
        raise ValueError("no entries in " + path)
    return words


def write(path, head, codes):
    doc = dict(head)
    doc["codes"] = {k: codes[k] for k in sorted(codes)}
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        json.dump(doc, f, ensure_ascii=False, separators=(",", ":"))
        f.write("\n")
    return os.path.getsize(path)


def main():
    if len(sys.argv) != 5:
        sys.exit(__doc__)
    src, morphhb, lexicon, out = sys.argv[1:]
    os.makedirs(out, exist_ok=True)
    tables = [
        ("greek", GREEK, header("TEGMC, Translators Expansion of Greek Morphology Codes")),
        (
            "hebrew",
            HEBREW,
            header(
                "TEHMC, Translators Expansion of Hebrew Morphology Codes",
                " Fields written inside a field (hence ...) are written as fields of their own.",
            ),
        ),
    ]
    for name, file, head in tables:
        codes = read_records(os.path.join(src, "Morphology codes", file))
        path = "morphology-%s.json" % name
        size = write(os.path.join(out, path), head, codes)
        print("%s: %d codes, %d bytes" % (path, len(codes), size))
    codes = read_oshm(os.path.join(morphhb, "parsing", "Oshm.xml"))
    size = write(os.path.join(out, "morphology-oshm.json"), OSHM_HEADER, codes)
    print("morphology-oshm.json: %d codes, %d bytes" % (len(codes), size))
    words = read_headwords(os.path.join(lexicon, "HebrewStrong.xml"))
    size = write(os.path.join(out, "headwords-hebrew.json"), HEADWORD_HEADER, words)
    print("headwords-hebrew.json: %d words, %d bytes" % (len(words), size))


if __name__ == "__main__":
    main()
