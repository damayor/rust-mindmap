//! Saved progress. The state and its rules are pure (tested with `cargo test`);
//! only `load` and `save` touch the browser's `localStorage`.

use std::collections::BTreeSet;

use leptos::prelude::window;
use serde::{Deserialize, Serialize};

use crate::model::Lang;

/// Versioned key. Same key and JSON shape as the JS version of the app, so the
/// progress is shared if both are served from the same origin.
pub const KEY: &str = "rustmap.v1";

/// What the glossary tab shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Pending,
    Prio,
    Done,
    All,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)] // a missing field in the JSON takes its `Default` value
pub struct Progress {
    pub lang: Lang,
    /// Archived terms ("I already know it").
    pub done: BTreeSet<String>,
    /// Priority terms.
    pub prio: BTreeSet<String>,
    /// Route weeks completed (used by a later tab).
    pub weeks: BTreeSet<u32>,
    /// Show the C++ comparison in the syntax tab.
    pub cpp: bool,
    /// Map skills (`Skill::n`) marked as already studied. New in the Rust
    /// version: the JS app does not know this key and keeps it untouched.
    #[serde(rename = "seen")]
    pub skills_seen: BTreeSet<u32>,
    /// Syntax units marked as studied, as `units::unit_key` ("snippet:index").
    #[serde(rename = "synseen")]
    pub syntax_seen: BTreeSet<String>,
}

impl Default for Progress {
    fn default() -> Self {
        Self {
            lang: Lang::Es,
            done: BTreeSet::new(),
            prio: BTreeSet::new(),
            weeks: BTreeSet::new(),
            cpp: true,
            skills_seen: BTreeSet::new(),
            syntax_seen: BTreeSet::new(),
        }
    }
}

impl Progress {
    /// Parses saved text. Missing, empty or corrupt data gives the default
    /// progress instead of an error: the app must always start.
    pub fn from_saved(raw: Option<&str>) -> Self {
        raw.and_then(|text| serde_json::from_str(text).ok())
            .unwrap_or_default()
    }

    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string(self)
    }

    /// Parses a code pasted by the user. Unlike `from_saved`, bad input is an
    /// error, so the app can say that nothing was imported.
    pub fn from_import(text: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(text.trim())
    }

    /// Adds the marks of `other` to this progress and returns how many were
    /// new. It never removes anything: language and the C++ switch stay as they
    /// are, and a term already marked here (priority or archived) is not moved.
    pub fn merge(&mut self, other: Progress) -> usize {
        let before = self.mark_count();
        self.skills_seen.extend(other.skills_seen);
        self.syntax_seen.extend(other.syntax_seen);
        self.weeks.extend(other.weeks);
        for term in other.prio {
            if !self.done.contains(&term) {
                self.prio.insert(term);
            }
        }
        for term in other.done {
            if !self.prio.contains(&term) {
                self.done.insert(term);
            }
        }
        self.mark_count() - before
    }

    fn mark_count(&self) -> usize {
        self.skills_seen.len()
            + self.syntax_seen.len()
            + self.weeks.len()
            + self.prio.len()
            + self.done.len()
    }

    /// Toggles priority. A priority term cannot be archived at the same time.
    pub fn toggle_prio(&mut self, term: &str) {
        if !self.prio.remove(term) {
            self.prio.insert(term.to_string());
            self.done.remove(term);
        }
    }

    /// Marks or unmarks a map skill as studied.
    pub fn toggle_seen(&mut self, skill: u32) {
        if !self.skills_seen.remove(&skill) {
            self.skills_seen.insert(skill);
        }
    }

    /// Marks or unmarks one syntax unit.
    pub fn toggle_unit(&mut self, key: &str) {
        if !self.syntax_seen.remove(key) {
            self.syntax_seen.insert(key.to_string());
        }
    }

    /// Marks every key, or clears them all if they were already all marked.
    pub fn toggle_units(&mut self, keys: &[String]) {
        if keys.iter().all(|k| self.syntax_seen.contains(k)) {
            keys.iter().for_each(|k| {
                self.syntax_seen.remove(k);
            });
        } else {
            self.syntax_seen.extend(keys.iter().cloned());
        }
    }

    /// Marks as priority (never removes it). An archived term is restored.
    pub fn add_prio(&mut self, term: &str) {
        self.prio.insert(term.to_string());
        self.done.remove(term);
    }

    /// Toggles archived. An archived term loses its priority.
    pub fn toggle_done(&mut self, term: &str) {
        if !self.done.remove(term) {
            self.done.insert(term.to_string());
            self.prio.remove(term);
        }
    }

    pub fn matches(&self, term: &str, status: Status) -> bool {
        match status {
            Status::Pending => !self.done.contains(term),
            Status::Prio => self.prio.contains(term),
            Status::Done => self.done.contains(term),
            Status::All => true,
        }
    }
}

/// Reads the progress from `localStorage`. Any failure (private mode, blocked
/// storage) gives the default progress.
pub fn load() -> Progress {
    let raw = window()
        .local_storage()
        .ok()
        .flatten()
        .and_then(|s| s.get_item(KEY).ok().flatten());
    Progress::from_saved(raw.as_deref())
}

/// Saves the progress. Errors are ignored on purpose: losing a save must not
/// break the app (same as the `try/catch` of the JS version).
pub fn save(progress: &Progress) {
    let Ok(json) = progress.to_json() else {
        return;
    };
    if let Some(storage) = window().local_storage().ok().flatten() {
        let _ = storage.set_item(KEY, &json);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_or_corrupt_data_gives_default() {
        assert_eq!(Progress::from_saved(None), Progress::default());
        assert_eq!(Progress::from_saved(Some("not json")), Progress::default());
        assert_eq!(Progress::from_saved(Some("[1,2]")), Progress::default());
    }

    #[test]
    fn partial_data_fills_the_rest_with_defaults() {
        let p = Progress::from_saved(Some(r#"{"lang":"en","prio":["Borrow"]}"#));
        assert_eq!(p.lang, Lang::En);
        assert!(p.prio.contains("Borrow"));
        assert!(p.cpp);
        assert!(p.done.is_empty());
    }

    #[test]
    fn reads_the_shape_written_by_the_js_version() {
        let js = r#"{"lang":"es","done":["Trait"],"prio":["Pin"],"weeks":[1,2],"cpp":false}"#;
        let p = Progress::from_saved(Some(js));
        assert!(p.done.contains("Trait") && p.prio.contains("Pin"));
        assert_eq!(p.weeks.len(), 2);
        assert!(!p.cpp);
    }

    #[test]
    fn json_round_trip() {
        let mut p = Progress::default();
        p.toggle_prio("Pin");
        p.lang = Lang::En;
        let json = p.to_json().expect("serializes");
        assert_eq!(Progress::from_saved(Some(&json)), p);
    }

    #[test]
    fn prio_and_done_are_mutually_exclusive() {
        let mut p = Progress::default();
        p.toggle_prio("Pin");
        p.toggle_done("Pin");
        assert!(p.done.contains("Pin") && !p.prio.contains("Pin"));
        p.toggle_prio("Pin");
        assert!(p.prio.contains("Pin") && !p.done.contains("Pin"));
    }

    #[test]
    fn toggling_twice_restores() {
        let mut p = Progress::default();
        p.toggle_done("Pin");
        p.toggle_done("Pin");
        assert_eq!(p, Progress::default());
    }

    #[test]
    fn status_filter() {
        let mut p = Progress::default();
        p.toggle_prio("A");
        p.toggle_done("B");
        assert!(p.matches("A", Status::Pending) && p.matches("C", Status::Pending));
        assert!(!p.matches("B", Status::Pending));
        assert!(p.matches("A", Status::Prio) && !p.matches("C", Status::Prio));
        assert!(p.matches("B", Status::Done));
        assert!(p.matches("C", Status::All));
    }

    #[test]
    fn seen_skills_toggle_and_are_saved_under_seen() {
        let mut p = Progress::default();
        p.toggle_seen(3);
        p.toggle_seen(7);
        p.toggle_seen(3);
        assert_eq!(p.skills_seen.iter().copied().collect::<Vec<_>>(), vec![7]);
        let json = p.to_json().expect("progress serializes");
        assert!(json.contains(r#""seen":[7]"#));
        assert_eq!(Progress::from_saved(Some(&json)), p);
    }

    #[test]
    fn old_saves_without_seen_still_load() {
        let old = r#"{"lang":"en","done":["Trait"]}"#;
        let p = Progress::from_saved(Some(old));
        assert!(p.skills_seen.is_empty() && p.done.contains("Trait"));
    }

    #[test]
    fn importing_an_empty_progress_removes_nothing() {
        let mut p = Progress::default();
        p.toggle_unit("flow:0");
        p.toggle_seen(3);
        p.toggle_done("Pin");
        let before = p.clone();
        assert_eq!(p.merge(Progress::default()), 0);
        assert_eq!(p, before);
    }

    #[test]
    fn merge_adds_marks_and_keeps_local_choices() {
        let mut local = Progress::default();
        local.toggle_unit("flow:0");
        local.toggle_done("Pin");
        local.toggle_prio("Box");
        let other = Progress::from_import(
            r#" {"lang":"en","cpp":false,"synseen":["flow:0","flow:1"],
                 "seen":[2],"weeks":[1],"done":["Box","Trait"],"prio":["Pin"]} "#,
        )
        .expect("valid code");
        assert_eq!(local.merge(other), 4); // flow:1, seen 2, week 1, Trait
        assert_eq!(local.syntax_seen.len(), 2);
        assert!(local.done.contains("Pin") && !local.prio.contains("Pin"));
        assert!(local.prio.contains("Box") && !local.done.contains("Box"));
        assert!(local.lang == Lang::Es && local.cpp);
    }

    #[test]
    fn invalid_code_is_an_error() {
        assert!(Progress::from_import("").is_err());
        assert!(Progress::from_import(r#"{"synseen":["flow:0""#).is_err());
    }

    #[test]
    fn syntax_units_toggle_one_or_all() {
        let mut p = Progress::default();
        let keys = vec!["flow:0".to_string(), "flow:1".to_string()];
        p.toggle_unit("flow:0");
        p.toggle_units(&keys); // one was marked, so this marks the rest
        assert_eq!(p.syntax_seen.len(), 2);
        p.toggle_units(&keys); // all marked, so this clears them
        assert!(p.syntax_seen.is_empty());
        p.toggle_unit("flow:1");
        let json = p.to_json().expect("progress serializes");
        assert!(json.contains(r#""synseen":["flow:1"]"#));
        assert_eq!(Progress::from_saved(Some(&json)), p);
    }
}
