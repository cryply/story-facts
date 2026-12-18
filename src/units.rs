//! Cutting a text into units: narration and quotes.
//!
//! A paragraph is split at double quotes into narration and quoted
//! segments. The quote state is kept across the sentences of a paragraph, so
//! a quote of several sentences stays a quote to its end. A short narration
//! segment like "said Holmes cheerily" is a frame: it names the speaker and
//! is rewritten as a sentence of its own ("Holmes said cheerily.").

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Narration,
    Quote,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Speaker {
    /// Nobody named: a quote without a frame in its paragraph.
    Unknown,
    /// The narrator ("said I").
    Narrator,
    /// A pronoun ("said he"), to be resolved later.
    Pronoun(String),
    /// A name or a noun phrase ("Holmes", "the woman").
    Named(String),
}

#[derive(Clone, Debug)]
pub struct Unit {
    /// 1-based, as in the format (`u1`, `u2`, ...).
    pub id: usize,
    pub kind: Kind,
    pub text: String,
    pub paragraph: usize,
    /// For a quote: who says it.
    pub speaker: Speaker,
    /// For a quote: the narration unit that reports it.
    pub frame: Option<usize>,
}

const SAY: &[&str] = &[
    "said",
    "says",
    "cried",
    "asked",
    "answered",
    "replied",
    "remarked",
    "observed",
    "continued",
    "added",
    "exclaimed",
    "murmured",
    "whispered",
    "shouted",
    "returned",
    "explained",
    "inquired",
    "interrupted",
    "muttered",
    "declared",
    "began",
    "repeated",
    "ejaculated",
    "resumed",
    "snarled",
    "roared",
    "groaned",
    "told",
    "screamed",
    "gasped",
];

/// The lemma of a verb of saying, for finding the speech event in the
/// semantics of a frame.
pub fn say_lemma(form: &str) -> Option<&'static str> {
    Some(match form {
        "said" | "says" => "say",
        "cried" => "cry",
        "asked" => "ask",
        "answered" => "answer",
        "replied" => "reply",
        "remarked" => "remark",
        "observed" => "observe",
        "continued" => "continue",
        "added" => "add",
        "exclaimed" => "exclaim",
        "murmured" => "murmur",
        "whispered" => "whisper",
        "shouted" => "shout",
        "returned" => "return",
        "explained" => "explain",
        "inquired" => "inquire",
        "interrupted" => "interrupt",
        "muttered" => "mutter",
        "declared" => "declare",
        "began" => "begin",
        "repeated" => "repeat",
        "ejaculated" => "ejaculate",
        "resumed" => "resume",
        "snarled" => "snarl",
        "roared" => "roar",
        "groaned" => "groan",
        "told" => "tell",
        "screamed" => "scream",
        "gasped" => "gasp",
        _ => return None,
    })
}

const PRONOUNS: &[&str] = &["he", "she", "they", "we", "it"];
const DETERMINERS: &[&str] = &["the", "a", "an", "my", "our", "his", "her", "their", "this", "that"];
const ABBREVIATIONS: &[&str] = &["Mr", "Mrs", "Dr", "St", "Mme", "Messrs", "Col", "Capt", "Gen", "Rev"];

/// Typographic quotes and dashes to ASCII.
pub fn normalize(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '\u{201c}' | '\u{201d}' => out.push('"'),
            '\u{2018}' | '\u{2019}' => out.push('\''),
            '\u{2014}' => out.push_str("--"),
            '\u{2013}' => out.push('-'),
            _ => out.push(c),
        }
    }
    out
}

/// Paragraphs are separated by blank lines, and the lines of a paragraph
/// are joined with spaces. A text without blank lines has one paragraph per
/// line.
pub fn paragraphs(text: &str) -> Vec<String> {
    if !text.lines().any(|l| l.trim().is_empty()) {
        return text
            .lines()
            .map(|l| l.trim().to_string())
            .filter(|l| !l.is_empty())
            .collect();
    }
    let mut out = Vec::new();
    let mut cur = String::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            if !cur.is_empty() {
                out.push(std::mem::take(&mut cur));
            }
            continue;
        }
        if !cur.is_empty() {
            cur.push(' ');
        }
        cur.push_str(line);
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

fn is_abbreviation(before: &str) -> bool {
    let word = before.rsplit(|c: char| !c.is_ascii_alphabetic()).next().unwrap_or("");
    ABBREVIATIONS.contains(&word) || (word.len() == 1 && word.chars().all(|c| c.is_ascii_uppercase()))
}

/// Sentences of a piece of text: a split after . ! or ? (and a closing
/// single quote) that is followed by space and a capital letter, unless the
/// period ends an abbreviation like "Mr." or an initial.
pub fn sentences(text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut start = 0;
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '.' || c == '!' || c == '?' {
            let mut end = i + 1;
            while end < chars.len() && (chars[end] == '\'' || chars[end] == ')') {
                end += 1;
            }
            let mut j = end;
            while j < chars.len() && chars[j].is_whitespace() {
                j += 1;
            }
            let mut k = j;
            if k < chars.len() && chars[k] == '\'' {
                k += 1;
            }
            let before: String = chars[start..i].iter().collect();
            if j > end && k < chars.len() && chars[k].is_uppercase() && !(c == '.' && is_abbreviation(&before)) {
                let s: String = chars[start..end].iter().collect();
                push_nonempty(&mut out, &s);
                start = j;
                i = j;
                continue;
            }
        }
        i += 1;
    }
    let s: String = chars[start..].iter().collect();
    push_nonempty(&mut out, &s);
    out
}

fn push_nonempty(out: &mut Vec<String>, s: &str) {
    let s = s.trim();
    if s.chars().any(|c| c.is_alphabetic()) {
        out.push(s.to_string());
    }
}

/// A narration segment between or after quotes, read as a frame: the
/// speaker and the frame rewritten as a sentence. None if the segment does
/// not report speech.
pub fn frame(segment: &str) -> Option<(Speaker, String)> {
    let t = segment.trim_matches(|c: char| c.is_whitespace() || ",;:.-".contains(c));
    if t.is_empty() {
        return None;
    }
    let words: Vec<&str> = t.split_whitespace().collect();
    let lower = |w: &str| w.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase();
    // "said Holmes ...", "said the woman ...", "said I"
    if SAY.contains(&lower(words[0]).as_str()) && words.len() >= 2 {
        let (subject, n) = subject_at(&words, 1)?;
        let rest = words[1 + n..].join(" ");
        let sentence = finish(&format!(
            "{} {}{}{}",
            subject,
            words[0],
            if rest.is_empty() { "" } else { " " },
            rest
        ));
        return Some((speaker_of(&subject), sentence));
    }
    // "Holmes said ...", "the woman said ...", "he cried ..."
    for v in 1..words.len().min(4) {
        if SAY.contains(&lower(words[v]).as_str()) {
            if let Some((subject, n)) = subject_at(&words, 0) {
                if n == v {
                    return Some((speaker_of(&subject), finish(t)));
                }
            }
        }
    }
    None
}

fn subject_at(words: &[&str], i: usize) -> Option<(String, usize)> {
    let w = |k: usize| {
        let t = words[k].trim_end_matches(|c: char| ",;:".contains(c));
        if t.ends_with('.') && ABBREVIATIONS.contains(&&t[..t.len() - 1]) {
            t
        } else {
            t.trim_end_matches('.')
        }
    };
    let first = w(i);
    let lower = first.to_lowercase();
    if lower == "i" || PRONOUNS.contains(&lower.as_str()) {
        return Some((first.to_string(), 1));
    }
    if DETERMINERS.contains(&lower.as_str()) && i + 1 < words.len() {
        return Some((format!("{} {}", first, w(i + 1)), 2));
    }
    if first.chars().next()?.is_uppercase() {
        let mut n = 1;
        let mut s = first.to_string();
        while i + n < words.len() && !words[i + n - 1].ends_with(',') && w(i + n).chars().next()?.is_uppercase() {
            s.push(' ');
            s.push_str(w(i + n));
            n += 1;
        }
        return Some((s, n));
    }
    None
}

fn speaker_of(subject: &str) -> Speaker {
    let lower = subject.to_lowercase();
    if lower == "i" {
        Speaker::Narrator
    } else if PRONOUNS.contains(&lower.as_str()) {
        Speaker::Pronoun(lower)
    } else {
        Speaker::Named(subject.to_string())
    }
}

fn finish(s: &str) -> String {
    let s = s.trim_end_matches(|c: char| c.is_whitespace() || ",;:-".contains(c));
    let mut out: String = s.chars().take(1).flat_map(|c| c.to_uppercase()).collect();
    out.push_str(&s.chars().skip(1).collect::<String>());
    if !out.ends_with(['.', '!', '?']) {
        out.push('.');
    }
    out
}

fn close_quote(s: &str) -> String {
    let s = s.trim_matches(|c: char| c.is_whitespace() || c == ',');
    let mut out = s.to_string();
    if !out.ends_with(['.', '!', '?']) && !out.ends_with("--") {
        out.push('.');
    }
    out
}

/// All units of a text.
pub fn units(text: &str) -> Vec<Unit> {
    let mut out: Vec<Unit> = Vec::new();
    for (p, par) in paragraphs(&normalize(text)).iter().enumerate() {
        let first = out.len();
        let mut in_quote = false;
        let mut frames: Vec<(usize, Speaker)> = Vec::new();
        for (k, segment) in par.split('"').enumerate() {
            if k > 0 {
                in_quote = !in_quote;
            }
            if in_quote {
                for s in sentences(segment) {
                    out.push(Unit {
                        id: out.len() + 1,
                        kind: Kind::Quote,
                        text: close_quote(&s),
                        paragraph: p,
                        speaker: Speaker::Unknown,
                        frame: None,
                    });
                }
                continue;
            }
            // a narration segment right after a quote may be its frame
            let after_quote = k > 0;
            let ss = sentences(segment);
            if after_quote {
                if let Some((who, sentence)) = ss.first().and_then(|s| frame(s)) {
                    out.push(Unit {
                        id: out.len() + 1,
                        kind: Kind::Narration,
                        text: sentence,
                        paragraph: p,
                        speaker: Speaker::Unknown,
                        frame: None,
                    });
                    frames.push((out.len(), who));
                    for s in ss.into_iter().skip(1) {
                        out.push(narration(out.len() + 1, s, p));
                    }
                    continue;
                }
            }
            for s in ss {
                out.push(narration(out.len() + 1, s, p));
            }
        }
        // a paragraph of dialogue has one speaker; every quote of the
        // paragraph is reported by its nearest frame
        if !frames.is_empty() {
            for u in out[first..].iter_mut().filter(|u| u.kind == Kind::Quote) {
                let (fid, who) = frames
                    .iter()
                    .min_by_key(|(fid, _)| (*fid as i64 - u.id as i64).abs())
                    .cloned()
                    .unwrap();
                u.frame = Some(fid);
                u.speaker = who;
            }
        }
    }
    out
}

fn narration(id: usize, text: String, paragraph: usize) -> Unit {
    Unit {
        id,
        kind: Kind::Narration,
        text,
        paragraph,
        speaker: Speaker::Unknown,
        frame: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quote_with_frame_after_it() {
        let u = units("\"Good-morning, madam,\" said Holmes cheerily.");
        assert_eq!(u.len(), 2);
        assert_eq!(u[0].kind, Kind::Quote);
        assert_eq!(u[0].text, "Good-morning, madam.");
        assert_eq!(u[0].speaker, Speaker::Named("Holmes".into()));
        assert_eq!(u[0].frame, Some(2));
        assert_eq!(u[1].text, "Holmes said cheerily.");
    }

    #[test]
    fn quote_of_several_sentences_stays_a_quote() {
        let u = units("\"It is not cold. It is fear, Mr. Holmes. It is terror.\" She raised her veil.");
        let kinds: Vec<Kind> = u.iter().map(|u| u.kind).collect();
        assert_eq!(kinds, vec![Kind::Quote, Kind::Quote, Kind::Quote, Kind::Narration]);
        assert_eq!(u[1].text, "It is fear, Mr. Holmes.");
        assert_eq!(u[3].text, "She raised her veil.");
    }

    #[test]
    fn said_i_is_the_narrator() {
        let u = units("\"Never,\" said I.");
        assert_eq!(u[0].speaker, Speaker::Narrator);
        assert_eq!(u[1].text, "I said.");
    }

    #[test]
    fn frame_between_two_quotes_serves_both() {
        let u = units("\"Tell me, Helen,\" said she, \"have you ever heard anyone whistle?\"");
        assert_eq!(u.len(), 3);
        assert_eq!(u[1].text, "She said.");
        assert_eq!(u[0].frame, Some(2));
        assert_eq!(u[2].frame, Some(2));
        assert_eq!(u[2].speaker, Speaker::Pronoun("she".into()));
    }

    #[test]
    fn narration_with_noun_phrase_speaker() {
        let u = units("\"It is fear,\" said the woman in a low voice.");
        assert_eq!(u[1].text, "The woman said in a low voice.");
        assert_eq!(u[0].speaker, Speaker::Named("the woman".into()));
    }

    #[test]
    fn frame_with_a_title() {
        let u = units("\"Quite so,\" said Mr. Holmes.");
        assert_eq!(u[1].text, "Mr. Holmes said.");
    }

    #[test]
    fn abbreviations_do_not_end_sentences() {
        assert_eq!(
            sentences("I saw Dr. Roylott. He was there."),
            vec!["I saw Dr. Roylott.", "He was there."]
        );
    }

    #[test]
    fn paragraphs_by_blank_lines_or_by_lines() {
        assert_eq!(paragraphs("a b\nc\n\nd\n"), vec!["a b c", "d"]);
        assert_eq!(paragraphs("a b\nc\n"), vec!["a b", "c"]);
    }

    #[test]
    fn typographic_quotes() {
        let u = units("\u{201c}Yes,\u{201d} said Holmes.");
        assert_eq!(u[0].text, "Yes.");
    }
}
