//! story-facts: English narrative text to facts and back.
//!
//! `units` cuts a text into narration and quotes, `mrs` reads the semantics
//! that ACE prints, `facts` turns it into facts and compares two sets of
//! them, `ace` runs the parser and generator, `roundtrip` checks that the
//! meaning survives, `story` writes the format.

pub mod ace;
pub mod facts;
pub mod mrs;
pub mod roundtrip;
pub mod story;
pub mod units;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

/// `f` over all items on `jobs` threads, results in item order.
pub fn par_map<T: Sync, R: Send>(items: &[T], jobs: usize, f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let next = AtomicUsize::new(0);
    let results: Vec<Mutex<Option<R>>> = items.iter().map(|_| Mutex::new(None)).collect();
    std::thread::scope(|s| {
        for _ in 0..jobs.max(1) {
            s.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                if i >= items.len() {
                    break;
                }
                let r = f(&items[i]);
                *results[i].lock().unwrap() = Some(r);
            });
        }
    });
    results.into_iter().map(|m| m.into_inner().unwrap().unwrap()).collect()
}
