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

def osis(out, gold):
    """Per OSIS Bible module: a roll-up hash of the structure of every verse that parsed as plain
    XML, the list of verses JSword had to repair, and a sample with the full structure string
    (element names, attribute names and text lengths: no module text)."""
    summary = {}
    d = os.path.join(out, "osis")
    for name in sorted(os.listdir(d)):
        if not name.endswith(".osis.jsonl"):
            continue
        mod = name[: -len(".osis.jsonl")]
        roll = hashlib.sha256()
        n = 0
        repaired = []
        sample = []
        for line in open(os.path.join(d, name), encoding="utf-8"):
            v = json.loads(line)
            if not v["strict"]:
                repaired.append(v["ref"])
                continue
            sig_hash = hashlib.sha256(v["sig"].encode("utf-8")).hexdigest()
            roll.update("\t".join([v["ref"], str(v["words"]), str(v["strongs"]), str(v["morphs"]), str(v["elements"]), str(v["texts"]), v["text_sha256"], sig_hash]).encode("utf-8") + b"\n")
            if n % 701 == 0:
                sample.append({k: v[k] for k in ("ref", "words", "strongs", "morphs", "elements", "texts", "text_sha256", "sig")})
            n += 1
        summary[mod] = {"strict_verses": n, "repaired_refs": repaired, "rollup_sha256": roll.hexdigest(), "sample": sample}
    with open(os.path.join(gold, "osis.json"), "w", encoding="utf-8") as f:
        json.dump(summary, f, ensure_ascii=False, indent=1, sort_keys=True)
        f.write("\n")

def entrydoc(out, gold):
    """Per dictionary module: for every entry, the length and hash of the text JSword's filter
    makes of it and, when the filter is the plain-text one, the structure (no module text)."""
    summary = {}
    d = os.path.join(out, "entrydoc")
    for name in sorted(os.listdir(d)):
        if not name.endswith(".entrydoc.jsonl"):
            continue
        mod = name[: -len(".entrydoc.jsonl")]
        entries = []
        for line in open(os.path.join(d, name), encoding="utf-8"):
            v = json.loads(line)
            entries.append({k: v[k] for k in ("key", "structure", "text_len", "text_sha256", "bare_sha256", "sig")})
        summary[mod] = {"entries": entries}
    with open(os.path.join(gold, "entrydoc.json"), "w", encoding="utf-8") as f:
        json.dump(summary, f, ensure_ascii=False, indent=1, sort_keys=True)
        f.write("\n")

def thml(out, gold):
    """Per ThML commentary: for every entry, the references JSword's filter makes (no module text)
    and the hash of the entry's text."""
    summary = {}
    d = os.path.join(out, "thml")
    for name in sorted(os.listdir(d)):
        if not name.endswith(".thml.jsonl"):
            continue
        mod = name[: -len(".thml.jsonl")]
        entries = []
        for line in open(os.path.join(d, name), encoding="utf-8"):
            v = json.loads(line)
            v["text_sha256"] = hashlib.sha256(v.pop("text").encode("utf-8")).hexdigest()
            entries.append(v)
        summary[mod] = entries
    with open(os.path.join(gold, "thml.json"), "w", encoding="utf-8") as f:
        json.dump(summary, f, ensure_ascii=False, indent=1, sort_keys=True)
        f.write("\n")

def mapping(out, gold):
    """Per ordered pair of versification systems: counts, a roll-up hash over the mapping of every
    verse, and a few verses whose mapping changes them (reference and result: no module text)."""
    pairs = {}
    for line in open(os.path.join(out, "map.jsonl"), encoding="utf-8"):
        d = json.loads(line)
        changed = d.pop("changed")
        step = max(1, len(changed) // 5)
        d["sample"] = changed[::step][:5]
        d["changed"] = len(changed)
        pairs[d["src"] + ">" + d["tgt"]] = {k: d[k] for k in ("verses", "same", "empty", "errors", "phantom", "changed", "rollup_sha256", "sample")}
    with open(os.path.join(gold, "mapping.json"), "w", encoding="utf-8") as f:
        json.dump(pairs, f, ensure_ascii=False, indent=0, sort_keys=True)
        f.write("\n")

if __name__ == "__main__":
    out, gold = sys.argv[1], sys.argv[2]
    os.makedirs(gold, exist_ok=True)
    conf(out, gold)
    modules(out, gold)
    verses(out, gold)
    if os.path.isdir(os.path.join(out, "osis")):
        osis(out, gold)
    if os.path.isdir(os.path.join(out, "entrydoc")):
        entrydoc(out, gold)
    if os.path.isdir(os.path.join(out, "thml")):
        thml(out, gold)
    if os.path.exists(os.path.join(out, "map.jsonl")):
        mapping(out, gold)
