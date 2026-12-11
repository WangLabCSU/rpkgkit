# Create a (pkgname)-package.R file from a template

Copies the built-in `zzz_template.R` to the target package's `R/`
directory and replaces template placeholders (all-caps words) with
values from the package `DESCRIPTION` file.

Template placeholders replaced:

- `PKG` — package name

- `PKG-package` — `{pkgname}-package`

- `TITLE` — package title

- `DESCRIPTION` — package description (multiline values get `#' `
  prefix)

- `LICENSE` — license type

Other information:

- `.onLoad` and `.onAttach` is added to the file.

- `usethis` namespace is added to the file.

## Usage

``` r
use_zzz(
  path = NULL,
  file_name = NULL,
  overwrite = FALSE,
  open = rlang::is_interactive(),
  ...
)
```

## Arguments

- path:

  Character. Path to the package root directory. If `NULL` (the
  default), uses the current working directory.

- file_name:

  Character. Output file name. Defaults to `"<pkg_name>-package.R"`.

- overwrite:

  Logical. If `TRUE`, overwrite an existing file. Defaults to `FALSE`.

- open:

  Logical. Whether to open the created file in the default editor.

- ...:

  Not used.

## Value

Invisibly returns the path to the created file.

## Examples

``` r
# \donttest{
dir <- tempdir()
usethis::create_package(dir)
#> ✔ Setting active project to "/tmp/RtmpxA2PwQ".
#> ℹ Leaving DESCRIPTION unchanged.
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
#> ✔ Setting active project to "/tmp/RtmpxA2PwQ".
use_zzz(dir)
#> ✔ Created /tmp/RtmpxA2PwQ/R/RtmpxA2PwQ-package.R from template.
#> ✔ Adding cli to Imports field in DESCRIPTION.
#> ☐ Refer to functions with `cli::fun()`.
# }
```
