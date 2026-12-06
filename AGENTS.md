# Rules for the agents working on claudralingo

## New items come a few at a time, with the ones just learned

Every course of the app (touch typing keys and layers, hanzi, guitar notes, penmanship letters,
and any course added later) introduces its material this way. The user asked for it more than
once; apply it to every new or changed exercise without being asked.

1. **Small steps.** A lesson adds one mirrored pair of keys (the same finger on both hands, two
   characters), one hanzi word, one note. Never a whole row, a whole layer or a whole level at
   once.
2. **Cumulative.** A lesson keeps every item of the lesson before it and adds its new ones:
   pinkies, then pinkies + ring fingers, then + middle fingers, then + index fingers, then + the
   inner column. The first lesson of a new row also keeps the row learned just before it.
3. **Emphasis on the new, reinforcement of the recent.** In a drill the new items take about
   45% of the text, the items of the lesson before about 30%, the older ones the rest
   (`klavaro::basic::{NEW_SHARE, RECENT_SHARE, draw_mixed}`). Every item of the lesson still
   comes up.
4. **Reviews.** A review without new items closes a row, a layer, a level (the "all its keys"
   lessons, Klavaro's left hand / right hand lessons, the weak words of the hanzi).
5. **Order of the keys.** On the layers of a split keyboard the pairs go from the pinkies inward,
   the left and right halves mirrored (`(` with `)`), home row first. This is the user's choice;
   the research found courses that go from the index fingers outward, so keep the order but do
   not drop the pairs.
6. **Daily pace.** One or two lessons with new items a day (about 2 to 4 new keys), about an
   hour a day at most; a new layer, or a key that reuses a finger or a physical key already
   learned for something else, after a night's sleep. Two similar motor courses (typing and
   guitar) not back to back.
7. **Renumbering.** A course whose lessons change gets a version in `LayoutProgress`
   (`basic_course`, `layer_course`) and a migration that keeps what the user passed.

8. **Finger stamina.** A drill stops before a finger goes over its keystroke budget
   (`drills::{finger_budget, fit_to_stamina}`): exercises of the strong fingers (index, middle)
   run longer, those of the pinkies shorter. Apply it to any new drill.

Where it lives: `course::layer_lessons` (the layer course), `data/klavaro/basic_lessons.txt`
(each new-key lesson has the keys of the one before it), `hanzi::pick_candidate` (after each new
word the word before it is written again from memory), `guitar::learn::Scheduler::review` (the
note learned just before comes back in about half of the reviews).

The evidence and its limits: `reports/Cumulative key introduction in drills.md`, with
`reports/Typing and calligraphy learning rules.md` and `reports/Known and new items in practice
games.md` (local, not committed).

## One look for every subject: the guitar follows the touch typing

The user curated the touch typing's screens and progression and asked many times (2026-11-19:
"I keep asking this over and over") that the guitar, and any subject added later, follow them.
Do not give a subject its own version of these; reuse the module, and change it there for all:

- **Lesson lists:** `lessons::{Section, Lesson, Status, Go}` built by the subject
  (`lessons::guitar_sections`), drawn by `ui::spawn_section` (the path, the tiles, the tips).
- **Grades, stars, colors:** `lessons::Grade` (Good from the goal, Great 60% of the way to 100,
  Legendary at 100%), the tokens `GRADE_*`; guitar stars are `Grade` + 1.
- **Finger colors and hands:** `theme::tokens::FINGERS` (the guitar's `colors::finger` reads
  them), the hands of `hands.rs` (`spawn_fretting_hand`, `FrettingTarget`) instead of finger
  hints in words.
- **An exercise:** progress bar at the top, Enter pauses (frosted overlay), an idle pause, F5
  again, no Restart button; at the end the results in columns (value + change since last time),
  the grade with its stars, the accuracy line with the goal, no buttons (Enter or a click goes
  on). Nothing jumps: messages have a fixed place.
- **Frame rate:** `pacing.rs`; a screen that animates on its own must say so there.

Before changing a guitar screen, open the typing's version of it (`ui.rs`, `game.rs`, `hands.rs`,
`lessons.rs`) and match it; say in the answer which shared module was used.

## Documentation

`README.md` is for people: a few paragraphs, the downloads, the screenshots, how to build, the
credits. Do not grow it. The behaviour of the screens and exercises and the choices behind
them go in `docs/features.md`; update it with the code.
