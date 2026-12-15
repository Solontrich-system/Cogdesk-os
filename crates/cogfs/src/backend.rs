//! Storage backend primitives for CogFS object payloads.
//!
//! Backends store opaque object keys, never user-supplied virtual paths. The
//! namespace and permissions remain owned by CogFS metadata.
use std::{collections::BTreeMap, fs::{self, File, OpenOptions}, io::{Cursor, Read, Seek}, path::{Path, PathBuf}, sync::{Arc, Mutex}};
use uuid::Uuid;

pub trait ReadSeek: Read + Seek + Send {}
impl<T: Read + Seek + Send> ReadSeek for T {}

pub trait StorageBackend: Send + Sync {
    fn read(&self, key: &str) -> std::io::Result<Vec<u8>>;
    /// Opens a seekable reader. Directory backends stream directly from disk.
    fn open_reader(&self, key: &str) -> std::io::Result<Box<dyn ReadSeek>>;
    fn write_atomic(&self, key: &str, bytes: &[u8]) -> std::io::Result<()>;
    /// Atomically stores bytes read incrementally from `source`.
    fn write_atomic_from(&self, key: &str, source: &mut dyn Read) -> std::io::Result<u64>;
    fn remove(&self, key: &str) -> std::io::Result<()>;
    fn exists(&self, key: &str) -> std::io::Result<bool>;
    fn list(&self) -> std::io::Result<Vec<String>>;
    fn sync(&self) -> std::io::Result<()>;
}

/// Directory-backed object store. Keys are restricted to one safe filename.
#[derive(Debug, Clone)]
pub struct DirectoryBackend { root: PathBuf }
impl DirectoryBackend {
    pub fn open(root: impl AsRef<Path>) -> std::io::Result<Self> {
        fs::create_dir_all(root.as_ref())?;
        let root = fs::canonicalize(root)?;
        let meta = fs::symlink_metadata(&root)?;
        if meta.file_type().is_symlink() || !meta.is_dir() {
            return Err(std::io::Error::new(std::io::ErrorKind::InvalidInput, "backend root must be a real directory"));
        }
        Ok(Self { root })
    }
    pub fn root(&self) -> &Path { &self.root }
    fn path(&self, key: &str) -> std::io::Result<PathBuf> {
        validate_key(key)?;
        Ok(self.root.join(key))
    }
}
impl StorageBackend for DirectoryBackend {
    fn open_reader(&self, key: &str) -> std::io::Result<Box<dyn ReadSeek>> {
        let path = self.path(key)?;
        reject_link(&path)?;
        Ok(Box::new(File::open(path)?))
    }
    fn read(&self, key: &str) -> std::io::Result<Vec<u8>> {
        let path = self.path(key)?;
        reject_link(&path)?;
        let mut data = Vec::new();
        File::open(path)?.read_to_end(&mut data)?;
        Ok(data)
    }
    fn write_atomic(&self, key: &str, bytes: &[u8]) -> std::io::Result<()> {
        self.write_atomic_from(key, &mut Cursor::new(bytes))?;
        Ok(())
    }
    fn write_atomic_from(&self, key: &str, source: &mut dyn Read) -> std::io::Result<u64> {
        let target = self.path(key)?;
        reject_link_if_present(&target)?;
        let stage_name = format!(".{}.{}.stage", key, Uuid::new_v4());
        let stage = self.root.join(stage_name);
        let result = (|| {
            let mut file = OpenOptions::new().write(true).create_new(true).open(&stage)?;
            let copied = std::io::copy(source, &mut file)?;
            file.sync_all()?;
            fs::rename(&stage, &target)?;
            if let Ok(dir) = File::open(&self.root) { let _ = dir.sync_all(); }
            Ok(copied)
        })();
        if result.is_err() { let _ = fs::remove_file(&stage); }
        result
    }
    fn remove(&self, key: &str) -> std::io::Result<()> {
        let path = self.path(key)?;
        reject_link_if_present(&path)?;
        match fs::remove_file(path) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(e),
        }
    }
    fn exists(&self, key: &str) -> std::io::Result<bool> {
        let path = self.path(key)?;
        match fs::symlink_metadata(path) {
            Ok(m) if m.file_type().is_symlink() => Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "symlink object rejected")),
            Ok(m) => Ok(m.is_file()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
            Err(e) => Err(e),
        }
    }
    fn list(&self) -> std::io::Result<Vec<String>> {
        let mut keys = Vec::new();
        for item in fs::read_dir(&self.root)? {
            let item = item?;
            let name = item.file_name().to_string_lossy().into_owned();
            if name.starts_with('.') { continue; }
            let meta = fs::symlink_metadata(item.path())?;
            if meta.file_type().is_symlink() { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "symlink object rejected")); }
            if meta.is_file() { validate_key(&name)?; keys.push(name); }
        }
        keys.sort();
        Ok(keys)
    }
    fn sync(&self) -> std::io::Result<()> {
        let dir = File::open(&self.root)?;
        dir.sync_all()
    }
}

/// Volatile in-memory backend for tests and ephemeral sessions.
#[derive(Debug, Clone, Default)]
pub struct MemoryBackend { objects: Arc<Mutex<BTreeMap<String, Vec<u8>>>> }
impl MemoryBackend { pub fn new() -> Self { Self::default() } }
impl StorageBackend for MemoryBackend {
    fn open_reader(&self, key: &str) -> std::io::Result<Box<dyn ReadSeek>> {
        validate_key(key)?;
        let bytes = self.objects.lock().map_err(lock_error)?.get(key).cloned()
            .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, "object not found"))?;
        Ok(Box::new(Cursor::new(bytes)))
    }
    fn read(&self, key: &str) -> std::io::Result<Vec<u8>> {
        validate_key(key)?;
        self.objects.lock().map_err(lock_error)?.get(key).cloned()
            .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, "object not found"))
    }
    fn write_atomic(&self, key: &str, bytes: &[u8]) -> std::io::Result<()> {
        self.write_atomic_from(key, &mut Cursor::new(bytes))?;
        Ok(())
    }
    fn write_atomic_from(&self, key: &str, source: &mut dyn Read) -> std::io::Result<u64> {
        validate_key(key)?;
        let mut bytes = Vec::new();
        let count = source.read_to_end(&mut bytes)?;
        self.objects.lock().map_err(lock_error)?.insert(key.to_owned(), bytes);
        Ok(count as u64)
    }
    fn remove(&self, key: &str) -> std::io::Result<()> {
        validate_key(key)?;
        self.objects.lock().map_err(lock_error)?.remove(key);
        Ok(())
    }
    fn exists(&self, key: &str) -> std::io::Result<bool> {
        validate_key(key)?;
        Ok(self.objects.lock().map_err(lock_error)?.contains_key(key))
    }
    fn list(&self) -> std::io::Result<Vec<String>> {
        Ok(self.objects.lock().map_err(lock_error)?.keys().cloned().collect())
    }
    fn sync(&self) -> std::io::Result<()> { Ok(()) }
}

fn validate_key(key: &str) -> std::io::Result<()> {
    if key.is_empty() || key.len() > 128 || key.starts_with('.') || key == "." || key == ".."
        || !key.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_') {
        return Err(std::io::Error::new(std::io::ErrorKind::InvalidInput, "invalid object key"));
    }
    Ok(())
}
fn reject_link(path: &Path) -> std::io::Result<()> {
    let m = fs::symlink_metadata(path)?;
    if m.file_type().is_symlink() { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "symlink object rejected")); }
    Ok(())
}
fn reject_link_if_present(path: &Path) -> std::io::Result<()> {
    match fs::symlink_metadata(path) {
        Ok(m) if m.file_type().is_symlink() => Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "symlink object rejected")),
        Ok(_) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e),
    }
}
fn lock_error<T>(_: std::sync::PoisonError<T>) -> std::io::Error {
    std::io::Error::other("memory backend lock poisoned")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn memory_backend_round_trip_and_clone_share_state() {
        let a = MemoryBackend::new(); let b = a.clone();
        a.write_atomic("object-1", b"hello").unwrap();
        assert_eq!(b.read("object-1").unwrap(), b"hello");
        assert!(b.exists("object-1").unwrap());
        b.remove("object-1").unwrap();
        assert!(!a.exists("object-1").unwrap());
    }
    #[test]
    fn memory_backend_rejects_path_like_keys() {
        let backend = MemoryBackend::new();
        assert!(backend.write_atomic("../escape", b"x").is_err());
        assert!(backend.write_atomic("nested/name", b"x").is_err());
        assert!(backend.write_atomic(".hidden", b"x").is_err());
    }
    #[test]
    fn directory_backend_atomically_replaces_and_lists_objects() {
        let temp = tempfile::tempdir().unwrap();
        let backend = DirectoryBackend::open(temp.path()).unwrap();
        backend.write_atomic("abc-123", b"old").unwrap();
        backend.write_atomic("abc-123", b"new").unwrap();
        assert_eq!(backend.read("abc-123").unwrap(), b"new");
        assert_eq!(backend.list().unwrap(), vec!["abc-123"]);
        backend.remove("abc-123").unwrap();
        assert!(!backend.exists("abc-123").unwrap());
    }
    #[test]
    fn directory_backend_rejects_symlinked_objects() {
        #[cfg(unix)] {
            use std::os::unix::fs::symlink;
            let temp = tempfile::tempdir().unwrap();
            let outside = tempfile::NamedTempFile::new().unwrap();
            let backend = DirectoryBackend::open(temp.path()).unwrap();
            symlink(outside.path(), temp.path().join("link-1")).unwrap();
            assert!(backend.read("link-1").is_err());
        }
    }
}
