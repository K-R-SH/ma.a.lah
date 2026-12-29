//! The storage interface. All module files are read through it.
//!
//! Paths are relative to the module root, use `/` as the separator, and never
//! start with `/`. For example `mods.d/kjv.conf` or `modules/texts/ztext/kjv/ot.bzs`.

use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

pub trait Storage: Send + Sync {
    /// Whole file.
    fn read(&self, path: &str) -> io::Result<Vec<u8>>;
    /// Up to `len` bytes starting at `offset`. Returns fewer bytes at the end of the file,
    /// and an empty vector at or past the end.
    fn read_range(&self, path: &str, offset: u64, len: usize) -> io::Result<Vec<u8>>;
    /// File size in bytes.
    fn len(&self, path: &str) -> io::Result<u64>;
    /// Names (not paths) of the files and folders directly inside `dir`, sorted.
    fn list(&self, dir: &str) -> io::Result<Vec<String>>;
    /// Whether a file or folder exists.
    fn exists(&self, path: &str) -> bool;
}

/// Storage on the local filesystem, under one root folder.
#[derive(Debug, Clone)]
pub struct FsStorage {
    root: PathBuf,
}

impl FsStorage {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        FsStorage { root: root.into() }
    }

    fn resolve(&self, path: &str) -> io::Result<PathBuf> {
        let mut p = self.root.clone();
        for part in path.split('/').filter(|s| !s.is_empty()) {
            if part == ".." {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "path escapes the root",
                ));
            }
            if part != "." {
                p.push(part);
            }
        }
        Ok(p)
    }
}

impl Storage for FsStorage {
    fn read(&self, path: &str) -> io::Result<Vec<u8>> {
        std::fs::read(self.resolve(path)?)
    }

    fn read_range(&self, path: &str, offset: u64, len: usize) -> io::Result<Vec<u8>> {
        use std::io::{Read, Seek, SeekFrom};
        let mut f = std::fs::File::open(self.resolve(path)?)?;
        let size = f.metadata()?.len();
        if offset >= size {
            return Ok(Vec::new());
        }
        f.seek(SeekFrom::Start(offset))?;
        let want = len.min(usize::try_from(size - offset).unwrap_or(usize::MAX));
        let mut buf = vec![0u8; want];
        f.read_exact(&mut buf)?;
        Ok(buf)
    }

    fn len(&self, path: &str) -> io::Result<u64> {
        Ok(std::fs::metadata(self.resolve(path)?)?.len())
    }

    fn list(&self, dir: &str) -> io::Result<Vec<String>> {
        let mut names = Vec::new();
        for e in std::fs::read_dir(self.resolve(dir)?)? {
            names.push(e?.file_name().to_string_lossy().into_owned());
        }
        names.sort();
        Ok(names)
    }

    fn exists(&self, path: &str) -> bool {
        self.resolve(path).is_ok_and(|p| Path::new(&p).exists())
    }
}

/// Storage in memory. Used by tests, and the shape a browser build would use.
#[derive(Debug, Default, Clone)]
pub struct MemStorage {
    files: BTreeMap<String, Vec<u8>>,
}

impl MemStorage {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, path: &str, data: impl Into<Vec<u8>>) {
        self.files.insert(norm(path), data.into());
    }

    /// Copy every file under `root` on disk into memory.
    pub fn from_dir(root: impl AsRef<Path>) -> io::Result<Self> {
        fn walk(base: &Path, dir: &Path, out: &mut MemStorage) -> io::Result<()> {
            for e in std::fs::read_dir(dir)? {
                let p = e?.path();
                if p.is_dir() {
                    walk(base, &p, out)?;
                } else {
                    let rel = p
                        .strip_prefix(base)
                        .map_err(io::Error::other)?
                        .to_string_lossy()
                        .replace('\\', "/");
                    out.insert(&rel, std::fs::read(&p)?);
                }
            }
            Ok(())
        }
        let mut s = MemStorage::new();
        walk(root.as_ref(), root.as_ref(), &mut s)?;
        Ok(s)
    }
}

fn norm(path: &str) -> String {
    path.split('/')
        .filter(|s| !s.is_empty() && *s != ".")
        .collect::<Vec<_>>()
        .join("/")
}

fn not_found(path: &str) -> io::Error {
    io::Error::new(io::ErrorKind::NotFound, format!("not found: {path}"))
}

impl Storage for MemStorage {
    fn read(&self, path: &str) -> io::Result<Vec<u8>> {
        self.files
            .get(&norm(path))
            .cloned()
            .ok_or_else(|| not_found(path))
    }

    fn read_range(&self, path: &str, offset: u64, len: usize) -> io::Result<Vec<u8>> {
        let f = self.files.get(&norm(path)).ok_or_else(|| not_found(path))?;
        let start = usize::try_from(offset).map_or(f.len(), |o| o.min(f.len()));
        let end = start.saturating_add(len).min(f.len());
        Ok(f.get(start..end).unwrap_or_default().to_vec())
    }

    fn len(&self, path: &str) -> io::Result<u64> {
        self.files
            .get(&norm(path))
            .map(|f| f.len() as u64)
            .ok_or_else(|| not_found(path))
    }

    fn list(&self, dir: &str) -> io::Result<Vec<String>> {
        let d = norm(dir);
        let prefix = if d.is_empty() {
            String::new()
        } else {
            format!("{d}/")
        };
        let mut names: Vec<String> = self
            .files
            .keys()
            .filter_map(|k| k.strip_prefix(&prefix))
            .filter_map(|rest| rest.split('/').next().map(str::to_string))
            .collect();
        names.sort();
        names.dedup();
        if names.is_empty() && !d.is_empty() {
            return Err(not_found(dir));
        }
        Ok(names)
    }

    fn exists(&self, path: &str) -> bool {
        let p = norm(path);
        self.files.contains_key(&p) || {
            let prefix = format!("{p}/");
            self.files.keys().any(|k| k.starts_with(&prefix))
        }
    }
}
