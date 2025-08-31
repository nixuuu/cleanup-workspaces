use anyhow::{Context, Result};
use clap::Parser;

mod args;
mod collect_candidates;
mod color;
mod compute_size;
mod find_repos;
mod format_bytes;
mod open_repo;
mod remove_path;
mod repo_data;
mod tree_render;
mod ui_repo_item;
mod ui_scan;
mod ui_select;

use crate::args::Args;
use crate::collect_candidates::collect_candidates;
use crate::color::color;
use crate::compute_size::compute_size;
use crate::find_repos::find_repos;
use crate::format_bytes::format_bytes;
use crate::open_repo::open_repo;
use crate::remove_path::remove_path;
use crate::repo_data::RepoData;
use crate::tree_render::render_tree;
use crate::ui_repo_item::UiRepoItem;
use crate::ui_scan::scan_repos_with_progress;
use crate::ui_select::select_repositories;

fn main() -> Result<()> {
    let args = Args::parse();

    // Warn if --interactive and --yes are combined; --yes is ignored in interactive mode.
    if args.interactive && args.yes && !args.quiet {
        println!(
            "{}",
            color(
                "33;1",
                "Warning: --yes is ignored in --interactive mode. Press Enter in the UI to confirm deletion, or Esc to cancel."
            )
        );
    }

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
            println!(
                "{}",
                color(
                    "33",
                    &format!("No Git repositories found under {}.", args.path)
                )
            );
        }
        return Ok(());
    }

    let repo_datas: Vec<RepoData> = if args.interactive {
        // Show scanning progress UI
        scan_repos_with_progress(&repos, args.include_untracked)?
    } else {
        // Non-interactive: scan without UI
        let mut data = Vec::new();
        for repo_path in repos {
            let repo = git2::Repository::open(&repo_path).with_context(|| {
                format!("Failed to open Git repository at {}", repo_path.display())
            })?;
            let workdir = repo
                .workdir()
                .context("Repository has no working directory (bare repo)")?;
            let candidates = collect_candidates(&repo, args.include_untracked)?;
            let mut sized: Vec<(std::path::PathBuf, u64)> = Vec::with_capacity(candidates.len());
            let mut repo_estimated: u64 = 0;
            for rel in &candidates {
                let abs = workdir.join(rel);
                let sz = compute_size(&abs).unwrap_or(0);
                repo_estimated = repo_estimated.saturating_add(sz);
                sized.push((rel.clone(), sz));
            }
            data.push(RepoData {
                path: repo_path,
                sized,
                estimated: repo_estimated,
            });
        }
        data
    };

    // Interactive selection (optional)
    let mut selected_indices: Vec<usize> = (0..repo_datas.len()).collect();
    let mut interactive_accepted = false;
    if args.interactive && !repo_datas.is_empty() {
        // Sort by size desc for selection UI
        let mut items: Vec<UiRepoItem> = repo_datas
            .iter()
            .map(|r| UiRepoItem {
                path: r.path.clone(),
                estimated_bytes: r.estimated,
                files: r.sized.len(),
            })
            .collect();
        items.sort_by(|a, b| b.estimated_bytes.cmp(&a.estimated_bytes));
        let chosen = select_repositories(&items)?;
        let Some(chosen) = chosen else {
            return Ok(());
        };
        interactive_accepted = true;
        let set: std::collections::HashSet<_> = chosen.into_iter().collect();
        selected_indices = repo_datas
            .iter()
            .enumerate()
            .filter_map(|(i, r)| if set.contains(&r.path) { Some(i) } else { None })
            .collect();
    }

    let mut total_candidates = 0usize;
    let mut total_removed = 0usize;
    let mut total_estimated_size: u64 = 0;
    let mut total_freed_size: u64 = 0;

    for i in selected_indices {
        let repo = &repo_datas[i];
        total_candidates += repo.sized.len();
        total_estimated_size = total_estimated_size.saturating_add(repo.estimated);

        if !args.quiet {
            println!(
                "{} {}",
                color("36;1", "Repository:"),
                color("36", &repo.path.display().to_string())
            );
            if repo.sized.is_empty() {
                println!("  {}", color("2", "No ignored files found."));
            } else {
                println!(
                    "  Found {} file(s) to remove{}:",
                    repo.sized.len(),
                    if args.include_untracked {
                        " (including untracked)"
                    } else {
                        " (ignored only)"
                    }
                );
                let rel_paths: Vec<&std::path::Path> =
                    repo.sized.iter().map(|(p, _)| p.as_path()).collect();
                for line in render_tree(&rel_paths) {
                    println!("    {}", line);
                }
                println!(
                    "  {} {}",
                    color("33", "Estimated reclaimable:"),
                    color("33;1", &format_bytes(repo.estimated))
                );
            }
        }

        let do_delete = args.yes || (args.interactive && interactive_accepted);
        if do_delete {
            let repo_handle = git2::Repository::open(&repo.path)?;
            let workdir = repo_handle
                .workdir()
                .context("Repository has no working directory (bare repo)")?;
            for (rel, sz) in &repo.sized {
                let abs = workdir.join(rel);
                match remove_path(&abs) {
                    Ok(_) => {
                        total_removed += 1;
                        total_freed_size = total_freed_size.saturating_add(*sz);
                        if !args.quiet {
                            println!(
                                "  {} {}",
                                color("32", "Removed"),
                                color("32;1", &rel.display().to_string())
                            );
                        }
                    }
                    Err(e) => eprintln!(
                        "  {} {}: {}",
                        color("31", "Failed to remove"),
                        color("31;1", &rel.display().to_string()),
                        e
                    ),
                }
            }
        }
    }

    let did_delete = args.yes || (args.interactive && interactive_accepted);
    if !did_delete {
        println!("Dry-run. Re-run with --yes to delete these files.");
    }

    if !args.quiet {
        if did_delete {
            println!(
                "{} {} {} {}",
                color("32;1", "Success:"),
                color("32", &format!("removed {} item(s)", total_removed)),
                color("32", "Freed"),
                color("32;1", &format_bytes(total_freed_size))
            );
        } else {
            println!(
                "{} {} {} {}",
                color("33;1", "Summary:"),
                color("33", &format!("found {} candidate(s)", total_candidates)),
                color("33", "Estimated reclaimable"),
                color("33;1", &format_bytes(total_estimated_size))
            );
        }
    }

    Ok(())
}
