//! GitHub-backed vendoring used by `use_vendor()`.
//!
//! The R function keeps the public arguments and the `cli` messages; the
//! requests, the DESCRIPTION parsing and the generated files are implemented
//! here.

pub mod desc;
pub mod files;
pub mod uv;

use extendr_api::prelude::*;

extendr_module! {
    mod use_vendor;
    use uv;
}
