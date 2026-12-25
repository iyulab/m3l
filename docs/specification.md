# Meta Model Markup Language (M3L) Specification

## Table of Contents
1. [Introduction](#1-introduction)
   1. [Core Principles](#11-core-principles)
   2. [Document Structure](#12-document-structure)
   3. [Expression Patterns](#13-expression-patterns)
   4. [Notation Principles](#14-notation-principles)
   5. [Markdown Rendering Principles](#15-markdown-rendering-principles)
   6. [Specification Status and Conformance Scope](#16-specification-status-and-conformance-scope)
2. [Basic Syntax](#2-basic-syntax)
   1. [Namespace Definition](#21-namespace-definition)
   2. [Model Definition](#22-model-definition)
   3. [Field Definition](#23-field-definition)
   4. [Data Type Notation](#24-data-type-notation)
   5. [Attribute Notation](#25-attribute-notation)
3. [Special Elements](#3-special-elements)
   1. [Enum Definition](#31-enum-definition)
   2. [Relationship Definition](#32-relationship-definition)
   3. [Index Definition](#33-index-definition)
   4. [Inheritance and Interfaces](#34-inheritance-and-interfaces)
   5. [Metadata Definition](#35-metadata-definition)
4. [Advanced Features](#4-advanced-features)
   1. [Composite Key Definition](#41-composite-key-definition)
   2. [Comments and Documentation](#42-comments-and-documentation)
   3. [Behavior Definition](#43-behavior-definition)
   4. [Computed Fields (Row-Level)](#44-computed-fields-row-level)
   5. [Lookup Fields](#45-lookup-fields)
   6. [Rollup Fields](#46-rollup-fields)
   7. [Derived Views](#47-derived-views)
   8. [Conditional Fields](#48-conditional-fields)
   9. [Complex Data Structures](#49-complex-data-structures)
   10. [Validation Rules](#410-validation-rules)
   11. [Templates and Generics](#411-templates-and-generics)
5. [External References](#5-external-references)
   1. [Imports](#51-imports)
   2. [External Schema References](#52-external-schema-references)
   3. [Project Configuration](#53-project-configuration)
6. [Versioning and Migration](#6-versioning-and-migration)
   1. [Schema Versioning](#61-schema-versioning)
   2. [Migration Notation](#62-migration-notation)
7. [Complete Examples](#7-complete-examples)
   1. [Content Management Example](#71-content-management-example)
   2. [Order Processing Example](#72-order-processing-example)
8. [Extensions](#8-extensions)
   1. [Enhanced Documentation](#81-enhanced-documentation)
   2. [Basic Constraints](#82-basic-constraints)
   3. [Advanced Field Types](#83-advanced-field-types)
   4. [Cascade Behavior for Foreign Keys](#84-cascade-behavior-for-foreign-keys)
9. [Best Practices and Anti-patterns](#9-best-practices-and-anti-patterns)
   1. [Recommended Practices](#91-recommended-practices)
10. [Appendix](#10-appendix)
    1. [Terminology](#101-terminology)
    2. [Mapping to Implementation](#102-mapping-to-implementation)
    3. [Formal Grammar (PEG)](#103-formal-grammar-peg)
    4. [Type Catalog](#104-type-catalog)
    5. [Error Catalog](#105-error-catalog)
    6. [Import Resolution](#106-import-resolution)
    7. [Expressions](#107-expressions)
    8. [Standard Attribute Catalog](#108-standard-attribute-catalog)

## 1. Introduction

M3L (Meta Model Markup Language) is a markdown-based language for defining data models and schemas. It is platform-independent, not bound to any specific programming language or database system, and aims to express data structures and relationships clearly and concisely.

### 1.1 Core Principles

- **Conciseness**: Providing maximum expressiveness with minimal syntax
- **Readability**: Easy to understand with a structure close to natural language
- **Platform Independence**: Not bound to any specific programming language or database
- **Flexibility**: Offering various expression styles for different contexts while maintaining consistency
- **Extensibility**: Flexible structure accommodating various data modeling requirements
- **Compatibility**: M3L documents are valid markdown files that render as meaningful, readable documentation in standard viewers (GitHub, Notion, Obsidian, etc.) without requiring a dedicated M3L parser. Syntax choices must not break or degrade the viewing experience in common markdown renderers
- **AI-Friendly**: Structured format that AI agents can easily interpret and process

### 1.2 Document Structure

In M3L, markdown header levels define document structure with specific meanings:

- **# (H1)**: Document title and namespace
  - Example: `# Domain Data Model` or `# Namespace: domain.example`
  - Recommendation: Only one per document

- **## (H2)**: Main element definitions
  - Defines core elements like models, enums, interfaces
  - Example: `## Person` or `## StatusValue ::enum`

- **### (H3)**: Sections within models
  - Divides sections for indexes, behaviors, metadata, kind contexts, etc.
  - Example: `### Indexes`, `### Relations`, `### Metadata`, `### Lookup`, `### Rollup`, `### Computed`

### 1.3 Expression Patterns

M3L provides multiple ways to express the same concepts:

- **Simple Format**: Concise one-line expressions (recommended)
  - Example: `- name: string(200) @required`

- **Extended Format**: Multi-line expressions for complex definitions
  - Example: Using nested items for validation rules
  ```markdown
  - email
    - type: string(100)
    - unique: true
    - validate: email
  ```

- **Section Format**: Definitions grouped within dedicated sections (for related elements)
  - Example: Using `### Relations` to group all relationships
  ```markdown
  ### Relations
  - >author
    - target: Person
    - from: author_id
  ```

- **Derived Patterns**: Cross-model expressions for lookup, aggregation, and view composition
  - Lookup: `@lookup(fk_field.target_field)` — Reference a value through a relationship
  - Rollup: `@rollup(Target.fk, aggregate(field))` — Aggregate across a 1:N relationship
  - View: `## ViewName ::view` — Compose multiple models into a read-only virtual model

### 1.4 Notation Principles

- **Not Null by Default**: All fields are considered non-null by default
- **Explicit Null Allowance**: Use `?` suffix after the type to allow null values
- **Conciseness**: Use the most concise notation unless special cases require otherwise
- **Meaning-Centered**: M3L focuses on the meaning and relationships of data rather than implementation details
- **Flexibility**: Provides various expression styles to choose the most appropriate for each situation
- **Consistency**: Similar concepts are expressed in similar ways throughout a document
- **Progressive Disclosure**: Simple elements can be expressed simply, complex elements have dedicated constructs

### 1.5 Markdown Rendering Principles

M3L files serve dual purposes: machine-parseable schema definitions and human-readable documentation. The following principles govern syntax decisions:

1. **No Rendering Breakage**: M3L syntax must not produce broken links, unintended formatting, or layout corruption in major markdown viewers
2. **Visual Semantics**: Different structural elements (fields, enums, sections) should be visually distinguishable when rendered
3. **Scannable Layout**: Documents should be navigable via standard markdown features (TOC generation, header anchors, search)
4. **Graceful Density**: Single lines should remain readable without horizontal scrolling on typical screen widths (~100 characters)
5. **Standard Elements Only**: M3L uses only standard markdown elements (headers, lists, blockquotes, inline code, fenced code blocks, horizontal rules, HTML comments). No extended markdown syntax (footnotes, definition lists, task lists) is required.

A list item starts with `-`, `*` or `+`, as in Markdown; the three mean the same. This document writes `-`.

#### 1.5.1 Markdown-Safe Characters

The following table shows M3L special characters and their markdown safety status:

| Character | M3L Usage | Markdown Meaning | Safety |
|---|---|---|---|
| `#` | Inline comment | Header | ⚠️ Safe in list items only |
| `@` | Attribute prefix | Email (in some parsers) | ✅ Safe |
| `?` | Nullable suffix | — | ✅ Safe |
| `!` | NO ACTION cascade | Bold/emphasis (in combos) | ✅ Safe |
| `!!` | RESTRICT cascade | — | ✅ Safe |
| `>` | Blockquote docs | Blockquote | ✅ Intentional |
| `[]` | Framework attrs | Link syntax | 🔴 Wrap in backticks |
| `()` | Type parameters | Link URL | ✅ Safe in list context |
| `::` | Type indicator | — | ✅ Safe |
| `<>` | Many-to-many rel | HTML tag | ⚠️ May be stripped |
| `---` | Model separator | Horizontal rule | ✅ Intentional |
| `` ` `` | Expression wrap + Framework attr | Inline code | ✅ Intentional |

**`<>` Notation**: The many-to-many relationship symbol `<>` may be interpreted as an HTML tag in some viewers and stripped from output. In rendered documentation contexts, prefer the explicit Relations section format:

```markdown
### Relations
- tags
  - target: Tag
  - cardinality: many-to-many
```

### 1.6 Specification Status and Conformance Scope

Most sections open with a status blockquote:

> **Status: Implemented** — Fully supported in `m3l-core` parser.

Every such marker answers exactly one question: **how much of that section the
reference parser and validator cover.**

| Marker | Meaning |
|---|---|
| **Implemented** | The reference parser accepts the syntax and surfaces it in the AST; where the blockquote names a validator rule, that rule is enforced. |
| **Partial** | Part of the section is covered; the blockquote names what is not. |
| **Planned** | The syntax is specified, but the reference parser does not accept it yet. |

#### 1.6.1 What a status marker does not say

**Code generation is outside every status marker in this document.** M3L defines a
language and an AST; turning that AST into tables, classes, forms, or migrations is a
consumer's concern. `Status: Implemented` means the construct reaches the AST — never
that a consumer acts on it. A construct can be fully implemented here and consumed by
nothing.

**Value-level enforcement is outside it too.** The parser reads a document; it never
sees the data the document describes. Where this specification states a format, a
range, or a bound on *values*, that statement binds consumers, is not checked by the
parser, and is not reported by any status marker.

#### 1.6.2 Normative and unenforced are independent

A statement here can be normative and unenforced at the same time. Read every
requirement as addressed to you unless a status marker says the reference
implementation already covers it.

This matters most where a requirement has **two halves designed against each other**.
Adopting one half alone does not yield half the requirement — it yields a surface that
carries the cost of the adopted half without the guarantee that justified it. §10.4.2
is the worked example, and the reason that section states its own coupling explicitly.

## 2. Basic Syntax

### 2.1 Namespace Definition
> **Status: Implemented** — Fully supported in `m3l-core` parser.

Namespaces logically group models and schemas.

```markdown
# Namespace: domain.example
```

Or

```markdown
# Domain Data Model
```

#### 2.1.1 Nested Namespaces

Nested namespaces can be defined using dot notation:

```markdown
# Namespace: domain.example.inventory
```

#### 2.1.2 Multiple Namespaces in One Document

For multiple namespaces in a single document:

```markdown
# Namespace: domain.common

# Namespace: domain.specific
```

> **Recommendation**: Prefer one namespace per document for clarity.

#### 2.1.3 Namespace Resolution Rules

**Rule 1 — Membership**: A model belongs to the nearest `# Namespace:` declaration above it. Models without a namespace declaration belong to the default namespace (`_default`).

```markdown
# Namespace: domain.sales

## Order          ← domain.sales.Order
## OrderItem      ← domain.sales.OrderItem

# Namespace: domain.inventory

## Product        ← domain.inventory.Product
```

**Rule 2 — Intra-document resolution**: Short names are resolved by searching the same namespace first, then the entire document. If not found, a parser error is raised.

```markdown
# Namespace: domain.sales

## Order
- product_id: identifier @reference(Product)
  # 1st: Search domain.sales.Product → not found
  # 2nd: Search entire document → domain.inventory.Product found → resolved
```

**Rule 3 — Cross-document resolution**: References to models in other files require `@import`. Use qualified names or aliases.

```markdown
@import "inventory/models.m3l" as inventory

## Order
- product_id: identifier @reference(inventory.Product)
```

**Rule 4 — Ambiguity resolution**: If the same short name exists in multiple namespaces and the reference is ambiguous, the parser raises an error. Use a qualified name to resolve.

```markdown
# Error: Product exists in both domain.sales and domain.inventory
- product_id: identifier @reference(Product)  # AMBIGUOUS ERROR

# Fix: Use qualified name
- product_id: identifier @reference(domain.inventory.Product)
```

> **Status: Implemented** — inheritance parents (`: Parent`, including an enum's), model references (`@reference`,
> `@fk`, lookup hops, rollup targets, a view's `from`/`join` and `@from`), base models (`::aspect(core.Asset)` /
> `::subtype`) and extend targets (`## core.Asset ::extend`) resolve by these rules: a name qualified by an import's
> alias names the declaration in the imported file (Rule 3, §10.6.2), any other qualified name its namespace, and a
> short name is looked up in the referring namespace, then the referring file, then every file read. The same short
> name declared in two namespaces is two declarations, not an error; a reference that still fits more than one is
> `M3L-E008` at the referring declaration (Rule 4).
>
> **The AST carries the resolution.** Every declaration has a `qualifiedName` — `namespace.Name`, or the name alone
> in the default namespace — and beside every name a declaration writes is the `qualifiedName` of the declaration it
> resolved to: `inheritsQualifiedNames` (one per `inherits` entry, null for one that resolves to none),
> `base.qualifiedName`, a key's `referenceQualifiedName`, a field's `typeQualifiedName` (when the type names an enum,
> model or interface), `rollup.targetQualifiedName`, and a view source's `fromQualifiedName` and each join's
> `qualifiedName`. A name is resolved where it is written, so a field a model inherits or an `::extend` block adds keeps
> the resolution made in the file that wrote it. A name that resolves to none, or to more than one, has no
> `…QualifiedName` — the diagnostic for it says why. Lookup hops and `@from` relations are not repeated: they follow
> the keys and sources that carry one.

### 2.2 Model Definition
> **Status: Implemented** — Fully supported in `m3l-core` parser.

Models are the basic units of data structure in M3L.

#### 2.2.1 Basic Model Definition Syntax

```markdown
## ModelName(Label)

Brief description of the model.

- field1: type @attribute
- field2: type @attribute
```

Components:
- **ModelName**: Identifier for the model (required)
- **Label**: Display name for the model (in parentheses, optional)
- **Description**: Description of the model (optional)
- **Fields**: List of fields composing the model (required)

Example:

```markdown
## Product(Product)

A product represents an item available for purchase.

- id: identifier @primary
- name: string(200)
- price: decimal(10, 2)
```

#### 2.2.2 Model Definition with Inheritance

Models can inherit from other models or interfaces:

```markdown
## Product : BaseModel, Searchable

A product represents an item available for purchase.

- name: string(200)
- price: decimal(10, 2)
```

#### 2.2.3 Model Metadata

Model-level metadata can be defined:

```markdown
## Product

- name: string(200)
- price: decimal(10, 2)

### Metadata
- domain: "retail"
- versioning: true
```

#### 2.2.4 Model Visibility and Access Control

Model visibility can be defined:

```markdown
## Product @public

## SystemSettings @private
```

`@public`/`@private` are the only visibility attributes M3L defines. An earlier draft of §10.8.3
also catalogued a separate `@visibility(level)` attribute; it was never given a consistent target
or value domain across the specification and has been removed — `@public`/`@private` are not
aliases for it, they are the sole mechanism.

#### 2.2.5 Model Separation

Models are primarily separated by `##` headers. For documents with complex or lengthy models, horizontal rules (`---`) may be used between models to provide additional visual separation:

```markdown
## Product : BaseModel
- name: string(200)
- price: decimal(10,2) @min(0)

### Relations
- @relation(category, -> Category, from: category_id)

---

## Order : BaseModel
- order_number: string(20) @unique
- customer_id: identifier @reference(Customer)
```

**Usage Guidelines:**
- Horizontal rules are optional — omit them for short, simple models
- Place the rule between the last content of one model and the next model's `##` header
- Use consistently within a document: either all model boundaries have rules, or none do
- Do NOT use horizontal rules within a model (between fields and sections)
- The M3L parser treats horizontal rules as whitespace (ignored)

#### 2.2.6 Former Names (`@renamed_from`)

A model describes the present. When a model or a stored field is renamed, two versions of the model
differ by one name — and that difference reads exactly like a removal plus an unrelated addition.
Nothing in either version separates the two, yet they have opposite consequences for data: a rename
keeps the stored data under the new name, a removal plus an addition starts the new name empty.
`@renamed_from` writes the identity down where the rename happened:

```markdown
## Customer @renamed_from(Client)
- id: identifier @pk
- display_name: string(200) @renamed_from(name)
- tier_code: string(20) @renamed_from(level, tier)
```

- On a **model header** it names the model's former names; on a **field** (§2.3.5) the field's former
  names within the same model.
- **Several names are a history, oldest first**: `@renamed_from(level, tier)` reads «`level` became
  `tier`, and `tier` became `tier_code`». That is the order the renames happened and the order an
  implementation replays them in for storage still at the oldest name; the next rename is appended.
- **A former name is a name, never a reference.** `@reference(Client)` does not resolve to `Customer`;
  every reference is updated in the same change, as without this declaration. It adds history, not an
  alias. A former name is unqualified — a rename stays within its namespace (§2.1).

**Where it applies.** Only where something is stored under a name:

| Element | Applies | Why |
|---|---|---|
| Model (`##`, including `::aspect` and `::subtype`) | ✅ | A model is stored under its name |
| Stored field, including one an `::extend` block adds | ✅ | A field is stored under its name |
| Inherited field | on the parent | It is declared once; its rename holds for every model that inherits it |
| `@computed(…) @persisted` | ✅ | It has storage (optional — it is recomputable) |
| `::view` (also `@materialized`), `::extend` header | ❌ | A view's rows are derived; an extend block names its target, whose own header carries the rename |
| Derived field without storage (`@computed`, `@lookup`, `@rollup`, view fields) | ❌ | No stored value carries over |
| Enum value | ❌ | Renaming a value rewrites stored *data* — a data migration, not a rename |
| Relationship name (`### Relations`, `@relation`) | ❌ | A navigation name is not stored |

A declaration where it does not apply is an error, not ignored (`M3L-E031`, §10.5): an author who
writes it expects it to act. On an `::extend` header it is reported as any attribute there is — the
header takes none, so it is not read (`M3L-W010`).

**Lifetime.** The language does not require a declaration to be removed and defines no point after
which it is stale: a model cannot know which of its databases are already past a rename. Keeping one
is harmless to an implementation that records what it applied; removing it too early is the failure it
prevents. **Keep a declaration until every storage built from the model is known to be past it, then
remove it in a change of its own.**

**Parsed form.** The names arrive as their own key — `renamed_from: ["Client"]` on the model node,
`renamed_from: ["level", "tier"]` on the field node, absent when not declared — and the attribute is
not repeated in the node's `attributes` (one fact, one place; the same rule as §3.2.4's «One parsed
form for every spelling»). A field in the extended format (§2.3.2) writes the same declaration as an
item — `- renamed_from: level, tier` — and it arrives in the same key, after any names its line
declares.

**What implementations do.** An implementation that produces or changes storage may use the
declaration to emit a rename instead of a removal plus an addition, in the order the history gives and
only for a former name whose storage still exists. One that does not act on it says so; it does not
treat the declaration as an ordinary attribute and drop it. Moving a model between namespaces and
changing a file's `# Prefix:` are not renames in this sense.

### 2.3 Field Definition
> **Status: Implemented** — Fully supported in `m3l-core` parser.

Fields define individual attributes of a model.

#### 2.3.1 Basic Field Format (Recommended)

```markdown
- fieldName: type @attribute @attribute(value) "description"
```

Components:
- **fieldName**: Name of the field used as an identifier
- **type**: Data type of the field (required)
- **attribute**: Additional information starting with @ (optional)
- **description**: Field description in quotes (optional)

Example:

```markdown
- id: identifier @primary
- name: string(200) @searchable "Product name"
- price: decimal(10, 2) @min(0) "Price in USD"
- category_id: identifier? @reference(Category) "Optional category"
- created_at: timestamp = now() "Creation timestamp"
```

#### 2.3.1.1 Shortened Type Notations

For common data patterns, M3L provides convenient shorthand types:

```markdown
- email: email @unique           # Equivalent to: string(320) with email validation
- phone: phone                   # Equivalent to: string(20) with phone validation
- url: url                       # Equivalent to: string(2048) with URL validation
- money: money                   # Equivalent to: decimal(19,4)
- percentage: percentage         # Equivalent to: decimal(5,2) with 0-100 range
```

The reference parser expands none of these — it reports the type name unchanged, so each
consumer carries the table itself. §10.4.2 states what each bound is sized against, and
which one cannot be adopted without its validation half.

#### 2.3.2 Extended Field Format (For Complex Cases Only)

**Use Basic Format whenever possible.** Extended format is only for very complex field definitions:

```markdown
- fieldName
  - type: type
  - attribute1: value
  - attribute2: true
  - description: "Detailed description"
```

Example:

```markdown
- email
  - type: string(100)
  - unique: true
  - index: true
  - description: "Primary contact email address"
  - validate: email
```

**Prefer Basic Format:** `- email: email @unique @index "Primary contact email"`

The extended format is another spelling of the basic one, not a second dialect: `type:` takes a type exactly as a
field line writes it — parameters, generics, `?` and `[]` included (`- type: decimal(10,2)?`) — and an item's value is
read as the arguments of the attribute it names, so `- check: "len > 0", name: "nonempty"` is
`@check("len > 0", name: "nonempty")`. For an attribute that is written bare (§10.8 — no arguments, or only
optional ones), `true` is the bare attribute and `false` is its absence: `- unique: true` is `@unique`, `- index: false`
declares no index. Any other attribute keeps a boolean as its argument — `- default: false` is `@default(false)`.

#### 2.3.3 Field Metadata

Field-specific metadata can be added:

```markdown
- title: string(200)
  - metadata:
    - importance: 2.0
    - display_priority: 1
```

#### 2.3.4 Line Length Guidelines

To maintain readability in markdown viewers, field definitions should follow these guidelines:

**Short Form (recommended, ~80 characters or fewer):**
Use when a field has up to 3 attributes.

```markdown
- email: string(320) @unique @index "Primary contact email"
- price: decimal(10,2) @min(0)
```

**Threshold: When to Switch to Extended Form**
Switch to extended format when any of these apply:
- Total line length exceeds approximately 80 characters
- Field has more than 3 `@` attributes
- Description text is longer than a short phrase
- Complex validation or business rules need explanation

**Extended Form (for complex definitions):**

```markdown
- blocked_user_id: identifier
  - reference: User
  - on_delete: no_action
  - index: true
  - searchable: true
  - description: "The user who has been blocked from this account"
```

#### 2.3.5 Former Field Names

A stored field states its former names with `@renamed_from` on its line, oldest first:

```markdown
- display_name: string(200) @renamed_from(name)
```

The rules — where it applies, history order, lifetime, parsed form — are §2.2.6's.

### 2.4 Data Type Notation
> **Status: Implemented** — Fully supported in `m3l-core` parser.

M3L provides consistent rules for denoting data types:

#### 2.4.1 Basic Type Notation
- Type names are written in lowercase: `string`, `integer`, `boolean`, etc.
- Type parameters are written in parentheses: `string(100)`, `decimal(10,2)`
- Implementation types vary based on the platform or language used

#### 2.4.2 Nullable Types
- Add a question mark (`?`) after the type to indicate nullable types: `string?`, `integer?`
- Fields not explicitly marked are considered required by default

#### 2.4.3 Array Types
- Add square brackets (`[]`) after the type to indicate array types: `string[]`, `integer[]`
- Arrays of nullable items: `string?[]` (array of nullable strings)
- Nullable arrays: `string[]?` (a nullable array of strings)

#### 2.4.4 Common Type Usage Examples
```markdown
- username: string(50)      # Required string with max length 50
- bio: text?                # Nullable text
- tags: string[]            # Array of strings
- amount: decimal(10,2)     # Decimal number with precision 10, scale 2
- is_active: boolean = true # Boolean with default value true
```

#### 2.4.5 Derived Field Type Inference

Derived fields can infer their type from the source:

- **Lookup**: Follows the source field type. `@lookup(product_id.name)` inherits the type of `Product.name`.
- **Rollup**: Determined by aggregate function — `count` → `integer`, `sum` → source type, `avg` → `decimal`.
- **Computed**: Inferred from expression or explicitly specified.

```markdown
# Explicit type (recommended)
- product_name: string @lookup(product_id.name)

# Type inference (follows source field type)
- product_name: @lookup(product_id.name)
```

### 2.5 Attribute Notation
> **Status: Implemented** — Fully supported in `m3l-core` parser.

In M3L, the `@` prefix is used to define attributes of fields or models. These can be interpreted as constraints, validations, behaviors, etc.

#### 2.5.1 Attribute Notation Rules

- All attributes start with the `@` symbol
- Attributes can be placed at the end of field definitions or on separate lines
- Attributes can have values or be used standalone

#### 2.5.2 Attribute Formats

1. **Standalone Attributes**: `@attributeName`
   ```markdown
   - username: string(50) @unique
   ```

2. **Attributes with Values**: `@attributeName(value)`
   ```markdown
   - description: text @description("User profile description")
   ```

3. **Default Value Attributes**: `= value` (recommended) or `@default(value)`
   ```markdown
   - status: string = "active"
   - count: integer @default(0)
   ```

4. **Attribute-Only Lines**:
   ```markdown
   - @meta(version, "1.0")
   ```

#### 2.5.3 Attribute Usage Examples

```markdown
- id: identifier @primary @generated
- username: string(50) @unique @searchable
- age: integer = 18 @min(13) @max(120)
- parent_id: identifier? @reference(Category)
```

#### 2.5.4 Attribute Precedence

When attributes might conflict, the precedence order is:
1. Explicit field-level attributes
2. Inherited attributes
3. Model-level default attributes

```markdown
## ModelWithDefaults
- @default_attribute(description, "No description provided")

- field1: string  # Gets default description: "No description provided"
- field2: string @description("Overrides the model-level default")
```

### 2.5.5 Advanced Default Value Expressions

Default values can be more than simple constants. M3L supports various forms of default value expressions.

#### 2.5.5.1 System Functions as Default Values

```markdown
- created_at: timestamp = now()
- uuid: string = generate_uuid()
- expiry_date: date = date_add(today(), 1, 'year')
```

#### 2.5.5.2 Computed Values as Defaults

```markdown
- discount_price: decimal(10, 2) = price * 0.9
```

#### 2.5.5.3 Conditional Default Values

```markdown
- status: string = if(is_verified, "active", "pending")
```

#### 2.5.5.4 Expression Defaults (Backtick Syntax)

Backtick-wrapped default values explicitly mark the value as an expression rather than a literal:

```markdown
- status: string = "active"          # Literal string (default_value_type: literal); 'active' reads the same
- created_at: timestamp = `now()`    # Expression (default_value_type: expression)
- discount: decimal = `price * 0.9`  # Expression (default_value_type: expression)
```

The parser sets `default_value_type` to distinguish between literal values and expressions. Backtick-wrapped values are rendered as inline code in markdown viewers, providing visual distinction between data and logic.

#### 2.5.5.5 Backtick Expressions in Attribute Arguments

Attribute arguments can use backtick syntax for expressions, avoiding quote escaping issues:

```markdown
- profit: decimal @computed(`(price - cost) / price * 100`)
- email: string @validate(pattern(`^[\w.]+@[\w.]+$`))
- json_val: string @computed_raw(`metadata->>'category'`, platform: "postgresql")
```

#### 2.5.6 Custom Framework Attributes

M3L allows custom framework-specific attributes using square brackets wrapped in backticks. The backtick wrapping prevents markdown renderers from misinterpreting brackets as link syntax:

```markdown
- password: string(100) `[DataType(DataType.Password)]` `[JsonIgnore]`
- created_at: timestamp = now() `[Insert("@now")]`
```

These attributes are rendered as inline code in markdown viewers, visually distinguishing them from M3L's native `@` attributes. The parser strips backticks and processes the inner `[...]` content.

> **Migration**: Existing `[Attr]` syntax (without backticks) remains supported for backward compatibility. The backtick-wrapped form is recommended for all new documents.

#### 2.5.7 Field Line Syntax

A field line is read left to right, and each part has one place:

```ebnf
field-line   = "- " , name , [ "(" , label , ")" ] , ":" , ws ,
               ( description | field-spec ) ;
field-spec   = type , [ ws , "=" , ws , default ] ,
               { ws , attribute } ,
               [ ws , description , { ws , attribute } ] ;
type         = word , [ "<" , params , ">" ] , [ "(" , params , ")" ] ,
               [ "?" ] , [ "[]" ] , [ "?" ] ;
default      = quoted | backtick-expression | bare-value ;
quoted       = '"' , text , '"' | "'" , text , "'" ;
attribute    = "@" , word , [ "(" , arguments , ")" ] , [ "!" | "!!" | "?" ] ;
description  = '"' , text , '"' ;
```

A `quoted` default is a string written in double or single quotes — `= "active"` and `= 'active'` are the same
value. The quotes are not part of it, it is a literal (`default_value_type: literal`, `defaultValueQuoted: true`),
and the text between them may hold spaces. A backslash keeps the quote character that follows it from closing the string;
doubling a quote (`'it''s'`) does not — that is how the SQL-like expressions of §10.7 escape one, not how a default does.
Only a description is limited to double quotes (the `description` rule above); a single-quoted string after the type
is a default only when it follows `=`.

Inline comments (`# ...`) and backtick-wrapped framework attributes (§2.5.6) are removed before
the line is read. **The default comes right after the type** — `= value` written after an
attribute is not a default. Attributes may follow the description (the canonical enum-value
shape, `- legacy: "이관 정리" @system`), and nothing else may.

```markdown
- amount: decimal(12,2) = 0 @not_null "Amount"    # read: default 0, attribute, description
- amount: decimal(12,2) @not_null = 0 "Amount"    # M3L-W010: `= 0 "Amount"` is not read
```

#### 2.5.8 Text a Field Line Does Not Read

Text left on a field line after §2.5.7 has read everything it reads — a default written after an
attribute, a second description, an unclosed quote — is reported as warning **`M3L-W010`**, with
the field, its model and the text. The rest of the field is kept as read, so the warning never
changes the AST: it only makes sure that what the author wrote and the parser did not take is
not dropped without a word.

## 3. Special Elements

M3L uses type indicators after `::` to define special element types:

- `::enum` — Enumeration type (predefined set of values)
- `::interface` — Interface type (shared field definitions)
- `::view` — Derived view type (read-only, virtual model composed from other models)

### 3.1 Enum Definition
> **Status: Implemented** — Fully supported in `m3l-core` parser.

Enums provide a predefined set of values that can be used for specific fields.

#### 3.1.1 Standalone Enum Definition

```markdown
## EnumName ::enum
- value1: "Description of value1"
- value2: "Description of value2"
- value3: "Description of value3"
```

Example:

```markdown
## UserStatus ::enum
- active: "Account in normal use"
- suspended: "Temporarily suspended account"
- inactive: "Account not used for a long time"
- banned: "Permanently banned account"
```

A value may also carry a **display label**, in parentheses after its name — the `name(Label)` form
fields and models use (§2.5.7):

```markdown
## TicketState ::enum
- open(Opened): "Waiting for someone to pick it up"
- in_progress(In progress): "Someone is working on it"
- closed: "Done"
```

The label is the short name a person is shown; the quoted text is the value's description. Both are
optional and independent: a value without a label has none (a consumer that needs one may fall back
to the description), and a value may have a label and no description. Labels are written the same way
on inline values (§3.1.7). They appear in the AST as `EnumValue.label`, omitted entirely when a value
has none.

#### 3.1.2 Enum Definition with Namespace

```markdown
## Namespace.EnumName ::enum
- value1: "Description of value1"
- value2: "Description of value2"
```

Example:

```markdown
## Order.Status ::enum
- pending: "Order has been created"
- processing: "Order is being processed"
- shipped: "Order has been shipped"
- delivered: "Order has been delivered"
- cancelled: "Order has been cancelled"
```

#### 3.1.3 Enum Definition with Value Types

```markdown
## EnumName ::enum
- value1: integer = 1 "Description of value1"
- value2: integer = 2 "Description of value2"
- value3: integer = 3 "Description of value3"
```

Example:

```markdown
## OrderStatus ::enum
- pending: integer = 100 "Pending order"
- processing: integer = 200 "Order being processed"
- completed: integer = 300 "Completed order"
- cancelled: integer = 400 "Cancelled order"
```

#### 3.1.4 Grouping Enum Values

```markdown
## EnumName ::enum
- group1
  - value1: "Description of value1"
  - value2: "Description of value2"
- group2
  - value3: "Description of value3"
  - value4: "Description of value4"
```

Example:

```markdown
## ProductStatus ::enum
- active
  - available: "In stock and available for purchase"
  - backorder: "Can be ordered but shipping delayed"
- inactive
  - discontinued: "No longer produced"
  - coming_soon: "Not yet available for sale"
```

#### 3.1.5 Enum Values with Special Characters

Values with special characters or spaces should be enclosed in quotes:

```markdown
## Grade ::enum
- "A+": "Excellent"
- "A": "Very Good"
- "B+": "Good"
- "Not Yet Evaluated": "Awaiting evaluation"
```

#### 3.1.6 Enum Inheritance

Enums can inherit values from other enums:

```markdown
## BasicStatus ::enum
- active: "Active"
- inactive: "Inactive"

## UserStatus ::enum : BasicStatus
- suspended: "Suspended"
- banned: "Banned"
```

`UserStatus` has **four** values: `active`, `inactive`, `suspended`, `banned`. Inheritance is
resolved into the enum itself — a consumer reads the complete value list off the enum and never has
to walk `inherits` to assemble it. This mirrors model inheritance (§3.4), where a model's `fields`
likewise arrive already resolved.

**Order.** Inherited values come first, in the order their parents are declared, followed by the
enum's own values in declaration order. A grandparent's values precede its child's. Order is part of
the contract because a consumer may render an enum as an ordered list of choices.

**Multiple parents** are permitted (`## X ::enum : A, B`) and resolved left to right:

```markdown
## Draft ::enum
- draft: "Draft"

## Published ::enum
- published: "Published"

## PostState ::enum : Draft, Published
- archived: "Archived"
```

**When the same value name arrives twice**, the outcome depends on whether the two declarations
agree:

| Situation | Outcome |
|---|---|
| Two parents declare the same name **identically** — the same label, description, type, stored value and attributes | Kept once, in the position of the first. This is the diamond case — the same value reached by two paths is one value |
| Two parents declare the same name **differently** | `M3L-E020`. Nothing in the source says which declaration wins, and picking one silently would make the enum's meaning depend on the order its parents happen to be listed in |
| A parent and the enum's own block declare the same name | `M3L-E020`, whether or not the declarations agree. Model inheritance lets a child replace an inherited field with `@override` (§3.4.5); enum values have no such marker, so there is no way to write the intent down and the collision is refused instead of guessed |
| The enum's own block declares a name twice | `M3L-E020`. Previously unreported |

An unresolved parent is `M3L-E007`, the same diagnostic a model gets for an unresolved base.

> **Why an error rather than a winner.** A silently dropped value is invisible at every later
> stage: the enum still parses, the generated type still compiles, and the missing member only
> surfaces as a value the application cannot represent. The rule this language already applies to
> conflicting fields — say what you mean, or be refused — costs one line in the source and removes
> that class of failure entirely.

#### 3.1.7 Inline Enum Definition

For enums used only within a single field, define values inline. The `values:` key is recommended to visually distinguish enum values from field attributes in the extended format:

**Recommended (with `values:` key):**
```markdown
- status: enum = "active"
  - values:
    - active: "Active"
    - inactive: "Inactive"
    - suspended: "Suspended"

- priority: enum = "medium"
  - values:
    - low: "Low priority"
    - medium: "Medium priority"
    - high: "High priority"
    - critical: "Critical - immediate attention"
```

**Also valid (without `values:` key):**
```markdown
- status: enum = "active"
  - active: "Active"
  - inactive: "Inactive"
  - suspended: "Suspended"
```

> The `values:` key serves as a visual landmark that distinguishes "enum values follow" from extended format attributes (`type:`, `unique:`, etc.). Both forms are valid; the `values:` form is recommended for clarity in rendered markdown.

#### 3.1.8 Enum Value Attributes

Individual enum values may carry attributes, using the same `@name` / `@name(args)`
syntax as fields. They are written after the description:

```markdown
## PaymentMethod ::enum
- cash: "Cash"
- card: "Card"
- legacy_carryover: "Legacy carry-over settlement" @system
```

Attributes are also accepted on inline enum values:

```markdown
- method: enum = "cash"
  - values:
    - cash: "Cash"
    - legacy_carryover: "Legacy carry-over settlement" @system
```

M3L assigns **no meaning** to these attributes — recording them is the parser's
entire job, exactly as with field attributes. Consumers decide what they mean.
A code generator might read `@system` as "keep this value in display label maps,
but leave it out of input choices"; a linter might read `@deprecated` as a warning
source. The value itself remains a fully valid stored value in every case — an
attribute constrains *authoring*, never *storage*.

They appear in the AST as `EnumValue.attributes`, omitted entirely when a value
carries none.

#### 3.1.9 Enum Collision Rules

**Rule 1**: Inline enums are scoped to their field. They cannot be referenced by other fields.

```markdown
## Order
- status: enum = "pending"       # This enum is only valid for Order.status
  - pending: "Pending"
  - paid: "Paid"

## Shipment
- status: enum = "preparing"     # Separate inline enum for Shipment.status
  - preparing: "Preparing"
  - shipped: "Shipped"
```

**Rule 2**: To reuse enum values across fields, extract them as a standalone enum.

```markdown
## OrderStatus ::enum
- pending: "Pending"
- paid: "Paid"

## Order
- status: OrderStatus = "pending"

## OrderHistory
- previous_status: OrderStatus
```

**Rule 3**: Inline enums are anonymous — they do not conflict with standalone enum names. When a field type references a standalone enum name, it refers to the standalone definition; `enum` as a type creates an anonymous inline enum.

```markdown
- status: OrderStatus = "pending"   # References standalone OrderStatus enum
- status: enum = "pending"          # Defines an anonymous inline enum
```

**Rule 4**: Within one enum — after inheritance is resolved (§3.1.6) — every value name is unique.
A repeated name is `M3L-E020`, whether it was repeated in a single block or arrived from a parent.
The full resolution rules, including the one case where a repeat is not an error, are in §3.1.6.

**Rule 5**: Inheritance is declared on a standalone enum's header (`## Name ::enum : Parent`), so it
is not available to an inline enum — an inline enum has no header to carry it. An enum that needs a
parent is a standalone declaration, which Rule 2 already recommends for anything reused.

### 3.2 Relationship Definition
> **Status: Implemented** — Fully supported in `m3l-core` parser.

Relationships define connections between models.

#### 3.2.1 Field Level Relationships (Recommended for Simple References)

```markdown
- author_id: identifier @reference(Person)          # CASCADE (default)
- blocked_user_id: identifier @reference(User)!    # NO ACTION (prevent deletion)
- reviewed_by_id?: identifier @reference(User)?    # SET NULL (nullable field)
```

#### 3.2.1.1 CASCADE Behavior

M3L uses a 2-tier system for specifying what happens to a referencing row when the row it refers to is deleted:

**Tier 1 — Symbol Syntax (Simple Cases, Recommended):**

| Syntax | Behavior | Description |
|---|---|---|
| `@reference(Model)` | Default — no action | No delete action is declared: deleting a referenced record is refused while it is referenced |
| `@reference(Model)!` | NO ACTION | Prevent deletion of referenced record (the default, written out) |
| `@reference(Model)?` | SET NULL | Set to null on deletion (requires nullable field) |
| `@reference(Model)!!` | RESTRICT | Strict prevention of deletion |

```markdown
- author_id: identifier @reference(User)       # Default: deleting the user is refused while posts refer to it
- reviewer_id: identifier? @reference(User)?    # Explicit: SET NULL
- blocker_id: identifier @reference(User)!      # Explicit: NO ACTION
- admin_id: identifier @reference(User)!!       # Explicit: RESTRICT
```

**Tier 2 — Extended Format (Complex Cases):**

For cases requiring `on_update` or fine-grained control, use the extended field format:

```markdown
- author_id: identifier
  - reference: User
  - on_delete: cascade
  - on_update: cascade
```

**Default — no action.** A reference that declares no delete action — no symbol, no `on_delete` — removes
nothing: deleting the referenced record is refused while any record refers to it, whether the key is nullable or
not. This is the SQL default (`NO ACTION`), so an implementation that writes no `ON DELETE` clause means exactly
this. Deleting rows along with their parent (`cascade`) and clearing their references (`set_null`) change other
rows' data, so they are declared, never inferred:

```markdown
- order_id: identifier
  - reference: Order
  - on_delete: cascade        # order lines go with their order
- assignee_id: identifier? @reference(User)?   # an assignment is cleared when the user goes
```

The default does not depend on nullability on purpose. A nullable key says the value may be absent, not that the
referenced row may vanish under it; and a required key says the row needs its parent, not that the row should be
deleted with it — history, audit and legal records are typically required references to master data that must
outlive any one delete. A default that deleted or cleared rows would do so silently for every model that never
thought about it, and on some databases (SQL Server) cascading or nulling paths that meet on one table are refused
outright, so such a default would also make common models undeployable.

> **Deprecated syntax**: The standalone attribute forms (`@cascade`, `@no_action`, `@set_null`, `@restrict`) and the parameter form (`@cascade(CASCADE)`, `@cascade(NO-ACTION)`) are deprecated. Use the symbol suffix or extended format instead. Parsers should emit a warning for deprecated forms.

#### 3.2.2 Model Level Relationships (Single Line)

```markdown
- @relation(products, <- Product.category_id) "Products in this category"
- @relation(parent, -> Category, from: parent_id) "Parent category"
```

#### 3.2.3 Relationship Section (Recommended for Multiple Relationships)

```markdown
### Relations
- >author
  - target: Person
  - from: author_id
  - on_delete: restrict
  
- <comments
  - target: Comment.post_id
```

#### 3.2.4 Relationship Types

Relationship Notation:
- `>name` or `-> Target`: "To" relationship (this model references Target)
- `<name` or `<- Target`: "From" relationship (Target references this model)

The two spellings do not name the same thing. An arrow names the **target** model; a short
spelling names the **entry**, and its target comes from a nested `target:` (3.2.3 writes
`- >author` above `- target: Person`). The table below says which key each fills.

Cardinality can be specified:
```markdown
- >category: one-to-one
- <posts: one-to-many
- <>tags: many-to-many
```

**A key in front, and `via` after the target.** §3.2.3's nested form gives an entry a name and a
target on two lines:
```markdown
- >category
  - target: Category
  - from: category_id
```
The same two facts fit on one line — a key before the notation supplies the entry's name (making
the token after the arrow its target, whichever spelling is used), and `via <field>` after that
token supplies the FK field the way the nested `- from:` does:
```markdown
- category: >Category via category_id
```
This is not a separate notation — it is the arrow form with its two companion facts written
inline instead of nested. A generator whose column order is not declaration order (a derived field
that always lands last, say) produces relationships this way as a matter of course, not as an
abbreviation a person chose.

**Parsed form.** A parser reads the notation rather than handing the line on as text. Each entry of
`sections.relations` carries:

| Key | From | Value |
|---|---|---|
| `direction` | the leading characters | `to` (`>`, `->`) · `from` (`<`, `<-`) · `many-to-many` (`<>`) |
| `name` | the short spellings (`>author`), or a key in front of any spelling | the entry's own name |
| `target` | the arrow spellings (`-> Person`), or the token after a short spelling with a key in front | the model named by the arrow |
| `from` | a trailing `via <field>` | the FK field, the same fact `- from:` gives on its own line — on this model for `to`, on `target` for `from` |
| `cardinality` | after the colon | carried through as written; this section does not close the set |
| `raw` | the whole line | kept, so the source spelling stays available |

A nested item names its key explicitly (`- target: Person`) and wins over anything the notation
supplied for that key — `via` included: a nested `- from:` overrides it the same way.

**One parsed form for every spelling.** A reverse entry may name the key inside its target —
`- <comments` with `- target: Comment.post_id`, or `<- Comment.post_id` — and the parsed form gives that key its
own entry key: `target: Comment`, `from: post_id`, exactly as `<- Comment via post_id` does. A `@relation(...)`
directive (§3.2.2) is the same entry written as arguments, and arrives the same way:
`@relation(comments, <- Comment.post_id)` is `{direction: from, name: comments, target: Comment, from: post_id}`,
`@relation(parent, -> Category, from: parent_id)` is `{direction: to, name: parent, target: Category, from: parent_id}`.

**Placement.** `### Relations` is where this notation belongs (§3.2.3). Written among a model's
fields it is still read as a relationship — never as a field — but a parser reports it
(`M3L-W009`); the meaning is unambiguous, so it is a warning and not an error.

#### 3.2.5 Relationship Attributes

Relationships can have additional attributes:

```markdown
- >author
  - target: Person
  - from: author_id
  - on_delete: restrict
  - on_update: cascade
  - load: eager
  - order_by: created_at desc
```

#### 3.2.6 Role Separation: @reference vs ### Relations

**`@reference` — Defines the relationship (Source of Truth):**
Every FK field must have `@reference` to declare the relationship's existence and target. This is the single source of truth for relationship definitions.

**`### Relations` — Supplements with metadata:**
The Relations section provides supplementary information (loading strategy, ordering, reverse naming) but does not define new relationships. A Relations entry without a corresponding `@reference` on a FK field is a parser error.

**`@relation` — Declares reverse relationships:**
Used to name and describe the reverse side of a relationship.

```markdown
## Post
- author_id: identifier @reference(Person)  # Defines the relationship

### Relations
- >author                                   # Supplements author_id's @reference
  - load: eager
  - order_by: created_at desc
- @relation(comments, <- Comment.post_id)   # Names the reverse relationship
```

**Parser rules:**
- If `### Relations` defines a relationship that has no matching `@reference` FK field → parser error
- If `### Relations` metadata contradicts `@reference` → parser error

### 3.3 Index Definition
> **Status: Implemented** — Fully supported in `m3l-core` parser.

Indexes are used to optimize query performance.

#### 3.3.1 Field Level Indexes (Recommended for Single Column Indexes)

```markdown
- customer_id: identifier @reference(Customer) @index
```

#### 3.3.2 Model Level Indexes (Single Line)

```markdown
- @index(customer_id, order_date, name: "customer_orders") "For customer orders"
- @unique(order_id, product_id) "Ensures uniqueness of products per order"
```

After its columns, `@index` takes the keyword arguments `name:` (the index's name), `fulltext:` (`true` or
`false`) and `where:` (§3.3.5); `@unique` takes `name:`, `nulls:` (§3.3.4.3) and `where:`. Each is given once. A keyword argument is never a column:
an implementation reads the columns and the keywords apart, and a keyword the directive does not take is reported
(`M3L-W010`). A line declares one directive; a second attribute on it is reported the same way.

#### 3.3.3 Index Section (Recommended for Multiple Indexes)

```markdown
### Indexes
- customer_orders(For customer order lookup)
  - fields: [customer_id, order_date]
  - unique: false

- status_date(For order lookup by status)
  - fields: [status, order_date]
  - unique: false
```

An item may also carry its index as a directive after the name:

```markdown
### Indexes
- customer_orders: @index(customer_id, order_date)
- uq_order_product: @unique(order_id, product_id)
```

The item's name is the index's name — `customer_orders` above names the same index as `name: "customer_orders"` in
§3.3.2. The text in parentheses is a description, not part of the name. Because the item already has a name, a
`name:` argument on its directive is not read and is reported (`M3L-W010`).

### 3.3.4 Unique Constraints

Unique constraints ensure that individual fields or combinations of fields maintain uniqueness.

#### 3.3.4.1 Single Field Unique Constraints

Defined at the field level using the `@unique` attribute:

```markdown
- username: string(50) @unique
- email: string(100) @unique @index
```

A nullable field's `@unique` takes the same `NULL` policy a model-level one does (§3.3.4.3), and nothing else — a name or a
condition is declared at the model level:

```markdown
- badge_code: string(20)? @unique(nulls: "not_distinct")    # at most one row without a badge code
```

The AST carries it as the attribute's own `nulls` key (the key a model-level entry carries), not as an argument. Any other
argument is reported (`M3L-W010`).

Or using framework-specific notation:

```markdown
- normalized_email: string(256) [UQ]
```

#### 3.3.4.2 Multi-Column Unique Constraints

To ensure the uniqueness of a combination of multiple columns, defined at the model level:

```markdown
- @unique(column1, column2) "Ensures combined uniqueness of these columns"
```

For example:
```markdown
- @unique(tenant_id, username) "Ensures username uniqueness within each tenant"
```

#### 3.3.4.3 NULL Handling in Unique Constraints

What follows is written for multi-column constraints, where it matters most; it holds for a single column the same way — a
model-level `@unique(code, nulls: "not_distinct")` or a field-level `@unique(nulls: "not_distinct")` (§3.3.4.1).

By default, a `NULL` in any column of a multi-column `@unique` constraint excludes that row from
uniqueness enforcement — two rows that agree on every other column may both carry `NULL` in the
same nullable column. This is the SQL standard's default (`NULLS DISTINCT`) and what PostgreSQL
does natively; SQL Server's own `UNIQUE` counts a `NULL` as a value, so an implementation there
has to leave the `NULL` rows out of the constraint to get it. It is the correct model for
"a value here is unique, `NULL` means not set."

Some multi-column constraints mean the opposite: a fallback/override table (organization → channel
→ part, with a `NULL` column standing for "applies to the whole range") needs `NULL` to be **a
distinct value that itself participates in uniqueness**, so that only one fallback row can exist
per remaining scope. Declare that with the `nulls` kwarg, following SQL:2023's own vocabulary
(`UNIQUE NULLS [NOT] DISTINCT`):

```markdown
- @unique(enterprise_id, channel, part, nulls: "not_distinct")
```

The default, unchanged, is `"distinct"` (the behavior above) — this kwarg only needs writing when
a `NULL` should count as one more value competing for uniqueness rather than opting a row out.
Implementations map the declared intent to whatever the target dialect calls it — a plain,
unfiltered `UNIQUE` constraint or index on SQL Server, `UNIQUE NULLS NOT DISTINCT` on PostgreSQL —
the same way `@rollup`'s `where:` (§4.6.5) declares an intent that the implementation layer
expresses in its own expression syntax.

### 3.3.5 Conditional Indexes

An index or a unique constraint can cover only the rows a condition admits — a *filtered* or *partial* index. Give the
condition as `where:`, a quoted portable expression (§10.7) over the stored fields of the model's own table:

```markdown
### Indexes
- ux_report_schedule: @unique(type, period_from, where: "source = 'SCHEDULE'") "One scheduled report per type and period"
- ix_open_orders: @index(customer_id, where: "status != 'closed'")
- ix_recent
  - fields: [created_at]
  - where: "is_archived = false"
```

A conditional `@unique` holds only among the admitted rows: above, any number of reports with another `source` may share
a type and period, and the scheduled ones may not. The condition names fields by name — no relation path, no `$parent`,
and no derived field (`@computed`, `@lookup`, `@rollup`), which is not a stored column. An expression outside the subset
is reported (`M3L-W011`).

`where:` is the whole condition the model declares; an implementation that adds a condition of its own — SQL Server
leaving `NULL` rows out of a nullable multi-column `@unique` (§3.3.4.3) — combines the two with `AND`. A full-text index
takes no condition, so `fulltext: true` with `where:` is a declaration an implementation refuses rather than emitting a
different index than the one declared.

A database indexes a narrower condition than the portable subset admits: SQL Server's filtered index takes only the
conjunction (`AND`) of comparisons between a column and a constant, `IN` lists of constants and `IS [NOT] NULL`, and
PostgreSQL takes no function that is not immutable (`now()`, `today()`). A model meant for every platform keeps to that
form; an implementation that cannot put a condition on an index refuses it rather than creating another index.

### 3.4 Inheritance and Interfaces
> **Status: Implemented** — Fully supported in `m3l-core` parser and resolver.

Inheritance provides a mechanism for sharing common attributes between models.

#### 3.4.1 Interface Definition

```markdown
## Timestampable ::interface
- created_at: timestamp = now()
- updated_at: timestamp = now() @on_update(now())
```

With descriptive comment:

```markdown
## Timestampable ::interface # Common timestamp fields
- created_at: timestamp = now()
- updated_at: timestamp = now() @on_update(now())
```

#### 3.4.2 Base Model Definition

```markdown
## BaseModel : Timestampable
- id: identifier @primary @generated
```

#### 3.4.3 Model with Inheritance

```markdown
## Product : BaseModel, Timestampable
- name: string(200)
```

Inheritance brings the parent's **fields**, with the attributes written on them. What the parent declares about itself — the
attributes of its header, a model-level `@unique(a, b)` or `@index(…)`, its sections — stays the parent's: a child that needs
the same declares it. An interface has no table of its own, so an index, a unique constraint, a relationship, a `@check` or
a `### PrimaryKey` declared on one acts nowhere, and is reported (`M3L-W013`).

#### 3.4.4 Multiple Inheritance

Models can inherit from multiple interfaces. All referenced interfaces must be defined elsewhere in the document or imported:

```markdown
## BlogPost : BaseModel, Timestampable, Trackable
```

#### 3.4.5 Inheritance Conflict Resolution

When inheriting conflicting fields:

```markdown
## ContentRevision : ContentBase
- updated_at: timestamp @override  # Explicitly overrides the field from base
```

#### 3.4.6 File Owner (# Prefix:)
> **Status: Implemented** — Fully supported in `m3l-core` parser and resolver.

A file header, sibling of `# Namespace:`, that declares the owner of everything the file
declares. `<word>` matches `[a-z][a-z0-9]*`. It is stamped on every model, enum, interface,
view and extend block defined in the file, as `prefix`. Files without the header share one
owner: no prefix. M3L records ownership; it does not enforce a naming policy for how a
`prefix` relates to the model and field names built on it — that is a generator concern.

The `Prefix:` keyword is matched case-insensitively; the value after it is not — it must
still match `[a-z][a-z0-9]*`. A value that does not match, a second `# Prefix:` header in
the same file, or a header that appears after the file's first declaration is reported as
`M3L-E019` rather than silently ignored.

```markdown
# Namespace: example.inspection
# Prefix: insp
```

#### 3.4.7 Extending a Model (::extend)
> **Status: Implemented** — Fully supported in `m3l-core` parser and resolver.

Adds the block's fields to the end of `Target`'s field list, after inherited and own fields,
in source-file order. Each added field carries `origin { prefix, namespace, source }`, and
`Target` carries `extended_by[]`. The block is not a model: it has no name of its own, no
parents, no sections, no model-level directives — fields only (stored and derived kinds
alike).

```markdown
## Asset ::extend
- insp_grade: string(20)?
- insp_last_checked_at: timestamp?
```

Extension is not inherited: a model that inherits `Target` does not receive `Target`'s
extension fields — inheritance is resolved before extend blocks are merged, and an extend
block targets the one model it names, not its descendants.

Not to be confused with §8 Extensions, which is about Markdown-level extensibility, nor with
the generic `extensions` map that unrecognized `::kind` words land in.

#### 3.4.8 Models with a Base (::aspect, ::subtype)
> **Status: Implemented** — Fully supported in `m3l-core` parser and resolver.

Ordinary models that additionally name one base model: `base { kind, model }`. `aspect` says
"an optional companion of one Base row, existing or not as a unit"; `subtype` says "a kind of
Base". M3L records the declaration and checks that the base model exists and is not itself
an aspect. How a generator stores either is not part of the language. A parent list may
follow the base argument, and the header takes a model's attributes:

```markdown
## AssetMaintenanceProfile ::aspect(Asset) : Timestampable
## TruckDetail ::subtype(Vehicle) @table("truck_details")
```

### 3.5 Metadata Definition
> **Status: Implemented** — Fully supported in `m3l-core` parser.

Metadata provides additional information about the model itself or implementation details.

#### 3.5.1 Single Line Approach

```markdown
- @meta(version, "1.0") "Schema version"
- @meta(domain, "sales") "Business domain"
```

#### 3.5.2 Metadata Section (Recommended for Multiple Metadata)

```markdown
### Metadata
- version: "1.0"
- domain: "sales"
- validFrom: "2023-01-01"
- owner: "Data Team"
```

## 4. Advanced Features

### 4.1 Composite Key Definition
> **Status: Partial** — `@primary` and its `(order)` argument are recorded on the field's attribute (the argument parses as a number), and a `### PrimaryKey` section is carried as unstructured section entries. The parser does not turn either into a key; a consumer reads them.

Composite keys are primary keys composed of two or more fields.

```markdown
## OrderItem
- order_id: identifier @reference(Order) @primary(1)
- product_id: identifier @reference(Product) @primary(2)
- quantity: integer = 1
```

Multi-line format:

```markdown
## OrderItem
### PrimaryKey
- fields: [order_id, product_id]
```

### 4.2 Comments and Documentation
> **Status: Implemented** — Fully supported in `m3l-core` parser (description strings, blockquotes, inline comments, HTML comments).

M3L provides multiple documentation mechanisms with distinct purposes, ordered by preference:

#### 4.2.1 Description Strings `"text"` — Primary Documentation

Rendered as part of the field definition. Recommended for all user-facing descriptions:

```markdown
- email: string(320) @unique "Primary contact email"
- name: string(200) "Product display name, shown in catalog"
```

An element header takes one too — a model, interface, enum, view, flow or any other `::kind`. It is that
element's description, and a blockquote below the header continues it (§4.2.2):

```markdown
## Product(Product) : BaseModel "A sellable item" @audited
## OnSale ::view "Products currently on sale" @materialized
```

A header takes one description string: a second one, or a quote that never closes, is reported (`M3L-W010`) and is
not part of the definition. Only a quoted string outside parentheses is the description; quoted text inside a label or an attribute's
arguments (`@table("orders")`) belongs to them.

#### 4.2.2 Blockquotes `>` — Model and Section Documentation

Rendered as styled quote blocks. Use for multi-line descriptions, usage notes, and design rationale:

```markdown
## User
> User account information for the platform.
> Supports both Google OAuth and email authentication.

- username: string(50) @unique @index
  > Unique identifier used for login
```

#### 4.2.3 Header Comments `#` — Inline Model Annotations

Brief annotations appended to model headers:

```markdown
## Timestampable ::interface # Common timestamp fields
## Product : BaseModel # Priced in the store currency
```

The comment runs from ` # ` to the end of the line, on any element header. It is not part of the definition —
not the name, a parent, or an attribute — and not the element's description.

#### 4.2.4 Inline Comments `#` — Developer Notes

Not intended for end-user documentation. Use sparingly for technical notes that aid schema developers:

```markdown
- cache_key: string(100)  # TTL: 3600s, invalidated on profile update
- tenant_id: identifier @index  # Shard key for multi-tenancy
```

**Guidelines:**
- Prefer description strings (`"..."`) over `#` comments for field explanations
- Use `#` comments only for technical/implementation notes that should not appear in generated documentation
- `#` comments must appear after all field attributes on the same line
- Avoid `#` at the beginning of a line outside of header contexts

#### 4.2.5 Hidden Comments `<!-- -->` — Development Notes

Completely hidden in rendered output, and from the model. Use for TODOs and temporary notes:

```markdown
<!-- TODO: Migrate to composite key after v2.0 release -->
<!-- This model is deprecated, see UserV2 -->
```

A comment is a block, as it is in Markdown: it starts on a line that opens with `<!--` and ends with the line that holds
`-->`, that line included. Nothing in between is read, whatever it looks like — a field, a header, a whole model:

```markdown
## User
- name: string(100)
<!--
- legacy_code: string(20)
-->
```

An indented comment under a list item also runs to its `-->`. A Markdown renderer ends it earlier, at the first line that is
not indented, and shows what follows — so write the comment without indentation, or indent every line of it.

A comment that never closes hides the rest of the file and is reported (`M3L-E038`). `<!--` later on a line, after other
text, does not start one.

#### 4.2.6 Field-level Blockquote Descriptions

Fields can use indented blockquotes for multi-line descriptions:

```markdown
- email: string(320) @unique @not_null
  > Primary contact email.
  > Used for login, notifications, and account recovery.
  > Must be verified before account activation.
```

Indented blockquotes (2+ spaces before `>`) are attached to the preceding field as its description. Non-indented blockquotes remain model-level descriptions. Both inline `"description"` and blockquote forms are valid; if both are present on the same field, the blockquote takes precedence.

### 4.3 Behavior Definition
> **Status: Implemented** — Fully supported in `m3l-core` parser (Behaviors section and `@behavior` attribute).

Behaviors define events and actions associated with a model.

#### 4.3.1 Single Line Approach

```markdown
- @behavior(before_create, generate_id) "Generate ID before creation"
```

#### 4.3.2 Behavior Section (Recommended for Multiple Behaviors)

```markdown
### Behaviors
- before_create
  - action: generate_id
  - condition: always
  
- after_update
  - action: notify_changes
  - condition: status_changed
```

### 4.4 Computed Fields (Row-Level)
> **Status: Implemented** — Fully supported in `m3l-core` parser (`@computed`, `@computed_raw`, code block expressions).

Computed fields derive their values from expressions and other fields **within the same row**, providing calculated columns in the database. For cross-model derivations, see [Lookup Fields (4.5)](#45-lookup-fields) and [Rollup Fields (4.6)](#46-rollup-fields).

#### 4.4.1 Basic Computed Fields

**Simple Format (Recommended):**
```markdown
- full_name: string @computed("concat(first_name, ' ', last_name)")
- age: integer @computed("date_diff('year', birth_date, today())")
- total_amount: decimal(12,2) @computed("quantity * unit_price")
- DisplayName: string @computed("coalesce(Name, 'Anonymous User')")
```

**With Persistence (Performance Optimization):**
```markdown
- total_amount: decimal(12,2) @computed("quantity * unit_price") @persisted
- search_vector: string @computed("concat(name, ' ', description)") @persisted
- display_name: string @computed("coalesce(nickname, concat(first_name, ' ', last_name))") @persisted
```

**Practical Example:**
```markdown
## User
- Id: identifier @primary
- Name: string(100)
- Email: string(320) @unique
- DisplayName: string @computed("coalesce(Name, 'Anonymous User')")
- SearchText: string @computed("concat(Name, ' ', Email)") @persisted @index
```

#### 4.4.2 Advanced Computed Fields

**Extended Format (Complex Cases Only):**
```markdown
- total_price: decimal(12,2)
  - computed: true
  - formula: "quantity * unit_price * (1 - discount_rate)"
  - persisted: true
  - description: "Final price after quantity and discount"
```

`formula:` is the expression `@computed` takes, so this field is
`- total_price: decimal(12,2) @computed("quantity * unit_price * (1 - discount_rate)") @persisted "Final price after quantity and discount"`
— a computed field, whichever spelling it is written in (§2.3.2). `- computed: "expression"` is the same field again.

#### 4.4.3 Computed Field Types

**String Operations:**
```markdown
- display_name: string @computed("coalesce(nickname, concat(first_name, ' ', last_name))")
- slug: string @computed("lower(replace(title, ' ', '-'))") @persisted
```

**Numeric Calculations:**
```markdown
- bmi: decimal(5,2) @computed("weight / (height * height)")
- tax_amount: decimal(10,2) @computed("subtotal * tax_rate")
- profit_margin: decimal(5,2) @computed("((selling_price - cost_price) / cost_price) * 100")
```

**Date/Time Calculations:**
```markdown
- age: integer @computed("date_diff('year', birth_date, today())")
- days_since_created: integer @computed("date_diff('day', created_at, now())")
- is_recent: boolean @computed("created_at > date_add(now(), -30, 'day')")
```

**Conditional Calculations:**
```markdown
- status_label: string @computed("CASE WHEN is_active = true THEN 'Active' ELSE 'Inactive' END")
- discount_tier: string @computed("CASE WHEN total_purchases > 1000 THEN 'Gold' WHEN total_purchases > 500 THEN 'Silver' ELSE 'Bronze' END")
```

#### 4.4.4 Computed Field Best Practices

**Performance Considerations:**
```markdown
# Frequently queried complex calculations: use @persisted
- search_text: string @computed("concat(title, ' ', description, ' ', tags)") @persisted

# Simple calculations: keep as runtime computed
- full_name: string @computed("concat(first_name, ' ', last_name)")

# Computed fields that need indexing: @persisted + @index
- age_group: string @computed("CASE WHEN age < 18 THEN 'Minor' WHEN age < 65 THEN 'Adult' ELSE 'Senior' END") @persisted @index
```

**Type Inference:**
```markdown
- age: integer @computed("date_diff('year', birth_date, today())")  # integer type auto-inferred
- total: decimal @computed("price * quantity")                     # decimal type auto-inferred
- is_adult: boolean @computed("age >= 18")                         # boolean type auto-inferred
```

#### 4.4.5 Platform-Specific Expressions

`@computed` is written in the portable expression subset (§10.7) — literals, field references, operators, `CASE` and a
closed list of functions — which every implementation translates into its own platform's syntax. For anything the subset
does not cover, use `@computed_raw` to declare the platform dependency:

```markdown
# Portable (recommended — use @computed)
- full_name: string @computed("concat(first_name, ' ', last_name)")
- total: decimal(12,2) @computed("quantity * unit_price")

# Platform-specific (use @computed_raw)
- json_val: string @computed_raw("metadata->>'category'", platform: "postgresql")
- year_created: integer @computed_raw("YEAR(created_at)", platform: "sqlserver")
- json_extract: string @computed_raw("JSON_EXTRACT(metadata, '$.category')", platform: "mysql")
```

> **Note**: The parser stores an expression as text; what it means is defined by the portable subset. `@computed_raw` is the explicit signal that an expression is not portable. See [10.7 Expressions](#107-expressions).

#### 4.4.6 Multi-line Computed Expressions

Complex computed expressions can use fenced code blocks for readability:

```markdown
- tier: string @computed
  ```
  CASE
    WHEN total_spent > 10000 THEN 'Gold'
    WHEN total_spent > 5000  THEN 'Silver'
    ELSE 'Bronze'
  END
  ```
```

When `@computed` has no inline arguments and a fenced code block follows (indented under the field), the code block content becomes the computed expression. Both inline (`@computed("expr")` or `` @computed(`expr`) ``) and code block forms are valid.

### 4.5 Lookup Fields
> **Status: Implemented** — Fully supported in `m3l-core` parser and validator (E002, E022, E027, W004).

Lookup fields reference a value from a related model by following a foreign key relationship. They are **read-only** and computed at runtime unless `@persisted` is specified.

#### 4.5.1 Basic Lookup

```markdown
- fieldName: type @lookup(fk_field.target_field)
```

**Single-hop reference:**

```markdown
## OrderItem
- product_id: identifier @reference(Product)
- quantity: integer @min(1)

### Lookup
- product_name: string @lookup(product_id.name)
- product_sku: string @lookup(product_id.sku)
- product_price: decimal(10,2) @lookup(product_id.price)
```

**Multi-hop chain reference:**

```markdown
## OrderItem
- order_id: identifier @reference(Order)

# 2-hop: OrderItem → Order → Customer
- customer_name: string @lookup(order_id.customer_id.name)
- customer_email: string @lookup(order_id.customer_id.email)
```

#### 4.5.2 Lookup with Persistence

Frequently accessed Lookup fields can be denormalized with `@persisted`:

```markdown
# Realtime reference (default)
- product_name: string @lookup(product_id.name)

# Denormalized storage (performance optimization)
- product_name: string @lookup(product_id.name) @persisted
```

`@persisted` Lookup fields require a synchronization strategy when the source changes, handled by Behaviors or the implementation layer.

#### 4.5.3 Extended Format

For complex Lookup definitions, use the extended format following the same flat structure as Computed Fields (4.4.2):

```markdown
- customer_name: string
  - lookup: order_id.customer_id.name
  - description: "Customer name via order reference"
```

Simple Format and Extended Format correspondence:

```markdown
# Simple — single line
- product_name: string @lookup(product_id.name)

# Extended — when additional settings are needed
- product_name: string
  - lookup: product_id.name
  - persisted: true
  - description: "Product name from reference"
```

#### 4.5.4 Lookup Constraints

- **Maximum chain depth**: Up to 3-hop recommended. Beyond that, use Derived Views (4.7).
- **Lookups may chain; they may not loop.** A path may end on another Lookup field — `@lookup(customer_id.region_name)`
  where `region_name` is itself a lookup — and that field's own path is followed in turn. A Lookup field whose
  dependencies lead back to itself is defined in terms of itself and cannot be computed: `M3L-E027`, naming the loop
  (`Category.root_name -> Category.root_name` for `- root_name: string? @lookup(parent_id.root_name)`;
  `Order.customer_label -> Customer.last_order_label -> Order.customer_label` across models). Visiting a model twice
  is not a loop — `@lookup(parent_id.parent_id.name)` ends on a stored field of a different row.
- **Nullable propagation**: If any reference in the chain is nullable, the result is also nullable.
- **Reference validation**: Each FK field in the Lookup path must have a `@reference` attribute declared. `@lookup(product_id.name)` requires `product_id` to have `@reference(Product)`, otherwise the parser raises an error.
- **Path resolution**: Each segment of the Lookup path must name a field of the model reached at that point — the first on the declaring model, each later one on the model the previous key references (declared, inherited, or itself derived). `@lookup(order_id.nothing_id.name)` raises `M3L-E022`. A path that passes through a model the document does not define is not checked beyond that point.

```markdown
# category_id is nullable → result is nullable
- category_name: string? @lookup(category_id.name)

# Chain intermediate is nullable: order.customer_id? → result nullable
- customer_name: string? @lookup(order_id.customer_id.name)
```

### 4.6 Rollup Fields
> **Status: Implemented** — Fully supported in `m3l-core` parser and validator (E001).

Rollup fields aggregate values from child records in a 1:N relationship. They are **read-only** and computed at runtime unless `@persisted` is specified.

#### 4.6.1 Basic Rollup

```markdown
- fieldName: type @rollup(TargetModel.fk_field, aggregate(target_field?))
```

Components:
- **TargetModel**: The model to aggregate from
- **fk_field**: The foreign key field in the target model that references the current model
- **aggregate**: The aggregation function
- **target_field**: The field to aggregate (optional for `count`)

#### 4.6.2 Reference Validation

Rollup **consumes** relationships but does not **define** them. The Single Source of Truth for relationships is `@reference`.

Validation rules:
1. In `@rollup(TargetModel.fk_field, ...)`, the `fk_field` in `TargetModel` must have `@reference(CurrentModel)` declared.
2. If the `@reference` does not exist, the parser must raise an error.
3. If a `### Relations` section exists, the parser may use it for additional validation, but it is not required.

```markdown
## OrderItem
- order_id: identifier @reference(Order)   # This @reference must exist

## Order
- item_count: integer @rollup(OrderItem.order_id, count)  # Valid: OrderItem.order_id has @reference(Order)
```

Invalid example (parser error):

```markdown
## OrderItem
- order_id: identifier    # No @reference

## Order
- item_count: integer @rollup(OrderItem.order_id, count)
  # ERROR: OrderItem.order_id does not have @reference(Order) declared
```

#### 4.6.3 Supported Aggregate Functions

| Function | Description | Target Field | Result Type |
|---|---|---|---|
| `count` | Record count | Not required | `integer` |
| `sum(field)` | Sum | Numeric field | Source type |
| `avg(field)` | Average | Numeric field | `decimal` |
| `min(field)` | Minimum | Numeric/Date | Source type |
| `max(field)` | Maximum | Numeric/Date | Source type |
| `list(field)` | Value list | Any type | `source_type[]` |
| `count_distinct(field)` | Distinct count | Any type | `integer` |

#### 4.6.4 Usage Examples

```markdown
## Order
- id: identifier @primary
- customer_id: identifier @reference(Customer)
- status: enum = "pending"
  - pending: "Pending"
  - paid: "Paid"
  - shipped: "Shipped"
  - cancelled: "Cancelled"

### Rollup
- item_count: integer @rollup(OrderItem.order_id, count)
- total_amount: decimal(12,2) @rollup(OrderItem.order_id, sum(subtotal))
- avg_item_price: decimal(10,2) @rollup(OrderItem.order_id, avg(unit_price))
- max_quantity: integer @rollup(OrderItem.order_id, max(quantity))
- product_names: string[] @rollup(OrderItem.order_id, list(product_name))
```

```markdown
## Customer
- id: identifier @primary
- name: string(100)

### Rollup
- order_count: integer @rollup(Order.customer_id, count)
- total_spent: decimal(12,2) @rollup(Order.customer_id, sum(total_amount))
- last_order_date: timestamp? @rollup(Order.customer_id, max(ordered_at))
- unique_products: integer @rollup(Order.customer_id, count_distinct(product_id))
```

#### 4.6.5 Conditional Rollup

Filters can be added to aggregation:

```markdown
# Simple format
- active_orders: integer @rollup(Order.customer_id, count, where: "status != 'cancelled'")
- paid_total: decimal(12,2) @rollup(Order.customer_id, sum(total_amount), where: "status = 'paid'")
```

Extended format (for complex conditions):

```markdown
- monthly_revenue: decimal(12,2)
  - rollup: OrderItem.order_id
  - function: sum(subtotal)
  - where: "status != 'cancelled' AND ordered_at >= date_add(today(), -30, 'day')"
  - description: "Revenue from non-cancelled items in the last 30 days"
```

> **Expression note**: The `where` clause follows the same platform-specific expression convention as `@computed`. M3L focuses on **declaring the intent** (that this is a conditional aggregation), while the specific expression syntax is delegated to the implementation layer.

#### 4.6.6 Rollup Chaining

Rollup results can be referenced by other Rollup or Computed fields:

```markdown
## Customer
- order_count: integer @rollup(Order.customer_id, count)
- total_spent: decimal(12,2) @rollup(Order.customer_id, sum(total_amount))

### Computed from Rollup
- avg_order_value: decimal(10,2) @computed("total_spent / NULLIF(order_count, 0)")
- customer_tier: string @computed("CASE WHEN total_spent > 10000 THEN 'Gold' WHEN total_spent > 5000 THEN 'Silver' ELSE 'Bronze' END")
```

#### 4.6.7 Rollup Constraints

- Rollup is only available on **direct 1:N relationships**. For M:N, define through the intermediate table.
- The `where` clause in conditional Rollup can only reference stored/computed fields of the target model. Referencing other Rollup results is not allowed (prevents circular dependencies).
- `@persisted` Rollup requires a materialization strategy; update triggers must be defined in the implementation layer.

### 4.7 Derived Views
> **Status: Implemented** — Fully supported in `m3l-core` parser and validator (`::view`, Source section, E004, E025).
> Views reach the AST; whether a consumer emits a database view from them is outside this marker (§1.6.1).

Derived Views are virtual models composed from multiple models. They correspond to database Views and use the `::view` type indicator.

#### 4.7.1 Basic Syntax

```markdown
## ViewName ::view
> View description

### Source
- from: PrimaryModel
- join: TargetModel on JoinCondition   # optional — inner join
- left_join: TargetModel on JoinCondition   # optional — left outer join
- where: "filter condition"             # optional — portable expression (§10.7)
- where_raw: "filter" platform: name    # optional, once per platform (§10.7.5)
- order_by: field direction             # optional
- group_by: [fields]                    # optional (aggregate views)

- fieldName: type @from(Model.field)
- fieldName: type @rollup(...)
- fieldName: type @computed("...")
```

Components:
- `::view` — Declares this model as a derived view, not a stored table
- `### Source` — Data source definition section, following the same H3 section pattern as `### Indexes`, `### Relations`, and `### Metadata`
- `@from(Model.field)` — Maps a field from the source model
- `join:` / `left_join:` — How a relation is joined. `join:` is an **inner** join: a row of what came before
  appears only when the condition finds a row of the joined relation. `left_join:` is a **left outer** join: every
  row of what came before appears once per match, or once with the joined relation's columns null when nothing
  matches. Joins apply in the order they are written. The AST records each as `{ "kind": "inner" | "left", "model",
  "on" }`.
- A field that projects a column of a `left_join:` relation is **nullable** — `customer_name: string? @from(Customer.name)`.
  Declaring it without `?` is error `M3L-E036`: the type would promise a value the view cannot always give.

A view header takes attributes the way a model header does — `## ViewName ::view @internal` — and they reach the AST as
the view's `attributes`. `@materialized` (§4.7.5) is the one the language reads itself; it is reported as the view's
`materialized` flag and is not repeated among the attributes.

> **Section separation principle**: View directives (`from`, `join`, `where`, etc.) are placed inside a `### Source` section, separate from field definitions. This follows the existing M3L pattern where model-level meta information is always separated into H3 sections.

> **`@from` vs `@lookup`**: Both reference fields from other models but work in different contexts. `@lookup` is an inline navigation — it declares an FK path and the runtime auto-joins. `@from` is an explicit projection — it selects from models already joined in `### Source`. Principle: **Lookup navigates, From projects.**

#### 4.7.2 Simple View (Single Source)

```markdown
## ActiveProducts ::view
> Active products available for sale

### Source
- from: Product
- where: "is_active = true AND stock_quantity > 0"
- order_by: name asc

- id: identifier @from(Product.id)
- name: string @from(Product.name)
- price: decimal(10,2) @from(Product.price)
- stock: integer @from(Product.stock_quantity)
```

#### 4.7.3 Join View (Multi Source)

```markdown
## OrderDetail ::view
> Order detail information - combines order, customer, and item data

### Source
- from: Order
- join: Customer on Order.customer_id = Customer.id
- join: OrderItem on Order.id = OrderItem.order_id
- join: Product on OrderItem.product_id = Product.id

- order_number: string @from(Order.order_number)
- ordered_at: timestamp @from(Order.ordered_at)
- status: string @from(Order.status)
- customer_name: string @from(Customer.name)
- customer_email: string @from(Customer.email)
- product_name: string @from(Product.name)
- quantity: integer @from(OrderItem.quantity)
- unit_price: decimal(10,2) @from(OrderItem.unit_price)
- subtotal: decimal(12,2) @from(OrderItem.subtotal)
```

A relation that may have no matching row — an optional reference, or a one-to-one extension a row may lack — is
joined with `left_join:`, and the fields it gives are nullable:

```markdown
## OrderWithCustomer ::view
> Every order, with its customer where it has one

### Source
- from: Order
- left_join: Customer on Order.customer_id = Customer.id

- order_number: string @from(Order.order_number)
- customer_name: string? @from(Customer.name)
```

With `join:` here, an order without a customer would not appear in the view at all.

#### 4.7.4 Aggregate View

```markdown
## CustomerStats ::view
> Per-customer order statistics

### Source
- from: Customer
- group_by: [Customer.id, Customer.name, Customer.email]

- customer_name: string @from(Customer.name)
- email: string @from(Customer.email)
- total_orders: integer @rollup(Order.customer_id, count)
- total_spent: decimal(12,2) @rollup(Order.customer_id, sum(total_amount))
- last_order: timestamp? @rollup(Order.customer_id, max(ordered_at))
- avg_order_value: decimal(10,2) @computed("total_spent / NULLIF(total_orders, 0)")
- tier: string @computed("CASE WHEN total_spent > 10000 THEN 'Gold' WHEN total_spent > 5000 THEN 'Silver' ELSE 'Bronze' END")
```

#### 4.7.5 Materialized View

Physically stored views for performance optimization:

```markdown
## MonthlySalesReport ::view @materialized
> Monthly sales report - refreshed daily

### Source
- from: Order
- where: "status IN ('paid', 'shipped', 'delivered')"
- group_by: [year_month]

### Refresh
- strategy: scheduled
- interval: "daily 02:00"

- year_month: integer @computed("year(ordered_at) * 100 + month(ordered_at)")
- order_count: integer @rollup(Order.customer_id, count)
- total_revenue: decimal(12,2) @rollup(Order.customer_id, sum(total_amount))
- unique_customers: integer @computed("COUNT(DISTINCT customer_id)")
```

`unique_customers` aggregates the group's own rows. The portable subset (§10.7) has no aggregate functions — an aggregate
over related rows is a `@rollup` — so this expression is platform SQL; how a grouped view states an aggregate of its own
rows portably is an open question of RFC-0005.

`### Refresh` declares **when** the stored rows are to be brought up to date. Carrying that out — a scheduled job, a
refresh after the source tables change, a manual step — belongs to the implementation and the deployment, not to the model:
the language has no scheduler, and the same model may refresh differently in two deployments. An implementation that does
not carry a declared strategy out says so, rather than producing a stored view that is silently never refreshed.

#### 4.7.6 View Nesting

A view can use another view as its data source by specifying it in the `from` directive:

```markdown
## ActiveCustomerStats ::view
> Customer statistics filtered to active customers only

### Source
- from: CustomerStats
- where: "total_orders > 0 AND last_order > date_add(today(), -365, 'day')"

- customer_name: string @from(CustomerStats.customer_name)
- email: string @from(CustomerStats.email)
- total_orders: integer @from(CustomerStats.total_orders)
- total_spent: decimal(12,2) @from(CustomerStats.total_spent)
- last_order: timestamp? @from(CustomerStats.last_order)
- churn_risk: string @computed("CASE WHEN last_order < date_add(today(), -180, 'day') THEN 'High' WHEN last_order < date_add(today(), -90, 'day') THEN 'Medium' ELSE 'Low' END")
```

> **Nesting instead of inheritance**: View extension does not use the `:` (inheritance) syntax. In M3L, `:` means field inheritance (`## Product : BaseModel`), but view extension is query composition (source + filter + projection) — a semantically different operation. Following the SQL pattern `CREATE VIEW AS SELECT ... FROM another_view WHERE ...`, views are nested explicitly via `from`.

#### 4.7.7 View Constraints

- Derived Views are **read-only**. They cannot be targets of INSERT/UPDATE/DELETE operations.
- Views can reference other views via `from`, but **maximum nesting depth of 2** is recommended.
- `@materialized` views must specify a refresh strategy in the `### Refresh` section.
- Joins require **explicit conditions only** (no implicit joins).
- M3L Views focus on **declarative composition**. Complex subqueries, UNION, window functions, etc. are delegated to the implementation layer.

#### 4.7.8 SQL Code Block Source

As an alternative to key-value Source definitions, views can use SQL code blocks directly:

````markdown
## CustomerReport ::view

### Source
```sql
FROM Customer c
JOIN Order o ON c.id = o.customer_id
WHERE o.status != 'cancelled'
GROUP BY c.id, c.name
```

- customer_name: string @from(Customer.name)
- total_orders: integer @computed(`COUNT(o.id)`)
````

The SQL block and key-value formats cannot be mixed within the same Source section. Field definitions follow after the code block.

AST: When a SQL code block is used, `source_def.raw_sql` contains the SQL text and `source_def.language_hint` contains the language tag (e.g., "sql"). The `from`, `joins`, `where` etc. fields are not populated.

### 4.8 Conditional Fields
> **Status: Planned** — Not yet implemented in parser.

Fields that exist or are required only under certain conditions.

#### 4.8.1 Basic Conditional Fields

```markdown
- expiry_date: date @if(status == "temporary")
```

#### 4.8.2 Complex Conditional Fields

```markdown
- company_name: string(100)
  - required: "account_type == 'business'"
  - visible: "account_type == 'business'"
```

### 4.9 Complex Data Structures
> **Status: Partial** — `object` sub-fields and `map<K,V>` type parsing implemented. Nesting depth warning (W002) implemented. Array-of-objects and deep nesting validation are basic.

Defining complex nested data structures.

#### 4.9.1 Object Types

```markdown
- address: object
  - street: string(100)
  - city: string(50)
  - postal_code: string(20)
  - country: string(2)
```

#### 4.9.2 Array of Objects

```markdown
- addresses: object[]
  - type: string  # Each object in the array has these fields
  - street: string
  - city: string
  - country: string
```

#### 4.9.3 Map Types

```markdown
- preferences: map<string, string>
```

With specified structure:

```markdown
- translations: map<string, object>
  - key_format: "[a-z]{2}"  # Language code format
  - value:
    - title: string
    - description: string
```

#### 4.9.4 Nesting Depth Guidelines

Object nesting should not exceed 3 levels for readability in markdown viewers. Deeper structures should be extracted into separate models.

**Acceptable (3 levels):**

```markdown
- shipping: object
  - address: object
    - street: string(200)
    - city: string(100)
    - postal_code: string(20)
  - method: string
```

**Avoid (4+ levels):**

```markdown
- config: object
  - display: object
    - theme: object
      - colors: object          # Level 4 — extract to separate model
        - primary: string
        - secondary: string
```

**Refactored:**

```markdown
## ThemeColors
- primary: string(7)
- secondary: string(7)
- accent: string(7)

## DisplayConfig
- theme_colors: ThemeColors     # Reference instead of deep nesting
- font_size: integer = 14
```

### 4.10 Validation Rules
> **Status: Partial** — `@validate` attribute is recognized and passed through to AST. Cross-field validation (### Validations section) is not yet implemented.

Rules for validating field values.

#### 4.10.1 Basic Validation

```markdown
- username: string(50) @validate(pattern("[a-zA-Z0-9_]+"))
```

#### 4.10.2 Multiple Validation Rules

```markdown
- email: string
  - validate:
    - required: true
    - format: email
    - unique: true
```

#### 4.10.3 Cross-Field Validation

```markdown
### Validations
- password_match:
  - rule: "password == password_confirmation"
  - message: "Passwords do not match"
  - trigger: [create, password_update]
```

### 4.11 Templates and Generics
> **Status: Planned** — Generic type parameters (`<T>`) are parsed at the lexer level, but template definition and instantiation logic is not yet implemented.

Defining reusable templates with generic parameters.

#### 4.11.1 Generic Types

```markdown
## List<T>
- items: T[]
- count: integer
```

#### 4.11.2 Using Generic Types

```markdown
## ProductList : List<Product>
- category: string
```

## 5. External References

### 5.1 Imports
> **Status: Implemented** — `@import` parsing, alias support, and circular import detection (E003) are fully implemented.

Importing definitions from other M3L files.

```markdown
@import "common/base_models.m3l"
@import "common/interfaces.m3l" as interfaces
```

- **Relative paths** (`./`, `../`): Resolved from the current file's directory
- **Package paths** (no prefix): Resolved from the project root
- **Aliases** (`as name`): Qualify references with the alias (e.g., `interfaces.Timestampable`)
- **Without alias**: All exported models are available by short name in the current scope
- **Circular imports**: Detected by the parser and raised as error `M3L-E003`
- **Unmatched imports**: When the files read together are the whole set (a project or directory), an `@import` that names none of them is error `M3L-E033`, at the import's line
- **Diamond dependency**: Same file imported through multiple paths is loaded once

See [10.6 Import Resolution](#106-import-resolution) for detailed rules.

### 5.2 External Schema References
> **Status: Planned** — Not yet implemented in parser. The `external://` protocol is specified but has no parser support.

Referencing external schemas or models.

```markdown
- category_id: identifier @reference(external://taxonomy.Category)
```

### 5.3 Project Configuration
> **Status: Implemented** — Fully supported in `m3l-cli`.

M3L projects can include a `m3l.config.yaml` file in the project root to configure how the CLI discovers and processes source files. This file is optional — when absent, the CLI uses default behavior.

#### 5.3.1 File Location

The configuration file must be named `m3l.config.yaml` and placed in the project root directory. The CLI reads the configuration that selects the files from the directory it is passed (or the current working directory). The project root package imports resolve from is found as §10.6.1 describes — a configuration file in a directory above the one passed marks that directory as the root, but its `sources` select nothing there.

#### 5.3.2 Schema

```yaml
name: my-project
version: "1.0.0"
sources:
  - "models/**/*.m3l.md"
  - "schemas/*.m3l"
```

| Field | Type | Required | Description |
|---|---|---|---|
| `name` | `string` | No | Project name. Included in the AST output as `project.name`. |
| `version` | `string` | No | Project version. Included in the AST output as `project.version`. |
| `sources` | `string[]` | No | Array of glob patterns specifying which files to parse. Patterns are resolved relative to the project root. |

#### 5.3.3 Default Behavior

When no `m3l.config.yaml` exists, or when the `sources` field is omitted or empty, the CLI scans the project directory recursively for files matching:

- `**/*.m3l.md`
- `**/*.m3l`
- `**/*.md`

Files are deduplicated (e.g., `foo.m3l.md` matches both `*.m3l` and `*.md` patterns) and sorted alphabetically before parsing.

#### 5.3.4 Source Pattern Examples

```yaml
# Parse only models in a specific directory
sources:
  - "models/**/*.m3l.md"

# Multiple directories with different extensions
sources:
  - "domain/**/*.m3l.md"
  - "shared/*.m3l"
  - "schemas/**/*.md"

# Single file
sources:
  - "schema.m3l.md"
```

> **Note**: The `sources` patterns use standard glob syntax (`*`, `**`, `?`). The `**` pattern matches any number of directories, including zero.

## 6. Versioning and Migration

### 6.1 Schema Versioning
> **Status: Planned** — Not yet implemented in parser.

Version information for the schema.

```markdown
# Domain Data Model
### Version
- major: 2
- minor: 1
- patch: 3
- date: 2023-10-15
```

### 6.2 Migration Notation
> **Status: Planned** — Not yet implemented in parser.

Defining changes between schema versions.

```markdown
### Migration (v1.0 → v2.0)
- changed:
  - Person.email: @unique (added)
  - Content.body: text → rich_text (type change)
- added:
  - Person.phone: string(20)?
- removed:
  - Person.fax
```

## 7. Complete Examples

### 7.1 Content Management Example

```markdown
# Content Management Data Model

## Timestampable ::interface # Common timestamp fields
- created_at: timestamp = now()
- updated_at: timestamp = now() @on_update(now())

## Trackable ::interface # Common tracking fields
- created_by: identifier? @reference(Person)
- updated_by: identifier? @reference(Person)

## BaseModel : Timestampable
- id: identifier @primary @generated

## Person : BaseModel, Trackable
- username: string(50) @unique @searchable
  > Unique identifier used for login
- email: string(100) @unique @searchable
- password: string(100)
- first_name: string(50)
- last_name: string(50)
- bio: text?
- profile_image: string?(255)
- status: enum = "active"
  - active: "Active account"
  - suspended: "Suspended"
  - inactive: "Inactive account"
- last_login: timestamp?
- full_name: string @computed("concat(first_name, ' ', last_name)")

- @index(email, username, name: "login_info")

- @relation(contents, <- Content.author_id) "Content created by person"
- @relation(comments, <- Comment.author_id) "Comments written by person"

## Content : BaseModel, Trackable
- title: string(200) @searchable
- slug: string(200) @unique
  > Content identifier used in URL
- body: text @searchable
- summary: text?
- status: enum = "draft"
  - draft: "Draft"
  - published: "Published"
  - scheduled: "Scheduled"
  - archived: "Archived"
- author_id: identifier @reference(Person) @index
- category_id: identifier? @reference(Category) @index
- view_count: integer = 0
- published_at: timestamp?
- tags: string[]?

- @relation(author, -> Person, from: author_id) "Author of this content"
- @relation(category, -> Category, from: category_id) "Category of this content"
- @relation(comments, <- Comment.content_id) "Comments on this content"

### Metadata
- searchable: true
- archive_after: 730  # Days
```

### 7.2 Order Processing Example

```markdown
# Order Processing Data Model

## Category : BaseModel
- name: string(100) @unique
- parent_id: identifier? @reference(Category)
- description: text?

## Customer : BaseModel
- name: string(100)
- email: string(320) @unique
- tier: string = "Bronze"
- is_active: boolean = true

### Rollup
- order_count: integer @rollup(Order.customer_id, count)
- total_spent: decimal(12,2) @rollup(Order.customer_id, sum(total_amount))
- last_order_date: timestamp? @rollup(Order.customer_id, max(ordered_at))

### Computed from Rollup
- avg_order_value: decimal(10,2) @computed("total_spent / NULLIF(order_count, 0)")
- computed_tier: string @computed("CASE WHEN total_spent > 10000 THEN 'Gold' WHEN total_spent > 5000 THEN 'Silver' ELSE 'Bronze' END")

## Product : BaseModel
- sku: string(50) @unique
- name: string(200)
- description: text
- price: decimal(10, 2) @min(0)
- sale_price: decimal(10, 2)?
- cost: decimal(10, 2)?
- stock_quantity: integer = 0
- category_id: identifier? @reference(Category)
- is_active: boolean = true
- specifications: object
  - weight: decimal(8, 2)?
  - dimensions: object?
    - length: decimal(8, 2)
    - width: decimal(8, 2)
    - height: decimal(8, 2)
  - color: string?
  - material: string?
- images: object[]
  - url: string
  - alt: string
  - is_primary: boolean = false
- tags: string[]?

### Lookup
- category_name: string? @lookup(category_id.name)

### Computed
- profit_margin: decimal(5,2)? @computed("CASE WHEN cost > 0 THEN ((price - cost) / cost) * 100 END")
- is_in_stock: boolean @computed("stock_quantity > 0 AND is_active = true")

- @index(name, sku, name: "product_search", fulltext: true)

- @relation(category, -> Category, from: category_id) "Category this product belongs to"
- @relation(order_items, <- OrderItem.product_id) "Order items containing this product"

## Order : BaseModel
- order_number: string(20) @unique
- customer_id: identifier @reference(Customer)
- status: enum = "pending"
  - pending: "Pending payment"
  - paid: "Paid"
  - processing: "Processing"
  - shipped: "Shipped"
  - delivered: "Delivered"
  - cancelled: "Cancelled"
- shipping_address: object
  - street: string
  - city: string
  - state: string
  - postal_code: string
  - country: string(2)
- billing_address: object?
  - street: string
  - city: string
  - state: string
  - postal_code: string
  - country: string(2)
- payment_method: string
- notes: text?
- ordered_at: timestamp = now()
- shipped_at: timestamp?

### Lookup
- customer_name: string @lookup(customer_id.name)
- customer_email: string @lookup(customer_id.email)

### Rollup
- item_count: integer @rollup(OrderItem.order_id, count)
- total_amount: decimal(12,2) @rollup(OrderItem.order_id, sum(subtotal))

### Computed
- days_since_order: integer @computed("date_diff('day', ordered_at, now())")

- @relation(customer, -> Customer, from: customer_id) "Customer who placed this order"
- @relation(items, <- OrderItem.order_id) "Items in this order"

## OrderItem
- order_id: identifier @reference(Order) @primary(1)
- product_id: identifier @reference(Product) @primary(2)
- quantity: integer @min(1)
- unit_price: decimal(10, 2)
- discount: decimal(10, 2) = 0

### Lookup
- product_name: string @lookup(product_id.name)
- product_sku: string @lookup(product_id.sku)
- customer_name: string @lookup(order_id.customer_id.name)  # 2-hop

### Computed
- subtotal: decimal(12, 2) @computed("quantity * unit_price - discount")

- @relation(order, -> Order, from: order_id) "Order containing this item"
- @relation(product, -> Product, from: product_id) "Product in this order item"

## OrderSummary ::view
> Order summary view for dashboard

### Source
- from: Order
- join: Customer on Order.customer_id = Customer.id
- where: "Order.status != 'cancelled'"
- order_by: Order.ordered_at desc

- order_number: string @from(Order.order_number)
- ordered_at: timestamp @from(Order.ordered_at)
- status: string @from(Order.status)
- customer_name: string @from(Customer.name)
- customer_tier: string @from(Customer.tier)
- item_count: integer @rollup(OrderItem.order_id, count)
- total_amount: decimal(12,2) @rollup(OrderItem.order_id, sum(subtotal))

## CustomerDashboard ::view
> Per-customer comprehensive statistics

### Source
- from: Customer
- where: "is_active = true"
- group_by: [Customer.id, Customer.name, Customer.email, Customer.tier]

- name: string @from(Customer.name)
- email: string @from(Customer.email)
- tier: string @from(Customer.tier)
- order_count: integer @rollup(Order.customer_id, count)
- total_spent: decimal(12,2) @rollup(Order.customer_id, sum(total_amount))
- active_orders: integer @rollup(Order.customer_id, count, where: "status IN ('pending', 'paid', 'processing')")
- last_order: timestamp? @rollup(Order.customer_id, max(ordered_at))
- avg_order_value: decimal(10,2) @computed("total_spent / NULLIF(order_count, 0)")
```

## 8. Extensions

M3L can be extended with minimal complexity while maintaining readability and focus on table specifications.

### 8.1 Enhanced Documentation

Improved documentation using markdown blockquotes for better readability:

#### 8.1.1 Model Documentation

```markdown
## User
> User account information for the platform
> Supports both Google OAuth and email authentication

- Id: identifier @primary
- Email: string(320) @unique
- Name: string(100)
```

#### 8.1.2 Field Comments

Use inline comments for field descriptions:

```markdown
- Email: string(320) @unique  # Primary contact email
- CreatedAt: timestamp = now()  # Account creation timestamp
```

### 8.2 Basic Constraints

Simple field-level constraints for common validation needs:

```markdown
## Product
- Price: decimal(10,2) @min(0)  # Must be positive
- Stock: integer @min(0) @max(9999)  # Inventory limits
- Name: string(200) @required  # Cannot be null or empty
```

### 8.3 Advanced Field Types

Support for modern data types:

```markdown
## UserProfile
- Id: identifier @primary
- Settings: json  # JSON configuration data
- Tags: string[]  # Array of strings
- Metadata: object  # Structured data
  - Theme: string
  - Language: string(5)
  - Timezone: string(50)
```

### 8.4 Cascade Behavior for Foreign Keys

M3L provides syntax for controlling what a foreign key does when its referenced row is deleted. A reference that
declares nothing refuses the delete (§3.2.1.1); every action that changes other rows is declared.

#### 8.4.1 Symbol-Based Cascade Notation

```markdown
## Block
> User blocking system with cascade protection

- Id: identifier @primary
- BlockerId: identifier @reference(User)!      # NO ACTION - prevents User deletion
- BlockedUserId: identifier @reference(User)!  # NO ACTION - prevents User deletion
- Reason?: string(500)                         # Optional blocking reason
- CreatedAt: timestamp = now()

## Report
> Content reporting system with mixed cascade behavior

- Id: identifier @primary
- ReporterId: identifier @reference(User)!     # NO ACTION - preserve reporter
- TargetType: ReportTargetType
- TargetId: identifier
- Status: ReportStatus = "Pending"
- ReviewedBy: identifier? @reference(User)?   # SET NULL - clear the reviewer when the user goes
- SystemAdmin: identifier @reference(User)!!   # RESTRICT - critical system constraint

## Post
> Blog post with default and declared delete actions

- Id: identifier @primary
- AuthorId: identifier @reference(User)        # Default - deleting the author is refused while posts refer to it
- CategoryId: identifier? @reference(Category)? # SET NULL - a post survives its category
- ModeratedBy: identifier? @reference(User)    # Default - deleting the moderator is refused while referenced
```

#### 8.4.2 Cascade Behavior Guidelines

**Default (no symbol)**: deleting the referenced row is refused while it is referenced — nothing is removed or cleared
that the model did not ask for
```markdown
- AuthorId: identifier @reference(User)        # Deleting the user is refused while posts refer to it
- CategoryId: identifier? @reference(Category) # Nullable, and still refused — nullability is not a delete action
```

**CASCADE (`on_delete: cascade`)**: Use for parent-child relationships where child data becomes meaningless without parent
```markdown
- OrderId: identifier
  - reference: Order
  - on_delete: cascade                         # Delete order lines with their order
```

**NO ACTION (!)**: Use for important reference data that should be preserved — the default, written out
```markdown
- CreatedBy: identifier @reference(User)!      # Preserve audit trail
- ModeratorId: identifier @reference(User)!    # Prevent moderator deletion
```

**SET NULL (?)**: Use for optional relationships where record should survive parent deletion
```markdown
- ReviewedBy: identifier? @reference(User)?    # Clear reviewer on deletion
- AssignedTo: identifier? @reference(User)?    # Clear assignment on deletion
```

**RESTRICT (!!)**: Use for critical system constraints that must never be deleted
```markdown
- SystemAdminId: identifier @reference(User)!!  # Critical system constraint
- RootCategory: identifier @reference(Category)!! # Foundation data
```

## 9. Best Practices and Anti-patterns

### 9.1 Recommended Practices

#### 9.1.1 Organization

- Group related models in the same M3L document
- Put commonly used interfaces and base models in separate files
- Organize fields in a logical order (identifiers first, then core data, then metadata)
- Use sections for complex models with many relationships

#### 9.1.2 Documentation

- Include a description for every model
- Document complex fields, particularly those with business rules
- Use comments to explain non-obvious relationships or constraints
- Provide examples for fields with specific formats

#### 9.1.3 Expression Patterns

- Use the simplest expression pattern that adequately captures the metadata
- Use one-line format for simple fields
- Use model-level attributes for relationships and indexes when possible
- Use section format only when needed for groups of related items
- Be consistent in your chosen pattern throughout a document

#### 9.1.4 Extension Usage

- Use storage hints for multi-tier architectures
- Define business constraints close to field definitions

#### 9.1.5 Cascade Behavior Best Practices

- **Declare every delete action that changes other rows** - `on_delete: cascade` and `?` (SET NULL) are never implied; a reference without them refuses the delete
- **Use NO ACTION (!)** for audit trail preservation, user blocking systems, and critical reference data
- **Use SET NULL (?)** for optional assignments where the record should survive reference deletion
- **Use RESTRICT (!!)** for critical system constraints that should never be deleted
- **Document cascade decisions** with inline comments explaining the business rationale
- **Test cascade scenarios** thoroughly, especially for complex multi-table relationships
- **Avoid cascade conflicts** by using NO ACTION for circular or complex reference patterns

**Default Examples:**
```markdown
# No symbol: the delete is refused while referenced, nullable or not
- AuthorId: identifier @reference(User)
- ReviewedBy: identifier? @reference(User)
```

**Syntax Choice Guidelines:**
```markdown
# Simple cases: Use symbol syntax (Tier 1)
- CreatedBy: identifier @reference(User)       # Default (refused while referenced)
- ReviewedBy: identifier @reference(User)!     # NO ACTION
- AssignedTo: identifier? @reference(User)?    # SET NULL
- SystemAdmin: identifier @reference(User)!!   # RESTRICT

# Complex cases: Use extended format (Tier 2)
- author_id: identifier
  - reference: User
  - on_delete: cascade
  - on_update: cascade
```

**Anti-patterns to avoid:**
```markdown
# BAD: Multiple CASCADE paths to same table can cause conflicts (SQL Server refuses them)
- BlockerId: identifier
  - reference: User
  - on_delete: cascade
- BlockedUserId: identifier
  - reference: User
  - on_delete: cascade                         # a second cascading path to User

# GOOD: Leave blocking/audit references at the default, or say NO ACTION
- BlockerId: identifier @reference(User)!      # NO ACTION - preserve blocking data
- BlockedUserId: identifier @reference(User)!  # NO ACTION - preserve blocking data

# MIXED: Different business logic for references to the same model
- UserId: identifier
  - reference: User
  - on_delete: cascade                         # User data goes with the user
- CreatedBy: identifier @reference(User)!      # Creator audit preserved
- SystemRole: identifier @reference(User)!!    # Critical system constraint
```
- Apply security attributes consistently across models
- Use events sparingly for critical business state changes

## 10. Appendix

### 10.1 Terminology

| Term | Definition |
|---|---|
| **Model** | A data structure definition, analogous to a database table or class |
| **Field** | An attribute of a model, analogous to a column or property |
| **Enum** | A predefined set of named values |
| **Interface** | A shared set of fields that models can inherit |
| **View** | A virtual, read-only model composed from other models |
| **Lookup** | A derived field that references a value from a related model via FK |
| **Rollup** | A derived field that aggregates values from child records (1:N) |
| **Computed** | A derived field whose value is calculated from an expression |
| **Namespace** | A logical grouping for models and schemas |
| **Attribute** | An `@`-prefixed annotation on fields or models |

### 10.2 Mapping to Implementation

| M3L Concept | SQL | ORM (C#/Java) | NoSQL |
|---|---|---|---|
| Model | Table | Entity class | Collection |
| Field | Column | Property | Field |
| `identifier @primary` | `PRIMARY KEY` | `[Key]` / `@Id` | `_id` |
| `@reference(Model)` | `FOREIGN KEY` | Navigation property | Embedded ref / DBRef |
| `::enum` | `ENUM` / Lookup table | `enum` type | String field |
| `::view` | `CREATE VIEW` | Query object / DTO | Aggregation pipeline |
| `@computed` | Computed column / Generated | `[DatabaseGenerated]` | Virtual field |
| `@lookup` | `JOIN` expression | Lazy/Eager load | `$lookup` |
| `@rollup` | Subquery / Aggregate | LINQ aggregate | `$group` |
| `@materialized` | Materialized view | Cached query | On-demand materialization |

### 10.3 Formal Grammar (PEG)

This section defines the normative grammar for M3L using PEG (Parsing Expression Grammar) notation. The grammar establishes the canonical token order and structure that all conforming parsers must follow.

#### 10.3.1 Document Structure

```peg
Document       ← (Namespace / PrefixDecl)* (Import / HRule / ModelDef / EnumDef / InterfaceDef / ViewDef / ExtendDef / BasedModel)*
Namespace      ← '# Namespace:' _ QualifiedName NL
                / '#' _ FreeText NL
Import         ← '@import' _ QuotedString (_ 'as' _ Identifier)? NL
HRule          ← '---' '-'* NL
```

#### 10.3.2 Model and Element Definitions

```peg
ModelDef       ← '## ' ModelName Inheritance? ModelAttrs? NL
                  Description? (FieldDef / SectionDef / RelationLine / IndexLine / MetaLine)*
PrefixDecl     ← '# Prefix:' _ [a-z] [a-z0-9]* NL
ExtendDef      ← '## ' Identifier _ '::extend' NL
                  FieldDef*
BasedModel     ← '## ' Identifier _ '::' ('aspect' / 'subtype') '(' Identifier ')' Inheritance? NL
                  Description? (FieldDef / SectionDef / RelationLine / IndexLine / MetaLine)*
EnumDef        ← '## ' Identifier ('(' Label ')')? _ '::enum' Inheritance? NL
                  Description? EnumValue+
InterfaceDef   ← '## ' Identifier ('(' Label ')')? _ '::interface' NL
                  Description? FieldDef+
ViewDef        ← '## ' Identifier ('(' Label ')')? _ '::view' ViewAttrs? NL
                  Description? SourceSection? FieldDef* SectionDef*

ModelName      ← Identifier ('(' Label ')')?
Inheritance    ← _ ':' _ Identifier (',' _ Identifier)*
ModelAttrs     ← (_ '@' Identifier ('(' AttrParams ')')?)+
ViewAttrs      ← (_ '@' Identifier ('(' AttrParams ')')?)*
```

Only a model header and a `::view` header take attributes — an `::aspect` or `::subtype` header among the model
headers, since each declares an ordinary model that also names a base (§3.4.8): `## Profile ::aspect(Asset)
@table("asset_profiles")`. Attributes written on any other kind's header — an enum, an interface, a flow, an
`::attribute` definition — are not read and are reported (`M3L-W010`). So are words a header has no place for — text that is none of the name, label, parents,
attributes and description (`## Status ::enum oops`, `## Product oops`); on a model header the name is the leading
identifier, not the line.

#### 10.3.3 Field Definition

The canonical token order for field definitions is **fixed**. Deviations from this order are parser errors.

```peg
FieldDef       ← '- ' FieldName ':' _ TypeExpr DefaultValue? Attributes? Description? InlineComment? NL
               / '- ' FieldName NL ExtendedField+
               / '- ' FieldName ':' _ TypeExpr NL ExtendedField+

FieldName      ← Identifier ('(' Label ')')?
TypeExpr       ← BaseType TypeParams? Nullable? Array?
BaseType       ← 'string' / 'integer' / 'decimal' / 'boolean' / 'text' / 'timestamp'
               / 'date' / 'time' / 'identifier' / 'enum' / 'object' / 'json' / 'binary'
               / 'long' / 'short' / 'byte' / 'float' / 'double' / 'rowversion' / 'writesequence'
               / 'email' / 'phone' / 'url' / 'money' / 'percentage'
               / 'map' '<' TypeExpr ',' _ TypeExpr '>'
               / Identifier
TypeParams     ← '(' Number (',' _ Number)* ')'
Nullable       ← '?'
Array          ← '[]'
DefaultValue   ← _ '=' _ Expression
Attributes     ← (_ Attribute)+
Attribute      ← '@' AttrName ('(' AttrParams ')')? CascadeSuffix?
CascadeSuffix  ← '!' / '!!' / '?'
Description    ← _ '"' [^"]* '"'
InlineComment  ← _ '#' [^\n]*
```

**Token order**: `name: type = default @attrs "description" # comment`

This matches the parser implementation's positional scanner, which processes tokens left-to-right in this exact order.

#### 10.3.4 Sections and Directives

```peg
SectionDef     ← '### ' SectionName NL SectionContent+
SectionName    ← 'Source' / 'Indexes' / 'Relations' / 'Metadata' / 'Behaviors'
               / 'Validations' / 'PrimaryKey' / 'Refresh' / 'Version' / 'Migration' _ FreeText

SourceSection  ← '### Source' NL SourceDirective+ FieldDef*
SourceDirective← '- ' ('from' / 'left_join' / 'join' / 'where' / 'order_by' / 'group_by') ':' _ FreeText NL

EnumValue      ← '- ' Identifier ':' _ QuotedString NL
               / '- ' Identifier ':' _ TypeExpr _ '=' _ Expression _ QuotedString? NL
               / '- ' QuotedString ':' _ QuotedString NL

ExtendedField  ← '  - ' Identifier ':' _ FreeText NL
Description    ← '>' _ FreeText NL
```

#### 10.3.5 Primitives

```peg
Identifier     ← [a-zA-Z_] [a-zA-Z0-9_]*
QualifiedName  ← Identifier ('.' Identifier)*
Label          ← [^)]+
FreeText       ← [^\n]+
QuotedString   ← '"' [^"]* '"'
Number         ← [0-9]+
Expression     ← QuotedString / FunctionCall / Number / 'true' / 'false' / Identifier
FunctionCall   ← Identifier '(' FreeText? ')'
AttrName       ← Identifier
AttrParams     ← BalancedContent
BalancedContent← ([^()] / '(' BalancedContent ')')*
_              ← [ \t]+
NL             ← '\n' / '\r\n'
```

#### 10.3.6 Encoding and Whitespace

- **Encoding**: UTF-8 required
- **Line endings**: LF (`\n`) is canonical; CRLF is accepted and normalized to LF
- **Indentation**: Extended format uses 2-space indentation (4 spaces also accepted; tabs not recommended)
- **Inter-token spacing**: 1+ spaces/tabs between tokens, normalized to single space

### 10.4 Type Catalog

The following table defines all official M3L types. Types not listed here are treated as model references.

#### 10.4.1 Primitive Types

| Type | Parameters | Description | Example |
|---|---|---|---|
| `string` | `(maxLength)` | Length-limited string | `string(200)` |
| `text` | — | Unlimited-length string | `text` |
| `byte` | — | 8-bit unsigned integer (0–255) — a number, not a byte array (see `binary`) | `byte` |
| `short` | — | 16-bit integer | `short` |
| `integer` | — | 32-bit integer | `integer` |
| `long` | — | 64-bit integer | `long` |
| `decimal` | `(precision, scale)` | Fixed-point number | `decimal(10,2)` |
| `float` | — | 32-bit floating-point number (IEEE 754 binary32) | `float` |
| `double` | — | 64-bit floating-point number (IEEE 754 binary64) | `double` |
| `boolean` | — | True/false | `boolean` |
| `date` | — | Date without time | `date` |
| `time` | — | Time without date | `time` |
| `timestamp` | — | Date + time + timezone | `timestamp` |
| `identifier` | — | Unique ID (UUID or platform-specific) | `identifier` |
| `binary` | `(maxSize)?` | Binary data | `binary(1048576)` |
| `rowversion` | — | Row version maintained by the database engine — see below | `rowversion` |
| `writesequence` | — | Position of the transaction that wrote the row, assigned by the database engine — see below | `writesequence` |

**Numeric widths.** Every integer and floating-point type states its width, so each maps to one
native type without the consumer having to guess. The integer ladder is `byte` (8, unsigned) →
`short` (16) → `integer` (32) → `long` (64); the floating-point ladder is `float` (32) → `double`
(64). Use `decimal` wherever exact fractional values matter (money, quantities) — both
floating-point types are approximate.

> `float` carried no stated width before `short`, `byte` and `double` were added, and consumers
> were free to read it as either width. It is now 32-bit. A model that meant a 64-bit value
> should say `double`.

**Row versions.** A `rowversion` field holds a value the database engine changes on every write to
the row. It is the model's optimistic-concurrency token: a client that read version *v* can ask for
its update to apply only while the row is still at *v*, so a write based on stale data is refused
instead of silently overwriting the one before it. The value is opaque — compare it for equality,
never order or compute with it.

The value belongs to the engine, which is what the rules below follow from:

- A model has **at most one** `rowversion` field, counting inherited ones (`M3L-E023`) — a row has
  one version.
- A `rowversion` field is never nullable, an array, or given a default, and never carries `@pk`,
  `@primary`, `@unique`, `@reference` or `@fk` (`M3L-E024`). It changes on every write, so it can
  identify neither the row nor another one.
- Applications read it and send it back; they do not write it. Consumers treat it as read-only on
  every write path.

How the version is stored is a consumer mapping, not part of the language. An engine with a row
version column type uses it (SQL Server `rowversion`); an engine without one maps the field to the
mechanism it has instead (PostgreSQL's `xmin` system column), and may then create no column for it
at all.

**Write sequences.** A `writesequence` field holds a value the database engine assigns from the
transaction that writes the row. Unlike a row version, its order is the point: values from different
transactions compare in the order the engine handed them out, and the engine can say how far that
order is settled — a bound below which every value belongs to a transaction that has already
finished. A reader that remembers the last value it read, and reads on only up to that bound, sees
every row exactly once even when a transaction that started earlier commits later: the late row
arrives late, it is not skipped. Rows written by one transaction may share a value.

The type is meant for rows that are written once and not updated — an append-only record. Whether
an update assigns a new value is the engine's: one that keeps a single version column per row
refreshes it (SQL Server), one that stamps the inserting transaction does not (PostgreSQL).

- A model has **at most one** `writesequence` field, counting inherited ones, and none beside a
  `rowversion` field (`M3L-E037`) — an engine that stores either as its row version column has one
  such column per table.
- The rules for a row version's modifiers and attributes apply unchanged (`M3L-E024`): never
  nullable, an array, or given a default, never `@pk`, `@primary`, `@unique`, `@reference` or `@fk`.
  An index is allowed, and is what a reader that reads on from a value wants.

How the value is stored is a consumer mapping. An engine with a row version column type can use it
(SQL Server `rowversion`, with `MIN_ACTIVE_ROWVERSION()` as the bound); an engine with transaction
ids can store the writing transaction's id (PostgreSQL `xid8` defaulting to `pg_current_xact_id()`,
with `pg_snapshot_xmin(pg_current_snapshot())` as the bound).

#### 10.4.2 Semantic Types (Shorthands)

> **Status: Partial** — the reference parser recognizes these type names and reports
> them unchanged. It does **not** expand them to the `Expands To` column, and it does
> not check the `Implicit Validation` column. Both columns are normative for consumers,
> which each carry the table themselves (§1.6.2).

| Type | Expands To | Implicit Validation |
|---|---|---|
| `email` | `string(320)` | RFC 5321 email format |
| `phone` | `string(20)` | E.164 phone format |
| `url` | `string(2048)` | RFC 3986 URL format |
| `money` | `decimal(19,4)` | Non-negative |
| `percentage` | `decimal(5,2)` | 0–100 range |

##### What the `Expands To` column is sized against

For `email`, `url`, `money`, and `percentage` the bound is the format's own maximum on
the value **as written** (or a superset of the stated range). A consumer may adopt those
bounds without the validation column and nothing well-formed is ever rejected — the
format simply goes unchecked.

**`phone` is the exception, and the only row whose two columns cannot be separated.**
E.164 is a *normalization*, not merely a rule about which strings are acceptable:
`string(20)` is sized for `+` followed by at most 15 digits, whereas the same phone
number written the way people enter it — separators, a spelled-out international prefix,
an extension — routinely exceeds 20 characters. So the four combinations do not all
stand up:

| Adopted for `phone` | Result |
|---|---|
| Both columns | The specified behavior — values are stored normalized, and 20 fits them. |
| `Implicit Validation` only | Well-formed values, storage chosen by the consumer. Coherent. |
| Neither | The type is a documentation hint, like a comment. Coherent. |
| `Expands To` only | 🔴 **Incoherent** — the bound without the normalization that sized it. It rejects ordinary input while still accepting values that are not phone numbers at all. |

A consumer that cannot adopt a bound as specified should record the value it uses and
why it differs, so the deviation stays visible when the format half arrives.

#### 10.4.3 Structural Types

| Type | Parameters | Description | Example |
|---|---|---|---|
| `object` | — | Nested structure (inline field definition required) | `object` + sub-fields |
| `json` | — | Unstructured JSON data (no schema) | `json` |
| `enum` | — | Enumeration (inline or standalone) | `enum` + value list |
| `map` | `<keyType, valueType>` | Key-value mapping | `map<string, string>` |

> **`object` vs `json`**: `object` has inline schema (fields defined below it); `json` is schema-free arbitrary JSON data.

#### 10.4.4 Type Modifiers

| Modifier | Position | Description | Example |
|---|---|---|---|
| `?` | After type | Nullable | `string?` |
| `[]` | After type | Array | `string[]` |
| `?[]` | After type | Array of nullable elements | `string?[]` |
| `[]?` | After type | Nullable array | `string[]?` |

#### 10.4.5 Deprecated Types

| Deprecated | Replacement | Notes |
|---|---|---|
| `datetime` | `timestamp` | Parser should emit warning and treat as `timestamp` |

### 10.5 Error Catalog

Conforming parsers should use these error codes for consistent diagnostics.

#### 10.5.1 Errors

| Code | Message Template | Description |
|---|---|---|
| `M3L-E001` | Rollup FK `{field}` missing `@reference` | Rollup references a FK field that lacks `@reference` |
| `M3L-E002` | Lookup FK `{field}` missing `@reference` | Lookup references a FK field that lacks `@reference` |
| `M3L-E003` | Circular import detected: {chain} | Import graph contains a cycle |
| `M3L-E004` | View references non-existent model `{model}` | View `from` or `join` targets undefined model |
| `M3L-E005` | Duplicate {kind} name `{name}` | Same name declared more than once in one namespace — models, enums, interfaces, views and flows share one set of names there. The same name in two namespaces is two declarations (§2.1.3 Rule 1), not this |
| `M3L-E006` | Duplicate field `{field}` in model `{model}` | Same field name within a model |
| `M3L-E007` | Unresolved parent `{parent}` in inheritance | `## Child : Parent` where Parent is not defined |
| `M3L-E008` | Ambiguous model reference `{name}` — declared in namespaces {ns1}, {ns2} | A short name written as a parent, base, extend target, `@reference`/`@fk`, lookup or rollup target or view source fits declarations in more than one namespace, and neither the referring namespace nor the referring file picks one (§2.1.3 Rule 4) — at the referring declaration, once per name it writes |
| `M3L-E009` | Undefined type `{type}` | Type not in catalog and not a known model/enum |
| `M3L-E010` | Relationship entry `{entry}` matches no `@reference` key: {problem} | A `### Relations` entry or `@relation` (§3.2.6) that names a key the model does not have, a key with no `@reference`/`@fk`, or a target other than the one the key references — or, for a reverse entry, a key on the named model that does not reference this one. `@reference` defines the relationship; an entry only supplements one that exists |
| `M3L-E011` | Extend target `{model}` not found | `## {model} ::extend` references a model that is not defined |
| `M3L-E012` | Extend field `{field}` collides with an existing field in `{model}` | An extend block adds a field name already present on the target — its own, inherited, or added by another extend block |
| `M3L-E013` | Attribute `@{attr}` not allowed in an extend block | `@pk`, `@primary`, and `@override` are reserved for the base model and cannot appear in an extend block |
| `M3L-E014` | Extend block declares parents | `## {model} ::extend : {parent}` — extend blocks cannot declare inheritance |
| `M3L-E015` | Extend block declares `{construct}` | Extend blocks may declare fields only — no sections, model attributes, or composite `@unique`/`@index` |
| `M3L-E016` | `::{kind}` requires a base model argument | `::aspect` and `::subtype` must name a base model: `::{kind}(Base)` |
| `M3L-E017` | Base model `{model}` not found | `::aspect(Base)`/`::subtype(Base)` references a model that is not defined |
| `M3L-E018` | Base model `{model}` is itself an aspect | `::aspect`/`::subtype` bases must not themselves be `::aspect` models |
| `M3L-E019` | `{value}` is not a valid prefix, or the header is repeated/late | `# Prefix:` value does not match `[a-z][a-z0-9]*`, a second header appears in the same file, or a header appears after the file's first declaration |
| `M3L-E020` | Duplicate enum value `{value}` in enum `{enum}` | The same value name appears twice after inheritance is resolved — declared twice in one block, declared by both a parent and the enum itself, or declared by two parents with different labels (§3.1.6). Two parents declaring it identically is the diamond case and is not an error |
| `M3L-E021` | `::extend({arg})` takes no argument | An extend block names its target with the declaration name (`## Target ::extend`), so a parenthesised argument has nowhere to go. Reported rather than ignored because the silence misleads: `## Other ::extend(Base)` is read as extending `Other`, and the resulting `M3L-E011` names a target the author never wrote. Empty parentheses are reported too — they merge correctly, which is why the mistake is only discovered once a name is put inside them |
| `M3L-E022` | Lookup path segment `{segment}` is not a field of `{model}` | A segment of an `@lookup` path names no field on the model reached at that point (§4.5.4 Path resolution). The walk follows each key's `@reference`/`@fk`; a segment after a reference to a model the document does not define is not checked |
| `M3L-E023` | `{model}` declares more than one rowversion field ({fields}) | A model has more than one `rowversion` field (§10.4.1), counting fields it inherits. Reported at the second one |
| `M3L-E024` | {type} field `{field}` in `{model}` cannot {contradiction} | A `rowversion` or `writesequence` field (§10.4.1) is nullable, an array, or given a default, or carries `@pk`, `@primary`, `@unique`, `@reference` or `@fk` — each gives someone other than the engine a say in a value the engine sets on every write |
| `M3L-E025` | View `{view}` field `{field}`: `@from({target})` — {problem} | An `@from(Relation.field)` in a view names a relation that is not the view's `from` or a `join`, or a field that relation does not have (§4.7.1). A relation that is itself undefined is reported once, as `M3L-E004`; a view whose source is a SQL code block (§4.7.8) is not checked |
| `M3L-E026` | `{what}` twice for platform `{platform}` — one expression per platform | A platform declared twice for one expression — two `@computed_raw` on a field, two `where_raw:` in a rollup, or two `- where_raw:` lines in a view's Source (§10.7.5). One expression per platform is what lets an implementation pick its own without guessing |
| `M3L-E027` | `@lookup` chain loops back to itself: `{loop}` | A Lookup field's path ends on a Lookup field whose dependencies lead back to the first (§4.5.4). Reported once per loop, at the loop's first field in declaration order |
| `M3L-E028` | `{element}` declares the former name `{name}`, but one of that name exists now | A former name (§2.2.6) is a current name: a model's, of a model, view or interface in the same namespace; a field's, of a field the model has now — its own, inherited, or added by `::extend`. The old name cannot be both gone and present |
| `M3L-E029` | `{element}` and `{other}` both declare the former name `{name}` | Two models in one namespace, or two fields of one model, list the same former name (§2.2.6). Two elements cannot both have been the same element |
| `M3L-E030` | `{element}` lists `{name}` twice / lists its own name | One `@renamed_from` names a former name twice, or names the element's current name (§2.2.6) |
| `M3L-E031` | `@renamed_from` on `{element}`, which stores nothing under its name | The declaration is on a `::view` or `::flow`, on one of their fields, on a derived field without storage (`@computed` without `@persisted`, `@lookup`, `@rollup`), or on an enum value (§2.2.6). An inherited field is reported once, where it is written |
| `M3L-E032` | `{element}`: the former name `{name}` is not a name | An argument of `@renamed_from` is empty, qualified (a rename stays within its namespace), or not an identifier — or the declaration names none (§2.2.6) |
| `M3L-E033` | `@import "{path}"` names no file of this set | An import, resolved like the circular-import check resolves it (§10.6.1 — relative to the importing file, or to the project root; `.md` may be left off), names none of the files read together. Judged only when the files handed in are the whole set — a project or directory, or a tool's multi-file call; a file read on its own does not follow its imports |
| `M3L-E034` | `@import "{path}" as {alias}`: the alias is already given to the import at line {line} | One file gives one alias to two imports (§10.6.2) — an alias names one file |
| `M3L-E035` | Field `{field}` in `{model}`: the key's target `{target}` names no model | A `@reference(Model)` or `@fk(Model.field)` names no model, view or flow of the files read (§2.1.3) — the key's counterpart of `M3L-E004` (a view source), `M3L-E007` (a parent) and `M3L-E011` (an extend target). A target that fits more than one is `M3L-E008`; one with a scheme (`external://…`, §5.2) is not judged. At the field's line, once where a copied field was written |
| `M3L-E036` | View `{view}` field `{field}`: `@from({target})` reads a left_join, so the field must be nullable | A view field projects a column of a relation its source joins with `left_join:` (§4.7.1) and is declared without `?` — where the join finds no row the column is null. At the field's line |
| `M3L-E037` | `{model}` declares a writesequence beside another engine-set field ({fields}) | A model has a `writesequence` field (§10.4.1) and a second one, or a `rowversion` beside it, counting fields it inherits. Reported at the second engine-set field |
| `M3L-E038` | The comment opened here is never closed — everything below it is hidden | A hidden comment (§4.2.5) has no `-->`. Reported at the line that opens it |

#### 10.5.2 Warnings

| Code | Message Template | Description |
|---|---|---|
| `M3L-W001` | Field `{field}` line length exceeds 80 chars | Strict mode: field definition line too long |
| `M3L-W002` | Object nesting exceeds 3 levels at `{field}` | Strict mode: deeply nested object fields |
| `M3L-W003` | Deprecated syntax: `{syntax}` | Use of deprecated `datetime` type or cascade attributes (`@cascade`, `@no_action`, `@set_null`, `@restrict`) |
| `M3L-W004` | Lookup chain `{path}` exceeds 3 hops | Strict mode: `@lookup` path traverses too many relations |
| `M3L-W005` | Attribute `@{attr}` expects `{type}` argument but got `{type}` | Custom registry attribute (§10.8.7) used with an argument of the wrong type |
| `M3L-W006` | Attribute `@{attr}` argument `{value}` is outside range `[{min}, {max}]` | Custom registry attribute usage violates its declared `range` |
| `M3L-W007` | Attribute `@{attr}` is declared for target `[{target}]` but used on `{subject}` | Custom registry attribute used on a field, model, or enum value that its declared `target` does not list |
| `M3L-W008` | Attribute `@{attr}` is required but used without an explicit argument on `{subject}` | Custom registry attribute declared `required: true` was used bare (no argument) |
| `M3L-W009` | Relationship notation `{notation}` in model `{model}` is written among the fields — it is read as a relationship, not a field, but `### Relations` is where it belongs | `>name`/`<name`/`<>name` (or an arrow spelling) written in the field list (§3.2.4) instead of `### Relations` (§3.2.3) — parsed either way, but flagged since the section is the documented home |
| `M3L-W010` | Field `{field}` in `{model}`: `{text}` is not read — or, on a header, Header of `{element}`: `{text}` is not read | On a header: a second description string or a quote that never closes (§4.2.1), attributes on a header whose kind takes none, or words that are none of a header's parts (§10.3.2). Text left on a field line after the field syntax (§2.5.7) has read everything it reads — most often a default written after an attribute (§2.5.8). Also an attribute argument nothing reads: a rollup argument other than `where:`, `where_raw:` and the `platform:` that follows a `where_raw:` — a misspelt `where:` would otherwise leave the rollup unfiltered — a rollup `platform:` with no `where_raw:` to name, an `@computed_raw` argument beyond its expression and one `platform:` (§10.7.5), and an `@index`/`@unique` keyword argument the directive does not take (§3.3.2), or a `name:` on the directive of an `### Indexes` item, which the item's name already names (§3.3.3); a second attribute on a directive line (§3.3.2), and a description on a `@check` line (§10.8.1) |
| `M3L-W011` | `{context}` `"{expression}"` is not a portable expression (§10.7): {constructs} | An expression in a portable context — `@computed`, a rollup's `where:`, a view's `where`, an index's `where:` (§3.3.5), a `@check` (§10.8.1) — uses something outside the subset: a function not in §10.7.4, a bracketed or quoted identifier, `\|\|`, a `::` cast, a JSON operator, or `+` next to text. Each construct is named once. `@computed_raw` and a view whose source is a SQL code block (§4.7.8) are not checked |
| `M3L-W012` | `{what}` with no platform — an implementation picks a platform expression by its platform, so this one is never chosen | A platform expression — `@computed_raw`, a rollup's `where_raw:`, a view's `- where_raw:` — written without `platform:` (§10.7.5). In a rollup the `platform:` follows the `where_raw:` it is for; one written before it names nothing |
| `M3L-W013` | Interface `{name}` declares {declaration}, which nothing holds | A model-level `@unique`, `@index`, `@relation` or `@check`, or an entry of `### Indexes`, `### Relations` or `### PrimaryKey`, on an interface. An interface has no table, and a model that inherits it takes only its fields (§3.4.3) |

### 10.6 Import Resolution

#### 10.6.1 Path Resolution

```markdown
# Relative path (from current file)
@import "./common/base.m3l"
@import "../shared/interfaces.m3l"

# Package path (from project root)
@import "common/base.m3l"
```

- Relative paths start with `./` or `../`
- Package paths are resolved from the project root. The root is the nearest directory — the one the files are read
  from (the named file's, for one file), then each directory above it — that holds a `.m3lroot` file or an
  `m3l.config.yaml`; when none does, it is the directory the files are read from. A `.m3lroot` file marks its
  directory; what it contains is not read. An implementation may also let its caller name the root directly; the
  `m3l` command does not.
- Files read from a directory *below* the root are a part of the project, not all of it: an `@import` of a file
  outside what was read is not `M3L-E033`, and a cycle is found among the files read.
- A path ending in `.m3l` also names the `.m3l.md` file of that name — the examples above import `common/base.m3l.md`

#### 10.6.2 Aliases

```markdown
@import "common/base.m3l" as base

## Product : base.BaseModel
- name: string(200)
```

Without an alias, all models from the imported file are exposed directly in the current scope.

A name qualified by an alias (`base.BaseModel`) names the declaration of that name in the file the import names —
whatever namespace that file declares. The alias belongs to the importing file: another file reads the same text as a
namespace. An alias is read before a namespace of the same text. An alias is an identifier (`[A-Za-z_][A-Za-z0-9_]*`);
one file giving one alias to two imports is `M3L-E034`, at the second.

#### 10.6.3 Circular Import Detection

Parsers must build an import graph and raise `M3L-E003` if a cycle is detected.

#### 10.6.4 Diamond Dependency

If the same file is imported through multiple paths, it is loaded only once (de-duplication).

### 10.7 Expressions

> **Status: Implemented** — the portable subset below defines what `@computed`, a rollup's `where:`, a view's `where`,
> an index's `where:` and a `@check` mean. The parser stores each expression as text; the validator reports an expression outside the subset as
> `M3L-W011`, and three of them carry one platform expression per platform — `@computed_raw`, a rollup's
> `where_raw:`, a view's `- where_raw:` (`M3L-E026`). Translating the subset is each implementation's
> ([RFC-0005](../rfcs/RFC-0005-portable-expressions.md)).

Five places in a model hold an expression:

| Context | Example |
|---|---|
| `@computed("…")` (§4.4) | `@computed("quantity * unit_price")` |
| a rollup's `where:` (§4.6) | `@rollup(Order.customer_id, count, where: "status = 'paid'")` |
| a view's `### Source` `where` (§4.7) | `- where: "status <> 'cancelled'"` |
| an index's `where:` (§3.3.5) | `@index(status, where: "status <> 'done'")` |
| `@check("…")` (§10.8.1) | `@check("ends_on >= starts_on")` |

An expression written in the **portable subset** means the same thing on every platform, and every implementation
translates it into its own syntax. One that uses anything else is **platform-specific** and says so (§10.7.5).
Default values (`= now()`, §2.5.5) are single calls to the functions listed in §10.7.4.

#### 10.7.1 Lexical Elements

- **Field references** — a field name as declared (`unit_price`). In a view, a field of one of the view's relations is
  written `Relation.field` (`Order.status`). A rollup's `where:` refers to the rolled-up model's fields; `$parent.field`
  refers to the row the rollup is computed for.
- **Literals** — numbers (`42`, `3.5`, `-1`); strings in single quotes, with a quote doubled to escape it (`'it''s'`);
  `true`, `false`, `null`.
- **Identifiers are not bracketed or quoted.** `[Name]`, `"Name"` and `` `Name` `` are platform syntax.
- Keywords and function names are matched without regard to case. This specification writes keywords in upper case
  and functions in lower case.

#### 10.7.2 Operators and Forms

| Kind | Portable form |
|---|---|
| Arithmetic | `+ - * / %` — **numbers only** |
| Comparison | `= <> != < <= > >=` |
| Logic | `AND OR NOT` |
| Null tests | `IS NULL`, `IS NOT NULL` |
| Membership / range | `IN ( … )`, `NOT IN ( … )`, `BETWEEN … AND …` |
| Pattern | `LIKE`, with `%` and `_` (case sensitivity follows the platform's collation) |
| Conditional | `CASE WHEN … THEN … [ELSE …] END` |
| Grouping | `( … )` |

String concatenation is the function `concat(…)`, not an operator: `+` joins strings on one platform and fails on
another, and `||` the reverse.

#### 10.7.3 Examples

```markdown
- full_name: string @computed("concat(first_name, ' ', last_name)")
- display_name: string @computed("coalesce(nickname, concat(first_name, ' ', last_name))")
- is_recent: boolean @computed("created_at > date_add(now(), -30, 'day')")
- tier: string @computed("CASE WHEN total_spent > 10000 THEN 'Gold' WHEN total_spent > 5000 THEN 'Silver' ELSE 'Bronze' END")
- active_orders: integer @rollup(Order.customer_id, count, where: "status IN ('pending', 'paid')")
```

```markdown
### Source
- from: Product
- where: "is_active = true AND stock_quantity > 0"
```

#### 10.7.4 Functions

A closed list. Arguments are expressions.

| Function | Meaning |
|---|---|
| `coalesce(a, b, …)` | the first argument that is not null |
| `nullif(a, b)` | null when `a = b`, otherwise `a` |
| `concat(a, b, …)` | the arguments as text, joined; a null argument contributes nothing |
| `lower(s)` · `upper(s)` · `trim(s)` | case and surrounding whitespace |
| `length(s)` | number of characters |
| `substring(s, start, count)` | `count` characters from `start` (1-based) |
| `replace(s, from, to)` | `s` with every occurrence of `from` replaced by `to` |
| `abs(x)` · `round(x, digits)` · `floor(x)` · `ceiling(x)` | numeric |
| `today()` | the current date |
| `now()` | the current date and time, with offset |
| `date_add(d, amount, unit)` | `d` moved by `amount` units; `unit` is one of `'year'`, `'month'`, `'day'`, `'hour'`, `'minute'`, `'second'` |
| `date_diff(unit, start, end)` | the number of `unit` boundaries crossed from `start` to `end` |
| `year(d)` · `month(d)` · `day(d)` | date parts |
| `generate_uuid()` | a new unique identifier (default values) |

Aggregates (`count`, `sum`, …) are not expression functions: an aggregate over related rows is a `@rollup` (§4.6).

#### 10.7.5 Platform-Specific Expressions

An expression that uses anything outside §10.7.1–10.7.4 is platform-specific. That is allowed — it is how a model
reaches a platform feature the subset does not cover — and it is declared, so that a reader and an implementation both
know the expression will not travel:

```markdown
- json_val: string @computed_raw("metadata->>'category'", platform: "postgresql")
- year_created: integer @computed_raw("YEAR(created_at)", platform: "sqlserver")
```

`platform` names: `sqlserver`, `postgresql`, `mysql`, `sqlite`. Other names are recorded, not checked. A platform
expression that names no platform is never chosen, and is reported (`M3L-W012`).

`@computed_raw` appears **once per platform** on a field, and may sit beside a portable `@computed` — an implementation
uses the expression for its platform when there is one, the portable expression otherwise, and reports a field with
neither. A second `@computed_raw` for the same platform is `M3L-E026`. The expression may also come from the fenced
block under the field, with the attribute carrying only `platform:`:

````markdown
- full_name: string @computed("concat(first_name, ' ', last_name)") @computed_raw("first_name || ' ' || last_name", platform: "postgresql")
- tier: string @computed_raw(platform: "sqlserver")
  ```
  IIF(total > 1000, 'Gold', 'Bronze')
  ```
````

In the AST, `computed.expression` is the portable expression and `computed.raw` the platform expressions
(`[{ "platform": "…", "expression": "…" }]`); either may be absent, not both.

The two filter contexts take the same declaration. A view's `### Source` takes `- where_raw:` lines, one per platform,
beside or instead of `where`; a rollup takes `where_raw:` arguments, each followed by the `platform:` it is for:

```markdown
### Source
- from: Order
- where: "Order.total > 0"
- where_raw: "Order.ordered_at > DATEADD(DAY, -30, GETDATE())" platform: sqlserver
- where_raw: "Order.ordered_at > now() - interval '30 days'" platform: postgresql

- recent: integer @rollup(Order.customer_id, count, where_raw: "ordered_at > DATEADD(DAY, -30, GETDATE())", platform: "sqlserver", where_raw: "ordered_at > now() - interval '30 days'", platform: "postgresql")
```

In the AST they are `source_def.where_raw` and `rollup.where_raw`, the same `[{ "platform", "expression" }]` shape.

#### 10.7.6 What Implementations Do

An implementation that emits a portable expression translates it into its platform's syntax — `true` becomes `1` on
SQL Server, `concat(a, b)` becomes `CONCAT(a, b)`, `date_add(d, -30, 'day')` becomes `DATEADD(DAY, -30, d)` there and
`d + INTERVAL '-30 day'` on PostgreSQL. The mapping is the implementation's; the meaning is the language's. An
implementation that cannot translate an expression reports it rather than emitting it unchanged.

### 10.8 Standard Attribute Catalog

The following catalog lists all standard `@` attributes defined by M3L. Parsers should recognize these as built-in. Any `@` attribute not in this catalog is treated as a custom/extension attribute.

#### 10.8.1 Field Constraint Attributes

| Attribute | Arguments | Target | Description |
|---|---|---|---|
| `@pk` | — | field | Primary key (alias for `@primary`) |
| `@primary` | `(order)?` | field | Primary key with optional ordering |
| `@unique` | `(field_list)?` | field, model | Unique constraint |
| `@not_null` | — | field | Required (non-nullable) |
| `@required` | — | field | Value required — cannot be null or empty (§1.3) |
| `@index` | `(field_list)?` | field, model | Database index |
| `@generated` | — | field | Auto-generated value |
| `@immutable` | — | field | Cannot be changed after creation |
| `@default` | `(value)` | field | Default value (alternative to `= value` syntax) |
| `@check` | `(expression, name: n?)` | field, model | CHECK constraint — see below |

**`@check`** states a condition every row of the model's table holds to; the database refuses a row that breaks it.

```markdown
## Period @check("ends_on >= starts_on", name: "period_order")
- starts_on: date
- ends_on: date?
- hours: decimal(5,2) @check("hours > 0") @check("hours <= 24", name: "one_day")
```

- The expression is a condition in the portable subset (§10.7) over the stored fields of the row, by name. On a field it may
  read the others too: the place says what the rule is about, not what it may read. It has no platform-specific form.
- A condition that is neither true nor false because it reads a `NULL` holds: in the example, a period with no `ends_on`.
- `name:` is the constraint's name. Without one the implementation derives it.
- On a line of its own among the fields, `- @check("ends_on >= starts_on", name: "period_order")` is the same rule as on the
  model's header, as `- @unique(…)` stands for the model (§3.3.2). It has no description; `name:` says what it is.
- An element may carry several. A rule on a field belongs to every model that inherits the field; a rule on a
  model's header, to that model alone (§3.4.3).
- The database asks the condition when a row is written and not again, so one that changes while the row does not
  (`today()`, `now()`) is no rule it can hold. An implementation refuses a condition it cannot make a constraint of, rather
  than leaving the rule out.

#### 10.8.2 Reference and Relationship Attributes

| Attribute | Arguments | Target | Description |
|---|---|---|---|
| `@reference` | `(Model)` + cascade suffix | field | Foreign key reference |
| `@fk` | `(Model.field)` | field | Foreign key (explicit target field) |
| `@on_delete` | `(action)` | field | Delete cascade action (cascade/set_null/restrict/no_action) |
| `@on_update` | `(action)` | field | Update cascade action |
| `@relation` | `(name, direction Model, from: key)` | model | Names a relationship (§3.2.5) |

#### 10.8.3 Search and Display Attributes

| Attribute | Arguments | Target | Description |
|---|---|---|---|
| `@searchable` | — | field | Full-text search target |
| `@description` | `(text)` | field | Description (alternative to the quoted description) |
| `@public` | — | model | Model visibility: public (see §2.2.4) |
| `@private` | — | model | Model visibility: private (see §2.2.4) |

#### 10.8.4 Validation Attributes

| Attribute | Arguments | Target | Description |
|---|---|---|---|
| `@min` | `(value)` | field | Minimum value |
| `@max` | `(value)` | field | Maximum value |
| `@min_length` | `(n)` | field | Minimum text length |
| `@max_length` | `(n)` | field | Maximum text length |
| `@pattern` | `(regex)` | field | The value must match the pattern |
| `@validate` | `(rule)` | field | Custom validation rule |

#### 10.8.5 Derived Field Attributes

| Attribute | Arguments | Target | Description |
|---|---|---|---|
| `@computed` | `(expression)` | field | Computed field (platform-neutral expression) |
| `@computed_raw` | `(expression, platform?)` | field | Platform-specific computed field |
| `@lookup` | `(fk_path.field)` | field | Lookup field via FK chain |
| `@rollup` | `(Model.fk, aggregate, where?)` | field | Rollup aggregation |
| `@from` | `(Model.field)` | field (view) | View field source mapping |
| `@persisted` | — | field | Materialize derived field to storage |

#### 10.8.6 Model-Level Attributes

| Attribute | Arguments | Target | Description |
|---|---|---|---|
| `@materialized` | — | view | Physically materialized view |
| `@meta` | `(key, value)` | model | Arbitrary metadata key-value |
| `@ledger` | — | model | Append-only: rows are inserted, never updated or deleted |
| `@behavior` | `(event, action)` | model | Lifecycle behavior (§4.3) |
| `@default_attribute` | `(attribute, value)` | model | Default for an attribute on every field of the model (§2.5.4) |
| `@override` | — | field | Override inherited field definition |
| `@renamed_from` | `(Name, …)` | model, stored field | Former names, oldest first (§2.2.6) — parsed into `renamed_from`, not kept in `attributes` |

> Attributes not listed here are treated as extension attributes. Parsers may choose to pass them through to the AST or emit a warning, depending on configuration.

#### 10.8.7 Custom Attribute Registry (`::attribute`)

A document may declare its own attributes beyond the standard catalog above, so a project's
conventions can be checked the same way `@min`/`@max`/`@pattern` are. A registry entry is a
heading of the form `## {name} ::attribute`, followed by an optional blockquote description and
a nested field list:

```markdown
## priority ::attribute
> Priority level for task ordering
- target: [field, model]
- type: number
- range: 1..10
- required: false
- default: 5
```

| Field | Values | Meaning |
|---|---|---|
| `target` | `field`, `model`, `value`, or a bracketed combination (e.g. `[field, model]`) | Where the attribute may be used — `value` means an enum value (§3.1.8). Defaults to `field` if omitted. |
| `type` | `string`, `number`, or `boolean` | Expected argument type. Defaults to `boolean` if omitted. |
| `range` | `{min}..{max}` or `{min}, {max}` | For `type: number` only — inclusive bounds an argument value must fall within. |
| `required` | `true`/`false` | When `true`, using `@{name}` without an explicit argument is a validator warning (M3L-W008) — see below. Does **not** mean every matching field/model must carry the attribute; a `required` attribute that is never used is not flagged. |
| `default` | any value matching `type` | The value assumed when a **non-required** attribute is present with no argument. For a `required` attribute, an explicit argument is mandatory instead — `default` is not a silent stand-in for it. |

Once declared, `@{name}(...)` can be used on any field or model header like a standard attribute
(`## Task\n- level: integer @priority(5)`, or `## Task @priority(5)` for a model-level usage), or
on an enum value when `target` includes `value`:

```markdown
## help ::attribute
> Tooltip text for an enum value
- target: [value]
- type: string

## AddressRole ::enum
- print: "Print" @help("Shown on the printed slip")
```

An enum value attribute that is never registered stays exactly as unchecked as before — §3.1.8's
open vocabulary is unaffected; registering a name here is what turns it into a checked one.

`type`, `range`, `target`, and `required` are all validated (M3L-W005/W006/W007/W008 below) for
field, model, and enum-value usages alike; `default` is parsed and carried into the AST's
`attribute_registry` but is not itself applied by
the reference validator — value substitution is left to downstream tooling.