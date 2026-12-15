//! CogFS v0.8: a metadata-backed virtual filesystem for Cogdesk OS.
//!
//! The public namespace is virtual (`/home/user/file`). File contents are stored
//! as UUID-named objects beneath the app-private storage root; SQLite stores the
//! namespace, ownership, permissions, and timestamps. No host shell is invoked.
//!
//! Symlinks, hard links, ACLs and host-device mounts remain unsupported. Virtual
//! namespace mounts and mount policies are managed in SQLite. A lifetime-held
//! advisory lock enforces a single active writer mount per storage root.

mod backend;
mod error;
mod model;
mod mount;
mod path;

pub use backend::{DirectoryBackend, MemoryBackend, ReadSeek, StorageBackend};
pub use error::{CogFsError, Result};
pub use model::{Access, AclEntry, AclSubject, Credentials, EntryKind, FileMetadata, Permissions};
pub use mount::{MountInfo, MountOptions};

use rusqlite::{params, Connection, OptionalExtension};
use fs2::FileExt;
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Cursor, Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    sync::Arc,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use uuid::Uuid;

const ROOT_ID: &str = "00000000-0000-0000-0000-000000000000";

/// An opened CogFS instance. `root` must be an app-private directory.
pub struct CogFs {
    root: PathBuf,
    backend: Arc<dyn StorageBackend>,
    db: Connection,
    // Held for the lifetime of the mount; excludes other CogFS writer instances/processes.
    _writer_lock: File,
}

/// A permission-checked, seekable read handle over a CogFS file.
pub struct CogFileHandle {
    metadata: FileMetadata,
    reader: Box<dyn crate::backend::ReadSeek>,
}
impl CogFileHandle {
    pub fn metadata(&self) -> &FileMetadata { &self.metadata }
}
impl Read for CogFileHandle {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> { self.reader.read(buf) }
}
impl Seek for CogFileHandle {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> { self.reader.seek(pos) }
}

/// Counts bytes consumed while preserving normal `Read` semantics.
struct CountingReader<'a> { inner: &'a mut dyn Read, count: u64 }
impl Read for CountingReader<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = self.inner.read(buf)?;
        self.count += n as u64;
        Ok(n)
    }
}

impl CogFs {
    /// Opens or initializes CogFS in `app_private_root`.
    pub fn open(app_private_root: impl AsRef<Path>) -> Result<Self> {
        Self::open_with_lock(app_private_root.as_ref(), true, None)
    }

    /// Opens CogFS with a caller-supplied object backend. The metadata database
    /// and writer lock remain in `app_private_root`; the backend stores payloads.
    /// Cloned MemoryBackend handles can be shared across mounts in tests.
    pub fn open_with_backend(
        app_private_root: impl AsRef<Path>,
        backend: Arc<dyn StorageBackend>,
    ) -> Result<Self> {
        Self::open_with_lock(app_private_root.as_ref(), true, Some(backend))
    }

    /// Attempts to mount CogFS without waiting if another writer owns the store.
    /// Returns `CogFsError::LockBusy` when the exclusive storage lock is held.
    pub fn try_open(app_private_root: impl AsRef<Path>) -> Result<Self> {
        Self::open_with_lock(app_private_root.as_ref(), false, None)
    }

    fn open_with_lock(requested: &Path, wait_for_lock: bool, supplied_backend: Option<Arc<dyn StorageBackend>>) -> Result<Self> {
        fs::create_dir_all(requested)?;
        let root = fs::canonicalize(requested)?;
        let state = root.join(".cogfs");
        reject_symlink_if_present(&state)?;
        fs::create_dir_all(&state)?;
        let lock_path = state.join("writer.lock");
        reject_symlink_if_present(&lock_path)?;
        let writer_lock = OpenOptions::new().read(true).write(true).create(true).truncate(false).open(&lock_path)?;
        let lock_result = if wait_for_lock { writer_lock.lock_exclusive() } else { writer_lock.try_lock_exclusive() };
        if let Err(error) = lock_result {
            if error.kind() == std::io::ErrorKind::WouldBlock { return Err(CogFsError::LockBusy); }
            return Err(error.into());
        }
        let objects = state.join("objects");
        reject_symlink_if_present(&objects)?;
        fs::create_dir_all(&objects)?;
        let backend: Arc<dyn StorageBackend> = match supplied_backend {
            Some(value) => value,
            None => Arc::new(DirectoryBackend::open(&objects)?),
        };
        let db_path = state.join("metadata.sqlite3");
        reject_symlink_if_present(&db_path)?;
        let db = Connection::open(&db_path)?;
        db.busy_timeout(Duration::from_secs(5))?;
        db.pragma_update(None, "foreign_keys", "ON")?;
        db.pragma_update(None, "journal_mode", "WAL")?;
        db.pragma_update(None, "synchronous", "FULL")?;
        db.execute_batch(
            "CREATE TABLE IF NOT EXISTS entries (
                id TEXT PRIMARY KEY NOT NULL,
                parent_id TEXT REFERENCES entries(id) ON DELETE CASCADE,
                name TEXT NOT NULL,
                kind INTEGER NOT NULL CHECK(kind IN (0,1)),
                owner TEXT NOT NULL,
                group_name TEXT NOT NULL,
                mode INTEGER NOT NULL,
                size INTEGER NOT NULL DEFAULT 0,
                created_ms INTEGER NOT NULL,
                modified_ms INTEGER NOT NULL,
                UNIQUE(parent_id, name)
            );
            CREATE INDEX IF NOT EXISTS entries_parent_idx ON entries(parent_id);
            CREATE TABLE IF NOT EXISTS cogfs_meta (
                key TEXT PRIMARY KEY NOT NULL,
                value TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS mounts (
                name TEXT PRIMARY KEY NOT NULL,
                root_id TEXT NOT NULL UNIQUE REFERENCES entries(id) ON DELETE RESTRICT,
                read_only INTEGER NOT NULL DEFAULT 0 CHECK(read_only IN (0,1)),
                quota_bytes INTEGER CHECK(quota_bytes IS NULL OR quota_bytes >= 0)
            );
            CREATE TABLE IF NOT EXISTS users (
                name TEXT PRIMARY KEY NOT NULL,
                created_ms INTEGER NOT NULL
            );
            CREATE TABLE IF NOT EXISTS groups (
                name TEXT PRIMARY KEY NOT NULL,
                created_ms INTEGER NOT NULL
            );
            CREATE TABLE IF NOT EXISTS group_members (
                user_name TEXT NOT NULL REFERENCES users(name) ON DELETE CASCADE,
                group_name TEXT NOT NULL REFERENCES groups(name) ON DELETE CASCADE,
                PRIMARY KEY(user_name, group_name)
            );
            CREATE INDEX IF NOT EXISTS group_members_group_idx ON group_members(group_name);
            CREATE TABLE IF NOT EXISTS acl_entries (
                entry_id TEXT NOT NULL REFERENCES entries(id) ON DELETE CASCADE,
                subject_type INTEGER NOT NULL CHECK(subject_type IN (0,1)),
                subject_name TEXT NOT NULL,
                mode INTEGER NOT NULL CHECK(mode >= 0 AND mode <= 7),
                PRIMARY KEY(entry_id, subject_type, subject_name)
            );
            CREATE TABLE IF NOT EXISTS operation_journal (
                id TEXT PRIMARY KEY NOT NULL,
                kind TEXT NOT NULL,
                target_id TEXT NOT NULL,
                temp_name TEXT,
                backup_name TEXT,
                target_existed INTEGER NOT NULL DEFAULT 0,
                created_ms INTEGER NOT NULL
            );"
        )?;
        let now = now_ms();
        db.execute(
            "INSERT OR IGNORE INTO entries
             (id,parent_id,name,kind,owner,group_name,mode,size,created_ms,modified_ms)
             VALUES (?1,NULL,'',1,'system','system',493,0,?2,?2)",
            params![ROOT_ID, now],
        )?;
        db.execute(
            "INSERT INTO cogfs_meta(key,value) VALUES('schema_version','6') ON CONFLICT(key) DO UPDATE SET value='6'", [],
        )?;
        db.execute("INSERT OR IGNORE INTO users(name,created_ms) VALUES('root',?1)", [now])?;
        db.execute("INSERT OR IGNORE INTO groups(name,created_ms) VALUES('system',?1)", [now])?;
        db.execute("INSERT OR IGNORE INTO group_members(user_name,group_name) VALUES('root','system')", [])?;
        let mut instance = Self { root, backend, db, _writer_lock: writer_lock };
        instance.recover()?;
        instance.cleanup_orphan_objects()?;
        Ok(instance)
    }

    /// Registers a virtual mount at an existing directory. This does not call
    /// the Android/Linux mount syscall and never mounts host devices.
    pub fn mount(&mut self, path: &str, name: &str, options: MountOptions, creds: &Credentials) -> Result<MountInfo> {
        if !creds.is_admin { return Err(CogFsError::PermissionDenied); }
        if name.is_empty() || name.len() > 64 || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-') {
            return Err(CogFsError::InvalidPath);
        }
        let root = self.resolve_dir(path, creds)?;
        if root.id == ROOT_ID { return Err(CogFsError::InvalidPath); }
        let quota = options.quota_bytes.map(|v| i64::try_from(v).map_err(|_| CogFsError::InvalidPath)).transpose()?;
        let used = self.subtree_size(&root.id)?;
        if options.quota_bytes.is_some_and(|limit| used > limit) { return Err(CogFsError::QuotaExceeded); }
        self.db.execute(
            "INSERT INTO mounts(name,root_id,read_only,quota_bytes) VALUES(?1,?2,?3,?4)",
            params![name, root.id, options.read_only as i64, quota],
        ).map_err(|e| match e {
            rusqlite::Error::SqliteFailure(code, _) if code.code == rusqlite::ErrorCode::ConstraintViolation => CogFsError::AlreadyExists,
            other => CogFsError::Sql(other),
        })?;
        self.mount_info_by_name(name)
    }

    /// Removes a virtual mount policy. Files and directories remain in CogFS.
    pub fn unmount(&mut self, path: &str, creds: &Credentials) -> Result<()> {
        if !creds.is_admin { return Err(CogFsError::PermissionDenied); }
        let root = self.resolve_dir(path, creds)?;
        let changed = self.db.execute("DELETE FROM mounts WHERE root_id=?1", [&root.id])?;
        if changed == 0 { return Err(CogFsError::NotMounted); }
        Ok(())
    }

    /// Returns all registered virtual mounts, including live quota usage.
    pub fn list_mounts(&self) -> Result<Vec<MountInfo>> {
        let mut stmt = self.db.prepare("SELECT name,root_id,read_only,quota_bytes FROM mounts ORDER BY name")?;
        let rows = stmt.query_map([], |r| Ok((r.get::<_,String>(0)?, r.get::<_,String>(1)?, r.get::<_,i64>(2)? != 0, r.get::<_,Option<i64>>(3)?)))?;
        let mut raw = Vec::new();
        for row in rows { raw.push(row?); }
        drop(stmt);
        raw.into_iter().map(|(name, root_id, read_only, quota)| {
            let mount_point = self.path_for_id(&root_id)?;
            let used_bytes = self.subtree_size(&root_id)?;
            Ok(MountInfo { name, mount_point, root_id, read_only, quota_bytes: quota.map(|v| v.max(0) as u64), used_bytes })
        }).collect()
    }

    /// Reports the nearest mount's quota and current payload usage for a path.
    pub fn mount_for_path(&self, path: &str, creds: &Credentials) -> Result<Option<MountInfo>> {
        let entry = self.resolve(path, creds)?;
        match self.nearest_mount(&entry.id)? {
            Some((name, root_id, read_only, quota)) => Ok(Some(MountInfo {
                name, mount_point: self.path_for_id(&root_id)?, used_bytes: self.subtree_size(&root_id)?,
                root_id, read_only, quota_bytes: quota,
            })),
            None => Ok(None),
        }
    }

    /// Creates a directory and any missing parent directories.
    pub fn create_dir_all(&mut self, path: &str, creds: &Credentials, mode: Permissions) -> Result<()> {
        let parts = path::components(path)?;
        let mut parent = ROOT_ID.to_owned();
        for name in parts {
            if let Some(existing) = self.child(&parent, &name)? {
                if existing.kind != EntryKind::Directory { return Err(CogFsError::NotDirectory); }
                self.require(&existing, creds, Access::Execute)?;
                parent = existing.id;
                continue;
            }
            let parent_meta = self.by_id(&parent)?;
            self.ensure_writable_mount(&parent_meta.id)?;
            self.require(&parent_meta, creds, Access::Write)?;
            self.require(&parent_meta, creds, Access::Execute)?;
            let id = Uuid::new_v4().to_string();
            let now = now_ms();
            self.db.execute(
                "INSERT INTO entries(id,parent_id,name,kind,owner,group_name,mode,size,created_ms,modified_ms)
                 VALUES(?1,?2,?3,1,?4,?5,?6,0,?7,?7)",
                params![id, parent, name, creds.uid, creds.gid, mode.bits(), now],
            )?;
            parent = id;
        }
        Ok(())
    }

    /// Writes a file. Existing files retain their owner and mode.
    pub fn write_file(&mut self, path: &str, data: &[u8], creds: &Credentials, create_mode: Permissions) -> Result<()> {
        let (parent_path, name) = path::split_parent(path)?;
        let parent = self.resolve_dir(&parent_path, creds)?;
        if let Some(meta) = self.child(&parent.id, &name)? {
            if meta.kind != EntryKind::File { return Err(CogFsError::IsDirectory); }
            self.ensure_writable_mount(&meta.id)?;
            self.ensure_quota(&parent.id, Some(&meta.id), data.len() as u64)?;
            self.require(&meta, creds, Access::Write)?;
            self.journaled_object_write(&meta.id, data, true)?;
            self.db.execute("UPDATE entries SET size=?1, modified_ms=?2 WHERE id=?3",
                params![data.len() as i64, now_ms(), meta.id])?;
        } else {
            self.ensure_writable_mount(&parent.id)?;
            self.ensure_quota(&parent.id, None, data.len() as u64)?;
            self.require(&parent, creds, Access::Write)?;
            self.require(&parent, creds, Access::Execute)?;
            let id = Uuid::new_v4().to_string();
            self.journaled_object_write(&id, data, false)?;
            let now = now_ms();
            if let Err(e) = self.db.execute(
                "INSERT INTO entries(id,parent_id,name,kind,owner,group_name,mode,size,created_ms,modified_ms)
                 VALUES(?1,?2,?3,0,?4,?5,?6,?7,?8,?8)",
                params![id, parent.id, name, creds.uid, creds.gid, create_mode.bits(), data.len() as i64, now],
            ) {
                let _ = self.backend.remove(&id);
                return Err(e.into());
            }
        }
        Ok(())
    }

    pub fn read_file(&self, path: &str, creds: &Credentials) -> Result<Vec<u8>> {
        let meta = self.resolve(path, creds)?;
        if meta.kind != EntryKind::File { return Err(CogFsError::IsDirectory); }
        self.require(&meta, creds, Access::Read)?;
        Ok(self.backend.read(&meta.id)?)
    }

    /// Opens a seekable, permission-checked read handle without loading a disk-backed
    /// file into memory. The handle remains bound to the object's stable ID.
    pub fn open_file(&self, path: &str, creds: &Credentials) -> Result<CogFileHandle> {
        let meta = self.resolve(path, creds)?;
        if meta.kind != EntryKind::File { return Err(CogFsError::IsDirectory); }
        self.require(&meta, creds, Access::Read)?;
        let reader = self.backend.open_reader(&meta.id)?;
        Ok(CogFileHandle { metadata: meta, reader })
    }

    /// Copies file contents to any writer incrementally (bounded by the writer's
    /// buffering), rather than returning a whole-file byte vector.
    pub fn read_file_to<W: Write>(&self, path: &str, creds: &Credentials, output: &mut W) -> Result<u64> {
        let mut handle = self.open_file(path, creds)?;
        Ok(io::copy(&mut handle, output)?)
    }

    /// Creates or replaces a file from a reader. The directory backend streams to
    /// a staging file and atomically renames it into place. Input is consumed once.
    pub fn write_file_from<R: Read>(&mut self, path: &str, input: &mut R, creds: &Credentials, create_mode: Permissions) -> Result<u64> {
        let (parent_path, name) = path::split_parent(path)?;
        let parent = self.resolve_dir(&parent_path, creds)?;
        if let Some(meta) = self.child(&parent.id, &name)? {
            if meta.kind != EntryKind::File { return Err(CogFsError::IsDirectory); }
            self.ensure_writable_mount(&meta.id)?;
            self.require(&meta, creds, Access::Write)?;
            // Stream to a temporary spool first so the quota can be checked before commit.
            let mut spool = tempfile::tempfile_in(self.root.join(".cogfs"))?;
            let size = io::copy(input, &mut spool)?;
            spool.seek(SeekFrom::Start(0))?;
            self.ensure_quota(&parent.id, Some(&meta.id), size)?;
            let committed = self.journaled_object_write_from(&meta.id, &mut spool, true)?;
            self.db.execute("UPDATE entries SET size=?1, modified_ms=?2 WHERE id=?3", params![committed as i64, now_ms(), meta.id])?;
            Ok(committed)
        } else {
            self.ensure_writable_mount(&parent.id)?;
            self.require(&parent, creds, Access::Write)?;
            self.require(&parent, creds, Access::Execute)?;
            let mut spool = tempfile::tempfile_in(self.root.join(".cogfs"))?;
            let size = io::copy(input, &mut spool)?;
            self.ensure_quota(&parent.id, None, size)?;
            spool.seek(SeekFrom::Start(0))?;
            let id = Uuid::new_v4().to_string();
            let size = self.journaled_object_write_from(&id, &mut spool, false)?;
            let now = now_ms();
            if let Err(e) = self.db.execute(
                "INSERT INTO entries(id,parent_id,name,kind,owner,group_name,mode,size,created_ms,modified_ms)
                 VALUES(?1,?2,?3,0,?4,?5,?6,?7,?8,?8)",
                params![id, parent.id, name, creds.uid, creds.gid, create_mode.bits(), size as i64, now],
            ) {
                let _ = self.backend.remove(&id);
                return Err(e.into());
            }
            Ok(size)
        }
    }

    pub fn list_dir(&self, path: &str, creds: &Credentials) -> Result<Vec<FileMetadata>> {
        let dir = self.resolve_dir(path, creds)?;
        self.require(&dir, creds, Access::Read)?;
        self.require(&dir, creds, Access::Execute)?;
        let mut stmt = self.db.prepare(
            "SELECT id,parent_id,name,kind,owner,group_name,mode,size,created_ms,modified_ms
             FROM entries WHERE parent_id=?1 ORDER BY name")?;
        let rows = stmt.query_map([dir.id], row_to_metadata)?;
        let mut out = Vec::new();
        for row in rows { out.push(row?); }
        Ok(out)
    }

    pub fn stat(&self, path: &str, creds: &Credentials) -> Result<FileMetadata> {
        self.resolve(path, creds)
    }

    pub fn remove_file(&mut self, path: &str, creds: &Credentials) -> Result<()> {
        let meta = self.resolve(path, creds)?;
        if meta.kind == EntryKind::Directory { return Err(CogFsError::IsDirectory); }
        let parent = self.by_id(meta.parent_id.as_deref().ok_or(CogFsError::InvalidPath)?)?;
        self.ensure_writable_mount(&meta.id)?;
        self.require(&parent, creds, Access::Write)?;
        self.require(&parent, creds, Access::Execute)?;
        if !creds.is_admin && creds.uid != meta.owner { return Err(CogFsError::PermissionDenied); }
        self.db.execute("DELETE FROM entries WHERE id=?1", [&meta.id])?;
        self.backend.remove(&meta.id)?;
        self.backend.sync()?;
        Ok(())
    }

    /// Creates a CogFS identity. Names are metadata identifiers, not Android accounts.
    pub fn create_user(&mut self, name: &str, creds: &Credentials) -> Result<()> {
        if !creds.is_admin { return Err(CogFsError::PermissionDenied); }
        validate_identity_name(name)?;
        self.db.execute("INSERT INTO users(name,created_ms) VALUES(?1,?2)", params![name, now_ms()])?;
        Ok(())
    }

    /// Creates a CogFS group.
    pub fn create_group(&mut self, name: &str, creds: &Credentials) -> Result<()> {
        if !creds.is_admin { return Err(CogFsError::PermissionDenied); }
        validate_identity_name(name)?;
        self.db.execute("INSERT INTO groups(name,created_ms) VALUES(?1,?2)", params![name, now_ms()])?;
        Ok(())
    }

    /// Adds an existing CogFS user to an existing group.
    pub fn add_user_to_group(&mut self, user: &str, group: &str, creds: &Credentials) -> Result<()> {
        if !creds.is_admin { return Err(CogFsError::PermissionDenied); }
        self.db.execute("INSERT INTO group_members(user_name,group_name) VALUES(?1,?2)", params![user, group])?;
        Ok(())
    }

    pub fn remove_user_from_group(&mut self, user: &str, group: &str, creds: &Credentials) -> Result<()> {
        if !creds.is_admin { return Err(CogFsError::PermissionDenied); }
        let changed = self.db.execute("DELETE FROM group_members WHERE user_name=?1 AND group_name=?2", params![user, group])?;
        if changed == 0 { return Err(CogFsError::NotFound); }
        Ok(())
    }

    pub fn list_user_groups(&self, user: &str, creds: &Credentials) -> Result<Vec<String>> {
        if !creds.is_admin && creds.uid != user { return Err(CogFsError::PermissionDenied); }
        let mut stmt = self.db.prepare("SELECT group_name FROM group_members WHERE user_name=?1 ORDER BY group_name")?;
        let rows = stmt.query_map([user], |r| r.get::<_,String>(0))?;
        let mut out = Vec::new(); for row in rows { out.push(row?); }
        Ok(out)
    }

    /// Adds or replaces a named-user or named-group ACL entry.
    pub fn set_acl(&mut self, path: &str, subject: AclSubject, permissions: Permissions, creds: &Credentials) -> Result<()> {
        let meta = self.resolve(path, creds)?;
        self.ensure_writable_mount(&meta.id)?;
        if !creds.is_admin && creds.uid != meta.owner { return Err(CogFsError::PermissionDenied); }
        let (kind, name) = match subject {
            AclSubject::User(name) => {
                let exists: bool = self.db.query_row("SELECT EXISTS(SELECT 1 FROM users WHERE name=?1)", [&name], |r| r.get::<_,i64>(0))? != 0;
                if !exists { return Err(CogFsError::IdentityNotFound); }
                (0i64, name)
            },
            AclSubject::Group(name) => {
                let exists: bool = self.db.query_row("SELECT EXISTS(SELECT 1 FROM groups WHERE name=?1)", [&name], |r| r.get::<_,i64>(0))? != 0;
                if !exists { return Err(CogFsError::IdentityNotFound); }
                (1i64, name)
            }
        };
        self.db.execute("INSERT INTO acl_entries(entry_id,subject_type,subject_name,mode) VALUES(?1,?2,?3,?4) ON CONFLICT(entry_id,subject_type,subject_name) DO UPDATE SET mode=excluded.mode", params![meta.id, kind, name, permissions.bits() as i64])?;
        Ok(())
    }

    /// Removes a named ACL entry.
    pub fn remove_acl(&mut self, path: &str, subject: AclSubject, creds: &Credentials) -> Result<()> {
        let meta = self.resolve(path, creds)?;
        self.ensure_writable_mount(&meta.id)?;
        if !creds.is_admin && creds.uid != meta.owner { return Err(CogFsError::PermissionDenied); }
        let (kind, name) = match subject { AclSubject::User(n) => (0i64,n), AclSubject::Group(n) => (1i64,n) };
        let changed = self.db.execute("DELETE FROM acl_entries WHERE entry_id=?1 AND subject_type=?2 AND subject_name=?3", params![meta.id,kind,name])?;
        if changed == 0 { return Err(CogFsError::NotFound); }
        Ok(())
    }

    /// Returns ACL entries for an entry. Only its owner or an administrator may inspect them.
    pub fn get_acl(&self, path: &str, creds: &Credentials) -> Result<Vec<AclEntry>> {
        let meta = self.resolve(path, creds)?;
        if !creds.is_admin && creds.uid != meta.owner { return Err(CogFsError::PermissionDenied); }
        let mut stmt = self.db.prepare("SELECT subject_type,subject_name,mode FROM acl_entries WHERE entry_id=?1 ORDER BY subject_type,subject_name")?;
        let rows = stmt.query_map([meta.id], |r| {
            let kind: i64 = r.get(0)?; let name: String = r.get(1)?; let mode: i64 = r.get(2)?;
            Ok(AclEntry { subject: if kind == 0 { AclSubject::User(name) } else { AclSubject::Group(name) }, permissions: Permissions::from_bits(mode as u16) })
        })?;
        let mut out = Vec::new(); for row in rows { out.push(row?); }
        Ok(out)
    }

    /// Removes every extended ACL entry, returning access evaluation to rwx mode bits.
    pub fn clear_acl(&mut self, path: &str, creds: &Credentials) -> Result<()> {
        let meta = self.resolve(path, creds)?;
        self.ensure_writable_mount(&meta.id)?;
        if !creds.is_admin && creds.uid != meta.owner { return Err(CogFsError::PermissionDenied); }
        self.db.execute("DELETE FROM acl_entries WHERE entry_id=?1", [&meta.id])?;
        Ok(())
    }

    /// Changes permission bits. Only the entry owner or an administrator may do this.
    pub fn chmod(&mut self, path: &str, mode: Permissions, creds: &Credentials) -> Result<()> {
        let meta = self.resolve(path, creds)?;
        self.ensure_writable_mount(&meta.id)?;
        if !creds.is_admin && creds.uid != meta.owner { return Err(CogFsError::PermissionDenied); }
        self.db.execute("UPDATE entries SET mode=?1, modified_ms=?2 WHERE id=?3",
            params![mode.bits(), now_ms(), meta.id])?;
        Ok(())
    }

    /// Changes ownership. Restricted to CogFS administrators.
    pub fn chown(&mut self, path: &str, owner: &str, group: &str, creds: &Credentials) -> Result<()> {
        if !creds.is_admin { return Err(CogFsError::PermissionDenied); }
        let meta = self.resolve(path, creds)?;
        self.ensure_writable_mount(&meta.id)?;
        self.db.execute("UPDATE entries SET owner=?1, group_name=?2, modified_ms=?3 WHERE id=?4",
            params![owner, group, now_ms(), meta.id])?;
        Ok(())
    }

    /// Renames an entry without changing its stable object identity.
    pub fn rename(&mut self, source: &str, destination: &str, creds: &Credentials) -> Result<()> {
        let entry = self.resolve(source, creds)?;
        self.ensure_writable_mount(&entry.id)?;
        if self.is_mount_root(&entry.id)? || self.has_nested_mount(&entry.id)? { return Err(CogFsError::MountBoundary); }
        let source_parent = self.by_id(entry.parent_id.as_deref().ok_or(CogFsError::InvalidPath)?)?;
        self.require(&source_parent, creds, Access::Write)?;
        self.require(&source_parent, creds, Access::Execute)?;
        let (parent_path, new_name) = path::split_parent(destination)?;
        let parent = self.resolve_dir(&parent_path, creds)?;
        self.ensure_writable_mount(&parent.id)?;
        if self.mount_root_id(&entry.id)? != self.mount_root_id(&parent.id)? { return Err(CogFsError::MountBoundary); }
        self.require(&parent, creds, Access::Write)?;
        self.require(&parent, creds, Access::Execute)?;
        if !creds.is_admin && creds.uid != entry.owner { return Err(CogFsError::PermissionDenied); }
        if self.child(&parent.id, &new_name)?.is_some() { return Err(CogFsError::AlreadyExists); }
        if entry.kind == EntryKind::Directory && self.is_descendant(&parent.id, &entry.id)? {
            return Err(CogFsError::InvalidPath);
        }
        let txid = Uuid::new_v4().to_string();
        self.db.execute("INSERT INTO operation_journal(id,kind,target_id,created_ms) VALUES(?1,'rename',?2,?3)",
            params![txid, entry.id, now_ms()])?;
        let tx = self.db.transaction()?;
        tx.execute("UPDATE entries SET parent_id=?1,name=?2,modified_ms=?3 WHERE id=?4",
            params![parent.id, new_name, now_ms(), entry.id])?;
        tx.execute("DELETE FROM operation_journal WHERE id=?1", [&txid])?;
        tx.commit()?;
        Ok(())
    }

    /// Removes an empty directory. Use `remove_dir_all` for a recursive removal.
    pub fn remove_dir(&mut self, path: &str, creds: &Credentials) -> Result<()> {
        let dir = self.resolve_dir(path, creds)?;
        if dir.id == ROOT_ID { return Err(CogFsError::InvalidPath); }
        let children = self.child_count(&dir.id)?;
        if children != 0 { return Err(CogFsError::DirectoryNotEmpty); }
        self.remove_entry_tree(&dir, creds)
    }

    /// Recursively removes a directory and its descendants.
    pub fn remove_dir_all(&mut self, path: &str, creds: &Credentials) -> Result<()> {
        let dir = self.resolve_dir(path, creds)?;
        if dir.id == ROOT_ID { return Err(CogFsError::InvalidPath); }
        self.require(&dir, creds, Access::Write)?;
        self.require(&dir, creds, Access::Execute)?;
        if !creds.is_admin && creds.uid != dir.owner { return Err(CogFsError::PermissionDenied); }
        self.remove_entry_tree(&dir, creds)
    }

    /// Replays or rolls back any unfinished operation journal records.
    pub fn recover(&mut self) -> Result<usize> {
        let mut stmt = self.db.prepare("SELECT id,kind,target_id,temp_name,backup_name,target_existed FROM operation_journal ORDER BY created_ms")?;
        let rows = stmt.query_map([], |r| Ok((r.get::<_,String>(0)?, r.get::<_,String>(1)?, r.get::<_,String>(2)?, r.get::<_,Option<String>>(3)?, r.get::<_,Option<String>>(4)?, r.get::<_,i64>(5)?)))?;
        let mut records = Vec::new();
        for row in rows { records.push(row?); }
        drop(stmt);
        for (id, kind, target, _temp, backup, existed) in &records {
            if kind == "write" {
                if let Some(backup_key) = backup {
                    if self.backend.exists(backup_key)? {
                        let mut previous = self.backend.open_reader(backup_key)?;
                        self.backend.write_atomic_from(target, &mut previous)?;
                        self.backend.remove(backup_key)?;
                    } else if *existed == 0 && self.backend.exists(target)? {
                        self.backend.remove(target)?;
                    }
                } else if *existed == 0 && self.backend.exists(target)? {
                    self.backend.remove(target)?;
                }
            }
            self.db.execute("DELETE FROM operation_journal WHERE id=?1", [id])?;
        }
        self.backend.sync()?;
        self.cleanup_orphan_objects()?;
        Ok(records.len())
    }

    /// Checks database/object-store consistency without modifying data.
    pub fn check_integrity(&self) -> Result<IntegrityReport> {
        let mut report = IntegrityReport::default();
        let mut stmt = self.db.prepare("SELECT id,kind FROM entries WHERE id != ?1")?;
        let rows = stmt.query_map([ROOT_ID], |r| Ok((r.get::<_,String>(0)?,r.get::<_,i64>(1)?)))?;
        let mut referenced = std::collections::HashSet::new();
        for row in rows {
            let (id, kind) = row?;
            if kind == 0 {
                referenced.insert(id.clone());
                if !self.backend.exists(&id)? { report.missing_objects.push(id); }
            }
        }
        for name in self.backend.list()? {
            if !referenced.contains(&name) { report.orphan_objects.push(name); }
        }
        let fk: i64 = self.db.query_row("SELECT COUNT(*) FROM pragma_foreign_key_check", [], |r| r.get(0))?;
        report.foreign_key_violations = fk as usize;
        Ok(report)
    }

    fn journaled_object_write(&mut self, id: &str, data: &[u8], existed: bool) -> Result<()> {
        let mut input = Cursor::new(data);
        let size = self.journaled_object_write_from(id, &mut input, existed)?;
        if existed {
            self.db.execute("UPDATE entries SET size=?1,modified_ms=?2 WHERE id=?3", params![size as i64,now_ms(),id])?;
        }
        Ok(())
    }

    fn journaled_object_write_from(&mut self, id: &str, input: &mut dyn Read, existed: bool) -> Result<u64> {
        let txid = Uuid::new_v4().to_string();
        let backup_key = format!("backup_{}", txid.replace('-', ""));
        self.db.execute("INSERT INTO operation_journal(id,kind,target_id,temp_name,backup_name,target_existed,created_ms) VALUES(?1,'write',?2,NULL,?3,?4,?5)",
            params![txid,id,backup_key,if existed {1} else {0},now_ms()])?;
        let mut counter = CountingReader { inner: input, count: 0 };
        let staged = (|| -> Result<()> {
            if existed {
                let mut previous = self.backend.open_reader(id)?;
                self.backend.write_atomic_from(&backup_key, &mut previous)?;
            }
            self.backend.write_atomic_from(id, &mut counter)?;
            self.backend.sync()?;
            Ok(())
        })();
        if let Err(e) = staged {
            let _ = self.recover();
            return Err(e);
        }
        let size = counter.count;
        let tx = self.db.transaction()?;
        if existed {
            tx.execute("UPDATE entries SET size=?1,modified_ms=?2 WHERE id=?3", params![size as i64,now_ms(),id])?;
        }
        tx.execute("DELETE FROM operation_journal WHERE id=?1", [&txid])?;
        tx.commit()?;
        self.backend.remove(&backup_key)?;
        self.backend.sync()?;
        Ok(size)
    }

    fn remove_entry_tree(&mut self, entry: &FileMetadata, creds: &Credentials) -> Result<()> {
        self.ensure_writable_mount(&entry.id)?;
        if self.is_mount_root(&entry.id)? || self.has_nested_mount(&entry.id)? { return Err(CogFsError::MountBoundary); }
        let parent = self.by_id(entry.parent_id.as_deref().ok_or(CogFsError::InvalidPath)?)?;
        self.require(&parent, creds, Access::Write)?;
        self.require(&parent, creds, Access::Execute)?;
        if !creds.is_admin && creds.uid != entry.owner { return Err(CogFsError::PermissionDenied); }
        let txid = Uuid::new_v4().to_string();
        self.db.execute("INSERT INTO operation_journal(id,kind,target_id,created_ms) VALUES(?1,'delete',?2,?3)", params![txid,entry.id,now_ms()])?;
        let tx = self.db.transaction()?;
        tx.execute("DELETE FROM entries WHERE id=?1", [&entry.id])?;
        tx.execute("DELETE FROM operation_journal WHERE id=?1", [&txid])?;
        tx.commit()?;
        self.cleanup_orphan_objects()?;
        Ok(())
    }

    fn mount_info_by_name(&self, name: &str) -> Result<MountInfo> {
        let (root_id, read_only, quota): (String, bool, Option<i64>) = self.db.query_row(
            "SELECT root_id,read_only,quota_bytes FROM mounts WHERE name=?1", [name],
            |r| Ok((r.get(0)?, r.get::<_,i64>(1)? != 0, r.get(2)?)))?;
        Ok(MountInfo { name: name.to_owned(), mount_point: self.path_for_id(&root_id)?, used_bytes: self.subtree_size(&root_id)?, root_id, read_only, quota_bytes: quota.map(|v| v.max(0) as u64) })
    }

    fn nearest_mount(&self, id: &str) -> Result<Option<(String,String,bool,Option<u64>)>> {
        let mut current = id.to_owned();
        loop {
            let found = self.db.query_row(
                "SELECT name,root_id,read_only,quota_bytes FROM mounts WHERE root_id=?1", [&current],
                |r| Ok((r.get::<_,String>(0)?, r.get::<_,String>(1)?, r.get::<_,i64>(2)? != 0, r.get::<_,Option<i64>>(3)?)))
                .optional()?;
            if let Some((n, r, ro, q)) = found { return Ok(Some((n,r,ro,q.map(|v| v.max(0) as u64)))); }
            let parent: Option<String> = self.db.query_row("SELECT parent_id FROM entries WHERE id=?1", [&current], |r| r.get(0)).optional()?.flatten();
            match parent { Some(p) => current = p, None => return Ok(None) }
        }
    }

    fn mount_root_id(&self, id: &str) -> Result<Option<String>> {
        Ok(self.nearest_mount(id)?.map(|(_, root, _, _)| root))
    }

    fn ensure_writable_mount(&self, id: &str) -> Result<()> {
        if self.nearest_mount(id)?.is_some_and(|(_,_,read_only,_)| read_only) { return Err(CogFsError::ReadOnlyMount); }
        Ok(())
    }

    fn ensure_quota(&self, parent_id: &str, replacing_id: Option<&str>, new_size: u64) -> Result<()> {
        // Enforce every ancestor quota, not only the nearest nested mount's quota.
        let mut current = parent_id.to_owned();
        loop {
            let quota: Option<Option<i64>> = self.db.query_row(
                "SELECT quota_bytes FROM mounts WHERE root_id=?1", [&current], |r| r.get(0)
            ).optional()?;
            if let Some(Some(limit)) = quota {
                let mut used = self.subtree_size(&current)?;
                if let Some(id) = replacing_id { used = used.saturating_sub(self.by_id(id)?.size); }
                if used.saturating_add(new_size) > limit.max(0) as u64 { return Err(CogFsError::QuotaExceeded); }
            }
            let parent: Option<String> = self.db.query_row("SELECT parent_id FROM entries WHERE id=?1", [&current], |r| r.get(0)).optional()?.flatten();
            match parent { Some(p) => current = p, None => break }
        }
        Ok(())
    }

    fn subtree_size(&self, root_id: &str) -> Result<u64> {
        let total: i64 = self.db.query_row(
            "WITH RECURSIVE tree(id) AS (SELECT ?1 UNION ALL SELECT e.id FROM entries e JOIN tree t ON e.parent_id=t.id) SELECT COALESCE(SUM(e.size),0) FROM entries e JOIN tree t ON e.id=t.id WHERE e.kind=0",
            [root_id], |r| r.get(0))?;
        Ok(total.max(0) as u64)
    }

    fn is_mount_root(&self, id: &str) -> Result<bool> {
        Ok(self.db.query_row("SELECT EXISTS(SELECT 1 FROM mounts WHERE root_id=?1)", [id], |r| r.get::<_,i64>(0))? != 0)
    }

    fn has_nested_mount(&self, id: &str) -> Result<bool> {
        Ok(self.db.query_row(
            "WITH RECURSIVE tree(id) AS (SELECT ?1 UNION ALL SELECT e.id FROM entries e JOIN tree t ON e.parent_id=t.id) SELECT EXISTS(SELECT 1 FROM mounts m JOIN tree t ON m.root_id=t.id WHERE m.root_id<>?1)",
            [id], |r| r.get::<_,i64>(0))? != 0)
    }

    fn path_for_id(&self, id: &str) -> Result<String> {
        let mut names = Vec::new();
        let mut current = id.to_owned();
        while current != ROOT_ID {
            let (name, parent): (String, Option<String>) = self.db.query_row("SELECT name,parent_id FROM entries WHERE id=?1", [&current], |r| Ok((r.get(0)?,r.get(1)?)))?;
            names.push(name);
            current = parent.ok_or(CogFsError::InvalidPath)?;
        }
        names.reverse();
        Ok(format!("/{}", names.join("/")))
    }

    fn child_count(&self, id: &str) -> Result<usize> {
        Ok(self.db.query_row("SELECT COUNT(*) FROM entries WHERE parent_id=?1", [id], |r| r.get::<_,i64>(0))? as usize)
    }
    fn is_descendant(&self, possible_child: &str, ancestor: &str) -> Result<bool> {
        let mut current = possible_child.to_owned();
        loop {
            if current == ancestor { return Ok(true); }
            let parent: Option<String> = self.db.query_row("SELECT parent_id FROM entries WHERE id=?1", [&current], |r| r.get(0)).optional()?.flatten();
            match parent { Some(p) => current = p, None => return Ok(false) }
        }
    }
    fn cleanup_orphan_objects(&self) -> Result<()> {
        let mut stmt = self.db.prepare("SELECT id FROM entries WHERE kind=0")?;
        let rows = stmt.query_map([], |r| r.get::<_,String>(0))?;
        let mut keep = std::collections::HashSet::new();
        for row in rows { keep.insert(row?); }
        drop(stmt);
        for key in self.backend.list()? {
            if key.starts_with("backup_") || !keep.contains(&key) {
                self.backend.remove(&key)?;
            }
        }
        self.backend.sync()?;
        Ok(())
    }

    pub fn root_path(&self) -> &Path { &self.root }

    fn resolve(&self, path: &str, creds: &Credentials) -> Result<FileMetadata> {
        let parts = path::components(path)?;
        let mut current = self.by_id(ROOT_ID)?;
        for name in parts {
            if current.kind != EntryKind::Directory { return Err(CogFsError::NotDirectory); }
            self.require(&current, creds, Access::Execute)?;
            current = self.child(&current.id, &name)?.ok_or(CogFsError::NotFound)?;
        }
        Ok(current)
    }
    fn resolve_dir(&self, path: &str, creds: &Credentials) -> Result<FileMetadata> {
        let meta = self.resolve(path, creds)?;
        if meta.kind != EntryKind::Directory { return Err(CogFsError::NotDirectory); }
        Ok(meta)
    }
    fn child(&self, parent: &str, name: &str) -> Result<Option<FileMetadata>> {
        self.db.query_row(
            "SELECT id,parent_id,name,kind,owner,group_name,mode,size,created_ms,modified_ms
             FROM entries WHERE parent_id=?1 AND name=?2", params![parent,name], row_to_metadata
        ).optional().map_err(Into::into)
    }
    fn by_id(&self, id: &str) -> Result<FileMetadata> {
        self.db.query_row(
            "SELECT id,parent_id,name,kind,owner,group_name,mode,size,created_ms,modified_ms
             FROM entries WHERE id=?1", [id], row_to_metadata
        ).optional()?.ok_or(CogFsError::NotFound)
    }
    fn credential_in_group(&self, creds: &Credentials, group: &str) -> Result<bool> {
        if creds.belongs_to(group) { return Ok(true); }
        let member: bool = self.db.query_row(
            "SELECT EXISTS(SELECT 1 FROM group_members WHERE user_name=?1 AND group_name=?2)",
            params![creds.uid, group], |r| r.get::<_,i64>(0)
        )? != 0;
        Ok(member)
    }

    fn require(&self, meta: &FileMetadata, creds: &Credentials, access: Access) -> Result<()> {
        if creds.is_admin { return Ok(()); }
        let owner = meta.owner == creds.uid;
        let mut stmt = self.db.prepare("SELECT subject_type,subject_name,mode FROM acl_entries WHERE entry_id=?1")?;
        let rows = stmt.query_map([&meta.id], |r| Ok((r.get::<_,i64>(0)?, r.get::<_,String>(1)?, r.get::<_,i64>(2)? as u16)))?;
        let mut named_user: Option<u16> = None;
        let mut group_bits = 0u16;
        let mut has_group_match = false;
        let mut has_acl = false;
        for row in rows {
            let (kind, name, bits) = row?; has_acl = true;
            if kind == 0 && name == creds.uid { named_user = Some(bits); }
            if kind == 1 && self.credential_in_group(creds, &name)? { group_bits |= bits; has_group_match = true; }
        }
        drop(stmt);
        let allowed = if owner {
            meta.permissions.allows_owner(access)
        } else if let Some(bits) = named_user {
            allows_acl(bits & ((meta.permissions.bits() >> 3) & 7), access)
        } else if has_acl {
            if self.credential_in_group(creds, &meta.group_name)? { group_bits |= (meta.permissions.bits() >> 3) & 7; has_group_match = true; }
            if has_group_match { allows_acl(group_bits & ((meta.permissions.bits() >> 3) & 7), access) }
            else { meta.permissions.allows_other(access) }
        } else if self.credential_in_group(creds, &meta.group_name)? {
            meta.permissions.allows_group(access)
        } else {
            meta.permissions.allows_other(access)
        };
        if allowed { Ok(()) } else { Err(CogFsError::PermissionDenied) }
    }
}

fn allows_acl(bits: u16, access: Access) -> bool {
    let mask = match access { Access::Read => 4, Access::Write => 2, Access::Execute => 1 };
    bits & mask != 0
}
fn validate_identity_name(name: &str) -> Result<()> {
    if name.is_empty() || name.len() > 64 || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-') { return Err(CogFsError::InvalidPath); }
    Ok(())
}

fn reject_symlink_if_present(path: &Path) -> Result<()> {
    match fs::symlink_metadata(path) {
        Ok(md) if md.file_type().is_symlink() => Err(CogFsError::SymlinkUnsupported),
        Ok(_) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e.into()),
    }
}
fn now_ms() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis().min(i64::MAX as u128) as i64
}
fn row_to_metadata(row: &rusqlite::Row<'_>) -> rusqlite::Result<FileMetadata> {
    let kind: i64 = row.get(3)?;
    let mode: i64 = row.get(6)?;
    Ok(FileMetadata {
        id: row.get(0)?, parent_id: row.get(1)?, name: row.get(2)?,
        kind: if kind == 1 { EntryKind::Directory } else { EntryKind::File },
        owner: row.get(4)?, group_name: row.get(5)?, permissions: Permissions::from_bits(mode as u16),
        size: row.get::<_, i64>(7)?.max(0) as u64, created_ms: row.get(8)?, modified_ms: row.get(9)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn admin() -> Credentials { Credentials::admin("root") }
    fn user() -> Credentials { Credentials::new("alice", "users") }

    #[test]
    fn persists_files_and_metadata_after_reopen() {
        let dir = tempdir().unwrap();
        {
            let mut fs = CogFs::open(dir.path()).unwrap();
            fs.create_dir_all("/home/alice", &admin(), Permissions::from_bits(0o755)).unwrap();
            fs.write_file("/home/alice/hello.txt", b"CogFS v0.2", &admin(), Permissions::from_bits(0o644)).unwrap();
        }
        let fs = CogFs::open(dir.path()).unwrap();
        let data = fs.read_file("/home/alice/hello.txt", &admin()).unwrap();
        assert_eq!(data, b"CogFS v0.2");
        assert_eq!(fs.stat("/home/alice/hello.txt", &admin()).unwrap().size, 10);
    }

    #[test]
    fn enforces_file_permissions() {
        let dir = tempdir().unwrap();
        let mut fs = CogFs::open(dir.path()).unwrap();
        fs.create_dir_all("/private", &admin(), Permissions::from_bits(0o700)).unwrap();
        fs.write_file("/private/secret", b"x", &admin(), Permissions::from_bits(0o600)).unwrap();
        assert!(matches!(fs.read_file("/private/secret", &user()), Err(CogFsError::PermissionDenied)));
    }

    #[test]
    fn rejects_parent_traversal() {
        assert!(matches!(path::components("/../../outside"), Err(CogFsError::InvalidPath)));
    }

    #[test]
    fn lists_directory_entries() {
        let dir = tempdir().unwrap();
        let mut fs = CogFs::open(dir.path()).unwrap();
        fs.write_file("/note", b"a", &admin(), Permissions::from_bits(0o644)).unwrap();
        let items = fs.list_dir("/", &admin()).unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].name, "note");
    }
}

#[cfg(test)]
mod v06_backend_tests {
    use super::*;
    use tempfile::tempdir;
    use std::sync::Arc;

    fn admin() -> Credentials { Credentials::admin("root") }

    #[test]
    fn complete_filesystem_round_trip_works_on_memory_backend() {
        let dir = tempdir().unwrap();
        let memory = Arc::new(MemoryBackend::new());
        let mut fs = CogFs::open_with_backend(dir.path(), memory.clone()).unwrap();
        fs.create_dir_all("/home/demo", &admin(), Permissions::from_bits(0o755)).unwrap();
        fs.write_file("/home/demo/hello.txt", b"memory-backed CogFS", &admin(), Permissions::from_bits(0o644)).unwrap();
        assert_eq!(fs.read_file("/home/demo/hello.txt", &admin()).unwrap(), b"memory-backed CogFS");
        assert!(fs.check_integrity().unwrap().is_clean());
        fs.rename("/home/demo/hello.txt", "/home/demo/renamed.txt", &admin()).unwrap();
        assert_eq!(fs.read_file("/home/demo/renamed.txt", &admin()).unwrap(), b"memory-backed CogFS");
        fs.remove_file("/home/demo/renamed.txt", &admin()).unwrap();
        assert!(fs.check_integrity().unwrap().is_clean());
    }

    #[test]
    fn backend_conformance_directory_and_memory_share_crud_contract() {
        fn exercise(backend: &dyn StorageBackend) {
            backend.write_atomic("item_1", b"one").unwrap();
            assert!(backend.exists("item_1").unwrap());
            assert_eq!(backend.read("item_1").unwrap(), b"one");
            backend.write_atomic("item_1", b"two").unwrap();
            assert_eq!(backend.read("item_1").unwrap(), b"two");
            assert_eq!(backend.list().unwrap(), vec!["item_1"]);
            backend.remove("item_1").unwrap();
            assert!(!backend.exists("item_1").unwrap());
            backend.sync().unwrap();
        }
        let temp = tempdir().unwrap();
        let disk = DirectoryBackend::open(temp.path()).unwrap();
        let memory = MemoryBackend::new();
        exercise(&disk);
        exercise(&memory);
    }

    #[test]
    fn memory_backend_recovery_restores_old_content_after_interrupted_replace() {
        let dir = tempdir().unwrap();
        let memory = Arc::new(MemoryBackend::new());
        let mut fs = CogFs::open_with_backend(dir.path(), memory.clone()).unwrap();
        fs.write_file("/stable", b"old", &admin(), Permissions::from_bits(0o644)).unwrap();
        let id = fs.stat("/stable", &admin()).unwrap().id;
        memory.write_atomic("backup_interrupted", b"old").unwrap();
        memory.write_atomic(&id, b"new").unwrap();
        fs.db.execute("INSERT INTO operation_journal(id,kind,target_id,temp_name,backup_name,target_existed,created_ms) VALUES('interrupted','write',?1,NULL,'backup_interrupted',1,?2)", params![id,now_ms()]).unwrap();
        fs.recover().unwrap();
        assert_eq!(fs.read_file("/stable", &admin()).unwrap(), b"old");
        assert!(fs.check_integrity().unwrap().is_clean());
    }
}

/// Result of a read-only integrity scan.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct IntegrityReport {
    pub missing_objects: Vec<String>,
    pub orphan_objects: Vec<String>,
    pub foreign_key_violations: usize,
}
impl IntegrityReport { pub fn is_clean(&self) -> bool { self.missing_objects.is_empty() && self.orphan_objects.is_empty() && self.foreign_key_violations == 0 } }

#[cfg(test)]
mod v03_tests {
    use super::*;
    use tempfile::tempdir;
    fn admin() -> Credentials { Credentials::admin("root") }

    #[test]
    fn rename_preserves_object_identity_and_content() {
        let dir = tempdir().unwrap();
        let mut fs = CogFs::open(dir.path()).unwrap();
        fs.write_file("/before", b"hello", &admin(), Permissions::from_bits(0o644)).unwrap();
        let before = fs.stat("/before", &admin()).unwrap().id;
        fs.rename("/before", "/after", &admin()).unwrap();
        assert_eq!(fs.stat("/after", &admin()).unwrap().id, before);
        assert_eq!(fs.read_file("/after", &admin()).unwrap(), b"hello");
        assert!(matches!(fs.stat("/before", &admin()), Err(CogFsError::NotFound)));
    }

    #[test]
    fn recursive_directory_removal_cleans_objects() {
        let dir = tempdir().unwrap();
        let mut fs = CogFs::open(dir.path()).unwrap();
        fs.create_dir_all("/a/b", &admin(), Permissions::from_bits(0o755)).unwrap();
        fs.write_file("/a/b/file", b"data", &admin(), Permissions::from_bits(0o644)).unwrap();
        fs.remove_dir_all("/a", &admin()).unwrap();
        assert!(matches!(fs.stat("/a", &admin()), Err(CogFsError::NotFound)));
        assert!(fs.check_integrity().unwrap().is_clean());
    }

    #[test]
    fn non_empty_directory_requires_recursive_remove() {
        let dir = tempdir().unwrap();
        let mut fs = CogFs::open(dir.path()).unwrap();
        fs.create_dir_all("/folder", &admin(), Permissions::from_bits(0o755)).unwrap();
        fs.write_file("/folder/file", b"x", &admin(), Permissions::from_bits(0o644)).unwrap();
        assert!(matches!(fs.remove_dir("/folder", &admin()), Err(CogFsError::DirectoryNotEmpty)));
    }

    #[test]
    fn integrity_scan_detects_missing_object() {
        let dir = tempdir().unwrap();
        let mut fs = CogFs::open(dir.path()).unwrap();
        fs.write_file("/lost", b"x", &admin(), Permissions::from_bits(0o644)).unwrap();
        let id = fs.stat("/lost", &admin()).unwrap().id;
        fs.backend.remove(&id).unwrap();
        let report = fs.check_integrity().unwrap();
        assert_eq!(report.missing_objects, vec![id]);
    }
    #[test]
    fn startup_recovery_restores_previous_payload_after_interrupted_replace() {
        let dir = tempdir().unwrap();
        let id;
        {
            let mut fs = CogFs::open(dir.path()).unwrap();
            fs.write_file("/stable", b"old", &admin(), Permissions::from_bits(0o644)).unwrap();
            id = fs.stat("/stable", &admin()).unwrap().id;
            let backup_name = "backup_interrupted".to_string();
            fs.backend.write_atomic(&backup_name, b"old").unwrap();
            fs.backend.write_atomic(&id, b"new").unwrap();
            fs.db.execute("INSERT INTO operation_journal(id,kind,target_id,temp_name,backup_name,target_existed,created_ms) VALUES('interrupted','write',?1,NULL,?2,1,?3)", params![id,backup_name,now_ms()]).unwrap();
        }
        let fs = CogFs::open(dir.path()).unwrap();
        assert_eq!(fs.read_file("/stable", &admin()).unwrap(), b"old");
        assert!(fs.check_integrity().unwrap().is_clean());
    }


    #[test]
    fn mount_quota_rejects_growth_and_releases_space_on_delete() {
        let dir = tempdir().unwrap();
        let mut fs = CogFs::open(dir.path()).unwrap();
        let root = admin();
        fs.create_dir_all("/data", &root, Permissions::from_bits(0o755)).unwrap();
        fs.mount("/data", "data", MountOptions { read_only: false, quota_bytes: Some(5) }, &root).unwrap();
        fs.write_file("/data/a", b"12345", &root, Permissions::from_bits(0o644)).unwrap();
        assert!(matches!(fs.write_file("/data/b", b"x", &root, Permissions::from_bits(0o644)), Err(CogFsError::QuotaExceeded)));
        assert_eq!(fs.list_mounts().unwrap()[0].used_bytes, 5);
        fs.remove_file("/data/a", &root).unwrap();
        fs.write_file("/data/b", b"x", &root, Permissions::from_bits(0o644)).unwrap();
    }

    #[test]
    fn read_only_mount_blocks_payload_and_namespace_mutations() {
        let dir = tempdir().unwrap();
        let mut fs = CogFs::open(dir.path()).unwrap();
        let root = admin();
        fs.create_dir_all("/assets", &root, Permissions::from_bits(0o755)).unwrap();
        fs.mount("/assets", "assets", MountOptions { read_only: true, quota_bytes: None }, &root).unwrap();
        assert!(matches!(fs.write_file("/assets/a", b"x", &root, Permissions::from_bits(0o644)), Err(CogFsError::ReadOnlyMount)));
        assert!(matches!(fs.create_dir_all("/assets/sub", &root, Permissions::from_bits(0o755)), Err(CogFsError::ReadOnlyMount)));
    }

    #[test]
    fn mount_roots_cannot_be_removed_or_renamed_and_unmount_preserves_data() {
        let dir = tempdir().unwrap();
        let mut fs = CogFs::open(dir.path()).unwrap();
        let root = admin();
        fs.create_dir_all("/volume", &root, Permissions::from_bits(0o755)).unwrap();
        fs.write_file("/volume/a", b"ok", &root, Permissions::from_bits(0o644)).unwrap();
        fs.mount("/volume", "volume", MountOptions::default(), &root).unwrap();
        assert!(matches!(fs.rename("/volume", "/renamed", &root), Err(CogFsError::MountBoundary)));
        assert!(matches!(fs.remove_dir_all("/volume", &root), Err(CogFsError::MountBoundary)));
        fs.unmount("/volume", &root).unwrap();
        assert_eq!(fs.read_file("/volume/a", &root).unwrap(), b"ok");
    }

    #[test]
    fn nested_mount_writes_obey_parent_and_child_quotas() {
        let dir = tempdir().unwrap();
        let mut fs = CogFs::open(dir.path()).unwrap();
        let root = admin();
        fs.create_dir_all("/outer/inner", &root, Permissions::from_bits(0o755)).unwrap();
        fs.mount("/outer", "outer", MountOptions { read_only: false, quota_bytes: Some(3) }, &root).unwrap();
        fs.mount("/outer/inner", "inner", MountOptions { read_only: false, quota_bytes: Some(10) }, &root).unwrap();
        assert!(matches!(fs.write_file("/outer/inner/file", b"four", &root, Permissions::from_bits(0o644)), Err(CogFsError::QuotaExceeded)));
        fs.write_file("/outer/inner/file", b"abc", &root, Permissions::from_bits(0o644)).unwrap();
        assert_eq!(fs.list_mounts().unwrap().iter().find(|m| m.name == "outer").unwrap().used_bytes, 3);
    }

    #[test]
    fn rename_cannot_cross_mount_boundaries() {
        let dir = tempdir().unwrap();
        let mut fs = CogFs::open(dir.path()).unwrap();
        let root = admin();
        fs.create_dir_all("/left", &root, Permissions::from_bits(0o755)).unwrap();
        fs.create_dir_all("/right", &root, Permissions::from_bits(0o755)).unwrap();
        fs.mount("/right", "right", MountOptions::default(), &root).unwrap();
        fs.write_file("/left/a", b"x", &root, Permissions::from_bits(0o644)).unwrap();
        assert!(matches!(fs.rename("/left/a", "/right/a", &root), Err(CogFsError::MountBoundary)));
    }

}


#[cfg(test)]
mod v09_identity_acl_tests {
    use super::*;
    use tempfile::tempdir;
    fn root() -> Credentials { Credentials::admin("root") }

    #[test]
    fn supplementary_group_acl_grants_access_but_mask_limits_it() {
        let dir = tempdir().unwrap(); let mut fs = CogFs::open(dir.path()).unwrap();
        fs.create_user("alice", &root()).unwrap(); fs.create_group("editors", &root()).unwrap();
        fs.add_user_to_group("alice", "editors", &root()).unwrap();
        fs.write_file("/doc", b"secret", &root(), Permissions::from_bits(0o600)).unwrap();
        fs.set_acl("/doc", AclSubject::Group("editors".into()), Permissions::from_bits(0o006), &root()).unwrap();
        // With group class/mask 0, ACL grant is masked off.
        let alice = Credentials::new("alice", "users");
        assert!(matches!(fs.read_file("/doc", &alice), Err(CogFsError::PermissionDenied)));
        fs.chmod("/doc", Permissions::from_bits(0o640), &root()).unwrap();
        assert_eq!(fs.read_file("/doc", &alice).unwrap(), b"secret");
    }

    #[test]
    fn named_user_acl_is_applied_and_can_be_removed() {
        let dir = tempdir().unwrap(); let mut fs = CogFs::open(dir.path()).unwrap();
        fs.create_user("alice", &root()).unwrap();
        fs.write_file("/doc", b"x", &root(), Permissions::from_bits(0o640)).unwrap();
        fs.set_acl("/doc", AclSubject::User("alice".into()), Permissions::from_bits(0o004), &root()).unwrap();
        let alice = Credentials::new("alice", "users");
        assert_eq!(fs.read_file("/doc", &alice).unwrap(), b"x");
        fs.remove_acl("/doc", AclSubject::User("alice".into()), &root()).unwrap();
        assert!(matches!(fs.read_file("/doc", &alice), Err(CogFsError::PermissionDenied)));
    }

    #[test]
    fn only_admin_can_manage_users_and_groups() {
        let dir = tempdir().unwrap(); let mut fs = CogFs::open(dir.path()).unwrap();
        let alice = Credentials::new("alice", "users");
        assert!(matches!(fs.create_user("bob", &alice), Err(CogFsError::PermissionDenied)));
        assert!(matches!(fs.create_group("staff", &alice), Err(CogFsError::PermissionDenied)));
    }

    #[test]
    fn acl_entries_are_removed_when_entry_is_deleted() {
        let dir = tempdir().unwrap(); let mut fs = CogFs::open(dir.path()).unwrap();
        fs.create_user("alice", &root()).unwrap();
        fs.write_file("/doc", b"x", &root(), Permissions::from_bits(0o640)).unwrap();
        fs.set_acl("/doc", AclSubject::User("alice".into()), Permissions::from_bits(0o004), &root()).unwrap();
        fs.remove_file("/doc", &root()).unwrap();
        let count: i64 = fs.db.query_row("SELECT COUNT(*) FROM acl_entries", [], |r| r.get(0)).unwrap();
        assert_eq!(count, 0);
    }
}
