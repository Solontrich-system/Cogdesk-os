//! CogShell: the built-in command set. The host shell is never invoked.

use cogfs::{CogFsError, EntryKind, Permissions};

use crate::{desktop::{platform_label, Desktop}, paths::HOME};

impl Desktop {
    pub fn run_command(&mut self, raw: &str) {
        let line = raw.trim();
        if line.is_empty() { return; }
        self.log(format!("cogdesk:{}$ {line}", self.cwd));
        if self.history.last().map(String::as_str) != Some(line) { self.history.push(line.to_string()); }
        self.history_pos = None;
        // Accept spaces or tabs between the command and its arguments.
        let (cmd, raw_arg) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
        let arg = raw_arg.trim();
        match cmd {
            "help" => {
                self.log("Commands: help, pwd, ls [path], cd <path>, mkdir <path>, touch <file>, cat <file>, write <file> <text>, rm <file>, rmdir <dir>, mv <from> <to>, stat <path>, mounts, check, clear, home, apps, open <app>");
                self.log("File manager shortcuts: n new file, m new folder, r rename, d delete (command is shown before execution). Settings v/z are saved between launches.");
                self.log("All file commands use CogFS. No Android shell or host filesystem commands are executed.");
            }
            "pwd" => self.log(self.cwd.clone()),
            "ls" => {
                let path = if arg.is_empty() { self.cwd.clone() } else { self.resolve_path(arg) };
                match self.fs.list_dir(&path, &self.creds) {
                    Ok(items) if items.is_empty() => self.log("(empty)"),
                    Ok(items) => for item in items {
                        let kind = if item.kind == EntryKind::Directory { "DIR " } else { "FILE" };
                        self.log(format!("{kind}  {:>8}  {}", item.size, item.name));
                    },
                    Err(e) => self.log(format!("ls: {e}")),
                }
            }
            "cd" => {
                let target = if arg.is_empty() { HOME.into() } else { self.resolve_path(arg) };
                match self.fs.list_dir(&target, &self.creds) {
                    Ok(_) => { self.open_dir(target); self.notice = format!("Opened {}", self.cwd); }
                    Err(e) => self.log(format!("cd: {e}")),
                }
            }
            "mkdir" => {
                if arg.is_empty() { self.log("usage: mkdir <directory>"); }
                else { let p = self.resolve_path(arg); match self.fs.create_dir_all(&p, &self.creds, Permissions::from_bits(0o755)) {
                    Ok(()) => { self.log(format!("created {p}")); self.refresh_files(); }, Err(e) => self.log(format!("mkdir: {e}")) } }
            }
            "cat" => {
                if arg.is_empty() { self.log("usage: cat <file>"); }
                else { let p = self.resolve_path(arg); match self.fs.read_file(&p, &self.creds) {
                    Ok(data) => self.log(String::from_utf8_lossy(&data).to_string()), Err(e) => self.log(format!("cat: {e}")) } }
            }
            "write" => {
                let (name, body) = arg.split_once(char::is_whitespace).unwrap_or((arg, ""));
                let body = body.trim_start();
                if name.is_empty() || body.is_empty() { self.log("usage: write <file> <text>"); }
                else { let path = self.resolve_path(name); match self.fs.write_file(&path, body.as_bytes(), &self.creds, Permissions::from_bits(0o644)) {
                    Ok(()) => { self.log(format!("wrote {} bytes to {path}", body.len())); self.refresh_files(); }, Err(e) => self.log(format!("write: {e}")) } }
            }
            "touch" => {
                if arg.is_empty() { self.log("usage: touch <file>"); }
                else {
                    let p = self.resolve_path(arg);
                    // `touch` must not truncate an existing file. CogFS write_file
                    // replaces file contents, so only create when stat says absent.
                    match self.fs.stat(&p, &self.creds) {
                        Ok(_) => self.log(format!("already exists: {p}")),
                        Err(CogFsError::NotFound) => match self.fs.write_file(&p, b"", &self.creds, Permissions::from_bits(0o644)) {
                            Ok(()) => { self.log(format!("created {p}")); self.refresh_files(); },
                            Err(e) => self.log(format!("touch: {e}")),
                        },
                        Err(e) => self.log(format!("touch: {e}")),
                    }
                }
            }
            "rm" => {
                if arg.is_empty() { self.log("usage: rm <file>"); }
                else { let p = self.resolve_path(arg); match self.fs.remove_file(&p, &self.creds) {
                    Ok(()) => { self.log(format!("removed {p}")); self.refresh_files(); }, Err(e) => self.log(format!("rm: {e}")) } }
            }
            "rmdir" => {
                if arg.is_empty() { self.log("usage: rmdir <directory>"); }
                else { let p = self.resolve_path(arg); match self.fs.remove_dir(&p, &self.creds) {
                    Ok(()) => { self.log(format!("removed directory {p}")); self.refresh_files(); }, Err(e) => self.log(format!("rmdir: {e}")) } }
            }
            "mv" => {
                let (from, to) = arg.split_once(char::is_whitespace).unwrap_or((arg, ""));
                let to = to.trim();
                if from.is_empty() || to.is_empty() { self.log("usage: mv <source> <destination>"); }
                else { let a = self.resolve_path(from); let b = self.resolve_path(to); match self.fs.rename(&a, &b, &self.creds) {
                    Ok(()) => { self.log(format!("moved {a} -> {b}")); self.refresh_files(); }, Err(e) => self.log(format!("mv: {e}")) } }
            }
            "stat" => {
                if arg.is_empty() { self.log("usage: stat <path>"); }
                else { let p = self.resolve_path(arg); match self.fs.stat(&p, &self.creds) {
                    Ok(m) => self.log(format!("{} {:?} {} bytes owner={} group={} mode={:03o}", p, m.kind, m.size, m.owner, m.group_name, m.permissions.bits())), Err(e) => self.log(format!("stat: {e}")) } }
            }
            "mounts" => match self.fs.list_mounts() {
                Ok(items) if items.is_empty() => self.log("No virtual mounts are configured."),
                Ok(items) => for m in items { self.log(format!("{} => {}  read_only={} quota={:?}", m.mount_point, m.name, m.read_only, m.quota_bytes)); },
                Err(e) => self.log(format!("mounts: {e}")),
            },
            "check" => match self.fs.check_integrity() {
                Ok(r) => self.log(format!("CogFS integrity: {} missing, {} orphan, {} foreign-key violations", r.missing_objects.len(), r.orphan_objects.len(), r.foreign_key_violations)),
                Err(e) => self.log(format!("check: {e}")),
            },
            "clear" => self.output.clear(),
            "about" => {
                self.log("Cogdesk Home 0.7 — phone-first Rust terminal workspace running on CogFS.");
                self.log(format!("Platform: {}", platform_label()));
                self.log(format!("Data root: {}", self.fs.root_path().display()));
                self.log("This is a Cogdesk environment process, not an Android launcher or standalone Android APK.");
            }
            "home" => { self.open_dir(HOME.into()); self.switch_app(0); }
            "apps" => self.log("Applications: home, files, shell, storage, settings, system-info. Use open <app> or press 6 for the launcher."),
            "open" => {
                let target = arg.to_ascii_lowercase();
                let page = match target.as_str() { "home" => Some(0), "files" => Some(1), "shell" | "cogshell" => Some(2), "storage" => Some(3), "settings" => Some(4), "apps" | "launcher" => Some(5), "system-info" | "system" | "info" => Some(6), _ => None };
                match page { Some(index) => { self.switch_app(index); self.log(format!("launched {target}")); }, None => self.log("usage: open home|files|shell|storage|settings|apps|system-info") }
            }
            "exit" | "quit" => self.notice = "Use Q to leave Cogdesk.".into(),
            other => self.log(format!("{other}: command not found (CogShell is an internal command set; host shell is not invoked)")),
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn writes_reads_and_moves_files() {
        let dir = tempfile::tempdir().unwrap();
        let mut desktop = crate::boot::boot(dir.path().into()).unwrap();
        desktop.run_command("write ~/a.txt hello");
        desktop.run_command("mv a.txt b.txt");
        desktop.run_command("cat b.txt");
        assert_eq!(desktop.output.last().unwrap(), "hello");
    }

    #[test]
    fn touch_does_not_truncate_existing_files() {
        let dir = tempfile::tempdir().unwrap();
        let mut desktop = crate::boot::boot(dir.path().into()).unwrap();
        desktop.run_command("write keep.txt original content");
        desktop.run_command("touch keep.txt");
        desktop.run_command("cat keep.txt");
        assert_eq!(desktop.output.last().unwrap(), "original content");
    }

    #[test]
    fn launcher_commands_switch_to_requested_app() {
        let dir = tempfile::tempdir().unwrap();
        let mut desktop = crate::boot::boot(dir.path().into()).unwrap();
        desktop.run_command("open files");
        assert_eq!(desktop.active_app, 1);
        desktop.run_command("open apps");
        assert_eq!(desktop.active_app, 5);
    }

    #[test]
    fn commands_accept_repeated_whitespace() {
        let dir = tempfile::tempdir().unwrap();
        let mut desktop = crate::boot::boot(dir.path().into()).unwrap();
        desktop.run_command("write   spaced.txt   hello from Cogdesk");
        desktop.run_command("cat\tspaced.txt");
        assert_eq!(desktop.output.last().unwrap(), "hello from Cogdesk");
    }
}
