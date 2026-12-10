# ---
# repo: Exceret/rpkgkit
# file: standalone-checkbox.R
# last-updated: 2026-12-09
# license: https://unlicense.org
# ---
#
# This file provides an interactive checkbox selector for the console:
# `checkbox()` displays numbered choices with their current selection state,
# lets the user toggle them by index, and returns the choices that were
# selected when the user confirms.
#
# nocov start

#' Interactively select choices from a numbered list
#'
#' @description
#' `checkbox()` prints `choices` as a numbered list with a checkbox for each
#' item, then reads index expressions from the console until the user presses
#' Enter. Each valid expression toggles the corresponding selection, and the
#' confirmed selection is returned.
#'
#' @details
#' At the prompt, enter one or more 1-based indices separated by commas or
#' whitespace (for example, `1,3` or `2 4`). A range such as `2-4` toggles all
#' items from 2 to 4 inclusive. Enter `a` to select every choice or `n` to
#' clear the selection. Pressing Enter with no input confirms and returns the
#' currently selected values.
#'
#' Out-of-range indices are discarded; if no valid index remains (or the input
#' cannot be parsed), `checkbox()` prints "Invalid input" and prompts again.
#' An interactive R session is required.
#'
#' @param choices A vector of choices to display and select from.
#' @param selected A logical vector giving the initial selection. Recycled to
#'   `length(choices)` with [rep_len()]. Defaults to all `FALSE`.
#' @param prompt A character string passed to [readline()] at each iteration.
#'
#' @return A vector containing the elements of `choices` that were selected
#'   when the user confirmed.
#'
#' @examples
#' \donttest{
#' checkbox(c("apple", "banana", "cherry"))
#' }
#' @noRd
checkbox <- function(
  choices,
  selected = logical(length(choices)),
  prompt = "Enter indices to toggle (e.g. 1,3 or 2-4; a = select all, n = clear all; Enter to confirm): "
) {
  stopifnot(interactive())
  selected <- rep_len(as.logical(selected), length(choices))
  repeat {
    message(
      sprintf(
        "%2d. [%s] %s\n",
        seq_along(choices),
        ifelse(selected, "x", " "),
        choices
      ),
      sep = ""
    )
    ans <- trimws(readline(prompt))
    if (ans == "") {
      break
    }
    if (ans == "a") {
      selected[] <- TRUE
      next
    }
    if (ans == "n") {
      selected[] <- FALSE
      next
    }
    idx <- tryCatch(
      unlist(lapply(strsplit(ans, "[,[:space:]]+")[[1]], \(s) {
        eval(str2lang(sub("-", ":", s)))
      })),
      error = \(e) integer()
    )
    idx <- unique(idx[idx >= 1 & idx <= length(choices)])
    if (!length(idx)) {
      message("Invalid input\n")
      next
    }
    selected[idx] <- !selected[idx]
  }
  choices[selected]
}

# nocov end
