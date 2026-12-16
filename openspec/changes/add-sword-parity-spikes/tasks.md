# Tasks

## 1. Test data and golden script

- [x] 1.1 Choose the test modules and record their sources and licences in the change folder. Verify: each module is listed with a licence or a fetch URL. (Recorded in the findings page, `docs/content/docs/research/sword-spikes.mdx`.)
- [x] 1.2 Write a script that builds Java JSword and records, for each module, the parsed configuration and the raw text of a sampled set of verses. Verify: running the script twice gives identical output files. (Script: `tools/golden`; checked.)

## 2. rsword_chirho comparison

- [x] 2.1 Read the same modules and verses with `rsword_chirho`. Verify: a comparison report lists every difference, or states there are none.
- [x] 2.2 Find and record the crate's licence and repository. Verify: the findings note names both, or says they could not be found.
- [x] 2.3 Update ADR 0005 with the result. Verify: the ADR status is Accepted, Rejected or still Proposed, with the reason.

## 3. Tantivy spike

- [x] 3.1 Index one Bible with Strong's data. Verify: index build time and size are recorded.
- [ ] 3.2 Query Greek words with and without accents, and by Strong's number. Verify: results are listed next to the Java JSword result sets. (Done against a brute-force scan, not JSword's Lucene search, so left open.)
- [ ] 3.3 Build the spike for the iOS and Android targets. Verify: the build result is recorded. (Type-check passes for both targets; a real build needs the Android NDK and a Mac, so left open.)
- [x] 3.4 Update ADR 0004 with the result. Verify: the ADR status is Accepted, Rejected or still Proposed, with the reason.
