//! What a model-level line declares reaches a table, or is named: on an interface, which has none (`M3L-W013`,
//! specification 3.4.3); as the second attribute of its line, and for `@check` on a line of its own (10.8.1).

use m3l_core::{parse_string, resolve, validate, AttrArgValue, M3lAst, ValidateOptions};

fn run(body: &str) -> (M3lAst, Vec<(String, usize, String)>) {
    let ast = resolve(&[parse_string(body, "declarations.m3l.md")], None);
    let result = validate(&ast, &ValidateOptions::default());
    let found = result
        .errors
        .iter()
        .chain(&result.warnings)
        .map(|d| (d.code.clone(), d.line, d.message.clone()))
        .collect();
    (ast, found)
}

fn codes(found: &[(String, usize, String)]) -> Vec<(&str, usize)> {
    found.iter().map(|(c, l, _)| (c.as_str(), *l)).collect()
}

#[test]
fn a_declaration_that_needs_a_table_is_named_on_an_interface() {
    for (line, named) in [
        ("- @unique(a, b)", "`@unique(a, b)`"),
        ("* @unique(a, b)", "`@unique(a, b)`"),
        ("- @index(a, name: \"x\")", "`@index(a, name: \"x\")`"),
        ("- @check(\"a < b\")", "`@check(\"a < b\")`"),
        (
            "- @relation(peer, -> T, from: a)",
            "`@relation(peer, -> T, from: a)`",
        ),
        ("### Indexes\n- by_a\n  - fields: [a]", "the index `by_a`"),
        ("### Indexes\n- by_a: @unique(a)", "the index `by_a`"),
        (
            "### Relations\n- >peer\n  - target: T",
            "the relation `peer`",
        ),
        ("### PrimaryKey\n- fields: [a, b]", "a `### PrimaryKey`"),
    ] {
        let (_, found) = run(&format!(
            "## I ::interface\n- a: integer\n- b: integer\n{line}\n"
        ));
        assert_eq!(found.len(), 1, "{line}: {found:?}");
        assert_eq!(found[0].0, "M3L-W013", "{line}");
        assert_eq!(
            found[0].1,
            if line.starts_with('#') { 5 } else { 4 },
            "{line}"
        );
        assert!(found[0].2.contains(named), "{line}: {}", found[0].2);
    }
}

#[test]
fn what_acts_or_only_describes_is_not_named() {
    // A field's own attributes reach every child; a parent model's declarations act on the parent's table.
    let (_, found) = run("## I ::interface\n- a: integer @unique @check(\"a > 0\")\n\n### Metadata\n- domain: \"x\"\n\n\
         ## P : I\n- id: identifier @pk\n- @unique(a, id)\n\n## C : P\n- b: integer\n");
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn a_check_on_its_own_line_is_the_header_s() {
    for kind in ["", " ::view"] {
        let (ast, found) = run(&format!(
            "## T{kind}\n- a: integer\n- @check(\"NOT (a = 1 AND a = 2)\", name: \"x\") # why\n- @check(\"a > 0\")\n"
        ));
        assert!(found.is_empty(), "{found:?}");
        let model = ast.models.iter().chain(&ast.views).next().unwrap();
        let expressions: Vec<_> = model
            .attributes
            .iter()
            .map(|a| (a.name.as_str(), a.args.as_ref().unwrap()[0].clone()))
            .collect();
        assert_eq!(
            expressions,
            [
                (
                    "check",
                    AttrArgValue::String("NOT (a = 1 AND a = 2)".into())
                ),
                ("check", AttrArgValue::String("a > 0".into())),
            ]
        );
        assert_eq!(model.attributes[0].args.as_ref().unwrap().len(), 2);
        assert!(model.sections.custom.is_empty());
    }
}

#[test]
fn a_check_line_is_held_to_the_portable_subset() {
    let (_, found) = run("## T\n- a: integer\n- @check(\"ISNULL(a, 0) > 0\")\n");
    assert_eq!(codes(&found), [("M3L-W011", 1)]);
}

#[test]
fn an_extend_block_still_refuses_a_check_line() {
    let (_, found) =
        run("## T\n- a: integer\n\n## T ::extend\n- b: integer\n- @check(\"a > 0\")\n");
    assert!(found.iter().any(|f| f.0 == "M3L-E015"), "{found:?}");
}

#[test]
fn what_follows_the_directive_of_a_line_is_named() {
    let (_, found) =
        run("## T\n- a: integer\n- b: integer\n- @unique(a) @unique(b) `@index(a, b)`\n");
    let texts: Vec<_> = found.iter().map(|f| f.2.as_str()).collect();
    assert_eq!(codes(&found), [("M3L-W010", 4), ("M3L-W010", 4)]);
    assert!(texts[0].contains("\"@unique(b)\""), "{}", texts[0]);
    assert!(texts[1].contains("\"@index(a, b)\""), "{}", texts[1]);

    let (_, found) = run("## T\n- a: integer\n- @check(\"a > 0\") \"never negative\"\n");
    assert_eq!(codes(&found), [("M3L-W010", 3)]);
}

#[test]
fn an_attribute_name_in_a_description_or_a_comment_is_text() {
    let (_, found) = run("## T\n- a: integer\n- b: integer\n- @unique(a, b) \"see @index(a)\"\n- @index(a) # not @unique(b)\n");
    assert!(found.is_empty(), "{found:?}");
}
