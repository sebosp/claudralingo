# Claudralingo: how it works

The behaviour of every screen and exercise, section by section, and the choices behind it: the
reference for whoever changes the code (people and agents). The short presentation is the
[README](../README.md); the rules for new lessons are in [AGENTS.md](../AGENTS.md).

## Main menu and toolbar

The app opens on the main menu: a column in the middle of the window, a row each for Touch
typing, Books, Hanzi, Penmanship and Guitar; the stats and the settings are the bars and the gear
at the top right, as in the toolbar (the arrows reach them from the top row, the settings open on
the General tab). The rows share the height
(a tap on a phone goes in), the subject of the last session framed. Each subject shows its
points, a lesson Good 1, Great 2, Legendary 3 ("31/198 points earned."), and a bar in three
parts, green, purple and gold, each a faint vial filling with the lessons that reached that
grade. The settings and the stats opened from there come back to it once closed. The house of
the toolbar (Main menu) comes back to it. A subject opens on its lesson list, a lesson starts
the exercise.

Esc goes up a level: from an exercise to its lesson list, from the lesson list to the main menu
(the Shortcuts exercise keeps Esc for itself). The help, the settings and the stats close. Leaving
a lesson (typing, hanzi, penmanship, a guitar drill) takes two Esc within 1.5 s, as quitting from
the main menu: the first one only shows "Press Esc again to leave the lesson" at the bottom, so
one Esc by mistake loses nothing (`home::SecondEscape`).

In the toolbar the lesson sits in the middle on one line, its name and its keys between ‹ and ›.

In the toolbar, ‹ › go through the lessons of the exercise: the basic or the layer lesson, the
finger, the hand of the bounces, the level within the HSK level. They are grayed out at the ends,
before a locked lesson and in the exercises without lessons. Then the icons: the circling arrow
(Refresh, F5) starts the text, the word or the figure again, the notebook opens the lessons (every
exercise of the subject is there, see Lessons) and the bars the stats, the gear the settings, `?`
the help. The pointer resting on a button names it.

The bar at the bottom shows the keys of the moment. At the end of a typing exercise it is empty,
the summary says where Enter goes; in the hanzi and the penmanship the key to go on with appears
after a pause of five seconds: whoever knows it has pressed it by then. The help (`?` or F1) lists
every shortcut.

The setting "Hide the toolbar" puts it over the top of the window, it shows when the pointer goes
to the top or touches it; F11 is the full screen, the toolbar hides there too; the setting "Start in full screen" opens the window in it (not in the browser, which only allows it after a click). Zoomed in, the
settings, the help and the other panels scroll inside the window.

## Touch typing

The four Klavaro exercises, with their original texts and goals, and two of Claudralingo:

| Exercise         | Text                                                       | Goal                               |
| ---------------- | ---------------------------------------------------------- | ---------------------------------- |
| Basic course     | 43 lessons of random 5-letter "words" of a few keys        | 95% accuracy to unlock the next    |
| Adaptability     | random weird words, made of your worst keys when needed    | 98% accuracy                       |
| Velocity         | random words of Klavaro's list, real words only            | 95% accuracy, 50 WPM               |
| Fluidness        | three short paragraphs (English: see below)                | 97% accuracy, 50 WPM, 70% fluidity |
| Quotes           | three famous quotes with their authors                     | 95% accuracy                       |
| Affirmations     | six positive affirmations                                  | 95% accuracy                       |
| Finger drill     | the keys of one finger, up and down its column, four lines | 95% accuracy, Enter: the next finger |
| Finger bounce    | middle and index of one hand in turns, alternating case    | 95% accuracy, slower is expected   |
| Shortcuts & keys | Esc, editing shortcuts, arrows, numbers, symbols, Alt+Tab  | every key on the first try         |

The exercises without lessons are in two sections of the lessons path. **Fluency**: random words,
fluidness, quotes, affirmations, text that flows. **Dexterity**: the two finger bounces, the
shortcuts and keys, and Adaptability last, the hardest (weird words of every key, 98%). The
toolbar says "Dexterity 2/4"; ‹ › and Enter after a pass go from one to the next across both.

The random words of Velocity are Klavaro's word list (the words of its paragraphs, the common
ones repeated) kept only when the dictionary of the language has them
(`velocity::real_words`): the list had pieces of contractions ("ve", "th", "isn"),
abbreviations and names.

The English Fluidness paragraphs (`data/fluidness/en.txt`, 60 of them, about 250 to 360
characters) were written for claudralingo on 2026-12-04: animal facts, curious facts about the
world, short true life stories, jokes and puns, encouragement. They replace Klavaro's paragraphs,
news articles of the 2000s (speech recognition, letter writing, car sensors) that the user found
the dullest thing to type. Three of them, drawn at random, make an exercise. The Dutch ones are
still the opening of *De kleine Johannes*.

Differences to Klavaro:

- **Backspace works in every exercise.** Klavaro only allows it in the fluidness exercises
  (`tutor_eval_forward_backward`), the other ones beep. As in Klavaro's fluidness, a wrong key
  moves forward and blocks the progress until the errors are erased, and the characters retyped
  after a correction count as errors. Backspace also goes back over the right characters, as far
  as wanted, for a key hit with the wrong finger: the errors counted stay, the clock runs on, and
  the characters typed again count neither as touches nor as errors. Klavaro's Ctrl+Backspace,
  all the errors at once, is left out: F5 starts the exercise over.
- The first key starts the timer, there is no "press any key" intro.
- The misses and touch times are recorded in the basic course too.
- At the end of an exercise Enter starts the next one, Backspace goes back one basic lesson, as in
  Klavaro. A basic lesson at 95% or more unlocks the next one by itself, as in Klavaro.
- The end of an exercise shows how it went: fireworks for a perfect one, sparkles when the goal is
  reached, and when it is not, the most missed keys red and breathing on the keyboard (with their
  characters, on any layer) until the next exercise, named in the summary too. Reduce motion
  keeps the red keys still and skips the fireworks.

The basic lessons are masks over the 4x14 key grid of Klavaro's `qwerty_us.kbd`, their characters
are the same for both layouts: on the Corne the digits and most symbols are on the layers.

### The keyboard on the screen

The next key is green, the shift to hold purple, the layer and the modifier keys to hold amber
(with the legends of that layer), backspace red while there are errors to erase. The stripe at
the bottom of each key is the finger that types it. The hands under the keyboard have the same
colors: the finger of the next key lifts and glows, the fingers holding a shift, a layer or a
modifier key are outlined in amber.

- **Fade legends** (on by default): every exercise starts with the legends and the hints shown,
  they fade out over the first 20 correct keys, only the layout and the finger colors stay. A
  wrong key, or a pause of 2 seconds, shows the next key again, green and with its legend, until
  it is typed. That is the way to learn a new layout (Dvorak, Colemak, a Corne keymap): from
  memory, with help only when stuck.
- **Layer trainer** (on by default): a character of another layer, or a chord with Ctrl, Alt or
  Super, always shows the keys to hold, with the instructions above the keyboard, i.e. "Hold
  Lower (left thumb), then press ! where A is (left pinky, home row)". The key to press fades as
  the keys of the base layer do: shown at first, after an error or a pause, hidden once you type
  well, so the numbers on a layer are learned too.

### Colors, background and settings

The finger colors and the colors of the Lower and Raise layers are the validated categorical
palette of the dataviz reference (blue, orange, aqua, yellow, magenta for the pinky to the thumb,
green for Lower, violet for Raise), in the order of the physical neighbors: neighboring fingers and
the thumb layers stay apart for the color blind (CVD ΔE ≥ 8.4) and for normal vision (ΔE ≥ 19).
Red stays the erase hint. The colors are never alone: the legends and the texts name the fingers
and the layers.

The background is the edges of a slowly drifting low poly mesh, its triangles join and dissolve.
Its vertices wear the colors of the most missed keys: the finger color, or the layer color when the
key is on Lower or Raise; "Focus" under "Your keys" names them. Under the text to type and the
hands the lines blur away.

Settings (toolbar): the keyboard, dark mode, the background (off, subtle, lively), fade legends,
layer trainer, the hands, reduce motion (no drift, sparks, shakes nor breathing keys), a large
text to type and the zoom. By default the window is scaled to fit its size, a big screen shows
everything bigger; the zoom adds to that (50% to 300% in all, saved) with the buttons, Ctrl and the
mouse wheel, a trackpad pinch, Ctrl+= Ctrl+- Ctrl+0 (in the browser its own zoom does that). The
wheel scrolls the window when it does not fit.

Basic course on a split keyboard: the lessons of Klavaro pick the keys by their QWERTY place, the
Corne takes the places of the keys under the same fingers, so the lessons train its base layer
first (lesson 4 is `a '`, the home row pinky); the number row and the symbols come in the later
lessons, on the layers. A modifier in a place (Ctrl where QWERTY has `,`) brings the home keys of
the fingers instead. The layer trainer highlights a layer combination on the keyboard, the words
above it are for the modifiers; a capital of the auto shift has none.

Lessons (toolbar): the 43 lessons of the basic course with the best and the last accuracy and the
times typed, green when the best reached 95%, red below; a click practices a lesson again. The
progress is saved in `~/.config/claudralingo/progress.json` (in the browser, its local storage).

At the end of an exercise the accuracy is green when the goal is reached, red otherwise. A line
typed without an error clears like a row of Tetris with a small firework; a perfect exercise ends
with fireworks, sparks and congratulations.

### Finger drills

One drill per finger, ‹ and › pick the finger: the pinky goes up and down its column (q a z), the
index fingers also move sideways between their two columns, the thumbs drill is short words
between Space and Enter. A drill passed at 95% goes on to the next finger with Enter, as the
lessons do, a failed one is repeated. At the end of the other exercises, a key missed 3 times or more, or a
finger below 92% accuracy over all the exercises, suggests the drill of that finger: Tab or the
button starts it. The weakest fingers are listed under the keyboard.

### The stamina of the fingers

Each finger takes a number of keystrokes per exercise (`drills::finger_budget`): 280 for the
index and middle fingers, 200 for the ring fingers, 140 for the pinkies, the thumbs unlimited.
The drills, the basic and layer lessons and the warm-up keep their whole lines while no finger
goes over its budget (`drills::fit_to_stamina`, at least 2 lines). So the index drill has 7
lines, the ring finger drill 5, the pinky drill 3, and a layer lesson of the pinkies alone ends
after about 6 lines, while a lesson spread over both hands keeps its 8. A design choice: the
pinky is the weakest finger and tires first, the ring finger is the least independent; the
numbers are not from a study.

### Finger bounce

"aLtErNaTe - Left" and "aLtErNaTe - Right" (Dexterity 1 and 2) train the independence of the middle and
the index fingers, ‹ › go through the exercises. The middle finger presses its top row key, the index runs
down its home column (top, home, bottom row), the middle finger goes down one row, the index runs
again, then the same for the inner column of the index: `eRfV DrFv cRfV EtGb dTgB CtGb` on the
left hand. The next lines bounce in a random order, 9 words a line as in the lessons, until the
index reaches its budget (about 10 lines), so a couple of misses do not fail it. The case alternates on every letter: on the
Corne every other key is held a moment longer for its auto shift, the speed drops, that is part
of the exercise.

### Shortcuts & keys

A round of 21 tasks, each one a key or a chord to press, with the keys to hold shown on the
keyboard (the shift of the symbols is part of the symbol):

- Esc;
- a line of text with a cursor, where the shortcuts do what they do in an editor: Home, Ctrl+→,
  Ctrl+Shift+→ to select a word, Ctrl+C, End, Ctrl+V, Ctrl+Z, Ctrl+Shift+←, Ctrl+X,
  Ctrl+Backspace, Backspace, Ctrl+A, Delete;
- the arrows, the ten digits and ten random symbols, like `. / @ # $ % ^ & * ( ) { } ? + = \ -`,
  in a random order;
- Tab and Shift+Tab;
- Alt+Tab to another window and back: the window notices that it lost the focus with Alt held,
  and times the round trip until it has the focus again. The best round trip is saved.

A wrong chord changes nothing, it counts as a miss of the task and the chord is shown again.

### The Corne keymap

The Corne 3x5+3 is the default 5 column keymap of the Typeractive wireless Corne
(<https://docs.typeractive.xyz/build-guides/corne-wireless/firmware>, `config/corne.keymap` of
[corne-wireless-5-col-zmk-config](https://github.com/typeractivexyz/corne-wireless-5-col-zmk-config)),
read from its ZMK bindings by `src/zmk.rs`, with the key positions of ZMK's
`foostan_corne_5col_layout`: the column stagger, the inner thumbs 1.5 keys tall and turned by 12°
and 24°.

- Base: QWERTY with auto shift (a key held a moment longer types its shifted character, the key
  turns purple), `' .` on the right pinky, Ctrl and Alt on the right bottom row;
- thumbs: `GUI Lower Space` on the left, `Enter Raise Backspace` on the right;
- Lower: `! @ # $ % ^ & * ( )`, the Bluetooth profiles, the arrows on H J K L, Esc and Tab on the
  right thumbs;
- Raise: the digits, `- = { [ ( ) ] } / \`, `` ` , : ; . ``, Esc on the left thumb, Tab on the
  right one.

The keyboard on the screen is an on-screen keyboard too: a click types the key, a long press
(200 ms, the tapping term of the auto shift) types it shifted. A click on Lower or Raise shows
and uses its layer until the next click, holding it uses the layer while held (with a second
finger on a touch screen). The keys that only fall through to the base layer (`&trans`, like the
right pinky `.` on Raise, next to the `.` of Raise on M) are dimmed. When the next key is not on
the layer shown, the hint points at the layer key to click, not at the key that types something
else there. A click on Ctrl, Alt, Win or Shift applies it to the next clicked key: the clicks
only make key presses for the game, nothing is sent to the system, Win does not open its menu. The keymap has no Shift, Home, End nor Delete key: the shortcuts round uses ↑, ↓ and
Backspace for Home, End and Delete, and does the Ctrl+Shift selections for you.

The keys are drawn by a small UI material (`src/key.wgsl`) that anti-aliases their edges inside
the node: bevy_ui draws the shapes up to the edges of their quads, rotated quads get jagged.
Other keyboards (Lily58, Corne 6 columns, tenkeyless, full size) are a physical layout and a
keymap away, see `corne36` in `src/layout.rs`.

## Layer course, real words and warm-up

- **Layer course** (mode): the keys of each layer row by row (Lower: top row, home row...), then
  the layer whole, then all the layers. A keyboard without layers has its symbols instead.
- **Real words**: a basic lesson passed is followed by an exercise of its own, two lines of real
  words made of the keys learned so far, each with a key new in the lesson (or of the lesson, for
  the reviews like lesson 10), when they make 12 words or more. They are practice: the drill
  opened the next lesson already, passed or not the words go on to it, and the arrow at their
  right skips them. Their sessions count in the minutes of the day, not in the grade of the
  lesson. The words come from the 39,000 common English words of SCOWL
  (`data/scowl`), the most common ones more often and no word twice in the two lines: lesson 10
  has 64 of them (ash, gas, fad, flask, salad...), the top row lessons thousands.
- **Your text** (mode): Paste text in the toolbar types the text of the clipboard, six lines at a
  time, ‹ › go through its parts. The typographic quotes and dashes become the keyboard's, the
  characters the keyboard does not type are left out.
- **Slips**: with "Fix mistakes with Backspace", only the missed key of a slip counts and turns
  yellow once fixed; the keys typed on after it are typed again as new keys.
- **Hints**: in the basic and the layer course, the next key shows after a pause of 2 seconds on
  the first line, 4 on the second, 8 on the third, then only for the keys not met yet in the
  exercise: time to look for it in the memory first. A wrong key shows it at once.
- **Sounds** (setting, off by default): a bell on a miss, a chime on a line without a slip and a
  chord on a passed exercise, a falling tone for a key held too long by the auto shift, all
  synthesized (`src/sounds.rs`).
- **Typing sounds** (setting, off by default, with the switch beside it): a click on every key, in the sound of a blue
  (clicky), brown (tactile) or red (linear) switch, synthesized from noise and short rings, a
  little higher or lower each time.
- **Pause**: ten seconds without a key in the middle of an exercise, the screen frosts over and
  the clock stops from the last key: the wait counts neither in the time nor in the words per
  minute. Enter goes on. With the translation shown, and in "Type your words", nothing frosts
  over: the text and its English stay in view as long as one reads, only the clock stops, and the
  next key types on.
- **Legends by grade** (with "Fade legends"): the higher the grade of the lesson, the less the
  letters of the keyboard show, none once it is Legendary; the keys typed still light up.
  "Show the keyboard" and "Show the fingers" in the settings hide them altogether.
- **Last time**: the first line of the stats is the last exercise with its accuracy against its
  goal and how long ago it was (5 minutes ago, yesterday, 10 days ago, past 15 days the day and
  the time), and the exercise up next. "Warm-up: weak keys" in the lessons drills the keys
  that need it most, their misses weighing more when they were not practiced for a while (a
  spaced repetition), then goes back to the lesson.
- **Locked lessons** (setting, on by default): a lesson of the basic and the layer course, and a
  hanzi level, opens when the previous one is passed.
- **Auto shift**: a capital by a key held too long, or a capital missed, shows a badge over
  the text (where the eyes are) and above the keyboard: "Too long" or "Too short", two words
  read at a glance, gone as soon as the key is typed right, and counted in the stats. On the screen, a bar under a pressed key fills to the
  tapping term of the auto shift.
- **Encouragements**: a line without errors clears like a row of Tetris with a word ("GREAT!",
  "Are you a bot?"), a line with one slip clears in orange ("Almost!", "So close!"); a miss
  streams lines out of the finger that should have pressed the key, in its color.

## At the end of an exercise

A wrong key moves on, the keys typed after it stay red until Backspace brings the cursor back
to the last right character (Backspace lights up green, the next key to press): the motion to learn on a Corne. A slip is one error, however many
keys follow it. Settings, "Fix mistakes with Backspace" off: the cursor waits on the missed key
instead. At the end, the bar at the top shows the
words per minute, the accuracy and the fluidness, with ▲ (better), ▼ (worse) or ● (the same)
against the last time of the same lesson, and under each a small chart of its last 20 sessions,
the one just typed a dot, and a dashed reference named at its left: the average typist, 52 wpm
(51.56 over 168,000 volunteers, [Dhakal et al., CHI 2018](https://userinterfaces.aalto.fi/136Mkeystrokes/)),
the accuracy to pass the exercise, and Klavaro's fluidness goal of 70%, in the bar at the top
(`history::view` is a child of the results bar). Everything under it starts right there, not
over the keyboard: the words marked in the lesson, then the summary: "Lesson 7 complete" or "Lesson
7: below the goal", the accuracy against the goal, then where Enter goes, green when it goes on
to the next lesson or the next finger, amber when it repeats the same one; a new best speed for
the lesson, a tenth of a WPM or more over the old one, is congratulated in green with the new
speed, the gain and when the previous record was ("2 days ago", "last week"; past a month the
day, past a year the month). A key missed three times or
more is shown as on the keyboard: "[s] was missed **6** times.", beside the button that trains
its finger, the name of the finger underlined in its color. The keys
of the moment are in the help (F1): Enter, Backspace, Tab, ← → for the lessons. The arrows change the lesson only before the
first key and at the end: hit by mistake in the middle of an exercise (they sit under the letters
on the small keyboards) they would throw it away; the ‹ › buttons work at any time. While a wrong key waits for Backspace the line
of the first error stays on the screen, also a wrong key on the ¶ at its end: it neither scrolls away nor closes.
The text keeps its place sideways: it is as wide as the longest line of the whole exercise, not of
the lines shown, so a shorter or longer line scrolling in does not move the others
(`prompt::rebuild_prompt`; until 2026-12-03 a book's text jumped left and right as it scrolled).

## Survivor and the difficulty

The touch typing and the hanzi rows of the main menu end with a second card, **Survivor**:
words walk from the edges of the screen to the player in the middle, a marine (English words)
or an ink warrior (hanzi words, typed in pinyin without the tones; the pinyin shows under the
words on Novice, once they come halfway on Normal, never on Hard). The words are the ones
learned: the letters of the basic lessons passed, the hanzi of the levels done, with about one
word in ten from the last lesson passed. Type a word and press Enter
to shoot it down; a word that reaches the player takes the shield, then the health. Esc pauses.
The rate (words per minute) rises with the time and the words grow longer. A game is graded by
the time survived: Good from 1:00, Great from 3:00, Legendary from 5:00. The rules are in
[survivor.md](survivor.md).

Settings, General, **Difficulty**: Novice, Normal, Hard and Hardcore scale the requirements
(the speeds asked by a factor of 0.8, 1, 1.1 and 1.2, the errors allowed divided by it) and the
pace of Survivor. Hardcore also fails an exercise at its first wrong key: it starts over. A
session is graded at the difficulty it was played at. The numbers are in `src/difficulty.rs`.

## Books

The card **Books** of the main menu (an open book, the name alone: the books are read for speed
as well as translated), with **Match** beside it as Survivor beside the touch typing (three dots
joined across), holds what was at the end of the touch typing lessons until 2026-11-27: the
sections Books, Your words (Type your words) and Your sentences (`Subject::Translation`,
`lessons::translation_sections`). They are typed through the same tutor, keyboard and hands as
the touch typing; nothing there is graded, so the card has no points. The Match card has the bar
of the other cards, filled by the levels of the marked words: Good from level 1, Great from 3,
Legendary the words known (level 5), "3/12 words known." above it (`home::MATCH_LEVELS`). The
settings tab Translation holds the language of the texts and the English translation; the books
folder is in Touch typing. The card opens on its last exercise (`translation_mode`).

## Your words and Match

A book in English, with the language of the settings Dutch and the translations on, is typed in
Dutch (`translate::reverse_part`): each part (about 450 characters) is translated by Google
Translate from English to Dutch, the Dutch, cleaned for the keyboard, is the text, and with the
keyboard folded the English stands under the rule, a sentence turning green once its Dutch is
typed. The English of the book is the text while the translation is on its way; it is swapped in
as soon as it arrives if no key was typed yet (`swap_in_translation`). The part after it is
translated ahead. Without a connection the English stays. The language of the book comes from
its words (`books::text_language`), else from its `dc:language`. The translations are kept in
`sentences.json` with the others (keys `en>nl:`).

With the translation of a Dutch text shown (Settings, the keyboard folded: a book, the random
words, the paragraphs, the quotes), the mouse is a marker pen (`crate::vocab`, as LingQ and
Readlang): a click marks a word, a drag across words marks them together ("op de hoogte"), Ctrl
and a click add a word to the ones marked last, for the Dutch verbs whose parts are apart ("ging
… heen"), and a click on a marked word unmarks it with the words marked with it. They are kept
in `words.json` in the folder of the saves with their English, and the sentence they came from
with its English.

A Dutch word is looked up in the offline dictionary of the app (`crate::dictionary`,
`data/nl/wiktionary.tsv`: the Dutch entries of the English Wiktionary as extracted by kaikki.org,
54,000 words and 144,000 inflected forms, rebuilt by `scripts/prepare_wiktionary_nl.py`; not in
the web build). It gives the base form, what the word is of it, and up to three meanings:
"huizen" is the plural of "huis", "ging" the past tense of "gaan", "slordige" an inflected
"slordig". The hand-picked glosses of `words_en.tsv` come first ("kan" is "can (kunnen)", not
"jug"); a verb stem that is a noun too stays the noun ("stof", dust). Words marked together are
looked up as their separable verb when they hold one, the last particle first ("ging … heen" is
"heengaan", "keek op hem neer" "neerkijken"), the same for "rondgewandeld". A compound the
dictionary lacks is split, the longest known last word winning, both parts nouns, adjectives or
verbs, a linking s, e or en allowed: "zeelaarzen" is "zeelaars", plural, "zee (sea) + laars
(boot)". Match shows the base form; the words the dictionary does not know keep Google Translate.
The words kept before the dictionary are looked up once when the app starts.

The marks of a lesson are kept only at its end (a lesson left before forgets them: a word marked
by mistake), and listed there in the place of the translation, under the results and their
charts, numbered like dictionary entries in the size of the rest of the interface (not the
size of the text typed): "1." then the word in bold ("huizen → huis") and under it its meanings
in full ("(plural) a house, home; residence"), wrapped under the word. No title. When the list is
longer than the room PgUp PgDn scroll it by a page, without a hint; those keys do not start the
next exercise. The marked words have the marker's color behind them wherever they come again (words
apart: when all their parts are in one sentence, in their order), until they are known.

**Type your words** (`ExerciseMode::Words`, `vocab::draw_drill`), first in the section "Your
words": five of the marked words, the weakest first as in Match, a line each: its base form and
its first English gloss, five times ("huis house huis house ..."), so the pair is typed together; a word whose English has
no characters of the keyboard is left for later. Under the rule, the card of the word of the line
of the cursor: the word marked and its base form ("huizen → huis, plural"), its meanings
numbered, and under each its uses from the dictionary, the Dutch in the color of the text, the
English dimmed (`dictionary::senses`, the examples of Wiktionary: 8,000 uses of 6,000 words). A
word without any gets three short sentences of [Tatoeba](https://tatoeba.org) with their English
(`crate::usage`, CC BY 2.0 FR, fetched once and kept in `uses.json`). A compound split by the
dictionary keeps the English of Google Translate to type ("right boot"). At the end of a round
its words are put last, the next round takes the next five.

**Your sentences** (`ExerciseMode::Sentences`, `vocab::draw_sentence`), alone in the section
"Your sentences" once a word kept has its sentence: one of the sentences the words were marked in
(`Word::sentence`, stored when the word is marked), at random and not the one of last time,
typed with its marked words highlighted (and more can be marked, as in a translated text). Under
the rule its English (`Word::sentence_english`, Google Translate's, fetched if missing), then
under a second rule the third part: the dictionary entry of each word marked in it, as in the
card of "Type your words" (`translate::card_of`), one meaning each when the sentence has several
words, three for one. No frosted pause either.

The card **Match** of the main menu, beside Translation, opens **Match**
(`crate::matching`, as Quizlet's Match and Duolingo's pairs): five Dutch words numbered 1 to 5 on
the left, their English lettered a to e on the right, in another order. A number then a letter,
or a click on each, makes a pair (no line says so under the board): right, both cards leave their place empty
(nothing moves) and the sentence of the word shows under the board with its English; wrong, both turn red for a moment
and both words count as missed. Three rounds of five, the weakest words first (level, then played
longest ago), the ones known well only when there are not enough others. At the end, the stars of
the words matched at the first try (goal 80%) and the time; a word matched at the first try goes
up a level, a missed one back to 0; level 5 is known, no longer highlighted. Enter or a click plays
again, Esc twice leaves for the main menu.

## Lessons

The notebook of the toolbar shows the lessons of the subject on a path: a node per course or
HSK level (the basic course, the layer course, the finger drills, the exercises without lessons
graded by their best session, the free practice of the warm-up and your text; HSK 1 to 4 and the
weak words; the small letters), the line under it filling with the lessons passed, the node in the color of the grade
once all of them are. A passed lesson is graded as the games do: Good from the goal of the
exercise, Great from 98% (90% of the strokes on the first try in the penmanship, four misses at
most on the ten words of a hanzi level), Legendary without a single error; green, purple and
gold, the ladder of the loot of the games. A lesson tried but below the goal shows its best
accuracy in amber, the one in progress has a cyan border, the ones ahead are dim: with "Lock
lessons" on, the pointer over one says which lesson to pass first; off, a click jumps ahead. A
click on a lesson practices it, a click beside the panel closes it.

## Themes and the compact view

Settings, Theme: Dark, Light, Tokyo Night, Gruvbox (dark) and Matrix (green on black, the code
falling in the background, no hands). "Compact" (on by default on Android and iOS) hides the
keyboard: the finger tips sit at the bottom with the layer to hold for the next key between them.
Enter is not a space: only Space moves to the next group of letters, Enter ends the lines (¶).

## Pens

The Wayland backend of Bevy 0.20 (winit 0.30) has no tablet support, and KDE sends it nothing
from a pen. With a pen or a stylus plugged in (`/proc/bus/input/devices`) and XWayland, the
window opens on X11, where the pen is a mouse. `CLAUDRALINGO_WAYLAND=1` keeps Wayland,
`CLAUDRALINGO_X11=1` forces X11, `CLAUDRALINGO_INPUT_LOG=1` prints the mouse, touch and picking
events.

## Keyboards

"QWERTY laptop (US)" has no navigation block nor arrows. The Corne 3x5+3 has the Typeractive
default keymap, the Corne 3x6+3 and the Lily58 the default
keymaps of ZMK (`corne.keymap`, `lily58.keymap`). The fingers and the rows come from the physical
layouts of ZMK. "My ZMK keymap": paste your `.keymap` file (Settings, Paste ZMK keymap) or drop
it on the window; a keymap of 36, 42 or 58 keys takes the matching physical layout, it is kept
with the progress.

## Stats

The Stats button, of the subject: today's minutes against the daily goal (10 minutes) and the
streak of days that met it, the calendars of this month and the previous one (green: a lesson
passed that day), the words per minute and the accuracy of the last 30 days (point at a day for
its value, the goal of 95% dashed), the exercises by type, and your best and most missed keys.
For the hanzi: the accuracy of the strokes and the strokes right on the first try, the words by
HSK level, and the weak, the most missed and the best written words. The days are UTC days.

## Hanzi

The words of HSK 2.0 levels 1 to 4 (the lists of hsk.academy, 1193 words, the most frequent
first), in levels of ten words: HSK 1 is 15 levels, HSK 2 15, HSK 3 30 and HSK 4 61. One word at a
time, written several times, then its pinyin:

1. trace the strokes in order over the whole outline, the next stroke highlighted,
2. over a faded outline,
3. fill in the strokes taken out of the character (the other half on the next time),
4. on the empty grid, from memory,
5. type its pinyin, letters or the nine keys of a phone (T9, in the settings), and pick the word.

A new word is written ten times (3 traced, 3 over the faded outline, 2 filled in, 2 from
memory), two fewer each time it comes back, never under two (filled in, then from memory); a
weak word, one that had a stroke shown, gets two more. As the words learned grow the new ones
start lower: eight writes from ten words, six from thirty, five from a hundred. The word on the
screen is the one spoken: the next word is said when it comes up. Before the first trace of a
word the brush writes it before the eyes, stroke by stroke (a pen down skips it). The bar over
the drawing fills with the writes, the pinyin the last step; the word and "Well done" glow
green once a write is done, to sink in, and the word is written again on the drawing in green,
as slowly as the intro, flashes three times and fades out over two seconds: the next write
starts on a clean drawing (a pen down skips it, as "Reduce motion"). Settings, "Hanzi writes":
the writes of a new word, auto (ten, fewer as you learn) or a count up to a hundred. Beside the
drawing, a column as high as it: the word, its pinyin and its meaning in the top quarter; the
strokes of the character in the middle half, a line each with its name in bold and what it is
("横 héng horizontal"), the next one bright with how to write it (all of them while the outline
is there, only the ones written from memory); what to do now and the last stroke's accuracy in
green or the miss in red in the bottom quarter, over the buttons. The pinyin is typed in a field with a
blinking caret: the keys go there.

A stroke is compared with the strokes of the character as Hanzi Writer does (a port of its
matcher): its distance, start and end, direction, shape (Fréchet distance) and length. A stroke
drawn backwards or out of order is named. An accepted stroke gets its accuracy, how close it was
to the target (both resampled along their length, the mean distance and the distances of their
ends): "横 92%, excellent". After three misses on a stroke it is written before the eyes, the
glimpse (Hint too): a penalty, it counts as two misses in the accuracy of the word, and the word
becomes weak. "Weak words" in the lessons reviews the weakest ten; written there without help
a word is less weak. A step with three misses is done again. The level, the word and a word of
encouragement show over the drawing when a word starts, then fade. The words are spoken (the speaker button, or Space while drawing; Sound in the settings turns
that off). The pinyin
candidates are the HSK words, then the words of the `inputx-pinyin` dictionary, with the
characters of the embedded font. Every text falls back on that font for the hanzi, the meanings
cite some (`as in 意`). The drawing grows with the window, beside the word or under it. The data
is made by `scripts/prepare_hanzi.py`, see
`assets/hanzi/LICENSES.md`.

While the outline is there to follow, the name of the next stroke shows beside the drawing
(竖钩 shùgōu, vertical hook): the 33 kinds of strokes of cnchar, the names it gives two told
apart by the shapes of the strokes.

**Brush** (settings, on by default): the strokes of the embedded font are those of a brush,
thick where it presses and thin where it lifts, and the next stroke shows it like the stroke
charts of calligraphy: its path with an arrow, a ring as wide as the stroke where the brush
presses, a dashed hook where the tip goes in against the direction first (藏锋), and how to write
it in words. The ink is thick or thin too: with the pressure of a pen when the device reports it,
else with the speed, slow is thick, as a brush that rests. An accepted stroke stays a moment over
the character, and its thickness is compared with the stroke's at the start, the middle and the
end: "Lift toward the end", "Press at the start".

**Stroke breakdown** (the button beside Hint): the word broken down, every character stroke by stroke with
the names of the strokes. A click on a stroke shows it with its brush guide, how the brush writes
it, the basic strokes it is made of (横 竖 撇 捺 点 提 钩 折 弯, a click describes one) and the
characters of the HSK words that have it too, a click breaks one down in turn.

## Penmanship

Spencerian script (52°, the 2:1:2 sheet: the loops three spaces high, the descenders two below)
and Copperplate (55°, the 3:2:3 sheet), picked in the settings (the Penmanship tab). The sheet
has the base and head lines, the ascender and descender lines with their dotted halves, and the
slant lines every half space. The same tab sets the writes of a figure (five by default, up to a
hundred) and the rows of the pad (one to four): the writes go down the rows, the sheet clears
once they are full.

The lessons follow the copybooks: push-pulls, the direct and reversed ovals, the principles 1 to
3 (straight line, right curve, left curve), i u w, n m v x, o a e c, r s, t d p q, the extended
loop, h k l b, j y g z f. The letters are built from the principles of the *Theory of
Spencerian Penmanship* (1874), the model shows the shades of the downstrokes. Each figure is
written five times: over the model with the next stroke highlighted, over the faded model,
then three times on the empty sheet; the dot marks where the stroke starts. When a figure
starts it is written before the eyes, stroke after stroke (F5 or the circling arrow show it
again, a pen down stops it): a pen travels the stroke in the color of the hanzi brush guide, and
the counts of the copybooks (1, 2, 3...) appear on the sheet where each part of the movement
begins, the 1 at the dot of a push-pull, the 2 at the head line where it turns back down. A stroke is one movement from the dot to the end of the model, without
lifting the pen (a push-pull goes up the slant and back down the same line, an oval once around
from the top). A miss says what went wrong: the start, the end, too short, the other way round,
the shape. The dot marks where the next stroke starts in every write, on the empty sheet too. A line drawn
on another slant of the figure is named ("That is stroke 5 of the figure, the dot marks stroke
4"). The Hint
button (or Space) shows the stroke again; it appears after two misses on a stroke or a pause of
eight seconds, three misses show the stroke by themselves: that write then no longer counts as a
first try. The bar over the sheet has a segment per write of each figure.
Under the sheet, the slant of your downstrokes against the sheet's. A lesson with 75% of its
strokes right on the first try opens the next one.

## Guitar

The fifth card of the main menu: finger drills, scales, Guitar Pro songs and note reading for
the guitar and the bass, checked by the microphone, imported from the `guitar-exercises`
repository with its history (`src/guitar`, its own docs in `docs/guitar/`). It takes
claudralingo's theme, its Difficulty (the accuracies of the stars, the default tempo target
and the tiers scale with it) and its stars are colored by the grades: Good, Great, Legendary.
Its settings (instrument, tuning, microphone, hints) are the Guitar tab of the settings; the
progress and the settings are saved in `progress.json`, the files of the old app
(`guitar-exercises/settings.json`, `progress.json`, the songs) are read on the first run.
Escape or Back on its menu returns to the main menu.

A drill follows the typing exercises (2026-11-19): a progress bar at the top, Space or Enter
pauses and goes on, 7.5 s without a note pause it, F5 plays it again, the results at the end in columns
with the grade and no buttons (Enter or a click goes on). The score on top and the tablature under it take the whole width,
four bars (one behind, two ahead), column for column and bar for bar; the fretting hand of the
typing, centered at the bottom, lifts the finger of the next note in the typing's finger
colors; the header is the typing's toolbar and hides during a round; the metronome, the tempo
and the target sit behind the metronome icon. The note to play and the note heard (between
arrows that say how far and which way) are side by side in the middle; the notes played turn
green, yellow or red as typed characters do; each note sounds on the speaker at its time. The details are in `docs/guitar/README.md`.

The guitar menu is the lessons path of the typing (`lessons::guitar_sections` drawn by
`ui::spawn_section`), its stars are the typing's grades, its fingers the typing's colors; the
main menu starts on the Guitar card when it was the last one opened (`last_guitar`), and the
hanzi word is never said over the guitar. The microphone stays open while the guitar is open
and is analysed only in a drill, Learn notes and the tuner of the settings. The first three
minutes of each capture are logged a line a second in `~/.config/claudralingo/mic.log` (the
device, the frames received, the analyses, the pitches and notes found, the peak per channel).

## Frame rate

The app draws every frame (60 at most) only during a game of Survivor or a guitar screen that
listens; elsewhere it waits for an input and draws at most 30 frames a second, and nearly sleeps
in the background (`src/pacing.rs`). A menu left open had kept a laptop's fans going.

## Print

The printer button of the hanzi and the penmanship opens a preview of an A4 page in black and
white: the word in practice grids, the characters of the word in turn across each row, or the
figures of the lesson on ruled rows with their slant lines and the dot where each stroke
starts. The first copy of each row is the model in black, the others are light gray to trace
over; − and + set how many across and how many rows, the page cuts what does not fit. "Save
the PDF" writes `claudralingo-hanzi-ren.pdf` or `claudralingo-penmanship-push-pulls.pdf` to
`~/Downloads` (or the home), a PDF written by hand (`src/print.rs`): one page of paths, no
fonts. The browser build shows the preview but cannot save files yet.

## Progress

Native builds save the progress to `~/.config/claudralingo/progress.json` (`$XDG_CONFIG_HOME` if
set, `%APPDATA%\claudralingo` on Windows), the browser to its `localStorage` (key `claudralingo.progress`, compact JSON). The progress
is saved at the end of every exercise and every 5 seconds after a change, a closed browser tab
loses at most those seconds; the last 5000 sessions are kept per layout. Per layout:

- `keys`: the hits, misses and touch times of every character,
- `best_keys` and `most_missed`: the rankings shown in the window,
- `basic_lesson`, the `finger` of the finger drill, the finished exercises in `sessions`,
- `shortcuts`: the hits, misses and times of every chord of the shortcuts, `alt_tab_best`,
- `klavaro`: Klavaro's own error and touch time accumulators (`accuracy.log` and
  `proficiency.log` in Klavaro), they generate the adaptability words.

No save is lost (`src/saves.rs`, for `progress.json`, `words.json`, `sentences.json`,
`uses.json` and the guitar's files):

- A file that does not parse, written by a newer version or damaged, is renamed to
  `<name>.unreadable-<date>.json` and the app starts without it; the next save cannot overwrite
  it. In the browser the text is kept under `claudralingo.progress.unreadable-<time>`. (On
  2026-12-03 version 0.5.0 met `"mode": "Book"` and saved empty progress over a month of
  sessions.)
- The first save of a day copies the file as it was to `backups/<name>-<date>.json`, the last
  14 days of each file are kept.
- A save goes to a temporary file renamed over the old one.

The theme (dark by default), the layout, the exercise, `fade_legends` and `layer_trainer` are
saved too. The settings panel has a tab for the general settings and one per subject: touch
typing, hanzi (sound, T9, the writes of a word, the brush) and penmanship (the sheet, the
writes, the rows), it opens on the tab of the subject of the moment.

## Test runs

`CLAUDRALINGO_SCREENSHOT=shot.png CLAUDRALINGO_TYPE="fj fk<" cargo dev` types the given keys
(`<` is backspace, a tab is Tab, `*` presses the expected key or chord, and fakes the Alt+Tab
round trip, `^` clicks the on-screen key the hints point at) and saves a screenshot, to check the
screen without a keyboard. `CLAUDRALINGO_PREVIEW_LAYER=2` shows a layer, `CLAUDRALINGO_HELP=1`
keeps the help of the first start open, `CLAUDRALINGO_LESSONS=1` and `CLAUDRALINGO_STATS=1` open
those panels, `CLAUDRALINGO_HANZI_STROKES=n` draws n strokes of the hanzi on their medians (after
`CLAUDRALINGO_HANZI_MISSES=n` scribbles that miss, for the glimpse) and
`CLAUDRALINGO_HANZI_INPUT=33` types the pinyin step, `CLAUDRALINGO_STROKES=n` opens the strokes of
the word on its stroke n (`CLAUDRALINGO_STROKES_BASIC=n` describes the basic stroke n). The keys of the real keyboard are ignored
during these runs.

The help (`?` in the toolbar or F1) shows the version and sums up the keys.
