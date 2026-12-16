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
