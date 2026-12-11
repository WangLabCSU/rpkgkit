# Generate AI Translation Disclaimer Badge

Prints a shields.io badge and a blockquote note for each specified
language that can be copied into a translated README file to indicate
the content was AI-translated and has not been reviewed.

Each language entry consists of:

- A badge:
  `[![AI|<LANG>](https://img.shields.io/badge/AI-<LANG>-yellow)]()`

- A blockquote with the full disclaimer text in that language

## Usage

``` r
badge_translated_by_ai(lang = "en", color = "yellow")
```

## Arguments

- lang:

  Character vector of language codes (e.g. `"zh-cn"`, `"ja"`). Defaults
  to `NULL`, which outputs disclaimers for **all** 19 supported
  languages. Pass a single code to get one entry only.

- color:

  Color of badge. Defaults to `"yellow"`

## Value

Invisibly returns a named list of character vectors, where each element
contains the badge line and blockquote note for one language.

## Examples

``` r
# \donttest{
# All 19 languages
badge_translated_by_ai()
#> ☐ Consider copying the following statement to the AI-translated file(s):
#> 
#> [![AI](https://img.shields.io/badge/AI-English-yellow)]()
#> 
#> > This content was translated by AI and has not been reviewed. It is not the author's native language and is for reference only.
#> 

# Just one language
badge_translated_by_ai("de")
#> ☐ Consider copying the following statement to the AI-translated file(s):
#> 
#> [![AI](https://img.shields.io/badge/AI-Deutsch-yellow)]()
#> 
#> > Dieser Inhalt wurde von KI übersetzt und nicht überprüft. Es ist nicht die Muttersprache des Autors und dient nur als Referenz.
#> 

# A few languages
badge_translated_by_ai(c("ja", "ko"))
#> ☐ Consider copying the following statement to the AI-translated file(s):
#> 
#> [![AI](https://img.shields.io/badge/AI-%E6%97%A5%E6%9C%AC%E8%AA%9E-yellow)]()
#> 
#> > このコーンテーツはAIによって翻訳されており、レビフーされていません。著者の母語ではなく、参考までにご提供しています。
#> 
#> [![AI](https://img.shields.io/badge/AI-%ED%95%9C%EA%B5%AD%EC%96%B4-yellow)]()
#> 
#> > 이 콘텐츠는 AI로 번역되었으며 검토되지 않았습니다. 작성자의 모국어가 아니며 참고용으로만 제공됩니다.
#> 
# }
```
