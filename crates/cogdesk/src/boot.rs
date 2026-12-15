//! Boot sequence: locate storage, mount CogFS, create the system layout.

use std::{env, error::Error, path::PathBuf};

use cogfs::{CogFs, CogFsError, Credentials, Permissions};

use crate::{desktop::Desktop, paths::HOME};

const SYSTEM_DIRS: [&str; 7] = [
    "/home", HOME, "/home/user/Documents", "/home/user/Downloads",
    "/home/user/Pictures", "/system", "/apps",
];

/// `$COGDESK_HOME`, or `./.cogdesk` when it is unset or empty.
pub fn data_root() -> PathBuf {
    env::var_os("COGDESK_HOME")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(".cogdesk"))
}

pub fn boot(root: PathBuf) -> Result<Desktop, Box<dyn Error>> {
    // `try_open` fails fast; `open` would wait forever on a second instance.
    let mut fs = CogFs::try_open(&root).map_err(|e| match e {
        CogFsError::LockBusy => format!("Cogdesk is already running on {}. Close it first.", root.display()),
        other => format!("Cannot mount CogFS at {}: {other}", root.display()),
    })?;
    let creds = Credentials::admin("root");
    for path in SYSTEM_DIRS {
        fs.create_dir_all(path, &creds, Permissions::from_bits(0o755))?;
    }
    Ok(Desktop::new(fs, creds))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boots_to_home_and_rejects_a_second_instance() {
        let dir = tempfile::tempdir().unwrap();
        let desktop = boot(dir.path().into()).unwrap();
        assert_eq!(desktop.cwd, HOME);
        assert_eq!(desktop.active_app, 0);
        assert_eq!(desktop.files.len(), 3);
        assert!(boot(dir.path().into()).is_err());
    }
}
