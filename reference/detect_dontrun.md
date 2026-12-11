# Detect dontrun Tags in roxygen2 Documentation

CRAN discourages the use of the dontrun Rd macro in example sections,
because it silently skips code instead of running it during checking.
This checker scans the roxygen `@examples` sections of an R source file
and reports every line containing a `\dontrun{` tag, with its position
and a caret marker under the tag.

Only roxygen comment lines (`#'`) inside an `@examples` section are
inspected. Tags mentioned in other sections, in ordinary comments or in
string literals are ignored. Detection is performed by the Rust
tokenizer shared with the other checkers in this package.

## Usage

``` r
package_detect_dontrun(path = NULL, dirs = "R", verbose = TRUE, ...)

detect_dontrun(path = NULL, verbose = TRUE, ...)
```

## Arguments

- path:

  For `detect_dontrun()`: path to an R file. If `NULL` and RStudio is
  available, the active document path is used.

  For `package_detect_dontrun()`: path to the root directory of an R
  package. If `NULL`, defaults to the current directory.

- dirs:

  Character vector of package-relative directories scanned by
  `package_detect_dontrun()`. Defaults to `"R"`.

- verbose:

  Whether to emit detection results and progress to the console. Default
  `TRUE`.

- ...:

  Unused.

## Value

Invisibly returns `TRUE` if no dontrun tag was found, `FALSE` otherwise.
Problems are reported with cli, highlighting the documentation line and
its position.

## Single file vs package scope

- `detect_dontrun()`:

  Operates on one R file. When `path` is `NULL` and RStudio is
  available, the currently active document is used automatically.

- `package_detect_dontrun()`:

  Scans all `.R` files under the package-relative directories (by
  default `R/`), showing a progress bar and an aggregated summary.

## Examples

``` r
# \donttest{
file <- tempfile(fileext = ".R")
tag <- paste0("\\", "dontrun{")
writeLines(c(
  "#' Title",
  "#' @examples",
  paste0("#' ", tag),
  "#' f()",
  "#' }",
  "f <- function() 1"
), file)
detect_dontrun(file)
#> /tmp/RtmpxA2PwQ/file25e0415d29e1.R:3:4 `\dontrun{`
#> #' \dontrun{
#>    ^^^^^^^^^
#> ✖ Found 1 `dontrun` tag in file25e0415d29e1.R.
# }
```
