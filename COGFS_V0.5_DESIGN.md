# CogFS v0.5 — Storage Backend Abstraction

## Goal
Introduce a small object-payload backend contract so storage implementations can be swapped without changing CogFS's virtual namespace, metadata database, identity model, or permission checks.

## Public API
`StorageBackend` exposes `read`, `write_atomic`, `remove`, `exists`, `list`, and `sync`. Backends receive opaque object keys only; they never receive virtual paths or user-selected host paths.

### Implementations
- `DirectoryBackend`: stores opaque objects under one canonical directory, stages writes in a newly-created sibling file, calls `sync_all` on the staged file, and renames it into place. It rejects path-like keys and symlink objects.
- `MemoryBackend`: volatile, clone-shared in-memory object map. Intended for unit tests and ephemeral sessions; it does not persist data and `sync` is a no-op.

## Security boundaries
- Keys are limited to ASCII letters, digits, `-`, and `_`; no separators, dotfiles, `.` or `..`.
- Namespace, metadata, credentials and access-control decisions remain in CogFS, not in the backend.
- The backend is not a replacement for the app-private storage boundary or the v0.4 exclusive mount lock.
- `DirectoryBackend::root()` exposes the canonical backend root for diagnostics only. Callers must not use it to bypass the backend API.

## Integration status (important)
This milestone adds and exports the backend API and its two implementations. The existing `CogFs` constructor and journal/recovery path still use the established directory object-store implementation directly. Full dependency injection of `StorageBackend` into `CogFs` is intentionally a separate migration step because recovery currently requires staged-object and backup lifecycle semantics. Therefore, do not claim that a `CogFs` instance can yet be opened over `MemoryBackend`.

## Durability notes
`DirectoryBackend::write_atomic` synchronizes the staged file before rename. Directory synchronization is attempted on a best-effort basis because directory-handle synchronization support varies by platform. This does not by itself prove power-loss durability on Android flash storage. The v0.3 journal remains the authoritative recovery mechanism for the current `CogFs` implementation.

## Tests added
- Memory backend clone visibility and read/write/remove lifecycle.
- Rejection of traversal and path-like object keys.
- Directory backend replacement, enumeration and removal.
- Symlink-object rejection on Unix.

## Next step
Inject a backend into `CogFs`, then adapt journal staging, backup, recovery and orphan scanning to a richer transactional backend contract. Only after that migration can the same CogFs conformance suite run against both directory and memory backends.
