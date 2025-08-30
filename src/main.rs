use anyhow::{Context, Result};
use clap::Parser;

mod args;
mod collect_candidates;
mod open_repo;
mod remove_path;

use crate::args::Args;
use crate::collect_candidates::collect_candidates;
use crate::open_repo::open_repo;
use crate::remove_path::remove_path;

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
