use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use clap::{ArgAction, Parser};
use git2::{Repository, Status, StatusOptions};

#[derive(Parser, Debug)]
#[command(
    name = "cleanup-workspaces",
    version,
    about = "Removes files not tracked by Git. Safe by default (dry-run)."
)]
struct Args {
    /// Path inside the repository (defaults to current dir)
    #[arg(value_name = "PATH", default_value = ".")]
    path: String,

    /// Actually delete files (otherwise dry-run)
    #[arg(long = "yes", short = 'y', action = ArgAction::SetTrue)]
    yes: bool,

    /// Include ignored files (like build artifacts) as delete candidates
    #[arg(long, action = ArgAction::SetTrue)]
    ignored: bool,

    /// Be quiet (only print summary)
    #[arg(long, short = 'q', action = ArgAction::SetTrue)]
    quiet: bool,
}

fn main() -> Result<()> {
    let args = Args::parse();
    let repo = open_repo(&args.path)?;

    let workdir = repo
        .workdir()
        .context("Repository has no working directory (bare repo)")?;

    let candidates = collect_candidates(&repo, args.ignored)?;

    if candidates.is_empty() {
        if !args.quiet {
            println!(
                "No untracked{} files found.",
                if args.ignored { "/ignored" } else { "" }
            );
        }
        return Ok(());
    }

    if !args.quiet {
        println!(
            "Found {} file(s) to remove{}:",
            candidates.len(),
            if args.ignored {
                " (including ignored)"
            } else {
                ""
            }
        );
        for rel in &candidates {
            println!("  {}", rel.display());
        }
    }

    if !args.yes {
        println!("Dry-run. Re-run with --yes to delete these files.");
        return Ok(());
    }

    let mut removed = 0usize;
    for rel in &candidates {
        let abs = workdir.join(rel);
        match remove_path(&abs) {
            Ok(_) => {
                removed += 1;
                if !args.quiet {
                    println!("Removed {}", rel.display());
                }
            }
            Err(e) => eprintln!("Failed to remove {}: {}", rel.display(), e),
        }
    }

    if !args.quiet {
        println!("Removed {} item(s).", removed);
    }

    Ok(())
}

fn open_repo(path: &str) -> Result<Repository> {
    let p = Path::new(path);
    Repository::discover(p)
        .with_context(|| format!("Failed to open Git repository from {}", p.display()))
}

fn collect_candidates(repo: &Repository, include_ignored: bool) -> Result<Vec<PathBuf>> {
    let mut opts = StatusOptions::new();
    opts.include_untracked(true)
        .recurse_untracked_dirs(true)
        .include_ignored(include_ignored);

    let statuses = repo.statuses(Some(&mut opts))?;

    let workdir = repo
        .workdir()
        .context("Repository has no working directory (bare repo)")?;

    let mut files = Vec::new();
    for entry in statuses.iter() {
        let s = entry.status();
        // Untracked files
        let is_untracked = s.intersects(Status::WT_NEW);
        // Ignored files if requested
        let is_ignored = include_ignored && s.intersects(Status::IGNORED);

        if !(is_untracked || is_ignored) {
            continue;
        }

        // Resolve path relative to workdir
        if let Some(path) = entry.path() {
            let rel = Path::new(path);
            // Extra safety: never touch anything in .git
            if rel.components().any(|c| c.as_os_str() == ".git") {
                continue;
            }
            // Some entries may be for directories; we still collect them and delete recursively later
            files.push(rel.to_path_buf());
        }
    }

    // De-duplicate and sort for stable output
    files.sort();
    files.dedup();

    // Filter out entries that do not exist (defensive)
    let files: Vec<PathBuf> = files
        .into_iter()
        .filter(|rel| workdir.join(rel).exists())
        .collect();

    Ok(files)
}

fn remove_path(path: &Path) -> Result<()> {
    if path.is_dir() {
        fs::remove_dir_all(path).with_context(|| format!("remove_dir_all {}", path.display()))?
    } else {
        fs::remove_file(path).with_context(|| format!("remove_file {}", path.display()))?
    }
    Ok(())
}
