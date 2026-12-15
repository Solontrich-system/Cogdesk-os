//! Rust-native graphical shell backed by the shared Cogdesk and CogFS services.

use cogdesk::{boot, desktop::Desktop, paths::HOME};
use cogfs::{EntryKind, Permissions};
use eframe::egui;

const PAGES: [&str; 8] = ["Home", "Files", "CogShell", "Storage", "Settings", "Apps", "System", "Themes"];

pub struct CogdeskMobile {
    desktop: Desktop,
    page: usize,
    command: String,
    new_name: String,
    editor: String,
    editing_path: Option<String>,
}

impl CogdeskMobile {
    pub fn new(desktop: Desktop) -> Self {
        Self { desktop, page: 0, command: String::new(), new_name: String::new(), editor: String::new(), editing_path: None }
    }

    fn navigation(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            for (index, label) in PAGES.iter().enumerate() {
                if ui.selectable_label(self.page == index, *label).clicked() {
                    self.page = index;
                    self.desktop.switch_app(index);
                }
            }
        });
    }

    fn home(&mut self, ui: &mut egui::Ui) {
        ui.heading("Welcome to Cogdesk");
        ui.label("A Rust-powered desktop experience for your Android phone.");
        ui.label(format!("Virtual home: {}", self.desktop.cwd));
        ui.add_space(10.0);
        egui::Grid::new("home_tiles").num_columns(2).spacing([10.0, 10.0]).show(ui, |ui| {
            for (index, title) in ["CogFS File Manager", "CogShell", "Storage Overview", "Applications", "System Information", "Rustio Themes"].iter().enumerate() {
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.set_min_width(125.0);
                    ui.heading(*title);
                    ui.label(["Browse virtual files", "Run CogFS commands", "Review virtual mounts", "Open Cogdesk tools", "View device details", "Personalise your workspace"][index]);
                    if ui.button("Open").clicked() { self.page = [1, 2, 3, 5, 6, 7][index]; }
                });
                if index % 2 == 1 { ui.end_row(); }
            }
        });
        ui.label(format!("{} entries in {}", self.desktop.files.len(), self.desktop.cwd));
    }

    fn files(&mut self, ui: &mut egui::Ui) {
        ui.heading("CogFS File Manager");
        ui.horizontal_wrapped(|ui| {
            if ui.button("Home").clicked() { self.desktop.open_dir(HOME.into()); }
            if ui.button("Up").clicked() {
                let parent = self.desktop.resolve_path("..");
                self.desktop.open_dir(parent);
            }
            ui.label(&self.desktop.cwd);
        });
        ui.horizontal(|ui| {
            ui.text_edit_singleline(&mut self.new_name);
            if ui.button("New folder").clicked() && !self.new_name.trim().is_empty() {
                let path = self.desktop.resolve_path(self.new_name.trim());
                match self.desktop.fs.create_dir_all(&path, &self.desktop.creds, Permissions::from_bits(0o755)) {
                    Ok(()) => self.desktop.notice = format!("Created {path}"),
                    Err(e) => self.desktop.notice = format!("Create folder failed: {e}"),
                }
                self.new_name.clear();
                self.desktop.refresh_files();
            }
            if ui.button("New file").clicked() && !self.new_name.trim().is_empty() {
                let path = self.desktop.resolve_path(self.new_name.trim());
                match self.desktop.fs.write_file(&path, b"", &self.desktop.creds, Permissions::from_bits(0o644)) {
                    Ok(()) => self.desktop.notice = format!("Created {path}"),
                    Err(e) => self.desktop.notice = format!("Create file failed: {e}"),
                }
                self.new_name.clear();
                self.desktop.refresh_files();
            }
        });
        let entries = self.desktop.files.clone();
        egui::ScrollArea::vertical().show(ui, |ui| {
            for item in entries {
                ui.horizontal(|ui| {
                    let marker = if item.kind == EntryKind::Directory { "📁" } else { "📄" };
                    if ui.button(format!("{marker} {}", item.name)).clicked() {
                        let path = self.desktop.resolve_path(&item.name);
                        if item.kind == EntryKind::Directory { self.desktop.open_dir(path); }
                        else {
                            match self.desktop.fs.read_file(&path, &self.desktop.creds) {
                                Ok(bytes) => {
                                    self.editor = String::from_utf8_lossy(&bytes).into_owned();
                                    self.editing_path = Some(path);
                                }
                                Err(e) => self.desktop.notice = format!("Read failed: {e}"),
                            }
                        }
                    }
                    ui.label(format!("{} bytes", item.size));
                    if item.kind == EntryKind::File && ui.small_button("Delete").clicked() {
                        let path = self.desktop.resolve_path(&item.name);
                        self.desktop.notice = match self.desktop.fs.remove_file(&path, &self.desktop.creds) {
                            Ok(()) => format!("Deleted {path}"),
                            Err(e) => format!("Delete failed: {e}"),
                        };
                        self.desktop.refresh_files();
                    }
                });
            }
        });
        if let Some(path) = self.editing_path.clone() {
            ui.separator();
            ui.label(format!("Editing {path}"));
            ui.add(egui::TextEdit::multiline(&mut self.editor).desired_rows(8).code_editor());
            if ui.button("Save file").clicked() {
                self.desktop.notice = match self.desktop.fs.write_file(&path, self.editor.as_bytes(), &self.desktop.creds, Permissions::from_bits(0o644)) {
                    Ok(()) => format!("Saved {path}"),
                    Err(e) => format!("Save failed: {e}"),
                };
                self.desktop.refresh_files();
            }
            if ui.button("Close editor").clicked() { self.editing_path = None; self.editor.clear(); }
        }
        if !self.desktop.notice.is_empty() { ui.label(&self.desktop.notice); }
    }

    fn shell(&mut self, ui: &mut egui::Ui) {
        ui.heading("CogShell");
        ui.label("Commands run inside CogFS. The Android host shell stays untouched.");
        ui.horizontal(|ui| {
            ui.text_edit_singleline(&mut self.command);
            if ui.button("Run").clicked() && !self.command.trim().is_empty() {
                let command = std::mem::take(&mut self.command);
                self.desktop.run_command(&command);
            }
        });
        egui::ScrollArea::vertical().max_height(420.0).stick_to_bottom(true).show(ui, |ui| {
            for line in &self.desktop.output { ui.monospace(line); }
        });
    }

    fn storage(&mut self, ui: &mut egui::Ui) {
        ui.heading("CogFS Storage");
        ui.label(format!("Data root: {}", self.desktop.fs.root_path().display()));
        match self.desktop.fs.list_mounts() {
            Ok(mounts) if mounts.is_empty() => { ui.label("No virtual mounts configured."); }
            Ok(mounts) => for mount in mounts {
                ui.group(|ui| {
                    ui.label(format!("{}  →  {}", mount.name, mount.mount_point));
                    ui.label(format!("Used: {} bytes", mount.used_bytes));
                    ui.label(format!("Quota: {}", mount.quota_bytes.map(|v| format!("{v} bytes")).unwrap_or_else(|| "Unlimited".into())));
                    ui.label(if mount.read_only { "Read only" } else { "Read and write" });
                });
            },
            Err(e) => { ui.label(format!("Mount query failed: {e}")); }
        }
        if ui.button("Check filesystem integrity").clicked() {
            self.desktop.notice = match self.desktop.fs.check_integrity() {
                Ok(report) if report.is_clean() => "CogFS integrity check passed.".into(),
                Ok(report) => format!("Integrity issues: {} missing, {} orphan, {} foreign-key violations", report.missing_objects.len(), report.orphan_objects.len(), report.foreign_key_violations),
                Err(e) => format!("Integrity check failed: {e}"),
            };
        }
        ui.label(&self.desktop.notice);
    }

    fn settings(&mut self, ui: &mut egui::Ui) {
        ui.heading("Settings");
        if ui.checkbox(&mut self.desktop.show_hidden, "Show hidden files").changed() { self.desktop.save_preferences(); self.desktop.refresh_files(); }
        if ui.checkbox(&mut self.desktop.show_sizes, "Show file sizes").changed() { self.desktop.save_preferences(); }
        ui.label(&self.desktop.settings_status);
        ui.label("Preferences use Cogdesk's existing config file.");
    }

    fn apps(&mut self, ui: &mut egui::Ui) {
        ui.heading("Applications");
        for (index, app) in ["Home", "Files", "CogShell", "Storage", "Settings", "System", "Themes"].iter().enumerate() {
            if ui.button(*app).clicked() { self.page = [0, 1, 2, 3, 4, 6, 7][index]; }
        }
    }

    fn system(&mut self, ui: &mut egui::Ui) {
        let info = cogdesk::system_info::SystemInfo::collect();
        ui.heading("System Information");
        ui.label(format!("System: {}", info.platform));
        ui.label(format!("Version: {}", info.os_release));
        ui.label(format!("Kernel: {}", info.kernel));
        ui.label(format!("Architecture: {}", info.architecture));
        ui.label(format!("Runtime: {}", cogdesk::desktop::platform_label()));
    }

    fn themes(&mut self, ui: &mut egui::Ui) {
        ui.heading("Theme Manager");
        for (index, theme) in cogdesk::theme::THEMES.iter().enumerate() {
            if ui.selectable_label(self.desktop.theme_selected == index, theme.name).clicked() {
                self.desktop.theme_selected = index;
            }
            ui.label(theme.description);
        }
        if ui.button("Apply theme").clicked() { self.desktop.apply_selected_theme(); }
        ui.label(format!("Active theme: {}", self.desktop.theme().name));
    }

    fn page_content(&mut self, ui: &mut egui::Ui) {
        match self.page {
            0 => self.home(ui), 1 => self.files(ui), 2 => self.shell(ui),
            3 => self.storage(ui), 4 => self.settings(ui), 5 => self.apps(ui),
            6 => self.system(ui), _ => self.themes(ui),
        }
    }
}

impl eframe::App for CogdeskMobile {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("cogdesk_header").show_inside(ui, |ui| {
            ui.heading("◈ COGDESK");
            self.navigation(ui);
        });
        egui::CentralPanel::default().show_inside(ui, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| self.page_content(ui));
        });
        egui::TopBottomPanel::bottom("cogdesk_footer").show_inside(ui, |ui| {
            ui.horizontal(|ui| { ui.label("Cogdesk OS"); ui.separator(); ui.label(PAGES[self.page]); });
        });
    }
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: winit::platform::android::activity::AndroidApp) {
    android_logger::init_once(android_logger::Config::default().with_max_level(log::LevelFilter::Info));
    let desktop = boot::boot(boot::data_root()).expect("Cogdesk CogFS startup failed");
    let options = eframe::NativeOptions { android_app: Some(app), ..Default::default() };
    eframe::run_native("Cogdesk", options, Box::new(move |_cc| Ok(Box::new(CogdeskMobile::new(desktop)))))
        .expect("Cogdesk Android startup failed");
}

#[cfg(not(target_os = "android"))]
fn main() -> eframe::Result<()> {
    let desktop = boot::boot(boot::data_root()).expect("Cogdesk CogFS startup failed");
    eframe::run_native("Cogdesk", eframe::NativeOptions::default(), Box::new(move |_cc| Ok(Box::new(CogdeskMobile::new(desktop)))))
}
