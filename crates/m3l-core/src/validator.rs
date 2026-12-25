use std::collections::{HashMap, HashSet};

use crate::catalogs::TYPE_CATALOG;
use crate::types::*;

/// Deprecated cascade attribute names (spec §3.2.1.1)
static DEPRECATED_CASCADE_ATTRS: &[&str] = &["cascade", "no_action", "set_null", "restrict"];

/// Validate a resolved M3L AST for semantic errors and style warnings.
pub fn validate(ast: &M3lAst, options: &ValidateOptions) -> ValidateResult {
    let mut errors: Vec<Diagnostic> = ast.errors.clone();
    let mut warnings: Vec<Diagnostic> = ast.warnings.clone();

    let all_models: Vec<&ModelNode> = ast
        .models
        .iter()
        .chain(ast.views.iter())
        .chain(ast.flows.iter())
        .collect();
    let model_map = Models::new(&all_models, crate::names::Aliases::of_imports(&ast.imports));

    // A key's `@reference`/`@fk` target is read here once, whatever else reads it: more than one declaration fitting is
    // M3L-E008 (§2.1.3 Rule 4), none is M3L-E035. The other checks read the target only when they look through the
    // key, so a key nothing looks through would otherwise never be read. A target with a scheme (`external://…`,
    // §5.2) is not a name in this set. A field copied from a parent or an extend block is reported once, where written.
    let mut unresolved: HashSet<(String, usize, String)> = HashSet::new();
    for model in &all_models {
        for field in &model.fields {
            let Some(target) = referenced_model(field) else {
                continue;
            };
            if target.contains("://") {
                continue;
            }
            let found = model_map
                .resolved(field.reference_qualified_name.as_deref(), target, model)
                .is_some();
            if found || model_map.is_ambiguous(target, model) {
                continue;
            }
            if unresolved.insert((field.loc.file.clone(), field.loc.line, target.to_string())) {
                errors.push(Diagnostic {
                    code: "M3L-E035".into(),
                    severity: DiagnosticSeverity::Error,
                    file: field.loc.file.clone(),
                    line: field.loc.line,
                    col: 1,
                    message: format!(
                        "Field \"{}\" in \"{}\": the key's target \"{}\" names no model",
                        field.name, model.name, target
                    ),
                });
            }
        }
    }

    // M3L-E001: @rollup FK missing @reference
    for model in &all_models {
        for field in &model.fields {
            if field.kind == FieldKind::Rollup {
                if let Some(ref rollup) = field.rollup {
                    validate_rollup_reference(field, model, rollup, &model_map, &mut errors);
                }
            }
        }
    }

    // M3L-E002: @lookup path FK missing @reference — and, for M3L-E027, which lookup ends on which.
    let mut lookup_order: Vec<(String, String)> = Vec::new();
    let mut lookup_ends_on: HashMap<(String, String), (String, String)> = HashMap::new();
    let mut lookup_lines: HashMap<(String, String), (String, usize)> = HashMap::new();
    for model in &all_models {
        for field in &model.fields {
            if field.kind == FieldKind::Lookup {
                if let Some(ref lookup) = field.lookup {
                    let end =
                        validate_lookup_reference(field, model, lookup, &model_map, &mut errors);
                    let key = (model.name.clone(), field.name.clone());
                    lookup_order.push(key.clone());
                    lookup_lines.insert(key.clone(), (field.loc.file.clone(), field.loc.line));
                    if let Some((on, end)) = end.filter(|(_, end)| end.kind == FieldKind::Lookup) {
                        lookup_ends_on.insert(key, (on.name.clone(), end.name.clone()));
                    }
                }
            }
        }
    }
    validate_lookup_cycles(&lookup_order, &lookup_ends_on, &lookup_lines, &mut errors);

    // M3L-E004: a view's `from` or `join` names an undefined model (or view).
    // M3L-E025: an `@from(Relation.field)` names a relation the view does not read, or a field that
    // relation does not have. A relation that is itself undefined is reported once, as E004.
    for view in &ast.views {
        let Some(ref sd) = view.source_def else {
            continue;
        };
        let mut relations: Vec<&str> = Vec::new();
        let left_joined: Vec<&str> = sd
            .joins
            .iter()
            .flatten()
            .filter(|j| j.kind == JoinKind::Left)
            .map(|j| j.model.as_str())
            .collect();
        for name in sd
            .from
            .iter()
            .map(String::as_str)
            .chain(sd.joins.iter().flatten().map(|j| j.model.as_str()))
        {
            relations.push(name);
            if model_map.get(name, view).is_none() && !model_map.is_ambiguous(name, view) {
                errors.push(Diagnostic {
                    code: "M3L-E004".into(),
                    severity: DiagnosticSeverity::Error,
                    file: view.source.clone(),
                    line: view.line,
                    col: 1,
                    message: format!(
                        "View \"{}\" references model \"{}\" which is not defined",
                        view.name, name
                    ),
                });
            }
        }
        // A SQL code block source names its relations inside the SQL, which is not read here.
        if sd.raw_sql.is_some() {
            continue;
        }
        for field in &view.fields {
            let Some(target) = from_argument(field) else {
                continue;
            };
            let Some((relation, column)) = target.rsplit_once('.') else {
                continue;
            };
            let problem = if !relations.contains(&relation) {
                Some(format!("\"{relation}\" is not the view's from or join"))
            } else if let Some(model) = model_map.get(relation, view) {
                (!model.fields.iter().any(|f| f.name == column))
                    .then(|| format!("\"{relation}\" has no field \"{column}\""))
            } else {
                None // undefined relation: already E004
            };
            // M3L-E036: a column read through a `left_join:` is null wherever the join finds no row, so a field
            // projecting it says so with `?`.
            if problem.is_none() && left_joined.contains(&relation) && !field.nullable {
                errors.push(Diagnostic {
                    code: "M3L-E036".into(),
                    severity: DiagnosticSeverity::Error,
                    file: field.loc.file.clone(),
                    line: field.loc.line,
                    col: field.loc.col,
                    message: format!(
                        "View \"{}\" field \"{}\": @from({target}) reads a left_join, so the field must be nullable (write `?`)",
                        view.name, field.name
                    ),
                });
            }
            if let Some(problem) = problem {
                errors.push(Diagnostic {
                    code: "M3L-E025".into(),
                    severity: DiagnosticSeverity::Error,
                    file: field.loc.file.clone(),
                    line: field.loc.line,
                    col: field.loc.col,
                    message: format!(
                        "View \"{}\" field \"{}\": @from({target}) — {problem}",
                        view.name, field.name
                    ),
                });
            }
        }
    }

    // M3L-E006 (duplicate field names) is the resolver's — it sees the same models after `::extend` merges, and
    // extension blocks besides. A second check here reported every duplicate twice.

    // Build defined names set for E009
    let mut defined_names: HashSet<&str> = HashSet::new();
    for m in &all_models {
        defined_names.insert(&m.name);
    }
    for e in &ast.enums {
        defined_names.insert(&e.name);
    }
    for i in &ast.interfaces {
        defined_names.insert(&i.name);
    }

    // M3L-E009: Undefined type reference
    for model in &all_models {
        validate_field_types(&model.fields, model, &defined_names, &mut errors);
    }

    // M3L-E023/E024: Row versions — at most one per model, and nothing that contradicts the engine
    // owning the value. Interfaces first: their fields are copied into every model that inherits
    // them, so a field-level problem is reported once, where it is written.
    let mut reported_row_versions: HashSet<(String, usize)> = HashSet::new();
    for model in ast.interfaces.iter().chain(all_models.iter().copied()) {
        validate_row_versions(model, &mut reported_row_versions, &mut errors);
    }

    // M3L-W011: An expression outside the portable subset (§10.7). Interfaces first, for the same reason
    // as row versions: a computed field an interface declares is reported once, where it is written.
    let mut reported_expressions: HashSet<(String, usize, String)> = HashSet::new();
    for model in ast.interfaces.iter().chain(all_models.iter().copied()) {
        validate_portable_expressions(model, &model_map, &mut reported_expressions, &mut warnings);
    }

    // M3L-E026: A platform declared twice for one expression (§10.7.5). Interfaces first, reported once.
    let mut reported_platforms: HashSet<(String, usize)> = HashSet::new();
    for model in ast.interfaces.iter().chain(all_models.iter().copied()) {
        validate_platform_expressions(model, &mut reported_platforms, &mut errors);
    }

    // M3L-W012: A platform expression that names no platform (§10.7.5). Interfaces first, reported once.
    let mut reported_unnamed: HashSet<(String, usize)> = HashSet::new();
    for model in ast.interfaces.iter().chain(all_models.iter().copied()) {
        validate_platform_named(model, &mut reported_unnamed, &mut warnings);
    }

    // M3L-W013: A declaration about a table, on an interface (§3.4.3)
    for interface in &ast.interfaces {
        validate_interface_declarations(interface, &mut warnings);
    }

    // M3L-W003: Deprecated syntax warning
    for model in &all_models {
        check_deprecated_syntax(&model.fields, &mut warnings);
    }

    // M3L-E010: a Relations entry that matches no @reference key (§3.2.6)
    for model in &all_models {
        validate_relations_references(model, &model_map, &mut errors);
    }

    // M3L-E028~E032: rename declarations (§2.2.6)
    crate::renames::validate_rename_declarations(ast, &mut errors);

    // M3L-W009: Relationship notation written in the field list
    for model in &all_models {
        validate_relation_notation_placement(model, &mut warnings);
    }

    // M3L-W005/W006/W007: Attribute registry value validation
    if !ast.attribute_registry.is_empty() {
        let registry_map: HashMap<&str, &AttributeRegistryEntry> = ast
            .attribute_registry
            .iter()
            .map(|r| (r.name.as_str(), r))
            .collect();

        for model in &all_models {
            validate_registry_attrs(&model.fields, model, &registry_map, &mut warnings);
            validate_model_registry_attrs(model, &registry_map, &mut warnings);
        }
        for e in &ast.enums {
            validate_enum_value_registry_attrs(e, &registry_map, &mut warnings);
        }
    }

    // Strict mode warnings
    if options.strict {
        for model in &all_models {
            for field in &model.fields {
                // M3L-W001: Field line length > 80 chars
                check_field_line_length(field, &mut warnings);

                // M3L-W004: Lookup chain > 3 hops
                if field.kind == FieldKind::Lookup {
                    if let Some(ref lookup) = field.lookup {
                        let hops = lookup.path.split('.').count();
                        if hops > 3 {
                            warnings.push(Diagnostic {
                                code: "M3L-W004".into(),
                                severity: DiagnosticSeverity::Warning,
                                file: field.loc.file.clone(),
                                line: field.loc.line,
                                col: 1,
                                message: format!(
                                    "Lookup chain \"{}\" exceeds 3 hops ({} hops)",
                                    lookup.path, hops
                                ),
                            });
                        }
                    }
                }
            }

            // M3L-W002: Object nesting > 3 levels
            check_nesting_depth(&model.fields, 1, model, &mut warnings);
        }
    }

    errors.extend(model_map.into_ambiguities());
    ValidateResult { errors, warnings }
}

/// The single `Relation.field` argument of a field's `@from`, if it has one.
fn from_argument(field: &FieldNode) -> Option<String> {
    let attribute = field.attributes.iter().find(|a| a.name == "from")?;
    match attribute.args.as_ref()?.first()? {
        AttrArgValue::String(text) => Some(text.trim().to_string()),
        _ => None,
    }
}

fn validate_field_types(
    fields: &[FieldNode],
    model: &ModelNode,
    defined_names: &HashSet<&str>,
    errors: &mut Vec<Diagnostic>,
) {
    let model_type = match &model.model_type {
        ModelType::Model => "model",
        ModelType::View => "view",
        ModelType::Interface => "interface",
        ModelType::Enum => "enum",
        ModelType::Flow => "flow",
        ModelType::Extension(s) => s.as_str(),
    };

    for field in fields {
        if let Some(ref type_name) = field.field_type {
            if !type_name.is_empty() && !is_known_type(type_name, defined_names) {
                errors.push(Diagnostic {
                    code: "M3L-E009".into(),
                    severity: DiagnosticSeverity::Error,
                    file: field.loc.file.clone(),
                    line: field.loc.line,
                    col: 1,
                    message: format!(
                        "Undefined type \"{}\" in field \"{}\" of {} \"{}\"",
                        type_name, field.name, model_type, model.name
                    ),
                });
            }
        }

        // Recurse into nested fields
        if let Some(ref sub_fields) = field.fields {
            validate_field_types(sub_fields, model, defined_names, errors);
        }
    }
}

fn check_deprecated_syntax(fields: &[FieldNode], warnings: &mut Vec<Diagnostic>) {
    for field in fields {
        // W003: datetime → timestamp
        if field.field_type.as_deref() == Some("datetime") {
            warnings.push(Diagnostic {
                code: "M3L-W003".into(),
                severity: DiagnosticSeverity::Warning,
                file: field.loc.file.clone(),
                line: field.loc.line,
                col: 1,
                message: format!(
                    "Deprecated type \"datetime\" in field \"{}\" — use \"timestamp\" instead",
                    field.name
                ),
            });
        }

        // W003: deprecated cascade attributes
        for attr in &field.attributes {
            if DEPRECATED_CASCADE_ATTRS.contains(&attr.name.as_str()) {
                warnings.push(Diagnostic {
                    code: "M3L-W003".into(),
                    severity: DiagnosticSeverity::Warning,
                    file: field.loc.file.clone(),
                    line: field.loc.line,
                    col: 1,
                    message: format!(
                        "Deprecated attribute \"@{}\" in field \"{}\" — use @reference symbol suffix (!/?/!!) or extended format instead",
                        attr.name, field.name
                    ),
                });
            }
        }

        // Recurse
        if let Some(ref sub_fields) = field.fields {
            check_deprecated_syntax(sub_fields, warnings);
        }
    }
}

/// The type the database engine maintains as the row's version (§10.4.1).
const ROW_VERSION_TYPE: &str = "rowversion";

/// The type that carries the position the engine gives the transaction writing the row (§10.4.1).
const WRITE_SEQUENCE_TYPE: &str = "writesequence";

/// Attributes that would give someone other than the engine a say in an engine-set value or its
/// identity. A row version changes on every update and a write sequence is shared by every row one
/// transaction writes, so neither can be a key or a reference.
const NOT_ALLOWED_ON_ENGINE_SET: [&str; 5] = ["pk", "primary", "unique", "reference", "fk"];

/// M3L-E023 — more than one row version in a model. M3L-E037 — a write sequence that is not the
/// model's only engine-set field (a second write sequence, or one beside a row version). M3L-E024 —
/// an engine-set field that is nullable, an array, defaulted, or carries an attribute from
/// [`NOT_ALLOWED_ON_ENGINE_SET`].
fn validate_row_versions(
    model: &ModelNode,
    reported: &mut HashSet<(String, usize)>,
    errors: &mut Vec<Diagnostic>,
) {
    let of_type = |name: &str| -> Vec<&FieldNode> {
        model
            .fields
            .iter()
            .filter(|f| f.field_type.as_deref() == Some(name))
            .collect()
    };
    let row_versions = of_type(ROW_VERSION_TYPE);
    let write_sequences = of_type(WRITE_SEQUENCE_TYPE);

    if row_versions.len() > 1 {
        let names: Vec<&str> = row_versions.iter().map(|f| f.name.as_str()).collect();
        let second = row_versions[1];
        errors.push(Diagnostic {
            code: "M3L-E023".into(),
            severity: DiagnosticSeverity::Error,
            file: second.loc.file.clone(),
            line: second.loc.line,
            col: 1,
            message: format!(
                "\"{}\" declares more than one rowversion field ({}) — a row has one version",
                model.name,
                names.join(", ")
            ),
        });
    }

    if !write_sequences.is_empty() && write_sequences.len() + row_versions.len() > 1 {
        let mut engine_set: Vec<&FieldNode> = row_versions
            .iter()
            .chain(write_sequences.iter())
            .copied()
            .collect();
        engine_set.sort_by_key(|f| (f.loc.file.clone(), f.loc.line));
        let names: Vec<&str> = engine_set.iter().map(|f| f.name.as_str()).collect();
        let second = engine_set[1];
        errors.push(Diagnostic {
            code: "M3L-E037".into(),
            severity: DiagnosticSeverity::Error,
            file: second.loc.file.clone(),
            line: second.loc.line,
            col: 1,
            message: format!(
                "\"{}\" declares a writesequence beside another engine-set field ({}) —                  a row has one writesequence and no rowversion beside it",
                model.name,
                names.join(", ")
            ),
        });
    }

    for field in row_versions.into_iter().chain(write_sequences) {
        if !reported.insert((field.loc.file.clone(), field.loc.line)) {
            continue;
        }
        let mut modifiers: Vec<&str> = Vec::new();
        if field.nullable {
            modifiers.push("nullable");
        }
        if field.array {
            modifiers.push("an array");
        }
        if field.default_value.is_some() {
            modifiers.push("given a default");
        }
        let attributes: Vec<String> = field
            .attributes
            .iter()
            .filter(|a| NOT_ALLOWED_ON_ENGINE_SET.contains(&a.name.as_str()))
            .map(|a| format!("@{}", a.name))
            .collect();

        let mut contradictions: Vec<String> = Vec::new();
        if !modifiers.is_empty() {
            contradictions.push(format!("be {}", modifiers.join(", ")));
        }
        if !attributes.is_empty() {
            contradictions.push(format!("carry {}", attributes.join(", ")));
        }
        if contradictions.is_empty() {
            continue;
        }
        let type_name = field.field_type.as_deref().unwrap_or(ROW_VERSION_TYPE);
        let why = if type_name == ROW_VERSION_TYPE {
            "the engine sets its value on every write"
        } else {
            "the engine sets its value from the writing transaction"
        };
        errors.push(Diagnostic {
            code: "M3L-E024".into(),
            severity: DiagnosticSeverity::Error,
            file: field.loc.file.clone(),
            line: field.loc.line,
            col: 1,
            message: format!(
                "{} field \"{}\" in \"{}\" cannot {} — {}",
                type_name,
                field.name,
                model.name,
                contradictions.join(" or "),
                why
            ),
        });
    }
}

fn is_known_type(type_name: &str, defined_names: &HashSet<&str>) -> bool {
    if TYPE_CATALOG.contains(type_name) || defined_names.contains(type_name) {
        return true;
    }
    // Support qualified references like "Namespace.ModelName"
    if let Some(dot_pos) = type_name.rfind('.') {
        let simple_name = &type_name[dot_pos + 1..];
        if defined_names.contains(simple_name) {
            return true;
        }
    }
    false
}

/// M3L-W009 — 관계 표기(`>x`·`<x`·`<>x`)가 필드 목록에 쓰였다.
///
/// 파서는 그것을 필드로 만들지 않고 관계로 구조화한다(§3.2.4). 다만 명세가 정본 위치로
/// 두는 곳은 `### Relations` 절이므로(§3.2.3), 구조화는 하되 그 사실은 알린다 —
/// 오류가 아니라 경고인 이유는 **읽어 낸 뜻이 명확하고 빌드를 막을 이유가 없기** 때문이다.
fn validate_relation_notation_placement(model: &ModelNode, warnings: &mut Vec<Diagnostic>) {
    for rel in &model.sections.relations {
        if rel.get("declaredIn").and_then(|v| v.as_str()) != Some("fields") {
            continue;
        }
        let raw = rel.get("raw").and_then(|v| v.as_str()).unwrap_or("");
        let (file, line, col) = rel
            .get("loc")
            .map(|l| {
                (
                    l.get("file")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string(),
                    l.get("line").and_then(|v| v.as_u64()).unwrap_or(0) as usize,
                    l.get("col").and_then(|v| v.as_u64()).unwrap_or(1) as usize,
                )
            })
            .unwrap_or_default();

        warnings.push(Diagnostic {
            code: "M3L-W009".to_string(),
            severity: DiagnosticSeverity::Warning,
            file,
            line,
            col,
            message: format!(
                "Relationship notation \"{}\" in model \"{}\" is written among the fields — it is read as a relationship, not a field, but \"### Relations\" is where it belongs",
                raw, model.name
            ),
        });
    }
}

fn validate_rollup_reference(
    field: &FieldNode,
    model: &ModelNode,
    rollup: &RollupDef,
    model_map: &Models<'_>,
    errors: &mut Vec<Diagnostic>,
) {
    let target_model = match model_map.resolved(
        rollup.target_qualified_name.as_deref(),
        &rollup.target,
        model,
    ) {
        Some(m) => m,
        None => return,
    };

    let fk_field = match target_model.fields.iter().find(|f| f.name == rollup.fk) {
        Some(f) => f,
        None => return,
    };

    let has_reference = fk_field
        .attributes
        .iter()
        .any(|a| a.name == "reference" || a.name == "fk");

    if !has_reference {
        errors.push(Diagnostic {
            code: "M3L-E001".into(),
            severity: DiagnosticSeverity::Error,
            file: field.loc.file.clone(),
            line: field.loc.line,
            col: 1,
            message: format!(
                "@rollup on \"{}\" targets \"{}.{}\" which has no @reference or @fk attribute",
                field.name, rollup.target, rollup.fk
            ),
        });
    }
}

/// Walks a lookup path, reporting what breaks it (`M3L-E002`, `M3L-E022`), and returns the model and
/// field it ends on — `None` when the walk stopped (a broken path, or a model outside this AST).
fn validate_lookup_reference<'a>(
    field: &FieldNode,
    model: &'a ModelNode,
    lookup: &LookupDef,
    model_map: &Models<'a>,
    errors: &mut Vec<Diagnostic>,
) -> Option<(&'a ModelNode, &'a FieldNode)> {
    let segments: Vec<&str> = lookup.path.split('.').collect();
    if segments.len() < 2 {
        return None;
    }

    // Every segment but the last is an FK hop (spec 4.5.4: "Each FK field in the Lookup path
    // must have a @reference"). Walk them in order, stepping into each hop's referenced model.
    // Every segment must name a field of the model reached at that point (M3L-E022). A reference
    // to a model outside this AST ends the walk without a diagnostic — a partial document cannot
    // know that model's fields.
    let mut current = model;
    let unknown = |segment: &str, on: &ModelNode| Diagnostic {
        code: "M3L-E022".into(),
        severity: DiagnosticSeverity::Error,
        file: field.loc.file.clone(),
        line: field.loc.line,
        col: 1,
        message: format!(
            "@lookup on \"{}\" names \"{}\", which is not a field of \"{}\"",
            field.name, segment, on.name
        ),
    };
    for (hop, fk_field_name) in segments[..segments.len() - 1].iter().enumerate() {
        let fk_field = match current.fields.iter().find(|f| f.name == *fk_field_name) {
            Some(f) => f,
            None => {
                errors.push(unknown(fk_field_name, current));
                return None;
            }
        };

        let has_reference = fk_field
            .attributes
            .iter()
            .any(|a| a.name == "reference" || a.name == "fk");
        if !has_reference {
            let location = if hop == 0 {
                String::new()
            } else {
                format!(" (on \"{}\")", current.name)
            };
            errors.push(Diagnostic {
                code: "M3L-E002".into(),
                severity: DiagnosticSeverity::Error,
                file: field.loc.file.clone(),
                line: field.loc.line,
                col: 1,
                message: format!(
                    "@lookup on \"{}\" references FK \"{}\"{} which has no @reference or @fk attribute",
                    field.name, fk_field_name, location
                ),
            });
            return None;
        }

        let target = referenced_model(fk_field)?;
        // The reference is written on `current`'s key, so it resolves from there (§2.1.3 Rule 2).
        current = model_map.resolved(
            fk_field.reference_qualified_name.as_deref(),
            target,
            current,
        )?;
    }

    let last = segments[segments.len() - 1];
    match current.fields.iter().find(|f| f.name == last) {
        Some(end) => Some((current, end)),
        None => {
            errors.push(unknown(last, current));
            None
        }
    }
}

/// The model a key's `@reference(Model)` / `@fk(Model.field)` points at, as written — qualified or
/// short — if the field is such a key. `@reference` names only the model, so a dot in it is a
/// namespace's; `@fk` names the field last.
fn referenced_model(field: &FieldNode) -> Option<&str> {
    crate::annotate::referenced_model(field)
}

/// Models, views and flows found by the name a reference writes — the rules the resolver uses for
/// parents (§2.1.3, [`crate::names::pick`]), so a qualified name names its namespace and a short one
/// is read from the model that wrote it.
struct Models<'a> {
    by_name: HashMap<&'a str, Vec<&'a ModelNode>>,
    /// Each declaration by its `qualifiedName` — what a reference's `…QualifiedName` in the AST holds.
    by_qualified: HashMap<&'a str, &'a ModelNode>,
    /// The aliases the files give their imports — read from the AST, as the resolver resolved them.
    aliases: crate::names::Aliases,
    /// `M3L-E008` for each name a declaration writes that more than one declaration fits (Rule 4) — once per
    /// declaration and name, however many checks read it.
    ambiguous: std::cell::RefCell<Vec<Diagnostic>>,
    reported: std::cell::RefCell<HashSet<(String, usize, String)>>,
}

impl<'a> Models<'a> {
    fn new(all: &[&'a ModelNode], aliases: crate::names::Aliases) -> Self {
        let mut by_name: HashMap<&'a str, Vec<&'a ModelNode>> = HashMap::new();
        for model in all {
            by_name.entry(model.name.as_str()).or_default().push(model);
        }
        let by_qualified = all
            .iter()
            .filter_map(|m| m.qualified_name.as_deref().map(|q| (q, *m)))
            .collect();
        Self {
            by_name,
            by_qualified,
            aliases,
            ambiguous: Default::default(),
            reported: Default::default(),
        }
    }

    /// The declaration a written name resolved to — the resolver's resolution when the AST carries it (made where the
    /// name was written, so right for a field copied from a parent or an extend block), else read from `from`.
    fn resolved(
        &self,
        qualified: Option<&str>,
        written: &str,
        from: &ModelNode,
    ) -> Option<&'a ModelNode> {
        match qualified {
            Some(q) => self.by_qualified.get(q).copied(),
            None => self.get(written, from),
        }
    }

    /// The `M3L-E008`s the lookups found.
    fn into_ambiguities(self) -> Vec<Diagnostic> {
        self.ambiguous.into_inner()
    }

    /// Whether `written`, read from `from`, names more than one declaration (already reported as `M3L-E008`).
    fn is_ambiguous(&self, written: &str, from: &ModelNode) -> bool {
        self.reported
            .borrow()
            .contains(&(from.source.clone(), from.line, written.to_string()))
    }

    /// The declaration `written` names, read from `from` — none when it names none, or more than one
    /// (an ambiguity the resolver reports).
    fn get(&self, written: &str, from: &ModelNode) -> Option<&'a ModelNode> {
        let candidates = self
            .by_name
            .get(crate::names::short_name(written))
            .map(Vec::as_slice)
            .unwrap_or_default();
        let referrer = crate::names::Referrer {
            ns: from.namespace.as_deref(),
            source: &from.source,
            aliases: &self.aliases,
        };
        match crate::names::pick(
            candidates,
            written,
            referrer,
            |m| m.namespace.as_deref(),
            |m| m.source.as_str(),
        ) {
            crate::names::Lookup::Found(model) => Some(*model),
            crate::names::Lookup::Ambiguous(namespaces) => {
                let key = (from.source.clone(), from.line, written.to_string());
                if self.reported.borrow_mut().insert(key) {
                    self.ambiguous.borrow_mut().push(Diagnostic {
                        code: "M3L-E008".to_string(),
                        severity: DiagnosticSeverity::Error,
                        file: from.source.clone(),
                        line: from.line,
                        col: 1,
                        message: format!(
                            "Ambiguous model reference \"{}\" in \"{}\" — declared in namespaces {}; write the qualified name",
                            written,
                            from.name,
                            namespaces.join(", ")
                        ),
                    });
                }
                None
            }
            crate::names::Lookup::Missing => None,
        }
    }
}

/// `M3L-E010`: `@reference` defines a relationship; a `### Relations` entry (or `@relation`) only supplements one
/// (§3.2.6). An entry that names a key the model does not have, a key that is no reference, a target other than the
/// one the key points at, or — for a reverse entry — a key on another model that does not point here, describes a
/// relationship that is not there.
fn validate_relations_references(
    model: &ModelNode,
    model_map: &Models<'_>,
    errors: &mut Vec<Diagnostic>,
) {
    // Whether two names written in two places refer to one model — by declaration, not by text: a
    // qualified and a short name can be the same model, and one short name two different ones.
    let same = |a: &str, a_from: &ModelNode, b: &ModelNode| {
        model_map
            .get(a, a_from)
            .is_some_and(|found| std::ptr::eq(found, b))
    };
    for entry in &model.sections.relations {
        let Some(obj) = entry.as_object() else {
            continue;
        };
        let text = |k: &str| obj.get(k).and_then(|v| v.as_str());
        let raw = text("raw").unwrap_or("");
        let loc = obj.get("loc");
        let line = loc
            .and_then(|l| l.get("line"))
            .and_then(|l| l.as_u64())
            .map(|l| l as usize)
            .unwrap_or(model.line);
        let file = loc
            .and_then(|l| l.get("file"))
            .and_then(|f| f.as_str())
            .unwrap_or(&model.source)
            .to_string();
        let problem = match (text("direction"), text("from")) {
            (Some("to"), Some(key)) => match model.fields.iter().find(|f| f.name == key) {
                None => Some(format!(
                    "`from: {key}` is not a field of \"{}\"",
                    model.name
                )),
                Some(field) => match referenced_model(field) {
                    None => Some(format!("\"{key}\" has no @reference or @fk attribute")),
                    Some(target) => text("target")
                        .filter(|t| {
                            *t != target
                                && !model_map
                                    .get(target, model)
                                    .is_some_and(|referenced| same(t, model, referenced))
                        })
                        .map(|t| {
                            format!("the target is \"{t}\" but \"{key}\" references \"{target}\"")
                        }),
                },
            },
            (Some("from"), Some(key)) => match text("target") {
                None => None,
                Some(dependent) => match model_map.get(dependent, model) {
                    None => None, // an undefined model is reported where models are resolved
                    Some(dep) => match dep.fields.iter().find(|f| f.name == key) {
                        None => Some(format!("\"{dependent}\" has no field \"{key}\"")),
                        Some(field)
                            if !referenced_model(field).is_some_and(|r| same(r, dep, model)) =>
                        {
                            Some(format!(
                                "\"{dependent}.{key}\" does not reference \"{}\"",
                                model.name
                            ))
                        }
                        Some(_) => None,
                    },
                },
            },
            _ => None,
        };
        if let Some(problem) = problem {
            errors.push(Diagnostic {
                code: "M3L-E010".into(),
                severity: DiagnosticSeverity::Error,
                file,
                line,
                col: 1,
                message: format!(
                    "Relationship entry \"{raw}\" on \"{}\" matches no @reference key: {problem}",
                    model.name
                ),
            });
        }
    }
}

/// `M3L-E027`: lookups whose definitions depend on each other in a loop (§4.5.4). A lookup that ends on
/// another lookup field depends on that field; following those dependencies back to the field it
/// started from means the field is defined in terms of itself. Visiting a model twice is not a loop —
/// `parent_id.parent_id.name` ends on a stored field. Each loop is reported once, at the first of its
/// fields in declaration order, naming the whole loop.
fn validate_lookup_cycles(
    order: &[(String, String)],
    ends_on: &HashMap<(String, String), (String, String)>,
    lines: &HashMap<(String, String), (String, usize)>,
    errors: &mut Vec<Diagnostic>,
) {
    let mut reported: HashSet<Vec<(String, String)>> = HashSet::new();
    for start in order {
        let mut path = vec![start.clone()];
        let mut current = start;
        while let Some(next) = ends_on.get(current) {
            if let Some(at) = path.iter().position(|n| n == next) {
                let mut cycle = path[at..].to_vec();
                if cycle.first() != Some(start) {
                    break;
                }
                let mut key = cycle.clone();
                key.sort();
                if reported.insert(key) {
                    cycle.push(start.clone());
                    let chain = cycle
                        .iter()
                        .map(|(m, f)| format!("{m}.{f}"))
                        .collect::<Vec<_>>()
                        .join(" -> ");
                    let (file, line) = lines[start].clone();
                    errors.push(Diagnostic {
                        code: "M3L-E027".into(),
                        severity: DiagnosticSeverity::Error,
                        file,
                        line,
                        col: 1,
                        message: format!(
                            "@lookup chain loops back to itself: {chain} — each field is defined by the next, so none can be computed"
                        ),
                    });
                }
                break;
            }
            path.push(next.clone());
            current = next;
        }
    }
}

fn validate_registry_attrs(
    fields: &[FieldNode],
    model: &ModelNode,
    registry_map: &HashMap<&str, &AttributeRegistryEntry>,
    warnings: &mut Vec<Diagnostic>,
) {
    let model_type = match &model.model_type {
        ModelType::Model => "model",
        ModelType::View => "view",
        ModelType::Interface => "interface",
        ModelType::Enum => "enum",
        ModelType::Flow => "flow",
        ModelType::Extension(s) => s.as_str(),
    };

    for field in fields {
        for attr in &field.attributes {
            if let Some(reg) = registry_map.get(attr.name.as_str()) {
                let subject = format!(
                    "field \"{}\" of {} \"{}\"",
                    field.name, model_type, model.name
                );
                check_registry_attr(attr, reg, "field", &field.loc, &subject, warnings);
            }
        }

        // Recurse into nested fields
        if let Some(ref sub_fields) = field.fields {
            validate_registry_attrs(sub_fields, model, registry_map, warnings);
        }
    }
}

/// M3L-W005/W006/W007 for attributes attached directly to a model header
/// (`## Name @attr`), the model-level counterpart to `validate_registry_attrs`'
/// field-level checks. A registry entry's `target` can name `model` as well as
/// `field` (`m3l-core/src/parser.rs::finalize_attr_def`), so a model-level usage
/// is just as checkable as a field-level one — this was previously unvalidated
/// entirely, not merely missing the target check.
fn validate_model_registry_attrs(
    model: &ModelNode,
    registry_map: &HashMap<&str, &AttributeRegistryEntry>,
    warnings: &mut Vec<Diagnostic>,
) {
    let model_type = match &model.model_type {
        ModelType::Model => "model",
        ModelType::View => "view",
        ModelType::Interface => "interface",
        ModelType::Enum => "enum",
        ModelType::Flow => "flow",
        ModelType::Extension(s) => s.as_str(),
    };

    for attr in &model.attributes {
        if let Some(reg) = registry_map.get(attr.name.as_str()) {
            let subject = format!("{} \"{}\"", model_type, model.name);
            check_registry_attr(attr, reg, "model", &model.loc, &subject, warnings);
        }
    }
}

/// M3L-W005/W006/W007/W008 for attributes attached to an enum value
/// (`- print: "…" @help(...)`, §3.1.8) — the value-level counterpart to
/// `validate_registry_attrs`'s field-level checks and
/// `validate_model_registry_attrs`'s model-level checks. A registry entry's
/// `target` can also name `value` (`m3l-core/src/parser.rs::finalize_attr_def`),
/// but enum values were never visited by any registry check before this —
/// unlike field/model attributes, an unregistered *or* misused value
/// attribute passed through with no diagnostic at all.
/// `EnumValue` carries no per-value `SourceLocation`, so
/// diagnostics anchor on the enum header's `loc` — the same precision
/// `validate_model_registry_attrs` already accepts for model-level usages.
fn validate_enum_value_registry_attrs(
    enum_node: &EnumNode,
    registry_map: &HashMap<&str, &AttributeRegistryEntry>,
    warnings: &mut Vec<Diagnostic>,
) {
    for value in &enum_node.values {
        let Some(ref attrs) = value.attributes else {
            continue;
        };
        for attr in attrs {
            if let Some(reg) = registry_map.get(attr.name.as_str()) {
                let subject = format!("value \"{}\" of enum \"{}\"", value.name, enum_node.name);
                check_registry_attr(attr, reg, "value", &enum_node.loc, &subject, warnings);
            }
        }
    }
}

/// Shared M3L-W005 (type mismatch) / M3L-W006 (range violation) / M3L-W007
/// (used outside its declared `target`) / M3L-W008 (required attribute used
/// without an explicit argument) checks for one attribute usage against its
/// registry entry. `context` is `"field"` or `"model"` — the same vocabulary
/// `AttributeRegistryEntry::target` uses, so a `target: [field]` attribute used
/// on a model header (or vice versa) is caught the same way a type/range
/// mismatch is.
fn check_registry_attr(
    attr: &FieldAttribute,
    reg: &AttributeRegistryEntry,
    context: &str,
    loc: &SourceLocation,
    subject: &str,
    warnings: &mut Vec<Diagnostic>,
) {
    if !reg.target.iter().any(|t| t == context) {
        warnings.push(Diagnostic {
            code: "M3L-W007".into(),
            severity: DiagnosticSeverity::Warning,
            file: loc.file.clone(),
            line: loc.line,
            col: 1,
            message: format!(
                "Attribute \"@{}\" is declared for target [{}] but used on {}",
                attr.name,
                reg.target.join(", "),
                subject
            ),
        });
    }

    // M3L-W008: `required` means an explicit argument is mandatory whenever the
    // attribute is used — `default` is the value assumed for a non-required
    // attribute used bare, not a silent stand-in for a required one (§10.8.7).
    let Some(ref args) = attr.args else {
        if reg.required {
            warnings.push(Diagnostic {
                code: "M3L-W008".into(),
                severity: DiagnosticSeverity::Warning,
                file: loc.file.clone(),
                line: loc.line,
                col: 1,
                message: format!(
                    "Attribute \"@{}\" is required but used without an explicit argument on {}",
                    attr.name, subject
                ),
            });
        }
        return;
    };

    for arg in args {
        let arg_kind = match arg {
            AttrArgValue::String(_) => "string",
            AttrArgValue::Number(_) => "number",
            AttrArgValue::Bool(_) => "boolean",
        };
        if reg.attr_type != arg_kind
            && matches!(reg.attr_type.as_str(), "string" | "number" | "boolean")
        {
            warnings.push(Diagnostic {
                code: "M3L-W005".into(),
                severity: DiagnosticSeverity::Warning,
                file: loc.file.clone(),
                line: loc.line,
                col: 1,
                message: format!(
                    "Attribute \"@{}\" expects {} argument but got {} on {}",
                    attr.name, reg.attr_type, arg_kind, subject
                ),
            });
        }

        // Range check for number types
        if let Some((min, max)) = reg.range {
            if let AttrArgValue::Number(n) = arg {
                if *n < min || *n > max {
                    warnings.push(Diagnostic {
                        code: "M3L-W006".into(),
                        severity: DiagnosticSeverity::Warning,
                        file: loc.file.clone(),
                        line: loc.line,
                        col: 1,
                        message: format!(
                            "Attribute \"@{}\" argument {} is outside range [{}, {}] on {}",
                            attr.name, n, min, max, subject
                        ),
                    });
                }
            }
        }
    }
}

fn check_field_line_length(field: &FieldNode, warnings: &mut Vec<Diagnostic>) {
    let mut len = 2 + field.name.len();
    if let Some(ref label) = field.label {
        len += label.len() + 2;
    }
    if let Some(ref t) = field.field_type {
        len += 2 + t.len();
    }
    if field.nullable {
        len += 1;
    }
    if let Some(ref dv) = field.default_value {
        len += 3 + dv.len();
    }
    for attr in &field.attributes {
        len += 2 + attr.name.len();
    }
    if let Some(ref desc) = field.description {
        len += 3 + desc.len();
    }

    if len > 80 {
        warnings.push(Diagnostic {
            code: "M3L-W001".into(),
            severity: DiagnosticSeverity::Warning,
            file: field.loc.file.clone(),
            line: field.loc.line,
            col: 1,
            message: format!(
                "Field \"{}\" line length (~{} chars) exceeds 80 character guideline",
                field.name, len
            ),
        });
    }
}

fn check_nesting_depth(
    fields: &[FieldNode],
    depth: usize,
    model: &ModelNode,
    warnings: &mut Vec<Diagnostic>,
) {
    for field in fields {
        if let Some(ref sub_fields) = field.fields {
            if !sub_fields.is_empty() {
                if depth >= 3 {
                    warnings.push(Diagnostic {
                        code: "M3L-W002".into(),
                        severity: DiagnosticSeverity::Warning,
                        file: field.loc.file.clone(),
                        line: field.loc.line,
                        col: 1,
                        message: format!(
                            "Object nesting depth exceeds 3 levels at field \"{}\" in \"{}\"",
                            field.name, model.name
                        ),
                    });
                }
                check_nesting_depth(sub_fields, depth + 1, model, warnings);
            }
        }
    }
}

/// M3L-E026 — a platform declared twice for one expression: `@computed_raw` on a field, `where_raw:` in a
/// rollup, `- where_raw:` in a view's Source. One platform expression per platform is what lets an
/// implementation pick its own without guessing; two leave the choice open.
fn validate_platform_expressions(
    model: &ModelNode,
    reported: &mut HashSet<(String, usize)>,
    errors: &mut Vec<Diagnostic>,
) {
    let mut check = |raw: &[PlatformExpression], loc: &SourceLocation, what: String| {
        let mut seen: Vec<Option<&str>> = Vec::new();
        for r in raw {
            let platform = r.platform.as_deref();
            if !seen.contains(&platform) {
                seen.push(platform);
                continue;
            }
            if reported.insert((loc.file.clone(), loc.line)) {
                errors.push(Diagnostic {
                    code: "M3L-E026".into(),
                    severity: DiagnosticSeverity::Error,
                    file: loc.file.clone(),
                    line: loc.line,
                    col: 1,
                    message: format!(
                        "{what} twice for platform {} — one expression per platform",
                        platform.map_or("(none)".to_string(), |p| format!("\"{p}\""))
                    ),
                });
            }
            return;
        }
    };
    for field in &model.fields {
        if let Some(computed) = &field.computed {
            check(
                &computed.raw,
                &field.loc,
                format!("\"{}.{}\" declares @computed_raw", model.name, field.name),
            );
        }
        if let Some(rollup) = &field.rollup {
            check(
                &rollup.where_raw,
                &field.loc,
                format!(
                    "\"{}.{}\" declares @rollup where_raw",
                    model.name, field.name
                ),
            );
        }
    }
    if let Some(source) = &model.source_def {
        check(
            &source.where_raw,
            &model.loc,
            format!("View \"{}\" declares where_raw", model.name),
        );
    }
}

/// M3L-W012 — a platform expression (`@computed_raw`, a rollup's `where_raw:`, a view's `- where_raw:`) that names
/// no platform. It is platform syntax by declaration, so an implementation picks it by its platform; without one it
/// cannot tell whether the expression is its own. A warning, like `M3L-W011`: the model still builds, and the
/// expression is simply never chosen. In a rollup the `platform:` belongs after its `where_raw:` — one written before
/// it names nothing, and leaves the `where_raw:` it was meant for without a platform.
fn validate_platform_named(
    model: &ModelNode,
    reported: &mut HashSet<(String, usize)>,
    warnings: &mut Vec<Diagnostic>,
) {
    let mut check = |raw: &[PlatformExpression], loc: &SourceLocation, what: String, hint: &str| {
        if raw.iter().any(|r| r.platform.is_none()) && reported.insert((loc.file.clone(), loc.line))
        {
            warnings.push(Diagnostic {
                code: "M3L-W012".into(),
                severity: DiagnosticSeverity::Warning,
                file: loc.file.clone(),
                line: loc.line,
                col: 1,
                message: format!(
                    "{what} with no platform — an implementation picks a platform expression by its platform, \
                     so this one is never chosen. Name it: platform: \"sqlserver\" (§10.7.5){hint}"
                ),
            });
        }
    };
    for field in &model.fields {
        if let Some(computed) = &field.computed {
            check(
                &computed.raw,
                &field.loc,
                format!("\"{}.{}\" declares @computed_raw", model.name, field.name),
                "",
            );
        }
        if let Some(rollup) = &field.rollup {
            check(
                &rollup.where_raw,
                &field.loc,
                format!(
                    "\"{}.{}\" declares @rollup where_raw",
                    model.name, field.name
                ),
                ". In a rollup the platform: follows the where_raw: it is for",
            );
        }
    }
    if let Some(source) = &model.source_def {
        check(
            &source.where_raw,
            &model.loc,
            format!("View \"{}\" declares where_raw", model.name),
            "",
        );
    }
}

/// M3L-W013 — an interface declares something about a table: a model-level `@unique`, `@index`, `@relation` or
/// `@check`, or an entry of `### Indexes`, `### Relations` or `### PrimaryKey`. An interface has no table and a child
/// takes only its fields (§3.4.3), so nothing holds the declaration. On a parent *model* the same line acts, on the
/// parent's own table. Free-form sections (`### Metadata`, `### Behaviors`) describe the interface and are left alone.
fn validate_interface_declarations(interface: &ModelNode, warnings: &mut Vec<Diagnostic>) {
    let sections = &interface.sections;
    let custom = |name: &str| {
        let entries = sections.custom.get(name).and_then(|v| v.as_array());
        entries.into_iter().flatten()
    };
    let line_of = |entry: &serde_json::Value| {
        entry
            .get("loc")
            .and_then(|l| l.get("line"))
            .and_then(|l| l.as_u64())
            .map_or(interface.loc.line, |l| l as usize)
    };
    let mut entries: Vec<(&str, &serde_json::Value)> = sections
        .indexes
        .iter()
        .map(|e| ("index", e))
        .chain(sections.relations.iter().map(|e| ("relation", e)))
        .chain(custom("check").map(|e| ("check", e)))
        // The section is one key, however many lines it takes.
        .chain(custom("PrimaryKey").take(1).map(|e| ("primary key", e)))
        .collect();
    entries.sort_by_key(|(_, entry)| line_of(entry));

    for (kind, entry) in entries {
        let text = |key: &str| entry.get(key).and_then(|v| v.as_str());
        // A directive reads as written; an entry of a section goes by its name.
        let written = text("raw").map(|raw| raw.trim_start_matches(['-', '*', '+', ' ']));
        let what = match written {
            _ if kind == "primary key" => "a `### PrimaryKey`".to_string(),
            Some(directive) if directive.starts_with('@') => format!("`{directive}`"),
            _ => format!(
                "the {kind} `{}`",
                text("name").or(written).unwrap_or_default()
            ),
        };
        warnings.push(Diagnostic {
            code: "M3L-W013".into(),
            severity: DiagnosticSeverity::Warning,
            file: interface.loc.file.clone(),
            line: line_of(entry),
            col: 1,
            message: format!(
                "Interface \"{}\" declares {what}, which nothing holds — an interface has no table, and a model that \
                 inherits it takes only its fields (§3.4.3). Declare it on each model that needs it",
                interface.name
            ),
        });
    }
}

/// Field types whose values are text — `+` next to one of them is concatenation, not arithmetic.
fn is_text_field(field: &FieldNode) -> bool {
    matches!(
        field.field_type.as_deref(),
        Some("string" | "text" | "email" | "phone" | "url")
    )
}

/// M3L-W011 — an expression in a portable context (`@computed`, a rollup's `where:`, a view's `where`, an index's `where:`,
/// `@check`) uses something outside the subset §10.7 defines. A warning: the model still builds, and an expression
/// meant for one platform says so with `@computed_raw`.
fn validate_portable_expressions(
    model: &ModelNode,
    model_map: &Models<'_>,
    reported: &mut HashSet<(String, usize, String)>,
    warnings: &mut Vec<Diagnostic>,
) {
    let text_in = |owner: Option<&ModelNode>, name: &str| {
        owner.is_some_and(|m| m.fields.iter().any(|f| f.name == name && is_text_field(f)))
    };
    let mut warn = |file: &str,
                    line: usize,
                    context: &str,
                    expression: &str,
                    constructs: Vec<String>| {
        if constructs.is_empty()
            || !reported.insert((file.to_string(), line, expression.to_string()))
        {
            return;
        }
        // A check has no platform-specific form to point at (§10.8.1).
        let raw = if context.ends_with("@check") {
            ""
        } else {
            ", or declare it platform-specific with @computed_raw"
        };
        warnings.push(Diagnostic {
            code: "M3L-W011".into(),
            severity: DiagnosticSeverity::Warning,
            file: file.to_string(),
            line,
            col: 1,
            message: format!(
                "{context} \"{expression}\" is not a portable expression (§10.7): {} — write it in the portable subset{raw}",
                constructs.join(", ")
            ),
        });
    };

    // An index's `where:` (§3.3.5) reads the stored fields of its own table, by name.
    for entry in &model.sections.indexes {
        let Some(expression) = entry.get("where").and_then(|w| w.as_str()) else {
            continue;
        };
        let line = entry
            .get("loc")
            .and_then(|l| l.get("line"))
            .and_then(|l| l.as_u64())
            .map_or(model.loc.line, |l| l as usize);
        let constructs = crate::expressions::non_portable_constructs(expression, &|name| {
            text_in(Some(model), name)
        });
        warn(
            &model.loc.file,
            line,
            &format!("\"{}\" index where", model.name),
            expression,
            constructs,
        );
    }

    // A `@check` (§10.8.1), on a field or on the model, reads the stored fields of its own row, by name.
    let on_model = (model.name.clone(), &model.loc, model.attributes.as_slice());
    let on_fields = model.fields.iter().map(|f| {
        (
            format!("{}.{}", model.name, f.name),
            &f.loc,
            f.attributes.as_slice(),
        )
    });
    for (owner, loc, attributes) in on_fields.chain([on_model]) {
        for attribute in attributes.iter().filter(|a| a.name == "check") {
            let Some(AttrArgValue::String(expression)) =
                attribute.args.as_ref().and_then(|args| args.first())
            else {
                continue;
            };
            if expression.trim_start().starts_with("name:") {
                continue; // a name and no expression
            }
            let constructs = crate::expressions::non_portable_constructs(expression, &|name| {
                text_in(Some(model), name)
            });
            warn(
                &loc.file,
                loc.line,
                &format!("\"{owner}\" @check"),
                expression,
                constructs,
            );
        }
    }

    // A view whose source is a SQL code block (§4.7.8) is platform SQL as a whole — its fields compute over
    // the block's aliases — so none of its expressions is held to the subset.
    if model
        .source_def
        .as_ref()
        .is_some_and(|s| s.raw_sql.is_some())
    {
        return;
    }

    for field in &model.fields {
        // Only the portable expression is held to the subset — `@computed_raw` is platform-specific by
        // declaration.
        if let Some(expression) = field.computed.as_ref().and_then(|c| c.expression.as_ref()) {
            let constructs = crate::expressions::non_portable_constructs(expression, &|name| {
                text_in(Some(model), name)
            });
            warn(
                &field.loc.file,
                field.loc.line,
                &format!("\"{}.{}\" @computed", model.name, field.name),
                expression,
                constructs,
            );
        }
        if let Some(where_clause) = field
            .rollup
            .as_ref()
            .and_then(|r| r.where_clause.as_ref().map(|w| (r, w)))
        {
            let (rollup, expression) = where_clause;
            let target = model_map.resolved(
                rollup.target_qualified_name.as_deref(),
                &rollup.target,
                model,
            );
            let constructs =
                crate::expressions::non_portable_constructs(expression, &|name| match name
                    .strip_prefix("$parent.")
                {
                    Some(own) => text_in(Some(model), own),
                    None => text_in(target, name),
                });
            warn(
                &field.loc.file,
                field.loc.line,
                &format!("\"{}.{}\" @rollup where", model.name, field.name),
                expression,
                constructs,
            );
        }
    }

    if let Some(source) = &model.source_def {
        if let Some(expression) = &source.where_clause {
            let from = source.from.as_deref().and_then(|f| model_map.get(f, model));
            let constructs =
                crate::expressions::non_portable_constructs(expression, &|name| match name
                    .rsplit_once('.')
                {
                    Some((relation, field)) => text_in(model_map.get(relation, model), field),
                    None => text_in(from, name),
                });
            warn(
                &model.loc.file,
                model.loc.line,
                &format!("View \"{}\" where", model.name),
                expression,
                constructs,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::parse_string;
    use crate::resolver;

    fn parse_and_validate(input: &str) -> ValidateResult {
        let parsed = parse_string(input, "test.m3l.md");
        let ast = resolver::resolve(&[parsed], None);
        validate(&ast, &ValidateOptions::default())
    }

    fn validate_files(files: &[(&str, &str)]) -> ValidateResult {
        let parsed: Vec<_> = files
            .iter()
            .map(|(source, text)| parse_string(text, source))
            .collect();
        let ast = resolver::resolve(&parsed, None);
        validate(&ast, &ValidateOptions::default())
    }

    const BASE_ASSET: (&str, &str) = (
        "base.m3l.md",
        "# Namespace: base\n## Asset\n- id: identifier @pk\n- name: string",
    );

    #[test]
    fn a_lookup_walks_through_a_qualified_reference() {
        // The walk reaches base.Asset, so a field it does not have is named there — before, the
        // qualified name was cut at its first dot and the walk stopped without a word.
        let result = validate_files(&[
            BASE_ASSET,
            (
                "app.m3l.md",
                "# Namespace: app\n## Order\n- id: identifier @pk\n- asset_id: identifier @reference(base.Asset)\n- asset_name: string @lookup(asset_id.nope)",
            ),
        ]);
        assert!(
            result
                .errors
                .iter()
                .any(|e| e.code == "M3L-E022" && e.message.contains("\"Asset\"")),
            "{:?}",
            result.errors
        );
    }

    #[test]
    fn a_lookup_through_a_qualified_fk_ends_on_the_field() {
        let result = validate_files(&[
            BASE_ASSET,
            (
                "app.m3l.md",
                "# Namespace: app\n## Order\n- id: identifier @pk\n- asset_id: identifier @fk(base.Asset.id)\n- asset_name: string @lookup(asset_id.name)",
            ),
        ]);
        assert!(result.errors.is_empty(), "{:?}", result.errors);
    }

    #[test]
    fn validate_clean() {
        let result = parse_and_validate("## User\n- id: identifier @pk\n- name: string");
        assert!(result.errors.is_empty());
        assert!(result.warnings.is_empty());
    }

    #[test]
    fn validate_e009_undefined_type() {
        let result = parse_and_validate("## User\n- id: UnknownType");
        assert!(result.errors.iter().any(|e| e.code == "M3L-E009"));
    }

    #[test]
    fn validate_e009_numeric_width_types_are_catalog_types() {
        let result = parse_and_validate(
            "## Reading\n- id: identifier @pk\n- level: byte\n- count: short\n- ratio: float\n- value: double",
        );
        assert!(
            !result.errors.iter().any(|e| e.code == "M3L-E009"),
            "byte, short, float and double are catalog types, not references: {:?}",
            result.errors
        );
    }

    #[test]
    fn validate_e009_defined_model_ref() {
        let result = parse_and_validate("## Address\n- city: string\n\n## User\n- addr: Address");
        assert!(
            !result.errors.iter().any(|e| e.code == "M3L-E009"),
            "Should not report E009 for a defined model reference"
        );
    }

    #[test]
    fn validate_w003_datetime() {
        let result = parse_and_validate("## User\n- ts: datetime");
        assert!(result.warnings.iter().any(|w| w.code == "M3L-W003"));
    }

    #[test]
    fn validate_w003_deprecated_attr() {
        let result = parse_and_validate("## User\n- ref_id: identifier @reference(Other) @cascade");
        assert!(result
            .warnings
            .iter()
            .any(|w| w.code == "M3L-W003" && w.message.contains("cascade")));
    }

    #[test]
    fn validate_strict_w004_long_lookup() {
        let input =
            "## A\n- fk: identifier @reference(B)\n### Lookup\n- x: string @lookup(fk.B.C.D.name)";
        let parsed = parse_string(input, "test.m3l.md");
        let ast = resolver::resolve(&[parsed], None);
        let result = validate(&ast, &ValidateOptions { strict: true });
        assert!(result.warnings.iter().any(|w| w.code == "M3L-W004"));
    }

    #[test]
    fn validate_w005_attr_type_mismatch() {
        // Register a number-type attribute via ::attribute syntax, then use with string arg
        let input = "## rating ::attribute\n- type: number\n- target: field\n\n## Product\n- score: integer @rating(high)";
        let result = parse_and_validate(input);
        assert!(
            result.warnings.iter().any(|w| w.code == "M3L-W005"),
            "Should warn about type mismatch: expected number got string"
        );
    }

    #[test]
    fn validate_w006_attr_range_violation() {
        let input = "## priority ::attribute\n- type: number\n- range: 1..10\n- target: field\n\n## Task\n- level: integer @priority(15)";
        let result = parse_and_validate(input);
        assert!(
            result.warnings.iter().any(|w| w.code == "M3L-W006"),
            "Should warn about value outside range [1, 10]"
        );
    }

    #[test]
    fn validate_no_w005_correct_type() {
        let input = "## priority ::attribute\n- type: number\n- target: field\n\n## Task\n- level: integer @priority(5)";
        let result = parse_and_validate(input);
        assert!(
            !result.warnings.iter().any(|w| w.code == "M3L-W005"),
            "Should not warn when type matches"
        );
    }

    #[test]
    fn validate_no_w006_in_range() {
        let input = "## priority ::attribute\n- type: number\n- range: 1..10\n- target: field\n\n## Task\n- level: integer @priority(5)";
        let result = parse_and_validate(input);
        assert!(
            !result.warnings.iter().any(|w| w.code == "M3L-W006"),
            "Should not warn when value is in range"
        );
    }

    #[test]
    fn validate_w007_field_only_attr_used_on_model() {
        let input = "## ledger ::attribute\n- type: boolean\n- target: field\n\n## StockMove @ledger\n- id: identifier";
        let result = parse_and_validate(input);
        assert!(
            result.warnings.iter().any(|w| w.code == "M3L-W007"),
            "Should warn when a field-only attribute is used on a model header"
        );
    }

    #[test]
    fn validate_w007_model_only_attr_used_on_field() {
        let input = "## audited ::attribute\n- type: boolean\n- target: model\n\n## Task\n- flag: boolean @audited";
        let result = parse_and_validate(input);
        assert!(
            result.warnings.iter().any(|w| w.code == "M3L-W007"),
            "Should warn when a model-only attribute is used on a field"
        );
    }

    #[test]
    fn validate_no_w007_when_target_matches() {
        let input = "## custom_flag ::attribute\n- type: boolean\n- target: [field, model]\n\n## Product @custom_flag\n- active: boolean @custom_flag";
        let result = parse_and_validate(input);
        assert!(
            !result.warnings.iter().any(|w| w.code == "M3L-W007"),
            "Should not warn when the usage target is declared by the registry entry"
        );
    }

    #[test]
    fn validate_w005_model_level_type_mismatch() {
        // Registry attribute usages on a model header (`## Name @attr`) previously went
        // entirely unchecked — only field-level usages were validated.
        let input = "## rating ::attribute\n- type: number\n- target: model\n\n## Product @rating(high)\n- id: identifier";
        let result = parse_and_validate(input);
        assert!(
            result.warnings.iter().any(|w| w.code == "M3L-W005"),
            "Should warn about type mismatch on a model-level attribute usage"
        );
    }

    #[test]
    fn validate_w006_model_level_range_violation() {
        let input = "## priority ::attribute\n- type: number\n- range: 1..10\n- target: model\n\n## Task @priority(15)\n- id: identifier";
        let result = parse_and_validate(input);
        assert!(
            result.warnings.iter().any(|w| w.code == "M3L-W006"),
            "Should warn about a range violation on a model-level attribute usage"
        );
    }

    #[test]
    fn validate_w005_boolean_type_mismatch() {
        // Only ("number", String) and ("string", Number) were checked before —
        // a "boolean"-typed registry entry with a non-boolean argument went unchecked.
        let input = "## flag ::attribute\n- type: boolean\n- target: field\n\n## Task\n- x: integer @flag(5)";
        let result = parse_and_validate(input);
        assert!(
            result.warnings.iter().any(|w| w.code == "M3L-W005"),
            "Should warn when a boolean-typed attribute gets a non-boolean argument"
        );
    }

    #[test]
    fn validate_no_w005_boolean_correct_type() {
        let input = "## flag ::attribute\n- type: boolean\n- target: field\n\n## Task\n- x: integer @flag(true)";
        let result = parse_and_validate(input);
        assert!(
            !result.warnings.iter().any(|w| w.code == "M3L-W005"),
            "Should not warn when a boolean-typed attribute gets a boolean argument"
        );
    }

    #[test]
    fn validate_w008_required_attr_used_without_argument() {
        let input = "## priority ::attribute\n- type: number\n- required: true\n- target: field\n\n## Task\n- level: integer @priority";
        let result = parse_and_validate(input);
        assert!(
            result.warnings.iter().any(|w| w.code == "M3L-W008"),
            "Should warn when a required attribute is used bare (no explicit argument)"
        );
    }

    #[test]
    fn validate_w008_required_attr_used_without_argument_on_model() {
        let input = "## audited ::attribute\n- type: boolean\n- required: true\n- target: model\n\n## Task @audited\n- id: identifier";
        let result = parse_and_validate(input);
        assert!(
            result.warnings.iter().any(|w| w.code == "M3L-W008"),
            "Should warn when a required attribute is used bare on a model header"
        );
    }

    #[test]
    fn validate_no_w008_when_argument_given() {
        let input = "## priority ::attribute\n- type: number\n- required: true\n- target: field\n\n## Task\n- level: integer @priority(5)";
        let result = parse_and_validate(input);
        assert!(
            !result.warnings.iter().any(|w| w.code == "M3L-W008"),
            "Should not warn when a required attribute is used with an explicit argument"
        );
    }

    #[test]
    fn validate_no_w008_when_not_required() {
        let input = "## priority ::attribute\n- type: number\n- target: field\n\n## Task\n- level: integer @priority";
        let result = parse_and_validate(input);
        assert!(
            !result.warnings.iter().any(|w| w.code == "M3L-W008"),
            "Should not warn when a non-required attribute is used bare — default_value may apply"
        );
    }

    #[test]
    fn validate_w007_and_w008_fire_together_on_same_misuse() {
        // A required, field-only attribute used bare on a model header hits both checks:
        // wrong target (W007) and missing argument (W008) — the two are independent, not
        // mutually exclusive.
        let input = "## ledger ::attribute\n- type: boolean\n- required: true\n- target: field\n\n## StockMove @ledger\n- id: identifier";
        let result = parse_and_validate(input);
        assert!(
            result.warnings.iter().any(|w| w.code == "M3L-W007"),
            "Should still warn about the target mismatch"
        );
        assert!(
            result.warnings.iter().any(|w| w.code == "M3L-W008"),
            "Should also warn about the missing required argument"
        );
    }

    #[test]
    fn validate_w005_enum_value_type_mismatch() {
        // Registry attribute usages on an enum value (`- name: "…" @attr`, §3.1.8)
        // previously went entirely unchecked.
        let input = "## help ::attribute\n- type: string\n- target: value\n\n## Status ::enum\n- active: \"Active\" @help(5)";
        let result = parse_and_validate(input);
        assert!(
            result.warnings.iter().any(|w| w.code == "M3L-W005"),
            "Should warn about type mismatch on an enum-value attribute usage"
        );
    }

    #[test]
    fn validate_w007_enum_value_wrong_target() {
        let input = "## audited ::attribute\n- type: boolean\n- target: model\n\n## Status ::enum\n- active: \"Active\" @audited";
        let result = parse_and_validate(input);
        assert!(
            result.warnings.iter().any(|w| w.code == "M3L-W007"),
            "Should warn when a model-only attribute is used on an enum value"
        );
    }

    #[test]
    fn validate_no_w007_enum_value_when_target_matches() {
        let input = "## help ::attribute\n- type: string\n- target: value\n\n## Status ::enum\n- active: \"Active\" @help(\"In use\")";
        let result = parse_and_validate(input);
        assert!(
            !result.warnings.iter().any(|w| w.code == "M3L-W007"),
            "Should not warn when the enum value usage matches the declared target"
        );
    }

    #[test]
    fn validate_no_warning_for_unregistered_enum_value_attribute() {
        // §3.1.8: M3L assigns no meaning to enum value attributes that are never
        // registered via ::attribute — an open vocabulary is the documented design,
        // not a gap: this stays a no-op by design.
        let input = "## Status ::enum\n- active: \"Active\" @system";
        let result = parse_and_validate(input);
        assert!(
            result.warnings.is_empty(),
            "Should not warn about an unregistered enum value attribute"
        );
    }

    #[test]
    fn validate_qualified_namespace_ref() {
        let input = "## User\n- id: identifier\n\n## Order\n- buyer: Auth.User";
        let result = parse_and_validate(input);
        assert!(
            !result.errors.iter().any(|e| e.code == "M3L-E009"),
            "Should not report E009 for qualified namespace reference Auth.User when User is defined"
        );
    }

    #[test]
    fn validate_qualified_ref_unknown() {
        let input = "## Order\n- buyer: Auth.Customer";
        let result = parse_and_validate(input);
        assert!(
            result.errors.iter().any(|e| e.code == "M3L-E009"),
            "Should report E009 for Auth.Customer when Customer is not defined"
        );
    }

    #[test]
    fn validate_no_false_positives() {
        let input = "## Status ::enum\n- Active\n- Inactive\n\n## User\n- id: identifier @pk\n- status: Status";
        let result = parse_and_validate(input);
        assert!(result.errors.is_empty());
    }
}
