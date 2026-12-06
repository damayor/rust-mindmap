//! Data types for the content. Pure logic: no browser needed to test it.

use serde::{Deserialize, Serialize};

/// UI language. A closed set of options is an `enum` in Rust (a `string` in JS).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")] // Lang::Es <-> "es"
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

/// A list of strings in both supported languages (study points, goals...).
#[derive(Debug, Clone, Deserialize)]
pub struct LocalizedList {
    pub es: Vec<String>,
    pub en: Vec<String>,
}

impl LocalizedList {
    pub fn get(&self, lang: Lang) -> &[String] {
        match lang {
            Lang::Es => &self.es,
            Lang::En => &self.en,
        }
    }
}

/// Parses any bundled JSON file into `T`. Generic: one function, many types
/// (like a C++ template, but checked against the `DeserializeOwned` bound).
fn parse<T: serde::de::DeserializeOwned>(text: &str) -> Result<T, serde_json::Error> {
    serde_json::from_str(text)
}

// ---------- skills.json ----------

/// One of the four branches of the mind map.
#[derive(Debug, Clone, Deserialize)]
pub struct SkillCategory {
    pub id: String,
    pub color: String,
    pub name: Localized,
    /// Label broken into lines for the SVG map.
    pub lines: LocalizedList,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Skill {
    pub n: u32,
    pub cat: String,
    pub name: Localized,
    pub summary: Localized,
    pub study: LocalizedList,
    /// Glossary terms linked from this skill (same text in both languages).
    pub terms: Vec<String>,
    /// "Para ti" note. Three skills in the original do not have one.
    #[serde(default)]
    pub david: Option<Localized>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Skills {
    pub categories: Vec<SkillCategory>,
    pub skills: Vec<Skill>,
}

impl Skills {
    pub fn bundled() -> Result<Self, serde_json::Error> {
        parse(include_str!("../data/skills.json"))
    }
}

// ---------- syntax.json ----------

#[derive(Debug, Clone, Deserialize)]
pub struct SyntaxGroup {
    pub id: String,
    pub color: String,
    pub name: Localized,
}

/// Whether a snippet is checked as a whole file or wrapped in `main`.
/// `Option<CheckMode>` in the snippet replaces the `null` of the JSON.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CheckMode {
    File,
    Main,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Snippet {
    pub id: String,
    pub group: String,
    pub title: Localized,
    /// Highlighting language: rust, sh, toml or ts.
    pub lang: String,
    pub code: String,
    pub note: Localized,
    /// C++ equivalent; empty when there is none.
    pub cpp: String,
    pub check: Option<CheckMode>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Syntax {
    pub groups: Vec<SyntaxGroup>,
    pub snippets: Vec<Snippet>,
}

impl Syntax {
    pub fn bundled() -> Result<Self, serde_json::Error> {
        parse(include_str!("../data/syntax.json"))
    }
}

// ---------- bridge.json ----------

/// One row of the C++ to Rust table.
#[derive(Debug, Clone, Deserialize)]
pub struct BridgeRow {
    pub cpp: String,
    pub rust: String,
    pub es: String,
    pub en: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Bridge {
    pub rows: Vec<BridgeRow>,
}

impl Bridge {
    pub fn bundled() -> Result<Self, serde_json::Error> {
        parse(include_str!("../data/bridge.json"))
    }
}

// ---------- route.json ----------

#[derive(Debug, Clone, Deserialize)]
pub struct Resource {
    pub id: String,
    pub name: String,
    pub url: String,
    pub desc: Localized,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ResourceGroup {
    pub title: Localized,
    /// Ids into `Route::resources`.
    pub ids: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Week {
    pub week: u32,
    /// Skill numbers (`Skill::n`).
    pub skills: Vec<u32>,
    pub title: Localized,
    pub goals: LocalizedList,
    /// Ids into `Route::resources`.
    pub resources: Vec<String>,
    pub project: Localized,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Route {
    pub resources: Vec<Resource>,
    pub groups: Vec<ResourceGroup>,
    pub weeks: Vec<Week>,
}

impl Route {
    pub fn bundled() -> Result<Self, serde_json::Error> {
        parse(include_str!("../data/route.json"))
    }
}

// ---------- ui.json ----------

/// Interface strings: the same keys in each language.
#[derive(Debug, Clone, Deserialize)]
pub struct UiTexts {
    pub es: std::collections::HashMap<String, String>,
    pub en: std::collections::HashMap<String, String>,
}

impl UiTexts {
    pub fn bundled() -> Result<Self, serde_json::Error> {
        parse(include_str!("../data/ui.json"))
    }

    /// The text for `key`, or `None` if the key does not exist.
    pub fn get(&self, lang: Lang, key: &str) -> Option<&str> {
        let map = match lang {
            Lang::Es => &self.es,
            Lang::En => &self.en,
        };
        map.get(key).map(String::as_str)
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

/// Snippets of an optional group whose title, code or note (in the chosen
/// language) contain the search text. Keeps the original order.
pub fn filter_snippets<'a>(
    snippets: &'a [Snippet],
    group: Option<&str>,
    query: &str,
    lang: Lang,
) -> Vec<&'a Snippet> {
    let q = query.trim().to_lowercase();
    snippets
        .iter()
        .filter(|s| group.is_none_or(|g| s.group == g))
        .filter(|s| {
            q.is_empty()
                || s.title.get(lang).to_lowercase().contains(&q)
                || s.code.to_lowercase().contains(&q)
                || s.note.get(lang).to_lowercase().contains(&q)
        })
        .collect()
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
    fn skills_are_consistent() {
        let g = glossary();
        let s = Skills::bundled().expect("skills.json must parse");
        assert_eq!(s.categories.len(), 4);
        assert_eq!(s.skills.len(), 24);
        let cats: HashSet<&str> = s.categories.iter().map(|c| c.id.as_str()).collect();
        let terms: HashSet<&str> = g.entries.iter().map(|e| e.term.as_str()).collect();
        let mut numbers = HashSet::new();
        for sk in &s.skills {
            assert!(numbers.insert(sk.n), "duplicate skill number {}", sk.n);
            assert!(cats.contains(sk.cat.as_str()), "skill {}: bad cat", sk.n);
            assert_eq!(sk.study.es.len(), sk.study.en.len(), "skill {}", sk.n);
            for t in &sk.terms {
                assert!(
                    terms.contains(t.as_str()),
                    "skill {}: unknown term {t}",
                    sk.n
                );
            }
        }
        assert_eq!(s.skills.iter().filter(|k| k.david.is_none()).count(), 3);
    }

    #[test]
    fn syntax_is_consistent() {
        let s = Syntax::bundled().expect("syntax.json must parse");
        assert_eq!(s.groups.len(), 9);
        assert_eq!(s.snippets.len(), 32);
        let groups: HashSet<&str> = s.groups.iter().map(|g| g.id.as_str()).collect();
        let mut ids = HashSet::new();
        for sn in &s.snippets {
            assert!(ids.insert(sn.id.as_str()), "duplicate snippet {}", sn.id);
            assert!(groups.contains(sn.group.as_str()), "{}: bad group", sn.id);
            assert!(!sn.code.trim().is_empty(), "{}: empty code", sn.id);
        }
    }

    #[test]
    fn bridge_has_no_empty_cells() {
        let b = Bridge::bundled().expect("bridge.json must parse");
        assert_eq!(b.rows.len(), 38);
        for r in &b.rows {
            assert!(
                ![&r.cpp, &r.rust, &r.es, &r.en]
                    .iter()
                    .any(|c| c.trim().is_empty())
            );
        }
    }

    #[test]
    fn route_points_to_existing_skills_and_resources() {
        let s = Skills::bundled().expect("skills.json must parse");
        let r = Route::bundled().expect("route.json must parse");
        assert_eq!(r.resources.len(), 16);
        assert_eq!(r.weeks.len(), 6);
        let res: HashSet<&str> = r.resources.iter().map(|x| x.id.as_str()).collect();
        let nums: HashSet<u32> = s.skills.iter().map(|k| k.n).collect();
        for id in r.groups.iter().flat_map(|g| &g.ids) {
            assert!(res.contains(id.as_str()), "group: unknown resource {id}");
        }
        for w in &r.weeks {
            assert_eq!(w.goals.es.len(), w.goals.en.len(), "week {}", w.week);
            for id in &w.resources {
                assert!(res.contains(id.as_str()), "week {}: unknown {id}", w.week);
            }
            for n in &w.skills {
                assert!(nums.contains(n), "week {}: unknown skill {n}", w.week);
            }
        }
    }

    #[test]
    fn ui_languages_have_the_same_keys() {
        let u = UiTexts::bundled().expect("ui.json must parse");
        assert_eq!(u.es.len(), 94);
        let es: HashSet<&String> = u.es.keys().collect();
        let en: HashSet<&String> = u.en.keys().collect();
        assert_eq!(es, en);
        assert_eq!(u.get(Lang::Es, "tabGl"), Some("Glosario"));
        assert_eq!(u.get(Lang::Es, "no-such-key"), None);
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

    #[test]
    fn snippet_filter_by_group_and_text() {
        let y = Syntax::bundled().expect("syntax must parse");
        let all = filter_snippets(&y.snippets, None, "", Lang::En);
        assert_eq!(all.len(), y.snippets.len());
        let group = y.groups[0].id.as_str();
        let in_group = filter_snippets(&y.snippets, Some(group), "", Lang::En);
        assert!(!in_group.is_empty() && in_group.iter().all(|s| s.group == group));
        // Case-insensitive, and it also searches inside the code.
        let found = filter_snippets(&y.snippets, None, "  FN MAIN ", Lang::En);
        assert!(!found.is_empty() && found.len() < all.len());
        assert!(filter_snippets(&y.snippets, None, "zzzz-no-existe", Lang::Es).is_empty());
    }
}
