//! The character sets, their lines and their drawings, all built into the program.

use crate::engine::Kind;
use serde::Deserialize;
use std::sync::LazyLock;

/// What the user can choose: id and name. "both" lets the two sets take turns.
pub const CHOICES: [(&str, &str); 3] = [("animals", "Animals"), ("unbreakables", "Superheroes"), ("both", "Both, in turn")];

#[derive(Deserialize)]
pub struct Person {
    pub id: String,
    pub name: String,
    /// eyes, walk, water or stretch, or "any" for all four.
    #[serde(rename = "break")]
    pub kind: String,
    /// Backdrop, its rays or floor, and its dots or lamplight.
    pub colors: [String; 3],
    /// Middle of the face in the 240 x 260 drawing.
    pub face: (f32, f32),
    /// A light backdrop needs dark words.
    pub light: bool,
    pub offer: Vec<String>,
    pub done: Vec<String>,
    pub later: String,
    pub no: String,
}

#[derive(Deserialize)]
struct Set {
    id: String,
    about: String,
    /// Drawn like a comic book, with rays, dots and ink lines.
    comic: bool,
    /// Who looks after which page of the window.
    header: Vec<String>,
    cast: Vec<Person>,
}

#[derive(Deserialize)]
struct Guide {
    eyes: Vec<String>,
    walk: Vec<String>,
    water: Vec<String>,
    stretch: Vec<String>,
}

#[derive(Deserialize)]
struct Book {
    sets: Vec<Set>,
    guide: Guide,
}

static BOOK: LazyLock<Book> = LazyLock::new(|| serde_json::from_str(include_str!("../../story/sets.json")).expect("sets.json"));

fn chosen(set: &str) -> impl Iterator<Item = &'static Set> + '_ {
    BOOK.sets.iter().filter(move |s| set == "both" || s.id == set)
}

pub fn person(id: &str) -> &'static Person {
    BOOK.sets.iter().flat_map(|s| &s.cast).find(|p| p.id == id).expect("known character")
}

pub fn comic(p: &Person) -> bool {
    BOOK.sets.iter().any(|s| s.comic && s.cast.iter().any(|c| c.id == p.id))
}

pub fn comes_for(p: &Person, k: Kind) -> bool {
    p.kind == k.id() || p.kind == "any"
}

/// Everyone in a set who looks after this break. They take turns.
pub fn team(set: &str, k: Kind) -> Vec<&'static Person> {
    chosen(set).flat_map(|s| &s.cast).filter(|p| comes_for(p, k)).collect()
}

/// Who comes on turn `n`, and how often they have come before. Someone who comes for
/// "any" break takes every fourth turn, for each break at another time.
pub fn next(set: &str, k: Kind, n: usize) -> (&'static Person, usize) {
    let (any, own): (Vec<_>, Vec<_>) = team(set, k).into_iter().partition(|p| p.kind == "any");
    let (n, been) = match any.first() {
        Some(p) if (n + k as usize) % 4 == 3 => return (p, (n + k as usize) / 4 + k as usize),
        Some(_) => (n, (n + k as usize) / 4),
        None => (n, 0),
    };
    let n = n - been;
    (own[n % own.len()], n / own.len())
}

/// Who is shown for each break on the pages of the app: the next one, but nobody twice.
pub fn faces(set: &str, turns: [usize; 4]) -> [&'static Person; 4] {
    let mut any = false;
    crate::engine::KINDS.map(|k| {
        let (p, n) = (next(set, k, turns[k as usize]).0, turns[k as usize]);
        if p.kind != "any" || !std::mem::replace(&mut any, true) { p } else { next(set, k, n + 1).0 }
    })
}

/// The first turn on which this character comes.
#[cfg(any(test, feature = "dev"))]
pub fn turn_of(set: &str, k: Kind, id: &str) -> usize {
    (0..16).find(|n| next(set, k, *n).0.id == id).expect("in the team")
}

/// The character at the top of page `n`.
pub fn host(set: &str, n: usize) -> &'static Person {
    let sets: Vec<_> = chosen(set).collect();
    let s = sets[n % sets.len()];
    person(&s.header[n % s.header.len()])
}

pub fn about(set: &str) -> &'static str {
    if set == "both" {
        return "Animals and superheroes, taking turns. They get on better than you'd think.";
    }
    chosen(set).next().map_or("", |s| &s.about)
}

pub fn guide(k: Kind) -> &'static [String] {
    let g = &BOOK.guide;
    [&g.eyes, &g.walk, &g.water, &g.stretch][k as usize]
}

#[cfg(test)]
pub const IDS: &[&str] = &["eagle", "dog", "elephant", "cat", "jetstride", "farglow", "skyline", "stormwell", "daybreak", "timeout"];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::KINDS;

    #[test]
    fn story_matches_the_app() {
        assert_eq!(BOOK.sets.iter().map(|s| s.cast.len()).sum::<usize>(), IDS.len());
        for (set, _) in CHOICES {
            assert!(!about(set).is_empty());
            for n in 0..8 {
                host(set, n);
            }
            for k in KINDS {
                let t = team(set, k);
                let heroes = if k == Kind::Walk { 3 } else { 2 };
                assert_eq!(t.len(), [1, heroes, 1 + heroes][CHOICES.iter().position(|c| c.0 == set).unwrap()], "{set} {}", k.id());
                for p in t {
                    assert!(IDS.contains(&p.id.as_str()) && p.offer.len() >= 4 && p.done.len() >= 2 && !p.later.is_empty() && !p.no.is_empty(), "{}", p.id);
                }
                assert_eq!(guide(k).is_empty(), k == Kind::Water);
            }
        }
    }

    #[test]
    fn everyone_comes_and_nobody_is_shown_twice() {
        for (set, _) in CHOICES {
            for k in KINDS {
                for p in team(set, k) {
                    let n = turn_of(set, k, &p.id);
                    assert!(p.kind != "any" || n % 4 == 3 - k as usize);
                }
                // Each line of each character has its turn.
                let said: std::collections::HashSet<_> = (0..64).map(|n| next(set, k, n)).map(|(p, v)| &p.offer[v % p.offer.len()]).collect();
                assert_eq!(said.len(), team(set, k).iter().map(|p| p.offer.len()).sum::<usize>(), "{set} {}", k.id());
            }
            for n in 0..256 {
                let f = faces(set, [n % 4, n / 4 % 4, n / 16 % 4, n / 64]);
                assert!((0..4).all(|i| (0..i).all(|j| f[i].id != f[j].id)), "{set} {n}");
            }
        }
    }

    /// Nobody is blamed, ranked, given health promises or told to carry on when tired.
    #[test]
    fn the_words_keep_to_the_rules() {
        let words = include_str!("../../story/sets.json").to_lowercase();
        for bad in ["lazy", "finally", "you should", "you must", "too long", "all day", "healthy", "healthier", "prevent", "cure", "pain", "injur", "posture", "productiv", "streak", "score", "record", "push through", "work harder", "keep going", "your manager", "you've been", "you have been"] {
            assert!(!words.contains(bad), "\"{bad}\" is in sets.json");
        }
    }
}
