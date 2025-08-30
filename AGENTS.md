# Repository Guidelines

## Project Structure & Module Organization
- `src/main.rs`: CLI entrypoint; orchestrates calls only.
- `src/args.rs`: single item — `Args` struct (CLI options).
- `src/open_repo.rs`: single item — `open_repo` function.
- `src/collect_candidates.rs`: single item — `collect_candidates` function.
- `src/remove_path.rs`: single item — `remove_path` function.
- `Cargo.toml`: crate metadata and dependencies (`clap`, `git2`, `anyhow`).
- `README.md`: usage and examples.
- `target/`: build artifacts (ignored by Git).

## Build, Test, and Development Commands
- Build debug: `cargo build` — compiles with debug info.
- Build release: `cargo build --release` — optimized binary in `target/release/`.
- Run (dry‑run): `cargo run` — lists untracked files; does not delete.
- Run (delete): `cargo run -- --yes` — removes untracked files.
- Include ignored: `cargo run -- --ignored --yes` — also removes `.gitignore`d items.
- Format: `cargo fmt` — rustfmt formatting.
- Lint: `cargo clippy -- -D warnings` — enforce clippy warnings.

## Coding Style & Naming Conventions
- Rust 2021 edition; 4‑space indentation; line width ~100.
- Modules/files: `snake_case` (e.g., `cleanup.rs`). Types/traits: `CamelCase`. Functions/vars: `snake_case`.
- Prefer `anyhow::Result` for CLI fallible paths; add `context()` to errors.
- Keep CLI options explicit and safe by default (dry‑run unless `--yes`).
 - One file = one item: each source file must define exactly one public function, trait, or struct (plus necessary `use` statements and derives). `main.rs` should only contain `main()` and module wiring.

## Testing Guidelines
- No tests yet. Add unit tests under `#[cfg(test)]` blocks or integration tests in `tests/`.
- Name tests after behavior (e.g., `lists_untracked_files`, `skips_git_dir`).
- Run all tests: `cargo test`.
- For filesystem tests, use temporary dirs and initialize a test repo (`git init`).

## Commit & Pull Request Guidelines
- Use Conventional Commits: `feat:`, `fix:`, `docs:`, `refactor:`, `chore:`.
- Scope PRs narrowly; include a clear rationale, CLI examples, and before/after behavior.
- Link related issues; mention breaking changes in the body with migration notes.
- Keep diffs focused; avoid unrelated formatting changes (run `cargo fmt` as a separate commit if needed).

## Security & Configuration Tips
- Never delete inside `.git/`. Preserve dry‑run by default; require `--yes` to mutate.
- Test `--ignored` carefully; verify candidates before enabling deletion in CI or scripts.
- Avoid running as root unless necessary; respect repository boundaries discovered by `git2`.
