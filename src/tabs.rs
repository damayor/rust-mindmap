//! The six top-level tabs. Pure data, no Leptos, so it can be tested with `cargo test`.

/// A tab is one of a fixed set of values: an `enum` says that to the compiler.
/// In TypeScript this would be a union: `type Tab = "map" | "gl" | ...`.
/// `Copy` lets us pass it around by value, like a number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Map,
    Glossary,
    Syntax,
    Bridge,
    Quiz,
    Route,
}

impl Tab {
    /// Display order, same as the original HTML.
    pub const ALL: [Tab; 6] = [
        Tab::Map,
        Tab::Glossary,
        Tab::Syntax,
        Tab::Bridge,
        Tab::Quiz,
        Tab::Route,
    ];

    /// Tabs that already have a real view. The rest show a placeholder.
    pub fn is_implemented(self) -> bool {
        matches!(self, Tab::Map | Tab::Glossary | Tab::Syntax | Tab::Quiz)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_lists_every_tab_once() {
        for (i, a) in Tab::ALL.iter().enumerate() {
            assert!(Tab::ALL[i + 1..].iter().all(|b| a != b));
        }
    }

    #[test]
    fn glossary_is_implemented() {
        assert!(Tab::Glossary.is_implemented());
        assert!(Tab::Quiz.is_implemented());
        assert!(!Tab::Route.is_implemented());
    }
}
