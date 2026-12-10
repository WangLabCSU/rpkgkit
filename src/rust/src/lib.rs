//! Registers the R wrappers of every checker crate.
//!
//! The implementation lives in one crate per checker under `crates/`, so a
//! change to one checker only rebuilds that crate and this aggregator. This
//! crate owns the `staticlib` and the generated `document` binary; it only
//! re-exports the submodules and extends the metadata with each of them.

use extendr_api::prelude::*;

pub use rpkgkit_check_roxy_return as check_roxy_return;
pub use rpkgkit_convert_func_syntax as convert_func_syntax;
pub use rpkgkit_convert_int_literal as convert_int_literal;
pub use rpkgkit_convert_pipe as convert_pipe;
pub use rpkgkit_detect_dontrun as detect_dontrun;
pub use rpkgkit_detect_fn_arg_path as detect_fn_arg_path;
pub use rpkgkit_detect_lost_glue_brace as detect_lost_glue_brace;
pub use rpkgkit_detect_print_and_cat as detect_print_and_cat;
pub use rpkgkit_detect_unmatch_nocov_marker as detect_unmatch_nocov_marker;
pub use rpkgkit_get_var_value as get_var_value;
pub use rpkgkit_make_func_call_explicit as make_func_call_explicit;
pub use rpkgkit_optimize_rmd_yaml as optimize_rmd_yaml;
pub use rpkgkit_r_standalone as r_standalone;
pub use rpkgkit_rename_func as rename_func;
pub use rpkgkit_use_air_table as use_air_table;
pub use rpkgkit_use_r as use_r;
pub use rpkgkit_use_vendor as use_vendor;
pub use rpkgkit_zeallot as zeallot;

// Macro to generate exports.
// This ensures exported functions are registered with R.
// See corresponding C code in `entrypoint.c`.
extendr_module! {
    mod rpkgkit;
    use check_roxy_return;
    use convert_func_syntax;
    use convert_int_literal;
    use convert_pipe;
    use detect_dontrun;
    use detect_fn_arg_path;
    use detect_lost_glue_brace;
    use detect_print_and_cat;
    use detect_unmatch_nocov_marker;
    use get_var_value;
    use make_func_call_explicit;
    use optimize_rmd_yaml;
    use rename_func;
    use use_air_table;
    use use_r;
    use use_vendor;
    use zeallot;
    use r_standalone;
}
