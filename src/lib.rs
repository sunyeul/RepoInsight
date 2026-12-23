//! Reads the structure of a Python codebase without running any Python.
//!
//! - [`scan`] finds the Python files and reads each one.
//! - [`structure`] turns source code into a list of definitions.
//! - [`render`] prints the result as an indented tree.

pub mod render;
pub mod scan;
pub mod structure;
