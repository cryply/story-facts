//! Reading the MRS that ACE prints with -T: one line per reading,
//! `[ LTOP: h0 INDEX: e2 [ e ... ] RELS: < [ pred<0:1> LBL: h4 ARG0: x3 [ x ... ] ] ... > HCONS: < h0 qeq h1 ... > ICONS: < > ]`.
//! Variable properties (the bracketed blocks after a variable) are skipped.

use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ep {
    pub pred: String,
    pub label: String,
    /// Roles in their order: ARG0, ARG1, ..., CARG, RSTR, BODY and so on.
    pub args: Vec<(String, String)>,
}

impl Ep {
    pub fn arg(&self, role: &str) -> Option<&str> {
        self.args.iter().find(|(r, _)| r == role).map(|(_, v)| v.as_str())
    }

    pub fn arg0(&self) -> Option<&str> {
        self.arg("ARG0")
    }

    pub fn is_quantifier(&self) -> bool {
        self.pred.ends_with("_q")
    }
}

#[derive(Clone, Debug, Default)]
pub struct Mrs {
    pub eps: Vec<Ep>,
    /// hi qeq lo
    pub hcons: Vec<(String, String)>,
}

fn tokens(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut chars = s.chars().peekable();
    while let Some(&c) = chars.peek() {
        if c.is_whitespace() {
            chars.next();
        } else if c == '"' {
            let mut t = String::from('"');
            chars.next();
            while let Some(c) = chars.next() {
                t.push(c);
                if c == '\\' {
                    if let Some(n) = chars.next() {
                        t.push(n);
                    }
                } else if c == '"' {
                    break;
                }
            }
            out.push(t);
        } else {
            let mut t = String::new();
            while let Some(&c) = chars.peek() {
                if c.is_whitespace() {
                    break;
                }
                t.push(c);
                chars.next();
            }
            out.push(t);
        }
    }
    out
}

/// "pron<0:1>" -> "pron", "\"_dog_n_1_rel\"" -> "_dog_n_1".
fn pred_name(t: &str) -> String {
    let mut p = t;
    if p.ends_with('>') {
        if let Some(i) = p.rfind('<') {
            p = &p[..i];
        }
    }
    let p = p.trim_matches('"');
    p.strip_suffix("_rel").unwrap_or(p).to_string()
}

fn skip_block(t: &[String], mut i: usize) -> usize {
    // t[i] == "["
    let mut depth = 0;
    while i < t.len() {
        if t[i] == "[" {
            depth += 1;
        } else if t[i] == "]" {
            depth -= 1;
            if depth == 0 {
                return i + 1;
            }
        }
        i += 1;
    }
    i
}

/// One MRS from its one-line form; None if it has no RELS.
pub fn parse(s: &str) -> Option<Mrs> {
    let t = tokens(s);
    let mut i = t.iter().position(|x| x == "RELS:")? + 1;
    if t.get(i)? != "<" {
        return None;
    }
    i += 1;
    let mut mrs = Mrs::default();
    while i < t.len() && t[i] != ">" {
        if t[i] != "[" {
            i += 1;
            continue;
        }
        let mut ep = Ep {
            pred: pred_name(t.get(i + 1)?),
            label: String::new(),
            args: Vec::new(),
        };
        i += 2;
        while i < t.len() && t[i] != "]" {
            let key = t[i].strip_suffix(':');
            let val = t.get(i + 1);
            match (key, val) {
                (Some(k), Some(v)) => {
                    if k == "LBL" {
                        ep.label = v.clone();
                    } else {
                        ep.args.push((k.to_string(), v.clone()));
                    }
                    i += 2;
                    if t.get(i).map(|x| x == "[").unwrap_or(false) {
                        i = skip_block(&t, i);
                    }
                }
                _ => i += 1,
            }
        }
        i += 1;
        mrs.eps.push(ep);
    }
    if let Some(h) = t.iter().position(|x| x == "HCONS:") {
        let mut j = h + 2;
        while j + 2 < t.len() && t[j] != ">" {
            if t[j + 1] == "qeq" {
                mrs.hcons.push((t[j].clone(), t[j + 2].clone()));
            }
            j += 3;
        }
    }
    Some(mrs)
}

/// All readings in ACE output: the lines that start with "[ LTOP".
pub fn readings(ace_output: &str) -> Vec<String> {
    ace_output
        .lines()
        .filter(|l| l.starts_with("[ LTOP"))
        .map(str::to_string)
        .collect()
}

impl Mrs {
    /// The EP that introduces a variable (not a quantifier).
    pub fn owner(&self, var: &str) -> Option<&Ep> {
        self.eps.iter().find(|e| !e.is_quantifier() && e.arg0() == Some(var))
    }

    /// The head of the EPs under a handle: follow qeq, then among the EPs
    /// with that label take one that does not modify another of them (the
    /// verb, not the adverb or PP whose ARG1 is the verb).
    pub fn head(&self, handle: &str) -> Option<&Ep> {
        let label = self
            .hcons
            .iter()
            .find(|(hi, _)| hi == handle)
            .map(|(_, lo)| lo.as_str())
            .unwrap_or(handle);
        let group: Vec<&Ep> = self
            .eps
            .iter()
            .filter(|e| e.label == label && !e.is_quantifier())
            .collect();
        let vars: Vec<&str> = group.iter().filter_map(|e| e.arg0()).collect();
        let modifies = |e: &Ep| e.args.iter().any(|(r, v)| r != "ARG0" && vars.contains(&v.as_str()));
        group
            .iter()
            .copied()
            .find(|e| !modifies(e))
            .or_else(|| group.first().copied())
    }

    /// What an argument points at: the variable of the EP behind it, or
    /// None for an unbound variable (an "i" or a dropped argument).
    pub fn target(&self, value: &str) -> Option<String> {
        if value.starts_with('h') {
            return self.head(value).and_then(|e| e.arg0()).map(str::to_string);
        }
        self.owner(value).map(|_| value.to_string())
    }

    /// Predicate counts, for diagnostics.
    pub fn preds(&self) -> HashMap<&str, usize> {
        let mut m = HashMap::new();
        for e in &self.eps {
            *m.entry(e.pred.as_str()).or_insert(0) += 1;
        }
        m
    }
}

#[cfg(test)]
pub(crate) const TELESCOPE: &str = "[ LTOP: h0 INDEX: e2 [ e SF: prop TENSE: past MOOD: indicative PROG: - PERF: - ] RELS: < [ pron<0:1> LBL: h4 ARG0: x3 [ x PERS: 1 NUM: sg IND: + PT: std ] ]  [ pronoun_q<0:1> LBL: h5 ARG0: x3 RSTR: h6 BODY: h7 ]  [ _see_v_1<2:5> LBL: h1 ARG0: e2 ARG1: x3 ARG2: x8 [ x PERS: 3 NUM: sg ] ]  [ _the_q<6:9> LBL: h9 ARG0: x8 RSTR: h10 BODY: h11 ]  [ _man_n_1<10:13> LBL: h12 ARG0: x8 ]  [ _with_p<14:18> LBL: h1 ARG0: e13 [ e SF: prop TENSE: untensed MOOD: indicative PROG: - PERF: - ] ARG1: e2 ARG2: x14 [ x PERS: 3 NUM: sg IND: + ] ]  [ _the_q<19:22> LBL: h15 ARG0: x14 RSTR: h16 BODY: h17 ]  [ _telescope_n_1<23:32> LBL: h18 ARG0: x14 ] > HCONS: < h0 qeq h1 h6 qeq h4 h10 qeq h12 h16 qeq h18 > ICONS: < > ]";

#[cfg(test)]
pub(crate) const SAID: &str = "[ LTOP: h0 INDEX: e2 [ e SF: prop TENSE: past MOOD: indicative PROG: - PERF: - ] RELS: < [ proper_q<0:6> LBL: h4 ARG0: x3 [ x PERS: 3 NUM: sg IND: + ] RSTR: h5 BODY: h6 ]  [ named<0:6> LBL: h7 CARG: \"Holmes\" ARG0: x3 ]  [ _say_v_1<7:11> LBL: h1 ARG0: e2 ARG1: x3 ARG2: i9 ]  [ _cheerily/RB_u_unknown<12:20> LBL: h1 ARG0: e10 [ e SF: prop TENSE: untensed MOOD: indicative PROG: - PERF: - ] ARG1: e2 ] > HCONS: < h0 qeq h1 h5 qeq h7 > ICONS: < > ]";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_eps_roles_and_hcons() {
        let m = parse(TELESCOPE).unwrap();
        assert_eq!(m.eps.len(), 8);
        let with = &m.eps[5];
        assert_eq!(with.pred, "_with_p");
        assert_eq!(with.label, "h1");
        assert_eq!(with.arg("ARG1"), Some("e2"));
        assert_eq!(with.arg("ARG2"), Some("x14"));
        assert_eq!(m.hcons.len(), 4);
    }

    #[test]
    fn carg_and_unknown_words() {
        let m = parse(SAID).unwrap();
        assert_eq!(m.eps[1].arg("CARG"), Some("\"Holmes\""));
        assert_eq!(m.eps[3].pred, "_cheerily/RB_u_unknown");
    }

    #[test]
    fn head_of_a_label_is_the_verb_not_its_modifier() {
        let m = parse(TELESCOPE).unwrap();
        assert_eq!(m.head("h0").unwrap().pred, "_see_v_1");
        assert_eq!(m.target("x8"), Some("x8".into()));
        let s = parse(SAID).unwrap();
        assert_eq!(s.target("i9"), None);
    }
}
