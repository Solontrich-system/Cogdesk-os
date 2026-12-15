use cogfs::{CogFs, CogFsError, Credentials, Permissions};
use tempfile::tempdir;

#[test]
fn chmod_and_chown_are_enforced() {
    let dir = tempdir().unwrap();
    let root = Credentials::admin("root");
    let alice = Credentials::new("alice", "users");
    let mut fs = CogFs::open(dir.path()).unwrap();
    fs.write_file("/doc", b"hello", &root, Permissions::from_bits(0o644)).unwrap();
    fs.chown("/doc", "alice", "users", &root).unwrap();
    assert!(fs.chmod("/doc", Permissions::from_bits(0o600), &root).is_ok());
    assert!(matches!(fs.chown("/doc", "bob", "users", &alice), Err(CogFsError::PermissionDenied)));
    assert_eq!(fs.read_file("/doc", &alice).unwrap(), b"hello");
}

#[test]
fn owner_class_does_not_fall_through_to_group() {
    let dir = tempdir().unwrap();
    let root = Credentials::admin("root");
    let same_group_owner = Credentials::new("alice", "staff");
    let mut fs = CogFs::open(dir.path()).unwrap();
    fs.write_file("/secret", b"x", &root, Permissions::from_bits(0o040)).unwrap();
    fs.chown("/secret", "alice", "staff", &root).unwrap();
    // Owner has no read bit, even though the group bit is present.
    assert!(matches!(fs.read_file("/secret", &same_group_owner), Err(CogFsError::PermissionDenied)));
}
