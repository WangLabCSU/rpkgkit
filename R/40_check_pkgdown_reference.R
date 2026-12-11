#' Check that all exported functions are listed in pkgdown reference
#'
#' Parses the `NAMESPACE` and `_pkgdown.yml` (if present) and reports any
#' exported functions that are missing from the pkgdown reference index.
#'
#' Names are compared after stripping surrounding quotes and backticks, so
#' non-syntactic names (for example an operator written as `export("op")` in
#' `NAMESPACE` and wrapped in backticks in `_pkgdown.yml`) are matched
#' correctly. Common pkgdown selection helpers (`starts_with()`,
#' `ends_with()`, `contains()`, `matches()`, `all_of()`, `any_of()` and
#' `everything()`) are supported, and entries prefixed with `-` are treated as
#' explicit exclusions, which are never reported as missing.
#'
#' @param pkg Character. Path to the package root directory.
#'   Defaults to the current RStudio project or `"."`.
#'
#' @return Invisibly returns a character vector of missing function names,
#'   or `NULL` if `_pkgdown.yml` does not exist. Prints a summary via `cli`.
#'
#' @examples
#' \donttest{
#' dir <- tempdir()
#' usethis::create_package(dir)
#' usethis::proj_set(dir)
#' usethis::use_pkgdown()
#' check_pkgdown_reference(dir)
#' }
#' @export
check_pkgdown_reference <- function(pkg = ".") {
  pkgdown_file <- file.path(pkg, "_pkgdown.yml")

  if (!file.exists(pkgdown_file)) {
    cli::cli_abort(c(
      "x" = "No {.path _pkgdown.yml} found in this package: {.path {pkg}}."
    ))
  }

  rlang::check_installed("yaml")

  namespace_file <- file.path(pkg, "NAMESPACE")
  if (!file.exists(namespace_file)) {
    cli::cli_abort(c("x" = "No {.path NAMESPACE} found in {.path {pkg}}."))
  }

  ns_lines <- readLines(namespace_file, warn = FALSE)
  exported <- parse_namespace_exports(ns_lines)

  pkgdown <- yaml::read_yaml(pkgdown_file)
  reference <- pkgdown[["reference"]]

  if (is.null(reference)) {
    cli::cli_alert_warning(c(
      "{.path _pkgdown.yml} has no {.field reference} section."
    ))
    return(invisible())
  }

  entries <- collect_pkgdown_contents(reference)
  missing <- exported[!pkgdown_entries_cover(entries, exported)]

  if (length(missing) == 0L) {
    cli::cli_alert_success(
      "All {length(exported)} exported functions are listed in pkgdown reference."
    )
    return(invisible(character()))
  }

  cli::cli_alert_danger(
    "{length(missing)} exported function{?s} missing from pkgdown reference,\
     consider using {.code pkgdown::template_reference()} to regenerate the reference:"
  )

  for (func in missing) {
    cli::cli_inform("- {.pkg {func}}")
  }

  invisible(missing)
}

# Split on commas that are not inside quotes.
split_top_level <- function(x) {
  if (length(x) == 0L || !nzchar(trimws(x))) {
    return(character())
  }

  parts <- strsplit(
    x,
    ",(?=(?:[^'\"]*['\"][^'\"]*['\"])*[^'\"]*$)",
    perl = TRUE
  )[[1L]]

  trimws(parts)
}

# Drop one pair of surrounding quotes or backticks.
strip_quotes <- function(x) {
  x <- trimws(x)
  sub("^([`'\"])(.*)\\1$", "\\2", x)
}

# Collect every `contents` entry of the `reference` section.
collect_pkgdown_contents <- function(reference) {
  contents <- if (is.character(reference)) {
    reference
  } else if (is.list(reference) && "contents" %in% names(reference)) {
    reference[["contents"]]
  } else {
    unlist(
      lapply(reference, function(section) {
        if (is.list(section)) section[["contents"]] else NULL
      }),
      use.names = FALSE
    )
  }

  contents <- as.character(unlist(contents, use.names = FALSE))
  contents[!is.na(contents) & nzchar(trimws(contents))]
}

# Extract the names listed in `export()` directives of a NAMESPACE file.
parse_namespace_exports <- function(ns_lines) {
  lines <- trimws(ns_lines)
  lines <- lines[grepl("^export\\s*\\(", lines)]

  if (length(lines) == 0L) {
    return(character())
  }

  exports <- unlist(
    lapply(lines, function(line) {
      inner <- sub("^export\\s*\\(", "", line)
      inner <- sub("\\)\\s*(#.*)?$", "", inner)
      names <- strip_quotes(split_top_level(inner))
      names[nzchar(names)]
    }),
    use.names = FALSE
  )

  unique(exports)
}

is_pkgdown_selector <- function(entry) {
  grepl("^[A-Za-z.][A-Za-z0-9._]*\\s*\\(.*\\)$", entry)
}

parse_pkgdown_selector <- function(entry) {
  matched <- regmatches(
    entry,
    regexec("^([A-Za-z.][A-Za-z0-9._]*)\\s*\\((.*)\\)$", entry)
  )[[1L]]

  if (length(matched) == 0L) {
    return(NULL)
  }

  args <- strip_quotes(split_top_level(matched[[3L]]))
  list(name = matched[[2L]], args = args[nzchar(args)])
}

pkgdown_selector_matches <- function(selector, fn) {
  switch(
    selector$name,
    starts_with = any(startsWith(fn, selector$args)),
    ends_with = any(endsWith(fn, selector$args)),
    contains = any(vapply(
      selector$args,
      function(arg) grepl(arg, fn, fixed = TRUE),
      logical(1L)
    )),
    matches = any(vapply(
      selector$args,
      function(arg) isTRUE(tryCatch(grepl(arg, fn), error = function(e) FALSE)),
      logical(1L)
    )),
    all_of = ,
    any_of = fn %in% selector$args,
    everything = TRUE,
    FALSE
  )
}

pkgdown_entry_matches <- function(entry, fn) {
  if (is_pkgdown_selector(entry)) {
    selector <- parse_pkgdown_selector(entry)
    return(!is.null(selector) && isTRUE(pkgdown_selector_matches(selector, fn)))
  }

  identical(strip_quotes(entry), fn)
}

# Which exported names are covered by the pkgdown `contents` entries?
pkgdown_entries_cover <- function(entries, exported) {
  entries <- trimws(entries)
  negated <- grepl("^-", entries)
  entries <- trimws(sub("^-", "", entries))

  supported <- c(
    "starts_with",
    "ends_with",
    "contains",
    "matches",
    "all_of",
    "any_of",
    "everything"
  )
  unsupported <- unique(unlist(lapply(
    entries[is_pkgdown_selector(entries)],
    function(entry) {
      selector <- parse_pkgdown_selector(entry)
      if (is.null(selector) || selector$name %in% supported) {
        return(NULL)
      }
      selector$name
    }
  )))

  if (length(unsupported) > 0L) {
    cli::cli_warn(c(
      "Cannot evaluate pkgdown selection helper{?s}: {.code {unsupported}}.",
      "i" = "Exports matched only by these helpers may be reported as missing."
    ))
  }

  vapply(
    exported,
    function(fn) {
      included <- any(vapply(
        seq_along(entries),
        function(i) {
          !negated[[i]] && pkgdown_entry_matches(entries[[i]], fn)
        },
        logical(1L)
      ))
      excluded <- any(vapply(
        seq_along(entries),
        function(i) {
          negated[[i]] && pkgdown_entry_matches(entries[[i]], fn)
        },
        logical(1L)
      ))

      included || excluded
    },
    logical(1L)
  )
}
