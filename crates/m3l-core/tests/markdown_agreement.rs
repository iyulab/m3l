//! An M3L document is a Markdown document: what a Markdown reader hides is not in the model, and what it shows as a heading
//! or a list item is. Documents are put together from lines of every kind, and what this parser reads is compared with what a
//! CommonMark parser sees. The order of the lines comes from a fixed seed, so a failure repeats.

use std::collections::BTreeSet;

use m3l_core::{parse_string, resolve};
use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag, TagEnd};

/// The names (`M7`, `f12`) that open a level-two heading or a list item.
fn seen_by_markdown(src: &str) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    let mut text: Option<String> = None;
    for event in Parser::new_ext(src, Options::empty()) {
        match event {
            Event::Start(
                Tag::Heading {
                    level: HeadingLevel::H2,
                    ..
                }
                | Tag::Item,
            ) => text = Some(String::new()),
            Event::Text(t) => {
                if let Some(text) = &mut text {
                    text.push_str(&t);
                }
            }
            Event::End(TagEnd::Heading(_) | TagEnd::Item) | Event::SoftBreak => {
                names.extend(text.take().and_then(|t| name_at_start(&t)));
            }
            _ => {}
        }
    }
    names
}

fn name_at_start(text: &str) -> Option<String> {
    let name: String = text
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric())
        .collect();
    (!name.is_empty()).then_some(name)
}

fn read_by_m3l(src: &str) -> BTreeSet<String> {
    let ast = resolve(&[parse_string(src, "agreement.m3l.md")], None);
    ast.models
        .iter()
        .flat_map(|m| {
            std::iter::once(m.name.clone()).chain(m.fields.iter().map(|f| f.name.clone()))
        })
        .collect()
}

/// A small generator of its own: the same documents on every machine and every run.
struct Lines(u64);

impl Lines {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }

    fn document(&mut self) -> String {
        let mut doc = String::from("# Namespace: demo\n\n## M0\n\n- f0: string\n");
        for i in 1..=2 + self.below(9) {
            let marker = ["-", "*", "+"][self.below(3)];
            let space = [" ", "  ", "   "][self.below(3)];
            let line = match self.below(12) {
                0 | 1 => format!("\n## M{i}\n\n"),
                2..=5 => format!("{marker}{space}f{i}: string\n"),
                6 => "\n<!--\n".to_string(),
                7 => "-->\n\n".to_string(),
                8 => format!("\n<!-- - f{i}: string -->\n\n"),
                9 => format!("\n  <!-- hidden\n  ## M{i}\n  - f{i}: string\n  -->\n\n"),
                10 => format!("\n<!-- a --> - f{i}: string\n\n"),
                _ => "\n<!-->\n\n".to_string(),
            };
            doc.push_str(&line);
        }
        doc
    }
}

#[test]
fn what_is_read_is_what_markdown_shows() {
    let mut lines = Lines(0x4d33_4c21);
    let mut hiding = 0;
    for n in 0..5_000 {
        let doc = lines.document();
        let shown = seen_by_markdown(&doc);
        assert_eq!(read_by_m3l(&doc), shown, "document {n}:\n{doc}");
        hiding += usize::from(doc.contains("<!--"));
    }
    assert!(hiding > 1_000, "only {hiding} documents had a comment");
}

/// The one difference (§4.2.5). Indented under a list item, the comment belongs to the item, and Markdown ends both at the first
/// line that is not indented. Whoever wrote `<!--` and `-->` around the lines meant them hidden, so here they are.
#[test]
fn a_comment_opened_inside_a_list_item_hides_up_to_its_end() {
    let doc = "# Namespace: demo\n\n## M0\n\n- f0: string\n\n  <!--\n## M1\n- f1: string\n-->\n- f2: string\n";

    let read: Vec<String> = read_by_m3l(doc).into_iter().collect();

    assert_eq!(read, ["M0", "f0", "f2"]);
    assert!(seen_by_markdown(doc).contains("M1"));
}
