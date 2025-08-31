use std::io;
use std::path::PathBuf;

use anyhow::{Context, Result};
use crossterm::event::{
    self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind,
};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use ratatui::backend::CrosstermBackend;
use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::style::{Modifier, Style};
use ratatui::text::Line;
use ratatui::widgets::{Block, Borders, List, ListItem, Paragraph};
use ratatui::Terminal;

use crate::format_bytes::format_bytes;
use crate::ui_repo_item::UiRepoItem;

pub fn select_repositories(items: &[UiRepoItem]) -> Result<Option<Vec<PathBuf>>> {
    enable_raw_mode().context("enable_raw_mode failed")?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture).context("enter alternate screen")?;

    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend).context("create terminal")?;

    let mut state_idx: usize = 0;
    let mut selected: Vec<bool> = vec![true; items.len()];

    let accepted = loop {
        terminal
            .draw(|f| {
                let size = f.area();
                let chunks = Layout::default()
                    .direction(Direction::Vertical)
                    .margin(1)
                    .constraints([Constraint::Min(3), Constraint::Length(2)].as_ref())
                    .split(size);

                let rows: Vec<ListItem> = items
                    .iter()
                    .enumerate()
                    .map(|(i, it)| {
                        let mark = if selected[i] { "[x]" } else { "[ ]" };
                        let path = it.path.display().to_string();
                        let size = format_bytes(it.estimated_bytes);
                        let files = it.files;
                        let line = Line::from(format!(
                            "{} {}  —  {}  ({} files)",
                            mark, path, size, files
                        ));
                        ListItem::new(line)
                    })
                    .collect();

                let mut state = ratatui::widgets::ListState::default();
                state.select(Some(state_idx));
                let list = List::new(rows)
                    .block(Block::default().borders(Borders::ALL).title("Repositories"))
                    .highlight_style(Style::default().add_modifier(Modifier::REVERSED));
                f.render_stateful_widget(list, chunks[0], &mut state);

                let help = Paragraph::new(
                    "↑/↓ move  space toggle  a all  n none  enter confirm  esc quit",
                )
                .block(Block::default().borders(Borders::ALL).title("Help"));
                f.render_widget(help, chunks[1]);
            })
            .ok();

        if event::poll(std::time::Duration::from_millis(250)).unwrap_or(false) {
            if let Ok(Event::Key(key)) = event::read() {
                if key.kind == KeyEventKind::Press {
                    match key.code {
                        KeyCode::Esc => break false,
                        KeyCode::Up => {
                            state_idx = state_idx.saturating_sub(1);
                        }
                        KeyCode::Down => {
                            if state_idx + 1 < items.len() {
                                state_idx += 1;
                            }
                        }
                        KeyCode::Char('a') => {
                            selected.fill(true);
                        }
                        KeyCode::Char('n') => {
                            selected.fill(false);
                        }
                        KeyCode::Char(' ') => {
                            if let Some(s) = selected.get_mut(state_idx) {
                                *s = !*s;
                            }
                        }
                        KeyCode::Enter => break true,
                        _ => {}
                    }
                }
            }
        }
    };

    disable_raw_mode().ok();
    let backend = terminal.backend_mut();
    execute!(backend, LeaveAlternateScreen, DisableMouseCapture).ok();
    terminal.show_cursor().ok();

    if !accepted {
        return Ok(None);
    }

    let result: Vec<PathBuf> = items
        .iter()
        .enumerate()
        .filter_map(|(i, it)| {
            if selected.get(i).copied().unwrap_or(false) {
                Some(it.path.clone())
            } else {
                None
            }
        })
        .collect();

    Ok(Some(result))
}
