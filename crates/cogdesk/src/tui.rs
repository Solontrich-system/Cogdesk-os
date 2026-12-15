//! Terminal setup and the event loop.

use std::io::{self, stdout};

use crossterm::{execute, event::{DisableMouseCapture, EnableMouseCapture}};

use crossterm::event::{self, Event, KeyEventKind};

use crate::{desktop::Desktop, input, ui};

pub fn run(app: &mut Desktop) -> io::Result<()> {
    // Also installs a panic hook that restores the terminal.
    let mut terminal = ratatui::try_init()?;
    // Termux may report touch taps as terminal mouse clicks when mouse reporting is enabled.
    execute!(stdout(), EnableMouseCapture)?;
    let result = (|| loop {
        terminal.draw(|frame| ui::draw(frame, app))?;
        // Block until something happens: no idle redraws or battery drain.
        match event::read()? {
            Event::Key(key) => {
                if key.kind == KeyEventKind::Press && input::handle_key(app, key) { return Ok(()); }
            }
            Event::Mouse(mouse) => input::handle_mouse(app, mouse, ratatui::layout::Rect::new(0, 0, terminal.size()?.width, terminal.size()?.height)),
            _ => {}
        }
    })();
    let _ = execute!(stdout(), DisableMouseCapture);
    ratatui::restore();
    result
}
