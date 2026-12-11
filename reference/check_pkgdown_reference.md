# Check that all exported functions are listed in pkgdown reference

Parses the `NAMESPACE` and `_pkgdown.yml` (if present) and reports any
exported functions that are missing from the pkgdown reference index.

## Usage

``` r
check_pkgdown_reference(pkg = ".")
```

## Arguments

- pkg:

  Character. Path to the package root directory. Defaults to the current
  RStudio project or `"."`.

## Value

Invisibly returns a character vector of missing function names, or
`NULL` if `_pkgdown.yml` does not exist. Prints a summary via `cli`.

## Details

Names are compared after stripping surrounding quotes and backticks, so
non-syntactic names (for example an operator written as `export("op")`
in `NAMESPACE` and wrapped in backticks in `_pkgdown.yml`) are matched
correctly. Common pkgdown selection helpers (`starts_with()`,
`ends_with()`, `contains()`, `matches()`, `all_of()`, `any_of()` and
`everything()`) are supported, and entries prefixed with `-` are treated
as explicit exclusions, which are never reported as missing.

## Examples

``` r
# \donttest{
dir <- tempdir()
usethis::create_package(dir)
#> ✔ Setting active project to "/tmp/RtmpxA2PwQ".
#> ✔ Creating R/.
#> ✔ Writing DESCRIPTION.
#> Package: RtmpxA2PwQ
#> Title: What the Package Does (One Line, Title Case)
#> Version: 0.0.0.9000
#> Authors@R (parsed):
#>     * First Last <first.last@example.com> [aut, cre]
#> Description: What the package does (one paragraph).
#> License: `use_mit_license()`, `use_gpl3_license()` or friends to
#>     pick a license
#> Config/roxygen2/version: 8.1.2
#> Encoding: UTF-8
#> Roxygen: list(markdown = TRUE)
#> ✔ Writing NAMESPACE.
#> ✔ Setting active project to "<no active project>".
usethis::proj_set(dir)
#> ✔ Setting active project to "/tmp/RtmpxA2PwQ".
usethis::use_pkgdown()
#> ✔ Adding "^_pkgdown\\.yml$", "^docs$", and "^pkgdown$" to .Rbuildignore.
#> ✔ Adding "docs" to .gitignore.
#> ✔ Writing _pkgdown.yml.
#> ☐ Edit _pkgdown.yml.
check_pkgdown_reference(dir)
#> ! _pkgdown.yml has no reference section.
# }
```
