# The Dutch texts

Everything in this folder was prepared on 2026-11-15. Spelling follows the current official
Dutch spelling (Groene Boekje) unless a quote keeps a historical form on purpose.

## `words.txt` (Random words): CC BY-SA 4.0

850 common Dutch words, repeated by frequency (1,799 lines, shuffled), like Klavaro's `C.words`.

- Frequencies: [hermitdave/FrequencyWords](https://github.com/hermitdave/FrequencyWords),
  `content/2018/nl/nl_50k.txt` (word counts of the OpenSubtitles 2018 corpus). Copyright (c) 2016
  Hermit Dave. The repository's code is MIT, its content (the word lists) is
  [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/), so `words.txt` is shared
  under CC BY-SA 4.0 too.
- Spelling filter: only words present in the [OpenTaal word list](https://github.com/OpenTaal/opentaal-wordlist)
  (version 2.20.23, 2023-03-10), © OpenTaal (Simon Brouwer, Sander van Geloven, Ruud Baars and
  others), used under [CC BY 3.0](https://creativecommons.org/licenses/by/3.0/) (OpenTaal offers
  BSD-3-Clause and/or CC BY 3.0 at the user's choice). Words only listed with a capital letter
  (proper names) were dropped.
- Changes: the top ~1,000 words of the frequency list were filtered by hand: no names, English
  words, single letters, interjections, swear words or insults, and no words about murder,
  weapons or drugs (the list comes from film subtitles). The 850 most frequent remaining words are
  repeated `round(A * count^0.62)` times (at least once), which gives a curve close to the English
  `C.words` (the most frequent word, `ik`, appears 28 times; 547 words appear once).

## `words_en.tsv` (Dutch to English glosses): CC BY-SA 4.0

One line per distinct word of `words.txt`: `dutch<TAB>English gloss`, at most 4 words. A
conjugated or inflected form gives the gloss of its lemma followed by the lemma in brackets
(`kwam	to come (komen)`, `kinderen	children (kind)`).

- Source: the Dutch entries of the English Wiktionary as extracted by
  [Wiktextract / kaikki.org](https://kaikki.org/dictionary/Dutch/) (`kaikki.org-dictionary-Dutch.jsonl`,
  downloaded 2026-11-15). Wiktionary text is available under
  [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/) (and the GFDL); attribution:
  the Wiktionary contributors, https://en.wiktionary.org/. CC BY-SA 4.0 material may be included
  in a GPL-3.0 project (one-way compatibility declared by Creative Commons).
- Changes: the first suitable sense was picked automatically (626 words) and shortened; 224
  glosses where the automatic pick was a rare sense, a wrong homograph or too long were written
  or corrected by hand (e.g. `kan` is "can (kunnen)", not "jug").
- Not used: [FreeDict nld-eng 0.2](https://freedict.org/) (GPL-2.0-or-later) is also
  redistributable, but it is smaller (22,747 headwords, last edited 2017) and has no lemma links
  for inflected forms.

## `paragraphs.txt` (Paragraphs): public domain texts, adaptation CC0

35 paragraphs taken from novels whose authors died long before 1955, in the public domain. The
spelling of the old editions (`mensch`, `zoo`, `den`, Multatuli's `y`) has been modernized for this
app, and the passages were shortened and lightly reworded (a few old-fashioned or dated words replaced, e.g. `beestenspel` by `dierentent`,
some long sentences split or cut, digits written as words). These adaptations are dedicated to the
public domain ([CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/)).

| Paragraphs | Author (died) | Work | Source edition |
| --- | --- | --- | --- |
| 1–10 | Frederik van Eeden (1932) | *De kleine Johannes* (1887), chapters I–III | [Project Gutenberg #10819](https://www.gutenberg.org/ebooks/10819) |
| 11–19 | C. Joh. Kieviet (1931) | *Uit het leven van Dik Trom* (1891), chapters 1–4 | [Project Gutenberg #29712](https://www.gutenberg.org/ebooks/29712) |
| 20–27 | Multatuli (1887) | *Max Havelaar* (1860), chapter 1 and the story of Saïdjah | [Project Gutenberg #11024](https://www.gutenberg.org/ebooks/11024) |
| 28–32 | Hildebrand (Nicolaas Beets, 1903) | *Camera Obscura* (1839), "Jongens" and "Een beestenspel" | [Project Gutenberg #15975](https://www.gutenberg.org/ebooks/15975) |
| 33–35 | Louis Couperus (1923) | *De stille kracht* (1900), chapter I | [Project Gutenberg #67219](https://www.gutenberg.org/ebooks/67219) |

The illustrators credited on the Dik Trom edition (Joh. Braakensiek) are not concerned: no
illustrations are used. The Project Gutenberg licence header and trademark are not reproduced.

## `quotes.txt` (Quotes): public domain

70 lines `author<TAB>quote`.

- 19 quotes of Dutch and Flemish writers who died by 1940 (Vondel 1679, Bredero 1618, Van Alphen
  1803, Multatuli 1887, Gezelle 1899, Beets 1903, Gorter 1927, Van Eeden 1932, Slauerhoff 1936,
  Kloos 1938, Marsman 1940), in their original Dutch wording; their works are in the public domain.
  The Multatuli lines were checked against *Max Havelaar* (Gutenberg #11024) and his *Ideën I*
  (ideas 1, 2, 20 and 21, [nl.wikisource](https://nl.wikisource.org/wiki/Ide%C3%ABn_I)), Gorter's
  against *Mei* (Gutenberg #79929), the prose lines of Van Eeden and Beets against the editions
  above; the others are famous opening lines or mottos quoted from memory. Spelling modernized.
- 51 traditional Dutch proverbs (author `Spreekwoord`), anonymous folk sayings in the public domain.

## `affirmations.txt` (Affirmations)

64 lines. Lines 1–35 are Dutch translations of `data/quotes/affirmations.txt`, whose English
lines come from [anfastech/vowmi](https://github.com/anfastech/vowmi) (MIT, Copyright (c) 2023
Aswin Asok) and [NodeTogether/motivations](https://github.com/NodeTogether/motivations) (ISC,
Copyright (c) 2016, NodeTogether); their licence texts are in `data/quotes/LICENSES.md` and apply
to these translations. Lines 36–64 were written for this app and are dedicated to the public
domain ([CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/)).

## Not used: Klavaro's `nl.words` and `nl.paragraphs`

Upstream Klavaro (3.14, `data/nl.words`, `data/nl.paragraphs`) ships Dutch files under its GPL
licence, but they were left out: the paragraphs appear to be passages of Dutch translations of
copyrighted books (Astrid Lindgren's *Pippi Langkous*, Roald Dahl's *The Magic Finger* and two
unidentified stories), which the contributor could not license under the GPL, the diacritics were stripped (`zeeen` for `zeeën`),
and `nl.words` is just the words of those paragraphs in text order (708 distinct words).

## `wiktionary.tsv` (the dictionary of the marked words): CC BY-SA 4.0

The base forms and English meanings of 53,732 Dutch words and 143,959 inflected forms
(`=word<TAB>pos<TAB>meanings` and `>form<TAB>lemma<TAB>what`), used by `src/dictionary.rs`.

- Source: the Dutch entries of the English Wiktionary as extracted by
  [Wiktextract / kaikki.org](https://kaikki.org/dictionary/Dutch/) (`kaikki.org-dictionary-Dutch.jsonl`
  of 2026-10-30, downloaded 2026-11-23). Wiktionary text is available under
  [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/) (and the GFDL); attribution:
  the Wiktionary contributors, https://en.wiktionary.org/.
- Changes, all automatic (`scripts/prepare_wiktionary_nl.py`): at most three meanings a word,
  the archaic, dialectal and rare senses last, each shortened to 60 characters; the forms named
  by their tags ("plural", "past tense"); names, affixes and symbols left out. The file is shared
  under CC BY-SA 4.0.
