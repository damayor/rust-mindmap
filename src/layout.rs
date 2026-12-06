//! Mind-map layout as a pure function: data in, coordinates out.
//! No Leptos and no browser, so the geometry is tested with `cargo test`.
//! Same numbers as the JS version (`buildMap` in `reference/rust-mapa.html`).

use crate::model::{Lang, Skill, SkillCategory};

/// Size of the SVG drawing (its `viewBox`).
pub const WIDTH: f64 = 1300.0;
pub const HEIGHT: f64 = 1000.0;
/// Center of the map.
pub const CENTER: Point = Point { x: 650.0, y: 500.0 };

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

/// Where a branch sits: its circle and the direction (degrees) its skills fan out to.
struct BranchSpot {
    at: Point,
    out_deg: f64,
}

/// Fixed position of each branch, by category id. `None` for an unknown id.
fn branch_spot(id: &str) -> Option<BranchSpot> {
    let (x, y, out_deg) = match id {
        "lang" => (380.0, 270.0, 225.0),
        "own" => (920.0, 270.0, 315.0),
        "rob" => (380.0, 730.0, 135.0),
        "eco" => (920.0, 730.0, 45.0),
        _ => return None,
    };
    Some(BranchSpot {
        at: Point { x, y },
        out_deg,
    })
}

#[derive(Debug, Clone, PartialEq)]
pub struct Branch {
    pub id: String,
    pub at: Point,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Leaf {
    /// Skill number (`Skill::n`).
    pub n: u32,
    /// Category id of the branch it hangs from.
    pub cat: String,
    /// Where the branch circle is (start of the link line).
    pub from: Point,
    pub at: Point,
    /// Label: `true` puts the text to the left of the dot (`text-anchor: end`).
    pub anchor_end: bool,
    pub text_at: Point,
    /// Label broken into lines of at most 19 characters.
    pub lines: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MapLayout {
    pub branches: Vec<Branch>,
    pub leaves: Vec<Leaf>,
}

/// Breaks `text` into lines of at most `max` characters, only between words.
/// A word longer than `max` gets its own line.
pub fn wrap_lines(text: &str, max: usize) -> Vec<String> {
    let mut lines = vec![String::new()];
    for word in text.split(' ') {
        // `lines` always has at least one element, so `last_mut` cannot be `None`.
        let Some(cur) = lines.last_mut() else { break };
        let joined = format!("{cur} {word}").trim().to_string();
        if cur.is_empty() || joined.chars().count() <= max {
            *cur = joined;
        } else {
            lines.push(word.to_string());
        }
    }
    lines
}

/// Computes where every branch and skill goes. Branches without a known
/// position are skipped.
pub fn layout(categories: &[SkillCategory], skills: &[Skill], lang: Lang) -> MapLayout {
    let mut branches = Vec::new();
    let mut leaves = Vec::new();
    for cat in categories {
        let Some(spot) = branch_spot(&cat.id) else {
            continue;
        };
        branches.push(Branch {
            id: cat.id.clone(),
            at: spot.at,
        });
        let list: Vec<&Skill> = skills.iter().filter(|s| s.cat == cat.id).collect();
        let count = list.len();
        let span = 165.0;
        let radius = if count >= 7 { 200.0 } else { 190.0 };
        for (i, skill) in list.into_iter().enumerate() {
            let t = if count == 1 {
                0.0
            } else {
                i as f64 / (count - 1) as f64
            };
            let angle = (spot.out_deg + (t - 0.5) * span).to_radians();
            let (sin, cos) = angle.sin_cos();
            let at = Point {
                x: spot.at.x + radius * cos,
                y: spot.at.y + radius * sin,
            };
            let anchor_end = cos < 0.0;
            let dx = if anchor_end { -15.0 } else { 15.0 };
            let lines = wrap_lines(&format!("{}. {}", skill.n, skill.name.get(lang)), 19);
            let mut dy = 4.0 - (lines.len() as f64 - 1.0) * 7.5;
            if sin.abs() > 0.92 {
                // Near the top or bottom the label moves away from its dot.
                dy += if sin > 0.0 { 14.0 } else { -14.0 };
            }
            leaves.push(Leaf {
                n: skill.n,
                cat: cat.id.clone(),
                from: spot.at,
                at,
                anchor_end,
                text_at: Point {
                    x: at.x + dx,
                    y: at.y + dy,
                },
                lines,
            });
        }
    }
    MapLayout { branches, leaves }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Skills;

    // `expect` is fine in tests: a panic is the failure signal.
    fn data() -> Skills {
        Skills::bundled().expect("skills must parse")
    }

    #[test]
    fn wraps_between_words() {
        assert_eq!(wrap_lines("1. Ownership", 19), vec!["1. Ownership"]);
        assert_eq!(
            wrap_lines("12. Variables, tipos y mutabilidad", 19),
            vec!["12. Variables,", "tipos y mutabilidad"]
        );
    }

    #[test]
    fn a_long_word_gets_its_own_line() {
        assert_eq!(
            wrap_lines("a supercalifragilistico b", 5),
            vec!["a", "supercalifragilistico", "b"]
        );
    }

    #[test]
    fn every_skill_is_placed_once_inside_the_drawing() {
        let d = data();
        let m = layout(&d.categories, &d.skills, Lang::Es);
        assert_eq!(m.branches.len(), d.categories.len());
        assert_eq!(m.leaves.len(), d.skills.len());
        let mut ns: Vec<u32> = m.leaves.iter().map(|l| l.n).collect();
        ns.sort_unstable();
        ns.dedup();
        assert_eq!(ns.len(), d.skills.len(), "no skill drawn twice");
        for l in &m.leaves {
            assert!(
                (0.0..=WIDTH).contains(&l.at.x) && (0.0..=HEIGHT).contains(&l.at.y),
                "skill {} outside",
                l.n
            );
            assert!(!l.lines.is_empty());
        }
    }

    #[test]
    fn text_goes_left_of_the_dot_when_the_skill_is_left_of_its_branch() {
        let d = data();
        let m = layout(&d.categories, &d.skills, Lang::En);
        for l in &m.leaves {
            assert_eq!(l.anchor_end, l.at.x < l.from.x, "skill {}", l.n);
            assert_eq!(l.text_at.x < l.at.x, l.anchor_end, "skill {}", l.n);
        }
    }

    #[test]
    fn an_unknown_category_is_skipped() {
        let d = data();
        let mut cats = d.categories.clone();
        cats[0].id = "zzz".to_string();
        let m = layout(&cats, &d.skills, Lang::Es);
        assert_eq!(m.branches.len(), cats.len() - 1);
    }
}
