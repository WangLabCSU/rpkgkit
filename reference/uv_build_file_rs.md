# Write one generated vendored file.

`contents` is parallel to `files`; every element is a character vector
of source lines.

## Usage

``` r
uv_build_file_rs(
  target,
  repo,
  repo_url,
  author_str,
  license,
  owner,
  files,
  all_files,
  vendor_version,
  comment,
  imports,
  include_imports,
  nocov,
  contents,
  date
)
```
