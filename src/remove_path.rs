use std::fs;
use std::path::Path;

use anyhow::{Context, Result};

pub fn remove_path(path: &Path) -> Result<()> {
    if path.is_dir() {
        fs::remove_dir_all(path).with_context(|| format!("remove_dir_all {}", path.display()))?
    } else {
        fs::remove_file(path).with_context(|| format!("remove_file {}", path.display()))?
    }
    Ok(())
}
