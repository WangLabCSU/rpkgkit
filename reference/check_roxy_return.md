# Check Exported Functions for `@return` Documentation (CRAN Policy)

CRAN requires the roxygen2 documentation of every exported function to
contain a `@return` tag. This checker scans roxygen comment blocks in an
R source file, finds those carrying `@export`, and reports every
function definition whose block has no `@return` (or `@returns`) tag.

Blocks that inherit documentation through `@rdname`, `@describeIn` or
`@inheritDoc` are skipped: their generated `.Rd` page obtains `@return`
from the target block. Tags written inside string literals or ordinary
comments are ignored because detection uses the same Rust tokenizer as
the other checkers in this package.

## Usage

``` r
package_check_roxy_return(path = NULL, dirs = "R", verbose = TRUE, ...)

check_roxy_return(path = NULL, verbose = TRUE, ...)
```

## Arguments

- path:

  For `check_roxy_return()`: path to an R file. If `NULL` and RStudio is
  available, the active document path is used.

  For `package_check_roxy_return()`: path to the root directory of an R
  package. If `NULL`, defaults to the current directory.

- dirs:

  Character vector of package-relative directories scanned by
  `package_check_roxy_return()`. Defaults to `"R"`.

- verbose:

  Whether to emit detection results and progress to the console. Default
  `TRUE`.

- ...:

  Unused.

## Value

Invisibly returns `TRUE` if every exported function documented in the
scanned files has a `@return` tag, `FALSE` otherwise. Problems are
reported with cli, highlighting the function definition line and its
position.

## Single file vs package scope

- `check_roxy_return()`:

  Operates on one R file. When `path` is `NULL` and RStudio is
  available, the currently active document is used automatically.

- `package_check_roxy_return()`:

  Scans all `.R` files under the package-relative directories (by
  default `R/`), showing a progress bar and an aggregated summary.

## Examples

``` r
# \donttest{
file <- tempfile(fileext = ".R")
writeLines(c(
  "#' Add two numbers",
  "#' @export",
  "add <- function(x, y) x + y"
), file)
check_roxy_return(file)
#> /tmp/RtmpwQMXaJ/file25ce7658b423.R:3:8 add(): missing `@return`
#> add <- function(x, y) x + y
#>        ^^^^^^^^
#> ✖ Found 1 exported function without `@return` in file25ce7658b423.R.

writeLines(c(
  "#' Add two numbers",
  "#' @export",
  "#' @return The sum of x and y.",
  "add <- function(x, y) x + y"
), file)
check_roxy_return(file)
#> ✔ All exported functions in file25ce7658b423.R have `@return`.
# }
```
