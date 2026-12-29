#![allow(
    clippy::let_underscore_must_use,
    reason = "test helpers may panic, and a panic fails the test"
)]

use std::path::Path;

/// The TypeScript under `app/src/ipc/generated` is checked in. This fails when it is stale.
/// Regenerate with `UPDATE_TS=1 cargo test -p step-core --test types`.
#[test]
fn generated_typescript_is_current() {
    let checked_in = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../app/src/ipc/generated");
    let fresh = tempfile::tempdir().unwrap();
    step_core::export_types(fresh.path()).unwrap();

    if std::env::var_os("UPDATE_TS").is_some() {
        let _ = std::fs::remove_dir_all(&checked_in);
        std::fs::create_dir_all(&checked_in).unwrap();
        for e in std::fs::read_dir(fresh.path()).unwrap() {
            let e = e.unwrap();
            std::fs::copy(e.path(), checked_in.join(e.file_name())).unwrap();
        }
    }

    let list = |dir: &Path| -> Vec<(String, String)> {
        let mut v: Vec<_> = std::fs::read_dir(dir)
            .unwrap_or_else(|_| {
                panic!(
                    "{} is missing; run UPDATE_TS=1 cargo test -p step-core --test types",
                    dir.display()
                )
            })
            .map(|e| {
                let e = e.unwrap();
                (
                    e.file_name().to_string_lossy().into_owned(),
                    std::fs::read_to_string(e.path()).unwrap(),
                )
            })
            .collect();
        v.sort();
        v
    };
    assert_eq!(
        list(fresh.path()),
        list(&checked_in),
        "app/src/ipc/generated is out of date; run UPDATE_TS=1 cargo test -p step-core --test types"
    );
}
