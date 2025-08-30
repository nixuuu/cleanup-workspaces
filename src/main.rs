use anyhow::{Context, Result};
use clap::Parser;

mod args;
mod collect_candidates;
mod compute_size;
mod format_bytes;
mod find_repos;
mod open_repo;
mod remove_path;

use crate::args::Args;
use crate::collect_candidates::collect_candidates;
use crate::compute_size::compute_size;
use crate::format_bytes::format_bytes;
use crate::find_repos::find_repos;
use crate::open_repo::open_repo;
use crate::remove_path::remove_path;

fn main() -> Result<()> {
    let args = Args::parse();

    // Default behavior: scan PATH for nested repos and also include
    // the repo containing PATH (if any).
    let mut repos = find_repos(std::path::Path::new(&args.path))
        .with_context(|| format!("Failed scanning for repositories under {}", args.path))?;

    if let Ok(repo) = open_repo(&args.path) {
        if let Some(wd) = repo.workdir() {
            let canon = wd.canonicalize().unwrap_or_else(|_| wd.to_path_buf());
            repos.push(canon);
        }
    }

    repos.sort();
    repos.dedup();

    if repos.is_empty() {
        if !args.quiet {
            println!("No Git repositories found under {}.", args.path);
        }
        return Ok(());
    }

    let mut total_candidates = 0usize;
    let mut total_removed = 0usize;
    let mut total_estimated_size: u64 = 0;
    let mut total_freed_size: u64 = 0;

    for repo_path in repos {
        let repo = git2::Repository::open(&repo_path)
            .with_context(|| format!("Failed to open Git repository at {}", repo_path.display()))?;

        let workdir = repo
            .workdir()
            .context("Repository has no working directory (bare repo)")?;

        let candidates = collect_candidates(&repo, args.include_untracked)?;
        total_candidates += candidates.len();

        // Compute sizes before deletion
        let mut sized: Vec<(std::path::PathBuf, u64)> = Vec::with_capacity(candidates.len());
        let mut repo_estimated: u64 = 0;
        for rel in &candidates {
            let abs = workdir.join(rel);
            let sz = compute_size(&abs).unwrap_or(0);
            repo_estimated = repo_estimated.saturating_add(sz);
            sized.push((rel.clone(), sz));
        }
        total_estimated_size = total_estimated_size.saturating_add(repo_estimated);

        if !args.quiet {
            println!("Repository: {}", repo_path.display());
            if sized.is_empty() {
                println!("  No ignored files found.");
            } else {
                println!(
                    "  Found {} file(s) to remove{}:",
                    sized.len(),
                    if args.include_untracked {
                        " (including untracked)"
                    } else {
                        " (ignored only)"
                    }
                );
                for (rel, _) in &sized {
                    println!("    {}", rel.display());
                }
                println!("  Estimated reclaimable: {}", format_bytes(repo_estimated));
            }
        }

        if args.yes {
            for (rel, sz) in &sized {
                let abs = workdir.join(rel);
                match remove_path(&abs) {
                    Ok(_) => {
                        total_removed += 1;
                        total_freed_size = total_freed_size.saturating_add(*sz);
                        if !args.quiet {
                            println!("  Removed {}", rel.display());
                        }
                    }
                    Err(e) => eprintln!("  Failed to remove {}: {}", rel.display(), e),
                }
            }
        }
    }

    if !args.yes {
        println!("Dry-run. Re-run with --yes to delete these files.");
    }

    if !args.quiet {
        if args.yes {
            println!(
                "Removed {} item(s) across repositories. Freed {}.",
                total_removed,
                format_bytes(total_freed_size)
            );
        } else {
            println!(
                "Found {} candidate(s) across repositories. Estimated reclaimable: {}.",
                total_candidates,
                format_bytes(total_estimated_size)
            );
        }
    }

    Ok(())
}
