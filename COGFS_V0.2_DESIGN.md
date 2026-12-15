# CogFS v0.2 design notes

## Reference architecture

CogFS adopts the trait-oriented VFS separation demonstrated by `rust-vfs`: callers use a virtual namespace rather than directly depending on a particular physical layout. Unlike a general-purpose VFS library, CogFS v0.2 also owns its metadata and identity/permission policy.

Reference: https://github.com/manuel-woelker/rust-vfs

## Storage layout

```text
<Android app-private root>/
└── .cogfs/
    ├── metadata.sqlite3
    ├── metadata.sqlite3-wal       # SQLite-managed when active
    ├── metadata.sqlite3-shm       # SQLite-managed when active
    └── objects/
        ├── <uuid>
        └── .<uuid>.<uuid>.tmp     # transient atomic-write file
```

Virtual directories and names live in SQLite. File bytes are stored as UUID-named objects, so user-controlled path components never become host filesystem paths.

## Metadata schema

`entries` stores stable UUID, parent UUID, display name, entry kind, owner principal, group principal, Unix-style mode bits, logical byte size, and creation/modification epoch milliseconds. A unique `(parent_id, name)` constraint prevents duplicate siblings. The root has a fixed UUID. `cogfs_meta.schema_version` records schema version `2`.

## Permission rules

- `Credentials` carries a CogFS UID, GID, and administrator flag.
- `Permissions` uses owner/group/other `rwx` bits (`0o755`, `0o600`, etc.).
- Permission class selection is owner first, then matching group, then other; it does not fall through when the selected class denies access.
- Directory traversal requires execute; listing requires read and execute; creating/removing requires parent write and execute.
- Only the owner or administrator may chmod; only administrators may chown.
- CogFS permissions are virtual policy and do not replace Android app sandboxing or host OS file permissions.

## Security boundary and limitations

CogFS v0.2 rejects `..` above the virtual root, never maps virtual names to physical paths, and does not support symlinks. The app-private root must not be writable by an untrusted process. Symlink checks alone cannot defeat a hostile concurrent process racing changes to that private directory. The crate currently assumes one writer and does not yet provide multi-process locking or a durable journal coordinating SQLite metadata with object replacement.

## Planned next work

1. Add an operation journal and startup reconciliation for interrupted create/write/delete operations.
2. Add directory deletion, rename/move, copy, and recursive walk semantics.
3. Add a storage backend trait and in-memory backend for conformance testing, mirroring the abstraction/testing strengths of rust-vfs.
4. Add property/fuzz tests for path normalization, permissions, and crash recovery.
5. Validate Android targets using the NDK toolchain and an actual app-private directory.
