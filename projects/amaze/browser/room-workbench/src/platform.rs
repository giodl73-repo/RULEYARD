//! Supplied-packet IO only: no native filesystem fallback.
use crate::capture::STATE;
use std::{
    collections::BTreeSet,
    io,
    path::{Path, PathBuf},
};

fn key(path: impl AsRef<Path>) -> String {
    path.as_ref()
        .to_string_lossy()
        .replace('\\', "/")
        .trim_start_matches("./")
        .trim_end_matches('/')
        .to_string()
}
fn absent() -> io::Error {
    io::Error::new(
        io::ErrorKind::NotFound,
        "path is absent from the supplied packet",
    )
}
pub(crate) fn exists(path: impl AsRef<Path>) -> bool {
    let k = key(path);
    STATE.with(|s| {
        let s = s.borrow();
        k.is_empty()
            || k == "."
            || s.files.contains_key(&k)
            || s.files.keys().any(|p| p.starts_with(&(k.clone() + "/")))
    })
}
pub(crate) fn is_dir(path: impl AsRef<Path>) -> bool {
    let k = key(path);
    k.is_empty()
        || k == "."
        || STATE.with(|s| {
            s.borrow()
                .files
                .keys()
                .any(|p| k.is_empty() || k == "." || p.starts_with(&(k.clone() + "/")))
        })
}
pub(crate) fn read_to_string(path: impl AsRef<Path>) -> io::Result<String> {
    STATE.with(|s| s.borrow().files.get(&key(path)).cloned().ok_or_else(absent))
}
pub(crate) fn write(path: impl AsRef<Path>, contents: impl AsRef<[u8]>) -> io::Result<()> {
    let k = key(path);
    if !crate::path_ok(&k) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "invalid proposed packet path",
        ));
    }
    let text = std::str::from_utf8(contents.as_ref()).map_err(|_| {
        io::Error::new(io::ErrorKind::InvalidData, "packet documents must be UTF-8")
    })?;
    if text.len() > 131072 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "proposed file exceeds 128 KiB",
        ));
    }
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        s.files.insert(k.clone(), text.to_string());
        s.changes.insert(k, text.to_string());
    });
    Ok(())
}
pub(crate) struct Entry(PathBuf);
impl Entry {
    pub(crate) fn path(&self) -> PathBuf {
        self.0.clone()
    }
}
pub(crate) fn read_dir(
    path: impl AsRef<Path>,
) -> io::Result<std::vec::IntoIter<io::Result<Entry>>> {
    let path = path.as_ref();
    if !is_dir(path) {
        return Err(absent());
    }
    let k = key(path);
    let prefix = if k == "." || k.is_empty() {
        String::new()
    } else {
        k + "/"
    };
    let names: BTreeSet<String> = STATE.with(|s| {
        s.borrow()
            .files
            .keys()
            .filter_map(|p| {
                p.strip_prefix(&prefix)
                    .and_then(|p| p.split('/').next())
                    .map(str::to_string)
            })
            .collect()
    });
    Ok(names
        .into_iter()
        .map(|name| Ok(Entry(path.join(name))))
        .collect::<Vec<_>>()
        .into_iter())
}
pub(crate) fn current_dir() -> io::Result<PathBuf> {
    Ok(PathBuf::from("."))
}
