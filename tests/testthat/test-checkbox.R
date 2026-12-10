# Tests for R/standalone-checkbox.R
#
# Run on its own from the package root with:
#   testthat::test_file("tests/testthat/test-standalone-checkbox.R")
#
# The implementation is loaded into a private environment. interactive(),
# readline(), and message() are mocked there to script console input and
# capture output without touching global state. When the source tree is
# unavailable (e.g. R CMD check), the function is taken from the installed
# namespace instead.

checkbox_source_path <- function() {
  candidates <- c(
    file.path("R", "standalone-checkbox.R"),
    file.path("..", "..", "R", "standalone-checkbox.R")
  )
  found <- candidates[file.exists(candidates)]
  if (!length(found)) {
    return(NULL)
  }
  normalizePath(found[[1L]])
}

# Each call gets a fresh environment with interactive(), readline(), and
# message() mocked before the implementation is loaded.
load_checkbox <- function(
  interact = TRUE,
  readline_fn = base::readline,
  message_fn = base::message
) {
  env <- new.env(parent = baseenv())
  env$interactive <- function() interact
  env$readline <- readline_fn
  env$message <- message_fn

  path <- checkbox_source_path()
  if (!is.null(path)) {
    sys.source(path, envir = env)
  } else {
    checkbox_fn <- get("checkbox", envir = asNamespace("rpkgkit"))
    environment(checkbox_fn) <- env
    env$checkbox <- checkbox_fn
  }
  env$checkbox
}

run_checkbox <- function(answers, choices, selected = NULL, prompt = NULL) {
  script <- as.character(answers)
  pos <- 0L
  prompts <- character()
  messages <- character()

  readline_mock <- function(text) {
    prompts <<- c(prompts, text)
    pos <<- pos + 1L
    if (pos > length(script)) {
      stop("No scripted answer left for readline()")
    }
    script[[pos]]
  }

  message_mock <- function(..., domain = NULL, appendLF = TRUE) {
    msg <- paste0(..., collapse = "")
    if (appendLF) {
      msg <- paste0(msg, "\n")
    }
    messages <<- c(messages, strsplit(msg, "\n", fixed = TRUE)[[1L]])
    invisible(NULL)
  }

  checkbox <- load_checkbox(
    readline_fn = readline_mock,
    message_fn = message_mock
  )
  args <- list(choices)
  if (!is.null(selected)) {
    args$selected <- selected
  }
  if (!is.null(prompt)) {
    args$prompt <- prompt
  }

  out <- do.call(checkbox, args)

  list(value = out, prompts = prompts, messages = messages)
}

test_that("checkbox requires an interactive session", {
  checkbox <- load_checkbox(interact = FALSE)
  expect_error(checkbox(c("a", "b")), "interactive\\(\\) is not TRUE")
})

test_that("pressing Enter confirms the initial selection", {
  res <- run_checkbox("", c("alpha", "beta", "gamma"))

  expect_identical(res$value, character())
  expect_length(res$prompts, 1L)
  expect_identical(
    res$prompts[[1L]],
    paste0(
      "Enter indices to toggle (e.g. 1,3 or 2-4; ",
      "a = select all, n = clear all; Enter to confirm): "
    )
  )
  expect_match(
    paste(res$messages, collapse = "\n"),
    "[ ] alpha",
    fixed = TRUE
  )
  expect_false(any(grepl("Invalid input", res$messages, fixed = TRUE)))
})

test_that("indices separated by commas or whitespace toggle choices", {
  res <- run_checkbox(c("1,3", "2 4", ""), letters[1:4])

  expect_identical(res$value, letters[1:4])
  expect_length(res$prompts, 3L)
})

test_that("a range toggles every choice in the interval", {
  res <- run_checkbox(c("2-4", ""), letters[1:5])
  expect_identical(res$value, c("b", "c", "d"))
})

test_that("'a' selects all and 'n' clears the selection", {
  res_all <- run_checkbox(c("a", ""), c("x", "y"))
  expect_identical(res_all$value, c("x", "y"))

  res_none <- run_checkbox(c("a", "n", ""), c("x", "y"))
  expect_identical(res_none$value, character())
})

test_that("an already selected choice is toggled off when entered again", {
  res <- run_checkbox(c("2", "2", ""), letters[1:3])
  expect_identical(res$value, character())
})

test_that("initial selection is honoured and recycled", {
  res <- run_checkbox("", letters[1:4], selected = c(TRUE, FALSE))
  expect_identical(res$value, c("a", "c"))

  res_all <- run_checkbox("", letters[1:3], selected = TRUE)
  expect_identical(res_all$value, letters[1:3])
})

test_that("invalid input is reported and leaves the selection unchanged", {
  res <- run_checkbox(c("bogus", "9", "2", ""), letters[1:3])

  expect_identical(res$value, "b")
  expect_equal(sum(grepl("Invalid input", res$messages, fixed = TRUE)), 2L)
  expect_length(res$prompts, 4L)
})

test_that("out-of-range indices mixed with valid ones are ignored silently", {
  res <- run_checkbox(c("1 9", ""), letters[1:3])

  expect_identical(res$value, "a")
  expect_false(any(grepl("Invalid input", res$messages, fixed = TRUE)))
})

test_that("a custom prompt is used at every iteration", {
  res <- run_checkbox(c("1", ""), c("one", "two"), prompt = "Pick: ")

  expect_identical(res$prompts, rep("Pick: ", 2L))
  expect_identical(res$value, "one")
})
