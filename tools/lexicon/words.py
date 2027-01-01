#!/usr/bin/env python3
"""Make the word list of the Word search from STEP's lexicon files.

    python3 tools/lexicon/words.py <STEPBible/step checkout> crates/step-core/data

One line per word: number, type, original, STEP's transliteration, Strong's transliteration,
gloss, other glosses, English words, frequency and forms. No definitions are copied. STEP numbers
the senses of a word apart (H2896a, H2896b); Bibles tag the base number, so the senses become one
word. Names that share a number but not a gloss stay apart.
"""
import gzip
import json
import os
import re
import sys

from related_words import LEXICONS, entries

NUMBER = re.compile(r"([GH])0*(\d+)")
# STEP's types that are not names.
WORDS = {"", "word", "verb", "letter", "title", "month", "festival", "language",
         "constellation", "creature", "object"}


def base(number):
    found = NUMBER.match(number.strip())
    return found[1] + found[2] if found else None


def clean(text):
    return " ".join(text.split())


def frequency(entry):
    text = entry.get("@StrFreq", "").strip()
    return int(text) if text.isdigit() else 0


def forms(entry, own):
    """STEP's other words for the same thing, as `number~reason~gloss~original~translit`."""
    tag = entry.get("@STEP_DetailLexicalTag", "").strip()
    out, seen = [], set()
    for reason, number, gloss, _, original, translit, *_ in json.loads(tag) if tag else []:
        number = base(number)
        if number is None or number == own or number in seen:
            continue
        seen.add(number)
        fields = (number, reason, gloss, original, translit)
        out.append("~".join(clean(re.sub("[~;]", " ", f)) for f in fields))
    return ";".join(out)


def english(senses):
    words = {}
    for sense in senses:
        for word in sense.get("@Translations", "").split(","):
            word = clean(word)
            if word:
                words.setdefault(word.lower(), word)
    return ", ".join(words.values())


def main():
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    step, out = sys.argv[1:]
    groups = {}
    for name in ("lexicon_greek.txt", "lexicon_hebrew.txt"):
        for entry in entries(os.path.join(step, LEXICONS, name)):
            number = base(entry.get("@StrNo", ""))
            if number is None:
                continue
            kind = entry.get("@STEP_Type", "").strip()
            sense = "" if kind in WORDS else clean(entry.get("@StepGloss", ""))
            groups.setdefault((number, sense), []).append(entry)

    lines = []
    for (number, _), senses in groups.items():
        first = max(senses, key=frequency)
        gloss = clean(first.get("@StepGloss", ""))
        others = dict.fromkeys(clean(s.get("@StepGloss", "")) for s in senses)
        others.pop(gloss, None)
        lines.append((
            number[0], int(number[1:]), -sum(map(frequency, senses)),
            "\t".join([
                number,
                clean(first.get("@STEP_Type", "")),
                clean(first.get("@STEPUnicodeAccented", "")),
                clean(first.get("@STEPTranslit", "")),
                clean(first.get("@StrTranslit", "")),
                gloss,
                "|".join(o for o in others if o),
                english(senses),
                str(sum(map(frequency, senses))),
                forms(first, number),
            ]),
        ))
    lines.sort()
    path = os.path.join(out, "words.tsv.gz")
    with open(path, "wb") as raw, gzip.GzipFile(filename="", mode="wb", fileobj=raw, mtime=0) as f:
        for *_, line in lines:
            f.write((line + "\n").encode("utf-8"))
    print("words.tsv.gz: %d words, %d bytes" % (len(lines), os.path.getsize(path)))


if __name__ == "__main__":
    main()
