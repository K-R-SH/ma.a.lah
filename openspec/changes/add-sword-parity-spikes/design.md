# Design

## Context

ADR 0004 (Tantivy) and ADR 0005 (write jsword-rs ourselves) are marked Proposed because both depend on facts not yet measured. See `proposal.md` for the motivation.

## Goals / Non-Goals

**Goals:**
- A yes or no on each ADR, with evidence.
- A reusable script that records golden data from Java JSword.

**Non-Goals:**
- Production-quality Rust code.
- Judging search ranking quality beyond result sets.

## Decisions

- **Time-box each spike.** About a day each. If a spike cannot answer its question in that time, the finding is "unclear", and the ADR stays Proposed.
- **Test modules.** One OSIS Bible with Strong's data, one plain OSIS Bible, one compressed commentary, one lexicon. They must be freely redistributable, or fetched by the script at run time.
- **Compare by data, not looks.** Raw verse bytes and parsed configuration are compared exactly. Search results are compared as verse sets.
- **Pass criteria for `rsword_chirho`.** All sampled verses and configurations equal the golden output, and its licence permits use as a reference. A pass means "good cross-check", not "adopt as dependency".
- **Pass criteria for Tantivy.** Greek words match with and without accents, Strong's numbers are searchable as exact terms, indexing time and index size for one Bible are recorded, and the crate builds for the mobile targets.

## Risks / Trade-offs

- [Java toolchain needed to record golden data] → Used only by the script, not by normal development.
- [Spike results do not generalise] → Pick modules that exercise compression, Strong's data and non-Latin text.
