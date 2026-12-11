# Create a GitHub Actions Workflow to Sync Main to Test Branch

Copies the built-in `sync_test_branch.yml` workflow template and the
corresponding `sync-test-branch` composite action to the target
package's `.github/` directory. The workflow runs only after
`R-CMD-check.yaml` successfully completes for a push to `main`/`master`,
then force-pushes the checked commit onto the `test` branch.

**Safety mechanism**: If the `test` branch contains commits that are not
reachable from `main` (i.e., unmerged work-in-progress), the sync is
skipped to avoid overwriting unmerged changes.

This enables convenient isolated debugging: work on the `test` branch,
push experimental changes, and each push to `main` will reset `test` to
match `main` (as long as no unmerged work exists on `test`).

## Usage

``` r
use_workflow_test_branch(path = NULL, overwrite = FALSE)
```

## Arguments

- path:

  Character. Path to the package root directory. If `NULL` (the
  default), uses the current working directory.

- overwrite:

  Logical. If `TRUE`, overwrite existing workflow and action files.
  Defaults to `FALSE`.

## Value

Invisibly returns the path to the created workflow file.

## Examples

``` r
# \donttest{
temp <- tempdir()
usethis::create_package(temp)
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
use_workflow_test_branch(temp)
#> ✔ Created workflow: /tmp/RtmpxA2PwQ/.github/workflows/sync_test_branch.yml
#> → It runs after "R-CMD-check.yaml" succeeds for "main/master", then syncs the
#>   checked commit to "test".
#> → If "test" has unmerged work, the sync is skipped automatically.
use_workflow_test_branch(temp, overwrite = TRUE)
#> ✔ Created workflow: /tmp/RtmpxA2PwQ/.github/workflows/sync_test_branch.yml
#> → It runs after "R-CMD-check.yaml" succeeds for "main/master", then syncs the
#>   checked commit to "test".
#> → If "test" has unmerged work, the sync is skipped automatically.
# }
```
