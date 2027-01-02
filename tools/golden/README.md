# Golden data from Java JSword

`Golden.java` dumps what Java JSword reads from a SWORD module root, as the reference for the Rust port. For each module it writes one JSON line per verse or entry (reference, length, SHA-256 and the raw text) to `<out>/<module>.verses.jsonl`, plus `<out>/modules.jsonl` with the module's category, language, driver, versification, source type, compression and features. A module that JSword cannot read gets a `jsword_failure` line instead.

Running it twice on the same input gives byte-identical files.

Two more programs sit beside it. `ConfDump.java` prints selected parsed configuration values per module, to compare with another reader. `Search.java` builds JSword's own Lucene index for a module and prints the verses each query finds (queries `t:<words>`, `p:<phrase>` or `s:<G1234 ...>`); run it with `-Duser.home=<empty dir>` and a UTF-8 locale so the index goes to a scratch folder and Greek and Hebrew arguments survive.

## Build and run

1. Clone the `jsword-stepbible-2026Q1` branch of `STEPBible/jsword`.
2. In `pom.xml`, remove the `crosswire.org` repository (it is not needed, and may not be reachable) and set `maven-compiler-plugin.version` to `3.11.0`. Then run `mvn -DskipTests package` and `mvn dependency:build-classpath -Dmdep.outputFile=cp.txt`.
3. Compile and run, with a module root that holds `mods.d` and `modules`:

```sh
CP=path/to/jsword-1.6.8-SNAPSHOT.jar:$(cat cp.txt)
javac -cp "$CP" -d cls Golden.java
java -cp "cls:$CP" Golden /path/to/module-root /path/to/out
```

Java is needed only for this script, not for normal development. Do not commit complete module files or the raw output (it holds module text): some modules are not redistributable (see [SWORD parity and search spikes](/docs/research/sword-spikes)). The only module files in the repository are the small fixtures described below.

## The M1 golden programs

All of them are built and run like `Golden.java`, and `make_golden.py <java-out> crates/jsword-rs/tests/golden` turns their raw output into the committed golden files (hashes, counts and short samples; never module text).

| Program | Output | Golden file | Needs modules |
|---|---|---|---|
| `Golden.java` | every verse and entry as raw text | `entries.json`, `modules.jsonl` | yes |
| `ConfGolden.java` | parsed configuration of every module | `conf.jsonl` | yes |
| `OsisDump.java` | structure of JSword's normalised OSIS per verse; text and structure of every dictionary entry | `osis.json`, `entrydoc.json` | yes (OSIS Bibles, dictionaries) |
| `ThmlDump.java` | references and text of every entry of a ThML commentary | `fixtures/thml.json` | yes (TSK) |
| `KeyCorpus.java` | parsing and printing of a corpus of references | `refs.tsv` | no |
| `MapDump.java` | every verse mapped into every other system | `mapping.json` | no |
| `V11nDump.java` | the 19 versification systems | `crates/jsword-rs/data/versifications.json` | no |

`refs.tsv` is both input and answer: the first two columns of each line (system, reference) are the corpus, the rest is what JSword printed. To extend the corpus, add lines with only the first two columns to a file and run `KeyCorpus` on it.

## The interlinear recording

`InterlinearDump.java` records what STEP's own `InterlinearProviderImpl` puts under each tagged word of the fixture chapters, as one hash for each verse. `crates/step-core/tests/interlinear_golden.rs` compares the core with it. It needs a checkout of `STEPBible/step` besides the JSword build above; `step-stubs/` stands in for the few classes of STEP that the matching reaches into (there is no lexicon, so no gloss is recorded).

```sh
S=path/to/step/step-core/src/main/java/com/tyndalehouse/step/core
javac -cp "$CP" -d cls InterlinearDump.java $(find step-stubs -name '*.java') \
  $S/utils/StringUtils.java $S/xsl/InterlinearProvider.java $S/xsl/MultiInterlinearProvider.java \
  $S/xsl/impl/{InterlinearProviderImpl,MultiInterlinearProviderImpl,DualKey,Word}.java
java -Dfile.encoding=UTF-8 -cp "cls:$CP" InterlinearDump ../../crates/jsword-rs/tests/fixtures \
  ../../crates/step-core/tests/golden/interlinear.jsonl
```

## The augmented Strong's recording

`AugmentDump.java` records the letters STEP's JSword adds to the Strong's numbers of a verse, for every verse STEP's table lists, with made-up text (no module text). `crates/step-core/tests/golden/augmented.tsv` is a sample of it. Besides the JSword build it needs a checkout of `STEPBible/step`, and a module root with `ASV` and a copy of its conf renamed `[LXX_th]`.

```sh
D=path/to/step/step-core-data/src/main/resources
javac -cp "$CP" -d cls AugmentDump.java $(find step-stubs -name '*.java') \
  $S/service/StrongAugmentationService.java $S/service/impl/StrongAugmentationServiceImpl.java
java -cp "cls:$CP:$D" AugmentDump /path/to/module-root \
  $D/com/tyndalehouse/step/core/data/create/augmentedStrongs/augmented_strongs.txt /tmp/work all.tsv 1
# check every verse, then put the sample back
cp all.tsv ../../crates/step-core/tests/golden/augmented.tsv
cargo test -p step-core --lib the_letters_are_those
git checkout ../../crates/step-core/tests/golden/augmented.tsv
```

## Fixtures and the full run

The Rust tests that read modules run in two ways.

- **Fixtures (the default, and what CI runs).** They read `crates/jsword-rs/tests/fixtures`: a few chapters of modules that may be redistributed, and synthetic modules (see its README). The answers are in `crates/jsword-rs/tests/golden/fixtures`. To record them, run `Golden`, `ConfGolden` and `OsisDump` on the fixtures folder and then `make_golden.py <java-out> crates/jsword-rs/tests/golden/fixtures`.
- **Complete modules.** Set `JSWORD_RS_MODULES` to a folder with the complete modules; the tests then read those and compare with `crates/jsword-rs/tests/golden`. This is the check against the real data, run on a developer's machine before a release.

To compare a complete commentary, set `JSWORD_RS_THML` to the `<module>.thml.jsonl` that `ThmlDump` wrote from it, as `tests/golden_thml.rs` says.

A pull request that changes `tests/golden` or `tests/fixtures` must also add a line to `crates/jsword-rs/tests/golden/CHANGES.md`; CI runs `check_golden_note.sh` to enforce it.
