> Imported into claudralingo on 2026-11-11 with its history (the `guitar-exercises`
> repository): the guitar is a mode of claudralingo, see the Guitar card of its main menu and
> the Guitar tab of its settings. The build and install instructions below are those of the
> old repository and no longer apply.

# Guitar Exercises

Finger drills and note reading for the guitar and the bass, made with [Bevy](https://bevyengine.org)
0.20. It listens to the instrument through the microphone to check what is played, or the notes can
be tapped on the screen. It runs on Linux, Windows, macOS, Android and in the
browser: <https://sebosp.github.io/guitar-exercises/>.

## The games

### Finger drills

The four fingers of the fretting hand (1 index, 2 middle, 3 ring, 4 pinky) in every order, up the
strings, one fret higher, and back down in the reverse order. The tablature, the main view, shows
the notes coming in the colors of the fingers; a tap on one plays it without a microphone.

The finger drills are the sequences, numbered 01, 02... as the lessons of the typing (the header
shows "Sequence 03/48" and the order of the fingers between ‹ and ›, the arrows go to the one
before or after). A sequence goes up the strings and back down, one fret higher at each turn,
until the first finger has played its start fret an octave up: from fret 1 the last trips
are 13-14-15-16 up and 17-16-15-14 down. The levels are grouped by hand
shape, from the easiest:

| Group | Shape                          | Frets of the fingers                                   |
| ----- | ------------------------------ | ------------------------------------------------------ |
| 1     | One finger per fret            | 1 2 3 4                                                |
| 2     | Index stretch                  | 1 3 4 5 (nothing on fret 2)                            |
| 3     | Pinky stretch                  | 1 2 3 5                                                |
| 4     | Middle-ring stretch            | 1 2 4 5                                                |
| 5     | Index anchor, next string      | index on a string, the others on the next one          |
| 6     | Index anchor, skip a string    | index on a string, the others two strings higher       |
| 7     | Wide span                      | 5 7 9 10, higher on the neck where the frets are close |
| 8     | Index anchor, skip two strings | index on a string, the others three strings higher     |

Each group has the 6 orders of the fingers that are not rotations of each other (1-2-3-4, 2-3-4-1,
3-4-1-2 and 4-1-2-3 loop into the same pattern), 1-2-3-4 and 4-3-2-1 first. A small diagram shows
each shape: the frets, and a dot of the finger's color on each one played (the fingers have the
same colors everywhere, in every theme). The accuracy and the speed (notes per minute) are recorded.

The drill screen works as the typing exercises do. A bar at the top shows how far the round is.
The score is on top and the tablature under it, by the hand (it may fold away one day, as
the keyboard of the typing): four bars, the one before the current bar, the current one and the
two after it, column for column with the same bar lines, the notes with their lengths (black
quarter and eighth notes, white half notes, the rhythm of the score for a song). The fretting
hand of the touch typing sits centered and fixed at the bottom, in the same finger colors: the
finger of the next note lifts and glows. The top row has the fingering, the accuracy and the
notes in time. In the middle of the screen, read together: the note to play, big, and at its
right the note heard (each in a box of a fixed width, written from its left, so a sharp or a
flat never moves anything) with its frequency in Hz between three arrows a side (`tuner::spawn_arrow_tuner`,
2026-11-28). The arrows light by how far it is: one within 30 cents (yellow), two within a
semitone, three further (red), on the left when sharp (go down), on the right when flat (go up);
in tune the note heard turns green. No words ("Target", "Play a note"): the places say it.
The notes played wear how they went, in the tablature and on the score, as the characters typed
in the touch typing (`CHAR_CORRECT`, `CHAR_RETOUCHED`, `CHAR_WRONG`): green right (and in time,
against the player's own median delay, on the clock), yellow right after a wrong note or off the
beat, red a slot gone by without its note. The finger of a note stays up on the hand for
the length of the note, then the next one rises. The header is the toolbar of the typing (main menu, F5, lessons, statistics, help) and
hides while a round is played, keeping its place.
After 7.5 s without a note in the middle of a round it pauses; Space or
Enter pauses it too and goes on (Space in the count-in stops it) (the time paused does not count, the metronome keeps its beat). F5
plays the round again. At the end the results come in columns (the tempo in BPM, or the notes
a minute without the metronome; the accuracy; the notes in time) with the change since the last
round, the grade and its stars, the accuracy against the goal, and what kept a round from being
clean. No buttons, as in the typing exercises: Enter or a click goes to the next level, or plays
the round again when it did not pass; the target is raised in the metronome section.

The metronome icon of the top bar (a gear until 2026-11-28) shows or hides the metronome section: the metronome icon turns it on or
off, beside the beats of the bar, then the tempo and the target. With the metronome on (the
default), Space starts a round: two bars of clicks, "Ready..." on the first and "Set..." on the
second, then "GO" and the notes come at their time, each in a slot (halfway to the notes around it, 80 ms
later for the microphone). A right note in its slot counts, a slot without it is missed; more
misses than a pass leaves (20% of the notes) stop the round, failed. The target tempo is the
difficulty's (100 BPM on Normal); the tempo starts at 60 and is set on a slider (the target
marked at 100%, up to 120%) or with - and +. Without the metronome a round waits for each note.
The speaker icon of the drill's top bar (lit when on; a setting with words until 2026-11-28),
on by default (saved as `play_notes`, the old off not kept), plays the note to play at its time
on a neutral piano voice (`metronome::piano`: stretched partials, the high ones softer and
shorter, a soft hammer; the plucked string before sounded harsh), to train the ear and the time. The notes per beat are no longer a setting: the score shows the rhythm
(quarter notes, the value kept from older settings files). A round is clean
when 90% of the notes are right and 80% are in time: one slot after the previous note, near the
player's usual place in the slot (a steady delay of the microphone is fine, drifting from the
clicks is not). After a clean round the tempo goes up 5 BPM, up to the target; a clean round at the
target completes the lesson, and the target can be raised. After a round under the goal the tempo
stays, after a second one in a row it goes down 5 BPM. The clicks are short bursts of noise, without
a pitch for the microphone to hear as a note.

### Scales

A scale chosen on the page (the root, the family: major, harmonic minor, melodic minor or
pentatonic, and the mode: Dorian, Phrygian dominant, Lydian augmented...) played three notes per
string (two for the pentatonics) from its root on the lowest string, the fingers of the position
shown. Each row has a run (1 2 3 4 5...) and the sequences in groups of 2 to 6 notes (1 2, 2 3,
3 4... then 1 2 3, 2 3 4...), up and back down (6 5 4, 5 4 3...). The rows play the position on
adjacent strings, then skipping 1 string, then 2 strings (the low E, D and B, then the A, G and
high e). Each scale and mode keeps its own progress.

### Stretches

Growing gaps: the four fingers 2 frets apart on one string. Growing shifts: one finger per fret
moving up the neck by jumps that grow (fret 1, 3, 6...), back down on the next string.

The scales have their own page (from the menu, or the drills page): the runs and sequences, and
the notes of the scale in every order, like the fingers: windows of 2, 3 or 4 notes played as
2-1 (2 1, 3 2, 4 3...), 1-3-2 (1 3 2, 2 4 3...), 1-3-2-4 and the 23 orders of 4 notes.

### Statistics and help

The statistics, the help and the settings have their buttons on top of every screen. As in
claudralingo: the streak of days with the daily goal of minutes met (10 by default, the
minutes counted between the notes played), today, the notes a minute and the accuracy of the last
30 days, the calendars of two months, the rounds by type, then every drill and note. The help
opens on the first start, from the menu and with F1.

### Stars, tiers and the extra exercises

The grades are those of the touch typing (`lessons::Grade`): Good from 80% of the notes right
(one star, green), Great from 92% (two, gold), Legendary with every note right (three, indigo),
scaled by the Difficulty. Good opens the next exercise of the row, three in a row open the next
row. The menu is the lessons path of the typing, drawn by the same code from the same data
(`lessons::guitar_sections`, `ui::spawn_section`): a row of drills or of the scale is a section,
an exercise a tile with its grade, the songs, Learn notes and Find them all the last section. A
lesson ahead opens with a click unless "Lock the lessons" is on, as in the typing. The scale is
chosen in the Guitar tab of the settings. The tempo tiers (Basic, Medium 160, Advanced 240,
Legendary 360 notes a minute) still show on the songs.

The extra exercises appear at 30 stars: the scales skipping 3 strings or more (more than four
strings apart), the wider gaps, the bigger shifts.

### Songs

Guitar Pro files (GP3, GP4, GP5, GP6 `.gpx`, GP7 and later `.gp`, read with the `guitarpro`
crate), dropped on the window, opened with the dialog (the desktops and the browser), or copied to
the `songs` folder of the saves (the way in on Android). A song is played a section at a time: its
markers, or a few bars at a time, and the whole song; the track is chosen when the file has
several. The tablature and the staff show the notes of the score; a chord shows its
highest note and any of its notes is right. The speed is a percent of the tempo of the score, from
60% up to the target (100%, or more to play it faster than written), with the same rules as the
tempo of the drills, the notes checked against the rhythm of the score.

### Learn notes (staff to fretboard)

A note on the staff (treble clef for the guitar, bass clef for the bass, written one octave above
the sound as usual), to play on the instrument or tap on the fretboard. A new note is introduced
with its name, its line or space with the mnemonic, and every place it is on the fretboard; then it
is asked again and again, with a review of an older note between two questions on it, until it is
answered right 3 times in a row (setting) without a hint. Then the next note comes.

The notes come from the middle of the staff outwards: the lines and spaces first, the ledger lines
later, the sharps and flats last when they are on in the settings. A pause shows the hints step by
step: the letters of the lines and spaces, then the name, then the places on the fretboard.

The mnemonics, from the bottom:

| Clef   | Lines                               | Spaces                       |
| ------ | ----------------------------------- | ---------------------------- |
| Treble | E G B D F, Every Good Boy Does Fine | F A C E, FACE                |
| Bass   | G B D F A, Good Boys Do Fine Always | A C E G, All Cows Eat Grass  |

### Find them all

Three levels, the letters of the lines and the spaces always next to the staff:

1. The shapes, a tutorial: the same note on the next string (5 frets back, 4 to the B string),
   the octave two strings and two frets up (three across the B string), three strings up and
   three frets down, twelve frets up the string, then every C together. The shapes come from the
   tuning; the notes are linked by lines on the fretboard and played out loud, and the first time
   each one is tapped before the next page. It opens the first time and stays reachable.
2. Every octave: a letter, all its octaves on the staff, every place of all of them.
3. One octave, after 5 notes found in every octave: a note on the staff, every place of it. The
   notes are the ones learned in "Learn notes" (the first five at least), the ones with mistakes
   or slow answers more often.

### Settings and statistics

The theme (dark, light, Catppuccin Mocha and Latte, Tokyo Night, Storm and Day, Gruvbox, Nord,
Dracula), the instrument (guitar 6 to 8 strings, bass 4 to 6), the tuning (standard, drop, half step down,
or each string a semitone up or down, a 5-string bass with its low string in A for one), the frets
(12 by default, up to 24), left-handed, the microphone with its noise gate, the hint delay, the
sharps and flats of the note games, the scale as three dropdowns on one line (root, type, mode;
the mode list follows the type). Since 2026-11-28 the tuner with its cents, the note names (always
shown), the daily goal (10 minutes) and the answers that clear a note (3) are no longer settings. The statistics show every drill played and every note with its
accuracy, its time to answer and the hints.

The window is scaled to fit its size (a big screen or the full screen shows everything bigger, a
phone not under 75%), and zoomed over that with Ctrl (Cmd on macOS) and the mouse wheel, a pinch
of the trackpad or of two fingers on a touch screen, Ctrl+= Ctrl+- Ctrl+0 or the buttons of the
settings: to read it from the instrument a few steps away. F11 (or Cmd+Ctrl+F on macOS) toggles
the full screen; in the browser F11 and Ctrl are the browser's. A setting changed on a screen
keeps its scroll.

The settings and the progress are saved on the device: `~/.config/guitar-exercises/` on Linux,
`~/Library/Application Support/guitar-exercises/` on macOS, `%APPDATA%\guitar-exercises\` on
Windows, the app storage on Android, the `localStorage` of the browser on the web. The progress is
kept per instrument and number of strings (`guitar-6`, `bass-4`...).

## The microphone

The samples of the default input are decimated to about 12 kHz and their pitch is found with YIN;
a pitch held for about 50 ms is a note, a new pluck of the same note counts again. Every note from
A0 (the low string of a 5-string bass tuned a whole tone down) up is heard. A clip-on pickup or a plugged-in audio
interface works best; with a microphone, turn up the noise gate in a noisy room.

- Desktop: the default input device of the system (cpal: ALSA, CoreAudio, WASAPI). On macOS the
  system asks for the microphone for the Terminal the first time.
- Android: the app asks for the `RECORD_AUDIO` permission at the first start.
- Web: the browser asks for the microphone; the echo cancellation, noise suppression and automatic
  gain of the browsers are turned off, they eat the notes. The audio starts after the first click
  or touch on the page.

## Building

```sh
cargo run --release           # native
cargo dev                     # native, bevy as a shared library for fast incremental builds
cargo test
trunk serve                   # the web version, http://127.0.0.1:8080
cd mobile && cargo apk build --release --lib   # Android, needs the SDK, the NDK and cargo-apk
```

Linux needs `libasound2-dev libudev-dev libwayland-dev libxkbcommon-dev`, and `mold` and `clang`
for the linker set in `.cargo/config.toml`.

The GitHub workflows build the web version for GitHub Pages (`pages.yml`, the Pages source must be
"GitHub Actions") and the Linux, Windows, macOS and Android builds (`builds.yml`), attached to a
release for the tags `v*`. The APK is signed with the release key of the repository secrets
`ANDROID_KEYSTORE_BASE64` and `ANDROID_KEYSTORE_PASSWORD`, with a debug key without them.

### Checking the screens without an instrument

`GE_SCREENSHOT=out.png` opens a screen, plays a few notes by itself, saves a screenshot and exits:

```sh
XDG_CONFIG_HOME=/tmp/ge GE_SCREENSHOT=drill.png GE_SCREEN=drill GE_PLAY=6 GE_MISS=1 cargo run
XDG_CONFIG_HOME=/tmp/ge GE_SCREENSHOT=find.png GE_SCREEN=find GE_TAP=1 GE_WAIT=11 GE_SIZE=800x400 cargo run
```

See `src/main.rs` for the variables.

## Plans

See [TODO.md](TODO.md).

## Licenses

The code is under the Apache License 2.0. The fonts are under the SIL Open Font License 1.1: Fira
Sans (Mozilla, the Bevy feathers copy), Barlow Condensed (the Barlow Project Authors, the titles
and the numbers) and Noto Music (Google, the clefs, sharps and flats), see
`assets/fonts`.
