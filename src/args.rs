use clap::{ArgAction, Parser};

#[derive(Parser, Debug)]
#[command(
    name = "cleanup-workspaces",
    version,
    about = "Removes files not tracked by Git. Safe by default (dry-run)."
)]
pub struct Args {
    /// Path inside the repository (defaults to current dir)
    #[arg(value_name = "PATH", default_value = ".")]
    pub path: String,

    /// Actually delete files (otherwise dry-run)
    #[arg(long = "yes", short = 'y', action = ArgAction::SetTrue)]
    pub yes: bool,

    /// Also include untracked files (in addition to ignored)
    #[arg(long = "untracked", action = ArgAction::SetTrue)]
    pub include_untracked: bool,

    /// Interactive TUI to select which repos to affect
    #[arg(long, short = 'i', action = ArgAction::SetTrue)]
    pub interactive: bool,

    /// Be quiet (only print summary)
    #[arg(long, short = 'q', action = ArgAction::SetTrue)]
    pub quiet: bool,
}
