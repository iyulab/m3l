//! `writesequence` — the position the database engine gives the transaction that writes a row
//! (specification §10.4.1).
//!
//! Like a row version, the engine — not the application — sets the value, so the field takes no
//! modifier or attribute that would give anyone else a say in it (`M3L-E024`). A model has at most
//! one, and never beside a `rowversion` (`M3L-E037`): an engine that stores both as its row version
//! column has only one such column per table.

use m3l_core::{parse_string, validate, Diagnostic, ValidateOptions};

fn errors(input: &str) -> Vec<Diagnostic> {
    let parsed = parse_string(input, "write_sequence.m3l.md");
    let ast = m3l_core::resolve(&[parsed], None);
    validate(&ast, &ValidateOptions::default()).errors
}

fn codes(input: &str) -> Vec<String> {
    errors(input).into_iter().map(|e| e.code).collect()
}

#[test]
fn a_write_sequence_is_a_catalog_type() {
    let found = codes(
        "## Change\n- id: identifier @pk\n- sequence: writesequence @index\n- subject: string(100)",
    );
    assert!(
        found.is_empty(),
        "writesequence is a catalog type: {found:?}"
    );
}

#[test]
fn a_model_with_two_write_sequences_is_refused() {
    let found =
        errors("## Change\n- id: identifier @pk\n- first: writesequence\n- second: writesequence");
    let e037: Vec<_> = found.iter().filter(|e| e.code == "M3L-E037").collect();
    assert_eq!(e037.len(), 1, "{found:?}");
    assert_eq!(e037[0].line, 4);
    assert!(
        e037[0].message.contains("first, second"),
        "{}",
        e037[0].message
    );
}

#[test]
fn a_write_sequence_beside_a_row_version_is_refused() {
    let found =
        errors("## Change\n- id: identifier @pk\n- version: rowversion\n- sequence: writesequence");
    let e037: Vec<_> = found.iter().filter(|e| e.code == "M3L-E037").collect();
    assert_eq!(e037.len(), 1, "{found:?}");
    assert_eq!(e037[0].line, 4);
    assert!(
        !found.iter().any(|e| e.code == "M3L-E023"),
        "one row version is not two: {found:?}"
    );
}

#[test]
fn an_inherited_write_sequence_counts() {
    let found = codes(
        "## Sequenced ::interface\n- sequence: writesequence\n\n## Change : Sequenced\n- id: identifier @pk\n- version: rowversion",
    );
    assert!(found.contains(&"M3L-E037".to_string()), "{found:?}");
}

#[test]
fn separate_models_each_have_their_own() {
    let found = codes(
        "## Change\n- id: identifier @pk\n- sequence: writesequence\n\n## Audit\n- id: identifier @pk\n- sequence: writesequence",
    );
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn the_engine_owns_the_value() {
    for (line, what) in [
        ("- sequence: writesequence?", "nullable"),
        ("- sequence: writesequence[]", "array"),
        ("- sequence: writesequence = 0", "default"),
        ("- sequence: writesequence @pk", "@pk"),
        ("- sequence: writesequence @primary", "@primary"),
        ("- sequence: writesequence @unique", "@unique"),
        ("- sequence: writesequence @reference(Change)", "@reference"),
    ] {
        let found = errors(&format!("## Change\n- id: identifier @pk\n{line}"));
        let e024: Vec<_> = found.iter().filter(|e| e.code == "M3L-E024").collect();
        assert_eq!(e024.len(), 1, "{line}: {found:?}");
        assert!(
            e024[0].message.contains(what),
            "{line}: {}",
            e024[0].message
        );
        assert!(
            e024[0].message.contains("writesequence"),
            "the message names the type: {}",
            e024[0].message
        );
    }
}
