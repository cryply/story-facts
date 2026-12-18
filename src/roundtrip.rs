//! The meaning check: text, facts, text again, facts again.

use crate::ace::Ace;
use crate::facts::{f1, substitute, tuples};
use crate::mrs::parse;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    /// The grammar found no reading.
    NoParse,
    /// No reading could be turned back into text.
    NoGeneration,
    /// Text came out, but the grammar could not read it back.
    NoReparse,
    /// Read back with some facts changed.
    Part,
    /// Read back with the same facts.
    Same,
}

impl Status {
    pub fn name(self) -> &'static str {
        match self {
            Status::NoParse => "NOPARSE",
            Status::NoGeneration => "NOGEN",
            Status::NoReparse => "NOREPARSE",
            Status::Part => "PART",
            Status::Same => "SAME",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Check {
    pub status: Status,
    pub f1: f64,
    /// Which of the k readings was used (0 is the best), if any.
    pub reading: Option<usize>,
    pub generated: String,
}

/// Generated sentences tried per unit.
const TRIES: usize = 3;

/// The first of the k best readings that the grammar can generate from is
/// the meaning of the unit (the first reading is not always one: robust
/// rules parse but do not generate). Each generated sentence is parsed
/// again with k readings, and the best match counts: a generated sentence
/// can be ambiguous where the original was not.
pub fn check(ace: &Ace, text: &str, k: usize) -> Check {
    let readings = ace.parse(text, k);
    if readings.is_empty() {
        return Check {
            status: Status::NoParse,
            f1: 0.0,
            reading: None,
            generated: String::new(),
        };
    }
    for (i, r) in readings.iter().enumerate() {
        let Some(m) = parse(r) else { continue };
        let source = substitute(r, &m);
        let gens = ace.generate(&source);
        if gens.is_empty() {
            continue;
        }
        let want = parse(&source).map(|m| tuples(&m)).unwrap_or_default();
        let mut best: Option<(f64, &String)> = None;
        for g in gens.iter().take(TRIES) {
            for back in ace.parse(g, k) {
                let Some(b) = parse(&back) else { continue };
                let f = f1(&want, &tuples(&b));
                if best.map(|(bf, _)| f > bf).unwrap_or(true) {
                    best = Some((f, g));
                }
            }
        }
        return match best {
            None => Check {
                status: Status::NoReparse,
                f1: 0.0,
                reading: Some(i),
                generated: gens[0].clone(),
            },
            Some((f, g)) => Check {
                status: if f >= 1.0 { Status::Same } else { Status::Part },
                f1: f,
                reading: Some(i),
                generated: g.clone(),
            },
        };
    }
    Check {
        status: Status::NoGeneration,
        f1: 0.0,
        reading: None,
        generated: String::new(),
    }
}
