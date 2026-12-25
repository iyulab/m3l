use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

// ---------------------------------------------------------------------------
// Source location
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SourceLocation {
    pub file: String,
    pub line: usize,
    pub col: usize,
}

// ---------------------------------------------------------------------------
// Token types (internal, not serialized to JSON output)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenType {
    Namespace,
    Prefix,
    Model,
    Enum,
    Interface,
    View,
    Flow,
    Extension(String),
    AttributeDef,
    Section,
    Field,
    NestedItem,
    Blockquote,
    HorizontalRule,
    Blank,
    /// A hidden comment (`<!-- … -->`), all of its lines (§4.2.5).
    Comment,
    /// A hidden comment that never closes: it runs to the end of the file.
    UnclosedComment,
    Text,
}

#[derive(Debug, Clone)]
pub struct Token {
    pub token_type: TokenType,
    pub raw: String,
    pub line: usize,
    pub indent: usize,
    pub data: TokenData,
}

/// Typed token data — replaces the TS `Record<string, unknown>`.
#[derive(Debug, Clone, Default)]
pub struct TokenData {
    // Common
    pub name: Option<String>,
    pub label: Option<String>,
    pub description: Option<String>,
    pub comment: Option<String>,

    // Model / Enum / View / Interface
    pub inherits: Vec<String>,
    pub attributes: Vec<RawAttribute>,
    pub materialized: Option<bool>,
    /// Argument of a `::kind(arg)` header — `Asset` in `::aspect(Asset)`.
    pub kind_arg: Option<String>,

    // Field / Nested item
    pub type_name: Option<String>,
    pub type_params: Vec<ParamValue>,
    pub type_generic_params: Vec<String>,
    pub nullable: bool,
    pub array: bool,
    pub array_item_nullable: bool,
    pub default_value: Option<String>,
    pub is_directive: bool,
    pub is_import: bool,
    pub import_path: Option<String>,
    /// `@import "…" as <alias>` — the name the importing file qualifies the imported declarations with.
    pub import_alias: Option<String>,
    pub framework_attrs: Vec<String>,
    pub blockquote_desc: Option<String>,
    pub enum_value_description: Option<String>,

    // Binding: # Entity.Column[!]
    pub binding_entity: Option<String>,
    pub binding_column: Option<String>,
    pub binding_is_hard: bool,

    // Section
    pub kind_section: bool,

    // Code block
    pub code_block: Option<CodeBlock>,

    // Nested item key/value
    pub key: Option<String>,
    pub value: Option<String>,

    /// Text left over on a field line once the field syntax has read everything it reads —
    /// `name: type = default @attributes "description"`, in that order. Nothing reads it; the
    /// resolver reports it (`M3L-W010`) so that a default or description written out of order
    /// is not dropped without a word.
    pub unread: Option<String>,
    /// Attributes on a `::kind` header whose syntax takes none (`## Status ::enum @deprecated`) —
    /// only a model (an `::aspect` and a `::subtype` included) and a `::view` header read
    /// attributes. Reported (`M3L-W010`), not read.
    pub unread_attributes: Option<String>,
    /// Words on a header the header syntax has no place for — `oops` in `## Status ::enum oops` or
    /// `## Product oops`. Reported (`M3L-W010`); before, they were dropped or became the name.
    pub unread_words: Option<String>,
}

#[derive(Debug, Clone)]
pub struct CodeBlock {
    pub language: Option<String>,
    pub content: String,
}

#[derive(Debug, Clone)]
pub struct RawAttribute {
    pub name: String,
    pub args: Vec<AttrArgValue>,
    /// Parallel to `args` — whether the source wrapped that argument in
    /// `"..."`/`'...'` quotes. Same length as `args`; a backtick-delimited
    /// argument is always `false` here since its backticks are already part
    /// of the stored string.
    pub args_quoted: Vec<bool>,
    pub cascade: Option<String>,
}

// ---------------------------------------------------------------------------
// AST types (serialized to JSON — field names must match TS output exactly)
// ---------------------------------------------------------------------------

/// Union type for attribute/param arguments.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum AttrArgValue {
    String(String),
    Number(f64),
    Bool(bool),
}

/// Union type for field type params (string | number).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ParamValue {
    String(String),
    Number(f64),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FieldKind {
    #[default]
    Stored,
    Computed,
    Lookup,
    Rollup,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FieldAttribute {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub args: Option<Vec<AttrArgValue>>,
    /// Parallel to `args` — whether the source wrapped each argument in
    /// `"..."`/`'...'` quotes. `AttrArgValue` is `#[serde(untagged)]` (a bare
    /// scalar in JSON), so it has no room of its own to carry this; a
    /// formatter needs it to reproduce `@reference("User")` vs `@reference(User)`
    /// instead of collapsing both to the unquoted form.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "argsQuoted")]
    pub args_quoted: Option<Vec<bool>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cascade: Option<String>,
    /// A field-level `@unique`'s NULL policy, `"distinct"` or `"not_distinct"` (§3.3.4.3) — the same key and
    /// values a model-level `@unique` entry carries. Read out of `args`, which no longer holds it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nulls: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "isStandard")]
    pub is_standard: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "isRegistered")]
    pub is_registered: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CustomAttributeParsed {
    pub name: String,
    pub arguments: Vec<AttrArgValue>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CustomAttribute {
    pub content: String,
    pub raw: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parsed: Option<CustomAttributeParsed>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EnumValue {
    pub name: String,
    /// The display label written in parentheses after the name (`- open(Opened): "…"`) —
    /// the same `name(Label)` form fields and models use. Omitted when absent, so values
    /// without one serialize exactly as before this field existed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "type")]
    pub value_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<serde_json::Value>,
    /// Attributes declared on the value itself (`- legacy: "이관" @system`).
    ///
    /// M3L assigns no meaning to them — recording them is the parser's whole job,
    /// exactly as with [`FieldNode::attributes`]. Consumers (generators, linters)
    /// interpret. Kept `Option` rather than a plain `Vec` so values without
    /// attributes serialize identically to before this field existed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attributes: Option<Vec<FieldAttribute>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BindingDef {
    pub entity: String,
    pub column: String,
    pub is_hard: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LookupDef {
    pub path: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RollupDef {
    pub target: String,
    /// The `qualifiedName` of the declaration it names, as the resolver resolved it (§2.1.3) — absent when it names none.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "targetQualifiedName"
    )]
    pub target_qualified_name: Option<String>,
    pub fk: String,
    pub aggregate: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub field: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "where")]
    pub where_clause: Option<String>,
    /// Platform-specific filters (`where_raw:` with `platform:`, §10.7.5), one per platform.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub where_raw: Vec<PlatformExpression>,
}

/// A computed field's expressions (§4.4, §10.7): the portable one `@computed` declares, and one
/// platform-specific expression per platform from `@computed_raw`. Either may be absent, not both — an
/// implementation uses the raw expression for its platform when there is one, otherwise the portable one.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ComputedDef {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expression: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub raw: Vec<PlatformExpression>,
}

/// An expression declared for one platform (`@computed_raw(…, platform: …)`, §10.7.5).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlatformExpression {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub platform: Option<String>,
    pub expression: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DefaultValueType {
    Literal,
    Expression,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FieldNode {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "type")]
    pub field_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<Vec<ParamValue>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub generic_params: Option<Vec<String>>,
    pub nullable: bool,
    pub array: bool,
    #[serde(rename = "arrayItemNullable")]
    pub array_item_nullable: bool,
    pub kind: FieldKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_value: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_value_type: Option<DefaultValueType>,
    /// Whether the source wrapped a `Literal` default in `"..."` quotes
    /// (`= "active"` vs the bareword `= active`) — `None`/absent for an
    /// `Expression` default, where quoting doesn't apply.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "defaultValueQuoted")]
    pub default_value_quoted: Option<bool>,
    /// Whether an `Expression` default came from `` `...` `` backtick source
    /// (`= \`price * qty\`` vs the bareword-with-parens `= now()`) — both
    /// parse to `Expression`, but only the backtick form needs its delimiter
    /// restored on format. `None`/absent for a `Literal` default.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "defaultValueBacktick")]
    pub default_value_backtick: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub attributes: Vec<FieldAttribute>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub framework_attrs: Option<Vec<CustomAttribute>>,
    /// The model a `@reference(Model)` / `@fk(Model.field)` key points at: The `qualifiedName` of the declaration it names, as the resolver resolved it (§2.1.3) — absent when it names none.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "referenceQualifiedName"
    )]
    pub reference_qualified_name: Option<String>,
    /// When the type names a declaration — an enum, a model, an interface: The `qualifiedName` of the declaration it names, as the resolver resolved it (§2.1.3) — absent when it names none.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "typeQualifiedName"
    )]
    pub type_qualified_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lookup: Option<LookupDef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rollup: Option<RollupDef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub computed: Option<ComputedDef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub binding: Option<BindingDef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enum_values: Option<Vec<EnumValue>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<Vec<FieldNode>>,
    /// Set on a field that an `::extend` block added to this model.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin: Option<FieldOrigin>,
    /// The field's former names, oldest first, from `@renamed_from(...)` (§2.3.5). The attribute is not repeated in
    /// `attributes`. Absent when not declared; empty when declared without a name (an error, §10.5).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub renamed_from: Option<Vec<String>>,
    pub loc: SourceLocation,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ModelType {
    Model,
    Enum,
    Interface,
    View,
    Flow,
    Extension(String),
}

impl Serialize for ModelType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            ModelType::Model => serializer.serialize_str("model"),
            ModelType::Enum => serializer.serialize_str("enum"),
            ModelType::Interface => serializer.serialize_str("interface"),
            ModelType::View => serializer.serialize_str("view"),
            ModelType::Flow => serializer.serialize_str("flow"),
            ModelType::Extension(s) => serializer.serialize_str(s),
        }
    }
}

impl<'de> Deserialize<'de> for ModelType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        match s.as_str() {
            "model" => Ok(ModelType::Model),
            "enum" => Ok(ModelType::Enum),
            "interface" => Ok(ModelType::Interface),
            "view" => Ok(ModelType::View),
            "flow" => Ok(ModelType::Flow),
            _ => Ok(ModelType::Extension(s)),
        }
    }
}

/// How a view source joins a relation (§4.7.1): `join:` keeps only the rows that match, `left_join:` keeps every
/// row of what came before and leaves the joined relation's columns null where nothing matches.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum JoinKind {
    #[default]
    Inner,
    Left,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct JoinDef {
    /// `inner` for `join:`, `left` for `left_join:`. Always written; read as `inner` when absent.
    #[serde(default)]
    pub kind: JoinKind,
    pub model: String,
    /// The `qualifiedName` of the declaration it names, as the resolver resolved it (§2.1.3) — absent when it names none.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "qualifiedName"
    )]
    pub qualified_name: Option<String>,
    pub on: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ViewSourceDef {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// `from`: The `qualifiedName` of the declaration it names, as the resolver resolved it (§2.1.3) — absent when it names none.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "fromQualifiedName"
    )]
    pub from_qualified_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub joins: Option<Vec<JoinDef>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "where")]
    pub where_clause: Option<String>,
    /// Platform-specific filters (`- where_raw: "…" platform: …`, §10.7.5), one per platform.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub where_raw: Vec<PlatformExpression>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_by: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group_by: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub raw_sql: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language_hint: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RefreshDef {
    pub strategy: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interval: Option<String>,
}

/// Sections block — always has indexes, relations, behaviors, metadata,
/// plus arbitrary custom sections.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Sections {
    pub indexes: Vec<serde_json::Value>,
    pub relations: Vec<serde_json::Value>,
    pub behaviors: Vec<serde_json::Value>,
    pub metadata: BTreeMap<String, serde_json::Value>,
    #[serde(flatten)]
    pub custom: BTreeMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ModelBase {
    pub kind: String,
    pub model: String,
    /// The `qualifiedName` of the declaration it names, as the resolver resolved it (§2.1.3) — absent when it names none.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "qualifiedName"
    )]
    pub qualified_name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FieldOrigin {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prefix: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub namespace: Option<String>,
    pub source: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExtendedBy {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prefix: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub namespace: Option<String>,
    pub source: String,
    pub fields: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ModelNode {
    pub name: String,
    /// The declaration's qualified name (§2.1.3): `namespace.Name`, or the name alone in the default namespace — the
    /// key that tells two declarations of one short name apart, and what the `…QualifiedName` of a reference to it holds.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "qualifiedName"
    )]
    pub qualified_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(rename = "type")]
    pub model_type: ModelType,
    pub source: String,
    /// Namespace of the source file (`# Namespace: ...`), if any. Stamped at
    /// parse time so each declared type is self-describing — a consumer can map
    /// it to a schema and qualify cross-namespace references without re-deriving
    /// the file→namespace mapping.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub namespace: Option<String>,
    /// Owner declared by the source file's `# Prefix:` header, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prefix: Option<String>,
    /// Base model named by `::aspect(Base)` / `::subtype(Base)`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base: Option<ModelBase>,
    /// One entry per `::extend` block merged into this model, in merge order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub extended_by: Vec<ExtendedBy>,
    /// The model's former names, oldest first, from `@renamed_from(...)` on its header (§2.2.6). The attribute is
    /// not repeated in `attributes`. Absent when not declared; empty when declared without a name (an error, §10.5).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub renamed_from: Option<Vec<String>>,
    pub line: usize,
    pub inherits: Vec<String>,
    /// One entry per `inherits` entry, in order: the parent's `qualifiedName`, or null when the name resolves to none.
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        rename = "inheritsQualifiedNames"
    )]
    pub inherits_qualified_names: Vec<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub attributes: Vec<FieldAttribute>,
    pub fields: Vec<FieldNode>,
    pub sections: Sections,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub materialized: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_def: Option<ViewSourceDef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refresh: Option<RefreshDef>,
    pub loc: SourceLocation,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EnumNode {
    pub name: String,
    /// The declaration's qualified name (§2.1.3): `namespace.Name`, or the name alone in the default namespace — the
    /// key that tells two declarations of one short name apart, and what the `…QualifiedName` of a reference to it holds.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "qualifiedName"
    )]
    pub qualified_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(rename = "type")]
    pub enum_type: ModelType, // always ModelType::Enum
    pub source: String,
    /// Namespace of the source file (`# Namespace: ...`), if any. See `ModelNode::namespace`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub namespace: Option<String>,
    /// Owner declared by the source file's `# Prefix:` header, if any. See `ModelNode::prefix`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prefix: Option<String>,
    pub line: usize,
    pub inherits: Vec<String>,
    /// One entry per `inherits` entry, in order: the parent's `qualifiedName`, or null when the name resolves to none.
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        rename = "inheritsQualifiedNames"
    )]
    pub inherits_qualified_names: Vec<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub values: Vec<EnumValue>,
    pub loc: SourceLocation,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProjectInfo {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Diagnostic {
    pub code: String,
    pub severity: DiagnosticSeverity,
    pub file: String,
    pub line: usize,
    pub col: usize,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DiagnosticSeverity {
    Error,
    Warning,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AttributeRegistryEntry {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub target: Vec<String>,
    #[serde(rename = "type")]
    pub attr_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub range: Option<(f64, f64)>,
    pub required: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "defaultValue")]
    pub default_value: Option<AttrArgValue>,
}

/// One `# Prefix:` header seen while lexing a file, valid or not. The parser records
/// every occurrence (not only the one it stamps) so the resolver can diagnose a
/// malformed value, a repeated header, or a header that arrived after the file's
/// first declaration (`M3L-E019`).
#[derive(Debug, Clone)]
pub struct PrefixHeader {
    /// The raw text after `Prefix:`, before validity is checked.
    pub value: String,
    pub line: usize,
    /// True when this header appeared before any model, enum, interface, view, flow,
    /// or extend block in the file — only such a header is eligible to be stamped.
    pub before_first_declaration: bool,
}

/// A `::extend` header that carried a parenthesised argument.
///
/// `::extend` takes its target from the model name, so the argument means nothing and is
/// discarded. Recorded here rather than reported in the parser for the same reason
/// [`PrefixHeader`] is: the parser collects no diagnostics, and the resolver is where a file's
/// findings are turned into errors.
#[derive(Debug, Clone, PartialEq)]
pub struct ExtendKindArg {
    /// The name the block was declared under — the target `::extend` will actually use.
    pub declared_name: String,
    /// The text inside the parentheses, empty for `::extend()`.
    pub arg: String,
    pub line: usize,
    pub file: String,
}

/// Text an element header carried that the header syntax does not read — a second description
/// string, a quote that never closes, or attributes on a kind whose header takes none. Recorded by
/// the parser, reported by the resolver as `M3L-W010`, like [`UnreadFieldText`].
#[derive(Debug, Clone, PartialEq)]
pub struct UnreadHeaderText {
    /// The model, enum, interface, view or flow the header declares.
    pub element: String,
    pub text: String,
    /// What the text is — the resolver words the warning by it.
    pub part: UnreadHeaderPart,
    pub line: usize,
    pub file: String,
}

/// Which part of a header went unread.
#[derive(Debug, Clone, PartialEq)]
pub enum UnreadHeaderPart {
    /// A second description string, or a quote that never closes.
    Quoted,
    /// Attributes on a `::kind` header — the kind is named — whose syntax takes none.
    Attributes { kind: String },
    /// Words that are none of the header's parts — name, label, parents, attributes, description.
    Words,
}

/// Text a field line carried that the field syntax does not read — recorded by the parser,
/// reported by the resolver as `M3L-W010`, the same split [`ExtendKindArg`] uses.
#[derive(Debug, Clone, PartialEq)]
pub struct UnreadFieldText {
    /// The model, interface or view the field belongs to.
    pub element: String,
    pub field: String,
    pub text: String,
    /// What to do about it, when the text was left unread somewhere other than the field line's own order — a
    /// rollup `platform:` with no `where_raw:` to name. `None` gives the field-line hint.
    pub hint: Option<&'static str>,
    pub line: usize,
    pub file: String,
}

/// An `@import` line: the path as written, its alias (`as name`, §10.6.2) if any, and where it was written.
#[derive(Debug, Clone, PartialEq)]
pub struct ImportDecl {
    pub path: String,
    pub alias: Option<String>,
    pub line: usize,
}

/// Intermediate result from parsing a single file (not directly serialized as final output).
#[derive(Debug, Clone)]
pub struct ParsedFile {
    pub source: String,
    pub namespace: Option<String>,
    /// The value stamped on this file's declarations — only a valid value from the
    /// first `# Prefix:` header that precedes the file's first declaration. See
    /// [`PrefixHeader`] for every header the file actually contained.
    pub prefix: Option<String>,
    pub models: Vec<ModelNode>,
    pub enums: Vec<EnumNode>,
    pub interfaces: Vec<ModelNode>,
    pub views: Vec<ModelNode>,
    pub flows: Vec<ModelNode>,
    pub extensions: BTreeMap<String, Vec<ModelNode>>,
    pub attribute_registry: Vec<AttributeRegistryEntry>,
    /// Every `@import` in this file, in source order (for circular import detection).
    pub imports: Vec<ImportDecl>,
    /// Every `# Prefix:` header the lexer found in this file, in source order.
    pub prefix_headers: Vec<PrefixHeader>,
    /// Every `::extend` header that carried a parenthesised argument, in source order.
    pub extend_kind_args: Vec<ExtendKindArg>,
    /// Every field line with text the field syntax did not read, in source order.
    pub unread_field_text: Vec<UnreadFieldText>,
    /// Header text no syntax read — see [`UnreadHeaderText`].
    pub unread_header_text: Vec<UnreadHeaderText>,
    /// The line of a hidden comment that never closes (`M3L-E038`); there is at most one, as it takes the rest of the file.
    pub unclosed_comment: Option<usize>,
}

/// Final AST — top-level JSON output.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct M3lAst {
    #[serde(rename = "parserVersion")]
    pub parser_version: String,
    #[serde(rename = "astVersion")]
    pub ast_version: String,
    pub project: ProjectInfo,
    pub sources: Vec<String>,
    pub models: Vec<ModelNode>,
    pub enums: Vec<EnumNode>,
    pub interfaces: Vec<ModelNode>,
    pub views: Vec<ModelNode>,
    pub flows: Vec<ModelNode>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub extensions: BTreeMap<String, Vec<ModelNode>>,
    #[serde(rename = "attributeRegistry")]
    pub attribute_registry: Vec<AttributeRegistryEntry>,
    /// Every `@import` of the files read, in file then source order — omitted when there are none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub imports: Vec<ImportNode>,
    pub errors: Vec<Diagnostic>,
    pub warnings: Vec<Diagnostic>,
}

/// An `@import` as the resolver read it (§5.1, §10.6): where it was written, what it wrote, and the file it names.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ImportNode {
    /// The importing file (a `sources` entry).
    pub file: String,
    pub line: usize,
    /// The path as written.
    pub path: String,
    /// `as <alias>` (§10.6.2) — names written `alias.Name` in the importing file name the declarations of `target`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alias: Option<String>,
    /// The file read that the path names (§10.6.1 — relative to the importing file, or the project root), or none when
    /// it names no file of the set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct ValidateOptions {
    pub strict: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ValidateResult {
    pub errors: Vec<Diagnostic>,
    pub warnings: Vec<Diagnostic>,
}
