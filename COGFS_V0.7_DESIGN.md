# CogFS v0.7 — File Handles, Streaming I/O & Large Files

## Scope

v0.7 adds seekable read handles and reader/writer based transfer APIs while preserving the virtual namespace, SQLite metadata, permissions, single-writer mount, and journaled object replacement model.

## Public API

- `CogFs::open_file(path, creds) -> CogFileHandle`: permission-checked `Read + Seek` handle; exposes a snapshot of file metadata.
- `CogFs::read_file_to(path, creds, output)`: copies incrementally to a caller-provided writer.
- `CogFs::write_file_from(path, input, creds, mode)`: consumes an input reader once and returns the number of bytes committed.
- Existing `read_file` and `write_file` remain convenience APIs for small in-memory payloads.

## Backend contract

`StorageBackend` now supports `open_reader` and `write_atomic_from`. `DirectoryBackend` opens a file-backed reader and streams writes into a unique staging file, syncs it, then renames it over the object key. `MemoryBackend` implements the same contract with a cursor and an in-memory collection; it is intentionally volatile and cannot provide disk-scale memory behavior.

The `ReadSeek` trait-object boundary is object-safe and allows each backend to supply its own seekable reader. CogFS never accepts a user virtual path as a backend object key.

## Transaction behavior

Before replacing an existing object, CogFS streams the previous object into a journal backup key. It then streams the new payload into the backend's atomic staging operation. On an interrupted operation, recovery streams the backup back into the target. SQLite metadata size is updated after the payload commit. The pre-existing caveat remains: SQLite and an arbitrary external backend do not share a single atomic transaction; the journal narrows and recovers the expected interrupted-write window.

## Semantics and limits

- Handles are read-only in this milestone; writing is performed through `write_file_from` as an atomic replace. Mutable seekable write handles, append handles and sparse-file semantics are deferred.
- An open handle is bound to the object ID resolved at open time. If the virtual file is renamed, the handle continues to refer to that object. If the object is replaced, the open file descriptor may continue to expose the previous inode on directory-backed platforms.
- Directory-backed transfers use bounded streaming through `std::io::copy`; memory backend necessarily stores complete objects in RAM.
- No async I/O, memory mapping, chunked object format, concurrent multi-writer mounts, or range-locking is introduced.
- Durability ultimately depends on filesystem and device behavior. Directory sync is attempted where supported by the platform.

## Validation status

Integration tests cover seeking, offset reads, multi-megabyte streaming transfer, replacement, metadata size, and permission enforcement. The source has not been compiled or run in this environment because the Rust toolchain is unavailable. These tests are included but are not claimed as passing.
