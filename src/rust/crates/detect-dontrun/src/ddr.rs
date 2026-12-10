//! Detect `\dontrun{` tags inside roxygen `@examples` sections.
//!
//! The shared `rpkgkit_r_syntax` tokenizer supplies one comment token per
//! line, so documentation can be inspected without ever mistaking a `#` in a
//! string or a raw string for a roxygen comment. A new `#' @tag`, any other
//! token, or a blank line ends the current `@examples` section.

use extendr_api::prelude::*;
use extendr_api::Result;
use regex::Regex;
use rpkgkit_r_syntax::{tokenize, Kind};

/// One reported dontrun tag; `col1` and `width` count characters.
struct Hit {
    line1: i32,
    col1: i32,
    width: i32,
}

/// Find `\dontrun{` tags in roxygen examples of R source text.
///
/// Each hit is a list with `line1`, `col1` and `width`.
/// @keywords internal
#[extendr]
pub fn ddr_find_dontrun_rs(text: &str) -> Result<List> {
    let examples = Regex::new(r"^#'\s*@examples(?:If)?\b").expect("valid examples tag regex");
    let any_tag = Regex::new(r"^#'\s*@[A-Za-z]+").expect("valid roxygen tag regex");
    let dontrun = Regex::new(r"\\dontrun\s*\{").expect("valid dontrun regex");

    let tokens = tokenize(text);
    let mut hits: Vec<Robj> = Vec::new();
    let mut in_examples = false;
    let mut last_line = 0i32;

    for tok in &tokens {
        if tok.kind != Kind::Comment {
            in_examples = false;
            continue;
        }
        let comment = tok.text(text);
        if !comment.starts_with("#'") {
            in_examples = false;
            continue;
        }
        if tok.line1 > last_line + 1 {
            in_examples = false;
        }
        last_line = tok.line1;

        if examples.is_match(comment) {
            in_examples = true;
            continue;
        }
        if any_tag.is_match(comment) {
            in_examples = false;
            continue;
        }
        if !in_examples {
            continue;
        }

        for m in dontrun.find_iter(comment) {
            // `\\dontrun{` is an escaped literal in Rd, not a macro call.
            if m.start() > 0 && comment.as_bytes()[m.start() - 1] == b'\\' {
                continue;
            }
            let offset = comment[..m.start()].chars().count() as i32;
            hits.push(hit_to_robj(Hit {
                line1: tok.line1,
                col1: tok.col1 + offset,
                width: m.as_str().chars().count() as i32,
            }));
        }
    }

    Ok(hits.into_iter().collect())
}

fn hit_to_robj(hit: Hit) -> Robj {
    Robj::from(List::from_pairs([
        ("line1", Robj::from(hit.line1)),
        ("col1", Robj::from(hit.col1)),
        ("width", Robj::from(hit.width)),
    ]))
}

extendr_module! {
    mod ddr;
    fn ddr_find_dontrun_rs;
}
