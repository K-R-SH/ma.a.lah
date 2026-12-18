# Golden data from Java JSword

`Golden.java` dumps what Java JSword reads from a SWORD module root, as the reference for the Rust port. For each module it writes one JSON line per verse or entry (reference, length, SHA-256 and the raw text) to `<out>/<module>.verses.jsonl`, plus `<out>/modules.jsonl` with the module's category, language, driver, versification, source type, compression and features. A module that JSword cannot read gets a `jsword_failure` line instead.

Running it twice on the same input gives byte-identical files.

Two more programs sit beside it. `ConfDump.java` prints selected parsed configuration values per module, to compare with another reader. `Search.java` builds JSword's own Lucene index for a module and prints the verses each query finds (queries `t:<words>` or `s:<G1234>`); run it with `-Duser.home=<empty dir>` and a UTF-8 locale so the index goes to a scratch folder and Greek and Hebrew arguments survive.

## Build and run

1. Clone the `jsword-stepbible-2026Q1` branch of `STEPBible/jsword`.
2. In `pom.xml`, remove the `crosswire.org` repository (it is not needed, and may not be reachable) and set `maven-compiler-plugin.version` to `3.11.0`. Then run `mvn -DskipTests package` and `mvn dependency:build-classpath -Dmdep.outputFile=cp.txt`.
3. Compile and run, with a module root that holds `mods.d` and `modules`:

```sh
CP=path/to/jsword-1.6.8-SNAPSHOT.jar:$(cat cp.txt)
javac -cp "$CP" -d cls Golden.java
java -cp "cls:$CP" Golden /path/to/module-root /path/to/out
```

Java is needed only for this script, not for normal development. Do not commit module files or the output: some modules are not redistributable (see [SWORD parity and search spikes](/docs/research/sword-spikes)).

## The M1 golden programs

All of them are built and run like `Golden.java`, and `make_golden.py <java-out> crates/jsword-rs/tests/golden` turns their raw output into the committed golden files (hashes, counts and short samples; never module text).

| Program | Output | Golden file | Needs modules |
|---|---|---|---|
| `Golden.java` | every verse and entry as raw text | `entries.json`, `modules.jsonl` | yes |
| `ConfGolden.java` | parsed configuration of every module | `conf.jsonl` | yes |
| `OsisDump.java` | structure of JSword's normalised OSIS per verse | `osis.json` | yes (OSIS Bibles) |
| `KeyCorpus.java` | parsing and printing of a corpus of references | `refs.tsv` | no |
| `MapDump.java` | every verse mapped into every other system | `mapping.json` | no |
| `V11nDump.java` | the 19 versification systems | `crates/jsword-rs/data/versifications.json` | no |

`refs.tsv` is both input and answer: the first two columns of each line (system, reference) are the corpus, the rest is what JSword printed. To extend the corpus, add lines with only the first two columns to a file and run `KeyCorpus` on it.

The Rust side reads module files from the folder named by `JSWORD_RS_MODULES`; set `JSWORD_RS_REQUIRE_GOLDEN=1` to make a missing folder an error instead of a skip.
