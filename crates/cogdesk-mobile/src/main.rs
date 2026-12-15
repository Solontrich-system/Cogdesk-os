//! Desktop preview entry point for the Android GUI.
fn main() -> eframe::Result {
    let desktop = cogdesk::boot::boot(cogdesk::boot::data_root()).expect("Cogdesk CogFS startup failed");
    eframe::run_native(
        "Cogdesk",
        eframe::NativeOptions::default(),
        Box::new(move |_cc| Ok(Box::new(cogdesk_mobile::CogdeskMobile::new(desktop)))),
    )
}
