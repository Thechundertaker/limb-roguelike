# Instructions for coding agents

This file is for agents that load `AGENTS.md` by themselves, such as Google
Antigravity. It is short on purpose: the full rules are in `CLAUDE.md`, which
is written for every agent despite its name, and which Antigravity does not
load by itself.

**Before your first change, read these with your file tool:**

1. [CLAUDE.md](CLAUDE.md), whole. How to work here, what you may finish
   without asking, code rules, checks, tests by subject, releases. It is over
   Antigravity's 24,000-byte limit for a rule file, so don't include it in
   one: its end would be cut off.
2. [docs/handoff.md](docs/handoff.md), whole. What the game is, what its
   owner has decided, what is open, and traps the code doesn't show.

Then only what the task needs. `docs/code-layout.md` says which file holds what.

**The rules that cost most when missed:**

- Chig (`Thechundertaker` on GitHub) owns the design. Ask before changing what
  the game is. Don't reopen what `docs/handoff.md` lists as settled.
- This repo is public. No keys, private links, real names or emails, in files,
  commits or pull requests.
- Never push to `main`. Branch, open a pull request, read your own diff, and
  merge only when every CI check has passed.
- Before a pull request: `cargo fmt --check`,
  `cargo clippy --release --all-targets -- -D warnings` and
  `cargo test --release`.
- Source only, no builds or other binaries.
- A change players notice raises the version by 0.0.1 with
  `patchnotes/<version>.txt` and `scripts/bump.sh`. Docs-only changes don't.
- Lore, descriptions, dialogue and endings are for a human writer: open an
  issue instead of writing them. `CLAUDE.md` says what goes in it.
- Some of the late game is left out of the rules and patch notes on purpose.
  See "Kept quiet on purpose" in `docs/handoff.md` before writing about it.

When a rule changes, change it in `CLAUDE.md`, not here.
