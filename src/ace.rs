//! Running ACE: parsing with the k best readings and generating from an
//! MRS. ACE is a separate program (an MIT licensed C parser and generator);
//! the grammar is a compiled ERG image.

use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use crate::mrs;

/// Roots for generation. The ERG default allows full sentences only; the
/// fragment roots let it generate "Ha!" or "The speckled band!", which it
/// parses as fragments.
const GENERATION_ROOTS: &str = "root_strict root_informal root_frag root_inffrag";

pub struct Ace {
    pub bin: PathBuf,
    pub grammar: PathBuf,
    /// Seconds ACE may spend on one item (its own --timeout).
    pub timeout: u64,
    /// Megabytes for the chart and for unpacking.
    pub chart_mb: u64,
    pub unpack_mb: u64,
}

impl Ace {
    pub fn new(bin: PathBuf, grammar: PathBuf) -> Self {
        Ace {
            bin,
            grammar,
            timeout: 60,
            chart_mb: 8000,
            unpack_mb: 12000,
        }
    }

    fn run(&self, args: &[String], input: &str) -> String {
        let mut cmd = Command::new(&self.bin);
        cmd.arg("-g").arg(&self.grammar);
        cmd.arg(format!("--timeout={}", self.timeout));
        cmd.arg(format!("--max-chart-megabytes={}", self.chart_mb));
        cmd.arg(format!("--max-unpack-megabytes={}", self.unpack_mb));
        cmd.args(args);
        cmd.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
        let Ok(mut child) = cmd.spawn() else {
            return String::new();
        };
        if let Some(mut stdin) = child.stdin.take() {
            let _ = stdin.write_all(input.as_bytes());
            let _ = stdin.write_all(b"\n");
        }
        let mut stdout = child.stdout.take();
        let reader = std::thread::spawn(move || {
            let mut s = String::new();
            if let Some(out) = stdout.as_mut() {
                let _ = out.read_to_string(&mut s);
            }
            s
        });
        // ACE stops itself after --timeout; this is the guard for when it
        // does not
        let deadline = Instant::now() + Duration::from_secs(self.timeout * 3 + 30);
        loop {
            match child.try_wait() {
                Ok(Some(_)) => break,
                Ok(None) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(20)),
                _ => {
                    let _ = child.kill();
                    let _ = child.wait();
                    break;
                }
            }
        }
        reader.join().unwrap_or_default()
    }

    /// The k best readings of a sentence, best first, as one-line MRSs.
    pub fn parse(&self, sentence: &str, k: usize) -> Vec<String> {
        mrs::readings(&self.run(&["-n".into(), k.to_string(), "-T".into()], sentence))
    }

    /// Sentences generated from an MRS, in the generator's order.
    pub fn generate(&self, mrs: &str) -> Vec<String> {
        self.run(&["-e".into(), "-r".into(), GENERATION_ROOTS.into()], mrs)
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .map(str::to_string)
            .collect()
    }
}
