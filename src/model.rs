//! Data types for the content. Pure logic: no browser needed to test it.

use serde::Deserialize;

/// UI language. A closed set of options is an `enum` in Rust (a `string` in JS).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Es,
    En,
}

impl Localized {
    pub fn get(&self, lang: Lang) -> &str {
        match lang {
            Lang::Es => &self.es,
            Lang::En => &self.en,
        }
    }
}

impl GlossEntry {
    /// The definition in the chosen language.
    pub fn definition(&self, lang: Lang) -> &str {
        match lang {
            Lang::Es => &self.es,
            Lang::En => &self.en,
        }
    }
}

/// Text in both supported languages.
#[derive(Debug, Clone, Deserialize)]
pub struct Localized {
    pub es: String,
    pub en: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GlossCategory {
    pub id: String,
    pub color: String,
    pub name: Localized,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GlossEntry {
    pub term: String,
    pub cat: String,
    pub es: String,
    pub en: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Glossary {
    pub categories: Vec<GlossCategory>,
    pub entries: Vec<GlossEntry>,
}

impl Glossary {
    /// Parses the glossary from JSON text. Returns `Err` if the shape is wrong.
    pub fn from_json(text: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(text)
    }

    /// The glossary bundled into the binary at compile time.
    pub fn bundled() -> Result<Self, serde_json::Error> {
        Self::from_json(include_str!("../data/glossary.json"))
    }
}

/// Entries matching an optional category and a search text (in the term or
/// in the definition of the chosen language), sorted by term, case-insensitive.
pub fn filter_entries<'a>(
    entries: &'a [GlossEntry],
    cat: Option<&str>,
    query: &str,
    lang: Lang,
) -> Vec<&'a GlossEntry> {
    let q = query.trim().to_lowercase();
    let mut found: Vec<&GlossEntry> = entries
        .iter()
        .filter(|e| cat.is_none_or(|c| e.cat == c))
        .filter(|e| {
            q.is_empty()
                || e.term.to_lowercase().contains(&q)
                || e.definition(lang).to_lowercase().contains(&q)
        })
        .collect();
    found.sort_by_key(|e| e.term.to_lowercase());
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    // `unwrap`/`expect` are fine in tests: a panic is the failure signal.
    fn glossary() -> Glossary {
        Glossary::bundled().expect("data/glossary.json must parse")
    }

    #[test]
    fn has_expected_size() {
        let g = glossary();
        assert_eq!(g.categories.len(), 9);
        assert_eq!(g.entries.len(), 220);
    }

    #[test]
    fn terms_are_unique() {
        let g = glossary();
        let mut seen = HashSet::new();
        for e in &g.entries {
            assert!(seen.insert(e.term.as_str()), "duplicate term: {}", e.term);
        }
    }

    #[test]
    fn every_entry_points_to_a_known_category() {
        let g = glossary();
        let ids: HashSet<&str> = g.categories.iter().map(|c| c.id.as_str()).collect();
        for e in &g.entries {
            assert!(
                ids.contains(e.cat.as_str()),
                "{}: unknown cat {}",
                e.term,
                e.cat
            );
        }
    }

    #[test]
    fn no_empty_text() {
        let g = glossary();
        for e in &g.entries {
            assert!(!e.term.trim().is_empty());
            assert!(!e.es.trim().is_empty(), "{}: empty es", e.term);
            assert!(!e.en.trim().is_empty(), "{}: empty en", e.term);
        }
    }

    #[test]
    fn malformed_json_is_an_error_not_a_panic() {
        assert!(Glossary::from_json(r#"{"categories": 1}"#).is_err());
    }

    #[test]
    fn filter_by_category_only() {
        let g = glossary();
        let own = filter_entries(&g.entries, Some("own"), "", Lang::Es);
        assert!(!own.is_empty());
        assert!(own.iter().all(|e| e.cat == "own"));
        assert_eq!(filter_entries(&g.entries, None, "", Lang::Es).len(), 220);
    }

    #[test]
    fn filter_by_text_is_case_insensitive_and_trimmed() {
        let g = glossary();
        let hits = filter_entries(&g.entries, None, "  BORROW ", Lang::En);
        assert!(hits.iter().any(|e| e.term == "Borrow checker"));
    }

    #[test]
    fn filter_result_is_sorted_by_term() {
        let g = glossary();
        let hits = filter_entries(&g.entries, None, "", Lang::Es);
        let terms: Vec<String> = hits.iter().map(|e| e.term.to_lowercase()).collect();
        let mut sorted = terms.clone();
        sorted.sort();
        assert_eq!(terms, sorted);
    }

    #[test]
    fn filter_without_matches_is_empty() {
        let g = glossary();
        assert!(filter_entries(&g.entries, None, "zzzzqqq", Lang::Es).is_empty());
    }
}
