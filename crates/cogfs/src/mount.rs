//! Virtual mount and quota policy types. CogFS mounts are namespace mounts,
//! not privileged host/device mounts.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MountOptions {
    pub read_only: bool,
    /// Maximum aggregate payload bytes below this mount point. `None` is unlimited.
    pub quota_bytes: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MountInfo {
    pub name: String,
    pub mount_point: String,
    pub root_id: String,
    pub read_only: bool,
    pub quota_bytes: Option<u64>,
    pub used_bytes: u64,
}
