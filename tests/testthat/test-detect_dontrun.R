# ---------------------------------------------------------------------------
# detect_dontrun -- unit and integration tests
# ---------------------------------------------------------------------------

test_that("detect_dontrun aborts when path is NULL and RStudio unavailable", {
  local_mocked_bindings(
    isAvailable = function() FALSE,
    .package = "rstudioapi"
  )
  expect_error(detect_dontrun(), "path.*is required")
})

test_that("detect_dontrun aborts with non-empty dots", {
  file <- withr::local_tempfile(fileext = ".R")
  writeLines("f <- function() 1", file)
  expect_error(detect_dontrun(file, foo = 1), "must be empty")
})

test_that("detect_dontrun resolves path from RStudio when path is NULL", {
  local_mocked_bindings(
    isAvailable = function() TRUE,
    getActiveDocumentContext = function() list(path = "/mock/file.R"),
    .package = "rstudioapi"
  )
  local_mocked_bindings(
    readLines = function(con, ...) {
      expect_equal(con, "/mock/file.R")
      character(0L)
    },
    .package = "base"
  )
  expect_true(detect_dontrun())
})

test_that("find_dontrun_hits detects a single tag in @examples with exact position", {
  lines <- c(
    "#' @examples",
    "#' \\dontrun{",
    "#' f()",
    "f <- function() 1"
  )
  hits <- find_dontrun_hits(paste(lines, collapse = "\n"))
  expect_length(hits, 1L)
  expect_equal(hits[[1]]$line1, 2L)
  expect_equal(hits[[1]]$col1, 4L)
  expect_equal(hits[[1]]$width, 9L)
})

test_that("find_dontrun_hits detects tags in @examplesIf", {
  lines <- c(
    "#' @examplesIf TRUE",
    "#' \\dontrun{",
    "f <- function() 1"
  )
  hits <- find_dontrun_hits(paste(lines, collapse = "\n"))
  expect_length(hits, 1L)
})

test_that("find_dontrun_hits ignores tags outside @examples", {
  lines <- c(
    "#' @details",
    "#' \\dontrun{ is documented here",
    "f <- function() 1"
  )
  expect_length(find_dontrun_hits(paste(lines, collapse = "\n")), 0L)
})

test_that("find_dontrun_hits ignores tags when no @examples section exists", {
  lines <- c(
    "#' \\dontrun{",
    "f <- function() 1"
  )
  expect_length(find_dontrun_hits(paste(lines, collapse = "\n")), 0L)
})

test_that("find_dontrun_hits ignores escaped double-backslash tags", {
  lines <- c(
    "#' @examples",
    "#' \\\\dontrun{",
    "f <- function() 1"
  )
  expect_length(find_dontrun_hits(paste(lines, collapse = "\n")), 0L)
})

test_that("find_dontrun_hits ignores ordinary comments and R string literals", {
  lines <- c(
    "#' @examples",
    "#' \\dontrun{",
    "# \\dontrun{",
    '"\\\\dontrun{"',
    "f <- function() 1"
  )
  hits <- find_dontrun_hits(paste(lines, collapse = "\n"))
  expect_length(hits, 1L)
  expect_equal(hits[[1]]$line1, 2L)
})

test_that("find_dontrun_hits detects multiple tags on separate and same lines", {
  lines <- c(
    "#' @examples",
    "#' \\dontrun{",
    "#' \\dontrun{ \\dontrun{",
    "f <- function() 1"
  )
  hits <- find_dontrun_hits(paste(lines, collapse = "\n"))
  expect_length(hits, 3L)
  expect_equal(vapply(hits, function(h) h$line1, integer(1)), c(2L, 3L, 3L))
  expect_equal(vapply(hits, function(h) h$col1, integer(1)), c(4L, 4L, 14L))
})

test_that("find_dontrun_hits accepts whitespace before the opening brace", {
  lines <- c(
    "#' @examples",
    "#' \\dontrun   {",
    "f <- function() 1"
  )
  hits <- find_dontrun_hits(paste(lines, collapse = "\n"))
  expect_length(hits, 1L)
  expect_equal(hits[[1]]$width, 12L)
})

test_that("find_dontrun_hits ends the examples section at a blank line", {
  lines <- c(
    "#' @examples",
    "",
    "#' \\dontrun{",
    "f <- function() 1"
  )
  expect_length(find_dontrun_hits(paste(lines, collapse = "\n")), 0L)
})

test_that("find_dontrun_hits ends the examples section at a new roxygen tag", {
  lines <- c(
    "#' @examples",
    "#' @returns nothing",
    "#' \\dontrun{",
    "f <- function() 1"
  )
  expect_length(find_dontrun_hits(paste(lines, collapse = "\n")), 0L)
})

test_that("report_dontrun_hits prints the tag and a caret marker", {
  lines <- c("#' @examples", "#' \\dontrun{", "f <- function() 1")
  hits <- find_dontrun_hits(paste(lines, collapse = "\n"))
  msgs <- testthat::capture_messages(
    report_dontrun_hits("dummy.R", lines, hits)
  )
  expect_length(msgs, 3L)
  expect_match(msgs[[1]], "dummy.R':2:4")
  expect_match(msgs[[1]], "\\\\dontrun\\{")
  expect_match(msgs[[2]], "^#' \\\\dontrun\\{")
  expect_match(msgs[[3]], "^   \\^{9}")
})

test_that("detect_dontrun returns TRUE invisibly when no tag is found", {
  file <- withr::local_tempfile(fileext = ".R")
  writeLines(c("#' @examples", "#' f()", "f <- function() 1"), file)
  expect_message(detect_dontrun(file), "No .*dontrun.* tag found")
  expect_true(detect_dontrun(file, verbose = FALSE))
  expect_invisible(detect_dontrun(file, verbose = FALSE))
})

test_that("detect_dontrun returns FALSE invisibly when a tag is found", {
  file <- withr::local_tempfile(fileext = ".R")
  tag <- paste0("\\", "dontrun{")
  writeLines(c("#' @examples", paste0("#' ", tag), "f <- function() 1"), file)
  expect_false(detect_dontrun(file, verbose = FALSE))
  expect_invisible(detect_dontrun(file, verbose = FALSE))
})

test_that("detect_dontrun reports the offending line and position", {
  file <- withr::local_tempfile(fileext = ".R")
  tag <- paste0("\\", "dontrun{")
  writeLines(c("#' @examples", paste0("#' ", tag), "f <- function() 1"), file)
  expect_message(detect_dontrun(file), "Found 1 .*dontrun.* tag")
  msgs <- testthat::capture_messages(detect_dontrun(file))
  out <- paste(msgs, collapse = "\n")
  expect_match(out, ":2:4")
  expect_match(out, "\\^{9}")
})

test_that("detect_dontrun is silent when verbose = FALSE", {
  file <- withr::local_tempfile(fileext = ".R")
  tag <- paste0("\\", "dontrun{")
  writeLines(c("#' @examples", paste0("#' ", tag), "f <- function() 1"), file)
  expect_silent(detect_dontrun(file, verbose = FALSE))
})

test_that("detect_dontrun aborts on unparsable R code", {
  file <- withr::local_tempfile(fileext = ".R")
  writeLines("f <- ", file)
  expect_error(detect_dontrun(file, verbose = FALSE), "Could not parse")
})

test_that("detect_dontrun handles an empty file", {
  file <- withr::local_tempfile(fileext = ".R")
  writeLines(character(0L), file)
  expect_true(detect_dontrun(file, verbose = FALSE))
})
