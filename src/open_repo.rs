use std::path::Path;

use anyhow::{Context, Result};
use git2::Repository;

pub fn open_repo(path: &str) -> Result<Repository> {
    let p = Path::new(path);
    Repository::discover(p)
        .with_context(|| format!("Failed to open Git repository from {}", p.display()))
}
