#!/usr/bin/env python3
"""Make the table of Nave's Topical Bible from STEP's text file.

    python3 tools/subjects/build.py <STEPBible/step checkout> crates/step-core/data

Writes `nave.tsv.gz`, one subheading a line: the topic, the subheading, its references and the
topics STEP says to see also, separated by tabs. References are in KJV numbering, as
`Book.chapter` or `Book.chapter.first[-last]`, separated by spaces. A reference that cannot be
read, or names a verse the KJV lacks, is left out and listed; so is a subheading left with neither
a reference nor a topic to see.
"""
import gzip
import json
import os
import re
import sys

SOURCE = "step-core-data/src/main/resources/com/tyndalehouse/step/core/data/create/nave/nave.txt"
VERSIFICATIONS = "crates/jsword-rs/data/versifications.json"
BOOKS = dict(
    pair.split("=")
    for pair in (
        "Gen=Gen Exo=Exod Lev=Lev Num=Num Deu=Deut Jos=Josh Jdg=Judg Ruth=Ruth 1Sa=1Sam "
        "2Sa=2Sam 1Ki=1Kgs 2Ki=2Kgs 1Ch=1Chr 2Ch=2Chr Ezr=Ezra Neh=Neh Est=Esth Job=Job "
        "Psa=Ps Pro=Prov Ecc=Eccl Son=Song Isa=Isa Jer=Jer Lam=Lam Eze=Ezek Dan=Dan Hos=Hos "
        "Joe=Joel Amo=Amos Oba=Obad Jon=Jonah Mic=Mic Nah=Nah Hab=Hab Zep=Zeph Hag=Hag "
        "Zec=Zech Mal=Mal Mat=Matt Mar=Mark Luk=Luke Joh=John Act=Acts Rom=Rom 1Co=1Cor "
        "2Co=2Cor Gal=Gal Eph=Eph Phi=Phil Col=Col 1Th=1Thess 2Th=2Thess 1Ti=1Tim 2Ti=2Tim "
        "Tit=Titus Phm=Phlm Heb=Heb Jam=Jas 1Pe=1Pet 2Pe=2Pet 1Jo=1John 2Jo=2John "
        "3Jo=3John Jud=Jude Rev=Rev"
    ).split()
)
# A book, then a chapter and perhaps verses. STEP writes a few with a space, or `Ps Psa.84`.
REFERENCE = re.compile(r"(?:Ps )?([1-3]?[A-Za-z]+)[. ](\d+)(?::([\d, -]+))?")
VERSES = re.compile(r"(\d+)(?:-(\d+))?")


def kjv():
    """The last verse of each chapter of each book of the KJV."""
    with open(VERSIFICATIONS, encoding="utf-8") as f:
        system = next(s for s in json.load(f)["systems"] if s["name"] == "KJV")
    return {b["osis"]: b["last"] for t in ("ot", "nt") for b in system[t]}


def ranges(text, last):
    """The ranges of one reference, or None when it cannot be read."""
    found = REFERENCE.fullmatch(text)
    if not found or found[1] not in BOOKS:
        return None
    book, chapter = BOOKS[found[1]], int(found[2])
    chapters = last[book]
    if not 1 <= chapter <= len(chapters):
        return None
    if found[3] is None:
        return [f"{book}.{chapter}"]
    out = []
    for item in found[3].split(","):
        verses = VERSES.fullmatch(item.strip())
        if not verses:
            return None
        first, end = int(verses[1]), int(verses[2] or verses[1])
        if not 1 <= first <= end <= chapters[chapter - 1]:
            return None
        out.append(f"{book}.{chapter}.{first}" + (f"-{end}" if end > first else ""))
    return out


def entries(text):
    """Each record of the file as a dict of its fields."""
    record = {}
    for line in text.splitlines():
        # STEP starts one line with a tab.
        line = line.lstrip()
        if line.startswith("="):
            if record:
                yield record
            record = {}
        elif line.startswith("@"):
            name, _, value = line.partition("\t")
            record[name.rstrip("=")[1:]] = " ".join(value.split())
    if record:
        yield record


def main(step, out):
    last = kjv()
    with open(os.path.join(step, SOURCE), encoding="ascii") as f:
        text = f.read()
    rows, dropped = [], []
    for e in entries(text):
        topic, heading = e.get("EntryRoot", ""), e.get("FullHeader", "")
        refs = []
        for part in filter(None, (p.strip() for p in e.get("References", "").split(";"))):
            read = ranges(part, last)
            if read is None:
                dropped.append(f"{topic}: {part}")
            else:
                refs += read
        see = [s.strip() for s in e.get("SeeAlternate", "").split(";") if s.strip()]
        if not topic or not (refs or see):
            dropped.append(f"{topic}: {heading} (nothing to show)")
            continue
        rows.append("\t".join([topic, heading, " ".join(refs), ";".join(see)]))
    # No file name or time in the header, so that the same input gives the same bytes.
    with open(os.path.join(out, "nave.tsv.gz"), "wb") as f:
        with gzip.GzipFile(filename="", mode="wb", fileobj=f, mtime=0) as z:
            z.write("".join(row + "\n" for row in rows).encode("ascii"))
    print(f"{len(rows)} subheadings of {len({r.split(chr(9))[0] for r in rows})} topics")
    print(f"left out: {len(dropped)}")
    print("\n".join(dropped))


if __name__ == "__main__":
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    main(sys.argv[1], sys.argv[2])
