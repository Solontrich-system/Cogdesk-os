# CogFS v0.3 design notes

## Operation journal

`operation_journal` records write intent before a staged payload is published. A write stages and syncs a unique sibling file, moves the previous payload to a unique backup when replacing, then renames the staged payload into place. The metadata update and journal-row deletion share one SQLite transaction. If startup finds the journal row, recovery restores the backup (or removes a newly-created payload) and removes the staged file. A backup left after a committed operation is an orphan and is removed during startup cleanup.

Rename is a metadata-only operation because object names are UUIDs independent of virtual paths. The entry update and journal removal commit atomically in SQLite. Deletion similarly removes metadata transactionally; object cleanup is idempotent and is repeated at startup.

## Integrity

`check_integrity()` checks that every file metadata row has a payload, that every visible payload is referenced, and that SQLite reports no foreign-key violations. It does not mutate data. Startup orphan cleanup removes unreferenced payloads after pending journal recovery.

## Safety boundaries

- CogFS root must be app-private and not writable by untrusted processes.
- Symlinks remain unsupported.
- One writer process is assumed; cross-process coordination is a future milestone.
- Directory fsync and atomic rename durability vary by platform and require Android device testing.
- Recursive removal is not a user-visible all-or-nothing multi-object payload transaction; its metadata deletion is atomic, while object cleanup is repeatable.
