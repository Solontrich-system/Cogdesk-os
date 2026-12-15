#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryKind { File, Directory }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Access { Read, Write, Execute }

/// ACL subject. ACLs are stored in CogFS metadata, not delegated to host ACLs.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum AclSubject { User(String), Group(String) }

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AclEntry { pub subject: AclSubject, pub permissions: Permissions }

/// Traditional owner/group/other rwx bits (for example `0o755`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Permissions(u16);
impl Permissions {
    pub const fn from_bits(bits: u16) -> Self { Self(bits & 0o777) }
    pub const fn bits(self) -> u16 { self.0 }
    pub(crate) fn allows_owner(self, a: Access) -> bool { allows((self.0 >> 6) & 7, a) }
    pub(crate) fn allows_group(self, a: Access) -> bool { allows((self.0 >> 3) & 7, a) }
    pub(crate) fn allows_other(self, a: Access) -> bool { allows(self.0 & 7, a) }
}
fn allows(bits: u16, access: Access) -> bool {
    let mask = match access { Access::Read => 4, Access::Write => 2, Access::Execute => 1 };
    bits & mask != 0
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Credentials {
    pub uid: String,
    pub gid: String,
    /// Supplementary group names, in addition to the primary `gid`.
    pub supplementary_groups: Vec<String>,
    pub is_admin: bool,
}
impl Credentials {
    pub fn new(uid: impl Into<String>, gid: impl Into<String>) -> Self {
        Self { uid: uid.into(), gid: gid.into(), supplementary_groups: Vec::new(), is_admin: false }
    }
    pub fn admin(uid: impl Into<String>) -> Self {
        Self { uid: uid.into(), gid: "system".into(), supplementary_groups: Vec::new(), is_admin: true }
    }
    pub fn with_groups<I, S>(mut self, groups: I) -> Self
    where I: IntoIterator<Item = S>, S: Into<String> {
        self.supplementary_groups = groups.into_iter().map(Into::into).collect();
        self
    }
    pub fn belongs_to(&self, group: &str) -> bool {
        self.gid == group || self.supplementary_groups.iter().any(|g| g == group)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileMetadata {
    pub id: String,
    pub parent_id: Option<String>,
    pub name: String,
    pub kind: EntryKind,
    pub owner: String,
    pub group_name: String,
    pub permissions: Permissions,
    pub size: u64,
    /// Unix epoch milliseconds.
    pub created_ms: i64,
    /// Unix epoch milliseconds.
    pub modified_ms: i64,
}
