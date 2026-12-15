//! Cogdesk OS terminal entry point.
mod input;
mod tui;
mod ui;

use cogdesk::{boot, desktop, paths, system_info, theme};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut desktop = boot::boot(boot::data_root())?;
    tui::run(&mut desktop)?;
    Ok(())
}
