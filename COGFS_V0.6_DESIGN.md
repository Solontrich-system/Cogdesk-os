# CogFS v0.6 — Full Backend Integration & Conformance

## Goal

The CogFS namespace, ownership, permissions and SQLite metadata remain in the CogFS engine. File payload operations are routed through `StorageBackend`; the engine no longer reads, writes, removes, or enumerates payload files directly.

## Backend contract

`StorageBackend` provides `read`, `write_atomic`, `remove`, `exists`, `list`, and `sync`. Keys are opaque object IDs, not user virtual paths. Implementations must reject path-like keys and provide atomic replacement for an individual key.

- `DirectoryBackend`: persistent files under the app-private `.cogfs/objects` directory.
- `MemoryBackend`: volatile object map, intended for tests and ephemeral sessions.

## Journal integration

For replacement of an existing object, CogFS first writes the old bytes to a unique backup key, records the journal row, then atomically replaces the target. It commits the metadata update and journal deletion together, then removes the backup. Startup recovery restores a backup if a journal row remains. For a new object, recovery removes the target when the journal says it did not previously exist. Orphan cleanup is backend-driven via `list` and `remove`.

The journal protocol assumes the backend's `write_atomic` is atomic per key and that `sync` provides the durability promised by that backend. It does not claim cross-key atomic transactions or power-loss guarantees beyond the backend contract.

## Public API

`CogFs::open(root)` uses `DirectoryBackend` by default. `CogFs::open_with_backend(root, Arc<dyn StorageBackend>)` supplies an alternate payload backend while keeping the SQLite metadata database and mount lock in `root`.

## Compatibility and limitations

- Existing v0.5 directory-backed stores retain the same metadata tables; schema marker advances to 4.
- The supplied backend is caller-owned and must outlive the mounted CogFS instance through its `Arc`.
- Metadata remains local to `app_private_root`; an alternate backend does not move the SQLite database.
- `MemoryBackend` is not persistent across process restarts unless the same in-memory object is retained in-process.
- Directory backend key-level atomicity does not make the SQLite database and object store a single physical transaction.
- No multi-writer mounts, symlinks, hard links, ACLs, or cross-backend migration are introduced here.

## Conformance tests

The test suite exercises the same CRUD/sync contract against both backends, a full CogFS create/read/rename/delete flow over memory storage, and recovery of an interrupted replacement using a memory backend.
