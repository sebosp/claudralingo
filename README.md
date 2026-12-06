# Claudralingo

Learn to type without looking, on a normal keyboard or a split one like the Corne, layers
included. The lessons add two keys at a time and keep the ones you just learned; drills for the
weak fingers stop before the hand tires. The same app teaches Chinese characters (HSK 1 to 4,
traced with a pen, then typed in pinyin), Spencerian and Copperplate penmanship, and guitar
notes.

It is made with [Bevy](https://bevyengine.org), runs on Linux, Windows, Android and in the
browser: **[play it at sebosp.github.io/claudralingo](https://sebosp.github.io/claudralingo/)**,
your progress stays in the browser. The touch typing exercises come from
[Klavaro](https://sourceforge.net/projects/klavaro/).

## Download

| Platform        | How to get it                                                                                                       |
| --------------- | ------------------------------------------------------------------------------------------------------------------- |
| Web             | [sebosp.github.io/claudralingo](https://sebosp.github.io/claudralingo/), a browser with WebGPU or WebGL2, built from `main` |
| Linux x86_64    | `claudralingo-linux-x86_64.tar.gz` of the [releases](https://github.com/sebosp/claudralingo/releases), or the Arch packages, see [Install on Arch Linux](#install-on-arch-linux) |
| Android (arm64) | `claudralingo-android-arm64.apk` of the releases (a debug signature: allow the unknown source)                     |
| iOS             | the simulator build of the releases; a device needs an Apple signing identity, the project is in `mobile/`          |
| Windows x86_64  | `claudralingo-windows-x86_64-setup.exe` of the releases, an installer (unsigned: Windows asks to confirm the unknown publisher) |
| macOS           | from the sources with cargo, see [Build](#build); no build is published yet                                         |

## Screenshots

![A basic lesson on the Corne](docs/screenshots/typing.png)

![The summary at the end of a drill](docs/screenshots/summary.png)

![A hanzi word being traced](docs/screenshots/hanzi.png)

![The penmanship push-pulls](docs/screenshots/penmanship.png)

![The lessons panel](docs/screenshots/lessons.png)

## Install on Arch Linux

`packaging/arch/PKGBUILD` builds `claudralingo-git` from the sources of GitHub,
`packaging/arch-bin/PKGBUILD` packages `claudralingo-bin` from the Linux build of a release
(nothing to compile, for the laptops). Both install a menu entry and its icon:

```sh
cd packaging/arch && makepkg -si        # or packaging/arch-bin
```

## Build

Every native build links with mold (`.cargo/config.toml`, clang and mold are needed). `cargo dev`
is `cargo run --features dynamic`: bevy as a shared library, for the local runs only. The release
binaries are built without it and copied to other machines, they do not depend on
`libbevy_dylib.so`.

```sh
cargo dev                                # native, bevy linked dynamically, fast rebuilds
cargo run --release                      # native
cargo test                               # the Klavaro port and the layouts
trunk serve --release                    # browser, http://127.0.0.1:8080
trunk build --release                    # browser, into dist/
```

## How it works

Every screen, exercise and setting is described in [docs/features.md](docs/features.md).

## Credits and license

- The exercises (`data/klavaro`) and the tutor logic come from Klavaro 3.14, GPL-3.0-or-later,
  Copyright (C) 2005-2021 Felipe Emmanuel Ferreira de Castro and the Klavaro authors
  (`data/klavaro/AUTHORS`). Claudralingo is therefore GPL-3.0-or-later too, see `LICENSE`.
- The look and the animations of the keyboard are inspired by
  [Layer Tutor](https://layer-tutor.pages.dev/), no code was copied.
- The widgets, the Fira fonts and the dark theme come from bevy_feathers.
- The hanzi data: HSK words (MIT), Make Me a Hanzi strokes (Arphic Public License), the kinds of
  the strokes of cnchar-order (MIT), audio-cmn recordings (CC BY-SA), Noto Sans CJK SC (OFL), the
  stroke matching of Hanzi Writer (MIT), see
  `assets/hanzi/LICENSES.md`; the pinyin dictionary of `inputx-pinyin` (MIT or Apache-2.0).
- The quotes (CC0-1.0, Quotables) and the affirmations (MIT, vowmi; ISC, motivations), see
  `data/quotes/LICENSES.md`.
- The words of the lessons: SCOWL 2020.12.07 by Kevin Atkinson (permissive, see
  `data/scowl/Copyright`), filtered by `scripts/prepare_words.py`.
- The Dutch dictionary of the marked words: the English Wiktionary as extracted by
  [kaikki.org](https://kaikki.org/dictionary/Dutch/) (CC BY-SA 4.0), see `data/nl/LICENSES.md`;
  the uses of the words from [Tatoeba](https://tatoeba.org) (CC BY 2.0 FR), fetched online.
- The penmanship: the measurements and the letter sequences of the *Theory of Spencerian
  Penmanship* (1874, public domain); the default proportions as shipbrook.net/guidelines and
  the IAMPETH sheets give them, no code copied.
