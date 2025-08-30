use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

// Recursively scan `base` for Git working tree repositories.
// Returns a list of directories that contain a `.git` folder.
pub fn find_repos(base: &Path) -> Result<Vec<PathBuf>> {
    let base = base
        .canonicalize()
        .with_context(|| format!("Failed to canonicalize {}", base.display()))?;

    let mut repos = Vec::new();
    let mut stack = vec![base];

    while let Some(dir) = stack.pop() {
        if !dir.is_dir() {
            continue;
        }

        // If this dir itself is a repo, record and do not recurse further into it.
        if dir.join(".git").is_dir() {
            repos.push(dir);
            continue;
        }

        // Recurse into subdirectories, skipping `.git`.
        let entries = match fs::read_dir(&dir) {
            Ok(e) => e,
            Err(_) => continue, // Skip unreadable directories silently
        };
        for entry in entries.flatten() {
            let path = entry.path();
            // Avoid following symlinks to prevent cycles
            let Ok(ft) = entry.file_type() else { continue };
            if !ft.is_dir() {
                continue;
            }
            if entry.file_name() == ".git" {
                continue;
            }
            stack.push(path);
        }
    }

    repos.sort();
    repos.dedup();
    Ok(repos)
}
