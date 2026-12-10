//! Detect exported functions whose roxygen block lacks a `@return` tag.
//!
//! The shared `rpkgkit_r_syntax` tokenizer keeps comments as tokens, so roxygen
//! blocks can be grouped without ever confusing `#` inside a string or a raw
//! string with a documentation comment. Detection is purely lexical: a block
//! containing `@export` must also contain `@return` (or `@returns`) and be
//! followed by a function assignment. Blocks that inherit their documentation
//! from another topic (`@rdname`, `@describeIn`, `@inheritDoc`) are skipped,
//! because their generated `.Rd` page takes `@return` from the target block.

use extendr_api::prelude::*;
use extendr_api::Result;
use rpkgkit_r_syntax::{next_sig, strip_name, tokenize, Kind, Token};

/// One exported function whose roxygen documentation misses `@return`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hit {
    pub name: String,
    pub line1: i32,
    pub col1: i32,
    pub col2: i32,
}

/// Find exported functions without a `@return` roxygen tag.
///
/// Each hit is a list with `name`, `line1`, `col1` and `col2`; the position
/// points at the `function` keyword of the offending definition.
/// @keywords internal
#[extendr]
pub fn crr_find_missing_return_rs(text: &str) -> Result<List> {
    let hits: Vec<Robj> = crr_scan_text(text)
        .into_iter()
        .map(hit_to_robj)
        .collect();
    Ok(hits.into_iter().collect())
}

/// Pure core of [`crr_find_missing_return_rs`], free of `extendr` so it can be
/// tested without an R runtime.
pub fn crr_scan_text(text: &str) -> Vec<Hit> {
    let tokens = tokenize(text);
    let mut hits: Vec<Hit> = Vec::new();
    let mut k = 0usize;

    while k < tokens.len() {
        if !is_roxygen(&tokens[k], text) {
            k += 1;
            continue;
        }

        let block_start = k;
        let mut last = k;
        k += 1;
        while k < tokens.len() && is_roxygen(&tokens[k], text) {
            // A blank line separates two independent roxygen blocks.
            if tokens[k].line1 > tokens[last].line2 + 1 {
                break;
            }
            last = k;
            k += 1;
        }

        if let Some(hit) = check_block(&tokens, block_start, last, text) {
            hits.push(hit);
        }
    }

    hits
}

fn is_roxygen(tok: &Token, text: &str) -> bool {
    tok.kind == Kind::Comment && tok.text(text).starts_with("#'")
}

/// Check one contiguous roxygen block, then resolve the definition after it.
fn check_block(tokens: &[Token], from: usize, to: usize, text: &str) -> Option<Hit> {
    let mut has_export = false;
    let mut has_return = false;
    let mut inherits_docs = false;

    for tok in &tokens[from..=to] {
        let comment = tok.text(text);
        let body = comment.strip_prefix("#'").unwrap_or(comment);
        for word in body.split_whitespace() {
            match word {
                "@export" => has_export = true,
                "@return" | "@returns" => has_return = true,
                "@rdname" | "@describeIn" | "@inheritDoc" => inherits_docs = true,
                _ => {}
            }
        }
    }

    if !has_export || has_return || inherits_docs {
        return None;
    }

    find_function_after(tokens, to + 1, text)
}

/// Locate `name <- function(` (or `name = \(`) after a roxygen block.
fn find_function_after(tokens: &[Token], from: usize, text: &str) -> Option<Hit> {
    let name_idx = next_sig(tokens, from)?;
    let name_tok = &tokens[name_idx];
    // Two adjacent roxygen blocks do not document one another.
    if is_roxygen(name_tok, text) {
        return None;
    }
    let name = match name_tok.kind {
        Kind::Ident => name_tok.text(text).to_string(),
        Kind::Backtick => strip_name(name_tok.text(text)),
        _ => return None,
    };

    let assign = next_sig(tokens, name_idx + 1)?;
    if !matches!(tokens[assign].text(text), "<-" | "<<-" | "=") {
        return None;
    }

    let fun = next_sig(tokens, assign + 1)?;
    let is_function = tokens[fun].is_ident(text, "function")
        || (tokens[fun].kind == Kind::Op && tokens[fun].text(text) == "\\");
    if !is_function {
        return None;
    }
    let open = next_sig(tokens, fun + 1)?;
    if !tokens[open].is_op(text, "(") {
        return None;
    }

    Some(Hit {
        name,
        line1: tokens[fun].line1,
        col1: tokens[fun].col1,
        col2: tokens[fun].col2,
    })
}

fn hit_to_robj(hit: Hit) -> Robj {
    Robj::from(List::from_pairs([
        ("name", Robj::from(hit.name)),
        ("line1", Robj::from(hit.line1)),
        ("col1", Robj::from(hit.col1)),
        ("col2", Robj::from(hit.col2)),
    ]))
}

extendr_module! {
    mod crr;
    fn crr_find_missing_return_rs;
}
