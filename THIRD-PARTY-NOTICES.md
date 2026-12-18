# Licences in this repository

| Part | Licence | File |
|---|---|---|
| Everything not named below (app, `step-core`, docs, tools) | MIT-0 | [LICENSE](LICENSE) |
| `crates/jsword-rs`, including its `data/` folder | LGPL-2.1-or-later | [crates/jsword-rs/LICENSE](crates/jsword-rs/LICENSE), [NOTICE](crates/jsword-rs/NOTICE) |
| Anything copied from STEP | BSD-3-Clause | below |

## jsword-rs

`jsword-rs` is a Rust port of [JSword](https://github.com/STEPBible/jsword) (LGPL-2.1-or-later) and keeps that licence. An application that uses it as a library can have any licence, but a shipped build carries the LGPL's conditions for this crate: give the recipient the crate's source and let them replace it with a modified version.

## STEP

[STEP](https://github.com/STEPBible/step) is BSD-3-Clause. This repository does not copy STEP's code. If any file does (for example text from STEP's user guide), it must be listed here with STEP's copyright notice and licence text, which BSD-3-Clause requires:

> STEP's copyright line and licence text go here, copied from the LICENSE file in the STEP repository.

Copied so far: nothing. The design tokens (colours, fonts) follow STEP's look; they are values, not copied files.

## SWORD modules

No module is part of this repository. Each module has its own licence.
