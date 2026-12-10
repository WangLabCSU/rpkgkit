#' @rdname detect_dontrun
#' @export
package_detect_dontrun <- function(
  path = NULL,
  dirs = "R",
  verbose = TRUE,
  ...
) {
  rlang::check_dots_empty()
  path <- path %||% "."
  if (is.null(path) || !nzchar(path)) {
    cli::cli_abort(c("x" = "{.arg path} is required"))
  }
  path <- normalizePath(path = path, mustWork = FALSE)
  if (!is_pkg(path = path)) {
    cli::cli_abort("{.path {path}} is not an R package (no DESCRIPTION found).")
  }

  files <- character()
  for (dir in dirs) {
    dir_path <- file.path(path, dir)
    if (!dir.exists(dir_path)) {
      next
    }
    files <- c(
      files,
      list.files(
        path = dir_path,
        pattern = "\\.R$",
        full.names = TRUE,
        recursive = TRUE
      )
    )
  }

  n <- length(files)
  if (n == 0L) {
    if (verbose) {
      cli::cli_alert_info(
        "No {.code .R} files found to scan in {.path {path}}."
      )
    }
    return(invisible(TRUE))
  }

  n_found <- integer(length = n)
  if (verbose) {
    cli::cli_progress_bar(
      name = "Detecting dontrun tags in roxygen docs",
      total = n,
      format = paste0(
        "{cli::pb_spin} Scanning package R files ",
        "{cli::pb_current}/{cli::pb_total} | {cli::pb_percent}"
      )
    )
  }

  for (i in seq_along(files)) {
    if (verbose) {
      cli::cli_progress_update(status = basename(files[[i]]))
    }
    n_found[[i]] <- package_detect_dontrun_file(
      path = files[[i]],
      package_path = path,
      verbose = verbose
    )
  }

  if (verbose) {
    cli::cli_progress_done()
  }

  n_bad <- sum(n_found)
  n_fail <- sum(n_found > 0L)
  if (verbose) {
    if (n_bad == 0L) {
      cli::cli_alert_success(
        "No {.code dontrun} tag found in {.val {n}} file{?s}."
      )
    } else {
      cli::cli_alert_danger(
        "Found {.val {n_bad}} {.code dontrun} tag{?s} in {.val {n_fail}} of {.val {n}} file{?s}."
      )
      cli::cli_alert_warning(
        "Make sure this examples are wrapped in \\dontrun{} because:"
      )
      cli::cli_ul(c(
        "The code requires {.strong interactive input} (e.g., {.code readline()} or {.code menu()}).",
        "The code relies on {.strong undeclared external hardware or specialized local environment configurations}.",
        "The code performs {.strong irreversible operations} (e.g., deleting local files) without built-in mechanisms for cleanup and recovery."
      ))
    }
  }

  invisible(n_bad == 0L)
}

package_detect_dontrun_file <- function(path, package_path, verbose = TRUE) {
  lines <- readLines(con = path, warn = FALSE)
  text <- paste(lines, collapse = "\n")
  parse_safely(text = text, path = path)

  hits <- find_dontrun_hits(text = text)
  if (length(hits) == 0L) {
    return(0L)
  }

  if (verbose) {
    relative_path <- substring(path, nchar(package_path) + 2L)
    report_dontrun_hits(file = relative_path, lines = lines, hits = hits)
  }

  length(hits)
}
