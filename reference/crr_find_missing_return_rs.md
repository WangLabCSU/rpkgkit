# Find exported functions without a `@return` roxygen tag.

Each hit is a list with `name`, `line1`, `col1` and `col2`; the position
points at the `function` keyword of the offending definition.

## Usage

``` r
crr_find_missing_return_rs(text)
```
