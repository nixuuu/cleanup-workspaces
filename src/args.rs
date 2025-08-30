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

    /// Include ignored files (like build artifacts) as delete candidates
    #[arg(long, action = ArgAction::SetTrue)]
    pub ignored: bool,

    /// Be quiet (only print summary)
    #[arg(long, short = 'q', action = ArgAction::SetTrue)]
    pub quiet: bool,
}
