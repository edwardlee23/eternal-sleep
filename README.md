<img src="web/icon-512.png" width="96" alt="The icon of the game: a pale, sleeping face">

# Eternal Sleep

[![CI](https://github.com/edwardlee23/eternal-sleep/actions/workflows/ci.yml/badge.svg)](https://github.com/edwardlee23/eternal-sleep/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

A 2.5D idle JRPG about a dreamer who cannot wake up, built with
[Bevy](https://bevy.org).

![The party defeats the Librarian and a memory returns, two of the four talk about it in the Clockwork Orchard, and a Surge strikes a Nightmare of the deep in the Paper Sea](docs/screenshot.gif)

You are asleep. Four figures with your face, Valor, Reason, Mercy and Whimsy,
fight their way down through the dream, and they keep sinking while you are
away. Every tenth depth a Nightmare guards one of the memories you lost.

- **Idle**: battles run on their own. Time away, up to 24 hours, is played out
  when you come back.
- **Bonds**: the party spends its Reverie on them by itself, or leaves that to you.
- **Your part**: release the Surge when it is full, and choose who grows first.
- **Keepsakes**: Nightmares, and now and then other fights, leave things behind that
  change how the hero who wears them fights.
- **Watch** the Nightmares: each has an art of its own and glows before it uses it. A
  Surge at that moment breaks it.
- **Awaken** once depth 20 is cleared to start over with Lucidity, a permanent bonus
  that also pays for lessons and for a second art for each of the four. Later the dreamer
  can do so without you, once a sleep gets nowhere.
- **Meetings**: now and then somebody waits beside the way, with two answers to choose from.
  Whoever is not answered goes by and leaves a little.
- **Talk**: the four say something to each other now and then, about the place, a fall or a
  memory. The settings can turn it off.
- **A book** of whom the party met, what it found, and what there is left to do.
- **An ending** for whoever finds all ten memories. The dream goes on after it, with vows
  that make a sleep harder and pay for it in Lucidity.
- **Sound**: effects and a music box, made by the game itself. The tune is missing
  its last bar, as long as a memory is, and each place plays it in its own way. It is
  silent behind other windows.
- **Languages**: English, Traditional Chinese (繁體中文), and as AI translations German
  (Deutsch), Spanish (Español), French (Français), Brazilian Portuguese (Português), Russian (Русский), Japanese
  (日本語), Korean (한국어) and Simplified Chinese (简体中文). The game follows the
  system until you pick another in the settings. Corrections are welcome.
- **Screen readers**: on the desktop and in the browser every button is named after its text, and the game tells
  what matters as it happens (a new depth, a Nightmare, a fall, a memory). R tells how things
  stand. *News* in the settings silences it.

## Play

**[Play in the browser](https://edwardlee23.github.io/eternal-sleep/)**: about 9 MB to
download, and it needs WebGL 2. Phones will do, held either way. The save stays in
that browser, until you take it along. The surroundings are not blurred there as they
are in the programs below.

It can be installed, and then also starts without a connection: in Chrome and Edge with
*Install* in the address bar or the menu, on an iPhone with *Share*, *Add to Home
Screen*. A browser keeps the save of an installed game more carefully.

### Programs

Download the archive for your system from the
[latest release](https://github.com/edwardlee23/eternal-sleep/releases/latest),
unpack it and start `eternal-sleep`. The programs are not signed, so the system
warns the first time:

- **Windows** (x64): choose *More info*, then *Run anyway*.
- **macOS** (Apple silicon): open it once, then allow it under *System Settings*,
  *Privacy & Security*, *Open Anyway*.
- **Linux** (x64): needs a Vulkan driver, ALSA and udev, which desktop systems have.

`SHA256SUMS.txt` on the release page has the checksum of each archive.

### From source

You need [Rust](https://rustup.rs) 1.100 or later. Linux also needs
[Bevy's system packages](https://github.com/bevyengine/bevy/blob/main/docs/linux_dependencies.md).

```sh
git clone https://github.com/edwardlee23/eternal-sleep
cd eternal-sleep
cargo run --release
```

### Keys

| Key | Action |
|---|---|
| Space | Release the Surge, or turn a page |
| 1 to 4 | Deepen a bond |
| B | Bonds deepen by themselves, or only by hand |
| Tab, Shift+Tab | Go from button to button; Enter or Space presses one |
| Esc | Close a page, or let go of a button |
| T | Turn to whoever waits beside the way |
| M | Memories |
| J | The book |
| Arrows, Page Up, Page Down | Move a long page |
| O | Settings: bonds, awakening, language, volumes, text size, calm motion, talk, news, full screen |
| L | Languages |
| R | Tell a screen reader how things stand |
| F11 | Full screen |

### Gamepad

| Button | Action |
|---|---|
| Left stick, D-pad | Go from button to button in that direction |
| Lower button (A, ✕) | Press the button, or turn the page |
| Right button (B, ○) | Close the page, or let go of the button |
| Left button (X, □) | Release the Surge |
| Upper button (Y, △) | The book |
| Right stick | Move a long page |
| Start | Settings |
| Select | Turn to whoever waits beside the way |

The programs save every 15 seconds and when they close, in `eternal-sleep/save.json`
under your user data folder (`%APPDATA%` on Windows, `~/.local/share` on Linux,
`~/Library/Application Support` on macOS).

To go on in another browser or on another computer, choose *Copy save* in the
settings, bring the text there, and choose *Paste save*. The dream that was there is
kept beside the save.

## Development

Commands, rules and how to add a language are in [AGENTS.md](AGENTS.md).

## License

The code, art and text are under the [MIT License](LICENSE). The fonts, subsets
of [LXGW WenKai TC](https://github.com/lxgw/LxgwWenkaiTC),
[LXGW WenKai GB](https://github.com/lxgw/LxgwWenkaiGB) and
[Klee One](https://github.com/fontworks-fonts/Klee), are under the
[SIL Open Font License](assets/fonts/OFL.txt). The libraries inside and their
licences are in `THIRD-PARTY.html`, in each archive and
[with the web version](https://edwardlee23.github.io/eternal-sleep/THIRD-PARTY.html).
