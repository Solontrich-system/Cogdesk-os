//! Desktop preview entry point for the mobile GUI.

fn main() -> eframe::Result {
    eframe::run_native(
        "Cogdesk",
        eframe::NativeOptions::default(),
        Box::new(|_cc| Ok(Box::new(cogdesk_mobile::CogdeskMobile::default()))),
    )
}
