//! Facts of one reading, and how close two readings are.

use std::collections::BTreeMap;

use crate::mrs::Mrs;

/// A known predicate of the same kind for a word the grammar does not know
/// (it cannot generate "_cheerily/RB_u_unknown"). Used on both sides of a
/// comparison, so the comparison stays fair.
pub fn placeholder(pred: &str) -> Option<&'static str> {
    let rest = pred.strip_suffix("_u_unknown")?;
    let tag = rest.rsplit('/').next().unwrap_or("");
    Some(if tag.starts_with("JJ") {
        "_red_a_1"
    } else if tag.starts_with("RB") {
        "_quick_a_1"
    } else if tag.starts_with("VB") {
        "_take_v_1"
    } else {
        "_dog_n_1"
    })
}

/// The MRS text with unknown words replaced by placeholders.
pub fn substitute(text: &str, mrs: &Mrs) -> String {
    let mut out = text.to_string();
    for e in &mrs.eps {
        if let Some(p) = placeholder(&e.pred) {
            out = out.replace(&format!("[ {}<", e.pred), &format!("[ {}<", p));
        }
    }
    out
}

/// A multiset of facts as tuples: (pred), (pred, CARG, value),
/// (pred, role, pred of the argument), (quantifier, Q, pred it binds).
/// Variable names differ between two parses, predicates do not, so this
/// is what two readings are compared by.
pub type Tuples = BTreeMap<Vec<String>, usize>;

pub fn tuples(m: &Mrs) -> Tuples {
    let mut out = Tuples::new();
    let mut add = |t: Vec<String>| *out.entry(t).or_insert(0) += 1;
    for e in &m.eps {
        if e.is_quantifier() {
            let bound = e
                .arg0()
                .and_then(|v| m.owner(v))
                .map(|o| o.pred.clone())
                .unwrap_or_else(|| "?".into());
            add(vec![e.pred.clone(), "Q".into(), bound]);
            continue;
        }
        add(vec![e.pred.clone()]);
        for (role, value) in &e.args {
            if role == "CARG" {
                add(vec![
                    e.pred.clone(),
                    role.clone(),
                    value.trim_matches('"').to_lowercase(),
                ]);
            } else if role.starts_with("ARG") && role != "ARG0" {
                if let Some(o) = m.target(value).and_then(|v| m.owner(&v)) {
                    add(vec![e.pred.clone(), role.clone(), o.pred.clone()]);
                }
            }
        }
    }
    out
}

pub fn size(t: &Tuples) -> usize {
    t.values().sum()
}

/// F1 of two multisets.
pub fn f1(want: &Tuples, got: &Tuples) -> f64 {
    let common: usize = want.iter().map(|(k, n)| (*n).min(*got.get(k).unwrap_or(&0))).sum();
    if common == 0 {
        return 0.0;
    }
    let p = common as f64 / size(got) as f64;
    let r = common as f64 / size(want) as f64;
    2.0 * p * r / (p + r)
}

/// The fact lines of a reading in the story-facts format. `content` gives
/// the unit id to put into the empty content slot of a speech event: the
/// unit that this frame reports.
pub fn lines(m: &Mrs, content: Option<(&str, &str)>) -> Vec<String> {
    let mut out = Vec::new();
    let mut filled = false;
    for e in &m.eps {
        let var = e.arg0().unwrap_or("_");
        let mut line = format!("fact {} {}", var, e.pred);
        let speech = content
            .map(|(lemma, _)| e.pred.starts_with(&format!("_{}_v_", lemma)))
            .unwrap_or(false);
        for (role, value) in &e.args {
            if role == "ARG0" || role == "RSTR" || role == "BODY" {
                continue;
            }
            let v = if role == "CARG" {
                Some(value.clone())
            } else if let Some(t) = m.target(value) {
                Some(t)
            } else if speech && !filled && role == "ARG2" {
                filled = true;
                content.map(|(_, u)| u.to_string())
            } else {
                None
            };
            if let Some(v) = v {
                line.push_str(&format!(" {}={}", role, v));
            }
        }
        out.push(line);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mrs::{parse, SAID, TELESCOPE};

    #[test]
    fn a_reading_matches_itself() {
        let m = parse(TELESCOPE).unwrap();
        let t = tuples(&m);
        assert_eq!(f1(&t, &t), 1.0);
        assert!(t.contains_key(&vec!["_with_p".to_string(), "ARG1".into(), "_see_v_1".into()]));
    }

    #[test]
    fn the_other_attachment_differs() {
        let a = parse(TELESCOPE).unwrap();
        let b = parse(&TELESCOPE.replace("ARG1: e2 ARG2: x14", "ARG1: x8 ARG2: x14")).unwrap();
        let f = f1(&tuples(&a), &tuples(&b));
        assert!(f < 1.0 && f > 0.8, "{f}");
    }

    #[test]
    fn unknown_words_get_placeholders() {
        let m = parse(SAID).unwrap();
        let s = substitute(SAID, &m);
        assert!(s.contains("[ _quick_a_1<12:20>"));
        assert!(!s.contains("u_unknown"));
    }

    #[test]
    fn the_frame_points_at_its_quote() {
        let m = parse(SAID).unwrap();
        let l = lines(&m, Some(("say", "u24")));
        assert!(l.contains(&"fact e2 _say_v_1 ARG1=x3 ARG2=u24".to_string()), "{l:?}");
        assert!(l.contains(&"fact x3 named CARG=\"Holmes\"".to_string()));
    }
}
