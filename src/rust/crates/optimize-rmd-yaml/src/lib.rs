//! Enrich the YAML header of an Rmd file from the package DESCRIPTION.
use extendr_api::prelude::*;

pub mod ory;

extendr_module! {
    mod optimize_rmd_yaml;
    use ory;
}
