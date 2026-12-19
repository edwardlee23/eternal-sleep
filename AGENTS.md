# Eternal Sleep

A 2.5D idle JRPG written in Rust with Bevy. A dreamer cannot wake up; four
selves (Valor, Reason, Mercy, Whimsy) fight and sink through the dream on their
own, also while the game is closed. Every tenth depth a Nightmare guards a
memory, and awakening trades progress for a permanent bonus, Lucidity.

Docs, comments and commits are in English.

## Commands

| What | Command |
|---|---|
| Play | `cargo run --release` |
| Format | `cargo fmt` |
| Lint | `cargo clippy --locked --all-targets -- -D warnings` |
| Test | `cargo test --locked` |
| Web version into `dist/` | `bash web/build.sh` (its first lines say what it needs) |
| Licences of the libraries, as in a release | `cargo about generate --locked --fail about.hbs -o THIRD-PARTY.html` |
| Icon files, after changing their art | `cargo test draw_icon -- --ignored` |
| Pacing table | `cargo test pacing_table -- --ignored --nocapture` |

CI runs format (`cargo fmt --check`), the licences, lint and test as the job `check`.

Environment variables for development:

- `ETERNAL_SLEEP_SAVE=<file>` uses another save file. Set it on every test run:
  without it the game plays on in the real save.
- `ETERNAL_SLEEP_SHOT=<file.png>` plays in a hidden window for six seconds,
  saves a picture there and quits. Look at one in each language after changing
  the HUD or the stage.

## Never

- Never use `bevy` in `src/sim/`. The rules run without a renderer, which is
  what makes time away and the tests possible.
- Never write text that players see in Rust code. It goes in every file under
  `assets/locales/`.
- Never add an asset whose licence does not allow redistribution, or without its
  licence beside it. A library's licence has to be in `about.toml`, or CI fails; read
  what it asks for before adding one.

## Rules

- Time away runs through the same ticks as time watched. Do not add a separate
  formula for offline rewards.
- The scene and HUD follow the state in `Game`. Events only trigger effects, so a
  game resumed from a save looks right. `a_resumed_stage_shows_what_a_played_one_does` and
  `a_resumed_interface_shows_what_a_played_one_does` hold this: a system that keeps state of
  its own (a `Local`) and shapes what is seen needs a moment in them.
- A change to what `Game` stores must still read old saves (a serde default), or
  raise `VERSION` in `src/save.rs` and convert them. An unreadable save is moved
  aside, so players would lose their progress. When the format changes, add a save
  written by the last version to `tests/saves/` and to the test in `src/save.rs`;
  never edit one that is there.
- A screen reader names a control after its text, through `src/hud/speech.rs`. A new control
  needs a text, and `every_control_has_a_name_in_every_language` needs to open its page.
- After changing a number in the rules, read the pacing table.
- The game also runs in a browser: no clocks from `std::time`, no `std::fs` and no
  threads outside `src/disk.rs`. CI lints that target too.
- Bevy's API changes with every release. Check the examples of the version in
  `Cargo.lock` before writing against it.

### Adding a language

1. Copy `assets/locales/en.ftl` to the new tag and translate it.
2. Add a variant to `Language` in `src/i18n.rs`, to `ALL` and to each match, and
   its number units to `short_number`. If an AI translated it, `by_ai` says so,
   and the list of languages shows it.
3. Latin and Cyrillic letters are in the font for Traditional Chinese, Hangul in the one for
   Simplified Chinese: add the tag to its list in `assets/fonts/subset.py`. For another script add a font to
   `assets/fonts/subset.py`, its copyright line to `OFL.txt`, and a variant to `Letters`.
4. Run the tests: they check ids, variables and that the font has every glyph.

The fonts hold only the characters that the texts use. When a changed text needs another,
the test says so: run `uv run assets/fonts/subset.py` and commit the fonts with the text.

## Releasing

1. In one pull request, raise `version` in `Cargo.toml` (and `Cargo.lock`) and turn
   the changelog's *Unreleased* into that version.
2. Try it without publishing: `gh workflow run Release`. It also starts each program
   and opens the web version; look at the pictures it leaves (`gh run download`).
3. Tag the merged commit `v<version>` and push the tag. The workflow tests and
   builds on each system, publishes only when all have passed, and then puts the
   web version on GitHub Pages.

A pull request that players will notice adds a line under *Unreleased*.

## Merging and dependency updates

- Every change goes through a pull request, squashed, with `check` green.
- Dependabot's minor and patch updates merge themselves; majors wait for a person.
  Bevy's minor and major releases are left out: do those by hand and look at the
  game.
- Those automatic merges do not start CI on `main` (GitHub does not run workflows
  for its own token). Start it with `gh workflow run CI` when you need it.

## Layout

- `src/main.rs` starts the game through `app::run`; `src/lib.rs` lists the modules.
- `src/sim/`: the rules. `mod.rs` has the state, its check, the ticks and time away, `fight.rs`
  the fight, `growth.rs` what the party becomes, `meetings.rs` who waits beside the way,
  `tests.rs` their tests.
  `src/save.rs`: the save, also as text to take along, kept in files by `src/disk.rs` and
  in the browser by `src/browser.rs`. `src/i18n.rs`: languages.
  `src/settings.rs`: what the player can change.
- `src/sprites.rs`: pixel art as text. `src/stage.rs`: the 3D scene. `src/moves.rs`:
  how everyone moves when they act, and what is seen of it, as data. `src/scenery.rs`: what
  stands around the floor in each place. `src/matter.rs`: the material of all of it, with a
  short shader (`matter.wesl`, and `matter_shadow.wesl` for its shadows), since browsers take
  seconds over Bevy's own.
- `src/sound.rs`: effects and music, made in code when the game starts.
- `src/hud/`: the interface. `mod.rs` has the cards and what each button does, `pages.rs`
  the pages and what can be chosen on them, `book.rs` the book, `talk.rs` what the four
  say to each other, `labels.rs` the texts that follow the game, `numbers.rs` the numbers
  that rise from a figure, `widgets.rs` the colours, texts, buttons and bars it is made of,
  `layout.rs` the shapes for phones, `keys.rs` and `pad.rs` the keyboard and the gamepad,
  `speech.rs` what a screen reader is told,
  `tests.rs` their tests. `src/app.rs`: clock, window, wiring.
- `web/`: the page, the worker that keeps the game for playing offline, and their test,
  `smoke.cjs`.
- `assets/`: locales, the fonts and the icon, compiled into the program. `build.rs`
  gives the icon to the Windows program.

## Status

Playable: battle, growth, offline progress, ten memories, an ending, awakening, English,
Traditional Chinese, AI translations into German, Spanish, French, Brazilian Portuguese, Russian, Japanese, Korean and Simplified Chinese, sound,
keepsakes (equipment), lessons and second arts for Lucidity, burdens of the deep Nightmares,
meetings, talk among the four, a book with goals, vows after the ending, keyboard and gamepad, a web version that
can be installed.
