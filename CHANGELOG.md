# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

## [0.32.0] - 2026-12-26

### Added

- **`@check` has a meaning** (§10.8.1), where it was only listed: a condition in the portable subset (§10.7) over the row's
  stored fields, that holds when it reads a `NULL`, one or several per field or model. An expression outside the subset is
  reported as `M3L-W011`, like the other expressions. `- @check(…)` on a line of its own among the fields is the same rule
  as on the model's header; it was kept in the AST as an unnamed section that nothing reads.
- **`M3L-W013`** (warning) — an interface declares an index, a unique constraint, a relationship, a `@check` or a
  `### PrimaryKey`. An interface has no table and a model that inherits it takes only its fields, so the declaration
  disappeared without a diagnostic. Declare it on each model that needs it.
- `M3L-W010` reports a second attribute on a directive line: `- @unique(a) @unique(b)` declared the first and dropped the
  second.

### Changed

- A directive line the parser keeps as a section entry (`- @meta(…)`) carries its `loc`, as the other entries do.
- `M3L-W011` is reported once per expression; it was once per line, so a second one on the same line showed up only after
  the first was fixed.

### Fixed

- **An attribute on a header reads its arguments to the parenthesis that closes them**, as one on a field line does.
  `## Period @check("NOT (a = 1 AND b = 2)", name: "x")` was cut at the first `)`: the expression lost its end, the name was
  lost, and the rest was reported as words of the header (`M3L-W010`).

## [0.31.0] - 2026-12-25

### Fixed

- **A hidden comment (`<!-- … -->`) is not read any more** (§4.2.5). Fields and models inside a comment of several lines became
  part of the model, and a one-line comment below a model's header became its description. A comment now runs from the line
  that opens with `<!--` to the line that holds `-->`, as in Markdown. **If a model you parse holds such a comment, elements
  that were only in it leave the model.** A comment that never closes hides the rest of the file and is reported (`M3L-E038`).
- **`* field: type` and `+ field: type` are fields**, like `- field: type`. They were dropped without a diagnostic. `* * *`,
  `***` and `___` are horizontal rules, like `---`; so is `- - -`.
- `m3l format` keeps the `- target: …` line below a relationship entry; it was deleted.
- `m3l format` refuses a document that holds a hidden comment, naming its lines, instead of deleting the comment.

## [0.30.0] - 2026-12-12

### Added

- `writesequence` primitive type (§10.4.1): a value the database engine assigns from the transaction that writes the row,
  ordered across transactions, with an engine-side bound below which every value belongs to a finished transaction — so a
  reader that reads on from the last value it saw gets every row once, even when an earlier transaction commits later. Meant
  for append-only rows. Takes the row version's rules (`M3L-E024`); a model has at most one and none beside a `rowversion`
  (`M3L-E037`).

## [0.29.1] - 2026-12-07

### Documentation

- A materialized view's `### Refresh` (§4.7.5) declares when its rows are brought up to date; carrying that out belongs to the
  implementation and the deployment, and an implementation that does not carry a declared strategy out is to say so. The
  specification now says where that line is, which it left unstated.

## [0.29.0] - 2026-11-28

### Added

- **A field-level `@unique` takes a `NULL` policy: `@unique(nulls: "not_distinct")`** (§3.3.4.1, §3.3.4.3). A nullable field can now
  say on its own line that a `NULL` competes for uniqueness like any value (SQL:2023 `NULLS NOT DISTINCT`), as a model-level
  `@unique(code, nulls: "not_distinct")` already could. The AST carries it as the attribute's `nulls` key — the key a model-level entry
  carries — and not in `args`. The parser accepted the same text before this release but kept it as an argument string no consumer
  read, so the constraint a generator emitted had the default policy; any other argument a field-level `@unique` is given is now
  reported (`M3L-W010`). `format` writes the policy back as written. The C# and TypeScript bindings gain the `nulls` property.

### Documentation

- The extended Lookup examples (§4.5.3) no longer show a `fallback:` key. The language never defined one — the parser keeps it as a
  user attribute like any unknown key, and no generator reads it — so the examples taught a setting that does nothing. A default for a
  Lookup whose chain finds no row would be a language addition, made through an RFC.

## [0.28.0] - 2026-11-26

### Added

- **Conditional indexes: `where:` on `@index` and `@unique`** (§3.3.5). `@unique(type, period_from, where: "source = 'SCHEDULE'")`
  declares a filtered (partial) index, in all three index forms — a model-level directive, an `### Indexes` item with a directive,
  and an item with sub-items (`- where: "…"`). The AST carries it as the entry's `where` string; the condition is a portable
  expression over the table's own stored fields, and one outside the subset is `M3L-W011`. A sub-item `where:` was carried into the
  AST before this release too, but the language gave it no meaning.

## [0.27.0] - 2026-11-22

### Fixed

- **A default written in single quotes is a string, like one in double quotes.** `- status: string(20) = 'PARSED' @not_null` used to
  keep the quotes as part of the value (`'PARSED'` came out as a bare value that still held its quotes, so a generator that
  quotes literals wrote them twice), and a single-quoted default with a space in it (`= 'two words'`) was cut at the space and
  reported as text a field line does not read (`M3L-W010`). It is now read exactly as `= "PARSED"`: the quotes are not part
  of the value, it is a literal with `defaultValueQuoted: true`, spaces are kept, and a backslash keeps the quote
  character that follows it from closing the string. The specification's grammar named `quoted` without defining it; §2.5.7
  now does. **If you worked around the old reading** by writing the default in double quotes, nothing changes for you;
  a model that relied on single quotes being kept in the value — a default that is itself a quoted SQL string — writes it in
  double quotes with the single quotes inside (`= "'x'"`) or as a backtick expression.

## [0.26.0] - 2026-11-09

### Added

- **An Agent Skill, `skills/m3l/SKILL.md`**: the loop around the CLI (edit, validate, lint, format, diff), the machine-readable
  outputs of each command, how to read a diff, and the pitfalls — in the [Agent Skills](https://agentskills.io) format.
- **`m3l diff --format json`** prints what the comparison found as a versioned JSON document instead of text:
  `{"version": 1, "differs", "summary": {"added", "removed", "modified", "renamed"}, "changes": [...]}`. Each change is
  `{"op": "added" | "removed" | "modified" | "renamed", "scope": "declaration" | "field" | "project" | "attributeRegistry", ...}`
  with `kind` and `name` for a declaration, `declaration` and `name` for a field, `from` and `to` for a rename, and for a
  `modified` entry `details`: `{"path", "change": "added" | "removed" | "changed", "before"?, "after"?}` holding the
  AST's own JSON for the value. The entries are the lines the text lists, in the same order; the exit code (0 same, 1
  differ, 2 could not compare) is unchanged, and `--format human` is the default. Within `version` 1 fields are only
  added; a change of meaning is a new version.
- **The project root can lie above the directory you read (§10.6.1).** `m3l` takes the root of a project from the nearest
  directory — the one read, then each directory above it — that holds a `.m3lroot` file or an `m3l.config.yaml`;
  without either, it is still the directory read. Reading `models/` of a project whose root is its parent now resolves
  `@import "models/billing/b.m3l"` against that parent, finds the cycle it closes, and no longer reports an import of a
  file outside `models/` as `M3L-E033`: the files read are then a part of the project, not the whole set its imports may
  name. The specification described `.m3lroot` as read; nothing read it.
- **Rust API: `ResolveOptions::base_dir`** — the absolute directory the relative `source` paths and a relative
  `project_root` are written from. With it the root, the importing file and the files read are compared as absolute
  paths, so a root *above* the files names the same files they do (compared as written, an absolute root and
  relative file paths never matched, and the imports through it passed without a word). A caller building
  `ResolveOptions` with a struct literal adds `base_dir: None`; `..ResolveOptions::default()` is unaffected.

### Changed

- **`m3l diff` compares what the AST records, and says so with its exit code.** It compared only whether a model or
  field exists and its `type`, `nullable` and `array`; a changed length, default, attribute, description, enum value,
  index, view definition or model attribute answered `No differences found.` — the output a change summary should never
  give for a change that touches data (dropping `@unique`, shortening a `string(200)`). Every declaration is now compared
  as the JSON the parser writes for it, minus where it was written (`loc`, `line`, the file `source`, the `raw` text of a
  section entry), so a column the AST gains later is compared without the tool being touched. Fields, enum values and
  named indexes are matched by name and attributes as a set: reordering them, or running `m3l format`, is not a change.
  A declaration or field that lists a name of one on the other side in `@renamed_from` is shown as one entry,
  `~ model SalesOrder → CustomerOrder (renamed)`, not as a removal plus an addition. Views, interfaces, flows and
  extension blocks are compared too, and a `~ project: …` or `~ attribute registry…` line reports a changed project or
  attribute definition.
- **Breaking — `m3l diff` exit codes follow diff(1):** `0` the two sides are the same, `1` they differ (was `0`),
  `2` the comparison could not be made, e.g. a path that does not exist (was `1`). A script that treated `diff` as a
  report and ran under `set -e` now stops on a difference; `m3l diff … || true` keeps the old behaviour.

### Fixed

- **`@iyulab/m3l` can be imported by name from an ES module, and it ships a README.** `import { parse } from '@iyulab/m3l'`
  failed (`Named export 'parse' not found … CommonJS`) while `index.d.ts` declared it: the CommonJS entry re-exports the
  native addon as a whole, which names nothing Node can see from an ES module, so only a default import and `require`
  worked. The package now has an ES module entry (`index.mjs`, selected by an `exports` map; `require` is unchanged) that
  names the five functions, and a test fails when the addon source, that file, `index.d.ts` and the README stop naming
  the same ones. The npm page was empty — the package had no README; it now documents the string-in, string-out
  contract, the result shape and the diagnostics. The publish workflow installs the freshly published version into an
  empty directory and imports it both ways.
- **A field written with more than one space (or a tab) after the `-` is read as that field.** The list marker was
  matched as `-` and exactly one space, so `-   id: identifier @pk` — valid Markdown — became a field named `  id:
  identifier @pk` with no type, and `-<tab>id: identifier` vanished from the model; `validate` reported neither. The
  marker is now `-` and one or more spaces or tabs, and the field starts at the first non-blank character.

## [0.25.0] - 2026-10-26

### Added

- **A parent can be named by its qualified name (§2.1.3).** `## Order : base.Stamped` and `## Priority ::enum : base.Level`
  inherit from the declaration in namespace `base`; a qualified name that names no declaration in that namespace is
  `M3L-E007`. A short parent name is looked up where it is written — the referring namespace first, then the referring
  file, then every file read — and, when that still leaves declarations in more than one namespace, it is `M3L-E008` at
  the referring declaration, asking for the qualified name (Rule 4). Declaring the same short name in two namespaces is
  still `M3L-E008` at the second declaration until the rest of the references resolve this way.
- **Model references resolve the same way** — `@reference(base.Asset)`, `@fk(base.Asset.id)`, a lookup hop through
  such a key, a rollup target, and a view's `from`, `join` and `@from(base.Asset.name)` name the declaration in that
  namespace, and a short name is read from the model that wrote it. 🔇 A qualified `@reference` used to be cut at its
  first dot, so a lookup through it stopped without a word; now a field the target lacks is `M3L-E022`, and the
  checks of the target's key (`M3L-E001`, `M3L-E002`, `M3L-E010`) see the right model.
- **Base models and extend targets too** — `## AssetProfile ::aspect(core.Asset)` and `## core.Asset ::extend` name the
  model in namespace `core` (a base in no such namespace is `M3L-E017`, an extend target `M3L-E011`); a short one is read
  from the declaration that writes it.
- **Import aliases (§10.6.2).** `@import "inventory/models.m3l" as inventory` is read: `inventory.Product` written in
  that file names the `Product` declared in the imported file, whatever its namespace — as a parent, a base model, an
  extend target, a `@reference`, a lookup hop, a rollup target or a view's `from`/`join`/`@from`. An alias belongs to the
  file that declares it and is read before a namespace of the same text. The specification described aliases as
  implemented; the line was not recognised as an import at all. One file giving one alias to two imports is the new
  `M3L-E034`.
- **The AST carries the imports** — `imports`: for each `@import`, the importing `file`, `line`, `path` as written, its
  `alias`, and the `target` file read that the path names (none when it names no file of the set). The key is left out
  when nothing is imported. The C# (`M3lAst.Imports`) and TypeScript (`imports?`) types have it.

- **`M3L-E035` — a key's target names no model.** `@reference(Nowhere)` and `@fk(Nowhere.id)` passed without a word —
  a view source naming no model was `M3L-E004`, a parent `M3L-E007`, an extend target `M3L-E011`, but a key's target
  was read only when a lookup or rollup went through it. Now it is an error at the field's line (once, where a field
  copied from a parent or an extend block was written). A target that fits more than one declaration is `M3L-E008`;
  one with a scheme (`external://…`, §5.2) is not judged. The bundled `03-types-showcase` sample referenced an enum
  name as a model; it now references a model.
- **The AST carries what each name resolves to (§2.1.3).** Every model, interface, view, flow and enum has a
  `qualifiedName` (`namespace.Name`, or the name alone in the default namespace), and beside every name a declaration
  writes is the `qualifiedName` of the declaration it names: `inheritsQualifiedNames`, `base.qualifiedName`, a key's
  `referenceQualifiedName`, a field's `typeQualifiedName`, `rollup.targetQualifiedName`, a view's
  `source_def.fromQualifiedName` and each join's `qualifiedName`. A name is resolved where it is written — a field a
  model inherits or an extend block adds keeps the resolution of the file that wrote it — and one that resolves to none
  or to more than one has none. 🔇 Every expected AST gains these keys. The validator now reads them for a rollup target
  and a lookup hop, so a lookup a model inherits is checked through the model it names where it was written (it was
  read from the inheriting model's namespace, which could land on another model of that name). The C# and TypeScript
  types carry the new keys.
- **Left joins in a view source (§4.7.1).** `- left_join: Customer on Order.customer_id = Customer.id` keeps every row
  of what came before and leaves the joined relation's columns null where nothing matches; `- join:` is now stated to
  be an inner join, which is what it always produced. Each join in the AST carries `kind` (`"inner"` or `"left"`).
  🔇 Every expected AST with a join gains `"kind": "inner"`; a consumer reading an older AST without the key reads it
  as `inner`. A field that projects a column of a left-joined relation must be nullable — declared without `?` it is the
  new error `M3L-E036`. `m3l format` writes the directive back as it was written. The C# and TypeScript types carry
  `kind`.

### Changed

- **The same short name in two namespaces is two declarations (§2.1.3 Rule 1).** `## Product` in namespace `inventory`
  and `## Product` in namespace `sales` no longer draw `M3L-E008` at the second declaration — each namespace is its own
  scope. A reference that cannot tell them apart is `M3L-E008` where it is written: a parent, base or extend target (as
  before), and now a `@reference`/`@fk`, a lookup hop, a rollup target or a view's `from`/`join`/`@from` — at the
  referring declaration, once per name. A view source that fits two declarations is that `M3L-E008`, not `M3L-E004`.
  🔇 An AST can now hold two models of one `name` — a consumer that keys models by `name` alone sees the second replace
  the first; key by `namespace` and `name`. `m3l diff` does: a short name declared in two namespaces is shown
  qualified (`- sales.Product.name`), any other as before.

### Fixed

- **`m3l format` deleted every `@import` line.** The formatter writes the document back from the AST, which did not hold
  the imports, so a formatted file lost them and named declarations it no longer read. It now writes them, alias and
  all, after the header.

## [0.24.0] - 2026-10-18

### Added

- **`M3L-E033` — an `@import` that names no file of the set read together.** An import of a file that was not loaded
  was silent: a mistyped or forgotten path showed up, if at all, as an unrelated "undefined" error where a name from
  that file was used. When the files handed in are the whole set — a project or directory read by the CLI, the
  multi-file entry points of the bindings — such an import is now an error at its line. A file read on its own does not
  follow its imports and is not judged. 🔇 A project whose imports name files it does not read stops at `M3L-E033`.
  New in the Rust API: `ResolveOptions::complete_file_set` (off by default — set by the CLI and the multi-file entry
  points).
- **The parse conformance suite covers the resolver's diagnostics** — `M3L-E003`, `E005`, `E007`, `E011`–`E021` — in six
  new inputs (`spec/conformance/inputs/`), three of them multi-file directories. `M3L-E008` is not among them.

- **The validate conformance suite covers seventeen more diagnostics** — `M3L-E004`, `E006`, `E009`, `E023`–`E026`,
  `W001`–`W003`, `W005`–`W009`, `W011`, `W012` — in six new inputs (`spec/conformance/validate/`), so an implementation
  other than this parser can check them.

### Fixed

- **The same short name in two namespaces is reported once, as `M3L-E008`.** It was reported twice — `M3L-E005`
  ("duplicate name") and `M3L-E008` — though §2.1.3 gives each namespace its own names, so it is not a duplicate. 🔇
  `M3L-E005` is now for a name declared twice in one namespace; the second declaration of a name already declared in
  another namespace is `M3L-E008` alone, and its message says the short name must be unique across namespaces (the
  resolver does not yet resolve qualified references — §2.1.3 Rule 4 now notes the status). The namespaces in the
  message are listed in a fixed order. The parse conformance suite covers the case.
- **`@pk` and `@default` are standard attributes, as §10.8.1 lists them.** The parser's catalog missed both, so their
  AST nodes carried no `isStandard` while every other standard attribute's did. 🔇 They now carry `isStandard: true` — a
  consumer that told standard attributes apart by that key sees two more; one that reads attributes by name sees no change.

- **An object field's items nest at any depth, as their indentation says (§4.9).** Below the first level the parser
  attached every item to the top object field, so `- shipping: object` / `  - address: object` / `    - street: string`
  put `street` beside `address` instead of inside it — the specification's own "acceptable (3 levels)" example (§4.9.4)
  read as a different shape, and `M3L-W002` (nesting deeper than 3 levels, strict) could not fire. 🔇 A model with an
  object inside an object now carries the inner object's fields in its `fields`; an extended-format item below a nested
  object sub-field applies to that sub-field.
- **A duplicate field is reported once, as `M3L-E006`.** The resolver reported it as `M3L-E005` — the code §10.5.1
  gives a name declared twice in the namespace (two models, a view named like a model) — and `m3l validate` then
  reported the same field a second time as `M3L-E006`. 🔇 `m3l parse` now reports `M3L-E006` where it reported
  `M3L-E005` for a field, and `m3l validate` reports it once.
- **A circular import is reported wherever the files are read from and however the imports are written (§10.6).** The
  cycle check compared each `@import` path with the files' paths as text, so it found a cycle only when the files were
  read from the directory the imports are written from and each import spelled out the file name: `m3l validate models/`
  run from the project's parent, or the specification's own spelling `@import "./base.m3l"` for `base.m3l.md`, reported
  nothing. Imports are now resolved to files first — relative paths from the importing file's directory, package paths
  from the project root (the directory `m3l` reads, or a named file's directory) — and `.m3l` names a `.m3l.md` file.
  🔇 A project that has a cycle now gets `M3L-E003`, at the `@import` line that closes it (it was always line 1).
  `ResolveOptions` has a new `project_root`; without one, package paths resolve from the directory the source paths are
  relative to. `ParsedFile.imports` holds `ImportDecl { path, line }` instead of the bare path.
- **`m3l format` keeps an extend block's parent list.** `## Asset ::extend : Base` is an error (`M3L-E014`), but the
  formatter wrote the header back without `: Base`, fixing the error silently.

### Changed

- **The specification's standard attribute catalog (§10.8) lists every attribute the parser treats as standard.** Ten
  were recognized but not listed: `@required` and `@check` (§10.8.1), `@relation` (§10.8.2), `@description` (§10.8.3),
  `@min_length`, `@max_length` and `@pattern` (§10.8.4), `@ledger`, `@behavior` and `@default_attribute` (§10.8.6). A test
  now reads the table and the parser's catalog and fails when one has an attribute the other does not.
- **`m3l format` refuses a source that holds text the AST does not carry** — text no syntax read (`M3L-W010`), an ignored
  or refused `# Prefix:` header (`M3L-E019`), an `::extend` argument (`M3L-E021`). The formatter writes the document back
  from the AST, so it deleted that text, and with it what the diagnostic points at. It now exits with an error that lists
  the diagnostics, and formats once they are fixed.

## [0.23.0] - 2026-10-16

### Added

- **`@renamed_from(Name, …)` — a model's or a stored field's former names** (§2.2.6, §2.3.5; RFC-0006). Two versions
  of a model that differ by one name read the same as a removal plus an unrelated addition; the declaration states the
  identity, so an implementation that changes storage can rename instead of dropping and re-creating. Several names are
  a history, oldest first. The parser lifts the names into their own key — `renamed_from` on model and field nodes,
  absent when not declared — and does not repeat the attribute in `attributes`. `m3l format` writes it back from that
  key. The C# and TypeScript AST types carry `RenamedFrom` / `renamed_from`. A field in the extended format declares it
  as an item (`- renamed_from: level, tier`) and it arrives in the same key.
- **The declaration is checked — five new errors** (§10.5.1): `M3L-E028` a former name that is a current name (a
  model's against the models, views and interfaces of its namespace; a field's against the model's fields, inherited
  and `::extend`-added ones included) · `M3L-E029` two models of a namespace, or two fields of a model, claiming the
  same former name · `M3L-E030` a history naming one name twice or the element's own name · `M3L-E031` a declaration
  where nothing is stored (a view or flow and their fields, a derived field without `@persisted`, an enum value) ·
  `M3L-E032` an argument that is empty, qualified or not an identifier, or a declaration naming none. A declaration on an
  inherited field is reported once, where it is written. On an `::extend` header it stays `M3L-W010` (the header takes
  no attributes).

### Fixed

- **An extended-format `type:` with parameters or generics is read like the same type on a field line** (§2.3.2).
  `- type: string(100)` arrived as the type name `string(100)` with no parameters — `M3L-E009` «Undefined type» — and
  `map<string,integer>` kept its generics inside the name. The item is now read by the field line's type reader:
  `type: "string"`, `params: [100]`, `genericParams`, and `?`/`[]` as there.
- **An extended-format item's value arrives as the attribute's arguments** (§2.3.2). A value was kept whole as one
  argument, so `- check: "len > 0", name: "nonempty"` carried a single string where `@check("len > 0", name:
  "nonempty")` carries two arguments; it is now read by the inline argument reader, quoting recorded as there.
- **An extended-format `- unique: false` no longer declares a unique constraint** (§2.3.2). A boolean item arrived as
  the attribute with that boolean as its argument — `@unique(false)`, `@index(false)` — and a consumer that tests for
  the attribute by name read it as present; `m3l format` wrote it back that way. For an attribute that is written bare
  (§10.8) `true` is now the bare attribute (`@unique`, no arguments) and `false` is no attribute. Other attributes keep
  the boolean as their argument (`- default: false`).
- **An extended-format derived field is a derived field** (§2.3.2, §4.4.2, §4.5.3). `- computed: "…"`, `- lookup: …`
  and `- rollup: …` items added the attribute but left the field `kind: "stored"` with no `computed`/`lookup`/`rollup`
  definition — and `m3l format`, which writes the line form, turned it into a derived field on the next parse. The item
  now makes the field what the attribute makes it on a field line. `- formula: "…"` (§4.4.2, beside `- computed: true`)
  is read as the `@computed` expression; it no longer arrives as an attribute of its own. A new conformance test,
  `extended-field-format`, writes ten fields both ways and expects the same AST for each.

## [0.22.0] - 2026-10-15

### Changed

- **A reference without a delete action refuses the delete — the specification no longer infers one** (§3.2.1.1, §8.4,
  §9.1.5). The «automatic decision» (a required key cascades, a nullable one is set to null) is gone: a reference that
  declares no symbol and no `on_delete` removes nothing — deleting the referenced record is refused while it is
  referenced, the SQL default (`NO ACTION`). `cascade` and `set_null` change other rows' data, so they are declared
  (`on_delete: cascade`, `@reference(X)?`), never inferred. The parser never computed the old default, so its output
  does not change; an implementation that followed the old text should stop inferring. The examples in those sections
  no longer use the deprecated attribute forms (`@cascade`, `@no_action`, …) or the `name?:` nullable spelling.
- **Relationship entries arrive in one parsed form** (§3.2.4). A `@relation(...)` directive used to arrive as
  `type: "directive"` with its arguments as written, and a reverse entry naming its key inside the target
  (`- target: Comment.post_id`) kept `Comment.post_id` as its target. Both now carry `direction`/`name`/`target`/`from`
  like every other entry — `target: Comment`, `from: post_id`. A consumer that read `args` or split the target itself
  reads the keys instead.

### Fixed

- **`M3L-E010` checks every relationship entry against the keys it supplements** (§3.2.6 «a parser error»). It caught
  one case — a `from:` key without `@reference` — and passed an entry naming a key the model does not have, a target
  other than the one the key references, and any reverse entry. All four are now reported; a conformance case
  (`validate/relation-entries`) pins them.

## [0.21.0] - 2026-10-15

### Added

- **An enum value may carry a display label** — `- open(Opened): "Waiting for someone to pick it up"`, the `name(Label)`
  form fields and models use (§3.1.1). It reaches the AST as `EnumValue.label`, omitted when a value has none, so a
  value without one serializes exactly as before. The label was already read on a standalone value and then dropped;
  on an inline value (`- values:` and without it) the labelled form was not recognized at all and **the value was lost
  from the enum**. The formatter writes it back, and two parents that give one value different labels collide
  (`M3L-E020`), as any other difference does. The C# and TypeScript bindings gain `Label`/`label` (TypeScript also
  gains the `attributes` the AST already carried).
- **`M3L-E027` — a lookup chain that loops back to itself** (§4.5.4). A lookup may end on another lookup field and the
  chain is followed; when following it arrives back at the field it started from, that field is defined in terms of
  itself and no view can compute it. The specification required an error and nothing reported one. Each loop is
  reported once, naming it; a path that only revisits a model (`parent_id.parent_id.name`) is not a loop. The
  specification now says outright that lookups may chain.
- **An `::aspect` or `::subtype` header takes a model's attributes** (`## Profile ::aspect(Asset) @table("…")`) — each
  declares an ordinary model that also names a base. They were reported as unread (`M3L-W010`) and dropped.

### Conformance

- **Validation diagnostics are part of the conformance suite.** `spec/conformance/validate.json` lists inputs with the
  diagnostics `m3l validate` must report for each — code, line and severity — beside the parse fixtures, which carry
  only what resolution reports. A validator diagnostic was pinned by the core's own tests alone, which a binding or
  another implementation cannot run. Starts with `M3L-E001`, `M3L-E002`, `M3L-E022`, `M3L-E027` and strict
  `M3L-W004`.

### Specification

- §3.1.6 and §3.1.8 called an enum value's quoted text its "label"; with labels in the language they say
  "description", and the inheritance table says a value collides when two declarations differ in any part.

- §3.3.4.3 said the default `NULL` handling of a multi-column `@unique` — a `NULL` in any column takes the row out
  of the constraint — "matches SQL Server's native `UNIQUE` semantics". It is the other way round: that default is
  the SQL standard's `NULLS DISTINCT` and PostgreSQL's native behaviour, while SQL Server's `UNIQUE` counts a `NULL`
  as a value and refuses a second such row. The sentence now says so. The same section's closing paragraph already
  mapped `nulls: "not_distinct"` to a plain `UNIQUE` on SQL Server, which the old sentence contradicted. No change
  to the language or the parser.

## [0.20.0] - 2026-10-11

### Specification — portable expressions (RFC-0005, text)

- §10.7 is rewritten as **Expressions**: the portable subset `@computed`, a rollup's `where:` and a view's `where` are
  written in — literals (`true`/`false`/`null`), field references, numeric operators, comparisons, `AND`/`OR`/`NOT`,
  `IS NULL`, `IN`, `BETWEEN`, `LIKE`, `CASE`, and a closed list of functions (`concat`, `coalesce`, `date_add`,
  `date_diff`, …). String concatenation is `concat(…)`, not `+`. Anything else is platform-specific and declared with
  `@computed_raw`. The section said both that `@computed` is platform-neutral and that M3L defines no expression
  language; it now says what neutral is.
- Examples throughout the specification that used SQL Server syntax in a neutral context (`DATEDIFF`, `GETDATE`,
  `ISNULL`, bracketed identifiers, `+` between strings, `= 1` for a boolean) are rewritten in the subset; the samples and
  the conformance input that did the same follow.
- Expressions are still stored as text; translating the subset is each implementation's.

### Changed — AST

- 🔴 **An `@index`/`@unique` directive's keyword arguments leave `args`.** `args` is the column list, and
  `name: "…"` and `fulltext: …` stayed in it — so the specification's own `@index(customer_id, order_date,
  name: "customer_orders")` reached a consumer reading `args` as columns with a third column named
  `name: "customer_orders"`. Each keyword now has its own field on the index entry — `name`, `fulltext` (boolean),
  `nulls` (as before) — and a keyword the directive does not take is reported (`M3L-W010`) rather than kept as a
  column. A labelled `### Indexes` item keeps its label as `name`; a `name:` argument there is reported, with a hint
  that the item name already names the index. §3.3.3 now says so: an `### Indexes` item's name is the index's name,
  in both the `fields:` form and the `- name: @index(…)` form. A consumer
  that read a keyword out of `args` reads the field instead.

- 🔴 **`computed` holds the portable expression and the platform expressions apart.** `computed.expression` is the
  `@computed` expression, now optional; `computed.platform` is gone, and each `@computed_raw` becomes an entry of
  `computed.raw` (`[{ "platform", "expression" }]`). A field may carry one `@computed_raw` per platform beside a portable
  `@computed`: before, a second `@computed_raw` was dropped and a `@computed_raw` replaced the `@computed`. A field with
  only `@computed` serialises exactly as before. Bindings: C# `ComputedDef.Expression` is `string?` and `Raw` is a
  `List<PlatformExpression>`; TypeScript `ComputedDef.expression?` and `raw?: PlatformExpression[]`.
- `@computed_raw(platform: "…")` with the expression in the fenced block under the field is read as a platform expression;
  before, the `platform:` text was taken for the expression.

### Added

- **`where_raw`** — a platform filter beside or instead of the portable `where`: a view's `### Source` takes
  `- where_raw: "…" platform: name` lines, a rollup takes `where_raw:` arguments each followed by its `platform:`. AST:
  `source_def.where_raw` and `rollup.where_raw` (`[{ "platform", "expression" }]`, omitted when empty); bindings
  `WhereRaw` (C#) / `where_raw?` (TypeScript). The formatter writes the view lines back.
- **`M3L-E026`** (error) — a platform declared twice for one expression: two `@computed_raw` on a field, two
  `where_raw:` in a rollup, or two `- where_raw:` lines in a view.
- **`M3L-W012`** (warning) — a platform expression that names no platform: a `@computed_raw`, a rollup `where_raw:` or a
  view `- where_raw:` without `platform:`. An implementation picks a platform expression by its platform, so one with
  none is never chosen; before, it was kept without a word. In a rollup the `platform:` follows the `where_raw:` it is
  for — one written before it leaves that `where_raw:` unnamed, and the warning says where it goes.
- **`M3L-W010` reaches the arguments of `@rollup` and `@computed_raw` that nothing reads.** Each was dropped without a
  word; each is now reported as text the field does not read, with the attribute's own rule as the hint:
  - a rollup argument other than `where:`, `where_raw:` and `platform:` — a misspelt `where:` (`wher: "…"`) left the
    rollup aggregating every row;
  - a rollup `platform:` that names no `where_raw:` — written before every `where_raw:`, or a second one after a
    `where_raw:` that already named its platform, including where the `where_raw:` it was meant for took a later
    `platform:` instead (`platform: a, where_raw: x, platform: b`);
  - an `@computed_raw` argument beyond its expression and one `platform:` — a second `platform:` (the first still
    stands; a second platform is a second attribute), or an argument the attribute has no place for.
- **Attributes on a view header** — `## ViewName ::view @internal` (§4.7.1; grammar `ViewAttrs`). They reach the AST as
  the view's `attributes`, like a model header's. Before, the header accepted `@materialized` only and anything else
  written there was dropped without a diagnostic, so a tool asked to treat an attribute on a view never saw it.
  `@materialized` is still reported as the `materialized` flag and is not repeated among the attributes. The formatter
  writes the attributes back.

### Fixed

- **`M3L-E005` covers views and flows.** A view or a flow declared under a name already taken — a view named like a
  model, two views of one name, a flow named like either — passed without a diagnostic; only models, enums and
  interfaces were checked. All five kinds share one namespace of names, and the second declaration is now the error it
  is for the others. A file that relied on the gap reports `M3L-E005` and needs one of the two renamed.
- **`M3L-W011`** (warning) — an expression in a portable context (`@computed`, a rollup's `where:`, a view's `where`) uses
  something outside the subset, and the warning names it: a function not in the list, a bracketed or quoted identifier,
  `||`, a `::` cast, a JSON operator, or `+` next to text (a string literal or a text field). A warning, not an error —
  the model still builds, and an expression meant for one platform says so with `@computed_raw`. `@computed_raw` and a
  view whose source is a SQL code block are not checked; a field an interface declares is reported once.
- The samples and conformance inputs that used `+` between strings or SQL Server's `FORMAT` in a portable context are
  rewritten (`concat(…)`, `@computed_raw`).
- **A description string on an element header is that element's description, on every kind.** Only an enum header kept
  it. On a model header it became part of the model's name (`## Product "A sellable item"` named the model
  `Product "A sellable item"`) or, after a parent, part of the parent's name (`M3L-E007` naming a parent never
  written); on a view, interface, flow or other `::kind` header it was dropped. A blockquote below the header continues
  it, as for an enum. Specification §4.2.1 now states the header form.
- **A header comment (` # …`, §4.2.3) is no longer read as part of a plain model's definition.** It was only stripped
  after `::kind`; on `## Product : Base # note` it became the parent's name, and on `## Note # text` the model's.
- On a `::kind` header, quoted text inside an attribute's arguments (`@table("…")`) is no longer taken for the
  description — and on a view header it is no longer removed from the attribute.
- **`M3L-W010` reports a header's second description string or a quote that never closes**, as it does on a field
  line. Both used to stay in the definition and became part of the element's name (`## Product "A" "B"` named the
  model `Product  "B"`); they are now kept out of it and named instead.
- **`M3L-W010` reports attributes on a header whose kind takes none.** Only a model and a `::view` header read
  attributes; on an enum, interface, flow, `::attribute`, `::aspect` or `::subtype` header they were dropped without a
  word (`## Status ::enum @deprecated` parsed as if the attribute had not been written). They are now named, as
  written, and still not read.
- **`M3L-W010` reports words a header has no place for, and they no longer become a model's name.** On a `::kind`
  header, a word that is neither a parent nor an attribute (`## Status ::enum oops`) was dropped silently. On a model
  header, a word after the name made the whole line the name, attributes included: `## Product oops @audited` declared
  a model named `Product oops @audited` with no attributes. The name is now the leading identifier (and label), the
  attributes are read, and the words are named. A model whose header carried such words is renamed by this change.

## [0.19.0] - 2026-10-04

### Added
- **`M3L-E025`** — a view's `@from(Relation.field)` names a relation that is not the view's `from`
  or a `join`, or a field that relation does not have. Views with a SQL code block source are not
  checked.

### Fixed
- **A view's `join` naming an undefined model passed validation.** `M3L-E004` is documented for
  `from` and `join` alike but checked `from` only.
- **A view's `### Source` directives written unquoted kept only their first word.** The spelling
  the specification uses (§4.7.1–4.7.4) — `join: Order on Order.customer_id = Customer.id`,
  `order_by: name asc`, `group_by: [Customer.id, Customer.name]` — reached the AST as a join with an
  empty `on`, an `order_by` without its direction and an empty `group_by`. Each directive's value is
  now everything after its colon, up to an end-of-line comment. The quoted spelling `m3l format`
  writes (`join: "Order on …"`) is read as before. The `multi-file` conformance fixture recorded the
  truncated values as correct and is corrected.

## [0.18.0] - 2026-10-04

### Added
- **`rowversion` — a row version the database engine maintains** (specification §10.4.1). The
  value changes on every write to the row, which makes it the model's optimistic-concurrency
  token: an update can be made conditional on the row still being at the version the client read.
  Its storage is a consumer mapping — an engine with a row-version column type uses it, one without
  maps the field to the mechanism it has.
- **`M3L-E023`** — a model declares more than one `rowversion` field, counting inherited ones.
- **`M3L-E024`** — a `rowversion` field is nullable, an array or given a default, or carries `@pk`,
  `@primary`, `@unique`, `@reference` or `@fk`. The engine sets the value on every write, so none
  of these can hold.

## [0.17.0] - 2026-09-28

### Changed
- **`M3L.Native` targets .NET 10** (was .NET 8). .NET 8 reaches end of support on 2026-11-10;
  .NET 10 is the current long-term-support release. An application on .NET 8 or 9 stays on
  `M3L.Native` 0.16.x until it moves to .NET 10.
- **`@iyulab/m3l-napi` is built with napi-rs 3** (was 2). The exported functions, their arguments
  and their JSON output are unchanged — the same inputs produce byte-identical results.

### Fixed
- **An empty options string is no options.** `validate` and `validateMulti` in every binding
  (Node, WASM, C ABI, .NET) refused `""` with a JSON parse error, while `lint` already read an empty
  config as the defaults. Empty or blank options now mean `{}` in all three; malformed JSON is still
  refused.
- **The CLI names a file it cannot read as UTF-8, and says what to do.** The directory scan reads
  every `.md` file, so one non-UTF-8 README stopped the run with `stream did not contain valid
  UTF-8`. The error now names the file and, for a scanned one, says to list the model files under
  `sources` in `m3l.config.yaml`; a file named directly is to be saved as UTF-8.
- **`parse -o` into a directory that does not exist** says so, instead of the operating system's
  `The system cannot find the path specified. (os error 3)`.

## [0.16.0] - 2026-09-28

### Added
- **`M3L-W010` — text a field line does not read is reported.** A field line reads
  `name: type = default @attributes "description"` in that order (specification §2.5.7, which
  now states it as a grammar). `- amount: decimal(12,2) @not_null = 0 "Amount"` used to parse
  with the default *and* the description gone and validate clean; the parser stopped at the
  first token it did not expect and dropped the rest of the line. The dropped text is now a
  warning naming the field, its model and the text. The AST is unchanged — move the default next
  to the type to have it read.

### Changed
- **The CLI reads `m3l.config.yaml` with `yaml_serde`** instead of `serde_yaml`, which is archived
  upstream and no longer receives fixes. `yaml_serde` is its maintained continuation; the accepted
  configuration syntax is unchanged.
- **The npm packages declare `node >= 22`** (`@iyulab/m3l` said `>= 18`, `@iyulab/m3l-napi` said
  nothing). Node 18 and 20 are past end of life.

### Fixed
- **The CLI warns about a key `m3l.config.yaml` does not define.** A misspelt `source:` was dropped
  without a word: `sources` stayed unset, the directory scan it falls back to picked up every file,
  and the result looked like the setting had worked. The key is still ignored, but `parse` and
  `validate` now print `Warning: …: unknown key 'source' is ignored (did you mean 'sources'?)` to
  stderr. The known keys are `name`, `version` and `sources`.
- **An invalid `m3l.config.yaml` is reported with its path** — `Invalid project configuration
  <path>: <parser message>`; the parser's message says where in the file, not which file. The
  configuration is now read once per command; it used to be read a second time for the project
  name, and that read discarded any error.
- **The `M3L.Native` NuGet package carries the README and the project URL**, so its nuget.org page
  shows the usage documentation instead of an empty readme tab.
- **The specification renders section 4.8 again, and its table of contents points at real
  headings.** An example in 4.7.8 nested a `sql` block inside a `markdown` block with fences of
  the same length, so the inner closing fence ended the outer block and the stray fence that
  followed turned the 4.8 heading into code. Four contents entries named headings that had been
  renamed or removed, and six appendix sections were missing from the list.

## [0.15.0] - 2026-09-24

### Added
- **`M3L-E022`** — a Lookup path segment that is not a field of the model reached at that point
  (§4.5.4 "Path resolution"). `@lookup(order_id.nothing_id.name)` used to validate clean: the check
  stopped at the first segment it could not find and said nothing, so the mistake surfaced only in
  whatever consumed the AST. Every segment is checked, the last one included; a field reaches a
  model by declaration, inheritance or as another derived field. A path through a model the
  document does not define is not checked past that model.

### Changed
- **`m3l parse` prints the same text for the same input, on every run and every platform.**
  - Keys of the maps in the AST — `sections.metadata`, custom sections and `extensions` — came out
    in a different order on each run, because they were hash maps. They are now sorted by key.
    **Rust API:** those three fields are `BTreeMap` instead of `HashMap` (`Sections::metadata`,
    `Sections::custom`, `M3lAst::extensions`); code that only reads them through `get`, `iter` or
    indexing is unaffected. The JSON shape is unchanged.
  - A file's `source` path and every `loc.file` used the platform separator, so the same files
    parsed on Windows and on Linux produced different ASTs. The CLI now records paths with `/`
    everywhere.

### Fixed
- **`m3l format` kept every label.** A label written as `Name(Label)` — on a model, enum,
  interface, view or `::extend` header, or on a field — was dropped from the output, so formatting
  a file deleted its display names and left one that still parsed.
- **`m3l format` kept field-line constructs it used to drop:** the `!`/`?`/`!!` symbol after an
  attribute (`@reference(Customer)?` came back as a plain reference, i.e. the default referential
  action), framework attributes (`` `[MaxLength(70)]` ``) and generic type arguments
  (`map<string, integer>` came back as `map`).
- **`m3l format` kept a model's sections.** `### Indexes`, `### Relations`, `### Behaviors`,
  `### Metadata` and every other named section (`### PrimaryKey`, `### Validations`, custom ones)
  were dropped along with their sub-items, and so were directive lines such as
  `- @index(customer_id)`. They are now written back — sections in a fixed order (indexes,
  relations, behaviors, the other sections in source order, metadata), so formatting twice gives
  the same text.
- **`m3l format` kept views, fenced `@computed` expressions and attribute definitions.** A view's
  `### Source` (directives or a SQL block), `@materialized` and `### Refresh` were dropped; so was
  a multi-line `@computed` expression written as a fenced block under its field, and every
  `## name ::attribute` definition — which turned each use of that attribute into an unregistered
  one.
- **The conformance suite is checked.** `spec/conformance/expected/` was compared with nothing, so
  it had drifted: files stamped with parser `0.5.0` lacked fields added since (`namespace`,
  `flows`, `argsQuoted`, `defaultValueQuoted`, `direction`), and three recorded an expression cut
  short at its closing quote (`'image/%`), a bug fixed long ago that the fixture still called
  correct. Every file is regenerated from the current parser, `spec.json` lists the nine inputs it
  was missing, and a test now compares `m3l parse` output with each expected file on every run.
- `m3l format` is now checked to be lossless: parsing its output gives back the same AST as the
  input, source positions aside, for every shared conformance input.

## [0.14.0] - 2026-09-23

### Added
- **Enum inheritance is resolved** (§3.1.6). `## Child ::enum : Parent` now produces an enum
  whose `values` hold the union — inherited values first, in parent-declaration order with
  grandparents ahead of their children, then the enum's own. A consumer reads the complete list
  off `values` and never walks `inherits` to assemble it, the same way a model's `fields` already
  arrive resolved. `inherits` itself is unchanged, and so is the AST shape: no field was added.
- **`M3L-E021`** — a `::extend` header with a parenthesised argument. An extend block names its
  target with the declaration name, so the argument has nowhere to go and was discarded in
  silence. That silence misled rather than merely losing something: `## Other ::extend(Base)` was
  read as extending `Other`, and the resulting `M3L-E011` named a target the author never wrote.
  Empty parentheses are reported too — they merge correctly, which is exactly why the mistake
  surfaced only once a name was put inside them.
- **`M3L-E020`** — a value name that appears twice once inheritance is resolved. That covers a
  name declared twice in one block (previously unreported), a name declared by both a parent and
  the enum itself, and a name two parents declare with *different* labels. Two parents declaring
  it identically is the diamond case and is not an error.

### Fixed
- **`m3l format` no longer drops an enum's parent list.** The enum header was written without it
  while a model's has always carried one. That cost nothing while inheritance was inert; with it
  resolved, a single `m3l format` would have deleted every inherited member and left a file that
  still parses.
- **`m3l analyze` draws a model's base.** `::aspect(Base)` / `::subtype(Base)` was recorded and
  never drawn. It is its own edge kind rather than folded into inheritance: a model that names a
  base shares that base's key, and calling it inheritance would say the fields were copied down.
- **`m3l analyze` draws an enum's inheritance edge.** Enums were already nodes; only the edge was
  missing, so a child appeared as a standalone enum with fewer members than it has.
- **`M3L-E002` checks every FK hop of a Lookup path**, not only the first (§4.5.4: "Each FK field
  in the Lookup path must have a `@reference`"). In `@lookup(order_id.customer_id.name)` the second
  key, `customer_id`, lives on the model `order_id` references; it was never looked at, so a chain
  whose later key was a plain column validated clean and failed in whatever consumed it. A report
  for a later hop names the model the key was looked up on. A hop that cannot be resolved — an
  unknown field, or a reference to a model outside the document — ends the check without a report,
  as the first hop always did.
- An enum declaring a parent used to parse, resolve and validate while quietly holding only its
  own block's values. Nothing reported it: the declaration was syntactically fine, every consumer
  succeeded, and the missing members surfaced only as values an application could not represent.

### Notes for consumers
- A consumer that read `values` as "the values this block declares" now sees the inherited ones
  too. Nothing that previously appeared has gone away.
- A document with a multi-hop Lookup whose later key has no `@reference` or `@fk` now fails
  validation with `M3L-E002` where it used to pass.
- Consumers that reproduce the source document rather than its meaning — the formatter is the one
  in this repository — are unaffected: flattening honours the same `inline_inherited` switch that
  already governs model fields, so a round-trip still writes `: Parent` and the enum's own values
  and does not grow on each pass.

## [0.13.0] - 2026-09-20

### Added
- **`# Prefix:` file header** — declares the owner of everything a file declares; stamped on
  models, enums, interfaces, views and extend blocks as `prefix`. The keyword is matched
  case-insensitively; a value that does not match `[a-z][a-z0-9]*`, a second header in the
  same file, or a header declared after the file's first declaration is reported as
  `M3L-E019` rather than silently dropped.
- **`## Target ::extend`** — adds fields to a model declared elsewhere. The resolver merges them
  after inherited and own fields; each carries `origin`, and the target carries `extended_by`.
  New diagnostics `M3L-E011`–`M3L-E015`. Extension is not inherited: a model that inherits an
  extended model does not receive that model's extension fields.
- **`## Name ::aspect(Base)` / `::subtype(Base)`** — ordinary models that name a base (`base`).
  New diagnostics `M3L-E016`–`M3L-E018`.
- `ResolveOptions.merge_extends` (default on; the formatter turns it off).
- C# binding: `FieldNode.Origin`, `ModelNode.Prefix` / `Base` / `ExtendedBy`, `EnumNode.Prefix`.
- TypeScript binding: `FieldOrigin`, `ModelBase`, `ExtendedBy` types; `FieldNode.origin`,
  `ModelNode.prefix` / `base` / `extended_by`, `EnumNode.prefix`.

### Changed
- `extend`, `aspect` and `subtype` are no longer generic kinds: they used to land in the
  untyped `extensions` map. A document using those words as custom kinds changes meaning.
- A generic `::kind` header now keeps its parent list (`inherits`) instead of dropping it.

### Fixed
- `m3l format` no longer needs to drop what it cannot express for these constructs — the owner
  header, extend blocks and base kinds survive a round-trip. The owner-header scan itself was
  incomplete: a file that declared only interfaces or only views lost its `# Prefix:` header on
  format, since the scan chained models, extend blocks and enums but not those two kinds.

## [0.12.0] - 2026-09-19

### Added
- **`byte`, `short` and `double` in the type catalog** (RFC-0003). The catalog already states
  integer widths (`integer` 32-bit, `long` 64-bit) but the ladder started at 32 bits, and there was no
  way at all to say "64-bit floating point". The integer ladder is now `byte` (8-bit, **unsigned**,
  0–255) → `short` (16) → `integer` (32) → `long` (64), and the floating-point ladder `float` (32) →
  `double` (64). A model that used any of the three names was reported as `M3L-E009` (undefined
  type) and no longer is; the AST those models produce is unchanged. `byte` is a number — a byte
  array is still `binary`.

### Changed
- **`float` is now specified as 32-bit** (IEEE 754 binary32). Its width was previously unstated, so
  a consumer could read it either way. This narrows the meaning rather than the syntax — parser
  output is unchanged — but a model that meant a 64-bit value should now say `double`.

### Fixed
- **The npm packages exported fewer functions than the native addon they ship.** Both the addon
  loader and the wrapper package listed the exported names by hand, and the lists fell behind:
  `lint` was never reachable from npm at all, and `validateMulti` shipped inside the binary in
  0.11.0 with no way to call it. Both files now re-export the addon wholesale, so the binary's
  export table is the contract. Other channels were unaffected — the C ABI and the .NET binding
  bind to the exported symbols directly.

## [0.11.0] - 2026-09-18

### Added
- **A multi-file model can now be validated as one resolve unit** — `validate_multi_to_json` in the
  core API, `m3l_validate_multi` over the C ABI, `validateMulti` in the Node and WASM bindings, and
  `ValidateMulti` / `ValidateMultiTyped` / `ValidateMultiToResult` in the .NET binding. This is the
  validation counterpart of the existing multi-file parse entry point, and it exists for the same
  reason: a construct that spans files — an inherited model, an interface reference, a custom
  `::attribute` registered in one file and used in another — is only resolvable when the whole set
  is one unit, so validating file by file reports what is missing from each file rather than what
  is missing from the model. Each diagnostic already carries its own `file`, so a caller does not
  have to attribute them by position.

### Fixed
- **The npm packages carried a stale native dependency.** `@iyulab/m3l` pinned `@iyulab/m3l-napi`,
  and that package pinned its four platform binaries, to an older version than the release they
  shipped alongside — so installing the newest npm package still ran a previous release's parser,
  with no sign that anything was wrong. Those pins now follow the release version. The other
  channels were never affected: crates.io builds from the workspace manifest and the NuGet package
  takes its version from `VERSION` directly.

### Changed
- **Release workflows now verify that every manifest matches `VERSION` before anything is
  published**, so a drifted tree fails instead of shipping manifests that point at the previous
  release's artifacts.
- **A failed publish no longer passes silently.** Publishing to npm and crates.io skips only a
  version that is already on the registry, and fails the workflow on anything else — including a
  registry lookup that does not answer, which previously could be mistaken for "not published yet".

## [0.10.1] - 2026-09-17

### Fixed
- **A non-indented blockquote placed after a field was attached to that field instead of the
  model, and appended to its inline description.** §4.2.6 reserves the field for an indented
  blockquote (2+ spaces) and keeps a non-indented one model-level; when both an inline
  `"description"` and a blockquote belong to the same field, the blockquote replaces it rather than
  being joined to it. A non-indented blockquote anywhere in a model's body now becomes part of the
  model description, so the field keeps its own inline description unchanged. Consumers that used
  the field description as a display label no longer see the note merged into it.

## [0.10.0] - 2026-09-13

### Added
- **A custom `::attribute` registry entry (§10.8.7) may now declare `target: [value]`, making it
  usable on an enum value** (`- active: "Active" @help("...")`, §3.1.8). Registering a name this
  way is what turns it into a checked one — `type`, `range`, `target`, and `required` are now
  validated on enum-value usages exactly as they already are for fields and models (M3L-W005
  through M3L-W008). An enum value attribute that is never registered is unaffected: M3L still
  assigns it no meaning, unchanged from before.

### Fixed
- **An attribute usage on an enum value was never checked against the registry, even when the
  name was registered.** A typo'd argument, a wrong type, or a `target`-mismatched usage on an
  enum value produced no diagnostic at all — field and model usages of the same registered
  attribute were already checked; enum values were the one place the check never ran.

## [0.9.0] - 2026-09-13

### Added
- **`@unique(..., nulls: "not_distinct")` declares SQL:2023 `UNIQUE NULLS NOT DISTINCT` semantics
  for a multi-column uniqueness constraint.** By default a `NULL` in any column of a composite
  `@unique` excludes that row from uniqueness enforcement (SQL Server's own native behavior for
  nullable columns) — correct for "a value here is unique, `NULL` means not set", but wrong for a
  fallback/override table where `NULL` means "applies to the whole remaining range" and must
  itself compete for uniqueness. The trailing `nulls: "..."` kwarg follows the same shape
  `@rollup`'s `where:` already uses (§4.6.5) — declaring intent, not a target-specific expression.
  Omitting it keeps the current default (`"distinct"`); this is additive, not a behavior change.
  Both the directive (`- @unique(...)`) and labeled (`idx_x: @unique(...)`) forms of the
  `### Indexes` section carry it. See specification §3.3.4.3.

## [0.8.0] - 2026-09-09

### Added
- **A relationship written as `name: >Target` is parsed too.** The notation may follow a key that
  names the entry, and that spelling reached the AST as `raw` alone — direction present in the text
  and absent from the parsed form. It now fills `direction`, `name` (the key) and `target` (the
  token after the arrow), which ends at the first space so trailing prose does not ride along
  inside it. The key must look like a name and the value must begin with the notation; a line
  failing either is still a field, because reading one as a relationship would remove it from the
  field list silently.

- **Relationship notation is parsed rather than passed on as text.** §3.2.2 and §3.2.4 define
  `>name`, `<name`, `<>name` and the arrow spellings, with an optional cardinality after a colon.
  Until now the parser kept the whole line — direction, colon and cardinality included — so every
  consumer that wanted any part of it had to parse that string again, and one of them did. Each
  entry of `sections.relations` now carries `direction`, plus `name` (short spellings) or `target`
  (arrow spellings), plus `cardinality` when a colon supplied one. `raw` is unchanged and still
  holds the source line, so nothing that reads it has to change at once. What follows the colon is
  carried through as written — the specification does not close that set, and policing it here
  would make the parser refuse a value the language later allows.

### Fixed
- **`M3L-E010` no longer fires for relationships that do not own the key.** Only a "to"
  relationship puts the foreign key on the model that declares it, so only there can the key be
  checked against that model's own fields. The check decided this by looking for a `>` anywhere in
  the source line, which is true of two things that are not an outgoing relationship: the
  many-to-many spelling `<>`, and any description containing the character. Both reported a
  missing `@reference` against a model that never held the key. The check now reads the parsed
  `direction`. An entry the notation cannot classify carries no direction and is left
  undiagnosed — a direction that is unknown cannot establish ownership either.

- **The notation no longer becomes a field when it is written among a model's fields.** The line
  arrived as a field whose *name* was the entire source line, with no type and classified as
  stored — usable neither as a relationship nor as a field. It is now read as a relationship
  wherever it appears, and reported as `M3L-W009` because `### Relations` is where §3.2.3 places
  it. A warning rather than an error: the meaning is unambiguous, and refusing the document would
  buy nothing. Only a line that begins with the notation is affected; the check keys on those
  leading characters alone, so ordinary field lines are untouched.

## [0.7.2] - 2026-09-06

### Fixed
- **An unquoted attribute argument containing a colon is no longer rewritten.** The tokenizer
  treated any such argument as a `key: value` pair and rebuilt it as `"{key}: {value}"`, so a URI
  scheme lost its separator — §5.2's own example, `@reference(external://taxonomy.Category)`,
  reached the AST as `external: //taxonomy.Category`, and a clock time like `23:59:59` came out as
  `23: 59:59`. The value now arrives spelled the way the document spelled it. Reading a
  `key: value` shape out of an argument belongs to whichever attribute defines one, and the only
  attribute that does — `@computed_raw`'s `platform:` — already reads the raw spelling through a
  pattern that tolerates any spacing or quoting, so it is unaffected. Quoting the argument was a
  workaround; it is no longer needed, and both spellings now yield the same value.
- **Unwrapping a quoted value no longer eats quote characters that belong to it.** Five places
  stripped the wrapping delimiters by character *set*, so the trim kept going once the outer
  delimiter was gone: `@computed_raw("metadata->>'category'", platform: "postgresql")` reached the
  AST as `metadata->>'category` — a SQL expression missing its closing quote — and the same
  happened to `@computed` expressions, metadata strings, nested values, and extended-format
  descriptions ending in `'` or `"`. Exactly one matched pair is removed now; a quote character at
  either end that has no partner is part of the value.

## [0.7.1] - 2026-09-03

### Fixed
- **`@rollup`'s documented `where:` clause (§4.6.5, Conditional Rollup) is now actually captured.**
  The generic attribute-argument tokenizer already strips a string argument's enclosing quotes
  before `RollupDef` gets built from it, but the `where:` extractor's regex still required them —
  so `where_clause` silently stayed `None` for every rollup filter ever written, regardless of
  syntax. `m3l parse`/`validate` accepted the documented syntax without error the whole time,
  which is what made this easy to miss downstream.

## [0.7.0] - 2026-08-31

### Changed
- **`@visibility(level)` removed from the standard attribute catalog.** §10.8.3, §2.2.4, and
  §2.5.4's example gave it three mutually contradictory definitions (target, value domain, and
  spelling all disagreed) and no real `.m3l.md` document in this workspace ever used it —
  `@public`/`@private` (model-level, already documented in §2.2.4) are the only visibility
  attributes M3L defines. `@visibility(...)` still parses as a custom/extension attribute; it
  just no longer reports `is_standard: true` in the AST. §10.8.3 now also lists `@public`/
  `@private` directly, closing a separate gap where the catalog omitted them entirely.

- **`FieldAttribute.argsQuoted` and `FieldNode.defaultValueQuoted`/`defaultValueBacktick`
  (new, optional AST fields).** `AttrArgValue` is `#[serde(untagged)]`, so `@reference("Category")`
  and `@reference(Category)` previously parsed to the identical bare string — nothing in the AST
  recorded whether the source had quoted it. `argsQuoted` carries that per-argument, and the two
  `defaultValue*` flags do the same for a field's `= value`: `defaultValueQuoted` for a `"..."`
  literal, `defaultValueBacktick` for a `` `...` `` expression. All three are additive and absent
  by default (omitted from JSON when not applicable), so existing consumers are unaffected.

### Fixed
- **`m3l format` no longer mispositions or drops an array's nullable markers.** `Type?[]?` has
  two independent markers — a leading `?` for item-nullable, a trailing `?` (after `[]`) for
  array-nullable — and the formatter previously only ever emitted the leading position, so
  `string[]?` (array-nullable) came back as `string?[]` (item-nullable, a different field) and
  `string?[]` lost its marker outright on a second format pass.
- **`m3l format` now reproduces quoted attribute arguments and quoted/backtick default values
  on a second pass instead of silently dropping their delimiters.** Previously every string
  argument and every default value was re-emitted bare, so `@reference("Category")` came back
  unquoted, and a backtick-wrapped expression default (`` = `price * qty` ``) lost its backticks
  outright — which, once re-parsed as a bareword, truncated the default at the first non-word
  character (`= price`) instead of staying `price * qty`. The formatter now consults the new
  `argsQuoted`/`defaultValueQuoted`/`defaultValueBacktick` AST fields to restore each one's
  original delimiter. `m3l format`'s round-trip is now idempotent — `format(input) ==
  format(format(input))` — end to end.

### Added
- **M3L-W008** — a custom `::attribute` registry entry marked `required: true` now warns when
  it's used without an explicit argument (e.g. bare `@priority` rather than `@priority(5)`).
  Settles the semantics §10.8.7 previously left open: `required` means an explicit argument is
  mandatory at each usage, not that every matching field/model must carry the attribute —
  `default` remains the value assumed for a *non*-required attribute used bare.
- **M3L-W007** — a custom `::attribute` registry entry declares which of `field`/`model` it may
  be used on; using it in a context its `target` doesn't list is now a validator warning, the
  same way a type or range mismatch already was.
- Registry attribute usages on a **model header** (`## Name @attr`) are now validated at all —
  type (M3L-W005), range (M3L-W006), and target (M3L-W007) previously checked only field-level
  usages.
- M3L-W005 now also catches a `boolean`-typed registry attribute given a non-boolean argument;
  previously only `number`/`string` mismatches were checked.

### Documentation
- §10.8.7 documents the `::attribute` custom registry syntax (`target`/`type`/`range`/`required`/
  `default`) and how it interacts with M3L-W005/W006/W007/W008 — previously implemented and
  tested but absent from the specification. §10.5.2's diagnostic catalog now lists W005–W008.

## [0.6.1] - 2026-08-01

### Documentation
- **Specification status markers now state their own scope** (§1.6, new). Every
  `Status:` blockquote reports how much of a section the reference parser and validator
  cover — and nothing else. Code generation and value-level enforcement are outside all
  of them, so a construct can be `Implemented` here and consumed by nothing. §4.7 says
  so on its own line, having been read as a promise that views are generated.
- **§10.4.2 says what each `Expands To` bound is sized against.** For `email`, `url`,
  `money`, and `percentage` it bounds the value as written, so the bound may be adopted
  on its own. `phone` cannot: E.164 is a normalization, and `string(20)` fits `+` plus
  15 digits — not the same number written with separators, a spelled-out prefix, or an
  extension. The section now carries a status blockquote (the parser expands neither
  column) and tabulates which combinations of the two columns stand up.

## [0.6.0] - 2026-07-19

### Added
- **Enum value attributes** — individual enum values may carry `@name` / `@name(args)`
  attributes, matching what fields have always supported (`- legacy: "이관" @system`).
  M3L assigns them no meaning; consumers interpret. Exposed as `EnumValue.attributes`
  in the AST (omitted when absent) and `EnumValue.Attributes` in the C# bindings.
  Specification §3.1.8.
- `ResolveOptions` / `resolve_with()` — `inline_inherited: false` returns an AST that
  mirrors the source document instead of its semantic closure. Used by the formatter.

### Fixed
- Attributes written **after** a label are no longer dropped. `parse_type_and_attrs`
  scanned for attributes only ahead of the description, but `name: "label" @attr` is
  the canonical enum value shape — and reads naturally for fields too.
- Formatter no longer deletes enum value `type`, stored `value`, and attributes, nor
  whole inline enums, on `m3l format`.
- Formatter no longer duplicates inherited fields on every re-format (it emitted the
  `: Parent` header *and* the inlined parent fields). Resolves the long-standing
  Known Issue below; `format_preserves_ast` now runs unignored.
- Multi-line descriptions are emitted as blockquote continuation lines instead of a
  trailing `#` comment, which put a raw newline mid-line and orphaned every line
  after the first.
- Inline enum values no longer lose their label to leftover attribute text
  (`"이관" @system` was stored verbatim as the value).
- `update-version.ps1` now updates intra-workspace Cargo dependency specs. Patch
  bumps inside a minor never tripped them, so the first minor bump broke the build.

### Removed
- `compare-ast.mjs` — referenced `parser/typescript/` and `parser/csharp/` paths that
  no longer exist, and was called from no script or workflow.

### Known Issues
- `format_idempotent` remains ignored: the AST does not retain source spelling for
  attribute argument expressions (`@computed('/users/' + username)`), the
  nullable-array marker (`string?[]`), or default value quoting, so the formatter
  cannot reproduce them. Needs a decision on how much raw text the AST should keep.
- Changelog entries for 0.5.2–0.5.6 were never written; this file jumps 0.5.1 → 0.6.0.

## [0.5.1] - 2026-03-03

### Added
- `@pattern`, `@min_length`, `@max_length` Standard Attributes for string validation
- Lint API exposed through FFI bindings (C ABI, WASM, NAPI) — `lint()` function
- Strongly-typed C# AST models (`M3lAstModels.cs`) with `ParseToAst()`, `ParseMultiToAst()`, `ValidateToResult()`
- 27 TypeScript AST interfaces in `index.d.ts` for full type safety
- 8 new conformance test fixtures (empty file, deep nesting, duplicate fields, etc.) — 14→22
- `m3l.config.yaml` schema documented in specification §5.3
- Implementation status markers on all spec sections (Implemented/Partial/Planned)
- Format idempotency and AST preservation tests (`#[ignore]` pending formatter bug)

### Fixed
- `PARSER_VERSION` constant now auto-syncs with `Cargo.toml` via `env!("CARGO_PKG_VERSION")`

### Known Issues
- Formatter duplicates inherited fields on re-format

## [0.5.0] - 2026-02-27

### Added
- CLI support for `.m3l`, `.m3l.md`, and `.md` file extensions
- Design Principles section in README
- Publish workflows for crates.io, npm, and NuGet (CI)

### Fixed
- Non-namespace H1 lines no longer emit Namespace token
- CI: drop musl target, use macos-latest, add fail-fast:false
- CI: skip already-published crates in publish-crates workflow

## [0.4.0] - 2026-02-15

### Added
- **Rust single-source parser** (`m3l-core`, 4,500+ LOC) replacing legacy TS/C# parsers
- **CLI tool** — `m3l parse`, `m3l validate`, `m3l lint`, `m3l format`, `m3l diff`, `m3l analyze`
- **Lint framework** (`m3l-lint`) with configurable rules
- **5 binding targets**: C ABI cdylib, WASM, Node.js NAPI, C# P/Invoke, TypeScript wrapper
- All 14 diagnostics implemented (E001–E010, W001–W004)
- Shared conformance test suite (`spec/conformance/`, 14 fixtures)
- Multi-file parsing with `@import` and `m3l.config.yaml`

### Removed
- Legacy TypeScript parser (`parser/typescript/`)
- Legacy C# parser (`parser/csharp/`)

## [0.3.0] - 2026-01-20

### Added
- E009 undefined type validation
- E010 relations `@reference` validation
- W003 deprecated syntax warning
- Cross-parser conformance audit (TypeScript/C#)

## [0.2.0] - 2025-12-15

### Added
- Backtick expressions and fenced code blocks
- View SQL blocks
- Field blockquote descriptions
- Attribute registry with `::attribute` type indicator
- Framework attributes with structured parsing

## [0.1.0] - 2025-11-01

### Added
- Initial TypeScript parser (`@iyulab/m3l`)
- Initial C# parser (`M3LParser`)
- Basic lexer/parser/resolver pipeline

[Unreleased]: https://github.com/iyulab/m3l/compare/v0.7.2...HEAD
[0.7.2]: https://github.com/iyulab/m3l/compare/v0.7.1...v0.7.2
[0.7.1]: https://github.com/iyulab/m3l/compare/v0.7.0...v0.7.1
[0.7.0]: https://github.com/iyulab/m3l/compare/v0.6.1...v0.7.0
[0.6.1]: https://github.com/iyulab/m3l/compare/v0.6.0...v0.6.1
[0.6.0]: https://github.com/iyulab/m3l/compare/v0.5.1...v0.6.0
[0.5.1]: https://github.com/iyulab/m3l/compare/v0.5.0...v0.5.1
[0.5.0]: https://github.com/iyulab/m3l/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/iyulab/m3l/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/iyulab/m3l/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/iyulab/m3l/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/iyulab/m3l/releases/tag/v0.1.0
