//! Screen layout and theme.

mod pages;

use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph, Wrap},
    Frame,
};

use crate::desktop::Desktop;
use pages::{draw_apps, draw_files, draw_home, draw_settings, draw_storage, draw_system_info, draw_terminal, draw_theme_manager};


pub fn draw(f: &mut Frame, app: &Desktop) {
    let size = f.area();
    let theme = app.theme();
    f.render_widget(Block::default().style(Style::default().bg(theme.bg)), size);

    // Cogdesk is designed for a portrait phone first. The app view fills the
    // screen; navigation lives at the bottom instead of in a desktop sidebar.
    let short_screen = size.height < 16;
    let top_height = if short_screen { 1 } else { 2 };
    let bottom_height = if short_screen { 2 } else { 3 };
    let outer = Layout::default().direction(Direction::Vertical)
        .constraints([Constraint::Length(top_height), Constraint::Min(3), Constraint::Length(bottom_height)]).split(size);
    draw_top(f, outer[0], app);
    match app.active_app {
        1 => draw_files(f, outer[1], app),
        2 => draw_terminal(f, outer[1], app),
        3 => draw_storage(f, outer[1], app),
        4 => draw_settings(f, outer[1], app),
        5 => draw_apps(f, outer[1], app),
        6 => draw_system_info(f, outer[1], app),
        7 => draw_theme_manager(f, outer[1], app),
        _ => draw_home(f, outer[1], app),
    }
    draw_bottom(f, outer[2], app);
    if app.command_mode { draw_command(f, size, app); }
    if app.show_help { draw_help(f, size, app); }
}


fn draw_top(f: &mut Frame, area: Rect, app: &Desktop) {
    let theme = app.theme();
    let section = ["HOME", "FILES", "COGSHELL", "STORAGE", "SETTINGS", "APPS", "SYSTEM INFO", "THEMES"].get(app.active_app).copied().unwrap_or("HOME");
    let title_line = Line::from(vec![
        Span::styled(" ◈ COGDESK ", Style::default().fg(Color::White).add_modifier(Modifier::BOLD)),
        Span::styled("/ ", Style::default().fg(theme.muted)),
        Span::styled(section, Style::default().fg(theme.accent).add_modifier(Modifier::BOLD)),
    ]);
    let title = if area.height > 1 {
        Paragraph::new(title_line).block(Block::default().borders(Borders::BOTTOM).border_style(Style::default().fg(theme.accent))).style(Style::default().bg(theme.panel))
    } else { Paragraph::new(title_line).style(Style::default().bg(theme.panel)) };
    f.render_widget(title, area);
}

fn draw_bottom(f: &mut Frame, area: Rect, app: &Desktop) {
    let theme = app.theme();
    let labels = ["Home", "Files", "Shell", "Data", "Set", "Apps", "Info", "Themes"];
    let mut nav = Vec::new();
    for (index, label) in labels.iter().enumerate() {
        if index > 0 { nav.push(Span::raw("  ")); }
        let key = match index { 0 => "1", 1 => "2", 2 => "3", 3 => "4", 4 => "5", 5 => "6", 6 => "7", _ => "8" };
        let style = if app.active_app == index {
            Style::default().fg(Color::White).bg(theme.selected).add_modifier(Modifier::BOLD)
        } else { Style::default().fg(theme.muted) };
        nav.push(Span::styled(format!("{}{}", key, label), style));
    }
    let status_line = Line::from(vec![
        Span::styled(" ◈ ", Style::default().fg(theme.accent)),
        Span::styled(if app.notice.is_empty() { format!("{}  ·  {} items", app.cwd, app.files.len()) } else { app.notice.clone() }, Style::default().fg(theme.muted)),
    ]);
    let content = if area.height > 2 { vec![Line::from(nav), status_line] } else { vec![Line::from(nav)] };
    let status = Paragraph::new(content).block(Block::default().borders(Borders::TOP).border_style(Style::default().fg(theme.accent)).style(Style::default().bg(theme.panel))).wrap(Wrap { trim: true });
    f.render_widget(status, area);
}

fn draw_command(f: &mut Frame, size: Rect, app: &Desktop) {
    let theme = app.theme();
    let area = centered(size, 80, 5); f.render_widget(Clear, area);
    let prompt = format!("cogdesk:{}$ {}█", app.cwd, app.command);
    let room = usize::from(area.width.saturating_sub(2));
    let visible: String = prompt.chars().skip(prompt.chars().count().saturating_sub(room)).collect();
    let p = Paragraph::new(visible).style(Style::default().fg(Color::White).bg(theme.bg))
        .block(Block::default().title("  COGDESK COMMAND  ").borders(Borders::ALL).border_style(Style::default().fg(theme.accent)));
    f.render_widget(p, area);
}

fn draw_help(f: &mut Frame, size: Rect, app: &Desktop) {
    let theme = app.theme();
    let area = centered(size, 66, 24); f.render_widget(Clear, area);
    let p = Paragraph::new("Cogdesk phone controls\n\n1–7     Switch apps\n8       Theme Manager\nTab     Next app   Shift+Tab: previous app\n:       Open CogShell command prompt\n↑ / ↓   Select files, launcher apps or themes\nEnter   Open selected item / apply selected theme\np       Preview selected file\nBackspace  Parent directory\n?       Toggle this help\nq       Quit Cogdesk\n\nCogFS commands: help, pwd, ls, cd, mkdir, touch, cat, write, rm, rmdir, mv, stat, mounts, check, clear, home, apps, open\n\nDesigned for a narrow portrait phone terminal. Termux TUI navigation is keyboard-driven; native touch controls require a future graphical front end.")
        .wrap(Wrap { trim: false })
        .style(Style::default().fg(Color::White).bg(theme.panel)).block(Block::default().title("  COGDESK HELP  ").borders(Borders::ALL).border_style(Style::default().fg(theme.accent)));
    f.render_widget(p, area);
}

fn centered(parent: Rect, width: u16, height: u16) -> Rect {
    let w = width.min(parent.width.saturating_sub(2));
    let h = height.min(parent.height.saturating_sub(2));
    Rect { x: parent.x + (parent.width - w) / 2, y: parent.y + (parent.height - h) / 2, width: w, height: h }
}

#[cfg(test)]
mod tests {
    use ratatui::{backend::TestBackend, Terminal};

    #[test]
    fn every_screen_renders_on_small_and_normal_terminals() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = crate::boot::boot(dir.path().into()).unwrap();
        for (width, height) in [(1, 1), (20, 8), (40, 24), (100, 40)] {
            let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
            for page in 0..8 {
                app.active_app = page;
                app.command_mode = page == 2;
                app.show_help = page == 5;
                terminal.draw(|f| super::draw(f, &app)).unwrap();
            }
        }
    }
}
