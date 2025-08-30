use anyhow::{Context, Result};
use clap::Parser;

mod args;
mod collect_candidates;
mod find_repos;
mod open_repo;
mod remove_path;

use crate::args::Args;
use crate::collect_candidates::collect_candidates;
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

    for repo_path in repos {
        let repo = git2::Repository::open(&repo_path)
            .with_context(|| format!("Failed to open Git repository at {}", repo_path.display()))?;

        let workdir = repo
            .workdir()
            .context("Repository has no working directory (bare repo)")?;

        let candidates = collect_candidates(&repo, args.include_untracked)?;
        total_candidates += candidates.len();

        if !args.quiet {
            println!("Repository: {}", repo_path.display());
            if candidates.is_empty() {
                println!("  No ignored files found.");
            } else {
                println!(
                    "  Found {} file(s) to remove{}:",
                    candidates.len(),
                    if args.include_untracked {
                        " (including untracked)"
                    } else {
                        " (ignored only)"
                    }
                );
                for rel in &candidates {
                    println!("    {}", rel.display());
                }
            }
        }

        if args.yes {
            for rel in &candidates {
                let abs = workdir.join(rel);
                match remove_path(&abs) {
                    Ok(_) => {
                        total_removed += 1;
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
            println!("Removed {} item(s) across repositories.", total_removed);
        } else {
            println!(
                "Found {} candidate(s) across repositories.",
                total_candidates
            );
        }
    }

    Ok(())
}
