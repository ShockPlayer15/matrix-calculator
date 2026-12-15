pub mod cli;
#[cfg(feature = "desktop")]
pub mod gui;
pub mod matrix;
pub mod web;

pub use matrix::{Matrix, MatrixError};
