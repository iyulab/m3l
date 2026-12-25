//! The arguments of an attribute on a header run to the parenthesis that closes them, as on a field line.

use m3l_core::{parse_string, resolve};

/// The header's attributes as (name, arguments), and the codes reported.
fn header(line: &str) -> (Vec<(String, Vec<String>)>, Vec<String>) {
    let parsed = parse_string(&format!("{line}\n- a: integer\n"), "header.m3l.md");
    let ast = resolve(&[parsed], None);
    let model = ast
        .models
        .iter()
        .chain(&ast.views)
        .next()
        .expect("an element");
    let attributes = model
        .attributes
        .iter()
        .map(|a| {
            let args = a.args.iter().flatten();
            (
                a.name.clone(),
                args.map(|v| match serde_json::to_value(v).unwrap() {
                    serde_json::Value::String(s) => s,
                    other => other.to_string(),
                })
                .collect(),
            )
        })
        .collect();
    (
        attributes,
        ast.warnings.iter().map(|w| w.code.clone()).collect(),
    )
}

fn one(name: &str, args: &[&str]) -> (String, Vec<String>) {
    (name.into(), args.iter().map(|a| a.to_string()).collect())
}

#[test]
fn an_argument_holds_parentheses_of_its_own() {
    for head in [
        "## Period",
        "## Period(기간) : Base",
        "## Period ::aspect(Base)",
        "## Period ::view",
    ] {
        let (attributes, warnings) = header(&format!(
            "{head} @check(\"NOT (a = 1 AND a = 2)\", name: \"x\") @table(\"p(1)\") \"A period\""
        ));
        assert_eq!(
            attributes,
            [
                one("check", &["NOT (a = 1 AND a = 2)", "name: \"x\""]),
                one("table", &["p(1)"])
            ],
            "{head}"
        );
        assert!(
            !warnings.contains(&"M3L-W010".to_string()),
            "{head}: {warnings:?}"
        );
    }
}

#[test]
fn a_parenthesis_or_an_at_sign_in_quotes_is_text() {
    let (attributes, warnings) =
        header("## Period @check(\"code <> ')' AND code <> '@x'\") @audited");
    assert_eq!(
        attributes,
        [
            one("check", &["code <> ')' AND code <> '@x'"]),
            one("audited", &[])
        ]
    );
    assert!(warnings.is_empty(), "{warnings:?}");
}

#[test]
fn backticks_around_an_attribute_with_such_arguments_are_dropped() {
    let (attributes, warnings) = header("## Period `@check(\"NOT (a = 1)\")` `@audited`");
    assert_eq!(
        attributes,
        [one("check", &["NOT (a = 1)"]), one("audited", &[])]
    );
    assert!(warnings.is_empty(), "{warnings:?}");
}

#[test]
fn an_argument_list_that_never_closes_is_reported() {
    let (attributes, warnings) = header("## Period @table(orders");
    assert_eq!(attributes, [one("table", &[])]);
    assert!(warnings.contains(&"M3L-W010".to_string()), "{warnings:?}");
}
