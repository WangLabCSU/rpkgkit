//! Check exported functions for a `@return` roxygen tag (CRAN policy).
use extendr_api::prelude::*;

pub mod crr;

extendr_module! {
    mod check_roxy_return;
    use crr;
}
