# ---------------------------------------------------------------------------
# package_detect_dontrun -- integration tests
# ---------------------------------------------------------------------------

test_that("package_detect_dontrun aborts when path is not a package", {
  non_pkg <- withr::local_tempdir()
  expect_error(
    package_detect_dontrun(non_pkg),
    "is not an R package"
  )
})

test_that("package_detect_dontrun aborts with non-empty dots", {
  expect_error(package_detect_dontrun(".", foo = 1), "must be empty")
})

test_that("package_detect_dontrun returns TRUE for a package with no R files", {
  pkg <- withr::local_tempdir()
  dir.create(file.path(pkg, "R"))
  writeLines(
    c("Package: testpkg", "Version: 0.0.1"),
    file.path(pkg, "DESCRIPTION")
  )
  expect_message(package_detect_dontrun(pkg), "No .*\\.R.*files found")
  expect_true(package_detect_dontrun(pkg, verbose = FALSE))
  expect_invisible(package_detect_dontrun(pkg, verbose = FALSE))
})

test_that("package_detect_dontrun returns TRUE for clean R files", {
  pkg <- withr::local_tempdir()
  dir.create(file.path(pkg, "R"))
  writeLines(
    c("Package: testpkg", "Version: 0.0.1"),
    file.path(pkg, "DESCRIPTION")
  )
  writeLines(
    c("#' @examples", "#' f()", "f <- function() 1"),
    file.path(pkg, "R", "clean.R")
  )
  expect_message(package_detect_dontrun(pkg), "No .*dontrun.* tag found")
  expect_true(package_detect_dontrun(pkg, verbose = FALSE))
})

test_that("package_detect_dontrun returns FALSE when a tag is found", {
  pkg <- withr::local_tempdir()
  dir.create(file.path(pkg, "R"))
  writeLines(
    c("Package: testpkg", "Version: 0.0.1"),
    file.path(pkg, "DESCRIPTION")
  )
  tag <- paste0("\\", "dontrun{")
  writeLines(
    c("#' @examples", paste0("#' ", tag), "f <- function() 1"),
    file.path(pkg, "R", "bad.R")
  )
  expect_message(
    package_detect_dontrun(pkg),
    "Found 1 .*dontrun.* tag in 1 of 1 file"
  )
  expect_false(package_detect_dontrun(pkg, verbose = FALSE))
  expect_invisible(package_detect_dontrun(pkg, verbose = FALSE))
})

test_that("package_detect_dontrun counts tags across multiple files", {
  pkg <- withr::local_tempdir()
  dir.create(file.path(pkg, "R"))
  writeLines(
    c("Package: testpkg", "Version: 0.0.1"),
    file.path(pkg, "DESCRIPTION")
  )
  tag <- paste0("\\", "dontrun{")
  bad <- c("#' @examples", paste0("#' ", tag), "f <- function() 1")
  writeLines(bad, file.path(pkg, "R", "a.R"))
  writeLines(bad, file.path(pkg, "R", "b.R"))
  writeLines(
    c("#' @examples", "#' f()", "f <- function() 1"),
    file.path(pkg, "R", "clean.R")
  )
  expect_message(
    package_detect_dontrun(pkg),
    "Found 2 .*dontrun.* tags in 2 of 3 files"
  )
  expect_false(package_detect_dontrun(pkg, verbose = FALSE))
})

test_that("package_detect_dontrun respects the dirs argument", {
  pkg <- withr::local_tempdir()
  dir.create(file.path(pkg, "R"))
  dir.create(file.path(pkg, "vignettes"))
  writeLines(
    c("Package: testpkg", "Version: 0.0.1"),
    file.path(pkg, "DESCRIPTION")
  )
  tag <- paste0("\\", "dontrun{")
  writeLines(
    c("#' @examples", paste0("#' ", tag), "f <- function() 1"),
    file.path(pkg, "vignettes", "bad.R")
  )
  expect_true(package_detect_dontrun(pkg, verbose = FALSE))
  expect_false(package_detect_dontrun(pkg, dirs = "vignettes", verbose = FALSE))
})

test_that("package_detect_dontrun skips missing directories", {
  pkg <- withr::local_tempdir()
  dir.create(file.path(pkg, "R"))
  writeLines(
    c("Package: testpkg", "Version: 0.0.1"),
    file.path(pkg, "DESCRIPTION")
  )
  writeLines(
    c("#' @examples", "#' f()", "f <- function() 1"),
    file.path(pkg, "R", "clean.R")
  )
  expect_true(
    package_detect_dontrun(pkg, dirs = c("R", "missing"), verbose = FALSE)
  )
})

test_that("package_detect_dontrun scans R subdirectories recursively", {
  pkg <- withr::local_tempdir()
  dir.create(file.path(pkg, "R", "sub"), recursive = TRUE)
  writeLines(
    c("Package: testpkg", "Version: 0.0.1"),
    file.path(pkg, "DESCRIPTION")
  )
  tag <- paste0("\\", "dontrun{")
  writeLines(
    c("#' @examples", paste0("#' ", tag), "f <- function() 1"),
    file.path(pkg, "R", "sub", "bad.R")
  )
  expect_false(package_detect_dontrun(pkg, verbose = FALSE))
})

test_that("package_detect_dontrun_file returns 0L for a clean file", {
  pkg <- withr::local_tempdir()
  file <- withr::local_tempfile(fileext = ".R")
  writeLines(c("#' @examples", "#' f()", "f <- function() 1"), file)
  expect_identical(package_detect_dontrun_file(file, pkg, verbose = FALSE), 0L)
})

test_that("package_detect_dontrun_file returns the number of tags", {
  pkg <- withr::local_tempdir()
  file <- withr::local_tempfile(fileext = ".R")
  tag <- paste0("\\", "dontrun{")
  writeLines(
    c(
      "#' @examples",
      paste0("#' ", tag),
      paste0("#' ", tag),
      "f <- function() 1"
    ),
    file
  )
  expect_identical(package_detect_dontrun_file(file, pkg, verbose = FALSE), 2L)
})

test_that("package_detect_dontrun_file reports relative paths when verbose", {
  pkg <- withr::local_tempdir()
  dir.create(file.path(pkg, "R"))
  writeLines(
    c("Package: testpkg", "Version: 0.0.1"),
    file.path(pkg, "DESCRIPTION")
  )
  tag <- paste0("\\", "dontrun{")
  writeLines(
    c("#' @examples", paste0("#' ", tag), "f <- function() 1"),
    file.path(pkg, "R", "bad.R")
  )
  msgs <- testthat::capture_messages(package_detect_dontrun(pkg))
  expect_match(paste(msgs, collapse = "\n"), "R/bad.R':2:4")
})

test_that("package_detect_dontrun is silent when verbose = FALSE", {
  pkg <- withr::local_tempdir()
  dir.create(file.path(pkg, "R"))
  writeLines(
    c("Package: testpkg", "Version: 0.0.1"),
    file.path(pkg, "DESCRIPTION")
  )
  tag <- paste0("\\", "dontrun{")
  writeLines(
    c("#' @examples", paste0("#' ", tag), "f <- function() 1"),
    file.path(pkg, "R", "bad.R")
  )
  expect_silent(package_detect_dontrun(pkg, verbose = FALSE))
})
