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
}

impl Default for Progress {
    fn default() -> Self {
        Self {
            lang: Lang::Es,
            done: BTreeSet::new(),
            prio: BTreeSet::new(),
            weeks: BTreeSet::new(),
            cpp: true,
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

    /// Toggles priority. A priority term cannot be archived at the same time.
    pub fn toggle_prio(&mut self, term: &str) {
        if !self.prio.remove(term) {
            self.prio.insert(term.to_string());
            self.done.remove(term);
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
}
