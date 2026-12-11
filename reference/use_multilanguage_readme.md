# Create Multilingual README Files

Creates translated README files under `inst/` for a target R package and
prints badges that can be pasted into the main `README.md` to link to
each translation.

The five non-English United Nations official languages are used by
default: Chinese (`zh-cn`), Spanish (`es`), French (`fr`), Arabic
(`ar`), and Russian (`ru`). Any language code (including non-UN
languages) can be supplied via the `lang` argument.

## Usage

``` r
use_multilanguage_readme(
  lang = c("zh-cn", "es", "fr", "ar", "ru"),
  color = "blue",
  ...,
  path = NULL,
  overwrite = FALSE
)
```

## Arguments

- lang:

  Character vector of language codes (e.g. `"zh-cn"`, `"ja"`). Defaults
  to the five non-English UN official languages. Codes must be supported
  by the internal name mapping (see **Language Codes** below) or they
  will be used as-is for badge labels.

- color:

  Color of badge. Defaults to `"blue"`

- ...:

  Not used.

- path:

  Character. Path to the package root directory. If `NULL` (the
  default), uses the current working directory.

- overwrite:

  Logical. If `TRUE`, overwrite existing README translation files.
  Defaults to `FALSE`.

## Value

Invisibly returns a character vector of paths to the created files.

## Language Codes

The following codes have built-in display name mappings:

|         |                       |
|---------|-----------------------|
| Code    | Display Name          |
| `en`    | English               |
| `zh-cn` | Chinese (Simplified)  |
| `zh-tw` | Chinese (Traditional) |
| `es`    | Spanish               |
| `fr`    | French                |
| `de`    | German                |
| `pt`    | Portuguese            |
| `ja`    | Japanese              |
| `ko`    | Korean                |
| `ar`    | Arabic                |
| `ru`    | Russian               |
| `it`    | Italian               |
| `nl`    | Dutch                 |
| `pl`    | Polish                |
| `tr`    | Turkish               |
| `vi`    | Vietnamese            |
| `th`    | Thai                  |
| `id`    | Indonesian            |
| `hi`    | Hindi                 |

Unrecognised codes are used verbatim as badge labels.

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
use_multilanguage_readme(path = dir)
#> ✔ Created /tmp/RtmpxA2PwQ/inst/translations/README.zh-cn.md.
#> ✔ Created /tmp/RtmpxA2PwQ/inst/translations/README.es.md.
#> ✔ Created /tmp/RtmpxA2PwQ/inst/translations/README.fr.md.
#> ✔ Created /tmp/RtmpxA2PwQ/inst/translations/README.ar.md.
#> ✔ Created /tmp/RtmpxA2PwQ/inst/translations/README.ru.md.
#> ✔ Created 5 README translation files in inst/translations.
#> ☐ Consider pasting the following badges into your main README.md:
#> 
#> [![简体中文](https://img.shields.io/badge/README-%E7%AE%80%E4%BD%93%E4%B8%AD%E6%96%87-blue)](inst/translations/README.zh-cn.md)
#> [![Español](https://img.shields.io/badge/README-Espa%C3%B1ol-blue)](inst/translations/README.es.md)
#> [![Français](https://img.shields.io/badge/README-Fran%C3%A7ais-blue)](inst/translations/README.fr.md)
#> [![العربية](https://img.shields.io/badge/README-%D8%A7%D9%84%D8%B9%D8%B1%D8%A8%D9%8A%D8%A9-blue)](inst/translations/README.ar.md)
#> [![Русский](https://img.shields.io/badge/README-%D0%A0%D1%83%D1%81%D1%81%D0%BA%D0%B8%D0%B9-blue)](inst/translations/README.ru.md)
#> 

# Custom languages
use_multilanguage_readme(c("de", "ja", "ko"), path = dir)
#> ✔ Created /tmp/RtmpxA2PwQ/inst/translations/README.de.md.
#> ✔ Created /tmp/RtmpxA2PwQ/inst/translations/README.ja.md.
#> ✔ Created /tmp/RtmpxA2PwQ/inst/translations/README.ko.md.
#> ✔ Created 3 README translation files in inst/translations.
#> ☐ Consider pasting the following badges into your main README.md:
#> 
#> [![Deutsch](https://img.shields.io/badge/README-Deutsch-blue)](inst/translations/README.de.md)
#> [![日本語](https://img.shields.io/badge/README-%E6%97%A5%E6%9C%AC%E8%AA%9E-blue)](inst/translations/README.ja.md)
#> [![한국어](https://img.shields.io/badge/README-%ED%95%9C%EA%B5%AD%EC%96%B4-blue)](inst/translations/README.ko.md)
#> 
# }
```
