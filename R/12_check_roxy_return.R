#' Check Exported Functions for `@return` Documentation (CRAN Policy)
#'
#' @description
#' CRAN requires the roxygen2 documentation of every exported function to
#' contain a `@return` tag. This checker scans roxygen comment blocks in an
#' \R source file, finds those carrying `@export`, and reports every function
#' definition whose block has no `@return` (or `@returns`) tag.
#'
#' Blocks that inherit documentation through `@rdname`, `@describeIn` or
#' `@inheritDoc` are skipped: their generated `.Rd` page obtains `@return`
#' from the target block. Tags written inside string literals or ordinary
#' comments are ignored because detection uses the same Rust tokenizer as the
#' other checkers in this package.
#'
#' @section Single file vs package scope:
#' \describe{
#'   \item{\code{check_roxy_return()}}{Operates on one \R file. When \code{path}
#'   is \code{NULL} and RStudio is available, the currently active document is
#'   used automatically.}
#'   \item{\code{package_check_roxy_return()}}{Scans all \code{.R} files under
#'   the package-relative directories (by default \code{R/}), showing a
#'   progress bar and an aggregated summary.}
#' }
#'
#' @param path For \code{check_roxy_return()}: path to an \R file. If \code{NULL}
#'   and RStudio is available, the active document path is used.
#'
#'   For \code{package_check_roxy_return()}: path to the root directory of an
#'   \R package. If \code{NULL}, defaults to the current directory.
#' @param dirs Character vector of package-relative directories scanned by
#'   \code{package_check_roxy_return()}. Defaults to \code{"R"}.
#' @param verbose Whether to emit detection results and progress to the
#'   console. Default \code{TRUE}.
#' @param ... Unused.
#'
#' @return Invisibly returns \code{TRUE} if every exported function documented
#'   in the scanned files has a \code{@return} tag, \code{FALSE} otherwise.
#'   Problems are reported with \pkg{cli}, highlighting the function
#'   definition line and its position.
#'
#' @examples
#' \donttest{
#' file <- tempfile(fileext = ".R")
#' writeLines(c(
#'   "#' Add two numbers",
#'   "#' @export",
#'   "add <- function(x, y) x + y"
#' ), file)
#' check_roxy_return(file)
#'
#' writeLines(c(
#'   "#' Add two numbers",
#'   "#' @export",
#'   "#' @return The sum of x and y.",
#'   "add <- function(x, y) x + y"
#' ), file)
#' check_roxy_return(file)
#' }
#'
#' @name check_roxy_return
NULL

#' @rdname check_roxy_return
#' @export
check_roxy_return <- function(path = NULL, verbose = TRUE, ...) {
  rlang::check_dots_empty()
  path <- path %||%
    if (rstudioapi::isAvailable()) rstudioapi::getActiveDocumentContext()$path
  if (is.null(path) || !nzchar(path)) {
    cli::cli_abort(c("x" = "{.arg path} is required"))
  }

  lines <- readLines(con = path, warn = FALSE)
  text <- paste(lines, collapse = "\n")
  parse_safely(text = text, path = path)

  hits <- find_missing_roxy_return(text = text)
  if (length(hits) == 0L) {
    if (verbose) {
      cli::cli_alert_success(
        "All exported functions in {.path {basename(path)}} have {.code @return}."
      )
    }
    return(invisible(TRUE))
  }

  if (verbose) {
    report_missing_return_hits(file = path, lines = lines, hits = hits)
    cli::cli_alert_danger(
      "Found {.val {length(hits)}} exported function{?s} without {.code @return} in {.path {basename(path)}}."
    )
  }
  invisible(FALSE)
}

find_missing_roxy_return <- function(text) {
  crr_find_missing_return_rs(text = text)
}

# The source is highlighted as a whole file: `cli::code_highlight()` needs
# complete, parseable code and one element per line, otherwise it silently
# returns the input unchanged (see report_fn_arg_hits()).
report_missing_return_hits <- function(file, lines, hits) {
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

  for (h in hits) {
    caret <- paste0(
      strrep(" ", h$col1 - 1L),
      strrep("^", max(h$col2 - h$col1 + 1L, 1L))
    )
    cli::cli_text(
      "{.path {file}}:{h$line1}:{h$col1}  ",
      "{.strong {h$name}}(): missing {.code @return}"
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
