//! Splits a snippet into **units**: the top-level statements or blocks that
//! each get their own "seen" checkbox. Pure text work, tested with `cargo test`.
//!
//! A unit starts at a line with no indentation and goes on while the lines are
//! indented or start with a closer (`}`, `)`, `]`) or a method chain (`.map`).
//! Comment and attribute lines (`//`, `#[`) stick to the unit that follows.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unit<'a> {
    /// The unit's lines, cut from the snippet (no copy, no trailing newline).
    pub text: &'a str,
    /// A blank line came right before it (the view leaves a small gap).
    pub gap: bool,
}

/// Stable key of a unit for the saved progress: snippet id and position.
/// If the code of a snippet changes, its saved marks may point to other units.
pub fn unit_key(snippet_id: &str, index: usize) -> String {
    format!("{snippet_id}:{index}")
}

fn is_prefix(line: &str) -> bool {
    line.starts_with("//")
        || line.starts_with("#[")
        || line.starts_with("#![")
        || line.starts_with("# ")
}

/// A unit being built: where it starts, where its last line ends.
struct Open {
    start: usize,
    end: usize,
    gap: bool,
}

/// Finishes the open unit, if any. A named `fn` with an explicit `'a` says that
/// the units borrow from `code`; a closure could not say it (error E0521).
fn close<'a>(code: &'a str, open: &mut Option<Open>, units: &mut Vec<Unit<'a>>) {
    if let Some(o) = open.take() {
        units.push(Unit {
            text: &code[o.start..o.end],
            gap: o.gap,
        });
    }
}

pub fn split_units(code: &str) -> Vec<Unit<'_>> {
    let mut units: Vec<Unit<'_>> = Vec::new();
    let mut open: Option<Open> = None;
    // Comment lines waiting for the unit they belong to: (start, gap).
    let mut prefix: Option<(usize, bool)> = None;
    let mut blank_before = false;
    let mut offset = 0;

    for raw in code.split_inclusive('\n') {
        let start = offset;
        offset += raw.len();
        let line = raw.trim_end();
        if line.is_empty() {
            blank_before = true;
            continue;
        }
        let end = start + line.len();
        let top = !line.starts_with(char::is_whitespace);
        let continues = !top || line.starts_with(['}', ')', ']', '.']);

        if continues {
            match open.as_mut() {
                Some(o) => o.end = end,
                // An indented line with nothing open (odd snippet): start a unit.
                None => {
                    let (s, gap) = prefix.take().unwrap_or((start, blank_before));
                    open = Some(Open {
                        start: s,
                        end,
                        gap: gap && !units.is_empty(),
                    });
                }
            }
        } else if is_prefix(line) {
            close(code, &mut open, &mut units);
            prefix.get_or_insert((start, blank_before));
        } else {
            close(code, &mut open, &mut units);
            let (s, gap) = prefix.take().unwrap_or((start, blank_before));
            open = Some(Open {
                start: s,
                end,
                gap: gap && !units.is_empty(),
            });
        }
        blank_before = false;
    }
    close(code, &mut open, &mut units);
    // Comments at the very end with no unit after them.
    if let Some((s, gap)) = prefix {
        let text = code[s..].trim_end();
        units.push(Unit {
            text,
            gap: gap && !units.is_empty(),
        });
    }
    units
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Syntax;

    const FLOW: &str = r#"let n = 7;
let kind = if n % 2 == 0 { "even" } else { "odd" };   // if is an expression
for i in 0..3 { println!("{i}"); }                    // 0, 1, 2
for i in (0..=3).rev() { println!("{i}"); }           // 3, 2, 1, 0
let mut count = 0;
let found = loop {
    count += 1;
    if count == 5 { break count * 10; }               // break with a value
};
'outer: for a in 0..3 {
    for b in 0..3 {
        if a * b == 2 { break 'outer; }
    }
}
while count > 0 { count -= 1; }
println!("{kind} {found}");"#;

    fn texts(code: &str) -> Vec<&str> {
        split_units(code).into_iter().map(|u| u.text).collect()
    }

    #[test]
    fn one_unit_per_top_level_statement_or_block() {
        let t = texts(FLOW);
        assert_eq!(t.len(), 9);
        assert!(t[5].starts_with("let found = loop {") && t[5].ends_with("};"));
        assert_eq!(t[5].lines().count(), 4);
        assert!(t[6].starts_with("'outer:") && t[6].ends_with('}'));
        assert_eq!(t[8], r#"println!("{kind} {found}");"#);
    }

    #[test]
    fn comments_and_attributes_stick_to_the_next_unit() {
        let code = "// a note\n#[derive(Debug)]\nstruct A;\nlet x = 1;";
        assert_eq!(
            texts(code),
            vec!["// a note\n#[derive(Debug)]\nstruct A;", "let x = 1;"]
        );
    }

    #[test]
    fn closers_chains_and_else_stay_in_their_unit() {
        let code =
            "if a {\n    f();\n} else {\n    g();\n}\nlet v = xs\n    .iter()\n    .count();";
        assert_eq!(
            texts(code),
            vec![
                "if a {\n    f();\n} else {\n    g();\n}",
                "let v = xs\n    .iter()\n    .count();"
            ]
        );
    }

    #[test]
    fn blank_lines_become_a_gap_flag() {
        let units = split_units("a;\n\nb;\nc;");
        assert_eq!(
            units.iter().map(|u| u.gap).collect::<Vec<_>>(),
            vec![false, true, false]
        );
    }

    #[test]
    fn blank_lines_inside_a_block_do_not_split_it() {
        let code = "fn f() {\n    a();\n\n    b();\n}\nlet x = 1;";
        let t = texts(code);
        assert_eq!(t.len(), 2);
        assert!(t[0].contains("\n\n"));
        assert!(!split_units(code)[1].gap);
    }

    #[test]
    fn trailing_comment_without_a_unit_is_kept() {
        assert_eq!(texts("a;\n// the end"), vec!["a;", "// the end"]);
    }

    #[test]
    fn empty_code_has_no_units() {
        assert!(split_units("").is_empty());
        assert!(split_units("\n\n").is_empty());
    }

    #[test]
    fn unit_keys_are_snippet_id_and_position() {
        assert_eq!(unit_key("flow", 3), "flow:3");
    }

    #[test]
    fn every_bundled_snippet_is_fully_covered_by_its_units() {
        let y = Syntax::bundled().expect("syntax must parse");
        for s in &y.snippets {
            let units = split_units(&s.code);
            assert!(!units.is_empty(), "{} has no units", s.id);
            let wanted: Vec<&str> = s.code.lines().filter(|l| !l.trim().is_empty()).collect();
            let got: Vec<&str> = units
                .iter()
                .flat_map(|u| u.text.lines())
                .filter(|l| !l.trim().is_empty())
                .collect();
            assert_eq!(got, wanted, "snippet {} lost or reordered lines", s.id);
        }
    }
}
