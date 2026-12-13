# Proposal

## Why

Two decisions are still open and affect M1 and M2: whether the existing Rust crate `rsword_chirho` is accurate enough to learn from or build on (ADR 0005), and whether Tantivy can handle Greek, Hebrew and Strong's search and run on mobile (ADR 0004). Short experiments answer both before more is built.

## What Changes

- Choose a first set of test modules and a script that records golden output from Java JSword.
- Compare `rsword_chirho` output with the golden output on those modules.
- Index one Bible with Tantivy and test accent-insensitive Greek search and Strong's number search.
- Record the findings and update ADRs 0004 and 0005.

No production code is produced. The experiments are throw-away, and only the golden-generation script and the findings are kept.

Out of scope: any UI, any decision about web builds, WebAssembly, performance tuning.

Milestone: M1 (before the core design is fixed).

## Capabilities

### New Capabilities

### Modified Capabilities

## Impact

- New script that generates golden data from Java JSword (reused by later changes).
- Updates to ADR 0004 and ADR 0005 in `docs/`.
