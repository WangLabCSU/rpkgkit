use extendr_api::prelude::*;
use extendr_api::Result;
use regex::Regex;
use rpkgkit_r_syntax::{
    collapse_newlines, matching_close, next_sig, split_args, strip_name_ref, tokenize, trim_range,
    trim_ws, Kind, Token,
};
use std::borrow::Cow;

/// One exported argument whose default is a concrete path.
#[derive(Debug, PartialEq, Eq)]
struct Hit {
    func: String,
    arg: String,
    default: String,
    line1: i32,
    col1: i32,
    line2: i32,
    col2: i32,
}

/// Locate path-like defaults in the arguments of exported functions.
///
/// A top-level `name <- function(...)` definition is found with the tokenizer of
/// `rpkgkit_r_syntax`, its formals are split on top-level commas, and every
/// formal whose name matches `arg_pattern` and whose default (as written in the
/// source, whitespace collapsed) is not in `allow` is reported. `exports = NULL`
/// together with an empty `export_patterns` means "check every top-level
/// function".
///
/// Character arguments are taken as `Vec<String>` (not `Strings`): iterating a
/// zero-length `Strings` panics in debug builds, and `export_patterns` / `allow`
/// are empty in the common case.
/// @keywords internal
#[extendr]
pub fn dfap_scan_text_rs(
    text: &str,
    arg_pattern: &str,
    exports: Nullable<Vec<String>>,
    export_patterns: Vec<String>,
    allow: Vec<String>,
) -> Result<List> {
    let exports = match &exports {
        Nullable::NotNull(names) => Some(names.as_slice()),
        Nullable::Null => None,
    };

    let hits = dfap_scan_text(text, arg_pattern, exports, &export_patterns, &allow)?;
    let out: Vec<Robj> = hits.into_iter().map(dfap_hit_to_robj).collect();
    Ok(out.into_iter().collect())
}

/// Pure core of [`dfap_scan_text_rs`], kept free of `extendr` so it can be
/// unit-tested and benchmarked without an R runtime.
fn dfap_scan_text(
    text: &str,
    arg_pattern: &str,
    exports: Option<&[String]>,
    export_patterns: &[String],
    allow: &[String],
) -> std::result::Result<Vec<Hit>, String> {
    // Every candidate needs the `function` keyword; skipping the tokenizer for
    // files that cannot contain one is a cheap win for data-only scripts.
    if !text.contains("function") {
        return Ok(Vec::new());
    }

    let arg_re = Regex::new(arg_pattern)
        .map_err(|err| format!("`arg_pattern` is not a valid regular expression: {}", err))?;

    let mut export_res: Vec<Regex> = Vec::with_capacity(export_patterns.len());
    for pattern in export_patterns {
        match Regex::new(pattern) {
            Ok(re) => export_res.push(re),
            Err(err) => {
                return Err(format!(
                    "`export_patterns` contains an invalid regular expression: {}",
                    err
                ))
            }
        }
    }

    let export_names = exports.unwrap_or(&[]);
    let check_all = exports.is_none() && export_res.is_empty();

    let tokens = tokenize(text);
    let top_level = dfap_top_level(&tokens, text);
    let mut hits: Vec<Hit> = Vec::new();

    for k in 0..tokens.len() {
        if !top_level[k] {
            continue;
        }
        let name_tok = &tokens[k];
        if !matches!(name_tok.kind, Kind::Ident | Kind::Backtick | Kind::Str) {
            continue;
        }

        let assign = match next_sig(&tokens, k + 1) {
            Some(idx) if top_level[idx] => idx,
            _ => continue,
        };
        let assign_tok = &tokens[assign];
        if assign_tok.kind != Kind::Op
            || !matches!(assign_tok.text(text), "<-" | "<<-" | "=" | ":=")
        {
            continue;
        }

        let func_kw = match next_sig(&tokens, assign + 1) {
            Some(idx) if top_level[idx] => idx,
            _ => continue,
        };
        if !tokens[func_kw].is_ident(text, "function") {
            continue;
        }

        let open = match next_sig(&tokens, func_kw + 1) {
            Some(idx) => idx,
            None => continue,
        };
        if !tokens[open].is_op(text, "(") {
            continue;
        }
        let close = match matching_close(&tokens, text, open) {
            Some(idx) => idx,
            None => continue,
        };

        // Borrow the name for the export check; only allocate it for a hit.
        let func_name = strip_name_ref(name_tok.text(text));
        let exported = check_all
            || export_names.iter().any(|name| name.as_str() == func_name)
            || export_res.iter().any(|re| re.is_match(func_name));
        if !exported {
            continue;
        }

        for (from, to) in split_args(&tokens, text, open, close) {
            let (start, end) = match trim_range(&tokens, from, to) {
                Some(range) => range,
                None => continue,
            };
            let first = &tokens[start];
            if !matches!(first.kind, Kind::Ident | Kind::Backtick) {
                continue;
            }
            let arg_name = strip_name_ref(first.text(text));
            if !arg_re.is_match(arg_name) {
                continue;
            }

            // Default value: the tokens right after `=`. A formal without a
            // default is always fine.
            let eq = match next_sig(&tokens, start + 1) {
                Some(idx) if idx < end && tokens[idx].is_op(text, "=") => idx,
                _ => continue,
            };
            let default_start = match next_sig(&tokens, eq + 1) {
                Some(idx) if idx < end => idx,
                _ => continue,
            };
            let default_end = end - 1;

            // The common single-line default does not need an allocation.
            let raw_default = &text[tokens[default_start].start..tokens[default_end].end];
            let default: Cow<'_, str> = if raw_default.contains('\n') {
                Cow::Owned(collapse_newlines(raw_default))
            } else {
                Cow::Borrowed(raw_default)
            };
            let default_trimmed = trim_ws(default.as_ref());
            if allow.iter().any(|value| value.as_str() == default_trimmed) {
                continue;
            }

            hits.push(Hit {
                func: func_name.to_string(),
                arg: arg_name.to_string(),
                default: default.into_owned(),
                line1: first.line1,
                col1: first.col1,
                line2: tokens[default_end].line2,
                col2: tokens[default_end].col2,
            });
        }
    }

    Ok(hits)
}

fn dfap_hit_to_robj(hit: Hit) -> Robj {
    Robj::from(List::from_pairs([
        ("fn", Robj::from(hit.func)),
        ("arg", Robj::from(hit.arg)),
        ("default", Robj::from(hit.default)),
        ("line1", Robj::from(hit.line1)),
        ("col1", Robj::from(hit.col1)),
        ("line2", Robj::from(hit.line2)),
        ("col2", Robj::from(hit.col2)),
    ]))
}

/// Whether every token starts at bracket depth `0` ("top level").
///
/// Only the `depth == 0` predicate is needed, so a bitset is enough; the
/// previous `Vec<i32>` spent four bytes per token to answer a yes/no question.
fn dfap_top_level(tokens: &[Token], text: &str) -> Vec<bool> {
    let mut out = vec![false; tokens.len()];
    let mut depth = 0i32;
    for (k, tok) in tokens.iter().enumerate() {
        out[k] = depth == 0;
        if tok.kind != Kind::Op {
            continue;
        }
        match tok.text(text) {
            "(" | "[" | "{" => depth += 1,
            ")" | "]" | "}" => depth = (depth - 1).max(0),
            _ => {}
        }
    }
    out
}

extendr_module! {
    mod dfap;
    fn dfap_scan_text_rs;
}

#[cfg(test)]
mod tests {
    use super::{dfap_scan_text, Hit};

    fn scan(text: &str) -> Vec<Hit> {
        dfap_scan_text(text, "path|file|filename", None, &[], &["NULL".to_string()])
            .expect("valid patterns")
    }

    #[test]
    fn finds_a_path_default_with_its_position() {
        let hits = scan("f <- function(path = \"x\") NULL");
        assert_eq!(
            hits,
            vec![Hit {
                func: "f".to_string(),
                arg: "path".to_string(),
                default: "\"x\"".to_string(),
                line1: 1,
                col1: 15,
                line2: 1,
                col2: 24,
            }]
        );
    }

    #[test]
    fn honours_the_allow_list() {
        assert!(scan("f <- function(path = NULL) NULL").is_empty());

        let hits =
            dfap_scan_text("f <- function(path = NULL) NULL", "path", None, &[], &[]).unwrap();
        assert_eq!(hits.len(), 1);
    }

    #[test]
    fn filters_by_exports_and_patterns() {
        let text = concat!(
            "exported <- function(path = \"a\") NULL\n",
            "internal <- function(path = \"b\") NULL"
        );
        let only_internal = [String::from("internal")];
        let hits = dfap_scan_text(text, "path", Some(&only_internal), &[], &[]).unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].func, "internal");

        let hits = dfap_scan_text(text, "path", None, &[String::from("^exported$")], &[]).unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].func, "exported");
    }

    #[test]
    fn ignores_nested_functions() {
        let text = concat!(
            "wrapper <- function() {\n",
            "  inner <- function(path = \"x\") NULL\n",
            "  inner()\n",
            "}"
        );
        assert!(scan(text).is_empty());
    }

    #[test]
    fn collapses_multiline_defaults() {
        let text = concat!(
            "f <- function(\n",
            "  path = c(\n",
            "    \"a\",\n",
            "    \"b\"\n",
            "  )\n",
            ") NULL"
        );
        let hits = scan(text);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].default, "c( \"a\", \"b\" )");
        // `path` starts on line 2, column 3.
        assert_eq!((hits[0].line1, hits[0].col1), (2, 3));
        assert_eq!((hits[0].line2, hits[0].col2), (5, 3));
    }

    #[test]
    fn keeps_arguments_without_a_default_clean() {
        assert!(scan("f <- function(path, file = NULL, filename) NULL").is_empty());
    }

    #[test]
    fn handles_backtick_names_and_assignment_operators() {
        let text = concat!(
            "`weird fn` <- function(`path` = \"x\", y = 2) NULL\n",
            "a <<- function(path = \"x\") NULL\n",
            "b = function(file = \"y\") NULL\n",
            "c := function(filename = \"z\") NULL"
        );
        let hits = scan(text);
        assert_eq!(hits.len(), 4);
        assert_eq!(hits[0].func, "weird fn");
        assert_eq!(hits[0].arg, "path");
        assert_eq!(hits[1].func, "a");
        assert_eq!(hits[2].func, "b");
        assert_eq!(hits[3].func, "c");
    }

    #[test]
    fn ignores_keywords_in_strings_and_comments() {
        let text = concat!(
            "# function(path = \"commented\")\n",
            "f <- function(path = \"function(path = 1)\") NULL"
        );
        let hits = scan(text);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].default, "\"function(path = 1)\"");
    }

    #[test]
    fn skips_files_without_the_function_keyword() {
        assert!(scan("x <- 1\ny <- \"function\" # not code").is_empty());
    }

    #[test]
    fn reports_invalid_patterns() {
        let err = dfap_scan_text("f <- function() NULL", "(", None, &[], &[]).unwrap_err();
        assert!(err.contains("arg_pattern"), "{err}");

        let err = dfap_scan_text(
            "f <- function() NULL",
            "path",
            None,
            &[String::from("(")],
            &[],
        )
        .unwrap_err();
        assert!(err.contains("export_patterns"), "{err}");
    }

    #[test]
    fn counts_columns_in_characters_for_non_ascii_names() {
        let hits = dfap_scan_text(
            "变量 <- function(路径 = \"x\") NULL",
            "路径",
            None,
            &[],
            &[],
        )
        .unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].func, "变量");
        assert_eq!(hits[0].arg, "路径");
        // `变量 <- function(` is 15 characters wide.
        assert_eq!(hits[0].col1, 16);
    }
}
