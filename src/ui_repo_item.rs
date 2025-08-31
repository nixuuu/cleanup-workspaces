use std::path::PathBuf;

#[derive(Clone, Debug)]
pub struct UiRepoItem {
    pub path: PathBuf,
    pub estimated_bytes: u64,
    pub files: usize,
}
