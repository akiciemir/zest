# Contributing

1. Fork the repository and create a branch from `main`.
2. Make the change. Keep it small and focused.
3. Run the checks before committing:

   ```powershell
   cargo fmt
   cargo clippy --all-targets -- -D warnings
   cargo test
   ```

4. Add a test for new behavior when it can be tested without a real desktop session.
5. Keep every file under `src/` at 10 KB or less. Split a larger one into a folder with its name, for example `src/ui.rs` into `src/ui/`. A file that cannot be split may reach 10.5 KB.
6. Keep `README.md` (English) and `README.tr.md` (Turkish) in step.
7. Use [Conventional Commits](https://www.conventionalcommits.org/) for commit messages, for example `fix: keep Start closed after Win+F`.
8. Open a pull request that says what changed and why.

By contributing, you agree that your contribution is licensed under GPL-3.0.
