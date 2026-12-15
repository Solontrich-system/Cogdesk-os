//! Session state shared by the shell, input handling and screens.

use std::{env, fs, path::PathBuf};

use cogfs::{CogFs, Credentials, FileMetadata};

use crate::paths::{self, HOME};

pub struct Desktop {
    pub fs: CogFs,
    pub creds: Credentials,
    pub cwd: String,
    pub files: Vec<FileMetadata>,
    pub selected: usize,
    pub command: String,
    pub command_mode: bool,
    pub output: Vec<String>,
    pub notice: String,
    pub active_app: usize,
    pub show_help: bool,
    pub history: Vec<String>,
    pub history_pos: Option<usize>,
    pub show_hidden: bool,
    pub show_sizes: bool,
    pub launcher_selected: usize,
    pub active_theme: usize,
    pub theme_selected: usize,
    settings_path: PathBuf,
    pub settings_status: String,
}

impl Desktop {
    pub fn new(fs: CogFs, creds: Credentials) -> Self {
        let mounted = format!("[boot] CogFS mounted at {}", fs.root_path().display());
        let settings_path = fs.root_path().join("cogdesk.conf");
        let (show_hidden, show_sizes, active_theme) = Self::load_preferences(&settings_path);
        let mut desktop = Self {
            fs, creds, cwd: HOME.into(), files: Vec::new(), selected: 0,
            command: String::new(), command_mode: false,
            output: vec![mounted, "CogShell session ready. Type 'help' for commands.".into()],
            notice: String::new(),
            active_app: 0, show_help: false, history: Vec::new(), history_pos: None,
            show_hidden, show_sizes, launcher_selected: 0, active_theme, theme_selected: active_theme,
            settings_path, settings_status: "Preferences loaded".into(),
        };
        desktop.refresh_files();
        desktop
    }

    pub fn refresh_files(&mut self) {
        match self.fs.list_dir(&self.cwd, &self.creds) {
            Ok(mut files) => {
                if !self.show_hidden { files.retain(|item| !item.name.starts_with('.')); }
                files.sort_by(|a, b| (a.kind != cogfs::EntryKind::Directory).cmp(&(b.kind != cogfs::EntryKind::Directory)).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase())));
                self.files = files; self.selected = self.selected.min(self.files.len().saturating_sub(1));
            }
            Err(e) => { self.files.clear(); self.selected = 0; self.notice = format!("Cannot read {}: {e}", self.cwd); }
        }
    }

    /// Changes directory and moves the selection back to the first entry.
    pub fn open_dir(&mut self, path: String) {
        self.cwd = path;
        self.selected = 0;
        self.notice.clear();
        self.refresh_files();
    }

    /// Appends output, one entry per line, keeping the newest 200.
    pub fn log(&mut self, text: impl Into<String>) {
        for line in text.into().lines() {
            self.output.push(line.replace('\t', "    ").chars().filter(|c| !c.is_control()).collect());
        }
        let excess = self.output.len().saturating_sub(200);
        self.output.drain(..excess);
    }

    fn load_preferences(path: &std::path::Path) -> (bool, bool, usize) {
        let Ok(contents) = fs::read_to_string(path) else { return (false, true, 0); };
        let mut hidden = false;
        let mut sizes = true;
        let mut theme = 0usize;
        for line in contents.lines() {
            let Some((key, value)) = line.split_once('=') else { continue; };
            match key.trim() {
                "show_hidden" => hidden = value.trim() == "true",
                "show_sizes" => sizes = value.trim() != "false",
                "theme" => theme = crate::theme::Theme::index_by_name(value.trim()),
                _ => {}
            }
        }
        (hidden, sizes, theme)
    }

    pub fn save_preferences(&mut self) {
        let contents = format!("show_hidden={}\nshow_sizes={}\ntheme={}\n", self.show_hidden, self.show_sizes, self.theme().name);
        match fs::write(&self.settings_path, contents) {
            Ok(()) => self.settings_status = "Preferences saved".into(),
            Err(error) => self.settings_status = format!("Could not save preferences: {error}"),
        }
    }

    pub fn theme(&self) -> crate::theme::Theme { crate::theme::Theme::by_index(self.active_theme) }

    pub fn apply_selected_theme(&mut self) {
        self.active_theme = self.theme_selected.min(crate::theme::THEMES.len() - 1);
        self.save_preferences();
        self.notice = format!("Theme applied: {}", self.theme().name);
    }

    pub fn begin_command(&mut self, initial: impl Into<String>) {
        self.switch_app(2);
        self.command = initial.into();
        self.command_mode = true;
    }

    pub fn switch_app(&mut self, app: usize) {
        self.active_app = app.min(7);
        self.notice.clear();
    }

    pub fn resolve_path(&self, path: &str) -> String {
        paths::resolve(&self.cwd, path)
    }
}

pub fn platform_label() -> &'static str {
    if cfg!(target_os = "android") {
        if env::var_os("TERMUX_VERSION").is_some() { "Android / Termux" } else { "Android" }
    } else if cfg!(target_os = "linux") {
        "Linux"
    } else if cfg!(target_os = "windows") {
        "Windows"
    } else if cfg!(target_os = "macos") {
        "macOS"
    } else {
        "Unknown platform"
    }
}

#[cfg(test)]
mod preference_tests {
    use super::*;

    #[test]
    fn preferences_round_trip_and_ignore_unknown_keys() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("cogdesk.conf");
        fs::write(&path, "show_hidden=true\nunknown=value\nshow_sizes=false\n").unwrap();
        assert_eq!(Desktop::load_preferences(&path), (true, false, 0));
    }


    #[test]
    fn rustio_is_the_default_theme_and_theme_choice_persists() {
        let dir = tempfile::tempdir().unwrap();
        let mut desktop = crate::boot::boot(dir.path().into()).unwrap();
        assert_eq!(desktop.theme().name, "Rustio");
        desktop.theme_selected = crate::theme::Theme::index_by_name("Forest");
        desktop.apply_selected_theme();
        drop(desktop);
        let restored = crate::boot::boot(dir.path().into()).unwrap();
        assert_eq!(restored.theme().name, "Forest");
    }

    #[test]
    fn preferences_survive_a_new_desktop_session() {
        let dir = tempfile::tempdir().unwrap();
        let mut desktop = crate::boot::boot(dir.path().into()).unwrap();
        desktop.show_hidden = true;
        desktop.show_sizes = false;
        desktop.save_preferences();
        drop(desktop);

        let restored = crate::boot::boot(dir.path().into()).unwrap();
        assert!(restored.show_hidden);
        assert!(!restored.show_sizes);
    }
}
