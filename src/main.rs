use std::path::{Path, PathBuf};
use std::process::exit;

use story_facts::ace::Ace;
use story_facts::roundtrip::{check, Status};
use story_facts::units::{units, Kind};
use story_facts::{par_map, story};

const USAGE: &str = "usage:
  storyfacts units FILE
  storyfacts facts --ace ACE --grammar ERG.dat [-k 5] [--jobs 10] FILE
  storyfacts roundtrip --ace ACE --grammar ERG.dat [-k 5] [--jobs 10] FILE

units      cut the text into narration and quotes, one unit per line
facts      the text in the story-facts format, with the k best readings
roundtrip  for each unit: parse, generate, parse again, compare (TSV on
           stdout, summary on stderr)";

struct Args {
    cmd: String,
    file: PathBuf,
    ace: Option<PathBuf>,
    grammar: Option<PathBuf>,
    k: usize,
    jobs: usize,
}

fn args() -> Args {
    let mut a = std::env::args().skip(1);
    let Some(cmd) = a.next() else { usage() };
    let mut out = Args {
        cmd,
        file: PathBuf::new(),
        ace: None,
        grammar: None,
        k: 5,
        jobs: 10,
    };
    while let Some(x) = a.next() {
        match x.as_str() {
            "--ace" => out.ace = a.next().map(PathBuf::from),
            "--grammar" => out.grammar = a.next().map(PathBuf::from),
            "-k" => out.k = a.next().and_then(|v| v.parse().ok()).unwrap_or_else(|| usage()),
            "--jobs" => out.jobs = a.next().and_then(|v| v.parse().ok()).unwrap_or_else(|| usage()),
            "-h" | "--help" => usage(),
            _ => out.file = PathBuf::from(x),
        }
    }
    if out.file.as_os_str().is_empty() {
        usage();
    }
    out
}

fn usage() -> ! {
    eprintln!("{USAGE}");
    exit(2);
}

fn ace(a: &Args) -> Ace {
    match (&a.ace, &a.grammar) {
        (Some(b), Some(g)) => Ace::new(b.clone(), g.clone()),
        _ => {
            eprintln!("{} needs --ace and --grammar", a.cmd);
            exit(2);
        }
    }
}

fn main() {
    let a = args();
    let text = std::fs::read_to_string(&a.file).unwrap_or_else(|e| {
        eprintln!("{}: {e}", a.file.display());
        exit(1);
    });
    let us = units(&text);
    match a.cmd.as_str() {
        "units" => {
            for u in &us {
                let kind = if u.kind == Kind::Quote { "Q" } else { "N" };
                println!("u{}\t{}\t{}", u.id, kind, u.text);
            }
        }
        "facts" => {
            let ace = ace(&a);
            let readings = par_map(&us, a.jobs, |u| ace.parse(&u.text, a.k));
            let doc = Path::new(&a.file)
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("story");
            print!("{}", story::write(doc, &us, &readings));
        }
        "roundtrip" => {
            let ace = ace(&a);
            let checks = par_map(&us, a.jobs, |u| check(&ace, &u.text, a.k));
            let count = |s: Status| checks.iter().filter(|c| c.status == s).count();
            for (u, c) in us.iter().zip(&checks) {
                let kind = if u.kind == Kind::Quote { "Q" } else { "N" };
                let reading = c.reading.map(|r| r.to_string()).unwrap_or_else(|| "-".into());
                println!(
                    "u{}\t{}\t{}\t{:.2}\t{}\t{}\t{}",
                    u.id,
                    kind,
                    c.status.name(),
                    c.f1,
                    reading,
                    u.text,
                    c.generated
                );
            }
            let parsed = us.len() - count(Status::NoParse);
            let fsum: f64 = checks.iter().map(|c| c.f1).sum();
            let later = checks
                .iter()
                .filter(|c| c.reading.map(|r| r > 0).unwrap_or(false))
                .count();
            eprintln!(
                "units {}, parsed {}; same meaning {}, part {}, no generation {}, not parsed back {}; mean F1 over parsed {:.3}; reading other than the first used {}",
                us.len(),
                parsed,
                count(Status::Same),
                count(Status::Part),
                count(Status::NoGeneration),
                count(Status::NoReparse),
                fsum / parsed.max(1) as f64,
                later
            );
        }
        _ => usage(),
    }
}
