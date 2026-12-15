//! Browser preview of the Cogdesk desktop interface.
//! This preview uses sample data. It does not access Android or CogFS storage.

use eframe::egui;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsCast;

const PAGES: [&str; 8] = ["Home", "Files", "CogShell", "Storage", "Settings", "Apps", "System", "Themes"];
const THEMES: [&str; 4] = ["Rustio", "Midnight", "Forest", "Violet"];
const THEME_COLORS: [egui::Color32; 4] = [
    egui::Color32::from_rgb(32, 46, 64),
    egui::Color32::from_rgb(24, 28, 42),
    egui::Color32::from_rgb(28, 48, 40),
    egui::Color32::from_rgb(48, 35, 62),
];

struct PreviewApp {
    page: usize,
    command: String,
    output: Vec<String>,
    new_file: String,
    files: Vec<String>,
    show_hidden: bool,
    show_sizes: bool,
    theme: usize,
}

impl Default for PreviewApp {
    fn default() -> Self {
        Self {
            page: 0,
            command: String::new(),
            output: vec!["CogShell preview ready.".into(), "Type help to list demo commands.".into()],
            new_file: String::new(),
            files: vec!["Documents".into(), "Downloads".into(), "welcome.txt".into(), "readme.md".into(), ".config".into()],
            show_hidden: false,
            show_sizes: true,
            theme: 0,
        }
    }
}

impl PreviewApp {
    fn visible_files(&self) -> Vec<&String> {
        self.files.iter().filter(|name| self.show_hidden || !name.starts_with('.')).collect()
    }

    fn nav(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            for (i, page) in PAGES.iter().enumerate() {
                if ui.selectable_label(self.page == i, *page).clicked() { self.page = i; }
            }
        });
    }

    fn page(&mut self, ui: &mut egui::Ui) {
        match self.page {
            0 => {
                ui.heading("Welcome to Cogdesk");
                ui.label("A Rust-powered desktop experience.");
                ui.label("Browser preview mode · Sample data");
                ui.add_space(12.0);
                egui::Grid::new("tiles").num_columns(2).show(ui, |ui| {
                    for (i, name) in ["CogFS File Manager", "CogShell", "Storage Overview", "Applications", "System Information", "Rustio Themes"].iter().enumerate() {
                        egui::Frame::group(ui.style()).show(ui, |ui| {
                            ui.set_min_width(180.0);
                            ui.heading(*name);
                            ui.label("Open this workspace tool.");
                            if ui.button("Open").clicked() { self.page = [1,2,3,5,6,7][i]; }
                        });
                        if i % 2 == 1 { ui.end_row(); }
                    }
                });
            }
            1 => {
                ui.heading("CogFS File Manager · Demo");
                ui.label("Sample files only. Changes stay in this browser session.");
                ui.horizontal(|ui| {
                    ui.text_edit_singleline(&mut self.new_file);
                    if ui.button("Create sample file").clicked() && !self.new_file.trim().is_empty() {
                        let name = self.new_file.trim().to_string();
                        if !self.files.iter().any(|existing| existing == &name) {
                            self.files.push(name);
                        }
                        self.new_file.clear();
                    }
                });
                let files = self.visible_files();
                for file in files {
                    let size = file.len() * 128;
                    if self.show_sizes { ui.label(format!("▣  {file}    {size} bytes")); }
                    else { ui.label(format!("▣  {file}")); }
                }
                ui.label(format!("{} visible entries", self.visible_files().len()));
            }
            2 => {
                ui.heading("CogShell · Demo");
                ui.label("Commands run in this preview only.");
                ui.horizontal(|ui| {
                    ui.text_edit_singleline(&mut self.command);
                    if ui.button("Run").clicked() {
                        let cmd = self.command.trim().to_string();
                        let result = match cmd.as_str() {
                            "help" => "Commands: help, ls, pwd, clear, whoami".to_string(),
                            "ls" => self.visible_files().into_iter().map(|name| name.as_str()).collect::<Vec<_>>().join("   "),
                            "pwd" => "/home/cogdesk".into(),
                            "whoami" => "cogdesk".into(),
                            "clear" => { self.output.clear(); String::new() },
                            "" => String::new(),
                            _ => format!("Unknown demo command: {cmd}"),
                        };
                        if !result.is_empty() { self.output.push(format!("> {cmd}\n{result}")); }
                        self.command.clear();
                    }
                });
                egui::ScrollArea::vertical().stick_to_bottom(true).show(ui, |ui| {
                    for line in &self.output { ui.monospace(line); }
                });
            }
            3 => {
                ui.heading("CogFS Storage");
                ui.label("Virtual volume: CogFS");
                ui.label("Mount: /home");
                ui.label("Mode: Read and write (simulated)");
                ui.label("Integrity: Preview mode");
                ui.label(format!("Sample entries: {}", self.files.len()));
            }
            4 => {
                ui.heading("Settings");
                ui.checkbox(&mut self.show_hidden, "Show hidden files");
                ui.checkbox(&mut self.show_sizes, "Show file sizes");
                ui.label("Hidden files and file sizes update in Files and CogShell.");
                ui.label("Settings apply to this preview session.");
            }
            5 => {
                ui.heading("Applications");
                for (i, app) in ["Home", "Files", "CogShell", "Storage", "Settings", "System", "Themes"].iter().enumerate() {
                    if ui.button(*app).clicked() { self.page = [0,1,2,3,4,6,7][i]; }
                }
            }
            6 => {
                ui.heading("System Information");
                ui.label("Platform: Browser preview");
                ui.label("Architecture: WebAssembly");
                ui.label("Runtime: Rust + egui");
            }
            _ => {
                ui.heading("Theme Manager");
                for (i, name) in THEMES.iter().enumerate() {
                    ui.radio_value(&mut self.theme, i, *name);
                }
                ui.label(format!("Active theme: {}", THEMES[self.theme]));
                ui.label("Theme colors apply across the workspace immediately.");
            }
        }
    }
}

impl eframe::App for PreviewApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let background = THEME_COLORS[self.theme];
        let visuals = ui.visuals_mut();
        visuals.panel_fill = background;
        visuals.window_fill = background;
        visuals.extreme_bg_color = egui::Color32::from_rgb(
            background.r().saturating_sub(12),
            background.g().saturating_sub(12),
            background.b().saturating_sub(12),
        );
        visuals.selection.bg_fill = egui::Color32::from_rgb(70, 125, 180);
        ui.vertical(|ui| {
            ui.heading("◈ COGDESK");
            ui.label(format!("Workspace theme: {}", THEMES[self.theme]));
            self.nav(ui);
            ui.separator();
            egui::ScrollArea::vertical().show(ui, |ui| self.page(ui));
            ui.separator();
            ui.horizontal(|ui| {
                ui.label("Cogdesk OS");
                ui.separator();
                ui.label(PAGES[self.page]);
                ui.separator();
                ui.label("Browser demo · Sample data");
            });
        });
    }
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub async fn start() -> Result<(), wasm_bindgen::JsValue> {
    let window = web_sys::window().ok_or_else(|| wasm_bindgen::JsValue::from_str("No browser window"))?;
    let document = window.document().ok_or_else(|| wasm_bindgen::JsValue::from_str("No browser document"))?;
    let canvas = document.get_element_by_id("cogdesk_canvas")
        .ok_or_else(|| wasm_bindgen::JsValue::from_str("Canvas not found"))?
        .dyn_into::<web_sys::HtmlCanvasElement>()?;
    eframe::WebRunner::new()
        .start(canvas, eframe::WebOptions::default(), Box::new(|_| Ok(Box::new(PreviewApp::default()))))
        .await
}
