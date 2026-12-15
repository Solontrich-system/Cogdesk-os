//! Cogdesk workspace screens.

use cogfs::EntryKind;
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph, Wrap},
    Frame,
};

use crate::desktop::{platform_label, Desktop};

pub(super) fn draw_home(f: &mut Frame, area: Rect, app: &Desktop) {
    let theme = app.theme();
    let chunks = Layout::default().direction(Direction::Vertical).margin(1)
        .constraints([Constraint::Length(5), Constraint::Length(3), Constraint::Min(4)]).split(area);
    let hero = Paragraph::new(vec![Line::from(Span::styled("Welcome to Cogdesk", Style::default().fg(Color::White).add_modifier(Modifier::BOLD))), Line::from(Span::styled("A workspace built on your own virtual filesystem.", Style::default().fg(theme.muted)))])
        .block(Block::default().borders(Borders::ALL).title("  HOME  ").border_style(Style::default().fg(theme.accent)).style(Style::default().bg(theme.panel)).padding(ratatui::widgets::Padding::new(1,1,0,0)));
    f.render_widget(hero.wrap(Wrap { trim: true }), chunks[0]);
    let shortcuts = Paragraph::new("[1-8] Apps  [a] Launcher  [:] Shell  [?] Help")
        .style(Style::default().fg(Color::White).bg(theme.selected)).block(Block::default().borders(Borders::ALL).border_style(Style::default().fg(theme.border)));
    f.render_widget(shortcuts, chunks[1]);
    let info = vec![
        Line::from(Span::styled("WORKSPACE", Style::default().fg(theme.accent).add_modifier(Modifier::BOLD))),
        Line::from(format!("  Virtual path: {}", app.cwd)),
        Line::from(format!("  Items here:  {}", app.files.len())),
        Line::from(format!("  Recent commands: {}", app.history.len())),
        Line::from("  Storage:     CogFS metadata + object backend"),
        Line::from(format!("  Platform:    {}", platform_label())),
        Line::from(""),
        Line::from(Span::styled("QUICK START", Style::default().fg(theme.accent).add_modifier(Modifier::BOLD))),
        Line::from("  Use bottom navigation or 6 to open the app launcher."),
        Line::from("  Press : for a CogShell command."),
        Line::from("  Try: help  •  ls  •  mkdir Projects  •  write hello.txt Hello Cogdesk"),
        Line::from(""),
        Line::from(Span::styled("Phone-first Cogdesk environment · not an Android launcher.", Style::default().fg(theme.muted))),
    ];
    f.render_widget(Paragraph::new(info).wrap(Wrap { trim: true }).block(Block::default().borders(Borders::ALL).title("  SYSTEM PANEL  ").border_style(Style::default().fg(theme.border)).style(Style::default().bg(theme.panel))), chunks[2]);
}

pub(super) fn draw_files(f: &mut Frame, area: Rect, app: &Desktop) {
    let theme = app.theme();
    let rows = Layout::default().direction(Direction::Vertical).constraints([Constraint::Length(3), Constraint::Min(4)]).split(area);
    f.render_widget(Paragraph::new(format!("  CogFS  /  {}  •  Enter open  •  n new  •  m folder  •  r rename  •  d delete", app.cwd)).style(Style::default().fg(Color::White).bg(theme.panel)).block(Block::default().borders(Borders::BOTTOM).border_style(Style::default().fg(theme.accent))), rows[0]);
    let items: Vec<ListItem> = app.files.iter().map(|item| {
        let (glyph, color) = if item.kind == EntryKind::Directory { ("▰", theme.accent) } else { ("▤", Color::White) };
        let size = if app.show_sizes { format!("   {} B", item.size) } else { String::new() };
        ListItem::new(Line::from(vec![Span::styled(format!(" {glyph}  "), Style::default().fg(color)), Span::raw(&item.name), Span::styled(size, Style::default().fg(theme.muted))]))
    }).collect();
    let mut state = ListState::default(); if !items.is_empty() { state.select(Some(app.selected)); }
    f.render_stateful_widget(List::new(items).highlight_style(Style::default().bg(theme.selected).fg(Color::White)).block(Block::default().title("  FILES IN COGFS  ").borders(Borders::ALL).border_style(Style::default().fg(theme.border)).style(Style::default().bg(theme.panel))), rows[1], &mut state);
}

pub(super) fn draw_storage(f: &mut Frame, area: Rect, app: &Desktop) {
    let theme = app.theme();
    let mounts = app.fs.list_mounts().unwrap_or_default();
    let integrity = app.fs.check_integrity();
    let mut pending = vec![String::from("/")];
    let mut scanned_dirs = 0usize;
    let mut file_count = 0usize;
    let mut directory_count = 0usize;
    let mut payload_bytes = 0u64;
    while let Some(path) = pending.pop() {
        if scanned_dirs >= 256 { break; }
        scanned_dirs += 1;
        if let Ok(entries) = app.fs.list_dir(&path, &app.creds) {
            for entry in entries {
                if entry.kind == EntryKind::Directory {
                    directory_count += 1;
                    pending.push(if path == "/" { format!("/{}", entry.name) } else { format!("{}/{}", path, entry.name) });
                } else { file_count += 1; payload_bytes = payload_bytes.saturating_add(entry.size); }
            }
        }
    }
    let mut lines = vec![
        Line::from(Span::styled("COGFS STORAGE", Style::default().fg(theme.accent).add_modifier(Modifier::BOLD))),
        Line::from(format!("Metadata root: {}", app.fs.root_path().display())),
        Line::from("Payloads are managed by CogFS; paths below are virtual namespace mounts."),
        Line::from(format!("Scanned scope: / ({} directories visited)", scanned_dirs)),
        Line::from(format!("Files: {}   Directories: {}   Logical payload: {} bytes", file_count, directory_count, payload_bytes)),
        Line::from("Note: logical CogFS payload total; not Android free disk space."),
        Line::from(if scanned_dirs >= 256 { "Scan limit reached (256 directories); totals may be partial." } else { "Scan completed within the 256-directory safety limit." }),
        Line::from(""),
        Line::from(Span::styled("VIRTUAL MOUNTS", Style::default().fg(theme.accent).add_modifier(Modifier::BOLD))),
    ];
    if mounts.is_empty() { lines.push(Line::from("  No additional virtual mounts configured.")); }
    for m in mounts { lines.push(Line::from(format!("  {}  [{}]  read-only={} quota={:?}", m.mount_point, m.name, m.read_only, m.quota_bytes))); }
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled("INTEGRITY", Style::default().fg(theme.accent).add_modifier(Modifier::BOLD))));
    match integrity { Ok(r) => {
        let issue_count = r.missing_objects.len() + r.orphan_objects.len() + r.foreign_key_violations;
        lines.push(Line::from(format!("  Missing objects: {}", r.missing_objects.len())));
        lines.push(Line::from(format!("  Orphan objects:  {}", r.orphan_objects.len())));
        lines.push(Line::from(format!("  FK violations:   {}", r.foreign_key_violations)));
        lines.push(Line::from(format!("  Overall status:  {}", if issue_count == 0 { "CLEAN" } else { "ISSUES FOUND" })));
    }, Err(e) => lines.push(Line::from(format!("  Check failed: {e}"))) }
    lines.push(Line::from(""));
    lines.push(Line::from("CogFS data is separate from Android's visible Download folder."));
    let p = Paragraph::new(lines).wrap(Wrap { trim: true }).block(Block::default().title("  STORAGE & HEALTH  ").borders(Borders::ALL).border_style(Style::default().fg(theme.accent)).style(Style::default().bg(theme.panel)));
    f.render_widget(p, area);
}

pub(super) fn draw_settings(f: &mut Frame, area: Rect, app: &Desktop) {
    let theme = app.theme();
    let lines = vec![
        Line::from(Span::styled("COGDESK SETTINGS", Style::default().fg(theme.accent).add_modifier(Modifier::BOLD))),
        Line::from(""),
        Line::from("Environment: Cogdesk phone workspace"),
        Line::from(format!("Platform:    {}", platform_label())),
        Line::from("Filesystem:  CogFS (virtual namespace + object storage)"),
        Line::from("Shell:       Built-in Cogdesk command interface"),
        Line::from(""),
        Line::from(Span::styled("PHONE WORKSPACE", Style::default().fg(theme.accent).add_modifier(Modifier::BOLD))),
        Line::from("  Portrait-first single app view"),
        Line::from("  Bottom navigation switches between apps"),
        Line::from("  CogFS session and file state stay available"),
        Line::from(""),
        Line::from(Span::styled("KEYBOARD", Style::default().fg(theme.accent).add_modifier(Modifier::BOLD))),
        Line::from("  1–7 Switch apps   Tab Next app"),
        Line::from("  v Toggle hidden files (saved automatically)"),
        Line::from("  z Toggle file sizes (saved automatically)"),
        Line::from("  Files: n new file, m new folder, r rename, d delete (confirm in shell prompt)"),
        Line::from(""),
        Line::from(Span::styled("ACTIVE PREFERENCES", Style::default().fg(theme.accent).add_modifier(Modifier::BOLD))),
        Line::from(format!("  Hidden files: {}", if app.show_hidden { "Visible" } else { "Hidden" })),
        Line::from(format!("  File sizes: {}", if app.show_sizes { "Visible" } else { "Hidden" })),
        Line::from(format!("  Appearance: {} (Theme Manager: 8)", app.theme().name)),
        Line::from(format!("  Persistence: {}", app.settings_status)),
        Line::from("  Preferences are stored in cogdesk.conf beside the CogFS database."),
        Line::from("  Shift+Tab Previous app   : Command prompt"),
        Line::from("  Files: Enter opens folders; p previews selected text files"),
        Line::from(""),
        Line::from(Span::styled("This settings page changes Cogdesk state only; it does not alter Android settings.", Style::default().fg(theme.muted))),
    ];
    f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: true }).block(Block::default().title("  SYSTEM CONFIGURATION  ").borders(Borders::ALL).border_style(Style::default().fg(theme.accent)).style(Style::default().bg(theme.panel))), area);
}

pub(super) fn draw_apps(f: &mut Frame, area: Rect, app: &Desktop) {
    let theme = app.theme();
    let apps = [
        ("Home", "Workspace overview", "1"),
        ("Files", "Browse, open and manage CogFS files", "2"),
        ("CogShell", "Run built-in CogFS commands", "3"),
        ("Storage", "Mounts, integrity and storage health", "4"),
        ("Settings", "Cogdesk session preferences", "5"),
        ("System Information", "Operating system details · Built by Solontrich", "7"),
        ("Theme Manager", "Choose and preview built-in appearances", "8"),
    ];
    let items: Vec<ListItem> = apps.iter().map(|(name, desc, key)| {
        ListItem::new(vec![Line::from(vec![Span::styled(format!("  ◈ {name}  "), Style::default().fg(theme.accent).add_modifier(Modifier::BOLD)), Span::styled(format!("[{key}]"), Style::default().fg(theme.muted))]), Line::from(Span::styled(format!("      {desc}"), Style::default().fg(theme.muted)))])
    }).collect();
    let mut state = ListState::default(); state.select(Some(app.launcher_selected.min(6)));
    f.render_stateful_widget(List::new(items).highlight_style(Style::default().bg(theme.selected).fg(Color::White)).block(Block::default().title("  APPLICATION LAUNCHER  ").borders(Borders::ALL).border_style(Style::default().fg(theme.accent)).style(Style::default().bg(theme.panel))), area, &mut state);
}

pub(super) fn draw_terminal(f: &mut Frame, area: Rect, app: &Desktop) {
    let theme = app.theme();
    let width = usize::from(area.width.saturating_sub(2)).max(1);
    let height = usize::from(area.height.saturating_sub(2));
    // Wrap by hand so the newest output is always the part that stays visible.
    let mut rows: Vec<String> = Vec::new();
    for entry in app.output.iter().rev() {
        let chars: Vec<char> = entry.chars().collect();
        rows.extend(chars.chunks(width).rev().map(|chunk| chunk.iter().collect::<String>()));
        if rows.len() >= height { break; }
    }
    rows.truncate(height);
    let lines: Vec<Line> = rows.into_iter().rev().map(Line::from).collect();
    let text = Paragraph::new(lines).block(Block::default().title("  COGSHELL  •  INTERNAL COMMAND INTERFACE  ").borders(Borders::ALL).border_style(Style::default().fg(theme.accent)).style(Style::default().bg(theme.bg)));
    f.render_widget(text, area);
}


        /// Cogdesk identity screen. The logo sits beside the Platform row.
        pub(super) fn draw_system_info(f: &mut Frame, area: Rect, app: &Desktop) {
            let theme = app.theme();
            use crate::system_info::{SystemInfo, COGDESK_NAME, APP_ICON_PATH};
            let info = SystemInfo::collect();

            let block = Block::default()
                .title("  SYSTEM INFORMATION  ")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(theme.accent))
                .style(Style::default().bg(theme.panel));
            let inner = block.inner(area);
            f.render_widget(block, area);

            let heading = Rect { x: inner.x, y: inner.y, width: inner.width, height: 1.min(inner.height) };
            f.render_widget(Paragraph::new(Span::styled(COGDESK_NAME, Style::default().fg(Color::White).add_modifier(Modifier::BOLD))), heading);
            if inner.height <= 1 { return; }

            let body = Rect { x: inner.x, y: inner.y.saturating_add(1), width: inner.width, height: inner.height.saturating_sub(1) };
            let columns = Layout::default().direction(Direction::Horizontal)
                .constraints([Constraint::Length(22), Constraint::Min(0)]).split(body);
            draw_app_icon(f, columns[0], APP_ICON_PATH);

            let lines = vec![
                Line::from(Span::styled("OPERATING SYSTEM", Style::default().fg(theme.accent).add_modifier(Modifier::BOLD))),
                Line::from(format!("  Platform:       {}", info.platform)),
                Line::from(format!("  OS release:     {}", info.os_release)),
                Line::from(format!("  Kernel version: {}", info.kernel)),
                Line::from(format!("  Architecture:   {}", info.architecture)),
            ];
            f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: true }), columns[1]);
        }

        /// Render PNG artwork using two-by-two terminal pixels.
        /// This uses the existing image crate and Ratatui only.
        fn draw_app_icon(f: &mut Frame, area: Rect, path: &str) {
            if area.width == 0 || area.height == 0 {
                return;
            }
            let Ok(source) = image::open(path) else {
                return;
            };
            let source = source.to_rgba8();
            let (sw, sh) = source.dimensions();
            if sw == 0 || sh == 0 {
                return;
            }

            // Each terminal cell represents a 2x2 pixel group.
            let max_w = u32::from(area.width).saturating_mul(2);
            let max_h = u32::from(area.height).saturating_mul(2);
            let scale = (max_w as f32 / sw as f32).min(max_h as f32 / sh as f32);
            let rw = ((sw as f32 * scale).round() as u32).max(1).min(max_w);
            let rh = ((sh as f32 * scale).round() as u32).max(1).min(max_h);
            let resized = image::imageops::resize(
                &source,
                rw,
                rh,
                image::imageops::FilterType::Lanczos3,
            );

            // Glyph masks: bit 0 top-left, bit 1 top-right,
            // bit 2 bottom-left, bit 3 bottom-right.
            const GLYPHS: [&str; 16] = [
                " ", "▘", "▝", "▀", "▖", "▌", "▞", "▛",
                "▗", "▚", "▐", "▜", "▄", "▙", "▟", "█",
            ];

            let cols = (rw + 1) / 2;
            let rows = (rh + 1) / 2;
            let xoff = (area.width.saturating_sub(cols as u16)) / 2;
            // Anchor the logo to the top of its panel. Its position stays stable when the terminal height changes, including when the Android keyboard opens or closes.
            let yoff = 0;
            let buf = f.buffer_mut();

            for cy in 0..rows {
                for cx in 0..cols {
                    let coords = [
                        (cx * 2, cy * 2),
                        ((cx * 2 + 1).min(rw - 1), cy * 2),
                        (cx * 2, (cy * 2 + 1).min(rh - 1)),
                        ((cx * 2 + 1).min(rw - 1), (cy * 2 + 1).min(rh - 1)),
                    ];
                    let pixels = coords.map(|(x, y)| *resized.get_pixel(x, y));

                    // Split the four samples into darker and lighter groups.
                    let luminance = |p: &image::Rgba<u8>| {
                        0.2126 * p[0] as f32 + 0.7152 * p[1] as f32 + 0.0722 * p[2] as f32
                    };
                    let average = pixels.iter().map(luminance).sum::<f32>() / 4.0;
                    let mut mask = 0usize;
                    let mut low = [0u32; 3];
                    let mut high = [0u32; 3];
                    let mut low_n = 0u32;
                    let mut high_n = 0u32;

                    for (i, pixel) in pixels.iter().enumerate() {
                        if luminance(pixel) >= average {
                            mask |= 1 << i;
                            high[0] += pixel[0] as u32;
                            high[1] += pixel[1] as u32;
                            high[2] += pixel[2] as u32;
                            high_n += 1;
                        } else {
                            low[0] += pixel[0] as u32;
                            low[1] += pixel[1] as u32;
                            low[2] += pixel[2] as u32;
                            low_n += 1;
                        }
                    }

                    let mean = |sum: [u32; 3], n: u32| -> Color {
                        if n == 0 {
                            Color::Reset
                        } else {
                            Color::Rgb(
                                (sum[0] / n) as u8,
                                (sum[1] / n) as u8,
                                (sum[2] / n) as u8,
                            )
                        }
                    };
                    let x = area.x + xoff + cx as u16;
                    let y = area.y + yoff + cy as u16;
                    if x >= area.right() || y >= area.bottom() {
                        continue;
                    }
                    let cell = &mut buf[(x, y)];
                    cell.set_symbol(GLYPHS[mask]);
                    cell.set_fg(mean(high, high_n));
                    cell.set_bg(mean(low, low_n));
                }
            }
        }
    
pub(super) fn draw_theme_manager(f: &mut Frame, area: Rect, app: &Desktop) {
    let theme = app.theme();
    let rows = Layout::default().direction(Direction::Vertical).margin(1)
        .constraints([Constraint::Length(4), Constraint::Min(5), Constraint::Length(3)]).split(area);
    let intro = Paragraph::new(vec![
        Line::from(Span::styled("COGDESK THEME MANAGER", Style::default().fg(theme.accent).add_modifier(Modifier::BOLD))),
        Line::from("Choose a built-in appearance. Preview a selection, then apply it."),
        Line::from(format!("Active theme: {} · saved in cogdesk.conf", theme.name)),
    ]).wrap(Wrap { trim: true }).block(Block::default().borders(Borders::ALL).title("  PERSONALIZATION  ").border_style(Style::default().fg(theme.border)).style(Style::default().bg(theme.panel)));
    f.render_widget(intro, rows[0]);
    let items: Vec<ListItem> = crate::theme::THEMES.iter().enumerate().map(|(i, item)| {
        let marker = if app.active_theme == i { "● ACTIVE" } else if app.theme_selected == i { "◆ SELECTED" } else { "○ AVAILABLE" };
        ListItem::new(vec![
            Line::from(vec![Span::styled(format!(" {}  {}  ", if app.theme_selected == i { "›" } else { " " }, item.name), Style::default().fg(item.accent).add_modifier(Modifier::BOLD)), Span::styled(marker, Style::default().fg(theme.muted))]),
            Line::from(Span::styled(format!("      {}", item.description), Style::default().fg(theme.muted))),
        ])
    }).collect();
    let mut state = ListState::default();
    state.select(Some(app.theme_selected.min(crate::theme::THEMES.len() - 1)));
    f.render_stateful_widget(List::new(items).highlight_style(Style::default().bg(theme.selected).fg(Color::White))
        .block(Block::default().title("  INSTALLED THEMES  ").borders(Borders::ALL).border_style(Style::default().fg(theme.border)).style(Style::default().bg(theme.panel))), rows[1], &mut state);
    let active = crate::theme::THEMES[app.theme_selected.min(crate::theme::THEMES.len() - 1)];
    let preview = Paragraph::new(format!("  {}   {}   {}   {}     Enter: Apply   ↑/↓: Choose", active.name, "████", "████", "████"))
        .style(Style::default().fg(active.accent).bg(active.bg))
        .block(Block::default().title("  THEME PREVIEW  ").borders(Borders::ALL).border_style(Style::default().fg(active.border)));
    f.render_widget(preview, rows[2]);
}
