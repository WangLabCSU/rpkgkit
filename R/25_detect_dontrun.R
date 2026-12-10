#' Detect dontrun Tags in roxygen2 Documentation
#'
#' @description
#' CRAN discourages the use of the dontrun Rd macro in example sections,
#' because it silently skips code instead of running it during checking.
#' This checker scans the roxygen `@examples` sections of an \R source file
#' and reports every line containing a `\dontrun{` tag, with its position
#' and a caret marker under the tag.
#'
#' Only roxygen comment lines (`#'`) inside an `@examples` section are
#' inspected. Tags mentioned in other sections, in ordinary comments or in
#' string literals are ignored. Detection is performed by the Rust tokenizer
#' shared with the other checkers in this package.
#'
#' @section Single file vs package scope:
#' \describe{
#'   \item{\code{detect_dontrun()}}{Operates on one \R file. When \code{path}
#'   is \code{NULL} and RStudio is available, the currently active document is
#'   used automatically.}
#'   \item{\code{package_detect_dontrun()}}{Scans all \code{.R} files under
#'   the package-relative directories (by default \code{R/}), showing a
#'   progress bar and an aggregated summary.}
#' }
#'
#' @param path For \code{detect_dontrun()}: path to an \R file. If \code{NULL}
#'   and RStudio is available, the active document path is used.
#'
#'   For \code{package_detect_dontrun()}: path to the root directory of an
#'   \R package. If \code{NULL}, defaults to the current directory.
#' @param dirs Character vector of package-relative directories scanned by
#'   \code{package_detect_dontrun()}. Defaults to \code{"R"}.
#' @param verbose Whether to emit detection results and progress to the
#'   console. Default \code{TRUE}.
#' @param ... Unused.
#'
#' @return Invisibly returns \code{TRUE} if no dontrun tag was found,
#'   \code{FALSE} otherwise. Problems are reported with \pkg{cli},
#'   highlighting the documentation line and its position.
#'
#' @examples
#' \donttest{
#' file <- tempfile(fileext = ".R")
#' tag <- paste0("\\", "dontrun{")
#' writeLines(c(
#'   "#' Title",
#'   "#' @examples",
#'   paste0("#' ", tag),
#'   "#' f()",
#'   "#' }",
#'   "f <- function() 1"
#' ), file)
#' detect_dontrun(file)
#' }
#'
#' @name detect_dontrun
NULL

#' @rdname detect_dontrun
#' @export
detect_dontrun <- function(path = NULL, verbose = TRUE, ...) {
  rlang::check_dots_empty()
  path <- path %||%
    if (rstudioapi::isAvailable()) rstudioapi::getActiveDocumentContext()$path
  if (is.null(path) || !nzchar(path)) {
    cli::cli_abort(c("x" = "{.arg path} is required"))
  }

  lines <- readLines(con = path, warn = FALSE)
  text <- paste(lines, collapse = "\n")
  parse_safely(text = text, path = path)

  hits <- find_dontrun_hits(text = text)
  if (length(hits) == 0L) {
    if (verbose) {
      cli::cli_alert_success(
        "No {.code dontrun} tag found in {.path {basename(path)}}."
      )
    }
    return(invisible(TRUE))
  }

  if (verbose) {
    report_dontrun_hits(file = path, lines = lines, hits = hits)
    cli::cli_alert_danger(
      "Found {.val {length(hits)}} {.code dontrun} tag{?s} in {.path {basename(path)}}."
    )
  }
  invisible(FALSE)
}

# Detection lives in Rust: it tokenizes the source and inspects only roxygen
# `@examples` (and `@examplesIf`) sections, where the dontrun Rd macro is
# meaningful. Each hit carries `line1`, `col1` and `width` in characters.
find_dontrun_hits <- function(text) {
  ddr_find_dontrun_rs(text = text)
}

report_dontrun_hits <- function(file, lines, hits) {
  hl_lines <- tryCatch(
    cli::code_highlight(
      lines,
      code_theme = getOption("rpkgkit.code.highlight")
    ),
    error = function(e) lines,
    cli_parse_failure = function(cnd) lines
  )
  if (length(hl_lines) != length(lines)) {
    hl_lines <- lines
  }

  tag <- "\\dontrun{"
  for (h in hits) {
    caret <- paste0(
      strrep(" ", h$col1 - 1L),
      strrep("^", h$width)
    )
    cli::cli_text(
      "{.path {file}}:{h$line1}:{h$col1}  ",
      "{.code {tag}}"
    )
    code_line <- if (h$line1 <= length(hl_lines)) {
      hl_lines[[h$line1]]
    } else {
      lines[[h$line1]]
    }
    cli::cli_verbatim(code_line)
    cli::cli_verbatim(cli::col_grey(caret))
  }
  invisible(NULL)
}
