# CogFS v0.8 — Virtual Mount Management, Quotas & Boundaries

## Research basis

- `rust-vfs` remains the selected architectural reference for interchangeable filesystem implementations, virtual paths, and layered filesystem concepts. It is a mature project with a documented MSRV of Rust 1.63, but it does not supply CogFS's quota/policy subsystem.
- `open-vfs` is a useful comparison for mount tables, read-only wrappers, confined host directories, and in-memory byte quotas. Its 0.1.x release is too new to adopt as a core dependency without a separate compatibility and maturity review.
- `cap-std` is the reference for capability-oriented host path confinement. CogFS's current directory backend still uses `std::fs` plus component/key validation and symlink checks; this is not a complete defense against a hostile concurrent process replacing path components.

## Mount model

CogFS v0.8 introduces **virtual namespace mounts** stored in SQLite. A mount binds a name and policy to an existing CogFS directory ID. It does not call `mount(2)`, attach devices, require root, or expose host filesystem paths. All payloads remain in the configured `StorageBackend`.

Public API:

- `mount(path, name, MountOptions, admin)` — registers a mount point.
- `unmount(path, admin)` — removes the policy; it does not delete files.
- `list_mounts()` — reports mount points and current usage.
- `mount_for_path(path, creds)` — reports the nearest applicable mount.

Mount names are limited to ASCII alphanumeric, underscore, and hyphen. Root cannot be registered as a separate mount. Mount roots cannot be renamed or removed. A directory containing a nested mount cannot be moved or recursively deleted. Rename across mount boundaries is rejected.

## Quotas

`MountOptions::quota_bytes` limits the sum of payload file sizes below a mount point. Directory metadata is not counted. Usage is calculated from SQLite metadata rather than maintained as a second mutable counter, avoiding counter drift after deletion/recovery. A write checks every ancestor mount quota, including a parent quota when nested mounts exist. Replacing a file subtracts its old size before evaluating the new size. Deletion releases quota automatically.

For reader-based writes, CogFS first spools the incoming stream to a temporary file under its app-private `.cogfs` directory so its exact byte count can be checked before the payload is committed. This is bounded-memory but consumes temporary disk space roughly equal to the incoming payload.

## Boundaries and policy

- Read-only mount policy blocks file creation/replacement, directory creation, deletion, rename, chmod, and chown within that mount.
- Nested mounts are treated as separate policy roots for read-only checks; quota checks still enforce all ancestor quotas.
- Cross-mount rename is denied rather than implemented as copy/delete.
- Mount metadata is protected by SQLite foreign keys; mount roots cannot be removed while mounted.
- This is an application-level virtual namespace, not an OS security boundary. The app-private directory and Android sandbox remain the host security boundary.

## Schema

Adds `mounts(name PRIMARY KEY, root_id UNIQUE REFERENCES entries(id) ON DELETE RESTRICT, read_only, quota_bytes)`. Existing entries and payload objects are unchanged. Startup creates the table idempotently and advances the schema marker to 5.

## Validation targets

Tests cover quota enforcement/release, read-only write and mkdir rejection, mount root rename/delete protection, unmount preserving data, and cross-mount rename rejection. Rust compilation, tests, Android target compatibility, and hostile concurrent host-path replacement have not been validated in this environment.
