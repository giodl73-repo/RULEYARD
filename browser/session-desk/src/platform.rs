//! A case-sensitive supplied-packet filesystem. Never consult host files or environment.
use crate::capture::STATE;
use std::{
    io,
    path::{Path, PathBuf},
};

fn key(path: impl AsRef<Path>) -> io::Result<String> {
    let text = path.as_ref().to_string_lossy().replace('\\', "/");
    let text = text.trim_start_matches("./").trim_end_matches('/');
    if text == "." || text.is_empty() {
        return Ok(String::new());
    }
    if !crate::path_ok(text) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "invalid packet path",
        ));
    }
    Ok(text.to_string())
}
fn absent() -> io::Error {
    io::Error::new(
        io::ErrorKind::NotFound,
        "path is absent from the supplied packet",
    )
}
pub(crate) mod environment {
    #[cfg(test)]
    pub fn temp_dir() -> std::path::PathBuf {
        std::path::PathBuf::from("virtual-test-temp")
    }
    pub fn var(name: &str) -> Result<String, std::env::VarError> {
        if name == "MARATHON_STATE_DIR" {
            Ok("state".into())
        } else {
            Err(std::env::VarError::NotPresent)
        }
    }
}
pub(crate) mod input {
    pub fn stdin() -> std::io::Cursor<Vec<u8>> {
        super::STATE.with(|s| std::io::Cursor::new(s.borrow().stdin.as_bytes().to_vec()))
    }
}
pub(crate) mod filesystem {
    use super::*;
    #[cfg(test)]
    pub fn remove_dir_all(path: impl AsRef<Path>) -> io::Result<()> {
        let k = key(path)?;
        let prefix = k.clone() + "/";
        STATE.with(|s| {
            let mut s = s.borrow_mut();
            s.files.retain(|p, _| p != &k && !p.starts_with(&prefix));
            s.dirs.retain(|p| p != &k && !p.starts_with(&prefix));
        });
        Ok(())
    }
    pub fn exists(path: impl AsRef<Path>) -> bool {
        key(path).ok().is_some_and(|k| {
            STATE.with(|s| {
                let s = s.borrow();
                k.is_empty() || s.files.contains_key(&k) || s.dirs.contains(&k)
            })
        })
    }
    pub fn is_file(path: impl AsRef<Path>) -> bool {
        key(path)
            .ok()
            .is_some_and(|k| STATE.with(|s| s.borrow().files.contains_key(&k)))
    }
    pub fn read_to_string(path: impl AsRef<Path>) -> io::Result<String> {
        let k = key(path)?;
        STATE.with(|s| s.borrow().files.get(&k).cloned().ok_or_else(absent))
    }
    pub fn create_dir_all(path: impl AsRef<Path>) -> io::Result<()> {
        let k = key(path)?;
        STATE.with(|s| {
            let mut s = s.borrow_mut();
            let mut prefix = String::new();
            for part in k.split('/').filter(|p| !p.is_empty()) {
                if !prefix.is_empty() {
                    prefix.push('/');
                }
                prefix.push_str(part);
                if s.files.contains_key(&prefix) {
                    return Err(io::Error::new(
                        io::ErrorKind::AlreadyExists,
                        "packet file occupies directory path",
                    ));
                }
                s.dirs.insert(prefix.clone());
            }
            Ok(())
        })
    }
    pub fn write(path: impl AsRef<Path>, contents: impl AsRef<[u8]>) -> io::Result<()> {
        let k = key(path)?;
        if k.is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "packet file path is empty",
            ));
        }
        let text = std::str::from_utf8(contents.as_ref())
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "packet file must be UTF-8"))?;
        if text.len() > 131072 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "proposed file exceeds 128 KiB",
            ));
        }
        let parent = k.rsplit_once('/').map(|v| v.0).unwrap_or("");
        STATE.with(|s| {
            let mut s = s.borrow_mut();
            if !parent.is_empty() && !s.dirs.contains(parent) {
                return Err(absent());
            }
            if s.dirs.contains(&k) {
                return Err(io::Error::new(
                    io::ErrorKind::AlreadyExists,
                    "packet directory occupies file path",
                ));
            }
            let total = s.files.values().map(String::len).sum::<usize>()
                - s.files.get(&k).map_or(0, String::len)
                + text.len();
            if total > 1048576 || (!s.files.contains_key(&k) && s.files.len() >= 130) {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "proposed packet exceeds output bounds",
                ));
            }
            s.files.insert(k.clone(), text.to_string());
            Ok(())
        })
    }
    pub fn rename(from: impl AsRef<Path>, to: impl AsRef<Path>) -> io::Result<()> {
        let from = key(from)?;
        let to = key(to)?;
        let text = read_to_string(&from)?;
        write(&to, text)?;
        if from != to {
            STATE.with(|s| s.borrow_mut().files.remove(&from));
        }
        Ok(())
    }
    pub fn remove_file(path: impl AsRef<Path>) -> io::Result<()> {
        let k = key(path)?;
        STATE.with(|s| {
            s.borrow_mut()
                .files
                .remove(&k)
                .map(|_| ())
                .ok_or_else(absent)
        })
    }
    pub struct Entry(PathBuf);
    impl Entry {
        pub fn path(&self) -> PathBuf {
            self.0.clone()
        }
    }
    pub fn read_dir(path: impl AsRef<Path>) -> io::Result<std::vec::IntoIter<io::Result<Entry>>> {
        let path = path.as_ref();
        let k = key(path)?;
        let names = STATE.with(|s| {
            let s = s.borrow();
            if !k.is_empty() && !s.dirs.contains(&k) {
                return Err(absent());
            }
            let prefix = if k.is_empty() { String::new() } else { k + "/" };
            Ok(s.files
                .keys()
                .chain(s.dirs.iter())
                .filter_map(|p| p.strip_prefix(&prefix))
                .filter(|p| !p.is_empty())
                .map(|p| p.split('/').next().unwrap().to_string())
                .collect::<std::collections::BTreeSet<_>>())
        })?;
        Ok(names
            .into_iter()
            .map(|p| Ok(Entry(path.join(p))))
            .collect::<Vec<_>>()
            .into_iter())
    }
    pub struct OpenOptions {
        create: bool,
        append: bool,
    }
    impl OpenOptions {
        pub fn new() -> Self {
            Self {
                create: false,
                append: false,
            }
        }
        pub fn create(&mut self, value: bool) -> &mut Self {
            self.create = value;
            self
        }
        pub fn append(&mut self, value: bool) -> &mut Self {
            self.append = value;
            self
        }
        pub fn open(&self, path: impl AsRef<Path>) -> io::Result<File> {
            let k = key(path)?;
            if !is_file(&k) {
                if self.create {
                    write(&k, "")?;
                } else {
                    return Err(absent());
                }
            }
            if !self.append {
                return Err(io::Error::new(
                    io::ErrorKind::Unsupported,
                    "only native append mode is supported",
                ));
            }
            Ok(File(k))
        }
    }
    pub struct File(String);
    impl io::Write for File {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            let mut text = read_to_string(&self.0)?.into_bytes();
            text.extend_from_slice(buf);
            write(&self.0, text)?;
            Ok(buf.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
}
