#!/usr/bin/env python3
"""Pack a list of verses related by meaning into the file `step-core` reads.

    python3 tools/related/build.py <list.json> crates/step-core/data

The list is plain JSON, a reference and its related references in NRSV numbering
(`{"Gen.1.1": ["Gen.2.4", "Heb.1.10"]}`), so that another model's output can take its place.
The one in the app is STEP's,
`step-core/src/main/resources/com/tyndalehouse/step/core/data/create/related-verses/bible_semantic_export_minified.json`.

The output is `related-meaning.bin.gz`; the same list gives the same bytes. It holds the number of
verses as a 32-bit number, each reference on a line of its own, and then for each of them the
number of its related verses (one byte) and their places in the lines (16 bits each), all little
endian.
"""
import gzip
import json
import os
import struct
import sys


def main():
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    source, out = sys.argv[1:]
    with open(source, encoding="utf-8") as f:
        lists = json.load(f)
    refs = list(lists)
    if len(refs) > 0x10000:
        sys.exit("more verses than 16 bits can count")
    place = {ref: i for i, ref in enumerate(refs)}
    data = bytearray(struct.pack("<I", len(refs)))
    data += "".join(ref + "\n" for ref in refs).encode("ascii")
    for ref in refs:
        related = lists[ref]
        unknown = [r for r in related if r not in place]
        if unknown or len(related) > 255:
            sys.exit("%s: a list this script cannot pack %s" % (ref, unknown[:3]))
        data += struct.pack("<B%dH" % len(related), len(related), *(place[r] for r in related))
    target = os.path.join(out, "related-meaning.bin.gz")
    with open(target, "wb") as f:
        with gzip.GzipFile(filename="", mode="wb", fileobj=f, mtime=0, compresslevel=9) as z:
            z.write(data)
    print("%s: %d verses, %d bytes (%d unpacked)"
          % (os.path.basename(target), len(refs), os.path.getsize(target), len(data)))


if __name__ == "__main__":
    main()
