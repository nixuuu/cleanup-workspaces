use std::fs;
use std::path::Path;

use anyhow::Result;

// Compute size in bytes of a file or directory tree.
// - Uses symlink_metadata to avoid following symlinks (counts link itself).
// - Skips unreadable entries silently.
pub fn compute_size(path: &Path) -> Result<u64> {
    let meta = match fs::symlink_metadata(path) {
        Ok(m) => m,
        Err(_) => return Ok(0),
    };
    let ft = meta.file_type();
    if ft.is_file() || ft.is_symlink() {
        return Ok(meta.len());
    }
    if !ft.is_dir() {
        return Ok(0);
    }

    let mut total = 0u64;
    let entries = match fs::read_dir(path) {
        Ok(e) => e,
        Err(_) => return Ok(0),
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if let Ok(sz) = compute_size(&p) {
            total = total.saturating_add(sz);
        }
    }
    Ok(total)
}
