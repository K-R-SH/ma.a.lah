#!/usr/bin/env python3
"""Count Java and JavaScript lines in JSword and STEP and group them by the plan.

Usage: count.py JSWORD_CLONE [STEP_CLONE]
The JSword clone should be the jsword-stepbible-2026Q1 branch. The groups are the
proposed plan from docs/architecture/port-map.mdx and docs/inventory/cut-list.mdx.
Numbers are lines of source, blank lines and comments included.
"""
import os
import sys
from collections import OrderedDict


def lines(path):
    try:
        with open(path, encoding="utf-8", errors="replace") as f:
            return sum(1 for _ in f)
    except OSError:
        return 0


def files(root, ext, skip=()):
    for d, dirs, names in os.walk(root):
        dirs[:] = [x for x in dirs if x not in ("node_modules", ".git")]
        for n in names:
            p = os.path.join(d, n)
            if n.endswith(ext) and not any(s in p for s in skip):
                yield p


def total(root, ext, skip=()):
    return sum(lines(p) for p in files(root, ext, skip))


def own(root):
    return sum(lines(os.path.join(root, n)) for n in os.listdir(root) if n.endswith(".java"))


def jsword(base):
    j = os.path.join(base, "src/main/java")
    cw = os.path.join(j, "org/crosswire")
    js = os.path.join(cw, "jsword")
    b = os.path.join(js, "book")
    g = OrderedDict()
    g["Ported in M1 (done)"] = OrderedDict([
        ("book/sword (module reading)", total(os.path.join(b, "sword"), ".java")),
        ("versification", total(os.path.join(js, "versification"), ".java")),
        ("passage", total(os.path.join(js, "passage"), ".java")),
        ("book core, basic, study and the OSIS filter (TEI uses the same filter)",
         own(b) + total(os.path.join(b, "basic"), ".java") + total(os.path.join(b, "study"), ".java")
         + own(os.path.join(b, "filter")) + total(os.path.join(b, "filter/osis"), ".java")),
    ])
    g["Ported in M2 and M3"] = OrderedDict([
        ("plain text filter (M2)", total(os.path.join(b, "filter/plaintext"), ".java")),
        ("ThML filter (M3)", total(os.path.join(b, "filter/thml"), ".java")),
        ("book/install (download and install, M3)", total(os.path.join(b, "install"), ".java")),
    ])
    g["Replaced by a library"] = OrderedDict([
        ("index (Lucene, query, search) -> Tantivy", total(os.path.join(js, "index"), ".java")),
        ("org.crosswire.common (util, xml, diff, config, ...) -> std and crates", total(os.path.join(cw, "common"), ".java")),
    ])
    g["Deferred"] = OrderedDict([
        ("book/readings (daily readings)", total(os.path.join(b, "readings"), ".java")),
        ("GBF filter (no chosen module uses it)", total(os.path.join(b, "filter/gbf"), ".java")),
    ])
    g["Not needed"] = OrderedDict([
        ("bridge (Java facade)", total(os.path.join(js, "bridge"), ".java")),
        ("examples (become tests)", total(os.path.join(js, "examples"), ".java")),
        ("messages, locale, util, licence headers",
         own(js) + total(os.path.join(js, "internationalisation"), ".java") + total(os.path.join(js, "util"), ".java")
         + total(os.path.join(j, "gnu"), ".java")),
    ])
    return g, total(j, ".java")


DEFER_SVC = ("VocabularyServiceImpl", "TimelineServiceImpl", "TranslationTipsServiceImpl", "AnalysisServiceImpl")
DROP_SVC = ("UserServiceImpl", "SupportRequestServiceImpl", "AppManagerImpl", "SwingServiceImpl")


def step(base):
    core = os.path.join(base, "step-core/src/main/java/com/tyndalehouse/step/core")
    svc = os.path.join(core, "service")
    impl = os.path.join(svc, "impl")
    defer = sum(lines(os.path.join(impl, n + ".java")) for n in DEFER_SVC)
    drop = sum(lines(os.path.join(impl, n + ".java")) for n in DROP_SVC)
    keep_impl = own(impl) - defer - drop
    web = os.path.join(base, "step-web/src/main")
    wj = os.path.join(web, "java/com/tyndalehouse/step")
    webapp = os.path.join(web, "webapp")
    js = os.path.join(webapp, "js")
    skip = ("/libs/", "/test/", ".min.js")
    allfiles = [p for p in files(webapp, ".js", skip)]
    def pick(*keys):
        return sum(lines(p) for p in allfiles if any(k in p for k in keys))
    gen, chrono = pick("J_Genealogy"), pick("J_Chronology")
    framework = pick("J_AppsJs/J_Framework", "J_Apps/J_Lib")
    guide = pick("J_UserGuide")
    timeline = pick("js/timeline.js")
    jq = pick("jquery-extensions", "lexicon_feedback.js")
    rest = sum(lines(p) for p in allfiles) - gen - chrono - framework - guide - timeline - jq
    g = OrderedDict()
    g["Reimplemented (behaviour kept)"] = OrderedDict([
        ("step-core services: search, suggestions, lexicon, modules, notes, ...",
         keep_impl + total(os.path.join(svc, "search"), ".java") + total(os.path.join(svc, "impl/suggestion"), ".java")
         + total(os.path.join(svc, "jsword"), ".java") + total(os.path.join(svc, "helpers"), ".java")),
        ("step-core language utilities (Hebrew, transliteration)", total(os.path.join(core, "utils/language"), ".java")),
        ("step-core models (become Rust and TypeScript types)", total(os.path.join(core, "models"), ".java")),
        ("front end: reader, search, colour coding, copy, menus (becomes React)", rest),
    ])
    g["Replaced by a library or design"] = OrderedDict([
        ("step-core data (Lucene entity indexes) -> Tantivy", total(os.path.join(core, "data"), ".java")),
        ("step-core xsl -> document tree", total(os.path.join(core, "xsl"), ".java")),
        ("step-core service interfaces, guice, exceptions, other utils",
         own(svc) + total(os.path.join(core, "guice"), ".java") + total(os.path.join(core, "exceptions"), ".java")
         + total(os.path.join(core, "utils"), ".java") - total(os.path.join(core, "utils/language"), ".java")),
        ("step-web REST controllers and framework -> Tauri commands",
         total(os.path.join(wj, "rest"), ".java") + total(os.path.join(wj, "models"), ".java")),
    ])
    g["Deferred"] = OrderedDict([
        ("services: vocabulary, timeline, translation tips, analysis", defer),
        ("Genealogy app", gen), ("Chronology app", chrono),
        ("timeline view", timeline), ("mini-app framework used by those apps", framework),
    ])
    g["Dropped"] = OrderedDict([
        ("services: users, support, app manager, Swing", drop),
        ("step-web JSPs and Guice wiring", total(os.path.join(wj, "jsp"), ".java") + total(os.path.join(wj, "guice"), ".java")),
        ("jQuery extensions and feedback form", jq),
        ("step-server, step-tools (server and build tooling)",
         total(os.path.join(base, "step-server"), ".java") + total(os.path.join(base, "step-tools"), ".java")),
    ])
    g["Not yet assigned"] = OrderedDict([("in-app user guide and its editor", guide)])
    return g


def show(title, g):
    tot = sum(v for grp in g.values() for v in grp.values())
    print("## " + title + " (%d lines)" % tot)
    for name, grp in g.items():
        s = sum(grp.values())
        print("%-38s %7d  %5.1f%%" % (name, s, 100.0 * s / tot))
        for k, v in grp.items():
            print("    %-72s %7d" % (k, v))
    print()
    return tot


if __name__ == "__main__":
    jg, jtotal = jsword(sys.argv[1])
    t = show("JSword", jg)
    print("(all main Java: %d, grouped: %d)\n" % (jtotal, t))
    if len(sys.argv) > 2:  # the STEP clone is optional: its groups do not change when JSword's do
        show("STEP", step(sys.argv[2]))
