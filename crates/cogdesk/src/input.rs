//! Keyboard handling.

use cogfs::EntryKind;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use ratatui::layout::Rect;

use crate::{desktop::Desktop, paths::HOME};

/// Applies one key press. Returns `true` when Cogdesk should quit.
pub fn handle_key(app: &mut Desktop, key: KeyEvent) -> bool {
    if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
        return true;
    }
    if app.command_mode {
        match key.code {
            KeyCode::Esc => { app.command_mode = false; app.command.clear(); }
            KeyCode::Enter => { let command = std::mem::take(&mut app.command); app.command_mode = false; app.run_command(&command); }
            KeyCode::Backspace => { app.command.pop(); }
            KeyCode::Char(c) if !key.modifiers.contains(KeyModifiers::CONTROL) => app.command.push(c),
                KeyCode::Up => {
                if !app.history.is_empty() {
                    let next = app.history_pos.map(|i| i.saturating_sub(1)).unwrap_or(app.history.len() - 1);
                    app.history_pos = Some(next); app.command = app.history[next].clone();
                }
            }
            KeyCode::Down => {
                if let Some(i) = app.history_pos {
                    if i + 1 < app.history.len() { app.history_pos = Some(i + 1); app.command = app.history[i + 1].clone(); }
                    else { app.history_pos = None; app.command.clear(); }
                }
            }
            _ => {}
        }
        return false;
    }
    match key.code {
        KeyCode::Char('q') if key.modifiers.is_empty() => return true,
        KeyCode::Esc if app.show_help => app.show_help = false,
        KeyCode::Esc => app.switch_app(0),
        KeyCode::Char('1') => app.switch_app(0),
        KeyCode::Char('2') => app.switch_app(1),
        KeyCode::Char('3') => app.switch_app(2),
        KeyCode::Char('4') => app.switch_app(3),
        KeyCode::Char('5') => app.switch_app(4),
        KeyCode::Char('6') => app.switch_app(5),
        KeyCode::Char('7') => app.switch_app(6),
        KeyCode::Char('8') => app.switch_app(7),
        KeyCode::Char(':') => { app.switch_app(2); app.command_mode = true; app.command.clear(); }
        KeyCode::Char('h') => { app.open_dir(HOME.into()); app.switch_app(0); }
        KeyCode::Char('f') => app.switch_app(1),
        KeyCode::Char('t') => app.switch_app(2),
        KeyCode::Char('s') => app.switch_app(3),
        KeyCode::Char('g') => app.switch_app(4),
        KeyCode::Char('a') => app.switch_app(5),
        KeyCode::Char('i') => app.switch_app(6),
        KeyCode::Char('y') => app.switch_app(7),
        KeyCode::Char('?') => app.show_help = !app.show_help,
        KeyCode::Tab => app.switch_app((app.active_app + 1) % 8),
        KeyCode::BackTab => app.switch_app((app.active_app + 7) % 8),
        KeyCode::Char('v') if app.active_app == 4 => { app.show_hidden = !app.show_hidden; app.save_preferences(); app.refresh_files(); app.notice = format!("Hidden files {} · {}", if app.show_hidden { "shown" } else { "hidden" }, app.settings_status); }
        KeyCode::Char('z') if app.active_app == 4 => { app.show_sizes = !app.show_sizes; app.save_preferences(); app.notice = format!("File sizes {} · {}", if app.show_sizes { "shown" } else { "hidden" }, app.settings_status); }
        KeyCode::Enter if app.active_app == 7 => app.apply_selected_theme(),
        KeyCode::Enter if app.active_app == 5 => {
            let launch = [0usize, 1, 2, 3, 4, 6, 7][app.launcher_selected.min(6)];
            app.switch_app(launch);
        }
        KeyCode::Char('n') if app.active_app == 1 => app.begin_command("touch "),
        KeyCode::Char('m') if app.active_app == 1 => app.begin_command("mkdir "),
        KeyCode::Char('r') if app.active_app == 1 => {
            if let Some(name) = app.files.get(app.selected).map(|item| item.name.clone()) {
                app.begin_command(format!("mv {name} "));
            }
        }
        KeyCode::Char('d') if app.active_app == 1 => {
            if let Some(name) = app.files.get(app.selected).map(|item| item.name.clone()) {
                app.begin_command(format!("rm {name}"));
            }
        }
        KeyCode::Up if app.active_app == 1 => app.selected = app.selected.saturating_sub(1),
        KeyCode::Up if app.active_app == 5 => app.launcher_selected = app.launcher_selected.saturating_sub(1),
        KeyCode::Up if app.active_app == 7 => app.theme_selected = app.theme_selected.saturating_sub(1),
        KeyCode::Down if app.active_app == 1 => app.selected = (app.selected + 1).min(app.files.len().saturating_sub(1)),
        KeyCode::Down if app.active_app == 5 => app.launcher_selected = (app.launcher_selected + 1).min(6),
        KeyCode::Enter if app.active_app == 1 => {
            if let Some(item) = app.files.get(app.selected) {
                if item.kind == EntryKind::Directory {
                    let next = if app.cwd == "/" { format!("/{}", item.name) } else { format!("{}/{}", app.cwd, item.name) };
                    app.open_dir(next);
                } else { app.notice = format!("Selected file: {}. Press p to preview.", item.name); }
            }
        }
        KeyCode::Char('p') if app.active_app == 1 => {
            if let Some(item) = app.files.get(app.selected) {
                if item.kind == EntryKind::File {
                    let path = if app.cwd == "/" { format!("/{}", item.name) } else { format!("{}/{}", app.cwd, item.name) };
                    match app.fs.read_file(&path, &app.creds) {
                        Ok(bytes) => { app.log(format!("--- {path} ---\n{}", String::from_utf8_lossy(&bytes))); app.switch_app(2); }
                        Err(e) => app.notice = format!("Preview failed: {e}"),
                    }
                }
            }
        }
        KeyCode::Backspace if app.active_app == 1 && app.cwd != "/" => {
            app.open_dir(app.resolve_path(".."));
        }
        _ => {}
    }
    false
}


/// Handles a tap/mouse click reported by the terminal emulator.
/// Coordinates are terminal-cell coordinates, not pixel coordinates.
pub fn handle_mouse(app: &mut Desktop, mouse: MouseEvent, size: Rect) {
    if mouse.kind != MouseEventKind::Down(MouseButton::Left) || app.command_mode || app.show_help {
        return;
    }
    let x = mouse.column;
    let y = mouse.row;
    if size.width == 0 || size.height == 0 || x >= size.width || y >= size.height {
        return;
    }

    let short_screen = size.height < 16;
    let top_height = if short_screen { 1 } else { 2 };
    let bottom_height = if short_screen { 2 } else { 3 };
    let bottom_y = size.height.saturating_sub(bottom_height);

    // Eight large, equal-width touch targets in the bottom navigation.
    if y >= bottom_y.saturating_add(1) && y < size.height {
        let index = ((u32::from(x) * 8) / u32::from(size.width.max(1))) as usize;
        app.switch_app(index.min(7));
        return;
    }

    let content_top: u16 = top_height;
    match app.active_app {
        1 => {
            // File list starts below the three-row path/header and its border.
            let list_top = content_top.saturating_add(4);
            if y >= list_top {
                let index = usize::from(y - list_top);
                if let Some(item) = app.files.get(index).cloned() {
                    app.selected = index;
                    if item.kind == EntryKind::Directory {
                        let next = if app.cwd == "/" { format!("/{}", item.name) } else { format!("{}/{}", app.cwd, item.name) };
                        app.open_dir(next);
                    } else {
                        app.notice = format!("Selected file: {}", item.name);
                    }
                }
            }
        }
        5 => {
            let index = usize::from(y.saturating_sub(content_top + 1) / 2);
            if index < 7 {
                app.launcher_selected = index;
                let launch = [0usize, 1, 2, 3, 4, 6, 7][index];
                app.switch_app(launch);
            }
        }
        7 => {
            let index = usize::from(y.saturating_sub(content_top + 5) / 2);
            if index < crate::theme::THEMES.len() {
                app.theme_selected = index;
                app.apply_selected_theme();
            }
        }
        _ => {}
    }
}
