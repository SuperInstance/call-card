use call_card::{check_calls, check_dir, CardError};
use std::fs;
use std::path::PathBuf;

fn write_crate(dir: &std::path::Path, agents: &str, source: &str) {
    fs::create_dir_all(dir.join("docs")).unwrap();
    fs::create_dir_all(dir.join("src")).unwrap();
    fs::write(dir.join("docs/agents.md"), agents).unwrap();
    fs::write(dir.join("src/lib.rs"), source).unwrap();
}

fn scratch(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("call-card-fixtures")
        .join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// First falsifier: a documented call absent from source refuses.
#[test]
fn documented_call_absent_from_source_refuses() {
    let docs = "## Call\n\n- `ghost_call(x)`\n\n## Success\n\nok\n";
    let source = "pub fn real_call(x: u8) -> u8 { x }\n";
    let err = check_calls(docs, source).unwrap_err();
    match err {
        CardError::DocumentedCallAbsent { names } => {
            assert_eq!(names, vec!["ghost_call".to_string()]);
        }
        other => panic!("expected absent call, got {other:?}"),
    }
}

/// A present call admits.
#[test]
fn present_call_admits() {
    let docs = "## Call\n\n- `real_call(x)`\n\n## Success\n\nok\n";
    let source = "pub fn real_call(x: u8) -> u8 { x }\n";
    let report = check_calls(docs, source).unwrap();
    assert!(report.admitted);
    assert!(report.missing.is_empty());
}

#[test]
fn crate_dir_present_call_admits() {
    let dir = scratch("present");
    write_crate(
        &dir,
        "## Call\n\n- `present_fn()`\n\n## Success\n\nok\n\n## Failure\n\nno\n\n## Invariants\n\nx\n\n## Out of scope\n\ny\n\n## Does not prove\n\nz\n",
        "pub fn present_fn() {}\n",
    );
    let report = check_dir(&dir).unwrap();
    assert!(report.admitted);
}

#[test]
fn crate_dir_absent_call_refuses() {
    let dir = scratch("absent");
    write_crate(
        &dir,
        "## Call\n\n- `absent_fn()`\n\n## Success\n\nok\n",
        "pub fn other_fn() {}\n",
    );
    let err = check_dir(&dir).unwrap_err();
    match err {
        CardError::DocumentedCallAbsent { names } => {
            assert_eq!(names, vec!["absent_fn".to_string()]);
        }
        other => panic!("expected absent call, got {other:?}"),
    }
}

#[test]
fn this_crate_documented_calls_exist_in_source() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let report = check_dir(&root).expect("call-card matches its own docs");
    assert!(report.admitted);
}

#[test]
fn agents_lint_presence_is_not_this_check() {
    // A docs file can name headings and still document a call that source lacks.
    let docs = "# contract\n\n## Call\n\n- `only_in_docs()`\n\n## Success\n\nok\n\n## Failure\n\nno\n\n## Invariants\n\nx\n\n## Out of scope\n\ny\n\n## Does not prove\n\nz\n";
    let source = "pub fn something_else() {}\n";
    assert!(check_calls(docs, source).is_err());
}
