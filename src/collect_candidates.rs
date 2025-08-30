use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use git2::{Repository, Status, StatusOptions};

pub fn collect_candidates(repo: &Repository, include_untracked: bool) -> Result<Vec<PathBuf>> {
    let mut opts = StatusOptions::new();
    opts.include_untracked(include_untracked)
        .recurse_untracked_dirs(include_untracked)
        .include_ignored(true);

    let statuses = repo.statuses(Some(&mut opts))?;

    let workdir = repo
        .workdir()
        .context("Repository has no working directory (bare repo)")?;

    let mut files = Vec::new();
    for entry in statuses.iter() {
        let s = entry.status();
        let is_untracked = include_untracked && s.intersects(Status::WT_NEW);
        let is_ignored = s.intersects(Status::IGNORED);

        if !(is_untracked || is_ignored) {
            continue;
        }

        if let Some(path) = entry.path() {
            let rel = Path::new(path);
            if rel.components().any(|c| c.as_os_str() == ".git") {
                continue;
            }
            files.push(rel.to_path_buf());
        }
    }

    files.sort();
    files.dedup();

    let files: Vec<PathBuf> = files
        .into_iter()
        .filter(|rel| workdir.join(rel).exists())
        .collect();

    Ok(files)
}
