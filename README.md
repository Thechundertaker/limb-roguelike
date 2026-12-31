# Proteusamphitheātrum

A grid-based, turn-based roguelike for Windows, Linux and Android, drawn in ASCII, where your body is
your build. You start as a random handful of parts, and everything you fight
is made of parts too: cut a claw off a crab, pick it up, and graft it onto
your own arm. Limbs are gained, swapped, grafted and lost, and the body you
end a fight with is rarely the one you started it with. Written in Rust with
[macroquad](https://docs.rs/macroquad).

![A Hive floor: you are the @, with your parts listed on the right](docs/screenshot.png)

- Nine groups of creatures, 75 species in each, and every floor mutates
  its own versions of them.
- Every part of a body has its own HP, attacks and quirks, and all of it can
  be yours: legs, heads, wings, venom glands, a phoenix's ash heart.
- Rotting parts turn into mulch, which heals you, grows new slots and
  evolves what you have.
- Floors only go down. Break the guardian's seals, then pick one of two floors
  at the stairs. Every fifth floor is an arena with a boss in it.
- A run can be won or go on forever, and death is final.

## Playing it

On Windows, Linux or Android you can skip the build: download the latest release
from the [releases page](https://github.com/Thechundertaker/limb-roguelike/releases).
On Windows, unzip `proteusamphitheatrum-<version>-windows.zip` and run
`proteusamphitheatrum.exe`. On Linux, run
`tar xzf proteusamphitheatrum-<version>-linux.tar.gz`,
`cd proteusamphitheatrum-<version>-linux` and `./proteusamphitheatrum` (needs glibc
2.34 or newer: Ubuntu 22.04+, Debian 12+, Fedora 35+). On an Android phone or
tablet (Android 8 or newer), open `proteusamphitheatrum-<version>-android.apk`
and allow your browser or file app to install it when Android asks. A newer
version installs over the old one and keeps your run.

To build it yourself:

1. Install Rust from <https://rustup.rs> (stable, 1.80 or newer).
2. On Linux, you may need the usual graphics/input libraries:
   `sudo apt install libx11-dev libxi-dev libgl1-mesa-dev libasound2-dev`.
   Windows and macOS need nothing extra.
3. From the repo folder:

```sh
cargo run --release            # random seed
cargo run --release -- --seed=42   # replay the same floors
cargo run --release -- --arena=crab   # fixed test hall against one creature
cargo run --release -- --gear  # spawn one of every item at your feet
cargo run --release -- --touch # phone layout, using the mouse for touch
cargo test                     # run the rule tests (no window needed)
```

`--seed=N` gives the same floors every time: the same rooms, creature types,
encounters and gear on each floor, regardless of what you did above. It accepts
a run's subject code (`--seed=K7Q-4MX`) too.

`--arena=` takes `rat`, `cat`, `dog`, `beetle`, `hound`, `crab` or `ape`, and
can be combined with `--seed=` and `--gear`. It doesn't start a generated
floor; instead it launches the old fixed test hall (a single hand-made map with
no rooms or stairs and everything in plain sight) with the creature a few steps
away.

Every key and mouse action is in [CONTROLS.md](CONTROLS.md), and `?` shows
them in the game.

Your choices in Customise UI, zoom level, panel sizes and window size are
saved between runs in a small `key=value` file:
`$XDG_CONFIG_HOME/game/settings.txt` or `~/.config/game/settings.txt` on
Linux, `~/Library/Application Support/game/settings.txt` on macOS,
`%APPDATA%\game\settings.txt` on Windows (or `settings.txt` in the current
folder if those can't be written; `game` is the game's original name). Delete
it to reset.

## More to read

| For | Read |
| --- | --- |
| Every rule in the game | [docs/rules.md](docs/rules.md) |
| Every creature and its parts | [docs/creatures.md](docs/creatures.md) |
| Map of the codebase | [docs/code-layout.md](docs/code-layout.md) |
| How to work on the code | [CLAUDE.md](CLAUDE.md) |
| Project handoff: decisions, open items, and pitfalls | [docs/handoff.md](docs/handoff.md) |
| What changed in each version | [patchnotes/](patchnotes) |

## Making a release

Set the version with `scripts/bump.sh <version>` (requires
`patchnotes/<version>.txt`) and merge. Then open the Actions tab on GitHub,
select "Release", click "Run workflow" and enter the version. The workflow runs
the tests, builds the Windows zip, Linux tarball and Android APK, and publishes
all three. The APK is signed with the repository secret `ANDROID_SIGNING_KEY`;
without it, the release publishes without the APK.

`scripts/package-android.sh` builds the APK locally; check the comments at the
top of the script for prerequisites.

## Licence

Required Notice: Copyright (c) 2026 Thechundertaker (https://github.com/Thechundertaker/limb-roguelike)

The game is under the
[PolyForm Noncommercial License 1.0.0](https://polyformproject.org/licenses/noncommercial/1.0.0)
([LICENSE](LICENSE)): you may play, copy, change and share it for any
noncommercial purpose, but not make money from it. This is just a summary; the
full licence text governs.

Libraries, the font and Kenney's sounds keep their own licences, listed in
[THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt).
