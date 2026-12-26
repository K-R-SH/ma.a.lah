#!/usr/bin/env python3
"""Work out what the verb numbers of the KJV Old Testament (`strongMorph:TH8804`) stand for.

    python3 tools/morphology/verb_numbers.py <KJV module folder> <morphhb checkout> crates/step-core/data

No openly licensed table of these numbers was at hand, so each one is read off the Hebrew text: the
CrossWire KJV module (`modules/texts/ztext/kjv`) tags an English word with the Strong's number of the
Hebrew verb and with the number of its form, and the Open Scriptures Hebrew Bible
(https://github.com/openscriptures/morphhb, CC BY 4.0) gives the stem and form of the same verb in
the same verse. A number gets a row when at least 4 of 5 verbs tagged with it, and at least 3, agree.
The others are left out, and the app says it does not know them. The output also lists the
Strong's numbers that the Hebrew Bible has as a verb, so that the app can tell which number of a
word a verb code belongs to. It holds no text of either source: only numbers, stems and forms.
"""
import collections
import json
import os
import re
import struct
import sys
import xml.etree.ElementTree as ET
import zlib

NS = "{http://www.bibletechnologies.net/2003/OSIS/namespace}"
BOOKS = (
    "Gen Exod Lev Num Deut Josh Judg Ruth 1Sam 2Sam 1Kgs 2Kgs 1Chr 2Chr Ezra Neh Esth Job Ps Prov "
    "Eccl Song Isa Jer Lam Ezek Dan Hos Joel Amos Obad Jonah Mic Nah Hab Zeph Hag Zech Mal"
).split()

# The letters of the Open Scriptures codes, by language (their HebrewMorphologyCodes page).
STEMS = {
    "H": dict(zip("qNpPhHtoOrmMkKQlLfDjiucvwyz",
                  "Qal Niphal Piel Pual Hiphil Hophal Hithpael Polel Polal Hithpolel Poel Poal Palel "
                  "Pulal Qal_passive Pilpel Polpal Hithpalpel Nithpael Pealal Pilel Hothpaal Tiphil "
                  "Hishtaphel Nithpalel Nithpoel Hithpoel".split())),
    "A": dict(zip("qQupPMahseHitvwozrfbcmlLOG",
                  "Peal Peil Hithpeel Pael Ithpaal Hithpaal Aphel Haphel Saphel Shaphel Hophal Ithpeel "
                  "Hishtaphel Ishtaphel Hithaphel Polel Ithpoel Hithpolel Hithpalpel Hephal Tiphel Poel "
                  "Palpel Ithpalpel Ithpolel Ittaphal".split())),
}
FORMS = {
    "p": "Perfect", "q": "Perfect",
    "i": "Imperfect", "w": "Imperfect", "h": "Imperfect", "j": "Imperfect",
    "v": "Imperative",
    "a": "Infinitive", "c": "Infinitive",
    "r": "Participle", "s": "Participle",
}


def kjv_verses(folder):
    """The Old Testament verses that tag a word, in order: a list of (Strong's numbers, codes)."""
    read = lambda name: open(os.path.join(folder, name), "rb").read()
    blocks, index, data = read("ot.bzs"), read("ot.bzv"), read("ot.bzz")
    held, text = None, b""
    for i in range(len(index) // 10):
        block, start, length = struct.unpack_from("<IIH", index, i * 10)
        if not length:
            continue
        if block != held:
            offset, size, _ = struct.unpack_from("<III", blocks, block * 12)
            held, text = block, zlib.decompress(data[offset : offset + size])
        verse = text[start : start + length].decode("utf-8", "replace")
        if "strong:H" not in verse:
            continue
        words = []
        for attributes in re.findall(r"<w ([^>]*)>", verse):
            codes = [int(c) for c in re.findall(r"strongMorph:TH(\d+)", attributes)]
            numbers = [int(n) for n in re.findall(r"strong:H0*(\d+)", attributes)]
            if codes:
                words.append((numbers, codes))
        yield words


def hebrew_verses(folder):
    """The verses of the Hebrew Bible: Strong's number of each verb to its (language, stem, form)."""
    for book in BOOKS:
        for verse in ET.parse(os.path.join(folder, "wlc", book + ".xml")).iter(NS + "verse"):
            verbs = collections.defaultdict(list)
            for word in verse.iter(NS + "w"):
                morph = word.get("morph") or " "
                for lemma, part in zip((word.get("lemma") or "").split("/"), morph[1:].split("/")):
                    number = re.match(r"\d+", lemma)
                    if number and part.startswith("V") and len(part) >= 3:
                        verbs[int(number[0])].append((morph[0], part[1], part[2]))
            yield verbs


def tally(kjv, hebrew):
    """For each code, how often each (language, stem, form) stands where it is used."""
    found = collections.defaultdict(collections.Counter)
    for k, words in enumerate(kjv):
        if not words:
            continue
        # The two number some verses differently: take the nearby verse that has the most of
        # this verse's verbs.
        near = range(max(0, k - 80), min(len(hebrew), k + 81))
        score = {x: sum(n in hebrew[x] for numbers, _ in words for n in set(numbers)) for x in near}
        for numbers, codes in words:
            if len(codes) != 1:
                continue
            hits = [x for x in near if any(n in hebrew[x] for n in numbers)]
            if not hits:
                continue
            best = max(hits, key=lambda x: (score[x], -abs(x - k)))
            verbs = [v for n in numbers for v in hebrew[best].get(n, [])]
            if len(verbs) == 1:
                language, stem, form = verbs[0]
                if form in FORMS:
                    found[codes[0]][(language, stem, form)] += 1
    return found


def rows(found):
    out = {}
    for code, seen in found.items():
        total = sum(seen.values())
        grouped = collections.Counter()
        for (language, stem, form), n in seen.items():
            grouped[(language, stem, FORMS[form])] += n
        (language, stem, form), count = grouped.most_common(1)[0]
        if total < 3 or count * 5 < total * 4 or stem not in STEMS[language]:
            continue
        row = {"stem": STEMS[language][stem].replace("_", " "), "form": form}
        if form == "Participle":
            active = seen[(language, stem, "r")]
            passive = seen[(language, stem, "s")]
            # Only the Qal has a number for each voice.
            if stem == "q" and active + passive:
                row["form"] = "Participle active" if active >= passive else "Participle passive"
        if language == "A":
            row["language"] = "Aramaic"
        out[str(code)] = row
    return out


def main():
    if len(sys.argv) != 4:
        sys.exit(__doc__)
    module, morphhb, out = sys.argv[1:]
    hebrew = list(hebrew_verses(morphhb))
    codes = rows(tally(list(kjv_verses(module)), hebrew))
    doc = {
        "source": "Stems and forms from the Open Scriptures Hebrew Bible, by the Open Scriptures Hebrew Bible Project",
        "link": "https://github.com/openscriptures/morphhb",
        "licence": "CC BY 4.0, https://creativecommons.org/licenses/by/4.0/",
        "changes": "Matched by tools/morphology/verb_numbers.py to the verb numbers of the CrossWire KJV module; only the number, stem and form are kept, with the Strong's numbers of verbs.",
        "codes": {k: codes[k] for k in sorted(codes, key=int)},
        "verbs": sorted({number for verse in hebrew for number in verse}),
    }
    path = os.path.join(out, "morphology-verbs.json")
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        json.dump(doc, f, ensure_ascii=False, separators=(",", ":"))
        f.write("\n")
    print("morphology-verbs.json: %d codes, %d bytes" % (len(codes), os.path.getsize(path)))


if __name__ == "__main__":
    main()
