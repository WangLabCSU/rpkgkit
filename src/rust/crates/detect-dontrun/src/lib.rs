//! Detect dontrun tags in roxygen2 documentation.
use extendr_api::prelude::*;

pub mod ddr;

extendr_module! {
    mod detect_dontrun;
    use ddr;
}
