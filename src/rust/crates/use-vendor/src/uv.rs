//! Rust rewrite of the `use_vendor()` helpers.
//!
//! R keeps the public API and the `cli` messages; the requests to GitHub, the
//! DESCRIPTION parsing, the routing of the vendored files and the generated
//! file contents all live here.

use std::sync::OnceLock;

use extendr_api::prelude::*;
use extendr_api::Result;
use regex::Regex;

use crate::desc::{self, Person};
use crate::files;
use rpkgkit_r_standalone::http::GithubClient;

fn github() -> GithubClient {
    GithubClient::new("")
}

fn github_error(error: impl std::fmt::Display) -> Error {
    Error::Other(error.to_string())
}

fn strings(values: &[String]) -> Strings {
    Strings::from_values(values.to_vec())
}

/// An empty `character(0)` panics in this extendr build, so the R wrappers pass
/// a single `""` sentinel instead. File names, imports and source lines are
/// never empty, so dropping it is safe.
fn strings_arg(values: Strings) -> Vec<String> {
    let out: Vec<String> = values.iter().map(|value| value.to_string()).collect();
    if out.len() == 1 && out[0].is_empty() {
        Vec::new()
    } else {
        out
    }
}

fn optional_string(value: Option<String>) -> Robj {
    match value {
        Some(value) => Robj::from(value),
        None => Robj::from(()),
    }
}

/// Parse `"owner/repo"` or a GitHub URL into the pieces `use_vendor()` needs.
/// @keywords internal
#[extendr]
pub fn uv_repo_spec_parse_rs(pkg: &str, branch: &str) -> Result<List> {
    let spec = pkg
        .strip_prefix("https://github.com/")
        .or_else(|| pkg.strip_prefix("http://github.com/"))
        .unwrap_or(pkg);
    let spec = spec.strip_suffix(".git").unwrap_or(spec);

    if !spec.contains('/') {
        return Err(Error::Other(format!(
            "{pkg} must be in owner/repo form or a GitHub URL."
        )));
    }

    let parts: Vec<&str> = spec.split('/').collect();
    let owner = parts.first().copied().unwrap_or("");
    let repo = parts.get(1).copied().unwrap_or("");
    let repo_url = format!("https://github.com/{owner}/{repo}");
    let desc_url = format!("https://raw.githubusercontent.com/{owner}/{repo}/{branch}/DESCRIPTION");

    Ok(List::from_pairs([
        ("owner", Robj::from(owner)),
        ("repo", Robj::from(repo)),
        ("repo_url", Robj::from(repo_url)),
        ("desc_url", Robj::from(desc_url)),
    ]))
}

/// `GET` a text file, turning an HTTP error into an R error.
/// @keywords internal
#[extendr]
pub fn uv_fetch_text_rs(url: &str) -> Result<String> {
    github().get_raw(url).map_err(github_error)
}

/// `GET` a text file, returning `NULL` for a `404`.
/// @keywords internal
#[extendr]
pub fn uv_fetch_optional_rs(url: &str) -> Result<Robj> {
    github()
        .get_raw_optional(url)
        .map(optional_string)
        .map_err(github_error)
}

fn gpl3_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?i)\bGPL\s*(?:-\s*|\(>=\s*)?3(?:\.0)?\b|\bGNU\s+GENERAL\s+PUBLIC\s+LICENSE\s+Version\s+3\b",
        )
        .expect("the GPL-3 pattern is valid")
    })
}

/// Detect whether the local development package uses GPL-3.
/// @keywords internal
#[extendr]
pub fn uv_local_dev_license_rs(path: &str) -> bool {
    let is_gpl3 = |value: &str| gpl3_regex().is_match(value);
    let root = std::path::Path::new(path);

    let desc_path = root.join("DESCRIPTION");
    if let Ok(text) = std::fs::read_to_string(&desc_path) {
        if desc::field(&desc::parse_dcf(&text), "License").is_some_and(is_gpl3) {
            return true;
        }
    }

    for name in [
        "LICENSE",
        "LICENCE",
        "LICENSE.md",
        "LICENCE.md",
        "LICENSE.txt",
        "LICENCE.txt",
    ] {
        let license_path = root.join(name);
        let Ok(text) = std::fs::read_to_string(&license_path) else {
            continue;
        };
        if is_gpl3(&text) {
            return true;
        }
    }

    false
}

/// Validate the vendor license and return its primary SPDX identifier.
/// @keywords internal
#[extendr]
pub fn uv_license_spdx_rs(license: &str, permissive: Strings) -> Result<String> {
    let spdx = desc::license_spdx(&desc::license_value(license));
    let allowed: Vec<String> = permissive.iter().map(|value| value.to_string()).collect();
    if !allowed.iter().any(|candidate| candidate == &spdx) {
        return Err(Error::Other(format!(
            "Vendor package uses {spdx} license. Only {} can be vendored.",
            allowed.join(", ")
        )));
    }
    Ok(spdx)
}

/// Extract the creator/author entries of an `Authors@R` value.
///
/// Returns the fields of every `person()` entry, an `is_author` flag, the
/// display names of the creators/authors and their `A, B and C` string.
/// @keywords internal
#[extendr]
pub fn uv_desc_authors_rs(text: &str) -> List {
    let people = desc::parse_authors(&desc::authors_value(text));
    let (names, author_str) = desc::author_names(&people);

    let given = strings(&people.iter().map(|p| p.given.clone()).collect::<Vec<_>>());
    let family = strings(&people.iter().map(|p| p.family.clone()).collect::<Vec<_>>());
    let email = strings(&people.iter().map(|p| p.email.clone()).collect::<Vec<_>>());
    let comment = strings(&people.iter().map(|p| p.comment.clone()).collect::<Vec<_>>());
    let role: List = people
        .iter()
        .map(|person| Robj::from(strings(&person.role)))
        .collect();
    let is_author = Logicals::from_values(
        people
            .iter()
            .map(|person| Rbool::from_bool(person.is_author())),
    );

    List::from_pairs([
        ("given", Robj::from(given)),
        ("family", Robj::from(family)),
        ("email", Robj::from(email)),
        ("role", Robj::from(role)),
        ("comment", Robj::from(comment)),
        ("is_author", Robj::from(is_author)),
        ("author_names", Robj::from(strings(&names))),
        ("author_str", Robj::from(author_str)),
    ])
}

/// `Version` field of a DESCRIPTION, or `"unknown"`.
/// @keywords internal
#[extendr]
pub fn uv_desc_version_rs(text: &str) -> String {
    desc::version(text)
}

/// Language kind of a vendored file.
/// @keywords internal
#[extendr]
pub fn uv_file_kind_rs(file: &str) -> String {
    files::file_kind(file).to_string()
}

/// Split vendored files by language.
/// @keywords internal
#[extendr]
pub fn uv_split_files_rs(files: Strings) -> List {
    let files = strings_arg(files);
    let (r, c, cpp, rs) = files::split_files(&files);
    List::from_pairs([
        ("R", Robj::from(strings(&r))),
        ("c", Robj::from(strings(&c))),
        ("cpp", Robj::from(strings(&cpp))),
        ("rs", Robj::from(strings(&rs))),
    ])
}

/// Resolve a vendored file inside the source repository.
/// @keywords internal
#[extendr]
pub fn uv_source_path_rs(file: &str, dir: &str) -> String {
    files::source_path(file, dir)
}

/// Attribution header of a generated vendored file.
/// @keywords internal
#[extendr]
#[allow(clippy::too_many_arguments)]
pub fn uv_header_lines_rs(
    repo: &str,
    repo_url: &str,
    author_str: &str,
    license: &str,
    owner: &str,
    files: Strings,
    vendor_version: &str,
    comment: &str,
    imports: Strings,
    include_imports: bool,
    nocov: bool,
    date: &str,
) -> Strings {
    let files = strings_arg(files);
    let imports = strings_arg(imports);
    strings(&files::header_lines(
        repo,
        repo_url,
        author_str,
        license,
        owner,
        &files,
        vendor_version,
        comment,
        &imports,
        include_imports,
        nocov,
        date,
    ))
}

/// Per-file section separator of a generated vendored file.
/// @keywords internal
#[extendr]
pub fn uv_section_lines_rs(file: &str, comment: &str) -> Strings {
    strings(&files::section_lines(file, comment))
}

/// Package names referenced by vendored R code.
/// @keywords internal
#[extendr]
pub fn uv_extract_imports_rs(lines: Strings) -> Strings {
    let text = strings_arg(lines).join("\n");
    strings(&files::extract_imports(&text))
}

/// Create `inst/vendor/<repo>/` with the license files and a README.
///
/// `contents` is parallel to `names`; a `NULL` element means the file was not
/// found.
/// @keywords internal
#[extendr]
pub fn uv_declare_source_license_rs(
    path: &str,
    repo: &str,
    repo_url: &str,
    names: Strings,
    contents: List,
) -> Result<List> {
    let names: Vec<String> = names.iter().map(|name| name.to_string()).collect();
    let contents: Vec<Option<String>> = contents
        .iter()
        .map(|(_, value)| {
            if value.is_null() {
                None
            } else {
                value.as_str().map(str::to_string)
            }
        })
        .collect();

    let (vendor_dir, found) =
        files::declare_license(path, repo, repo_url, &names, &contents).map_err(github_error)?;

    Ok(List::from_pairs([
        ("vendor_dir", Robj::from(vendor_dir)),
        ("found", Robj::from(strings(&found))),
    ]))
}

/// Write one generated vendored file.
///
/// `contents` is parallel to `files`; every element is a character vector of
/// source lines.
/// @keywords internal
#[extendr]
#[allow(clippy::too_many_arguments)]
pub fn uv_build_file_rs(
    target: &str,
    repo: &str,
    repo_url: &str,
    author_str: &str,
    license: &str,
    owner: &str,
    files: Strings,
    all_files: Strings,
    vendor_version: &str,
    comment: &str,
    imports: Strings,
    include_imports: bool,
    nocov: bool,
    contents: List,
    date: &str,
) -> Result<String> {
    let files = strings_arg(files);
    let all_files = strings_arg(all_files);
    let imports = strings_arg(imports);
    let bodies: Vec<Vec<String>> = contents
        .iter()
        .map(|(_, value)| {
            value
                .as_str_vector()
                .map(|lines| lines.into_iter().map(str::to_string).collect())
                .unwrap_or_default()
        })
        .collect();

    files::build_file(
        target,
        repo,
        repo_url,
        author_str,
        license,
        owner,
        &files,
        &all_files,
        vendor_version,
        comment,
        &imports,
        include_imports,
        nocov,
        &bodies,
        date,
    )
    .map_err(github_error)?;

    Ok(target.to_string())
}

/// Add the vendor authors to `Authors@R` and extend `Copyright`.
///
/// `people` is a list of `list(given, family, email)` entries.
/// @keywords internal
#[extendr]
pub fn uv_update_desc_rs(path: &str, people: List, repo: &str, repo_url: &str) -> Result<List> {
    let people: Vec<Person> = people
        .iter()
        .filter_map(|(_, value)| {
            let fields = value.as_list()?;
            let get = |name: &str| {
                fields
                    .iter()
                    .find(|(key, _)| *key == name)
                    .and_then(|(_, value)| value.as_str().map(str::to_string))
                    .unwrap_or_default()
            };
            Some(Person {
                given: get("given"),
                family: get("family"),
                email: get("email"),
                role: vec!["aut".to_string()],
                comment: String::new(),
            })
        })
        .collect();

    let result = desc::update_description(path, &people, repo, repo_url).map_err(github_error)?;

    Ok(List::from_pairs([
        ("added", Robj::from(result.added)),
        ("skipped", Robj::from(result.skipped)),
        ("copyright", optional_string(result.copyright)),
    ]))
}

extendr_module! {
    mod uv;
    fn uv_repo_spec_parse_rs;
    fn uv_fetch_text_rs;
    fn uv_fetch_optional_rs;
    fn uv_local_dev_license_rs;
    fn uv_license_spdx_rs;
    fn uv_desc_authors_rs;
    fn uv_desc_version_rs;
    fn uv_file_kind_rs;
    fn uv_split_files_rs;
    fn uv_source_path_rs;
    fn uv_header_lines_rs;
    fn uv_section_lines_rs;
    fn uv_extract_imports_rs;
    fn uv_declare_source_license_rs;
    fn uv_build_file_rs;
    fn uv_update_desc_rs;
}
