# Instructions for coding agents

This file is for agents that automatically load `AGENTS.md`, such as Google
Antigravity. It is intentionally short: the full rules live in `CLAUDE.md`,
which applies to every agent despite its name, but Antigravity does not load it
automatically.

**Before your first edit, read these files in full:**

1. [CLAUDE.md](CLAUDE.md) — how this project works, what you can finish
   without asking, coding rules, checks, the test index, and releases. It is
   larger than Antigravity's 24,000-byte rule-file limit, so don't include it as
   a rule file or the end will be truncated.
2. [docs/handoff.md](docs/handoff.md) — what the game is, Chig's settled
   decisions, open work, and non-obvious pitfalls that aren't clear from the
   code alone.

After that, read only what your task touches. `docs/code-layout.md` maps out
which file handles what.

**The rules that hurt most to miss:**

- Chig (`Thechundertaker` on GitHub) owns the design. Ask before changing core
  gameplay or design, and don't reopen decisions listed as settled in
  `docs/handoff.md`.
- This repository is public. Keep keys, private links, real names, and emails
  out of files, commits, and pull requests.
- Never push to `main`. Work on a branch, open a pull request, read your own
  diff, and merge only once every CI check passes.
- Before opening a pull request, run `cargo fmt --check`,
  `cargo clippy --release --all-targets -- -D warnings`, and
  `cargo test --release`.
- Commit source only; no build outputs or other binaries.
- Player-visible changes bump the version by 0.0.1 using
  `patchnotes/<version>.txt` and `scripts/bump.sh`. Docs-only changes don't.
- Lore, descriptions, dialogue, and endings go to a human writer: open an issue
  instead of writing them. See `CLAUDE.md` for what to include.
- Parts of the late game are intentionally omitted from the rules and patch
  notes. Read "Kept quiet on purpose" in `docs/handoff.md` before writing
  anything about them.

When a rule changes, update `CLAUDE.md`, not this file.
