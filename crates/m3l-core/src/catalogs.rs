use std::collections::HashSet;
use std::sync::LazyLock;

/// Official M3L type catalog (from specification §10.4).
/// Types not in this set are treated as model/enum/interface references.
pub static TYPE_CATALOG: LazyLock<HashSet<&'static str>> = LazyLock::new(|| {
    let mut s = HashSet::new();
    // Primitive types (§10.4.1)
    s.insert("string");
    s.insert("text");
    s.insert("byte");
    s.insert("short");
    s.insert("integer");
    s.insert("long");
    s.insert("decimal");
    s.insert("float");
    s.insert("double");
    s.insert("boolean");
    s.insert("date");
    s.insert("time");
    s.insert("timestamp");
    s.insert("identifier");
    s.insert("binary");
    s.insert("rowversion");
    s.insert("writesequence");
    // Semantic types / shorthands (§10.4.2)
    s.insert("email");
    s.insert("phone");
    s.insert("url");
    s.insert("money");
    s.insert("percentage");
    // Structural types (§10.4.3)
    s.insert("object");
    s.insert("json");
    s.insert("enum");
    s.insert("map");
    // Deprecated (§10.4.5) — still accepted
    s.insert("datetime");
    s
});

/// Standard M3L attribute catalog.
/// These are the officially defined attributes in the M3L specification.
pub static STANDARD_ATTRIBUTES: LazyLock<HashSet<&'static str>> = LazyLock::new(|| {
    let mut s = HashSet::new();
    // Rename declarations (§2.2.6, §2.3.5) — lifted into `renamed_from` on models and fields; listed so
    // that one written where it is not lifted (an enum value) is reported as misplaced, not as unknown.
    s.insert("renamed_from");
    // Field constraints
    s.insert("pk"); // alias for @primary (§10.8.1)
    s.insert("primary");
    s.insert("default"); // @default(value) — the attribute spelling of `= value` (§10.8.1)
    s.insert("unique");
    s.insert("required");
    s.insert("index");
    s.insert("generated");
    s.insert("immutable");
    s.insert("check"); // @check("expr") — CHECK constraint (field or model level)
                       // References / relations
    s.insert("reference");
    s.insert("fk");
    s.insert("relation");
    s.insert("on_update");
    s.insert("on_delete");
    // Search / display
    s.insert("searchable");
    s.insert("description");
    // Validation
    s.insert("min");
    s.insert("max");
    s.insert("min_length");
    s.insert("max_length");
    s.insert("pattern");
    s.insert("validate");
    s.insert("not_null");
    // Derived fields
    s.insert("computed");
    s.insert("computed_raw");
    s.insert("lookup");
    s.insert("rollup");
    s.insert("from");
    s.insert("persisted");
    // Model-level
    s.insert("public");
    s.insert("private");
    s.insert("ledger"); // table-level append-only marker (no UPDATE/DELETE)
    s.insert("materialized");
    s.insert("meta");
    s.insert("behavior");
    s.insert("override");
    s.insert("default_attribute");
    s
});

/// Standard attributes that may be written bare — no arguments, or only optional ones (§10.8). In the extended
/// field format (§2.3.2) the item `- name: true` is that bare attribute and `- name: false` is its absence; any
/// other attribute keeps a boolean as its argument (`- default: false` is `@default(false)`).
pub static BARE_ATTRIBUTES: LazyLock<HashSet<&'static str>> = LazyLock::new(|| {
    [
        "pk",
        "primary",
        "unique",
        "not_null",
        "required",
        "index",
        "generated",
        "immutable",
        "searchable",
        "public",
        "private",
        "ledger",
        "materialized",
        "override",
        "persisted",
        // `@computed` alone takes its expression from the fenced block under the field (§10.7.5).
        "computed",
    ]
    .into_iter()
    .collect()
});

/// Section names that change the current field kind.
pub static KIND_SECTIONS: LazyLock<HashSet<&'static str>> = LazyLock::new(|| {
    let mut s = HashSet::new();
    s.insert("Lookup");
    s.insert("Rollup");
    s.insert("Computed");
    s.insert("Computed from Rollup");
    s
});

/// Parser and AST version constants.
pub const PARSER_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const AST_VERSION: &str = "1.0";
