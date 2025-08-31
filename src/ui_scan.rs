use std::io;
use std::path::PathBuf;

use anyhow::{Context, Result};
use crossterm::event::{DisableMouseCapture, EnableMouseCapture};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use ratatui::backend::CrosstermBackend;
use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::widgets::{Block, Borders, Gauge, Paragraph};
use ratatui::Terminal;

use crate::collect_candidates::collect_candidates;
use crate::compute_size::compute_size;
use crate::repo_data::RepoData;

pub fn scan_repos_with_progress(
    paths: &[PathBuf],
    include_untracked: bool,
) -> Result<Vec<RepoData>> {
    enable_raw_mode().context("enable_raw_mode failed")?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture).context("enter alternate screen")?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend).context("create terminal")?;

    let total = paths.len() as u16;
    let mut out: Vec<RepoData> = Vec::with_capacity(paths.len());
    let spinner = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];

    for (tick, (i, repo_path)) in paths.iter().enumerate().enumerate() {
        terminal
            .draw(|f| {
                let area = f.area();
                let chunks = Layout::default()
                    .direction(Direction::Vertical)
                    .margin(2)
                    .constraints(
                        [
                            Constraint::Length(3),
                            Constraint::Length(3),
                            Constraint::Min(1),
                        ]
                        .as_ref(),
                    )
                    .split(area);

                let msg = Paragraph::new(format!(
                    "{} Scanning repositories ({}/{})",
                    spinner[tick % spinner.len()],
                    i + 1,
                    paths.len()
                ))
                .block(Block::default().borders(Borders::ALL).title("Scanning"));
                f.render_widget(msg, chunks[0]);

                let pct = if total == 0 {
                    0
                } else {
                    ((i as u16) + 1) * 100 / total
                };
                let gauge = Gauge::default()
                    .block(Block::default().borders(Borders::ALL).title("Progress"))
                    .percent(pct);
                f.render_widget(gauge, chunks[1]);

                let cur = Paragraph::new(repo_path.display().to_string())
                    .block(Block::default().borders(Borders::ALL).title("Current"));
                f.render_widget(cur, chunks[2]);
            })
            .ok();

        let repo = git2::Repository::open(repo_path)
            .with_context(|| format!("Failed to open Git repository at {}", repo_path.display()))?;
        let workdir = repo
            .workdir()
            .context("Repository has no working directory (bare repo)")?;
        let candidates = collect_candidates(&repo, include_untracked)?;
        let mut sized: Vec<(PathBuf, u64)> = Vec::with_capacity(candidates.len());
        let mut repo_estimated: u64 = 0;
        for rel in &candidates {
            let abs = workdir.join(rel);
            let sz = compute_size(&abs).unwrap_or(0);
            repo_estimated = repo_estimated.saturating_add(sz);
            sized.push((rel.clone(), sz));
        }
        out.push(RepoData {
            path: repo_path.clone(),
            sized,
            estimated: repo_estimated,
        });
    }

    disable_raw_mode().ok();
    let backend = terminal.backend_mut();
    execute!(backend, LeaveAlternateScreen, DisableMouseCapture).ok();
    terminal.show_cursor().ok();

    Ok(out)
}
