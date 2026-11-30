//! Detect base-R functions and syntax that need a recent R version.

use extendr_api::prelude::*;

pub mod ur;

extendr_module! {
    mod use_r;
    use ur;
}
