use thiserror::Error;

pub type Result<T> = std::result::Result<T, CogFsError>;

#[derive(Debug, Error)]
pub enum CogFsError {
    #[error("another CogFS writer currently holds the storage lock")]
    LockBusy,
    #[error("mount is read-only")]
    ReadOnlyMount,
    #[error("filesystem quota would be exceeded")]
    QuotaExceeded,
    #[error("path is a mount boundary or crosses between mounts")]
    MountBoundary,
    #[error("path is not a registered mount point")]
    NotMounted,
    #[error("invalid virtual path")]
    InvalidPath,
    #[error("entry not found")]
    NotFound,
    #[error("entry already exists")]
    AlreadyExists,
    #[error("directory is not empty")]
    DirectoryNotEmpty,
    #[error("permission denied")]
    PermissionDenied,
    #[error("user or group identity does not exist")]
    IdentityNotFound,
    #[error("not a directory")]
    NotDirectory,
    #[error("is a directory")]
    IsDirectory,
    #[error("symbolic links are not supported by CogFS")]
    SymlinkUnsupported,
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("SQLite error: {0}")]
    Sql(#[from] rusqlite::Error),
}
