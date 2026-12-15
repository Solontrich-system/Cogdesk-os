use cogfs::{CogFs, Credentials, Permissions};
use tempfile::tempdir;

fn admin() -> Credentials { Credentials::admin("root") }

#[test]
fn creates_reads_and_lists_virtual_files() {
    let dir = tempdir().unwrap();
    let mut fs = CogFs::open(dir.path()).unwrap();
    fs.create_dir_all("/home/user", &admin(), Permissions::from_bits(0o755)).unwrap();
    fs.write_file("/home/user/hello.txt", b"Hello Cogdesk", &admin(), Permissions::from_bits(0o644)).unwrap();
    assert_eq!(fs.read_file("/home/user/hello.txt", &admin()).unwrap(), b"Hello Cogdesk");
    let entries = fs.list_dir("/home/user", &admin()).unwrap();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].name, "hello.txt");
}

#[test]
fn rejects_parent_traversal_above_root() {
    let dir = tempdir().unwrap();
    let mut fs = CogFs::open(dir.path()).unwrap();
    assert!(fs.write_file("/../../outside.txt", b"no", &admin(), Permissions::from_bits(0o644)).is_err());
}

#[test]
fn refuses_symlinked_object_storage_directory() {
    #[cfg(unix)] {
        use std::os::unix::fs::symlink;
        let dir = tempdir().unwrap();
        let outside = tempdir().unwrap();
        std::fs::create_dir(dir.path().join(".cogfs")).unwrap();
        symlink(outside.path(), dir.path().join(".cogfs/objects")).unwrap();
        assert!(CogFs::open(dir.path()).is_err());
    }
}

#[test]
fn seekable_handle_reads_from_requested_offset() {
    use std::io::{Read, Seek, SeekFrom};
    let dir = tempdir().unwrap();
    let mut fs = CogFs::open(dir.path()).unwrap();
    fs.create_dir_all("/data", &admin(), Permissions::from_bits(0o755)).unwrap();
    fs.write_file("/data/sample.bin", b"abcdefghij", &admin(), Permissions::from_bits(0o644)).unwrap();
    let mut handle = fs.open_file("/data/sample.bin", &admin()).unwrap();
    assert_eq!(handle.metadata().size, 10);
    assert_eq!(handle.seek(SeekFrom::Start(4)).unwrap(), 4);
    let mut buf = [0; 3];
    assert_eq!(handle.read(&mut buf).unwrap(), 3);
    assert_eq!(&buf, b"efg");
    assert_eq!(handle.seek(SeekFrom::End(-2)).unwrap(), 8);
    let mut tail = Vec::new();
    handle.read_to_end(&mut tail).unwrap();
    assert_eq!(tail, b"ij");
}

#[test]
fn streaming_write_and_read_support_large_payload_and_replace() {
    use std::io::Cursor;
    let dir = tempdir().unwrap();
    let mut fs = CogFs::open(dir.path()).unwrap();
    fs.create_dir_all("/data", &admin(), Permissions::from_bits(0o755)).unwrap();
    let payload = vec![0x5a; 3 * 1024 * 1024 + 17];
    let mut source = Cursor::new(payload.clone());
    let written = fs.write_file_from("/data/large.bin", &mut source, &admin(), Permissions::from_bits(0o644)).unwrap();
    assert_eq!(written, payload.len() as u64);
    let mut output = Vec::new();
    let read = fs.read_file_to("/data/large.bin", &admin(), &mut output).unwrap();
    assert_eq!(read, payload.len() as u64);
    assert_eq!(output, payload);

    let replacement = b"replacement payload";
    let mut source = Cursor::new(replacement);
    assert_eq!(fs.write_file_from("/data/large.bin", &mut source, &admin(), Permissions::from_bits(0o600)).unwrap(), replacement.len() as u64);
    assert_eq!(fs.read_file("/data/large.bin", &admin()).unwrap(), replacement);
    assert_eq!(fs.stat("/data/large.bin", &admin()).unwrap().size, replacement.len() as u64);
}

#[test]
fn streaming_open_enforces_read_permissions() {
    let dir = tempdir().unwrap();
    let mut fs = CogFs::open(dir.path()).unwrap();
    fs.create_dir_all("/data", &admin(), Permissions::from_bits(0o755)).unwrap();
    fs.write_file("/data/private", b"secret", &admin(), Permissions::from_bits(0o600)).unwrap();
    let guest = Credentials::new("guest", "guest");
    assert!(fs.open_file("/data/private", &guest).is_err());
}
