# Survivor: the rules

Two survival games share these rules: the **marine** of the touch typing (English words) and
the **ink warrior** of the hanzi (hanzi words, answered in pinyin). The code is
`src/survivor.rs`, the numbers that set the pace are in `src/difficulty.rs`. Change a rule here
first, then the code and its tests.

## The screen

1. The player stands still in the middle of the screen.
2. The **rate** (words per minute the words come at) and the time survived are at the top in
   the middle. They stay in place: no motion, nothing to chase with the eyes.
3. The **health** and **shield** bars are at the top right.
4. The **input box** is at the bottom in the middle: the letters typed and a blinking prompt,
   no text, and the Enter key at its right, green when Enter would hit a word.
5. **No word appears inside or next to the rate, the bars or the input box** (the no-spawn
   zones of `survivor::NO_SPAWN`, with a margin). A word that appears hidden behind them would
   be unfair. A test spawns thousands of words and checks it.
6. Words appear near the edges of the screen at random places, the corners included, and walk
   straight to the player.

## Playing

7. The player types a word of the screen in the input box and presses Enter. Only Enter
   fires: the letters can be fixed with Backspace before.
8. A word typed that is on the screen: the player turns to it and fires **two shots**, the
   first one destroys it. If the same word is on the screen twice, the nearest one is hit.
9. A word typed that is not on the screen: the box flashes red and empties, nothing else.
10. While typing, the words that start with the letters typed show it (the letters in green):
    the player sees which words they are about to hit.
11. A word that reaches the player hurts: the **shield** takes the hit first, then the
    **health**. At no health the game is over.
12. The shield comes back slowly while the player is not hit: after `SHIELD_DELAY` seconds
    without a hit, at `SURVIVOR_SHIELD_PER_SECOND` of the difficulty.
    A word shot down also gives shield by its letters, `SURVIVOR_SHIELD_PER_LETTER` of the
    difficulty for each one: the long words give more.
13. **Escape pauses** the game, and Escape again resumes it; **Escape twice within 1.5 s leaves**
    for the main menu, as everywhere in the app (the first one shows "Press Esc again to leave the
    game"). The paused screen also leads back to the main menu. Leaving the game in the middle
    does not record it.

## The pace

14. The rate starts at `SURVIVOR_WPM` of the difficulty and rises by one word per minute every
    `SURVIVOR_RAMP_SECONDS`. A word of n letters counts as (n + 1) / 5 words, as the typing
    speeds count them: the next word comes after the time it takes to type this one at the
    rate.
15. A word takes `SURVIVOR_APPROACH_SECONDS` of the difficulty to walk from the edge to the
    player, wherever it starts.
16. The words grow longer with the time, up to `SURVIVOR_MAX_WORD` letters of the difficulty
    (for the hanzi, more characters to a word up to four).

## The records

17. A game over is recorded with its time survived, the words destroyed, the difficulty and
    the date, as the sessions of the other exercises. The best ones are kept.
18. A game is graded by its time survived, with the colors of the other grades: Good (green)
    from one minute, Great (gold) from three, Legendary (indigo) from five. The main menu shows
    the best one with the same three-part bar as the subjects.

## The words

20. The words are what the player has learned: the marine throws the common English words typed
    with the letters of the basic lessons passed, the ink warrior the hanzi words of the levels
    done and the words done of the current level. Nothing the player has never seen. The
    freshest of them (the letters of the last lesson passed, the last three hanzi learned) are
    thrown at `SURVIVOR_NEW_SHARE` of the difficulty (one word in ten on Normal), reached after
    `SURVIVOR_NEW_SHARE_RAMP` seconds from none, the rest known for longer. A pool under
    `SURVIVOR_MIN_POOL` words (the first lessons, the first level) is filled up with the lessons
    ahead, so the game is playable from the start. The numbers follow
    `reports/Known and new items in practice games.md`: about one item in ten new keeps a run
    near 90% success, the pace that keeps learners playing without boring them.

## The pinyin of the ink warrior

19. The pinyin (with its tones) shows under a hanzi word by the difficulty,
    `SURVIVOR_PINYIN_REVEAL`: on Novice always, on Normal once the word has half its way left to
    the player, on Hard and Hardcore never. Its place under the hanzi is kept while it is hidden,
    the word does not change size.
