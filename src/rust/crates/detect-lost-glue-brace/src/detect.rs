use extendr_api::prelude::*;

/// Token kinds that matter when deciding whether a `(` opens a call.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Sig {
    Ident,
    DoubleColon,
    TripleColon,
    Dollar,
    At,
    Other,
}

struct GlueString {
    id: i32,
    line1: i32,
    col1: i32,
    text: String,
    content: String,
}

struct BraceResult {
    balanced: bool,
    unmatched_opens: Vec<i32>,
    unmatched_closes: Vec<i32>,
    hl_start: i32,
    hl_end: i32,
}

/// Number of bytes in the UTF-8 character starting with `b`.
///
/// `text` is a valid `&str`, so `b` is always a lead byte at a character
/// boundary and this never needs to validate the sequence.
#[inline]
fn dlgb_char_len(b: u8) -> usize {
    if b < 0x80 {
        1
    } else if b >> 5 == 0b110 {
        2
    } else if b >> 4 == 0b1110 {
        3
    } else {
        4
    }
}

/// Advance a 1-based line/column pair over `bytes`, counting characters (not
/// bytes) and treating `\n` as the only line break, exactly like the previous
/// `char`-based implementation.
#[inline]
fn dlgb_advance_bytes(bytes: &[u8], line: &mut i32, col: &mut i32) {
    let mut l = *line;
    let mut c = *col;
    for &b in bytes {
        if b == b'\n' {
            l += 1;
            c = 1;
        } else if b & 0xC0 != 0x80 {
            // Lead byte of a UTF-8 character (continuation bytes do not count).
            c += 1;
        }
    }
    *line = l;
    *col = c;
}

#[inline]
fn dlgb_is_ident_start_at(s: &str, bytes: &[u8], i: usize) -> bool {
    let b = bytes[i];
    if b < 0x80 {
        b.is_ascii_alphabetic() || b == b'.' || b == b'_'
    } else {
        s[i..].chars().next().unwrap().is_alphabetic()
    }
}

/// Scan the continuation of an identifier or numeric literal, returning the
/// exclusive end byte offset and the number of characters consumed starting at
/// `start` (which the caller already knows is one character).
#[inline]
fn dlgb_scan_word_continue(s: &str, bytes: &[u8], start: usize, mut j: usize) -> (usize, i32) {
    let n = bytes.len();
    let mut chars = 1i32;
    while j < n {
        let b = bytes[j];
        if b < 0x80 {
            if b.is_ascii_alphanumeric() || b == b'.' || b == b'_' {
                j += 1;
                chars += 1;
            } else {
                break;
            }
        } else {
            let ch = s[j..].chars().next().unwrap();
            if ch.is_alphanumeric() || ch == '.' || ch == '_' {
                j += ch.len_utf8();
                chars += 1;
            } else {
                break;
            }
        }
    }
    debug_assert!(j > start);
    (j, chars)
}

/// Nearest `{` strictly before 1-based `pos`, returned as a 1-based index.
fn dlgb_find_nearest_open_rs(s: &str, pos: i32) -> Option<i32> {
    if pos <= 1 {
        return None;
    }
    let limit = (pos - 1) as usize;
    let mut char_idx = 0usize;
    let mut last = None;
    for &b in s.as_bytes() {
        if b & 0xC0 == 0x80 {
            continue;
        }
        char_idx += 1;
        if char_idx > limit {
            break;
        }
        if b == b'{' {
            last = Some(char_idx as i32);
        }
    }
    last
}

fn dlgb_check_brace_balance_str_rs(s: &str) -> BraceResult {
    let mut stack: Vec<i32> = Vec::new();
    let mut extra: Vec<i32> = Vec::new();
    let mut char_pos = 0i32;
    let mut last_open = 0i32;
    let mut first_extra_prev_open: Option<i32> = None;

    for &b in s.as_bytes() {
        if b & 0xC0 == 0x80 {
            // UTF-8 continuation byte: not a new character.
            continue;
        }
        char_pos += 1;
        if b == b'{' {
            stack.push(char_pos);
            last_open = char_pos;
        } else if b == b'}' {
            if stack.is_empty() {
                if extra.is_empty() {
                    // Nearest `{` before the first unmatched `}`, matching
                    // `dlgb_find_nearest_open_rs(s, char_pos)`.
                    first_extra_prev_open = if last_open > 0 { Some(last_open) } else { None };
                }
                extra.push(char_pos);
            } else {
                stack.pop();
            }
        }
    }

    let balanced = stack.is_empty() && extra.is_empty();
    let total_chars = char_pos;

    let (hl_start, hl_end) = if balanced {
        (i32::na(), i32::na())
    } else if !stack.is_empty() && !extra.is_empty() {
        // Positions are pushed in increasing order, so the first element is
        // the minimum.
        let first_open = stack[0];
        let first_extra_close = extra
            .iter()
            .copied()
            .find(|&p| p > first_open)
            .unwrap_or_else(|| extra[extra.len() - 1]);
        (first_open, first_extra_close)
    } else if !stack.is_empty() {
        (stack[0], total_chars)
    } else {
        let first_extra = extra[0];
        (first_extra_prev_open.unwrap_or(first_extra), first_extra)
    };

    BraceResult {
        balanced,
        unmatched_opens: stack,
        unmatched_closes: extra,
        hl_start,
        hl_end,
    }
}

fn dlgb_format_brace_error_str_rs(
    line_content: &str,
    hl_start: i32,
    hl_end: i32,
    col_offset: i32,
) -> String {
    let line_hl_start = col_offset + hl_start;
    let line_hl_end = col_offset + hl_end;

    let spaces = if line_hl_start > 1 {
        (line_hl_start - 1) as usize
    } else {
        0
    };
    let carets = if line_hl_end >= line_hl_start {
        (line_hl_end - line_hl_start + 1) as usize
    } else {
        0
    };

    let mut out = String::with_capacity(line_content.len() + 1 + spaces + carets);
    out.push_str(line_content);
    out.push('\n');
    out.extend(std::iter::repeat_n(' ', spaces));
    out.extend(std::iter::repeat_n('^', carets));
    out
}

/// Parse an R raw string (`r"(...)"`, `R"---[...]---"`, ...) starting at
/// `start` (the `r`/`R`). Returns the exclusive end index plus the body's
/// `[start, end)` byte range.
fn dlgb_parse_raw_string_rs(bytes: &[u8], start: usize) -> Option<(usize, usize, usize)> {
    let n = bytes.len();
    if start + 1 >= n {
        return None;
    }
    let quote = bytes[start + 1];
    let mut k = start + 2;
    let mut dashes = 0usize;
    while k < n && bytes[k] == b'-' {
        dashes += 1;
        k += 1;
    }
    if k >= n {
        return None;
    }
    let close = match bytes[k] {
        b'(' => b')',
        b'[' => b']',
        b'{' => b'}',
        _ => return None,
    };
    let content_start = k + 1;
    let mut m = content_start;
    while m < n {
        if bytes[m] == close {
            let mut p = m + 1;
            let mut matched = true;
            for _ in 0..dashes {
                if p >= n || bytes[p] != b'-' {
                    matched = false;
                    break;
                }
                p += 1;
            }
            if matched && p < n && bytes[p] == quote {
                return Some((p + 1, content_start, m));
            }
        }
        m += 1;
    }
    None
}

/// Collect every string literal that appears inside a `glue()`,
/// `glue_data()` or `cli_*()` call.
fn dlgb_scan_glue_strings_rs(text: &str) -> Vec<GlueString> {
    let bytes = text.as_bytes();
    let n = bytes.len();
    let mut i = 0usize;
    let mut line = 1i32;
    let mut col = 1i32;
    let mut stack: Vec<u8> = Vec::new();
    let mut target_depth = 0usize;
    let mut out: Vec<GlueString> = Vec::new();
    let mut next_id = 1i32;

    let mut last_sig: Option<Sig> = None;
    let mut prev_sig: Option<Sig> = None;
    let mut last_ident_start = 0usize;
    let mut last_ident_end = 0usize;

    macro_rules! set_sig {
        ($s:expr) => {{
            prev_sig = last_sig;
            last_sig = Some($s);
        }};
    }

    while i < n {
        let b = bytes[i];

        // Comments run to the end of the line and may contain anything.
        if b == b'#' {
            let mut j = i + 1;
            while j < n && bytes[j] != b'\n' {
                j += 1;
            }
            dlgb_advance_bytes(&bytes[i..j], &mut line, &mut col);
            i = j;
            continue;
        }

        // Raw strings must be checked before the generic identifier branch.
        if (b == b'r' || b == b'R') && i + 1 < n && (bytes[i + 1] == b'"' || bytes[i + 1] == b'\'')
        {
            if let Some((end, content_start, content_end)) = dlgb_parse_raw_string_rs(bytes, i) {
                if target_depth > 0 {
                    out.push(GlueString {
                        id: next_id,
                        line1: line,
                        col1: col,
                        text: text[i..end].to_string(),
                        content: text[content_start..content_end].to_string(),
                    });
                    next_id += 1;
                }
                dlgb_advance_bytes(&bytes[i..end], &mut line, &mut col);
                i = end;
                set_sig!(Sig::Other);
                continue;
            }
        }

        // Backtick names: `glue`("x") is still a glue call.
        if b == b'`' {
            let mut j = i + 1;
            while j < n {
                if bytes[j] == b'\\' {
                    j += 2;
                    continue;
                }
                if bytes[j] == b'`' {
                    j += 1;
                    break;
                }
                j += 1;
            }
            let end = j.min(n);
            let name_end = if end > i + 1 && bytes[end - 1] == b'`' {
                end - 1
            } else {
                end
            };
            last_ident_start = i + 1;
            last_ident_end = name_end;
            dlgb_advance_bytes(&bytes[i..end], &mut line, &mut col);
            i = end;
            set_sig!(Sig::Ident);
            continue;
        }

        // Ordinary single- or double-quoted strings.
        if b == b'"' || b == b'\'' {
            let start_line = line;
            let start_col = col;
            let quote = b;
            let mut j = i + 1;
            let mut closed = false;
            while j < n {
                let ch = bytes[j];
                if ch == b'\\' {
                    j += 2;
                    continue;
                }
                if ch == quote {
                    closed = true;
                    j += 1;
                    break;
                }
                j += 1;
            }
            let end = j.min(n);
            let content_end = if closed { end - 1 } else { end };
            if target_depth > 0 {
                out.push(GlueString {
                    id: next_id,
                    line1: start_line,
                    col1: start_col,
                    text: text[i..end].to_string(),
                    content: text[i + 1..content_end].to_string(),
                });
                next_id += 1;
            }
            dlgb_advance_bytes(&bytes[i..end], &mut line, &mut col);
            i = end;
            set_sig!(Sig::Other);
            continue;
        }

        if dlgb_is_ident_start_at(text, bytes, i) {
            let start = i;
            let (j, chars) =
                dlgb_scan_word_continue(text, bytes, start, i + dlgb_char_len(bytes[i]));
            last_ident_start = start;
            last_ident_end = j;
            // Identifier characters never contain `\n`, so only the column
            // changes.
            col += chars;
            i = j;
            set_sig!(Sig::Ident);
            continue;
        }

        if b.is_ascii_digit() {
            let (j, chars) = dlgb_scan_word_continue(text, bytes, i, i + dlgb_char_len(b));
            col += chars;
            i = j;
            set_sig!(Sig::Other);
            continue;
        }

        if b == b':' {
            if i + 1 < n && bytes[i + 1] == b':' {
                if i + 2 < n && bytes[i + 2] == b':' {
                    col += 3;
                    i += 3;
                    set_sig!(Sig::TripleColon);
                } else {
                    col += 2;
                    i += 2;
                    set_sig!(Sig::DoubleColon);
                }
            } else {
                col += 1;
                i += 1;
                set_sig!(Sig::Other);
            }
            continue;
        }

        if b == b'$' {
            col += 1;
            i += 1;
            set_sig!(Sig::Dollar);
            continue;
        }

        if b == b'@' {
            col += 1;
            i += 1;
            set_sig!(Sig::At);
            continue;
        }

        if b == b'(' {
            let is_target = last_sig == Some(Sig::Ident)
                && !matches!(prev_sig, Some(Sig::Dollar) | Some(Sig::At))
                && {
                    let ident = &bytes[last_ident_start..last_ident_end];
                    ident.starts_with(b"glue") || ident.starts_with(b"cli_")
                };
            stack.push(u8::from(is_target));
            if is_target {
                target_depth += 1;
            }
            col += 1;
            i += 1;
            set_sig!(Sig::Other);
            continue;
        }

        if b == b')' {
            if let Some(target) = stack.pop() {
                if target != 0 {
                    target_depth -= 1;
                }
            }
            col += 1;
            i += 1;
            set_sig!(Sig::Other);
            continue;
        }

        // Any other single character: newline updates the line, everything
        // else advances the column by one.
        if b == b'\n' {
            line += 1;
            col = 1;
        } else {
            col += 1;
        }
        i += dlgb_char_len(b);
        set_sig!(Sig::Other);
    }

    out
}

fn dlgb_brace_result_to_list_rs(result: BraceResult) -> List {
    List::from_pairs([
        ("balanced", Robj::from(result.balanced)),
        ("unmatched_opens", Robj::from(result.unmatched_opens)),
        ("unmatched_closes", Robj::from(result.unmatched_closes)),
        ("hl_start", Robj::from(result.hl_start)),
        ("hl_end", Robj::from(result.hl_end)),
    ])
}

/// Stack-based `{` / `}` balance check for one glue/cli string body.
/// @keywords internal
#[extendr]
pub fn dlgb_check_brace_balance_rs(s: &str) -> List {
    dlgb_brace_result_to_list_rs(dlgb_check_brace_balance_str_rs(s))
}

/// Nearest `{` before a 1-based position, `-1` when there is none.
/// @keywords internal
#[extendr]
pub fn dlgb_find_nearest_open_before_rs(s: &str, pos: i32) -> i32 {
    dlgb_find_nearest_open_rs(s, pos).unwrap_or(-1)
}

/// Build the two-line `source` + `^^^^` caret output.
/// @keywords internal
#[extendr]
pub fn dlgb_format_brace_error_rs(
    line_content: &str,
    hl_start: i32,
    hl_end: i32,
    col_offset: i32,
) -> String {
    dlgb_format_brace_error_str_rs(line_content, hl_start, hl_end, col_offset)
}

/// String literals inside glue()/glue_data()/cli_*() calls.
///
/// Each item also carries the brace-balance result (`balanced`, `hl_start`,
/// `hl_end`) so callers do not need one R -> Rust round trip per string.
/// @keywords internal
#[extendr]
pub fn dlgb_find_glue_strings_rs(text: &str) -> List {
    let items: Vec<Robj> = dlgb_scan_glue_strings_rs(text)
        .into_iter()
        .map(|s| {
            let balance = dlgb_check_brace_balance_str_rs(&s.content);
            if balance.balanced {
                // Most literals are balanced: avoid two extra R objects per
                // string by omitting the highlight positions callers never
                // read in that case.
                Robj::from(List::from_pairs([
                    ("id", Robj::from(s.id)),
                    ("line1", Robj::from(s.line1)),
                    ("col1", Robj::from(s.col1)),
                    ("text", Robj::from(s.text)),
                    ("content", Robj::from(s.content)),
                    ("balanced", Robj::from(true)),
                ]))
            } else {
                Robj::from(List::from_pairs([
                    ("id", Robj::from(s.id)),
                    ("line1", Robj::from(s.line1)),
                    ("col1", Robj::from(s.col1)),
                    ("text", Robj::from(s.text)),
                    ("content", Robj::from(s.content)),
                    ("balanced", Robj::from(false)),
                    ("hl_start", Robj::from(balance.hl_start)),
                    ("hl_end", Robj::from(balance.hl_end)),
                ]))
            }
        })
        .collect();
    items.into_iter().collect()
}

extendr_module! {
    mod detect;
    fn dlgb_check_brace_balance_rs;
    fn dlgb_find_nearest_open_before_rs;
    fn dlgb_format_brace_error_rs;
    fn dlgb_find_glue_strings_rs;
}
