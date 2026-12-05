//! Quiz logic: choosing questions, masking definitions and scoring.
//! Pure Rust (no browser), so it is tested with `cargo test`.
//!
//! Questions refer to glossary entries by **index** (`usize`) instead of
//! holding copies or references: cheap to copy, no lifetimes, no `clone()`.

use crate::model::GlossEntry;
use crate::storage::Progress;

/// Small pseudo-random generator (xorshift64*). The app seeds it from the
/// clock; tests seed it with a fixed number, so they are repeatable.
/// Alternative: the `rand` crate, which on wasm also needs `getrandom` with the
/// `wasm_js` feature. Not worth a dependency for shuffling 4 options.
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        // xorshift gets stuck at 0, so force at least one bit.
        Self(seed | 1)
    }

    fn next_u64(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// A number in `0..n`. `n` must be greater than 0.
    fn below(&mut self, n: usize) -> usize {
        (self.next_u64() % n as u64) as usize
    }

    /// Fisher-Yates shuffle, in place.
    pub fn shuffle<T>(&mut self, items: &mut [T]) {
        for i in (1..items.len()).rev() {
            items.swap(i, self.below(i + 1));
        }
    }
}

/// Which terms can be asked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pool {
    Pending,
    Prio,
    All,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    pub pool: Pool,
    /// `None` means every category.
    pub cat: Option<String>,
    pub len: usize,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            pool: Pool::Pending,
            cat: None,
            len: 10,
        }
    }
}

/// Indices of the entries that can be asked with these settings.
pub fn pool_indices(
    entries: &[GlossEntry],
    progress: &Progress,
    pool: Pool,
    cat: Option<&str>,
) -> Vec<usize> {
    entries
        .iter()
        .enumerate()
        .filter(|(_, e)| match pool {
            Pool::Pending => !progress.done.contains(&e.term),
            Pool::Prio => progress.prio.contains(&e.term),
            Pool::All => true,
        })
        .filter(|(_, e)| cat.is_none_or(|c| e.cat == c))
        .map(|(i, _)| i)
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Question {
    /// Index of the entry whose definition is shown.
    pub answer: usize,
    /// Four entry indices (the answer and 3 distractors), shuffled.
    pub options: Vec<usize>,
}

/// Builds the questions. Priority terms are 3 times more likely to be picked.
pub fn build_questions(
    entries: &[GlossEntry],
    progress: &Progress,
    settings: &Settings,
    rng: &mut Rng,
) -> Vec<Question> {
    let pool = pool_indices(entries, progress, settings.pool, settings.cat.as_deref());
    let want = settings.len.min(pool.len());

    let mut weighted: Vec<usize> = pool
        .iter()
        .flat_map(|&i| {
            let weight = if progress.prio.contains(&entries[i].term) {
                3
            } else {
                1
            };
            std::iter::repeat_n(i, weight)
        })
        .collect();
    rng.shuffle(&mut weighted);

    // Keep the first appearance of each entry until we have enough.
    let mut picked: Vec<usize> = Vec::with_capacity(want);
    for i in weighted {
        if picked.len() == want {
            break;
        }
        if !picked.contains(&i) {
            picked.push(i);
        }
    }

    picked
        .into_iter()
        .map(|a| {
            // Distractors: same category first (harder), then any other.
            let mut same: Vec<usize> = (0..entries.len())
                .filter(|&i| i != a && entries[i].cat == entries[a].cat)
                .collect();
            let mut other: Vec<usize> = (0..entries.len())
                .filter(|&i| entries[i].cat != entries[a].cat)
                .collect();
            rng.shuffle(&mut same);
            rng.shuffle(&mut other);
            let mut options: Vec<usize> = same.into_iter().chain(other).take(3).collect();
            options.push(a);
            rng.shuffle(&mut options);
            Question { answer: a, options }
        })
        .collect()
}

fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// Replaces every whole-word, case-insensitive occurrence of `pat` with `____`.
fn mask_one(text: &str, pat: &str) -> String {
    let t: Vec<char> = text.chars().collect();
    let p: Vec<char> = pat.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < t.len() {
        let end = i + p.len();
        let hit = !p.is_empty()
            && end <= t.len()
            && t[i..end].iter().zip(&p).all(|(a, b)| a.eq_ignore_ascii_case(b))
            // Not glued to a word on the left (a preceding `+` also blocks it)...
            && (i == 0 || !(is_word(t[i - 1]) || t[i - 1] == '+'))
            // ...nor on the right.
            && (end == t.len() || !is_word(t[end]));
        if hit {
            out.push_str("____");
            i = end;
        } else {
            out.push(t[i]);
            i += 1;
        }
    }
    out
}

/// Hides the term (and each part of `"A / B"` terms) inside its definition,
/// so the definition does not give the answer away.
pub fn mask_definition(term: &str, definition: &str) -> String {
    std::iter::once(term)
        .chain(term.split(" / ").filter(|p| p.chars().count() >= 3))
        .fold(definition.to_string(), |text, pat| mask_one(&text, pat))
}

/// One run of the quiz.
#[derive(Debug, Clone)]
pub struct Session {
    pub questions: Vec<Question>,
    pub index: usize,
    pub score: usize,
    pub streak: usize,
    pub best: usize,
    /// The option chosen for the current question, once answered.
    pub chosen: Option<usize>,
    /// Entry indices answered wrongly.
    pub missed: Vec<usize>,
}

impl Session {
    pub fn new(questions: Vec<Question>) -> Self {
        Self {
            questions,
            index: 0,
            score: 0,
            streak: 0,
            best: 0,
            chosen: None,
            missed: Vec::new(),
        }
    }

    pub fn is_finished(&self) -> bool {
        self.index >= self.questions.len()
    }

    pub fn current(&self) -> Option<&Question> {
        self.questions.get(self.index)
    }

    /// Registers the chosen entry. Ignored if already answered or finished.
    pub fn answer(&mut self, chosen: usize) {
        if self.chosen.is_some() {
            return;
        }
        let Some(answer) = self.current().map(|q| q.answer) else {
            return;
        };
        self.chosen = Some(chosen);
        if chosen == answer {
            self.score += 1;
            self.streak += 1;
            self.best = self.best.max(self.streak);
        } else {
            self.streak = 0;
            self.missed.push(answer);
        }
    }

    /// Moves on, only after the current question was answered.
    pub fn next(&mut self) {
        if self.chosen.take().is_some() {
            self.index += 1;
        }
    }

    /// Score as a whole percentage (0 when there are no questions).
    pub fn percent(&self) -> usize {
        if self.questions.is_empty() {
            0
        } else {
            (self.score * 100 + self.questions.len() / 2) / self.questions.len()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Glossary;

    // `unwrap`/`expect` are fine in tests: a panic is the failure signal.
    fn glossary() -> Glossary {
        Glossary::bundled().expect("glossary must parse")
    }

    #[test]
    fn same_seed_gives_same_shuffle() {
        let (mut a, mut b) = ((0..20).collect::<Vec<_>>(), (0..20).collect::<Vec<_>>());
        Rng::new(7).shuffle(&mut a);
        Rng::new(7).shuffle(&mut b);
        assert_eq!(a, b);
        assert_ne!(a, (0..20).collect::<Vec<_>>());
    }

    #[test]
    fn masks_whole_words_ignoring_case() {
        assert_eq!(
            mask_definition("Pin", "Pin fija; pin no. Pinned sí queda."),
            "____ fija; ____ no. Pinned sí queda."
        );
    }

    #[test]
    fn masks_each_part_of_a_compound_term() {
        assert_eq!(
            mask_definition("unwrap / expect", "unwrap y expect hacen panic."),
            "____ y ____ hacen panic."
        );
    }

    #[test]
    fn plus_before_the_term_blocks_the_mask() {
        assert_eq!(mask_definition("Box", "C++Box y Box"), "C++Box y ____");
    }

    #[test]
    fn pool_respects_status_and_category() {
        let g = glossary();
        let mut p = Progress::default();
        let all = pool_indices(&g.entries, &p, Pool::All, None);
        assert_eq!(all.len(), g.entries.len());
        p.toggle_done(&g.entries[0].term);
        p.toggle_prio(&g.entries[1].term);
        assert_eq!(
            pool_indices(&g.entries, &p, Pool::Pending, None).len(),
            all.len() - 1
        );
        assert_eq!(pool_indices(&g.entries, &p, Pool::Prio, None), vec![1]);
        let cat = g.entries[2].cat.as_str();
        let in_cat = pool_indices(&g.entries, &p, Pool::All, Some(cat));
        assert!(in_cat.iter().all(|&i| g.entries[i].cat == cat));
    }

    #[test]
    fn questions_have_four_distinct_options_with_the_answer() {
        let g = glossary();
        let s = Settings {
            len: 20,
            ..Settings::default()
        };
        let qs = build_questions(&g.entries, &Progress::default(), &s, &mut Rng::new(42));
        assert_eq!(qs.len(), 20);
        let mut answers: Vec<_> = qs.iter().map(|q| q.answer).collect();
        answers.sort_unstable();
        answers.dedup();
        assert_eq!(answers.len(), 20, "no repeated question");
        for q in &qs {
            let mut o = q.options.clone();
            o.sort_unstable();
            o.dedup();
            assert_eq!(o.len(), 4);
            assert!(q.options.contains(&q.answer));
        }
    }

    #[test]
    fn length_is_capped_by_the_pool() {
        let g = glossary();
        let mut p = Progress::default();
        p.toggle_prio(&g.entries[0].term);
        p.toggle_prio(&g.entries[1].term);
        let s = Settings {
            pool: Pool::Prio,
            ..Settings::default()
        };
        let qs = build_questions(&g.entries, &p, &s, &mut Rng::new(1));
        assert_eq!(qs.len(), 2);
    }

    #[test]
    fn session_scores_streaks_and_misses() {
        let q = |a| Question {
            answer: a,
            options: vec![0, 1, 2, 3],
        };
        let mut s = Session::new(vec![q(0), q(1), q(2)]);
        s.next(); // ignored: nothing answered yet
        assert_eq!(s.index, 0);
        s.answer(0);
        s.answer(3); // ignored: already answered
        assert_eq!((s.score, s.streak), (1, 1));
        s.next();
        s.answer(0); // wrong, the answer is 1
        assert_eq!((s.score, s.streak, s.best), (1, 0, 1));
        assert_eq!(s.missed, vec![1]);
        s.next();
        s.answer(2);
        s.next();
        assert!(s.is_finished());
        assert_eq!((s.score, s.percent()), (2, 67));
    }
}
