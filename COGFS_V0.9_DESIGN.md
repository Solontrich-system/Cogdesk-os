# CogFS v0.9 — User, Group, ACL and Permission Hardening

## Identity model

CogFS identities are internal names, not Android/Linux accounts. SQLite stores users, groups and supplementary group membership. `Credentials` carries a primary group plus supplementary groups. The root/system identity is bootstrapped for administrative operations.

## ACL model

ACLs are stored in `acl_entries` and cascade-delete with their file/directory metadata. Entries identify a named user or group and grant rwx bits. Existing mode bits remain authoritative for owner and other classes; the group-class bits act as the ACL mask when extended ACLs are present. Named-user entries and the union of matching group entries are evaluated before the other class. The owner class does not fall through to named ACLs.

## Authorization order

1. CogFS administrator bypass.
2. Owner rwx bits.
3. Matching named-user ACL, restricted by the group-class mask.
4. Union of owning-group and matching named-group permissions, restricted by the mask.
5. Other rwx bits.

Every path component still requires execute/search permission. Existing operation checks remain in place for file access, listing, deletion, rename and metadata changes. ACL changes require the owner or an administrator; identity and group membership administration requires an administrator.

## Portability and security boundary

ACLs are virtual CogFS metadata and do not change host filesystem ACLs. This avoids platform-specific host ACL dependencies and keeps policy consistent across DirectoryBackend and MemoryBackend. CogFS credentials are trusted inputs from the future CogCore identity/session layer; callers must not let untrusted applications construct arbitrary admin credentials.

## Migration

Schema marker advances to 6. New tables are created with `IF NOT EXISTS`; existing owner/group/mode metadata remains unchanged. Existing entries therefore retain their current access behavior until ACLs are explicitly added.

## Limitations

No default/inheritable directory ACLs, deny ACEs, audit rules, user deletion, group deletion, or Android account synchronization yet. ACL mask semantics are intentionally compact; a future compatibility milestone should expand POSIX ACL conformance and test edge cases.
