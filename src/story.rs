//! Writing a story in the story-facts format.

use std::collections::{BTreeSet, HashMap};
use std::fmt::Write;

use crate::facts::{lines, tuples};
use crate::mrs::parse;
use crate::units::{say_lemma, Kind, Speaker, Unit};

/// First person narration: an "I" outside quotes.
pub fn first_person(units: &[Unit]) -> bool {
    units
        .iter()
        .any(|u| u.kind == Kind::Narration && u.text.split(|c: char| !c.is_alphanumeric()).any(|w| w == "I"))
}

/// Entity ids for the named speakers, in order of first appearance.
pub fn speakers(units: &[Unit]) -> Vec<String> {
    let mut seen = Vec::new();
    for u in units {
        if let Speaker::Named(n) = &u.speaker {
            if !seen.contains(n) {
                seen.push(n.clone());
            }
        }
    }
    seen
}

fn voice(u: &Unit, entities: &HashMap<String, usize>) -> String {
    match &u.speaker {
        Speaker::Narrator => "n".into(),
        Speaker::Named(n) => format!("c{}", entities[n]),
        Speaker::Pronoun(p) => format!("? who=\"{p}\""),
        Speaker::Unknown => "?".into(),
    }
}

/// The verb of saying in a frame, as a lemma ("said" -> "say").
fn frame_lemma(text: &str) -> Option<&'static str> {
    text.split(|c: char| !c.is_alphabetic())
        .find_map(|w| say_lemma(&w.to_lowercase()))
}

/// The whole document. `readings[i]` holds the one-line MRSs of unit i,
/// best first.
pub fn write(doc: &str, units: &[Unit], readings: &[Vec<String>]) -> String {
    let mut out = String::new();
    let names = speakers(units);
    let entities: HashMap<String, usize> = names.iter().enumerate().map(|(i, n)| (n.clone(), i + 1)).collect();
    let _ = writeln!(out, "storyfacts 0.1");
    let _ = writeln!(out, "doc {doc}");
    let _ = writeln!(
        out,
        "voice n narrator person={}",
        if first_person(units) { "first" } else { "third" }
    );
    for (i, n) in names.iter().enumerate() {
        let _ = writeln!(out, "entity c{} \"{}\"", i + 1, n);
    }
    for (u, rs) in units.iter().zip(readings) {
        let _ = writeln!(out);
        match u.kind {
            Kind::Narration => {
                let _ = writeln!(out, "unit u{} narration by=n", u.id);
            }
            Kind::Quote => {
                let frame = u.frame.map(|f| format!(" frame=u{f}")).unwrap_or_default();
                let _ = writeln!(out, "unit u{} quote by={}{}", u.id, voice(u, &entities), frame);
            }
        }
        let _ = writeln!(out, "text {}", u.text);
        // the first quote this unit reports, if it is a frame
        let reported = units
            .iter()
            .find(|q| q.frame == Some(u.id))
            .map(|q| format!("u{}", q.id));
        let content = match (&reported, frame_lemma(&u.text)) {
            (Some(q), Some(lemma)) => Some((lemma, q.as_str())),
            _ => None,
        };
        let mut seen = BTreeSet::new();
        let mut n = 0;
        for (rank, r) in rs.iter().enumerate() {
            let Some(m) = parse(r) else { continue };
            // readings that differ only in structure, not in facts, are one
            if !seen.insert(tuples(&m)) {
                continue;
            }
            n += 1;
            let _ = writeln!(out, "reading u{}.{} rank={}", u.id, n, rank + 1);
            for l in lines(&m, content) {
                let _ = writeln!(out, "  {l}");
            }
        }
    }
    out
}
