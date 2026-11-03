//! Native filesystem boundary. Browser execution supplies an in-memory adapter.
pub(crate) use std::env::current_dir;
pub(crate) use std::fs::{read_dir, read_to_string, write};
use std::path::Path;

pub(crate) fn exists(path: impl AsRef<Path>) -> bool {
    path.as_ref().exists()
}

pub(crate) fn is_dir(path: impl AsRef<Path>) -> bool {
    path.as_ref().is_dir()
}
