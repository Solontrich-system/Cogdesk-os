//! Cogdesk OS entry point: boot the virtual filesystem, then show the home screen.

mod boot;
mod desktop;
mod input;
mod paths;
mod shell;
mod system_info;
mod tui;
mod theme;
mod ui;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Mount CogFS and prepare the virtual directory tree.
    let mut desktop = boot::boot(boot::data_root())?;
    // 2. Start the terminal UI on the home screen.
    tui::run(&mut desktop)?;
    Ok(())
}
