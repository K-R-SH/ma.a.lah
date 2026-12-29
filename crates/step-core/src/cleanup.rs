//! Removing what is left over, where a failure must not replace the answer the caller has.

use std::io;

/// Write a failed tidy-up to the log. A file that is already gone is what was wanted.
pub(crate) fn report(what: &str, result: io::Result<()>) {
    match result {
        Err(e) if e.kind() != io::ErrorKind::NotFound => eprintln!("could not {what}: {e}"),
        _ => {}
    }
}
