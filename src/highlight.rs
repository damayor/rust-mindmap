//! Syntax highlighting for the code snippets, written by hand (no regex crate).
//! Pure: it returns slices of the original text tagged with a `Kind`, and the
//! view turns each kind into a CSS class. Leptos escapes the text itself.

const KEYWORDS: &[&str] = &[
    "fn",
    "let",
    "mut",
    "const",
    "struct",
    "enum",
    "impl",
    "trait",
    "pub",
    "use",
    "mod",
    "match",
    "if",
    "else",
    "for",
    "while",
    "loop",
    "in",
    "return",
    "break",
    "continue",
    "move",
    "async",
    "await",
    "unsafe",
    "extern",
    "where",
    "as",
    "ref",
    "self",
    "Self",
    "crate",
    "super",
    "dyn",
    "static",
    "type",
    "macro_rules",
    "true",
    "false",
];

/// Number suffixes after the digits: `u32`, `_i64`, `f64`, `usize`...
const SUFFIXES: &[&str] = &[
    "i8", "i16", "i32", "i64", "i128", "isize", "u8", "u16", "u32", "u64", "u128", "usize", "f8",
    "f16", "f32", "f64", "f128", "fsize",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Plain,
    Comment,
    Str,
    Lifetime,
    Keyword,
    Number,
}

impl Kind {
    /// CSS class from the original stylesheet (`.c`, `.s`, `.l`, `.k`, `.n`).
    pub fn class(self) -> &'static str {
        match self {
            Kind::Plain => "",
            Kind::Comment => "c",
            Kind::Str => "s",
            Kind::Lifetime => "l",
            Kind::Keyword => "k",
            Kind::Number => "n",
        }
    }
}

/// `'a` ties the pieces to the text they were cut from: no copies are made, and
/// the compiler guarantees the text outlives the tokens.
pub type Token<'a> = (Kind, &'a str);

fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// Byte length of a run of word characters at the start of `s`.
fn word_len(s: &str) -> usize {
    s.find(|c| !is_word(c)).unwrap_or(s.len())
}

/// `//` comment up to the end of the line (the newline is not included).
fn line_end(s: &str) -> usize {
    s.find('\n').unwrap_or(s.len())
}

/// `"..."` on one line, with `\x` escapes. `None` if it never closes.
fn string_len(s: &str) -> Option<usize> {
    let mut chars = s.char_indices().skip(1);
    while let Some((i, c)) = chars.next() {
        match c {
            '"' => return Some(i + 1),
            '\n' => return None,
            '\\' => {
                // The escaped character is consumed too, but not a newline.
                let (_, e) = chars.next()?;
                if e == '\n' {
                    return None;
                }
            }
            _ => {}
        }
    }
    None
}

/// `'x'` or `'\n'` (a char literal) at the start of `s`, not followed by a word.
fn char_len(s: &str) -> Option<usize> {
    let mut chars = s.char_indices().skip(1);
    match chars.next()?.1 {
        '\n' | '\'' => return None,
        // An escape takes one more character (but not a newline).
        '\\' if chars.next()?.1 == '\n' => return None,
        _ => {}
    }
    let (i, close) = chars.next()?;
    if close != '\'' {
        return None;
    }
    let end = i + 1;
    s[end..]
        .chars()
        .next()
        .is_none_or(|c| !is_word(c))
        .then_some(end)
}

/// `'name` (a lifetime): `'` plus lowercase letters or `_`, then a word boundary.
fn lifetime_len(s: &str) -> Option<usize> {
    let body = s.strip_prefix('\'')?;
    let n = body
        .find(|c: char| !(c.is_ascii_lowercase() || c == '_'))
        .unwrap_or(body.len());
    if n == 0 || body[n..].chars().next().is_some_and(is_word) {
        return None;
    }
    Some(1 + n)
}

/// Number at the start of `s`: digits and `_`, optional `.digits`, optional suffix.
/// `rust` allows `_` and suffixes. Must end at a word boundary.
fn number_len(s: &str, rust: bool) -> Option<usize> {
    let digits = |t: &str| {
        t.find(|c: char| !(c.is_ascii_digit() || (rust && c == '_')))
            .unwrap_or(t.len())
    };
    let mut end = digits(s);
    if end == 0 {
        return None;
    }
    if let Some(frac) = s[end..].strip_prefix('.') {
        let n = frac
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(frac.len());
        if n > 0 {
            end += 1 + n;
        }
    }
    if rust {
        let rest = &s[end..];
        let rest_no_us = rest.strip_prefix('_').unwrap_or(rest);
        if let Some(suffix) = SUFFIXES.iter().find(|x| {
            rest_no_us.starts_with(**x)
                && rest_no_us[x.len()..]
                    .chars()
                    .next()
                    .is_none_or(|c| !is_word(c))
        }) {
            end = s.len() - rest_no_us.len() + suffix.len();
        }
    }
    s[end..]
        .chars()
        .next()
        .is_none_or(|c| !is_word(c))
        .then_some(end)
}

/// Splits `code` into highlighted pieces. `lang == "rust"` highlights keywords,
/// lifetimes and number suffixes; any other language only comments, strings
/// and numbers. Joining all the pieces gives back exactly `code`.
pub fn tokenize<'a>(code: &'a str, lang: &str) -> Vec<Token<'a>> {
    let rust = lang == "rust";
    let mut out: Vec<Token<'a>> = Vec::new();
    let mut plain_from = 0; // start of the pending plain text
    let mut i = 0;
    while i < code.len() {
        let rest = &code[i..];
        let Some(c) = rest.chars().next() else { break };
        // `//` starts a comment in every language; `#` only outside Rust (shell,
        // TOML), except C/C++ directives such as `#include`.
        let hash_comment = !rust
            && c == '#'
            && !rest[1..].starts_with("include")
            && !rest[1..].starts_with("define");
        let found: Option<(Kind, usize)> = if rest.starts_with("//") || hash_comment {
            Some((Kind::Comment, line_end(rest)))
        } else if c == '"' {
            string_len(rest).map(|n| (Kind::Str, n))
        } else if rust && c == '\'' {
            char_len(rest)
                .map(|n| (Kind::Str, n))
                .or_else(|| lifetime_len(rest).map(|n| (Kind::Lifetime, n)))
        } else if is_word(c) {
            // A whole word is decided at once: keyword, number or plain text.
            let w = word_len(rest);
            let kind = if rust && KEYWORDS.contains(&&rest[..w]) {
                Some((Kind::Keyword, w))
            } else if c.is_ascii_digit() {
                number_len(rest, rust).map(|n| (Kind::Number, n))
            } else {
                None
            };
            // No match: skip the whole word so its inner letters are not retried.
            if kind.is_none() {
                i += w.max(1);
                continue;
            }
            kind
        } else {
            None
        };
        match found {
            Some((kind, len)) => {
                if plain_from < i {
                    out.push((Kind::Plain, &code[plain_from..i]));
                }
                out.push((kind, &rest[..len]));
                i += len;
                plain_from = i;
            }
            None => i += c.len_utf8(),
        }
    }
    if plain_from < code.len() {
        out.push((Kind::Plain, &code[plain_from..]));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds<'a>(code: &'a str, lang: &str) -> Vec<Token<'a>> {
        tokenize(code, lang)
            .into_iter()
            .filter(|(k, _)| *k != Kind::Plain)
            .collect()
    }

    #[test]
    fn joining_the_tokens_gives_back_the_text() {
        let code = "fn main() { let x = 5u32; // hi\n let s = \"a\\\"b\"; 'a' 'static é }";
        let joined: String = tokenize(code, "rust").into_iter().map(|(_, t)| t).collect();
        assert_eq!(joined, code);
    }

    #[test]
    fn keywords_need_whole_words() {
        assert_eq!(
            kinds("let letter = fn_x;", "rust"),
            vec![(Kind::Keyword, "let")]
        );
    }

    #[test]
    fn comment_goes_to_the_end_of_the_line() {
        assert_eq!(
            kinds("let a; // let b\nlet c;", "rust"),
            vec![
                (Kind::Keyword, "let"),
                (Kind::Comment, "// let b"),
                (Kind::Keyword, "let")
            ]
        );
    }

    #[test]
    fn strings_with_escapes_and_unclosed_strings() {
        assert_eq!(kinds(r#""a\"b" x"#, "rust"), vec![(Kind::Str, r#""a\"b""#)]);
        assert!(kinds("\"abierto\nfin", "rust").is_empty());
    }

    #[test]
    fn char_literal_versus_lifetime() {
        assert_eq!(
            kinds("'x' '\\n' 'a 'static", "rust"),
            vec![
                (Kind::Str, "'x'"),
                (Kind::Str, "'\\n'"),
                (Kind::Lifetime, "'a"),
                (Kind::Lifetime, "'static"),
            ]
        );
    }

    #[test]
    fn numbers_with_suffixes_ranges_and_words() {
        assert_eq!(
            kinds("1_000u64 3.14f32 0..5 x1 0x2F 10", "rust"),
            vec![
                (Kind::Number, "1_000u64"),
                (Kind::Number, "3.14f32"),
                (Kind::Number, "0"),
                (Kind::Number, "5"),
                (Kind::Number, "10"),
            ]
        );
    }

    #[test]
    fn other_languages_only_get_comments_strings_and_numbers() {
        assert_eq!(
            kinds("let x = 1; # note", "sh"),
            vec![(Kind::Number, "1"), (Kind::Comment, "# note")]
        );
        assert_eq!(
            kinds("#include <x>\nint a = 2; // c", "cpp"),
            vec![(Kind::Number, "2"), (Kind::Comment, "// c")]
        );
    }
}
