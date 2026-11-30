//! Minimal, dependency-free R tokenizer shared by the checker rewrites.
//!
//! The R implementations of the checkers built their logic on
//! `utils::getParseData()`. The Rust rewrites must not call back into R, so this
//! module provides the small amount of R lexis they need: comments, ordinary
//! strings, raw strings, backtick names, numbers, identifiers and operators,
//! each token carrying its byte span and its 1-based line/column range.
//!
//! This is intentionally *not* a parser. It only guarantees that the token
//! stream never mistakes the content of a string, a raw string or a comment for
//! code, which is what the checkers need in order to stay free of false
//! positives.

/// Token kinds produced by [`tokenize()`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// Symbol, e.g. `mean`, `x.1`, `..2`.
    Ident,
    /// Numeric literal, e.g. `1`, `2.5`, `1e-3`, `0xFF`, `3L`, `1i`.
    Num,
    /// Ordinary single- or double-quoted string.
    Str,
    /// R 4.0 raw string, e.g. `r"(...)"`.
    RawStr,
    /// Backtick name, e.g. `` `my name` ``.
    Backtick,
    /// `#` comment running to (but excluding) the end of the line.
    Comment,
    /// Operator or punctuation, e.g. `<-`, `::`, `%>%`, `(`, `,`.
    Op,
}

/// A single lexical token with its source position.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Token {
    /// Byte offset of the first character.
    pub start: usize,
    /// Byte offset just past the last character.
    pub end: usize,
    /// 1-based line of the first character.
    pub line1: i32,
    /// 1-based column of the first character.
    pub col1: i32,
    /// 1-based line of the last character.
    pub line2: i32,
    /// 1-based column of the last character.
    pub col2: i32,
    /// Lexical kind.
    pub kind: Kind,
}

impl Token {
    /// Source text of the token.
    pub fn text<'a>(&self, src: &'a str) -> &'a str {
        &src[self.start..self.end]
    }

    /// `true` when the token is the operator `op`.
    pub fn is_op(&self, src: &str, op: &str) -> bool {
        self.kind == Kind::Op && self.text(src) == op
    }

    /// `true` when the token is the identifier `name`.
    pub fn is_ident(&self, src: &str, name: &str) -> bool {
        self.kind == Kind::Ident && self.text(src) == name
    }

    /// `true` for a closing bracket.
    pub fn is_close(&self, src: &str) -> bool {
        self.kind == Kind::Op && matches!(self.text(src), ")" | "]" | "}")
    }
}

/// Number of bytes in the UTF-8 character whose lead byte is `b`.
///
/// Callers only pass a lead byte from a valid `&str`, so this does not validate
/// the sequence.
#[inline]
fn utf8_char_len(b: u8) -> usize {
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

/// `char::is_whitespace` restricted to ASCII, including `\v`, which
/// `u8::is_ascii_whitespace` omits.
#[inline]
fn is_ascii_space(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c)
}

/// Advance a 1-based line/column pair over `bytes`, counting characters (lead
/// bytes) rather than bytes.
#[inline]
fn advance_bytes(bytes: &[u8], line: &mut i32, col: &mut i32) {
    for &b in bytes {
        if b == b'\n' {
            *line += 1;
            *col = 1;
        } else if b & 0xC0 != 0x80 {
            *col += 1;
        }
    }
}

/// Exclusive end byte offset of the R raw string starting at `start`.
///
/// All delimiters are ASCII, so scanning bytes cannot confuse them with the
/// continuation bytes of a multi-byte character.
fn raw_string_end_bytes(bytes: &[u8], start: usize) -> Option<usize> {
    let n = bytes.len();
    if start + 1 >= n {
        return None;
    }
    let quote = bytes[start + 1];
    if quote != b'"' && quote != b'\'' {
        return None;
    }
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
    let mut m = k + 1;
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
                return Some(p + 1);
            }
        }
        m += 1;
    }
    Some(n)
}

/// Exclusive end index of the R raw string starting at `start`.
///
/// `start` must point at the `r` / `R`. Returns `None` when the sequence is not
/// a raw string opener. An unterminated raw string extends to the end of the
/// input, mirroring R's own lexer.
pub fn raw_string_end(chars: &[char], start: usize) -> Option<usize> {
    let n = chars.len();
    if start + 1 >= n {
        return None;
    }
    let quote = chars[start + 1];
    if quote != '"' && quote != '\'' {
        return None;
    }
    let mut k = start + 2;
    let mut dashes = 0usize;
    while k < n && chars[k] == '-' {
        dashes += 1;
        k += 1;
    }
    if k >= n {
        return None;
    }
    let close = match chars[k] {
        '(' => ')',
        '[' => ']',
        '{' => '}',
        _ => return None,
    };
    let mut m = k + 1;
    while m < n {
        if chars[m] == close {
            let mut p = m + 1;
            let mut matched = true;
            for _ in 0..dashes {
                if p >= n || chars[p] != '-' {
                    matched = false;
                    break;
                }
                p += 1;
            }
            if matched && p < n && chars[p] == quote {
                return Some(p + 1);
            }
        }
        m += 1;
    }
    Some(n)
}

fn number_end_bytes(bytes: &[u8], start: usize) -> usize {
    let n = bytes.len();
    if bytes[start] == b'0'
        && start + 1 < n
        && (bytes[start + 1] == b'x' || bytes[start + 1] == b'X')
    {
        let mut j = start + 2;
        while j < n && bytes[j].is_ascii_hexdigit() {
            j += 1;
        }
        if j < n && matches!(bytes[j], b'L' | b'l' | b'i') {
            j += 1;
        }
        return j;
    }

    let mut j = start;
    while j < n && bytes[j].is_ascii_digit() {
        j += 1;
    }
    if j < n && bytes[j] == b'.' {
        j += 1;
        while j < n && bytes[j].is_ascii_digit() {
            j += 1;
        }
    }
    if j < n && (bytes[j] == b'e' || bytes[j] == b'E') {
        let mut k = j + 1;
        if k < n && (bytes[k] == b'+' || bytes[k] == b'-') {
            k += 1;
        }
        if k < n && bytes[k].is_ascii_digit() {
            while k < n && bytes[k].is_ascii_digit() {
                k += 1;
            }
            j = k;
        }
    }
    if j < n && matches!(bytes[j], b'L' | b'l' | b'i') {
        j += 1;
    }
    j
}

fn op_end_bytes(bytes: &[u8], start: usize) -> usize {
    let n = bytes.len();
    let at = |k: usize| -> u8 {
        if k < n {
            bytes[k]
        } else {
            0
        }
    };
    let b = bytes[start];

    // A non-ASCII character is a single-character operator; make sure the
    // token covers the whole UTF-8 sequence instead of splitting it.
    if b >= 0x80 {
        return start + utf8_char_len(b);
    }

    // `%...%` user operators (`%>%`, `%in%`, `%||%`, ...).
    if b == b'%' {
        let mut j = start + 1;
        while j < n && bytes[j] != b'%' && bytes[j] != b'\n' {
            j += 1;
        }
        if j < n && bytes[j] == b'%' {
            return j + 1;
        }
        return start + 1;
    }

    let three = matches!(
        (b, at(start + 1), at(start + 2)),
        (b'<', b'<', b'-') | (b'-', b'>', b'>') | (b':', b':', b':')
    );
    if three {
        return start + 3;
    }

    let two = matches!(
        (b, at(start + 1)),
        (b'<', b'-')
            | (b'-', b'>')
            | (b':', b':')
            | (b':', b'=')
            | (b'=', b'=')
            | (b'!', b'=')
            | (b'<', b'=')
            | (b'>', b'=')
            | (b'&', b'&')
            | (b'|', b'|')
            | (b'|', b'>')
            | (b'*', b'*')
            | (b'=', b'>')
            | (b'^', b'^')
    );
    if two {
        return start + 2;
    }

    start + 1
}

#[inline]
fn is_ident_start_byte(text: &str, bytes: &[u8], i: usize) -> bool {
    let b = bytes[i];
    if b < 0x80 {
        b.is_ascii_alphabetic() || b == b'.' || b == b'_'
    } else {
        text[i..].chars().next().unwrap().is_alphabetic()
    }
}

/// Exclusive end byte offset of the identifier starting at `start`.
fn ident_end_bytes(text: &str, bytes: &[u8], start: usize) -> usize {
    let n = bytes.len();
    let mut j = start + utf8_char_len(bytes[start]);
    while j < n {
        let b = bytes[j];
        if b < 0x80 {
            if b.is_ascii_alphanumeric() || b == b'.' || b == b'_' {
                j += 1;
            } else {
                break;
            }
        } else {
            let c = text[j..].chars().next().unwrap();
            if c.is_alphanumeric() || c == '.' || c == '_' {
                j += c.len_utf8();
            } else {
                break;
            }
        }
    }
    j
}

fn push_token(
    out: &mut Vec<Token>,
    bytes: &[u8],
    start: usize,
    end: usize,
    kind: Kind,
    line: &mut i32,
    col: &mut i32,
) {
    let line1 = *line;
    let col1 = *col;
    let mut line2 = line1;
    let mut col2 = col1;
    for &b in &bytes[start..end] {
        if b == b'\n' {
            line2 = *line;
            col2 = *col;
            *line += 1;
            *col = 1;
        } else if b & 0xC0 != 0x80 {
            line2 = *line;
            col2 = *col;
            *col += 1;
        }
    }
    out.push(Token {
        start,
        end,
        line1,
        col1,
        line2,
        col2,
        kind,
    });
}

/// Tokenize `text`.
///
/// Whitespace is dropped; comments are kept as [`Kind::Comment`] tokens so that
/// callers can decide whether to skip them.
pub fn tokenize(text: &str) -> Vec<Token> {
    let bytes = text.as_bytes();
    let n = bytes.len();
    let mut out: Vec<Token> = Vec::new();
    let mut line = 1i32;
    let mut col = 1i32;
    let mut i = 0usize;

    while i < n {
        let b = bytes[i];

        if is_ascii_space(b) {
            advance_bytes(&bytes[i..i + 1], &mut line, &mut col);
            i += 1;
            continue;
        }
        if b >= 0x80 {
            let c = text[i..].chars().next().unwrap();
            if c.is_whitespace() {
                let len = c.len_utf8();
                advance_bytes(&bytes[i..i + len], &mut line, &mut col);
                i += len;
                continue;
            }
        }

        if b == b'#' {
            let mut j = i;
            while j < n && bytes[j] != b'\n' {
                j += 1;
            }
            push_token(&mut out, bytes, i, j, Kind::Comment, &mut line, &mut col);
            i = j;
            continue;
        }

        if (b == b'r' || b == b'R') && i + 1 < n && (bytes[i + 1] == b'"' || bytes[i + 1] == b'\'')
        {
            if let Some(end) = raw_string_end_bytes(bytes, i) {
                push_token(&mut out, bytes, i, end, Kind::RawStr, &mut line, &mut col);
                i = end;
                continue;
            }
        }

        if b == b'"' || b == b'\'' {
            let quote = b;
            let mut j = i + 1;
            while j < n {
                let bj = bytes[j];
                if bj == b'\\' {
                    // Skip the escaped character, which may be multi-byte.
                    j += 1;
                    if j < n {
                        j += utf8_char_len(bytes[j]);
                    }
                    continue;
                }
                if bj == quote {
                    j += 1;
                    break;
                }
                j += 1;
            }
            let end = j.min(n);
            push_token(&mut out, bytes, i, end, Kind::Str, &mut line, &mut col);
            i = end;
            continue;
        }

        if b == b'`' {
            let mut j = i + 1;
            while j < n {
                let bj = bytes[j];
                if bj == b'\\' {
                    j += 1;
                    if j < n {
                        j += utf8_char_len(bytes[j]);
                    }
                    continue;
                }
                if bj == b'`' {
                    j += 1;
                    break;
                }
                j += 1;
            }
            let end = j.min(n);
            push_token(&mut out, bytes, i, end, Kind::Backtick, &mut line, &mut col);
            i = end;
            continue;
        }

        let number_start =
            b.is_ascii_digit() || (b == b'.' && i + 1 < n && bytes[i + 1].is_ascii_digit());
        if number_start {
            let end = number_end_bytes(bytes, i);
            push_token(&mut out, bytes, i, end, Kind::Num, &mut line, &mut col);
            i = end;
            continue;
        }

        if is_ident_start_byte(text, bytes, i) {
            let end = ident_end_bytes(text, bytes, i);
            push_token(&mut out, bytes, i, end, Kind::Ident, &mut line, &mut col);
            i = end;
            continue;
        }

        let end = op_end_bytes(bytes, i);
        push_token(&mut out, bytes, i, end, Kind::Op, &mut line, &mut col);
        i = end;
    }

    out
}

/// Index of the next token that is not a comment, starting at `from`.
pub fn next_sig(tokens: &[Token], from: usize) -> Option<usize> {
    let mut k = from;
    while k < tokens.len() {
        if tokens[k].kind != Kind::Comment {
            return Some(k);
        }
        k += 1;
    }
    None
}

/// Index of the previous token that is not a comment, starting at `from - 1`.
pub fn prev_sig(tokens: &[Token], from: usize) -> Option<usize> {
    let mut k = from;
    while k > 0 {
        k -= 1;
        if tokens[k].kind != Kind::Comment {
            return Some(k);
        }
    }
    None
}

/// Index of the bracket closing the one opened at `open`.
pub fn matching_close(tokens: &[Token], src: &str, open: usize) -> Option<usize> {
    let mut depth = 0i32;
    // Iterate the suffix directly: `tokens.iter().enumerate().skip(open)`
    // still walks every token before `open`, which is wasted work for calls
    // late in a file.
    for (offset, tok) in tokens.get(open..).unwrap_or_default().iter().enumerate() {
        let k = open + offset;
        if tok.kind != Kind::Op {
            continue;
        }
        match tok.text(src) {
            "(" | "[" | "{" => depth += 1,
            ")" | "]" | "}" => {
                depth -= 1;
                if depth == 0 {
                    return Some(k);
                }
            }
            _ => {}
        }
    }
    None
}

/// Token-index ranges `[start, end)` of the top-level arguments between the
/// brackets at `open` and `close`.
///
/// Empty arguments (a trailing comma) are returned as empty ranges; callers
/// should drop them.
pub fn split_args(tokens: &[Token], src: &str, open: usize, close: usize) -> Vec<(usize, usize)> {
    let mut out: Vec<(usize, usize)> = Vec::new();
    let mut start = open + 1;
    let mut depth = 0i32;
    for (offset, tok) in tokens
        .get(open + 1..close)
        .unwrap_or_default()
        .iter()
        .enumerate()
    {
        let k = open + 1 + offset;
        if tok.kind != Kind::Op {
            continue;
        }
        match tok.text(src) {
            "(" | "[" | "{" => depth += 1,
            ")" | "]" | "}" => depth -= 1,
            "," if depth == 0 => {
                out.push((start, k));
                start = k + 1;
            }
            _ => {}
        }
    }
    out.push((start, close));
    out
}

/// Drop leading and trailing comment tokens from a token range.
pub fn trim_range(tokens: &[Token], from: usize, to: usize) -> Option<(usize, usize)> {
    let mut a = from;
    while a < to && tokens[a].kind == Kind::Comment {
        a += 1;
    }
    let mut b = to;
    while b > a && tokens[b - 1].kind == Kind::Comment {
        b -= 1;
    }
    if a >= b {
        None
    } else {
        Some((a, b))
    }
}

/// `base::trimws()` with the default `[ \t\r\n]` character set.
pub fn trim_ws(s: &str) -> &str {
    s.trim_matches(|c| matches!(c, ' ' | '\t' | '\r' | '\n' | '\u{b}'))
}

/// `gsub("^[`\"']|[`\"']$", "", s)`: strip one pair of surrounding quotes.
///
/// The quotes are ASCII, so this can look at the first and last byte instead of
/// collecting the whole name into a `Vec<char>`. The returned slice is always a
/// valid `&str`: when it is shortened, both removed bytes are ASCII quotes, so
/// the new boundaries stay on character boundaries.
pub fn strip_name_ref(s: &str) -> &str {
    let bytes = s.as_bytes();
    let is_quote = |b: u8| b == b'`' || b == b'"' || b == b'\'';
    if bytes.len() >= 2 && is_quote(bytes[0]) && is_quote(bytes[bytes.len() - 1]) {
        &s[1..s.len() - 1]
    } else {
        s
    }
}

/// Owning version of [`strip_name_ref`].
pub fn strip_name(s: &str) -> String {
    strip_name_ref(s).to_string()
}

/// Replace every `\s*\n\s*` run with a single space, like
/// `gsub("\\s*\n\\s*", " ", x)`.
pub fn collapse_newlines(s: &str) -> String {
    // Most defaults are single-line; avoid both the scan and the allocation.
    if !s.contains('\n') {
        return s.to_string();
    }

    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\n' {
            // The characters removed by `\s*` before a newline are ASCII, so
            // inspecting the last byte is enough (and cheaper than `pop`ing
            // until a char comparison fails).
            while matches!(out.as_bytes().last(), Some(b' ' | b'\t' | b'\r')) {
                out.pop();
            }
            out.push(' ');
            while matches!(chars.peek().copied(), Some(' ' | '\t' | '\r')) {
                chars.next();
            }
        } else {
            out.push(ch);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{collapse_newlines, strip_name, strip_name_ref, tokenize, Kind, Token};

    fn kinds(src: &str) -> Vec<(Kind, &str)> {
        tokenize(src)
            .iter()
            .map(|tok| (tok.kind, tok.text(src)))
            .collect()
    }

    #[test]
    fn tokenizes_code_and_positions() {
        let src = "f <- function(path = \"x\") NULL";
        let tokens = tokenize(src);
        let names: Vec<_> = tokens.iter().map(|tok| tok.text(src)).collect();
        assert_eq!(
            names,
            ["f", "<-", "function", "(", "path", "=", "\"x\"", ")", "NULL"]
        );
        assert_eq!(tokens[0].kind, Kind::Ident);
        assert_eq!(tokens[1].kind, Kind::Op);
        assert_eq!(tokens[6].kind, Kind::Str);
        assert_eq!((tokens[0].line1, tokens[0].col1), (1, 1));
        assert_eq!((tokens[4].line1, tokens[4].col1), (1, 15));
    }

    #[test]
    fn keeps_strings_comments_and_raw_strings_whole() {
        assert_eq!(
            kinds("x <- \"a # b\" # c\n y <- r\"(a\nb)\""),
            [
                (Kind::Ident, "x"),
                (Kind::Op, "<-"),
                (Kind::Str, "\"a # b\""),
                (Kind::Comment, "# c"),
                (Kind::Ident, "y"),
                (Kind::Op, "<-"),
                (Kind::RawStr, "r\"(a\nb)\""),
            ]
        );
    }

    #[test]
    fn handles_escapes_and_multiline_strings() {
        assert_eq!(
            kinds("x <- \"a\\\"b\"\ny <- 'a\\变量b'"),
            [
                (Kind::Ident, "x"),
                (Kind::Op, "<-"),
                (Kind::Str, "\"a\\\"b\""),
                (Kind::Ident, "y"),
                (Kind::Op, "<-"),
                (Kind::Str, "'a\\变量b'"),
            ]
        );
    }

    #[test]
    fn counts_columns_in_characters() {
        let src = "变量 <- function(路径 = \"x\") NULL";
        let tokens = tokenize(src);
        assert_eq!(tokens[0].text(src), "变量");
        assert_eq!(tokens[0].col1, 1);
        let path = tokens.iter().find(|tok| tok.text(src) == "路径").unwrap();
        assert_eq!(path.col1, 16);
    }

    #[test]
    fn handles_operators() {
        assert_eq!(
            kinds("a <<- b |> c %>% d ::: e := f"),
            [
                (Kind::Ident, "a"),
                (Kind::Op, "<<-"),
                (Kind::Ident, "b"),
                (Kind::Op, "|>"),
                (Kind::Ident, "c"),
                (Kind::Op, "%>%"),
                (Kind::Ident, "d"),
                (Kind::Op, ":::"),
                (Kind::Ident, "e"),
                (Kind::Op, ":="),
                (Kind::Ident, "f"),
            ]
        );
    }

    #[test]
    fn strips_one_pair_of_surrounding_quotes() {
        assert_eq!(strip_name_ref("`a b`"), "a b");
        assert_eq!(strip_name_ref("\"x\""), "x");
        assert_eq!(strip_name_ref("plain"), "plain");
        assert_eq!(strip_name("`a b`"), "a b");
    }

    #[test]
    fn collapses_newline_runs() {
        assert_eq!(collapse_newlines("a\nb"), "a b");
        assert_eq!(collapse_newlines("a  \n\t b"), "a b");
        assert_eq!(collapse_newlines("a\r\nb"), "a b");
        assert_eq!(collapse_newlines("plain"), "plain");
    }

    #[test]
    fn token_text_is_the_original_slice() {
        let src = "x <- 1";
        let tokens: Vec<Token> = tokenize(src);
        assert_eq!(tokens[2].text(src), "1");
    }
}
