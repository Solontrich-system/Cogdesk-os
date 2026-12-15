# CogFS v0.4 — Concurrency, locking and storage hardening

## Mount ownership model

CogFS v0.4 adopts a deliberately conservative **single active mount / single writer** policy per storage root. On mount, it opens `.cogfs/writer.lock` and takes an exclusive advisory OS file lock. The lock file handle is retained inside `CogFs` for the complete mount lifetime and released automatically when the instance is dropped or the process exits. This prevents a second CogFS instance or process from concurrently running startup recovery, orphan cleanup, or mutations against the same object store.

- `CogFs::open(path)` waits for the exclusive lock.
- `CogFs::try_open(path)` fails immediately with `CogFsError::LockBusy` if another mount owns it.
- The lock file is stable and must not be deleted while any mount is active.
- The storage root must remain app-private and inaccessible to untrusted writers.

This is not a multi-writer filesystem. It serializes mounts rather than attempting fine-grained concurrent transactions. Parallel access should go through one mounted CogFs service/command dispatcher. `rusqlite::Connection` is not `Sync`; callers must not share a connection unsafely between threads.

## SQLite hardening

- Retains WAL mode and `synchronous=FULL` from v0.3.
- Sets a 5-second SQLite busy timeout to tolerate short-lived internal lock contention.
- SQLite transaction isolation remains responsible for atomic metadata changes.
- The external lock is acquired **before** opening the database and before startup recovery/orphan cleanup.

`rusqlite` documents that a connection is not safe for simultaneous use across threads; separate connections or a mutex are required for shared database access. CogFS avoids that complexity by exposing one mounted owner and a non-`Sync` connection. Reference: https://docs.rs/rusqlite/latest/rusqlite/struct.Connection.html

## Storage durability

CogFS continues to stage file bytes, sync staged files, publish by rename, and use its v0.3 journal for recovery. It does not claim universal power-loss durability: directory synchronization, rename semantics, flash translation layers and Android filesystem behavior require device-level validation. The `atomic-fs` crate documents a related staged-write + sync + rename model, but its published platform list is Linux/macOS only, so it is not adopted as a dependency for Android-bound CogFS. References: https://docs.rs/atomic-fs/latest/atomic_fs/ and https://docs.rs/fs2/latest/fs2/.

## Tests added

- A second nonblocking mount is rejected while the first mount owns the lock.
- Dropping the first mount releases the lock and permits a new mount.
- Independent roots can be mounted concurrently.

## Known limits

- Advisory locking depends on the OS/filesystem honoring the lock primitive; test on the intended Android API level and app-private filesystem.
- A process crash releases the OS lock, but recovery correctness still depends on v0.3 journal invariants.
- No per-file locks, multi-writer mode, reader/writer sharing, lock timeouts for `open`, quota enforcement, or directory-fsync guarantee across all Android filesystems.
- Lock-file deletion/replacement while mounted is unsupported.
