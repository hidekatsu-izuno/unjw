//! Java Pattern execution over borrowed UTF-16 and compact character inputs.
#![forbid(unsafe_code)]

pub mod ascii;
pub mod engine;

use unjw::java::{case_data::point_at, regex::{canonical, classes, parse}};
