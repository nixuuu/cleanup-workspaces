use std::path::PathBuf;

#[derive(Clone, Debug)]
pub struct RepoData {
    pub path: PathBuf,
    pub sized: Vec<(PathBuf, u64)>,
    pub estimated: u64,
}
