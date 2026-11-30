//! DESCRIPTION parsing for `use_vendor()`.
//!
//! The R implementation used the `desc` package for three things: reading a
//! field, extracting the license SPDX identifier and turning `Authors@R` into
//! names. Those are small, well-defined pieces of the DCF/R syntax, so they are
//! parsed here and the package no longer needs `desc` to inspect the vendor.

use rpkgkit_r_syntax::{matching_close, next_sig, split_args, tokenize, trim_range, Kind, Token};

/// One `Name: value` field of a DCF record.
///
/// Continuation lines are joined with `\n`, which is what `desc$get_field()`
/// returns for a multi-line field.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Field {
    pub(crate) name: String,
    pub(crate) value: String,
}

/// Parse the first record of a DCF file. Blank lines end the record, as they do
/// in `read.dcf()`.
pub(crate) fn parse_dcf(text: &str) -> Vec<Field> {
    let mut fields: Vec<Field> = Vec::new();
    for line in text.lines() {
        if line.trim().is_empty() {
            if fields.is_empty() {
                continue;
            }
            break;
        }
        if line.starts_with(' ') || line.starts_with('\t') {
            if let Some(last) = fields.last_mut() {
                last.value.push('\n');
                last.value.push_str(line.trim_start());
            }
            continue;
        }
        if let Some((name, value)) = line.split_once(':') {
            fields.push(Field {
                name: name.trim().to_string(),
                value: value.trim_start().to_string(),
            });
        }
    }
    fields
}

/// The value of `name`, compared case-insensitively as DCF does.
pub(crate) fn field<'a>(fields: &'a [Field], name: &str) -> Option<&'a str> {
    fields
        .iter()
        .find(|field| field.name.eq_ignore_ascii_case(name))
        .map(|field| field.value.as_str())
}

/// `desc$get_field("Version")`, with `"unknown"` for a missing field.
pub(crate) fn version(text: &str) -> String {
    field(&parse_dcf(text), "Version")
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "unknown".to_string())
}

/// `desc$get_field("License")`, falling back to the input when the caller
/// passed the field value rather than a whole DESCRIPTION.
pub(crate) fn license_value(text: &str) -> String {
    match field(&parse_dcf(text), "License") {
        Some(value) => value.to_string(),
        None => text.to_string(),
    }
}

/// The primary SPDX identifier: the first token before `|` or `+`, trimmed.
pub(crate) fn license_spdx(license: &str) -> String {
    license
        .split(['|', '+'])
        .next()
        .unwrap_or("")
        .trim()
        .to_string()
}

/// One `person()` entry of `Authors@R`.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Person {
    pub(crate) given: String,
    pub(crate) family: String,
    pub(crate) email: String,
    pub(crate) role: Vec<String>,
    pub(crate) comment: String,
}

impl Person {
    /// `true` for a creator or author, the roles `use_vendor()` attributes.
    pub(crate) fn is_author(&self) -> bool {
        self.role.iter().any(|role| role == "cre" || role == "aut")
    }

    /// `paste(given, family)` with surrounding whitespace removed.
    pub(crate) fn display_name(&self) -> String {
        format!("{} {}", self.given.trim(), self.family.trim())
            .trim()
            .to_string()
    }
}

/// Parse every `person()` call of an `Authors@R` value.
pub(crate) fn parse_authors(text: &str) -> Vec<Person> {
    let tokens = tokenize(text);
    let mut people = Vec::new();
    for (k, token) in tokens.iter().enumerate() {
        if token.kind != Kind::Ident || token.text(text) != "person" {
            continue;
        }
        let open = match next_sig(&tokens, k + 1) {
            Some(open) if tokens[open].is_op(text, "(") => open,
            _ => continue,
        };
        let close = match matching_close(&tokens, text, open) {
            Some(close) => close,
            None => continue,
        };
        people.push(parse_person(&tokens, text, open, close));
    }
    people
}

fn parse_person(tokens: &[Token], src: &str, open: usize, close: usize) -> Person {
    let mut person = Person::default();
    let mut positional = 0usize;

    for range in split_args(tokens, src, open, close) {
        let (from, to) = match trim_range(tokens, range.0, range.1) {
            Some(range) => range,
            None => {
                // `person("A", "B", , "mail")`: the empty third argument is
                // still the `middle` slot.
                positional += 1;
                continue;
            }
        };

        let first = from;
        let second = next_sig(tokens, first + 1).filter(|&k| k < to);
        let named = tokens[first].kind == Kind::Ident
            && matches!(second, Some(k) if tokens[k].is_op(src, "="));

        if named {
            let name = tokens[first].text(src);
            let value_from = second.unwrap() + 1;
            let value = parse_value(tokens, src, value_from, to);
            match name {
                "given" | "first" => person.given = value.text,
                "family" | "last" => person.family = value.text,
                "email" => person.email = value.text,
                "role" => person.role = value.items,
                "comment" => person.comment = value.text,
                _ => {}
            }
            continue;
        }

        let value = parse_value(tokens, src, from, to);
        match positional {
            0 => person.given = value.text,
            1 => person.family = value.text,
            2 => {} // middle name, never attributed
            3 => person.email = value.text,
            4 => person.role = value.items,
            5 => person.comment = value.text,
            _ => {}
        }
        positional += 1;
    }

    person
}

#[derive(Default)]
struct Value {
    text: String,
    items: Vec<String>,
}

/// A string, `c("a", "b")` or `NULL` argument value.
fn parse_value(tokens: &[Token], src: &str, from: usize, to: usize) -> Value {
    let from = match next_sig(tokens, from) {
        Some(k) if k < to => k,
        _ => return Value::default(),
    };
    let last = match prev_sig_before(tokens, to) {
        Some(k) if k >= from => k,
        _ => return Value::default(),
    };

    if tokens[from].kind == Kind::Ident && tokens[from].text(src) == "NULL" {
        return Value::default();
    }

    // `c("aut", "cre")` and the rare `c(person(...))` role vector.
    if tokens[from].kind == Kind::Ident
        && tokens[from].text(src) == "c"
        && matches!(next_sig(tokens, from + 1), Some(k) if tokens[k].is_op(src, "("))
    {
        let open = next_sig(tokens, from + 1).unwrap();
        if let Some(close) = matching_close(tokens, src, open) {
            let items: Vec<String> = split_args(tokens, src, open, close)
                .into_iter()
                .filter_map(|range| {
                    let (a, b) = trim_range(tokens, range.0, range.1)?;
                    let token = &tokens[a];
                    (a == b - 1).then(|| string_value(token, src))
                })
                .collect();
            let text = items.join(", ");
            return Value { text, items };
        }
    }

    if from == last && matches!(tokens[from].kind, Kind::Str | Kind::RawStr) {
        let text = string_value(&tokens[from], src);
        return Value {
            items: vec![text.clone()],
            text,
        };
    }

    // Anything else (a symbol, an expression): keep its source text.
    let text = src[tokens[from].start..tokens[last].end].to_string();
    Value {
        items: vec![text.clone()],
        text,
    }
}

fn prev_sig_before(tokens: &[Token], to: usize) -> Option<usize> {
    let mut k = to;
    while k > 0 {
        k -= 1;
        if tokens[k].kind != Kind::Comment {
            return Some(k);
        }
    }
    None
}

/// Text of an R string token, without its quotes and with escapes resolved.
fn string_value(token: &Token, src: &str) -> String {
    let raw = token.text(src);
    match token.kind {
        Kind::Str => unescape_string(raw),
        Kind::RawStr => raw_string_content(raw),
        _ => raw.to_string(),
    }
}

fn unescape_string(raw: &str) -> String {
    let chars: Vec<char> = raw.chars().collect();
    if chars.len() < 2 {
        return raw.to_string();
    }
    let quote = chars[0];
    let mut out = String::new();
    let mut i = 1usize;
    while i + 1 < chars.len() {
        let ch = chars[i];
        if ch != '\\' {
            out.push(ch);
            i += 1;
            continue;
        }
        i += 1;
        if i + 1 >= chars.len() {
            break;
        }
        let escaped = chars[i];
        match escaped {
            'n' => out.push('\n'),
            't' => out.push('\t'),
            'r' => out.push('\r'),
            '0' => out.push('\0'),
            '\\' => out.push('\\'),
            '"' => out.push('"'),
            '\'' => out.push('\''),
            '`' => out.push('`'),
            other if other == quote => out.push(other),
            other => {
                out.push('\\');
                out.push(other);
            }
        }
        i += 1;
    }
    out
}

fn raw_string_content(raw: &str) -> String {
    // r"(...)" / r"---(...)---"
    let chars: Vec<char> = raw.chars().collect();
    let mut i = 0usize;
    if chars.get(i).is_some_and(|c| *c == 'r' || *c == 'R') {
        i += 1;
    }
    if i >= chars.len() {
        return raw.to_string();
    }
    i += 1; // quote
    let mut dashes = 0usize;
    while i < chars.len() && chars[i] == '-' {
        dashes += 1;
        i += 1;
    }
    if i >= chars.len() {
        return raw.to_string();
    }
    i += 1; // opening bracket
    let end = chars.len().saturating_sub(1 + dashes + 1);
    if i >= end {
        return String::new();
    }
    chars[i..end].iter().collect()
}

/// Names and a single `A, B and C` string for the creator/author entries.
pub(crate) fn author_names(people: &[Person]) -> (Vec<String>, String) {
    let names: Vec<String> = people
        .iter()
        .filter(|person| person.is_author())
        .map(Person::display_name)
        .filter(|name| !name.is_empty())
        .collect();
    let author_str = match names.len() {
        0 => String::new(),
        1 => names[0].clone(),
        len => format!("{} and {}", names[..len - 1].join(", "), names[len - 1]),
    };
    (names, author_str)
}

/// `Authors@R` value of a whole DESCRIPTION, or the input when it already is
/// the value.
pub(crate) fn authors_value(text: &str) -> String {
    match field(&parse_dcf(text), "Authors@R") {
        Some(value) => value.to_string(),
        None => text.to_string(),
    }
}

/// Append `entries` to an `Authors@R` value, keeping the existing people.
pub(crate) fn append_authors(value: &str, entries: &[String]) -> String {
    if entries.is_empty() {
        return value.to_string();
    }
    let trimmed = value.trim();
    let addition = entries.join(",\n    ");
    if trimmed.is_empty() || trimmed == "NULL" {
        return format!("c(\n    {addition}\n  )");
    }

    let head = trimmed.split('(').next().unwrap_or("").trim();
    if head == "c" {
        if let Some(close) = trimmed.rfind(')') {
            let before = trimmed[..close].trim_end();
            let after = &trimmed[close..];
            let separator = if before.ends_with('(') { "" } else { ",\n    " };
            return format!("{before}{separator}{addition}{after}");
        }
    }

    format!("c(\n    {trimmed},\n    {addition}\n  )")
}

/// Quote one string as an R literal.
pub(crate) fn r_quote(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for ch in value.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            other => out.push(other),
        }
    }
    out.push('"');
    out
}

/// A `person(...)` entry for the target package's `Authors@R`.
pub(crate) fn contributor_entry(person: &Person, repo: &str, repo_url: &str) -> String {
    let mut args: Vec<String> = Vec::new();
    if !person.given.trim().is_empty() {
        args.push(format!("given = {}", r_quote(person.given.trim())));
    }
    if !person.family.trim().is_empty() {
        args.push(format!("family = {}", r_quote(person.family.trim())));
    }
    if !person.email.trim().is_empty() {
        args.push(format!("email = {}", r_quote(person.email.trim())));
    }
    args.push("role = c(\"ctb\", \"cph\")".to_string());
    args.push(format!(
        "comment = {}",
        r_quote(&format!("Author of the included {repo} code ({repo_url})"))
    ));
    format!("person({})", args.join(", "))
}

/// Outcome of [`update_description()`], mirroring the messages R prints.
#[derive(Debug, Default, PartialEq)]
pub(crate) struct UpdateResult {
    pub(crate) added: bool,
    pub(crate) skipped: bool,
    pub(crate) copyright: Option<String>,
}

/// Add the vendor authors to `Authors@R` and extend `Copyright`.
///
/// The file is edited textually so that the rest of the DESCRIPTION keeps its
/// original formatting.
pub(crate) fn update_description(
    path: &str,
    people: &[Person],
    repo: &str,
    repo_url: &str,
) -> std::io::Result<UpdateResult> {
    let desc_path = std::path::Path::new(path).join("DESCRIPTION");
    let mut text = std::fs::read_to_string(&desc_path)?;
    let mut result = UpdateResult::default();

    let existing_authors = field(&parse_dcf(&text), "Authors@R")
        .unwrap_or("")
        .to_string();
    let entries: Vec<String> = people
        .iter()
        .filter(|person| person.is_author())
        .map(|person| contributor_entry(person, repo, repo_url))
        .collect();

    if existing_authors.contains(repo_url) {
        result.skipped = true;
    } else if !entries.is_empty() {
        let value = append_authors(&existing_authors, &entries);
        text = replace_field(&text, "Authors@R", &value);
        result.added = true;
    }

    let (_, author_str) = author_names(people);
    if !author_str.is_empty() {
        let copyright = format!("{author_str} (for the {repo} code included in R/vendor-{repo}.R)");
        let existing = field(&parse_dcf(&text), "Copyright")
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty());
        let value = match existing {
            Some(existing) => format!("{existing}; {copyright}"),
            None => copyright.clone(),
        };
        text = replace_field(&text, "Copyright", &value);
        result.copyright = Some(copyright);
    }

    std::fs::write(&desc_path, text)?;
    Ok(result)
}

fn line_starts_with_field(line: &str, name: &str) -> bool {
    line.len() > name.len()
        && line.is_char_boundary(name.len())
        && line[..name.len()].eq_ignore_ascii_case(name)
        && line.as_bytes()[name.len()] == b':'
}

fn replace_field(text: &str, name: &str, value: &str) -> String {
    let mut out = String::with_capacity(text.len() + value.len());
    let mut replaced = false;
    let mut lines = text.lines().peekable();

    while let Some(line) = lines.next() {
        if !replaced && line_starts_with_field(line, name) {
            while let Some(next) = lines.peek() {
                if next.starts_with(' ') || next.starts_with('\t') {
                    lines.next();
                } else {
                    break;
                }
            }
            out.push_str(&format_field(name, value));
            replaced = true;
            continue;
        }
        out.push_str(line);
        out.push('\n');
    }

    if !replaced {
        if !out.is_empty() && !out.ends_with('\n') {
            out.push('\n');
        }
        out.push_str(&format_field(name, value));
    }

    out
}

fn format_field(name: &str, value: &str) -> String {
    let mut out = format!("{name}:");
    let mut lines = value.lines();
    if let Some(first) = lines.next() {
        out.push(' ');
        out.push_str(first.trim_end());
    }
    for line in lines {
        out.push('\n');
        out.push_str("    ");
        out.push_str(line.trim());
    }
    out.push('\n');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dcf_keeps_continuation_lines() {
        let text = "Package: x\nLicense: MIT | file LICENSE\nAuthors@R: c(\n    person(\"A\", \"B\")\n  )\n";
        let fields = parse_dcf(text);
        assert_eq!(field(&fields, "License"), Some("MIT | file LICENSE"));
        assert!(field(&fields, "Authors@R").unwrap().contains("person"));
    }

    #[test]
    fn license_takes_the_first_identifier() {
        assert_eq!(license_spdx("MIT + file LICENSE"), "MIT");
        assert_eq!(license_spdx("GPL-3"), "GPL-3");
        assert_eq!(license_spdx("Apache-2.0 | MIT"), "Apache-2.0");
    }

    #[test]
    fn authors_are_parsed_from_positional_and_named_arguments() {
        let text = r#"c(
            person("Yuxi", "Yang", , "y@example.com", role = c("aut", "cre")),
            person(given = "Alice", role = "aut"),
            person("Bob", "Jones", role = "ctb")
        )"#;
        let people = parse_authors(text);
        assert_eq!(people.len(), 3);
        assert_eq!(people[0].given, "Yuxi");
        assert_eq!(people[0].email, "y@example.com");
        assert_eq!(people[0].role, vec!["aut", "cre"]);
        assert_eq!(people[1].given, "Alice");
        assert!(!people[2].is_author());
        let (names, author_str) = author_names(&people);
        assert_eq!(names, vec!["Yuxi Yang", "Alice"]);
        assert_eq!(author_str, "Yuxi Yang and Alice");
    }

    #[test]
    fn authors_handle_one_and_zero_entries() {
        let one = parse_authors(r#"person("Alice", "Smith", role = "aut")"#);
        let (names, author_str) = author_names(&one);
        assert_eq!(names, vec!["Alice Smith"]);
        assert_eq!(author_str, "Alice Smith");

        let none = parse_authors(r#"person("Bob", "Jones", role = "ctb")"#);
        let (names, author_str) = author_names(&none);
        assert!(names.is_empty());
        assert_eq!(author_str, "");
    }

    #[test]
    fn authors_append_to_a_c_call() {
        let value = r#"c(person("Original", "Author", role = c("aut", "cre")))"#;
        let out = append_authors(
            value,
            &[r#"person(given = "A", role = c("ctb", "cph"))"#.to_string()],
        );
        assert!(out.starts_with("c(person(\"Original\""));
        assert!(out.contains("person(given = \"A\""));
        assert!(out.ends_with(')'));
    }

    #[test]
    fn authors_append_to_an_empty_call() {
        assert_eq!(
            append_authors("c()", &[r#"person(role = "ctb")"#.to_string()]),
            r#"c(person(role = "ctb"))"#
        );
    }
}
