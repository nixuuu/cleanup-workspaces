cleanup-workspaces

A simple Rust CLI for cleaning development environments – removes files untracked by Git. By default, it runs in dry-run mode (doesn't delete anything), only displays a list of candidates for removal.

Note: the tool currently supports only Git repositories.

Installation

- Rust (cargo) is required. Build and run locally:

```
cargo build --release
./target/release/cleanup-workspaces --help
```

Usage

```
cleanup-workspaces [PATH] [options]

Arguments:
  PATH         path inside repo (defaults to ".").
               If PATH is not a repository, the tool will scan
               this directory recursively looking for nested Git
               repos and clean each of them.

Options:
  -y, --yes    delete files (without this, only dry-run)
      --untracked  also include untracked files (by default only ignored)
  -i, --interactive  TUI interface for selecting repositories; Enter deletes selected, Esc cancels
  -q, --quiet  fewer logs (only summary)
  -h, --help   help
  -V, --version version
```

Examples

- Show what would be deleted in current repo (by default only ignored files):

```
cleanup-workspaces
```

- Delete ignored files:

```
cleanup-workspaces --yes
```

- Also add untracked files (alongside ignored):

```
cleanup-workspaces --untracked --yes
```

- Point to subdirectory inside repo:

```
cleanup-workspaces path/to/subdir --yes
```

- Scan directory containing multiple repositories and show candidates (dry-run):

```
cleanup-workspaces /path/to/workspaces
```

- Same as above, but delete files:

```
cleanup-workspaces /path/to/workspaces --yes
```

Interactive mode

- Launch TUI interface to select repositories for cleaning (sorted descending by size to recover):

```
cleanup-workspaces -i [PATH]
```

- Controls: up/down arrows = navigation, space = select/deselect, a = select all, n = deselect all, Enter = confirm and delete selected, Esc = cancel (deletes nothing).

- The `--yes` flag is ignored in interactive mode. Deletion happens after pressing Enter in TUI. Exiting with Esc key ends the program with code 0 without changes.

Safety

- By default runs in dry-run mode.
- Never touches the `.git/` directory.
- Only works in repositories with working directory (not bare).
