use regex::Regex;
use std::sync::LazyLock;

use crate::catalogs::KIND_SECTIONS;
use crate::types::*;

// --- Regex patterns ---

static RE_H1: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^# (.+)$").unwrap());
static RE_H2: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^## (.+)$").unwrap());
static RE_H3: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^### (.+)$").unwrap());
// A thematic break: three or more of one of `-`, `*`, `_`, with nothing but blanks between them. Asked before the list
// item, because `* * *` would read as one.
static RE_HR: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:-(?:[ \t]*-){2,}|\*(?:[ \t]*\*){2,}|_(?:[ \t]*_){2,})$").unwrap()
});
static RE_BLOCKQUOTE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(\s*)> (.+)$").unwrap());
// A list marker is `-`, `*` or `+` and then one or more spaces or tabs (Markdown allows `-   field`); what follows
// starts at the first non-blank character, so the field name never carries the marker's padding.
static RE_LIST_ITEM: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(\s*)([-*+])[ \t]+(\S.*)$").unwrap());
static RE_BLANK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*$").unwrap());

// H2 sub-patterns
static RE_TYPE_INDICATOR: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(@?[\w][\w.]*(?:\([^)]*\))?)\s*::(\w+)(?:\(([^)]*)\))?(.*)$").unwrap()
});
static RE_MODEL_DEF: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^([\w][\w.]*(?:\([^)]*\))?)\s*(?::\s*(.+?))?(\s+@.+)?$").unwrap()
});

// Field line patterns
static RE_FIELD_NAME: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^([\w]+)(?:\(([^)]*)\))?\s*(?::\s*(.+))?$").unwrap());
static RE_TYPE_PART: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^([\w][\w.]*)(?:<([^>]+)>)?(?:\(([^)]*)\))?(\?)?(\[\])?(\?)?").unwrap()
});
static RE_FRAMEWORK_ATTR: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"`\[([^\]]+)\]`").unwrap());
// Binding reference: # EntityName.ColumnName[!]  (PascalCase.PascalCase 패턴)
// Optional trailing quoted description is captured (group 4) and preserved in content for
// downstream parse_type_and_attrs to handle. Must be checked BEFORE RE_INLINE_COMMENT.
static RE_BINDING: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"\s+#\s+([A-Z][A-Za-z0-9]*)\.([A-Z][A-Za-z0-9]*)(!)?(\s+"[^"]*")?\s*$"#).unwrap()
});
static RE_INLINE_COMMENT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+#\s+(.+)$").unwrap());

/// A header that opens with a name (and label) followed by text the model pattern does not take —
/// `## Product oops`. The name is that leading identifier; the rest is read for attributes and named.
static RE_LEADING_NAME: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^([\w][\w.]*(?:\([^)]*\))?)\s+(\S.*)$").unwrap());
static RE_NAME_LABEL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^([\w][\w.]*)\(([^)]*)\)$").unwrap());
static RE_NAMESPACE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^Namespace:\s*(.+)$").unwrap());
// Lenient on purpose, the same way `::aspect`/`::subtype` are lenient about a missing
// base argument: the keyword is matched case-insensitively and the value is captured
// as written, valid or not. A malformed value, a second header, or a header after the
// file's first declaration is diagnosed by the resolver (`M3L-E019`) rather than being
// silently dropped here.
static RE_PREFIX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?i:prefix):\s*(.*?)\s*$").unwrap());
static RE_IMPORT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"^@import\s+["'](.+?)["'](?:\s+as\s+([A-Za-z_][A-Za-z0-9_]*))?\s*$"#).unwrap()
});
static RE_ENUM_VALUE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"^([\w]+)(?:\(([^)]*)\))?\s+"((?:[^"\\]|\\.)*)"$"#).unwrap());
static RE_NESTED_KV: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^([\w]+)(?:\(([^)]*)\))?\s*:\s*(.+)$").unwrap());
static RE_H2_INHERIT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"^:\s*(.+?)(?:\s+@|\s*"|\s*$)"#).unwrap());
static RE_MODEL_ATTR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"@([\w]+)").unwrap());

/// Tokenize M3L markdown content into a sequence of tokens.
pub fn lex(content: &str, _file: &str) -> Vec<Token> {
    let lines: Vec<&str> = content.split('\n').collect();
    let mut tokens: Vec<Token> = Vec::new();
    let total = lines.len();
    let mut i = 0;

    while i < total {
        let raw_line = lines[i];
        // Strip trailing \r for CRLF
        let raw = raw_line.strip_suffix('\r').unwrap_or(raw_line);
        let line_num = i + 1;

        // Fenced code block detection
        let trimmed_for_fence = raw.trim_start();
        if let Some(after_fence) = trimmed_for_fence.strip_prefix("```") {
            let lang_hint = {
                let hint = after_fence.trim();
                if hint.is_empty() {
                    None
                } else {
                    Some(hint.to_string())
                }
            };
            let fence_indent = raw.len() - raw.trim_start().len();
            let mut code_lines: Vec<&str> = Vec::new();
            i += 1;
            while i < total {
                let next_raw = lines[i].strip_suffix('\r').unwrap_or(lines[i]);
                if next_raw.trim_start().starts_with("```") {
                    break;
                }
                code_lines.push(next_raw);
                i += 1;
            }
            // i now points at closing fence line

            let code_content = code_lines
                .iter()
                .map(|l| {
                    if l.len() > fence_indent {
                        &l[fence_indent..]
                    } else {
                        l.trim_start()
                    }
                })
                .collect::<Vec<_>>()
                .join("\n");
            let code_content = code_content.trim().to_string();

            // Attach to previous field or section token
            for j in (0..tokens.len()).rev() {
                let tt = &tokens[j].token_type;
                if *tt == TokenType::Field || *tt == TokenType::Section {
                    tokens[j].data.code_block = Some(CodeBlock {
                        language: lang_hint.clone(),
                        content: code_content.clone(),
                    });
                    break;
                }
                if *tt != TokenType::Blank && *tt != TokenType::Comment {
                    break;
                }
            }

            i += 1;
            continue;
        }

        // Hidden comment (§4.2.5) — an HTML block of its own in Markdown: from the line that opens with `<!--` to the
        // line that holds `-->`, whatever the lines between look like. The rest of the closing line belongs to it.
        if trimmed_for_fence.starts_with("<!--") {
            let mut last = i;
            // From the third character, so that `<!-->` closes itself, as it does in Markdown.
            let mut closed = trimmed_for_fence[2..].contains("-->");
            while !closed && last + 1 < total {
                last += 1;
                closed = lines[last].contains("-->");
            }
            tokens.push(Token {
                token_type: if closed {
                    TokenType::Comment
                } else {
                    TokenType::UnclosedComment
                },
                raw: raw.to_string(),
                line: line_num,
                indent: 0,
                data: TokenData::default(),
            });
            i = last + 1;
            continue;
        }

        // Blank line
        if RE_BLANK.is_match(raw) {
            tokens.push(Token {
                token_type: TokenType::Blank,
                raw: raw.to_string(),
                line: line_num,
                indent: 0,
                data: TokenData::default(),
            });
            i += 1;
            continue;
        }

        // Horizontal rule
        if RE_HR.is_match(raw.trim()) {
            tokens.push(Token {
                token_type: TokenType::HorizontalRule,
                raw: raw.to_string(),
                line: line_num,
                indent: 0,
                data: TokenData::default(),
            });
            i += 1;
            continue;
        }

        // H3 — Section header
        if let Some(caps) = RE_H3.captures(raw) {
            let h3_name = caps[1].trim().to_string();
            let data = TokenData {
                kind_section: KIND_SECTIONS.contains(h3_name.as_str()),
                name: Some(h3_name),
                ..Default::default()
            };
            tokens.push(Token {
                token_type: TokenType::Section,
                raw: raw.to_string(),
                line: line_num,
                indent: 0,
                data,
            });
            i += 1;
            continue;
        }

        // H2 — Model/Enum/Interface/View
        if let Some(caps) = RE_H2.captures(raw) {
            let h2_content = caps[1].trim();
            tokens.push(tokenize_h2(h2_content, raw, line_num));
            i += 1;
            continue;
        }

        // H1 — Namespace or Prefix directive (`# Namespace: ...` / `# Prefix: ...`)
        // Any other H1 line (e.g. `# My Data Model`) is treated as a document
        // title and silently ignored — M3L preserves Markdown heading semantics
        // (Design Principle §3, §5).
        if let Some(caps) = RE_H1.captures(raw) {
            let h1_content = caps[1].trim();
            if let Some(data) = parse_namespace(h1_content) {
                tokens.push(Token {
                    token_type: TokenType::Namespace,
                    raw: raw.to_string(),
                    line: line_num,
                    indent: 0,
                    data,
                });
            } else if let Some(caps) = RE_PREFIX.captures(h1_content) {
                tokens.push(Token {
                    token_type: TokenType::Prefix,
                    raw: raw.to_string(),
                    line: line_num,
                    indent: 0,
                    data: TokenData {
                        name: Some(caps[1].to_string()),
                        is_directive: true,
                        ..TokenData::default()
                    },
                });
            }
            i += 1;
            continue;
        }

        // Blockquote
        if let Some(caps) = RE_BLOCKQUOTE.captures(raw) {
            let bq_indent = caps[1].len();
            let bq_text = caps[2].trim().to_string();

            if bq_indent >= 2 {
                // Indented blockquote — attach to previous field token
                for j in (0..tokens.len()).rev() {
                    let tt = &tokens[j].token_type;
                    if *tt == TokenType::Field {
                        let existing = tokens[j].data.blockquote_desc.take();
                        tokens[j].data.blockquote_desc = Some(match existing {
                            Some(prev) => format!("{}\n{}", prev, bq_text),
                            None => bq_text.clone(),
                        });
                        break;
                    }
                    if !matches!(
                        *tt,
                        TokenType::Blank | TokenType::Comment | TokenType::Blockquote
                    ) {
                        break;
                    }
                }
                i += 1;
                continue;
            }

            // Model-level blockquote
            let data = TokenData {
                name: Some(bq_text),
                ..Default::default()
            };
            tokens.push(Token {
                token_type: TokenType::Blockquote,
                raw: raw.to_string(),
                line: line_num,
                indent: 0,
                data,
            });
            i += 1;
            continue;
        }

        // List item
        if let Some(caps) = RE_LIST_ITEM.captures(raw) {
            let indent = caps[1].len();
            let item_content = &caps[3];
            // One marker from here on: what reads or keeps the item's line sees `-`, whichever was written.
            let raw = format!("{}-{}", &caps[1], &raw[indent + caps[2].len()..]);

            if indent >= 2 {
                tokens.push(Token {
                    token_type: TokenType::NestedItem,
                    raw,
                    line: line_num,
                    indent,
                    data: parse_nested_item(item_content),
                });
            } else {
                tokens.push(Token {
                    token_type: TokenType::Field,
                    raw,
                    line: line_num,
                    indent: 0,
                    data: parse_field_line(item_content),
                });
            }
            i += 1;
            continue;
        }

        // @import directive
        let trimmed = raw.trim();
        if let Some(caps) = RE_IMPORT.captures(trimmed) {
            let data = TokenData {
                is_import: true,
                import_path: Some(caps[1].to_string()),
                import_alias: caps.get(2).map(|m| m.as_str().to_string()),
                name: Some(trimmed.to_string()),
                ..Default::default()
            };
            tokens.push(Token {
                token_type: TokenType::Text,
                raw: raw.to_string(),
                line: line_num,
                indent: 0,
                data,
            });
            i += 1;
            continue;
        }

        // Plain text
        let data = TokenData {
            name: Some(trimmed.to_string()),
            ..Default::default()
        };
        tokens.push(Token {
            token_type: TokenType::Text,
            raw: raw.to_string(),
            line: line_num,
            indent: 0,
            data,
        });
        i += 1;
    }

    tokens
}

/// Where an attribute stands in a header line: `@name`, or `@name(args)` up to the parenthesis that closes it.
struct AttributeSpan<'a> {
    start: usize,
    end: usize,
    name: &'a str,
    args: &'a str,
}

/// The attributes written in `text`, in order. The arguments run to the parenthesis that balances the opening one,
/// quoted text aside — an expression holds parentheses of its own (`@check("(a + b) > 0")`), as on a field line.
fn attribute_spans(text: &str) -> Vec<AttributeSpan<'_>> {
    let mut spans = Vec::new();
    let mut pos = 0;
    while let Some(caps) = RE_MODEL_ATTR.captures_at(text, pos) {
        let (whole, name) = (caps.get(0).unwrap(), caps.get(1).unwrap());
        let mut end = whole.end();
        let mut args = "";
        if text.as_bytes().get(end) == Some(&b'(') {
            if let Ok(close) = usize::try_from(find_balanced_paren(text, end)) {
                args = &text[end + 1..close];
                end = close + 1;
            }
        }
        spans.push(AttributeSpan {
            start: whole.start(),
            end,
            name: name.as_str(),
            args,
        });
        pos = end;
    }
    spans
}

/// What a directive line (`- @unique(a, b) …`) holds after its first attribute: the attributes that follow it, as
/// written, and the quoted description. A comment is neither.
pub(crate) fn after_first_attribute(line: &str) -> (Vec<String>, Option<String>) {
    let mut more = Vec::new();
    let mut spans = attribute_spans(line).into_iter();
    let Some(first) = spans.next() else {
        return (more, None);
    };
    let is_gap = |c: char| c.is_whitespace() || c == '`';
    let mut end = first.end;
    for span in spans {
        // An attribute name inside the description or a comment is text.
        if !line[end..span.start].chars().all(is_gap) {
            break;
        }
        more.push(line[span.start..span.end].to_string());
        end = span.end;
    }
    let rest = line[end..].trim_start_matches(is_gap);
    let description = rest.strip_prefix('"').map(|r| {
        r.find('"')
            .map_or(rest, |close| &rest[..close + 2])
            .to_string()
    });
    (more, description)
}

/// `text` without the backticks around an attribute (`` `@ledger` `` → `@ledger`). Authors write them so the
/// attribute renders as code in Markdown; they carry no meaning, so both forms parse identically.
fn without_attribute_backticks(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    let mut pos = 0;
    for span in attribute_spans(text) {
        let wrapped = text[pos..span.start].ends_with('`') && text[span.end..].starts_with('`');
        if wrapped {
            result.push_str(&text[pos..span.start - 1]);
            result.push_str(&text[span.start..span.end]);
            pos = span.end + 1;
        }
    }
    result.push_str(&text[pos..]);
    result
}

/// The attributes written on a header line (`@name` or `@name(args)`), in order.
fn header_attributes(text: &str) -> Vec<RawAttribute> {
    attribute_spans(text)
        .into_iter()
        .map(|span| {
            let (args, args_quoted) = if span.args.is_empty() {
                (Vec::new(), Vec::new())
            } else {
                parse_attr_args_string_with_origin(span.args)
                    .into_iter()
                    .unzip()
            };
            RawAttribute {
                name: span.name.to_string(),
                args,
                args_quoted,
                cascade: None,
            }
        })
        .collect()
}

/// Splits an element header into its definition and its description string (§4.2.1), dropping its
/// header comment (§4.2.3): `## Product : Base "A sellable item" @audited # note` → definition
/// `Product : Base  @audited`, description `A sellable item`.
///
/// Only text outside parentheses counts — a quoted argument (`@table("orders")`) or a label is
/// part of the definition. The first quoted string is the description; any further one, and a quote
/// that never closes, is unread text. A ` # ` outside quotes starts the comment, which runs to the
/// end of the line. Without this, all of them leaked into whatever the definition patterns matched
/// last — a model's name or its parent's.
fn split_header(content: &str) -> HeaderParts {
    let chars: Vec<char> = content.chars().collect();
    let mut parts = HeaderParts {
        definition: String::with_capacity(content.len()),
        description: None,
        unread: None,
    };
    let mut unread: Vec<String> = Vec::new();
    let mut depth = 0usize;
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '"' {
            // Find the closing quote, honouring backslash escapes.
            let mut j = i + 1;
            while j < chars.len() && chars[j] != '"' {
                j += if chars[j] == '\\' { 2 } else { 1 };
            }
            let closed = j < chars.len();
            let quoted: String = chars[i..j.min(chars.len())].iter().collect::<String>()
                + if closed { "\"" } else { "" };
            if depth > 0 {
                parts.definition.push_str(&quoted);
            } else if closed && parts.description.is_none() {
                parts.description = Some(chars[i + 1..j].iter().collect());
            } else {
                // A second description, or a quote that never closes (it runs to the end of the
                // line). Either way it is not the definition — left there, it became the name.
                unread.push(quoted.trim_end().to_string());
            }
            i = j + 1;
            continue;
        }
        if depth == 0
            && c == '#'
            && i > 0
            && chars[i - 1].is_whitespace()
            && chars.get(i + 1).is_none_or(|n| n.is_whitespace())
        {
            // The header comment runs to the end of the line and is not kept (§4.2.3).
            break;
        }
        match c {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            _ => {}
        }
        parts.definition.push(c);
        i += 1;
    }
    parts.definition = parts.definition.trim_end().to_string();
    parts.unread = (!unread.is_empty()).then(|| unread.join(" "));
    parts
}

/// What [`split_header`] takes apart.
struct HeaderParts {
    definition: String,
    description: Option<String>,
    /// Quoted text the header does not read — kept for the resolver to name (`M3L-W010`).
    unread: Option<String>,
}

#[allow(clippy::field_reassign_with_default)]
fn tokenize_h2(content: &str, raw: &str, line: usize) -> Token {
    // Normalize backtick-wrapped attributes (`` `@ledger` `` → `@ledger`) so the
    // Markdown-prettified form parses like the bare form instead of being folded
    // into the model name by the fallback branch.
    let normalized = without_attribute_backticks(content);
    // The description string and the header comment are not part of the definition; taken off
    // here, they cannot be read as a name, a parent or an attribute by any branch below.
    let HeaderParts {
        definition,
        description,
        unread,
    } = split_header(&normalized);
    let content: &str = &definition;

    // Check for type indicator: ## Name ::enum, ::interface, ::view, ::attribute
    if let Some(caps) = RE_TYPE_INDICATOR.captures(content) {
        let namepart = &caps[1];
        let type_indicator = &caps[2];
        let kind_arg = caps.get(3).map(|m| m.as_str().trim().to_string());
        let rest = caps.get(4).map(|m| m.as_str().trim()).unwrap_or("");

        let (name, label) = parse_name_label(namepart);
        let mut data = TokenData::default();
        data.name = Some(name);
        data.label = label;
        data.kind_arg = kind_arg;

        // Parse inheritance
        if let Some(inherit_caps) = RE_H2_INHERIT.captures(rest) {
            data.inherits = inherit_caps[1]
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
        }

        if type_indicator == "view" {
            // A view header takes attributes like a model header does (`## V ::view @internal`).
            // `@materialized` is the one the language reads itself and already surfaces as a flag,
            // so it is not repeated among the attributes. The description is already off the line
            // (`split_header`), so an `@word` inside it names nothing.
            let (flags, attributes): (Vec<_>, Vec<_>) = header_attributes(rest)
                .into_iter()
                .partition(|a| a.name == "materialized");
            data.materialized = Some(!flags.is_empty());
            data.attributes = attributes;
        } else if matches!(type_indicator, "aspect" | "subtype") {
            // An aspect or a subtype is an ordinary model that also names a base (RFC-0004 §3.3), so
            // its header takes a model's attributes (`## Profile ::aspect(Asset) @table("…")`).
            data.attributes = header_attributes(rest);
        } else {
            // Only a model (an aspect and a subtype included) and a view header take attributes
            // (§10.3.2). Elsewhere they were dropped without a word; they are kept as written for
            // the resolver to name.
            let written: Vec<&str> = attribute_spans(rest)
                .iter()
                .map(|a| &rest[a.start..a.end])
                .collect();
            data.unread_attributes = (!written.is_empty()).then(|| written.join(" "));
        }
        // Whatever is left once the parents and the attributes are taken has no place in the header.
        let after_parents = RE_H2_INHERIT
            .captures(rest)
            .and_then(|c| c.get(1))
            .map_or(rest, |m| &rest[m.end()..]);
        data.unread_words = unread_words(after_parents);

        data.description = description;
        data.unread = unread;

        let token_type = match type_indicator {
            "attribute" => TokenType::AttributeDef,
            "enum" => TokenType::Enum,
            "interface" => TokenType::Interface,
            "view" => TokenType::View,
            "flow" => TokenType::Flow,
            other => TokenType::Extension(other.to_string()),
        };

        return Token {
            token_type,
            raw: raw.to_string(),
            line,
            indent: 0,
            data,
        };
    }

    // Regular model: ## Name : Parent1, Parent2
    if let Some(caps) = RE_MODEL_DEF.captures(content) {
        let namepart = &caps[1];
        let inherits_str = caps.get(2).map(|m| m.as_str().trim());
        let attrs_str = caps.get(3).map(|m| m.as_str().trim());

        let (name, label) = parse_name_label(namepart);
        let inherits = match inherits_str {
            Some(s) if !s.is_empty() => s
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect(),
            _ => Vec::new(),
        };

        let mut data = TokenData::default();
        data.name = Some(name);
        data.label = label;
        data.inherits = inherits;
        data.description = description;
        data.unread = unread;

        // Parse model-level attributes
        if let Some(attrs_s) = attrs_str {
            data.attributes = header_attributes(attrs_s);
            data.unread_words = unread_words(attrs_s);
        }

        return Token {
            token_type: TokenType::Model,
            raw: raw.to_string(),
            line,
            indent: 0,
            data,
        };
    }

    // A name followed by words the model pattern does not take (`## Product oops @audited`): the name
    // is the leading identifier, attributes among the rest are read, and the other words are named.
    // Before, the whole line became the name, attributes included.
    if let Some(caps) = RE_LEADING_NAME.captures(content) {
        let (name, label) = parse_name_label(&caps[1]);
        let tail = &caps[2];
        let mut data = TokenData::default();
        data.name = Some(name);
        data.label = label;
        data.attributes = header_attributes(tail);
        data.unread_words = unread_words(tail);
        data.description = description;
        data.unread = unread;
        return Token {
            token_type: TokenType::Model,
            raw: raw.to_string(),
            line,
            indent: 0,
            data,
        };
    }

    // Fallback
    let data = TokenData {
        name: Some(content.to_string()),
        description,
        unread,
        ..Default::default()
    };
    Token {
        token_type: TokenType::Model,
        raw: raw.to_string(),
        line,
        indent: 0,
        data,
    }
}

/// The words of `text` that are not attributes, or `None` when there are none.
fn unread_words(text: &str) -> Option<String> {
    let mut words: Vec<&str> = Vec::new();
    let mut pos = 0;
    for span in attribute_spans(text) {
        words.extend(text[pos..span.start].split_whitespace());
        pos = span.end;
    }
    words.extend(text[pos..].split_whitespace());
    (!words.is_empty()).then(|| words.join(" "))
}

fn parse_name_label(s: &str) -> (String, Option<String>) {
    if let Some(caps) = RE_NAME_LABEL.captures(s) {
        (caps[1].to_string(), Some(caps[2].to_string()))
    } else {
        (s.to_string(), None)
    }
}

fn parse_namespace(content: &str) -> Option<TokenData> {
    // Recognizes only `# Namespace: ...`. The caller falls back to `# Prefix: ...`
    // when this returns `None`, and anything else is a document title, silently
    // ignored (Design Principle §3, §5).
    RE_NAMESPACE.captures(content).map(|caps| TokenData {
        name: Some(caps[1].trim().to_string()),
        is_directive: true,
        ..TokenData::default()
    })
}

fn parse_field_line(content: &str) -> TokenData {
    let mut data = TokenData::default();

    // Check for attribute-only line: @meta(...), @index(...), @relation(...)
    if content.starts_with('@') {
        data.is_directive = true;
        data.attributes = parse_attributes_balanced(content);
        return data;
    }

    let mut content = content.to_string();

    // Binding: # Entity.Column[!] — must check BEFORE inline comment (both use '#')
    // Group 4 captures an optional trailing quoted description (e.g. "설명") so we
    // preserve it in content for parse_type_and_attrs to pick up downstream.
    if let Some(caps) = RE_BINDING.captures(&content) {
        data.binding_entity = Some(caps[1].to_string());
        data.binding_column = Some(caps[2].to_string());
        data.binding_is_hard = caps.get(3).is_some();
        let preserved_tail = caps.get(4).map(|m| m.as_str()).unwrap_or("");
        let match_start = caps.get(0).unwrap().start();
        content = format!("{}{}", &content[..match_start], preserved_tail);
    }

    // Strip inline comment
    if let Some(caps) = RE_INLINE_COMMENT.captures(&content) {
        data.comment = Some(caps[1].to_string());
        content = RE_INLINE_COMMENT.replace(&content, "").to_string();
    }

    // Extract framework attributes (backtick-wrapped)
    let mut framework_attrs = Vec::new();
    for caps in RE_FRAMEWORK_ATTR.captures_iter(&content) {
        framework_attrs.push(format!("[{}]", &caps[1]));
    }
    if !framework_attrs.is_empty() {
        data.framework_attrs = framework_attrs;
        content = RE_FRAMEWORK_ATTR
            .replace_all(&content, "")
            .trim()
            .to_string();
    }

    // Enum value with description: NAME "desc" or NAME(label) "desc"
    if let Some(caps) = RE_ENUM_VALUE.captures(&content) {
        data.name = Some(caps[1].to_string());
        if let Some(m) = caps.get(2) {
            data.label = Some(m.as_str().to_string());
        }
        data.description = Some(caps[3].to_string());
        return data;
    }

    // Parse name(label): type_and_rest
    let field_match = RE_FIELD_NAME.captures(&content);
    match field_match {
        None => {
            data.name = Some(content.to_string());
            return data;
        }
        Some(caps) => {
            data.name = Some(caps[1].to_string());
            if let Some(m) = caps.get(2) {
                data.label = Some(m.as_str().to_string());
            }

            match caps.get(3) {
                None => return data,
                Some(m) => {
                    let rest = m.as_str().trim();
                    if rest.is_empty() {
                        return data;
                    }
                    parse_type_and_attrs(rest, &mut data);
                }
            }
        }
    }

    data
}

/// Parse type, default value, attributes, and description from a field's rest string.
pub fn parse_type_and_attrs(rest: &str, data: &mut TokenData) {
    let bytes = rest.as_bytes();
    let len = bytes.len();
    let mut pos = 0;

    let skip_ws = |pos: &mut usize| {
        while *pos < len && bytes[*pos] == b' ' {
            *pos += 1;
        }
    };

    // Check if entire rest is a quoted string
    if !rest.is_empty() && bytes[0] == b'"' {
        let close_idx = find_closing_quote(rest, 0);
        if close_idx >= 0 && close_idx as usize == len - 1 {
            data.description = Some(rest[1..close_idx as usize].to_string());
            return;
        }
    }

    // Parse type: word<generics>?(params)?[]??
    if let Some(caps) = RE_TYPE_PART.captures(rest) {
        data.type_name = Some(caps[1].to_string());

        // Generic params <K,V>
        if let Some(m) = caps.get(2) {
            data.type_generic_params = m
                .as_str()
                .split(',')
                .map(|s| s.trim().to_string())
                .collect();
        }

        // Type params (n,m)
        if let Some(m) = caps.get(3) {
            data.type_params = m
                .as_str()
                .split(',')
                .map(|s| {
                    let s = s.trim();
                    if let Ok(n) = s.parse::<f64>() {
                        ParamValue::Number(n)
                    } else {
                        ParamValue::String(s.to_string())
                    }
                })
                .collect();
        }

        // Array
        data.array = caps.get(5).is_some_and(|m| m.as_str() == "[]");
        let q4 = caps.get(4).is_some_and(|m| m.as_str() == "?");
        let q6 = caps.get(6).is_some_and(|m| m.as_str() == "?");

        if data.array {
            data.nullable = q6;
            data.array_item_nullable = q4;
        } else {
            data.nullable = q4 || q6;
            data.array_item_nullable = false;
        }

        pos = caps[0].len();
        skip_ws(&mut pos);
    }

    // Parse default value: = "quoted" or = 'quoted' or = `backtick` or = unquoted
    if pos < len && bytes[pos] == b'=' {
        pos += 1;
        skip_ws(&mut pos);
        if pos < len && (bytes[pos] == b'"' || bytes[pos] == b'\'') {
            let close_idx = find_closing(rest, pos, bytes[pos]);
            if close_idx >= 0 {
                data.default_value = Some(rest[pos..=close_idx as usize].to_string());
                pos = close_idx as usize + 1;
                skip_ws(&mut pos);
            }
        } else if pos < len && bytes[pos] == b'`' {
            let close_idx = find_closing_backtick(rest, pos);
            if close_idx >= 0 {
                data.default_value = Some(rest[pos..=close_idx as usize].to_string());
                pos = close_idx as usize + 1;
                skip_ws(&mut pos);
            }
        } else {
            let start = pos;
            while pos < len
                && bytes[pos] != b' '
                && bytes[pos] != b'@'
                && bytes[pos] != b'"'
                && bytes[pos] != b'`'
            {
                if bytes[pos] == b'(' {
                    let close_p = find_balanced_paren(rest, pos);
                    pos = if close_p >= 0 {
                        close_p as usize + 1
                    } else {
                        pos + 1
                    };
                } else {
                    pos += 1;
                }
            }
            data.default_value = Some(rest[start..pos].to_string());
            skip_ws(&mut pos);
        }
    }

    // Parse attributes: @name or @name(args), with cascade symbols
    let mut attrs = scan_attributes(rest, &mut pos);

    // Trailing description
    skip_ws(&mut pos);
    if pos < len && bytes[pos] == b'"' {
        let close_idx = find_closing_quote(rest, pos);
        if close_idx >= 0 {
            data.description = Some(rest[pos + 1..close_idx as usize].to_string());
            pos = close_idx as usize + 1;
            // Attributes may also *follow* the label. That is the canonical enum
            // value shape (`- legacy: "이관 정리" @system`), and it reads naturally
            // for fields too — scanning only before the label dropped them silently.
            skip_ws(&mut pos);
            attrs.extend(scan_attributes(rest, &mut pos));
        }
    }

    if !attrs.is_empty() {
        data.attributes = attrs;
    }

    // Whatever is left was read by nothing above: `= 0` written after an attribute, a
    // second description, an unclosed quote. It used to vanish with no diagnostic, taking
    // the author's default or description with it — so it is kept for the resolver to name.
    skip_ws(&mut pos);
    if pos < len {
        let text = rest[pos..].trim_end();
        if !text.is_empty() {
            data.unread = Some(text.to_string());
        }
    }
}

/// Scan a run of `@name` / `@name(args)` attributes (with `!`/`?`/`!!` cascade
/// suffixes) starting at `pos`, advancing `pos` past them.
fn scan_attributes(rest: &str, pos: &mut usize) -> Vec<RawAttribute> {
    let bytes = rest.as_bytes();
    let len = bytes.len();
    let mut attrs: Vec<RawAttribute> = Vec::new();

    let skip_ws = |pos: &mut usize| {
        while *pos < len && bytes[*pos] == b' ' {
            *pos += 1;
        }
    };

    while *pos < len && (bytes[*pos] == b'@' || bytes[*pos] == b'!' || bytes[*pos] == b'?') {
        // Cascade symbols
        if bytes[*pos] == b'!' || bytes[*pos] == b'?' {
            let mut symbol = String::from(bytes[*pos] as char);
            *pos += 1;
            if symbol == "!" && *pos < len && bytes[*pos] == b'!' {
                symbol = "!!".to_string();
                *pos += 1;
            }
            match attrs.last_mut() {
                Some(last) => last.cascade = Some(symbol),
                // A cascade symbol with no attribute to attach to is malformed;
                // stop rather than spin on the same byte.
                None => return attrs,
            }
            skip_ws(pos);
            continue;
        }

        *pos += 1; // skip @
        let name_start = *pos;
        while *pos < len && is_word_char(bytes[*pos]) {
            *pos += 1;
        }
        let attr_name = rest[name_start..*pos].to_string();
        let mut args = Vec::new();
        let mut args_quoted = Vec::new();
        if *pos < len && bytes[*pos] == b'(' {
            let close_p = find_balanced_paren(rest, *pos);
            if close_p >= 0 {
                let args_str = &rest[*pos + 1..close_p as usize];
                (args, args_quoted) = parse_attr_args_string_with_origin(args_str)
                    .into_iter()
                    .unzip();
                *pos = close_p as usize + 1;
            }
        }
        attrs.push(RawAttribute {
            name: attr_name,
            args,
            args_quoted,
            cascade: None,
        });
        skip_ws(pos);
    }

    attrs
}

fn find_balanced_paren(s: &str, open_pos: usize) -> i32 {
    let bytes = s.as_bytes();
    let mut depth = 0i32;
    let mut i = open_pos;
    while i < bytes.len() {
        match bytes[i] {
            b'(' => depth += 1,
            b')' => {
                depth -= 1;
                if depth == 0 {
                    return i as i32;
                }
            }
            b'"' => {
                let close_q = find_closing_quote(s, i);
                if close_q >= 0 {
                    i = close_q as usize;
                }
            }
            b'\'' => {
                if let Some(close_q) = s[i + 1..].find('\'') {
                    i = i + 1 + close_q;
                }
            }
            b'`' => {
                let close_q = find_closing_backtick(s, i);
                if close_q >= 0 {
                    i = close_q as usize;
                }
            }
            _ => {}
        }
        i += 1;
    }
    -1
}

fn find_closing_quote(s: &str, open_pos: usize) -> i32 {
    find_closing(s, open_pos, b'"')
}

/// The index of the `quote` byte that closes the string opened at `open_pos`; a backslash escapes the byte after it.
fn find_closing(s: &str, open_pos: usize, quote: u8) -> i32 {
    let bytes = s.as_bytes();
    let mut i = open_pos + 1;
    while i < bytes.len() {
        if bytes[i] == b'\\' {
            i += 2;
            continue;
        }
        if bytes[i] == quote {
            return i as i32;
        }
        i += 1;
    }
    -1
}

fn find_closing_backtick(s: &str, open_pos: usize) -> i32 {
    let bytes = s.as_bytes();
    let mut i = open_pos + 1;
    while i < bytes.len() {
        if bytes[i] == b'\\' {
            i += 2;
            continue;
        }
        if bytes[i] == b'`' {
            return i as i32;
        }
        i += 1;
    }
    -1
}

fn parse_attributes_balanced(content: &str) -> Vec<RawAttribute> {
    let bytes = content.as_bytes();
    let len = bytes.len();
    let mut attrs = Vec::new();
    let mut pos = 0;
    while pos < len {
        match content[pos..].find('@') {
            None => break,
            Some(offset) => pos += offset + 1,
        }
        let name_start = pos;
        while pos < len && is_word_char(bytes[pos]) {
            pos += 1;
        }
        let name = content[name_start..pos].to_string();
        if name.is_empty() {
            continue;
        }
        let mut args = Vec::new();
        let mut args_quoted = Vec::new();
        if pos < len && bytes[pos] == b'(' {
            let close_p = find_balanced_paren(content, pos);
            if close_p >= 0 {
                let args_str = &content[pos + 1..close_p as usize];
                (args, args_quoted) = parse_attr_args_string_with_origin(args_str)
                    .into_iter()
                    .unzip();
                pos = close_p as usize + 1;
            }
        }
        attrs.push(RawAttribute {
            name,
            args,
            args_quoted,
            cascade: None,
        });
    }
    attrs
}

fn parse_nested_item(content: &str) -> TokenData {
    let mut data = TokenData::default();

    // `- key: value`, or `- key(Label): value` — an inline enum value may carry a display
    // label, as a standalone one does. Without the optional label the labelled form fell
    // through to the field-line reading and the value was lost from the enum entirely.
    if let Some(caps) = RE_NESTED_KV.captures(content) {
        data.key = Some(caps[1].to_string());
        data.label = caps.get(2).map(|m| m.as_str().to_string());
        data.value = Some(caps[3].trim().to_string());
    }

    // Also try to parse as field line for sub-fields
    let field_data = parse_field_line(content);
    if data.key.is_none() || data.name.is_none() {
        data.name = field_data.name;
    }
    // Attributes are orthogonal to the key/value shape: `- legacy: "이관" @system`
    // is a key/value nested item that still carries an attribute. Carrying them
    // only in the non-key branch below silently dropped them for inline enums.
    if data.attributes.is_empty() {
        data.attributes = field_data.attributes.clone();
    }
    // Carry over type info if present from parse_field_line on raw_content
    if field_data.type_name.is_some() && data.key.is_none() {
        data.type_name = field_data.type_name;
        data.type_params = field_data.type_params;
        data.type_generic_params = field_data.type_generic_params;
        data.nullable = field_data.nullable;
        data.array = field_data.array;
        data.array_item_nullable = field_data.array_item_nullable;
        data.default_value = field_data.default_value;
        data.attributes = field_data.attributes;
        data.description = field_data.description;
        data.framework_attrs = field_data.framework_attrs;
        data.label = field_data.label;
        data.comment = field_data.comment;
    }

    data
}

/// Parse a comma-separated attribute args string into an `AttrArgValue` vec.
/// Handles quoted strings, backtick expressions, numbers, booleans, and plain strings.
pub fn parse_attr_args_string(s: &str) -> Vec<AttrArgValue> {
    parse_attr_args_string_with_origin(s)
        .into_iter()
        .map(|(v, _)| v)
        .collect()
}

/// Same as [`parse_attr_args_string`], but also reports, per argument, whether
/// the source wrapped it in `"..."`/`'...'` quotes — information `AttrArgValue`
/// itself cannot carry (it's `#[serde(untagged)]`, so the JSON value is the bare
/// scalar) and that a formatter needs to reproduce the original spelling. A
/// backtick-delimited value is never marked quoted here: its backticks are kept
/// as part of the stored string (see the `` ` `` branch below), so it already
/// round-trips without help from this flag.
pub(crate) fn parse_attr_args_string_with_origin(s: &str) -> Vec<(AttrArgValue, bool)> {
    let mut args = Vec::new();
    let bytes = s.as_bytes();
    let len = bytes.len();
    let mut pos = 0;

    while pos < len {
        // Skip whitespace and commas
        while pos < len && (bytes[pos] == b' ' || bytes[pos] == b',') {
            pos += 1;
        }
        if pos >= len {
            break;
        }

        if bytes[pos] == b'"' {
            let close = find_closing_quote(s, pos);
            if close >= 0 {
                args.push((
                    AttrArgValue::String(s[pos + 1..close as usize].to_string()),
                    true,
                ));
                pos = close as usize + 1;
            } else {
                pos += 1;
            }
        } else if bytes[pos] == b'`' {
            let close = find_closing_backtick(s, pos);
            if close >= 0 {
                // Include backticks as part of the value
                args.push((
                    AttrArgValue::String(s[pos..=close as usize].to_string()),
                    false,
                ));
                pos = close as usize + 1;
            } else {
                pos += 1;
            }
        } else if bytes[pos] == b'\'' {
            // Single-quoted string
            if let Some(close) = s[pos + 1..].find('\'') {
                args.push((
                    AttrArgValue::String(s[pos + 1..pos + 1 + close].to_string()),
                    true,
                ));
                pos = pos + 2 + close;
            } else {
                pos += 1;
            }
        } else {
            // Unquoted: read until comma or end, handle balanced parens
            let start = pos;
            while pos < len && bytes[pos] != b',' {
                if bytes[pos] == b'(' {
                    let close_p = find_balanced_paren(s, pos);
                    pos = if close_p >= 0 {
                        close_p as usize + 1
                    } else {
                        pos + 1
                    };
                } else {
                    pos += 1;
                }
            }
            let token = s[start..pos].trim();
            if !token.is_empty() {
                // An unquoted token is stored as written. A colon inside it is
                // part of the value -- `external://x` is a URI, `23:59` a time --
                // and which colon separates a key from a value is a question
                // about one attribute's grammar, which the parser answers
                // (`platform:` reaches it through a tolerant pattern that reads
                // the raw spelling). Rewriting here would only lose the source.
                if token == "true" {
                    args.push((AttrArgValue::Bool(true), false));
                } else if token == "false" {
                    args.push((AttrArgValue::Bool(false), false));
                } else if let Ok(n) = token.parse::<f64>() {
                    args.push((AttrArgValue::Number(n), false));
                } else {
                    args.push((AttrArgValue::String(token.to_string()), false));
                }
            }
        }
    }
    args
}

#[inline]
fn is_word_char(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lex_empty() {
        let tokens = lex("", "test.m3l.md");
        assert_eq!(tokens.len(), 1); // one blank line
        assert_eq!(tokens[0].token_type, TokenType::Blank);
    }

    #[test]
    fn lex_namespace() {
        let tokens = lex("# Namespace: sample.ecommerce", "test.m3l.md");
        assert_eq!(tokens.len(), 1);
        assert_eq!(tokens[0].token_type, TokenType::Namespace);
        assert_eq!(tokens[0].data.name.as_deref(), Some("sample.ecommerce"));
        assert!(tokens[0].data.is_directive); // is_namespace
    }

    #[test]
    fn lex_non_namespace_h1_ignored() {
        // Non-namespace H1 lines should NOT produce any tokens
        let tokens = lex("# My Data Model", "test.m3l.md");
        assert_eq!(tokens.len(), 0, "non-namespace H1 should be ignored");
    }

    #[test]
    fn lex_non_namespace_h1_does_not_affect_models() {
        let input = "# Schema Evolution v2\n## User\n- name: string";
        let tokens = lex(input, "test.m3l.md");
        // Should have Model + Field, but no Namespace
        assert!(
            !tokens.iter().any(|t| t.token_type == TokenType::Namespace),
            "non-namespace H1 should not produce Namespace token"
        );
        assert!(tokens.iter().any(|t| t.token_type == TokenType::Model));
        assert!(tokens.iter().any(|t| t.token_type == TokenType::Field));
    }

    #[test]
    fn lex_model() {
        let tokens = lex("## User : BaseModel", "test.m3l.md");
        assert_eq!(tokens.len(), 1);
        assert_eq!(tokens[0].token_type, TokenType::Model);
        assert_eq!(tokens[0].data.name.as_deref(), Some("User"));
        assert_eq!(tokens[0].data.inherits, vec!["BaseModel"]);
    }

    #[test]
    fn lex_enum_type_indicator() {
        let tokens = lex("## Status ::enum", "test.m3l.md");
        assert_eq!(tokens.len(), 1);
        assert_eq!(tokens[0].token_type, TokenType::Enum);
        assert_eq!(tokens[0].data.name.as_deref(), Some("Status"));
    }

    #[test]
    fn lex_field() {
        let tokens = lex("- email: string @required", "test.m3l.md");
        assert_eq!(tokens.len(), 1);
        assert_eq!(tokens[0].token_type, TokenType::Field);
        assert_eq!(tokens[0].data.name.as_deref(), Some("email"));
        assert_eq!(tokens[0].data.type_name.as_deref(), Some("string"));
        assert_eq!(tokens[0].data.attributes.len(), 1);
        assert_eq!(tokens[0].data.attributes[0].name, "required");
    }

    #[test]
    fn lex_section() {
        let tokens = lex("### Indexes", "test.m3l.md");
        assert_eq!(tokens.len(), 1);
        assert_eq!(tokens[0].token_type, TokenType::Section);
        assert_eq!(tokens[0].data.name.as_deref(), Some("Indexes"));
        assert!(!tokens[0].data.kind_section);
    }

    #[test]
    fn lex_kind_section() {
        let tokens = lex("### Lookup", "test.m3l.md");
        assert_eq!(tokens[0].token_type, TokenType::Section);
        assert!(tokens[0].data.kind_section);
    }

    #[test]
    fn lex_nested_item() {
        let tokens = lex("  - key: value", "test.m3l.md");
        assert_eq!(tokens[0].token_type, TokenType::NestedItem);
        assert_eq!(tokens[0].data.key.as_deref(), Some("key"));
        assert_eq!(tokens[0].data.value.as_deref(), Some("value"));
    }

    #[test]
    fn lex_horizontal_rule() {
        let tokens = lex("---", "test.m3l.md");
        assert_eq!(tokens[0].token_type, TokenType::HorizontalRule);
    }

    #[test]
    fn lex_blockquote() {
        let tokens = lex("> Model description", "test.m3l.md");
        assert_eq!(tokens[0].token_type, TokenType::Blockquote);
    }

    #[test]
    fn lex_field_with_default() {
        let tokens = lex("- status: string = \"active\"", "test.m3l.md");
        assert_eq!(tokens[0].data.type_name.as_deref(), Some("string"));
        assert_eq!(tokens[0].data.default_value.as_deref(), Some("\"active\""));
    }

    #[test]
    fn lex_field_nullable_array() {
        let tokens = lex("- tags: string?[]?", "test.m3l.md");
        let d = &tokens[0].data;
        assert_eq!(d.type_name.as_deref(), Some("string"));
        assert!(d.array);
        assert!(d.nullable);
        assert!(d.array_item_nullable);
    }

    #[test]
    fn lex_code_block() {
        let input = "- computed_field: decimal @computed\n```sql\nSELECT 1\n```";
        let tokens = lex(input, "test.m3l.md");
        let field = &tokens[0];
        assert_eq!(field.token_type, TokenType::Field);
        assert!(field.data.code_block.is_some());
        let cb = field.data.code_block.as_ref().unwrap();
        assert_eq!(cb.language.as_deref(), Some("sql"));
        assert_eq!(cb.content, "SELECT 1");
    }

    #[test]
    fn lex_model_with_label() {
        let tokens = lex("## User(Users)", "test.m3l.md");
        assert_eq!(tokens[0].data.name.as_deref(), Some("User"));
        assert_eq!(tokens[0].data.label.as_deref(), Some("Users"));
    }

    #[test]
    fn lex_view_indicator() {
        let tokens = lex("## SalesSummary ::view @materialized", "test.m3l.md");
        assert_eq!(tokens[0].token_type, TokenType::View);
        assert_eq!(tokens[0].data.materialized, Some(true));
    }

    #[test]
    fn lex_view_header_attributes() {
        // Attributes on a view header are kept, as on a model header. `@materialized` is the
        // flag above and is not repeated among them.
        let tokens = lex(
            "## SalesSummary ::view @materialized @internal @owner(finance)",
            "test.m3l.md",
        );
        assert_eq!(tokens[0].data.materialized, Some(true));
        let names: Vec<&str> = tokens[0]
            .data
            .attributes
            .iter()
            .map(|a| a.name.as_str())
            .collect();
        assert_eq!(names, ["internal", "owner"]);
        assert_eq!(tokens[0].data.attributes[1].args.len(), 1);

        let plain = lex("## SalesSummary ::view", "test.m3l.md");
        assert!(plain[0].data.attributes.is_empty());
        assert_eq!(plain[0].data.materialized, Some(false));

        // Quoted text is prose: an `@word` inside it is neither an attribute nor the flag.
        let quoted = lex(
            "## SalesSummary ::view \"ask @finance, not @materialized\"",
            "test.m3l.md",
        );
        assert!(quoted[0].data.attributes.is_empty());
        assert_eq!(quoted[0].data.materialized, Some(false));
    }

    #[test]
    fn lex_attribute_def() {
        let tokens = lex("## custom_flag ::attribute", "test.m3l.md");
        assert_eq!(tokens[0].token_type, TokenType::AttributeDef);
        assert_eq!(tokens[0].data.name.as_deref(), Some("custom_flag"));
    }

    #[test]
    fn lex_import() {
        let tokens = lex("@import \"base.m3l.md\"", "test.m3l.md");
        assert_eq!(tokens[0].token_type, TokenType::Text);
        assert!(tokens[0].data.is_import);
        assert_eq!(tokens[0].data.import_path.as_deref(), Some("base.m3l.md"));
        assert_eq!(tokens[0].data.import_alias, None);
    }

    #[test]
    fn lex_import_with_alias() {
        let tokens = lex(
            "@import \"inventory/models.m3l\" as inventory",
            "test.m3l.md",
        );
        assert!(tokens[0].data.is_import);
        assert_eq!(
            tokens[0].data.import_path.as_deref(),
            Some("inventory/models.m3l")
        );
        assert_eq!(tokens[0].data.import_alias.as_deref(), Some("inventory"));
    }

    #[test]
    fn parse_type_and_attrs_basic() {
        let mut data = TokenData::default();
        parse_type_and_attrs("string @required @unique", &mut data);
        assert_eq!(data.type_name.as_deref(), Some("string"));
        assert!(!data.nullable);
        assert_eq!(data.attributes.len(), 2);
        assert_eq!(data.attributes[0].name, "required");
        assert_eq!(data.attributes[1].name, "unique");
    }

    #[test]
    fn parse_type_and_attrs_with_params() {
        let mut data = TokenData::default();
        parse_type_and_attrs("decimal(10,2) @min(0)", &mut data);
        assert_eq!(data.type_name.as_deref(), Some("decimal"));
        assert_eq!(data.type_params.len(), 2);
        assert_eq!(data.attributes.len(), 1);
        assert_eq!(data.attributes[0].name, "min");
    }

    #[test]
    fn parse_type_and_attrs_generics() {
        let mut data = TokenData::default();
        parse_type_and_attrs("map<string,integer>", &mut data);
        assert_eq!(data.type_name.as_deref(), Some("map"));
        assert_eq!(data.type_generic_params, vec!["string", "integer"]);
    }

    #[test]
    fn parse_field_binding_hard() {
        let input = "- priority: string # OrderItem.Key! \"우선순위\"";
        let tokens = lex(input, "test.m3l.md");
        assert_eq!(tokens[0].data.binding_entity.as_deref(), Some("OrderItem"));
        assert_eq!(tokens[0].data.binding_column.as_deref(), Some("Key"));
        assert!(tokens[0].data.binding_is_hard);
        assert_eq!(tokens[0].data.description.as_deref(), Some("우선순위"));
    }

    #[test]
    fn parse_field_binding_soft() {
        let input = "- unit: string? # UserMasterItem.Key";
        let tokens = lex(input, "test.m3l.md");
        assert_eq!(
            tokens[0].data.binding_entity.as_deref(),
            Some("UserMasterItem")
        );
        assert_eq!(tokens[0].data.binding_column.as_deref(), Some("Key"));
        assert!(!tokens[0].data.binding_is_hard);
    }

    #[test]
    fn parse_field_comment_unaffected() {
        // 소문자/자유 텍스트 # comment 는 기존처럼 comment로 파싱
        let input = "- name: string # 이름 필드입니다";
        let tokens = lex(input, "test.m3l.md");
        assert!(tokens[0].data.binding_entity.is_none());
        assert!(tokens[0].data.comment.is_some());
    }

    #[test]
    fn parse_field_binding_with_trailing_text_falls_through_to_comment() {
        // "# PascalCase.PascalCase extra words" should NOT be parsed as a binding
        // (extra trailing text blocks the regex anchor) — falls through to inline comment
        let input = "- status: string # OrderItem.Key was here";
        let tokens = lex(input, "test.m3l.md");
        assert!(
            tokens[0].data.binding_entity.is_none(),
            "should not be a binding"
        );
        assert!(tokens[0].data.comment.is_some(), "should be a comment");
    }

    #[test]
    fn parse_type_and_attrs_cascade() {
        let mut data = TokenData::default();
        parse_type_and_attrs("identifier @reference(Order) !", &mut data);
        assert_eq!(data.attributes.len(), 1);
        assert_eq!(data.attributes[0].cascade.as_deref(), Some("!"));
    }

    #[test]
    fn parse_type_and_attrs_backtick_default() {
        let mut data = TokenData::default();
        parse_type_and_attrs("decimal @computed(`price * qty`)", &mut data);
        assert_eq!(data.type_name.as_deref(), Some("decimal"));
        assert_eq!(data.attributes.len(), 1);
        assert_eq!(data.attributes[0].name, "computed");
    }

    #[test]
    fn parse_attr_args_mixed() {
        let args = parse_attr_args_string("\"hello\", 42, true");
        assert_eq!(args.len(), 3);
        assert_eq!(args[0], AttrArgValue::String("hello".into()));
        assert_eq!(args[1], AttrArgValue::Number(42.0));
        assert_eq!(args[2], AttrArgValue::Bool(true));
    }

    /// An unquoted argument is stored exactly as it was written. The scheme
    /// separator of a URI is part of the value, not a key/value delimiter --
    /// specification section 5.2 spells its own example this way.
    #[test]
    fn unquoted_uri_argument_keeps_its_scheme_separator() {
        let args = parse_attr_args_string("external://taxonomy.Category");
        assert_eq!(args.len(), 1);
        assert_eq!(
            args[0],
            AttrArgValue::String("external://taxonomy.Category".into())
        );
    }

    /// The lexer does not reformat an unquoted argument that happens to hold a
    /// colon. Whatever separates key from value is the parser's reading, so the
    /// spacing and quoting of the source survive to it untouched.
    #[test]
    fn unquoted_argument_with_a_colon_is_not_rewritten() {
        let args = parse_attr_args_string("platform: \"postgresql\"");
        assert_eq!(args.len(), 1);
        assert_eq!(
            args[0],
            AttrArgValue::String("platform: \"postgresql\"".into())
        );
    }

    /// A time-like literal is one value, not a key and a value.
    #[test]
    fn unquoted_argument_that_looks_like_a_clock_time_is_one_value() {
        let args = parse_attr_args_string("23:59:59");
        assert_eq!(args.len(), 1);
        assert_eq!(args[0], AttrArgValue::String("23:59:59".into()));
    }

    #[test]
    fn lex_prefix_header() {
        let tokens = lex("# Namespace: a.b\n# Prefix: insp\n", "t.m3l.md");
        let p = tokens
            .iter()
            .find(|t| t.token_type == TokenType::Prefix)
            .expect("prefix token");
        assert_eq!(p.data.name.as_deref(), Some("insp"));
    }

    #[test]
    fn lex_prefix_captures_malformed_value_leniently() {
        // The lexer no longer rejects an invalid value outright — it captures it as
        // written (same pattern as a base-less `::aspect`) so the resolver can
        // diagnose it with file + line (`M3L-E019`) instead of the header
        // vanishing without a trace.
        let tokens = lex("# Prefix: Insp-X\n", "t.m3l.md");
        let p = tokens
            .iter()
            .find(|t| t.token_type == TokenType::Prefix)
            .expect("prefix token");
        assert_eq!(p.data.name.as_deref(), Some("Insp-X"));
    }

    #[test]
    fn lex_prefix_keyword_is_case_insensitive() {
        let tokens = lex("# prefix: insp\n", "t.m3l.md");
        let p = tokens
            .iter()
            .find(|t| t.token_type == TokenType::Prefix)
            .expect("prefix token");
        assert_eq!(p.data.name.as_deref(), Some("insp"));
    }

    #[test]
    fn lex_kind_with_argument_and_parents() {
        let tokens = lex(
            "## AssetProfile ::aspect(Asset) : Timestampable\n",
            "t.m3l.md",
        );
        let t = &tokens[0];
        assert_eq!(t.token_type, TokenType::Extension("aspect".into()));
        assert_eq!(t.data.name.as_deref(), Some("AssetProfile"));
        assert_eq!(t.data.kind_arg.as_deref(), Some("Asset"));
        assert_eq!(t.data.inherits, vec!["Timestampable".to_string()]);
    }

    #[test]
    fn lex_kind_without_argument_keeps_parents() {
        let tokens = lex("## UserStatus ::enum : BasicStatus\n", "t.m3l.md");
        assert_eq!(tokens[0].data.kind_arg, None);
        assert_eq!(tokens[0].data.inherits, vec!["BasicStatus".to_string()]);
    }
}
