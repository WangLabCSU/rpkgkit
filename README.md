<!-- README.md is generated from README.Rmd. Please edit that file. -->

# rpkgkit <a href="https://wanglabcsu.github.io/rpkgkit/"><img src="man/figures/logo.png" align="right" height="139" alt="rpkgkit website" /></a>

<!-- badges: start -->

[![CRAN-status](https://www.r-pkg.org/badges/version/rpkgkit)](https://CRAN.R-project.org/package=rpkgkit)
[![R-universe-version](https://wanglabcsu.r-universe.dev/rpkgkit/badges/version)](https://wanglabcsu.r-universe.dev/rpkgkit)
[![R-CMD-check](https://github.com/WangLabCSU/rpkgkit/actions/workflows/R-CMD-check.yaml/badge.svg)](https://github.com/WangLabCSU/rpkgkit/actions/workflows/R-CMD-check.yaml)
[![Codesize](https://img.shields.io/github/languages/code-size/WangLabCSU/rpkgkit.svg)](https://github.com/WangLabCSU/rpkgkit)
[![Codecov-testcoverage](https://codecov.io/gh/WangLabCSU/rpkgkit/graph/badge.svg)](https://app.codecov.io/gh/WangLabCSU/rpkgkit)
[![Ask
DeepWiki](https://img.shields.io/badge/Ask-DeepWiki-8A2BE2)](https://deepwiki.com/WangLabCSU/rpkgkit)
[![Dependencies](https://tinyverse.netlify.app/badge/rpkgkit)](https://cran.r-project.org/package=rpkgkit)
[![简体中文](https://img.shields.io/badge/README-%E7%AE%80%E4%BD%93%E4%B8%AD%E6%96%87-blue)](inst/translations/README.zh-cn.md)
[![Español](https://img.shields.io/badge/README-Espa%C3%B1ol-blue)](inst/translations/README.es.md)
[![extendr](https://img.shields.io/badge/extendr-%5E0.9.0-276DC2)](https://extendr.github.io/extendr/extendr_api/)
[![MSRV](https://img.shields.io/badge/rustc-1.85.0%2B-orange)](https://github.com/WangLabCSU/rpkgkit/blob/main/src/rust/Cargo.toml)
<!-- badges: end -->

## Overview

`rpkgkit` provides utilities for creating and maintaining R packages.
The functions support common development tasks such as managing
standalone scripts, maintaining `NEWS.md`, modernizing R source,
configuring package infrastructure, and maintaining README files.

Most functions detect the active file context in RStudio and Positron
(2026.10.1 or later), so a file path can often be omitted.

## Installation

Install the released version from CRAN:

``` r
install.packages("rpkgkit")
```

Install the development version from r-universe:

``` r
install.packages(
  "rpkgkit",
  repos = c("https://wanglabcsu.r-universe.dev", "https://cloud.r-project.org")
)
```

Or install from GitHub (recommended):

``` r
pak::pak("WangLabCSU/rpkgkit")
```

## Guides

Detailed, copy-ready examples are organized by task in the package
website:

- [Function cheat
  sheet](https://wanglabcsu.github.io/rpkgkit/articles/cheatsheet.html):
  one-line quick reference to the commonly used functions.
- [rpkgkit standalone
  scripts](https://wanglabcsu.github.io/rpkgkit/articles/standalone_tools.html):
  import standalone helpers, manage their metadata, and discover or
  create standalone files.
- [Code
  Convertion](https://wanglabcsu.github.io/rpkgkit/articles/code_convertion.html):
  qualify package calls, check source code, modernize syntax, and
  convert integer or non-ASCII literals.
- [Edit NEWS](https://wanglabcsu.github.io/rpkgkit/articles/news.html):
  create, update, display, and validate `NEWS.md` entries.
- [Package Setup &
  Maintenace](https://wanglabcsu.github.io/rpkgkit/articles/pkg_maintain.html):
  configure package infrastructure, vendor permissively licensed code,
  and manage ignore files.
- [Tools for README &
  Documentation](https://wanglabcsu.github.io/rpkgkit/articles/readme_and_doc.html):
  create README translations and insert or generate badges.

It’s recommended to use following packages together with `rpkgkit`:

- [`pkgdown`](https://pkgdown.r-lib.org/) /
  [`pkgdown.offline`](https://nanx.me/pkgdown.offline/): generate
  package website.
- [`pkgload`](https://pkgload.r-lib.org/): load package source code.
- [`flir`](https://flir.etiennebacher.com/) /
  [`jarl`](https://jarl.etiennebacher.com/) /
  [`lintr`](https://lintr.r-lib.org/): lint and fix source code.
- [`air`](https://posit-dev.github.io/air/): format source code.
- [`usethis`](https://usethis.r-lib.org/): manage package metadata.
- [`devtools`](https://devtools.r-lib.org/): build and check package.

## Addin

After v0.1.23, `rpkgkit` ships an addin that can be used in RStudio.
It’s available in the `Addins` menu, and can be accessed by pressing
`Ctrl+Shift+P` (Windows/Linux) or `Cmd+Shift+P` (macOS).

If you want to use addins in Positron, you can use [Positron R
Wizard](https://github.com/ntluong95/positron-r-wizard.git) extension.

## Dependencies

``` r
pak::local_deps_tree()
# local::. 0.2.0 [new][bld]
# ├─cli 3.6.6 [new][bld][cmp]
# ├─lifecycle 1.0.5 [new][bld]
# │ ├─cli
# │ └─rlang 1.3.0 [new][bld][cmp]
# ├─rlang
# └─rstudioapi 0.19.0 [new][bld]

# Key:  [new] new | [bld] build | [cmp] compile
```

## AI skills

`rpkgkit` ships an agent skill that tells coding agents when to reach
for `rpkgkit` and how to call it. It follows the [Agent
Skills](https://skills.sh) layout, so it works with Claude Code, Codex,
Cursor, Positron, and other compatible agents:

``` bash
npx skills add WangLabCSU/rpkgkit --skill rpkgkit
```

Add `-g` to install it for every project, and `-a <agent>` to skip the
agent prompt. The skill source lives in
[`skills/rpkgkit/`](https://github.com/WangLabCSU/rpkgkit/tree/main/skills/rpkgkit).

## Citation

``` r
citation("rpkgkit")
#> To cite rpkgkit in publications use:
#> 
#>   Yang Y (2026). _rpkgkit: Create and Maintain R Packages_. R package
#>   version 0.1.24, <https://wanglabcsu.github.io/rpkgkit/>.
#> 
#> A BibTeX entry for LaTeX users is
#> 
#>   @Manual{,
#>     title = {rpkgkit: Create and Maintain R Packages},
#>     author = {Yuxi Yang},
#>     year = {2026},
#>     note = {R package version 0.1.24},
#>     url = {https://wanglabcsu.github.io/rpkgkit/},
#>   }
#> 
#> Corresponding repository: https://github.com/WangLabCSU/rpkgkit
```

## Acknowledgements

We would like to thank the following people and projects:

- The authors of the [pedant](https://github.com/wurli/pedant) package —
  **Jacob Scott**, **Christopher T. Kenny**, and **Sebastian Lammers** —
  whose code is included (under MIT license) in `R/vendor-pedant.R`.
- The authors of the [pkgdev](https://github.com/dieghernan/pkgdev)
  package — **Diego Hernangómez** — whose code is included (under MIT
  license) in `R/vendor-pkgdev.R`.
- All contributors and users who have reported issues, suggested
  features, or helped improve the package.
