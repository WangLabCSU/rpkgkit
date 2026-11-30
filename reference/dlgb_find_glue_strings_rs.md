# String literals inside glue()/glue_data()/cli\_\*() calls.

Each item also carries the brace-balance result (`balanced`, `hl_start`,
`hl_end`) so callers do not need one R -\> Rust round trip per string.

## Usage

``` r
dlgb_find_glue_strings_rs(text)
```
