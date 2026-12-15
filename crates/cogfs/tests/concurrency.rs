use cogfs::{CogFs, CogFsError};
use tempfile::tempdir;

#[test]
fn try_open_rejects_a_second_writer_and_releases_lock_on_drop() {
    let dir = tempdir().unwrap();
    let first = CogFs::open(dir.path()).unwrap();
    assert!(matches!(CogFs::try_open(dir.path()), Err(CogFsError::LockBusy)));
    drop(first);
    assert!(CogFs::try_open(dir.path()).is_ok());
}

#[test]
fn independent_storage_roots_can_be_mounted_at_the_same_time() {
    let a = tempdir().unwrap();
    let b = tempdir().unwrap();
    let _first = CogFs::open(a.path()).unwrap();
    let _second = CogFs::try_open(b.path()).unwrap();
}
