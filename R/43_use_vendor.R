#' Use a Vendor Package
#'
#' Reference a permissively-licensed R package from GitHub for inclusion in
#' your own R package. This function:
#' - Creates `inst/vendor/pkg/` with LICENSE files and a README
#' - Creates `R/vendor-pkg.R` with attribution header and optional vendored code
#' - Creates `src/vendor-pkg.c`, `src/vendor-pkg.cpp` or
#'   `src/rust/src/vendor-pkg.rs` for vendored C, C++ or Rust sources
#' - Updates `DESCRIPTION` (`Authors@R` and `Copyright` fields)
#' - Prints an acknowledgement snippet for your README
#'
#' @param pkg GitHub repository specification in `"owner/repo"` form or a full
#'   GitHub URL (e.g. `"https://github.com/owner/repo"`).
#' @param ... File paths within the vendor package to copy into your package.
#'   Files are routed by extension: `.R` files are appended to
#'   `R/vendor-pkg.R`, `.c` files to `src/vendor-pkg.c`, `.cpp` files to
#'   `src/vendor-pkg.cpp`, and `.rs` files to `src/rust/src/vendor-pkg.rs`.
#'   Paths without a directory component are looked up in the conventional
#'   directory of their language. If empty (default), only the infrastructure
#'   is set up.
#' @param branch Github repository branch name.  Defaults to `"main"`
#' @param path Path to the target package directory. If \code{NULL}
#'   (the default), uses the current working directory.
#'
#' @return Invisibly returns `NULL`, called for side effects.
#' @export
#'
#' @examples
#' \dontrun{
#' use_vendor("hadley/emo", "R/zzz.R")
#' # C++ and Rust sources are routed to src/ and src/rust/src/
#' use_vendor("wurli/pedant", "R/utils.R", "src/foo.cpp", "src/lib.rs")
#' }
use_vendor <- function(
  pkg,
  ...,
  branch = "main",
  path = NULL
) {
  path <- path %||% "."

  path <- normalizePath(path, mustWork = FALSE)

  # -- Check path is an R package --
  if (!is_pkg(path)) {
    cli::cli_abort(c("x" = "{.path {path}} is not an R package."))
  }

  # -- Parse owner/repo from pkg --
  spec <- repo_spec_parse(pkg = pkg, branch = branch)

  # -- Get vendor DESCRIPTION (local or GitHub) and check license --
  cli::cli_alert_info(
    "Fetching repository information for {.emph {spec$owner}/{spec$repo}}..."
  )
  desc_info <- vendor_fetch_text(spec$desc_url)

  permissive_license <- PERMISSIVE_LICENSE
  if (vendor_local_dev_license(path = path)) {
    permissive_license <- c(permissive_license, "GPL-3")
  }
  license_spdx <- .vendor_desc_license_text(
    desc_text = desc_info,
    permissive = permissive_license
  )
  author_info <- .vendor_desc_authors_text(desc_info)

  # -- Create inst/vendor/pkg/ with LICENSE files and README --
  vendor_declare_source_license(
    path = path,
    owner = spec$owner,
    repo = spec$repo,
    branch = branch,
    repo_url = spec$repo_url
  )

  # -- Route `...` by language before writing the R file --
  # R -> R/vendor-pkg.R, C/C++ -> src/vendor-pkg.c|cpp,
  # Rust -> src/rust/src/vendor-pkg.rs
  dots <- rlang::list2(...)
  vendor_files <- vendor_split_files(dots)

  for (kind in c("c", "cpp", "rs")) {
    if (length(vendor_files[[kind]]) == 0L) {
      next
    }
    vendor_create_source_file(
      path = path,
      kind = kind,
      repo = spec$repo,
      repo_url = spec$repo_url,
      author_str = author_info$author_str,
      license = license_spdx,
      owner = spec$owner,
      branch = branch,
      dots = vendor_files[[kind]],
      desc_vendor = NULL,
      all_files = unlist(dots, use.names = FALSE),
      vendor_version = .vendor_desc_version_text(desc_info)
    )
  }

  # -- Create R/vendor-pkg.R --
  vendor_create_r_file(
    path = path,
    repo = spec$repo,
    repo_url = spec$repo_url,
    author_str = author_info$author_str,
    license = license_spdx,
    owner = spec$owner,
    branch = branch,
    dots = vendor_files$R,
    desc_vendor = NULL,
    all_files = unlist(dots, use.names = FALSE),
    vendor_version = .vendor_desc_version_text(desc_info)
  )

  # -- Update DESCRIPTION --
  vendor_update_desc(
    path = path,
    author_info = author_info,
    repo = spec$repo,
    repo_url = spec$repo_url
  )

  # -- Print acknowledgement snippet --
  cli_inform_colored <- add_colors_to_cli(cli::cli_inform)
  cli_inform_colored(
    "{.red {cli_symbol$checkbox_off}} \
    {.cyan Consider pasting the following statement into README.md}"
  )
  message("")
  message(sprintf(
    paste0(
      "## Acknowledgements\n\n",
      "We would like to thank the following people and projects:\n\n",
      "- The authors of the [%s](%s) package &mdash; **%s** &mdash; ",
      "whose code is included (under %s license) in files named `vendor-%s.*`.\n"
    ),
    spec$repo,
    spec$repo_url,
    author_info$author_str,
    license_spdx,
    spec$repo
  ))

  invisible(NULL)
}


#' Helper: parse a GitHub repo spec from user input
#' @keywords internal
repo_spec_parse <- function(pkg, branch = "main") {
  tryCatch(
    uv_repo_spec_parse_rs(pkg, branch),
    error = function(e) cli::cli_abort(conditionMessage(e))
  )
}

# Project licenses that allow copying the source into a vendor file.
PERMISSIVE_LICENSE <- c(
  "MIT",
  "Apache-2.0",
  "Apache 2.0",
  "BSD-2-Clause",
  "BSD-3-Clause",
  "Unlicense",
  "CC0-1.0",
  "CC0"
)

#' Helper: detect whether the local development package uses GPL-3
#' @keywords internal
vendor_local_dev_license <- function(path = NULL) {
  path <- path %||% "."
  uv_local_dev_license_rs(path)
}

#' Helper: read license SPDX from the vendor's DESCRIPTION License field
#' @keywords internal
vendor_desc_license <- function(desc, permissive = PERMISSIVE_LICENSE) {
  license <- tryCatch(
    desc$get_field("License"),
    error = function(e) ""
  )
  .vendor_desc_license_text(license, permissive)
}

# The GitHub request and the SPDX validation live in Rust; R only prints the
# success message.
.vendor_desc_license_text <- function(
  desc_text,
  permissive = PERMISSIVE_LICENSE
) {
  spdx <- tryCatch(
    uv_license_spdx_rs(desc_text, permissive),
    error = function(e) cli::cli_abort(conditionMessage(e))
  )
  cli::cli_alert_success("Vendor package uses {spdx} license.")
  spdx
}


#' Helper: extract creator and author information from vendor DESCRIPTION
#' @keywords internal
vendor_desc_authors <- function(desc) {
  authors <- tryCatch(
    desc$get_field("Authors@R"),
    error = function(e) ""
  )
  .vendor_desc_authors_text(authors)
}

# `Authors@R` is parsed in Rust; `person()` objects are rebuilt here so the
# public helper keeps the shape callers and tests already rely on.
.vendor_desc_authors_text <- function(desc_text) {
  info <- uv_desc_authors_rs(desc_text)
  keep <- info$is_author

  people <- Map(
    function(given, family, email, role, comment) {
      args <- list(role = role)
      if (nzchar(given)) {
        args$given <- given
      }
      if (nzchar(family)) {
        args$family <- family
      }
      if (nzchar(email)) {
        args$email <- email
      }
      if (nzchar(comment)) {
        args$comment <- comment
      }
      do.call(utils::person, args)
    },
    info$given[keep],
    info$family[keep],
    info$email[keep],
    info$role[keep],
    info$comment[keep]
  )
  names(people) <- NULL

  list(
    author_field = people,
    author_names = info$author_names,
    author_str = info$author_str
  )
}

# The vendor `Version` is read in Rust.
.vendor_desc_version_text <- function(desc_text) {
  uv_desc_version_rs(desc_text)
}


#' Helper: set up inst/vendor/pkg/ with LICENSE files and README
#' @keywords internal
vendor_declare_source_license <- function(
  path = NULL,
  owner = character(1L),
  repo = character(1L),
  branch = character(1L),
  repo_url = character(1L)
) {
  path <- path %||% "."

  # Download LICENSE / LICENSE.md / LICENSE.txt via raw.githubusercontent.com
  license_names <- c("LICENSE", "LICENSE.md", "LICENSE.txt")
  contents <- lapply(license_names, function(name) {
    raw_url <- sprintf(
      "https://raw.githubusercontent.com/%s/%s/%s/%s",
      owner,
      repo,
      branch,
      name
    )
    vendor_fetch_optional(raw_url)
  })
  names(contents) <- license_names

  result <- uv_declare_source_license_rs(
    path = path,
    repo = repo,
    repo_url = repo_url,
    names = license_names,
    contents = contents
  )

  cli::cli_alert_success("Created directory {.file {result$vendor_dir}}.")
  for (name in result$found) {
    cli::cli_alert_success("Copied {.file {name}}.")
  }
  if (length(result$found) == 0L) {
    cli::cli_warn("No LICENSE files found in the {.emph {owner}/{repo}} root.")
  }
  cli::cli_alert_success("Created {.path inst/vendor/{repo}/README.md}.")
  invisible(TRUE)
}


# Where vendored non-R sources land in the target package: `dir` is relative to
# the package root, `ext` is the extension of the single generated file.
VENDOR_SOURCE_LAYOUT <- list(
  c = list(dir = "src", ext = ".c"),
  cpp = list(dir = "src", ext = ".cpp"),
  rs = list(dir = file.path("src", "rust", "src"), ext = ".rs")
)


#' Helper: classify a vendored file by language
#' @keywords internal
vendor_file_kind <- function(file) {
  uv_file_kind_rs(file)
}


#' Helper: split the files passed to `use_vendor(...)` by language
#' @keywords internal
vendor_split_files <- function(files) {
  uv_split_files_rs(.vendor_strings(files %||% character(0L)))
}


#' Helper: resolve the path of a vendored file inside the source repository
#'
#' Files given without a directory component are looked up in the conventional
#' directory of their language (`R/` for R, `src/` for C and C++,
#' `src/rust/src/` for Rust).
#' @keywords internal
vendor_source_path <- function(file, dir = "R") {
  uv_source_path_rs(file, dir)
}


#' Helper: build the attribution header of a vendored file
#' @keywords internal
vendor_header_lines <- function(
  repo,
  repo_url,
  author_str,
  license,
  owner,
  files = character(0L),
  desc_vendor = NULL,
  comment = "#",
  imports = NULL,
  nocov = FALSE
) {
  vendor_version <- if (!is.null(desc_vendor)) {
    tryCatch(
      desc_vendor$get_field("Version"),
      error = function(e) "unknown"
    )
  } else {
    "unknown"
  }

  uv_header_lines_rs(
    repo = repo,
    repo_url = repo_url,
    author_str = author_str,
    license = license,
    owner = owner,
    files = .vendor_strings(files),
    vendor_version = vendor_version,
    comment = comment,
    imports = .vendor_strings(imports %||% character(0L)),
    include_imports = !is.null(imports),
    nocov = nocov,
    date = as.character(Sys.Date())
  )
}


#' Helper: build the per-file section separator of a vendored file
#' @keywords internal
vendor_section_lines <- function(file, comment = "#") {
  uv_section_lines_rs(file, comment)
}


# Helper: create R/vendor-pkg.R
#' @keywords internal
vendor_create_r_file <- function(
  path = NULL,
  repo = character(1L),
  repo_url = character(1L),
  author_str = character(1L),
  license = character(1L),
  owner = character(1L),
  branch = character(1L),
  dots = list(),
  desc_vendor = NULL,
  all_files = NULL,
  vendor_version = NULL
) {
  path <- path %||% "."
  r_path <- file.path(path, "R", sprintf("vendor-%s.R", repo))

  files_to_copy <- unlist(dots, use.names = FALSE) %||% character(0L)

  # -- Download all files first (needed for Imports analysis) --
  downloaded_contents <- list()
  if (length(files_to_copy) > 0L) {
    cli::cli_progress_bar(
      "Downloading src",
      type = "download",
      total = length(files_to_copy)
    )
    for (f in files_to_copy) {
      content <- vendor_download_file(
        owner = owner,
        repo = repo,
        branch = branch,
        path = vendor_source_path(f, dir = "R")
      )
      downloaded_contents[[f]] <- content
      cli::cli_progress_update()
    }
    cli::cli_progress_done()
  }

  # A failed download returns `NULL`; the element is dropped, as it was when
  # the contents were appended in R.
  downloaded_contents <- downloaded_contents[
    !vapply(downloaded_contents, is.null, logical(1L))
  ]
  files_written <- names(downloaded_contents)
  all_content <- unlist(downloaded_contents, use.names = FALSE)

  if (is.null(vendor_version)) {
    vendor_version <- if (!is.null(desc_vendor)) {
      tryCatch(
        desc_vendor$get_field("Version"),
        error = function(e) "unknown"
      )
    } else {
      "unknown"
    }
  }

  uv_build_file_rs(
    target = r_path,
    repo = repo,
    repo_url = repo_url,
    author_str = author_str,
    license = license,
    owner = owner,
    files = .vendor_strings(files_written),
    all_files = .vendor_strings(all_files %||% files_to_copy),
    vendor_version = vendor_version,
    comment = "#",
    imports = .vendor_strings(.vendor_extract_imports(all_content)),
    include_imports = TRUE,
    nocov = TRUE,
    contents = unname(downloaded_contents),
    date = as.character(Sys.Date())
  )
  cli::cli_alert_success("Created {.file {r_path}}.")
  invisible(TRUE)
}


# Helper: create src/vendor-pkg.c, src/vendor-pkg.cpp or
# src/rust/src/vendor-pkg.rs from vendored C, C++ or Rust sources
#' @keywords internal
vendor_create_source_file <- function(
  path = NULL,
  kind = "cpp",
  repo = character(1L),
  repo_url = character(1L),
  author_str = character(1L),
  license = character(1L),
  owner = character(1L),
  branch = character(1L),
  dots = list(),
  desc_vendor = NULL,
  all_files = NULL,
  vendor_version = NULL
) {
  path <- path %||% "."
  layout <- VENDOR_SOURCE_LAYOUT[[kind]]
  if (is.null(layout)) {
    cli::cli_abort(c(
      "x" = "Unknown vendored source kind {.val {kind}}.",
      "i" = "Supported kinds are {.val {names(VENDOR_SOURCE_LAYOUT)}}."
    ))
  }

  files_to_copy <- unlist(dots, use.names = FALSE) %||% character(0L)
  if (length(files_to_copy) == 0L) {
    return(invisible(FALSE))
  }

  target_path <- file.path(
    path,
    layout$dir,
    sprintf("vendor-%s%s", repo, layout$ext)
  )

  # -- Download all files first --
  downloaded_contents <- list()
  cli::cli_progress_bar(
    "Downloading src",
    type = "download",
    total = length(files_to_copy)
  )
  for (f in files_to_copy) {
    downloaded_contents[[f]] <- vendor_download_file(
      owner = owner,
      repo = repo,
      branch = branch,
      path = vendor_source_path(f, dir = layout$dir)
    )
    cli::cli_progress_update()
  }
  cli::cli_progress_done()

  downloaded_contents <- downloaded_contents[
    !vapply(downloaded_contents, is.null, logical(1L))
  ]
  files_written <- names(downloaded_contents)

  if (is.null(vendor_version)) {
    vendor_version <- if (!is.null(desc_vendor)) {
      tryCatch(
        desc_vendor$get_field("Version"),
        error = function(e) "unknown"
      )
    } else {
      "unknown"
    }
  }

  uv_build_file_rs(
    target = target_path,
    repo = repo,
    repo_url = repo_url,
    author_str = author_str,
    license = license,
    owner = owner,
    files = .vendor_strings(files_written),
    all_files = .vendor_strings(all_files %||% files_to_copy),
    vendor_version = vendor_version,
    comment = "//",
    imports = "",
    include_imports = FALSE,
    nocov = FALSE,
    contents = unname(downloaded_contents),
    date = as.character(Sys.Date())
  )
  cli::cli_alert_success("Created {.file {target_path}}.")
  invisible(TRUE)
}


#' Helper: extract package names from vendored code for the Imports header field
#'
#' Scans file content for:
#' - Roxygen \verb{@import pkg} and \verb{@importFrom pkg ...} tags
#' - \verb{pkg::function()} calls in non-roxygen lines
#' @param content_lines Character vector of file lines.
#' @return Sorted, unique character vector of package names.
#' @keywords internal
.vendor_extract_imports <- function(content_lines) {
  uv_extract_imports_rs(.vendor_strings(content_lines))
}


#' Helper: update DESCRIPTION with vendor authors and copyright
#' @keywords internal
vendor_update_desc <- function(
  path = NULL,
  author_info = character(1L),
  repo = character(1L),
  repo_url = character(1L)
) {
  path <- path %||% "."
  people <- if (is.list(author_info)) {
    author_info$author_field %||% list()
  } else {
    list()
  }

  given <- vapply(people, function(p) p$given %||% "", character(1L))
  family <- vapply(people, function(p) p$family %||% "", character(1L))
  email <- vapply(people, function(p) p$email %||% "", character(1L))

  entries <- Map(
    function(given, family, email) {
      list(given = given, family = family, email = email)
    },
    given,
    family,
    email
  )
  names(entries) <- NULL

  result <- uv_update_desc_rs(
    path = path,
    people = entries,
    repo = repo,
    repo_url = repo_url
  )

  if (result$skipped) {
    cli::cli_alert_info(
      "Authors for {repo} already present in Authors@R, skipping."
    )
  } else if (result$added) {
    cli::cli_alert_success("Added {.pkg {repo}} authors to {.field Authors@R}.")
  }

  cli::cli_alert_success("Updated DESCRIPTION.")
  invisible(TRUE)
}


# Thin wrappers around the Rust transport. They are separate functions so the
# tests can replace exactly one of them without a network connection.
vendor_fetch_text <- function(url) {
  uv_fetch_text_rs(url)
}

# `character(0)` cannot cross the extendr boundary in this build; a single empty
# string is the sentinel the Rust helpers drop.
.vendor_strings <- function(x) {
  x <- as.character(x)
  if (length(x) == 0L) "" else x
}

vendor_fetch_optional <- function(url) {
  tryCatch(uv_fetch_optional_rs(url), error = function(e) NULL)
}


# Helper: download a text file from a GitHub repository via raw content
#' @keywords internal
vendor_download_file <- function(
  owner = character(1L),
  repo = character(1L),
  branch = character(1L),
  path = character(1L)
) {
  raw_url <- sprintf(
    "https://raw.githubusercontent.com/%s/%s/%s/%s",
    owner,
    repo,
    branch,
    path
  )

  raw <- tryCatch(
    vendor_fetch_text(raw_url),
    error = function(e) {
      cli::cli_warn("{.emph {owner}/{repo}/{path}} {e$message}")
      NULL
    }
  )

  strsplit(raw, "\n", fixed = TRUE)[[1L]]
}
