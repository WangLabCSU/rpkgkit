# `cli` wraps long messages depending on the console width and marks
# continuation lines with " | ". Collapse those lines so content assertions do
# not depend on the width of the test runner's console.
collapse_cli_wrapping <- function(msgs) {
  text <- paste(msgs, collapse = "\n")
  gsub("\\n[[:space:]]*\\|[[:space:]]*", " ", text)
}

# ---------------------------------------------------------------------------
# Single-file scanner: check_roxy_return()
# ---------------------------------------------------------------------------

test_that("check_roxy_return() aborts when no path can be resolved", {
  local_mocked_bindings(
    isAvailable = function() FALSE,
    .package = "rstudioapi"
  )
  expect_error(check_roxy_return(), "path")
})

test_that("check_roxy_return() rejects extra arguments", {
  file <- withr::local_tempfile(lines = "x <- 1", fileext = ".R")
  expect_error(check_roxy_return(file, unused = TRUE), "unused")
})

test_that("check_roxy_return() validates R syntax before scanning", {
  file <- withr::local_tempfile(lines = "f <- function(x)", fileext = ".R")
  expect_error(check_roxy_return(file))
})

test_that("check_roxy_return() reports exported functions without @return", {
  file <- withr::local_tempfile(
    lines = c(
      "#' Add two numbers",
      "#' @export",
      "add <- function(x, y) x + y"
    ),
    fileext = ".R"
  )

  msgs <- capture.output(result <- check_roxy_return(file), type = "message")
  text <- collapse_cli_wrapping(msgs)

  expect_false(result)
  expect_match(text, "function", fixed = TRUE)
  expect_match(text, "^^^^^^^^", fixed = TRUE)
})

test_that("check_roxy_return() accepts @return and @returns", {
  for (tag in c("@return", "@returns")) {
    file <- withr::local_tempfile(
      lines = c(
        "#' Title",
        "#' @export",
        paste0("#' ", tag, " The value."),
        "f <- function(x) x"
      ),
      fileext = ".R"
    )
    expect_true(suppressMessages(check_roxy_return(file)))
  }
})

test_that("check_roxy_return() skips blocks that inherit documentation", {
  for (tag in c(
    "@rdname foo",
    "@describeIn foo A description",
    "@inheritDoc foo"
  )) {
    file <- withr::local_tempfile(
      lines = c(
        "#' Title",
        "#' @export",
        paste0("#' ", tag),
        "f <- function(x) x"
      ),
      fileext = ".R"
    )
    expect_true(suppressMessages(check_roxy_return(file)))
  }
})

test_that("check_roxy_return() ignores non-exported functions", {
  file <- withr::local_tempfile(
    lines = c("#' Title", "f <- function(x) x"),
    fileext = ".R"
  )
  expect_true(suppressMessages(check_roxy_return(file)))
})

test_that("check_roxy_return() ignores tags in strings and plain comments", {
  file <- withr::local_tempfile(
    lines = c(
      "x <- \"@export\"",
      "# @return f",
      "f <- function(x) x"
    ),
    fileext = ".R"
  )
  expect_true(suppressMessages(check_roxy_return(file)))
})

test_that("check_roxy_return() keeps a block separated by a blank line", {
  file <- withr::local_tempfile(
    lines = c("#' @export", "", "f <- function(x) x"),
    fileext = ".R"
  )
  expect_false(suppressMessages(check_roxy_return(file)))
})

test_that("check_roxy_return() reports every offender in one file", {
  file <- withr::local_tempfile(
    lines = c(
      "#' @export",
      "f <- function(x) x",
      "",
      "#' @export",
      "g <- function(x) x"
    ),
    fileext = ".R"
  )

  msgs <- capture.output(result <- check_roxy_return(file), type = "message")
  text <- collapse_cli_wrapping(msgs)

  expect_false(result)
  expect_match(text, "Found 2 exported functions", fixed = TRUE)
})

test_that("check_roxy_return() is silent when verbose = FALSE", {
  file <- withr::local_tempfile(
    lines = c("#' @export", "f <- function(x) x"),
    fileext = ".R"
  )
  msgs <- capture.output(
    result <- check_roxy_return(file, verbose = FALSE),
    type = "message"
  )
  expect_false(result)
  expect_length(msgs, 0L)
})

# ---------------------------------------------------------------------------
# Rust detector: find_missing_roxy_return()
# ---------------------------------------------------------------------------

test_that("find_missing_roxy_return() returns the definition position", {
  hits <- find_missing_roxy_return("#' @export\nalpha <- function(x) x")

  expect_length(hits, 1L)
  expect_identical(names(hits[[1L]]), c("name", "line1", "col1", "col2"))
  expect_identical(hits[[1L]]$name, "alpha")
  expect_identical(hits[[1L]]$line1, 2L)
  expect_identical(hits[[1L]]$col1, 10L)
  expect_identical(hits[[1L]]$col2, 17L)
})

test_that("find_missing_roxy_return() handles other assignment forms", {
  definitions <- c(
    "beta = function(x) x",
    "gamma <<- function(x) x",
    "delta <- \\(x) x"
  )
  for (definition in definitions) {
    hits <- find_missing_roxy_return(paste0("#' @export\n", definition))
    expect_length(hits, 1L)
  }
})

test_that("find_missing_roxy_return() ignores a non-function assignment", {
  hits <- find_missing_roxy_return("#' @export\nf <- 1")
  expect_length(hits, 0L)
})

# ---------------------------------------------------------------------------
# Package scanner: package_check_roxy_return()
# ---------------------------------------------------------------------------

test_that("package_check_roxy_return() aborts outside a package", {
  dir <- withr::local_tempdir()
  expect_error(package_check_roxy_return(dir), "not an R package")
})

test_that("package_check_roxy_return() handles packages without R files", {
  pkg <- withr::local_tempdir()
  writeLines(
    c("Package: testpkg", "Version: 0.0.1"),
    file.path(pkg, "DESCRIPTION")
  )
  expect_true(suppressMessages(package_check_roxy_return(pkg)))
})

test_that("package_check_roxy_return() reports relative paths and a summary", {
  pkg <- withr::local_tempdir()
  dir.create(file.path(pkg, "R"), recursive = TRUE)
  writeLines(
    c("Package: testpkg", "Version: 0.0.1"),
    file.path(pkg, "DESCRIPTION")
  )
  writeLines(
    c("#' @export", "bad <- function(x) x"),
    file.path(pkg, "R", "bad.R")
  )
  writeLines(
    c("#' @export", "#' @return x", "good <- function(x) x"),
    file.path(pkg, "R", "good.R")
  )

  msgs <- capture.output(
    result <- package_check_roxy_return(pkg),
    type = "message"
  )
  text <- collapse_cli_wrapping(msgs)

  expect_false(result)
  expect_match(text, "R/bad.R", fixed = TRUE)
  expect_match(text, "bad(): missing `@return`", fixed = TRUE)
  expect_match(text, "Found 1 exported function", fixed = TRUE)
})

test_that("package_check_roxy_return() succeeds when all files comply", {
  pkg <- withr::local_tempdir()
  dir.create(file.path(pkg, "R"), recursive = TRUE)
  writeLines(
    c("Package: testpkg", "Version: 0.0.1"),
    file.path(pkg, "DESCRIPTION")
  )
  writeLines(
    c("#' @export", "#' @return x", "f <- function(x) x"),
    file.path(pkg, "R", "f.R")
  )
  expect_true(suppressMessages(package_check_roxy_return(pkg)))
})

test_that("package_check_roxy_return() scans only the requested directories", {
  pkg <- withr::local_tempdir()
  dir.create(file.path(pkg, "R"), recursive = TRUE)
  dir.create(file.path(pkg, "other"), recursive = TRUE)
  writeLines(
    c("Package: testpkg", "Version: 0.0.1"),
    file.path(pkg, "DESCRIPTION")
  )
  writeLines(
    c("#' @export", "f <- function(x) x"),
    file.path(pkg, "other", "f.R")
  )

  expect_true(suppressMessages(package_check_roxy_return(pkg, dirs = "R")))
  expect_false(suppressMessages(package_check_roxy_return(pkg, dirs = "other")))
})

test_that("package_check_roxy_return() is silent when verbose = FALSE", {
  pkg <- withr::local_tempdir()
  dir.create(file.path(pkg, "R"), recursive = TRUE)
  writeLines(
    c("Package: testpkg", "Version: 0.0.1"),
    file.path(pkg, "DESCRIPTION")
  )
  writeLines(c("#' @export", "f <- function(x) x"), file.path(pkg, "R", "f.R"))

  msgs <- capture.output(
    result <- package_check_roxy_return(pkg, verbose = FALSE),
    type = "message"
  )
  expect_false(result)
  expect_length(msgs, 0L)
})

test_that("package_check_roxy_return() rejects extra arguments", {
  pkg <- withr::local_tempdir()
  writeLines(
    c("Package: testpkg", "Version: 0.0.1"),
    file.path(pkg, "DESCRIPTION")
  )
  expect_error(package_check_roxy_return(pkg, unused = TRUE), "unused")
})
