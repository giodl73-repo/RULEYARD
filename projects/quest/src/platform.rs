//! Native IO dispatch only. All session, loader, dice and policy logic stays in cli.rs.
pub(crate) mod environment {
    #[cfg(test)]
    pub use std::env::temp_dir;
    pub use std::env::var;
}

pub(crate) mod input {
    pub use std::io::stdin;
}

pub(crate) mod filesystem {
    #[cfg(test)]
    pub use std::fs::remove_dir_all;
    pub use std::fs::{
        create_dir_all, read_dir, read_to_string, remove_file, rename, write, OpenOptions,
    };
    use std::path::Path;

    pub fn exists(path: impl AsRef<Path>) -> bool {
        path.as_ref().exists()
    }

    pub fn is_file(path: impl AsRef<Path>) -> bool {
        path.as_ref().is_file()
    }
}
