//! Rust-native graphical shell for Cogdesk OS.

use eframe::egui;

const PAGES: [&str; 8] = [
    "Home", "Files", "CogShell", "Storage", "Settings", "Apps", "System", "Themes",
];

pub struct CogdeskMobile {
    page: usize,
    command: String,
    output: Vec<String>,
    selected_theme: usize,
}

impl Default for CogdeskMobile {
    fn default() -> Self {
        Self {
            page: 0,
            command: String::new(),
            output: vec![
                "Cogdesk graphical shell started.".into(),
                "CogFS integration is the next implementation stage.".into(),
            ],
            selected_theme: 0,
        }
    }
}

impl CogdeskMobile {
    fn navigation(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            for (index, label) in PAGES.iter().enumerate() {
                if ui.selectable_label(self.page == index, *label).clicked() {
                    self.page = index;
                }
            }
        });
    }

    fn home(&mut self, ui: &mut egui::Ui) {
        ui.heading("Welcome to Cogdesk");
        ui.label("A Rust-powered desktop experience for your Android phone.");
        ui.add_space(12.0);
        egui::Grid::new("home_tiles")
            .num_columns(2)
            .spacing([10.0, 10.0])
            .show(ui, |ui| {
                for (index, title) in [
                    "CogFS File Manager", "CogShell",
                    "Storage Overview", "Applications",
                    "System Information", "Rustio Themes",
                ].iter().enumerate() {
                    egui::Frame::group(ui.style()).show(ui, |ui| {
                        ui.set_min_width(125.0);
                        ui.heading(title.to_string());
                        ui.label(match index {
                            0 => "Browse your virtual files",
                            1 => "Run CogFS commands",
                            2 => "Review virtual storage",
                            3 => "Open Cogdesk tools",
                            4 => "View device details",
                            _ => "Personalise your workspace",
                        });
                        if ui.button("Open").clicked() {
                            self.page = [1, 2, 3, 5, 6, 7][index];
                        }
                    });
                    if index % 2 == 1 { ui.end_row(); }
                }
            });
    }

    fn page_content(&mut self, ui: &mut egui::Ui) {
        match self.page {
            0 => self.home(ui),
            1 => {
                ui.heading("CogFS File Manager");
                ui.label("Your virtual folders will appear here.");
                ui.label("Documents  ·  Downloads  ·  Pictures");
            }
            2 => {
                ui.heading("CogShell");
                ui.label("CogFS command console");
                ui.horizontal(|ui| {
                    ui.text_edit_singleline(&mut self.command);
                    if ui.button("Run").clicked() && !self.command.trim().is_empty() {
                        self.output.push(format!("> {}", self.command.trim()));
                        self.output.push("Command execution awaits CogFS wiring.".into());
                        self.command.clear();
                    }
                });
                egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                    for line in &self.output { ui.monospace(line); }
                });
            }
            3 => {
                ui.heading("Storage");
                ui.label("CogFS storage dashboard");
                ui.label("Storage metrics connect to the CogFS backend next.");
            }
            4 => {
                ui.heading("Settings");
                ui.label("Cogdesk preferences");
                ui.label("Touch-first navigation is active.");
            }
            5 => {
                ui.heading("Applications");
                ui.label("Cogdesk application launcher");
                for app in ["Files", "CogShell", "Storage", "System Information", "Themes"] {
                    if ui.button(app).clicked() {
                        self.page = match app {
                            "Files" => 1, "CogShell" => 2, "Storage" => 3,
                            "System Information" => 6, _ => 7,
                        };
                    }
                }
            }
            6 => {
                ui.heading("System Information");
                ui.label(format!("Operating system: {}", std::env::consts::OS));
                ui.label(format!("Architecture: {}", std::env::consts::ARCH));
                ui.label("Additional Android details require platform integration.");
            }
            _ => {
                ui.heading("Rustio Theme Manager");
                for (index, name) in ["Rustio", "Midnight", "Forest", "Violet"].iter().enumerate() {
                    if ui.selectable_label(self.selected_theme == index, *name).clicked() {
                        self.selected_theme = index;
                    }
                }
                ui.label(format!("Selected theme: {}", ["Rustio", "Midnight", "Forest", "Violet"][self.selected_theme]));
            }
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
            ui.horizontal(|ui| {
                ui.label("Cogdesk OS");
                ui.separator();
                ui.label(PAGES[self.page]);
            });
        });
    }
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: winit::platform::android::activity::AndroidApp) {
    android_logger::init_once(
        android_logger::Config::default().with_max_level(log::LevelFilter::Info),
    );
    let options = eframe::NativeOptions {
        android_app: Some(app),
        ..Default::default()
    };
    eframe::run_native(
        "Cogdesk",
        options,
        Box::new(|_cc| Ok(Box::new(CogdeskMobile::default()))),
    )
    .expect("Cogdesk Android startup failed");
}
