#!/usr/bin/env python3
"""Turn the raw Java dumps (module text included) into the committed golden files.

Committed files never hold module text: values longer than 64 characters become
"sha256:<hex of UTF-8>", and verse or entry results become lengths and hashes.

Usage: make_golden.py <java-out-dir> <golden-dir>
"""
import hashlib, json, sys, os

BUILT_IN = {"ot1nt2"}  # a devotion module JSword ships inside its jar; it is not in mods.d

SKIP_PROPS = {  # JSword shows a display value, or a location, instead of the file value
    "Lang", "Category", "GlossaryFrom", "GlossaryTo", "IndexStatus",
    "LibraryURI", "LibraryURL", "LocationURI", "LocationURL",
}

def short(v):
    if len(v) <= 64:
        return v
    return "sha256:" + hashlib.sha256(v.encode("utf-8")).hexdigest()

def conf(out, gold):
    rows = []
    for line in open(os.path.join(out, "conf.jsonl"), encoding="utf-8"):
        d = json.loads(line)
        if d["id"] in BUILT_IN:
            continue
        props = {k: short(v) for k, v in sorted(d["props"].items()) if k not in SKIP_PROPS}
        rows.append({"id": d["id"], "props": props})
    with open(os.path.join(gold, "conf.jsonl"), "w", encoding="utf-8") as f:
        for r in rows:
            f.write(json.dumps(r, ensure_ascii=False, sort_keys=True) + "\n")

def modules(out, gold):
    with open(os.path.join(gold, "modules.jsonl"), "w", encoding="utf-8") as f:
        for line in open(os.path.join(out, "modules.jsonl"), encoding="utf-8"):
            if json.loads(line)["id"] not in BUILT_IN:
                f.write(line)

def verses(out, gold):
    """Per module: a roll-up hash over every entry, plus counts and a sample of entries."""
    summary = {}
    for name in sorted(os.listdir(out)):
        if not name.endswith(".verses.jsonl"):
            continue
        mod = name[: -len(".verses.jsonl")]
        if mod in BUILT_IN:
            continue
        roll = hashlib.sha256()
        n = empty = errors = 0
        sample = []
        for line in open(os.path.join(out, name), encoding="utf-8"):
            d = json.loads(line)
            roll.update(f'{d["ref"]}\t{d["len"]}\t{d["sha256"]}\t{d.get("error","")}\n'.encode("utf-8"))
            if d["len"] == 0:
                empty += 1
            if "error" in d:
                errors += 1
            if n % 401 == 0:
                sample.append({"ref": d["ref"], "len": d["len"], "sha256": d["sha256"]})
            n += 1
        summary[mod] = {"entries": n, "empty": empty, "errors": errors, "rollup_sha256": roll.hexdigest(), "sample": sample}
    with open(os.path.join(gold, "entries.json"), "w", encoding="utf-8") as f:
        json.dump(summary, f, ensure_ascii=False, indent=1, sort_keys=True)
        f.write("\n")

if __name__ == "__main__":
    out, gold = sys.argv[1], sys.argv[2]
    os.makedirs(gold, exist_ok=True)
    conf(out, gold)
    modules(out, gold)
    verses(out, gold)
