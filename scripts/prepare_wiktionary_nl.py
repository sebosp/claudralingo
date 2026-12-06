#!/usr/bin/env python3
# Builds data/nl/wiktionary.tsv, the Dutch dictionary of the marked words, from the Dutch entries of
# the English Wiktionary as extracted by kaikki.org (CC BY-SA 4.0, see data/nl/LICENSES.md):
#   curl -O https://kaikki.org/dictionary/Dutch/kaikki.org-dictionary-Dutch.jsonl
#   python3 -I scripts/prepare_wiktionary_nl.py kaikki.org-dictionary-Dutch.jsonl data/nl/wiktionary.tsv
#
# Two kinds of lines, a word can have several of each, the likeliest first:
#   =word<TAB>pos<TAB>meaning|meaning|meaning      a word with its own meanings (at most 3)
#   >form<TAB>lemma<TAB>what                       an inflected form: "huizen  huis  plural"
#   ~word<TAB>meaning<TAB>dutch<TAB>english        a use of the word in that meaning (at most 2)
import json, re, sys

src, out = sys.argv[1], sys.argv[2]

MAX_MEANINGS, MAX_LEN, MAX_EXAMPLES, MAX_EXAMPLE_LEN = 3, 60, 2, 140
examples = {}  # (word, meaning) -> [(dutch, english)]
# Senses rarely wanted by a reader of today's books come after the others.
LATE = {"obsolete", "archaic", "dated", "rare", "historical", "dialectal", "nonstandard", "Flanders", "Belgium", "Suriname"}
# What a form is, from its tags: "plural", "past tense", "past participle", "diminutive". The
# person and number of a verb form are left out, they say little to a reader.
def describe(tags):
    if "participle" in tags:
        return "past participle" if "past" in tags else "present participle"
    for tag, what in (("diminutive", "diminutive"), ("comparative", "comparative"), ("superlative", "superlative"),
                      ("imperative", "imperative"), ("subjunctive", "subjunctive")):
        if tag in tags:
            return what
    if "past" in tags:
        return "past plural" if "plural" in tags else "past tense"
    if "present" in tags:
        return "present plural" if "plural" in tags else "present tense"
    if "infinitive" in tags:
        return "infinitive"
    if "plural" in tags:
        return "plural"
    if tags & {"inflected", "definite", "attributive", "neuter", "masculine", "feminine"}:
        return "inflected"
    return ""


# Form tags of a lemma's table that are not worth a line (spelling variants, the lemma itself).
SKIP_FORM = {"table-tags", "inflection-template", "class", "romanization", "error-unrecognized-form", "archaic", "Flanders", "colloquial", "majestic", "formal"}
WORD = re.compile(r"[a-zà-ÿ][a-zà-ÿ' -]*")


def clean(gloss):
    gloss = re.sub(r"\s+", " ", gloss).strip().rstrip(".:;")
    if gloss[:1].isupper() and not gloss[1:2].isupper():
        gloss = gloss[0].lower() + gloss[1:]
    return gloss if len(gloss) <= MAX_LEN else gloss[: MAX_LEN - 1].rsplit(" ", 1)[0] + "…"


lemmas = {}  # word -> [(pos, [meanings])]
# form -> [(lemma, what)]: from the form's own entry ("form of"), the surest; from the tables of
# the lemmas, used when the form has no entry of its own.
forms, table_forms = {}, {}
# The words of the grammar ("het", "de", "zijn"): the tables of the pronouns list them as forms of
# every other pronoun, so only their own entries tell what they are.
FUNCTION = {"pron", "det", "article", "prep", "conj", "particle", "num"}
function_words = set()
MAX_READINGS = 3


def add_form(form, lemma, what, into=forms):
    if form == lemma or not WORD.fullmatch(form) or not what:
        return
    entry = into.setdefault(form, [])
    if all(l != lemma for l, _ in entry):
        entry.append((lemma, what))


for line in open(src, encoding="utf-8"):
    e = json.loads(line)
    word = e.get("word", "")
    if e.get("lang_code") != "nl" or not WORD.fullmatch(word) or e.get("pos") in ("name", "character", "symbol", "prefix", "suffix", "infix"):
        continue
    early, late = [], []
    for sense in e.get("senses", []):
        tags = set(sense.get("tags", []))
        if sense.get("form_of") or "form-of" in tags:
            for f in sense.get("form_of", []):
                gloss = sense.get("glosses") or [""]
                what = describe(tags) or re.sub(r"\s*(form )?of\s.*$", "", gloss[0]).strip().lower()
                # "first-person singular dependent-clause present indicative": too long to show.
                if len(what) > 20 or what == "inflection":
                    what = "form"
                add_form(word, f["word"], what)
            continue
        if sense.get("alt_of") or "alt-of" in tags:
            for f in sense.get("alt_of", []):
                add_form(word, f["word"], "spelling")
            continue
        glosses = sense.get("glosses")
        if not glosses:
            continue
        meaning = clean(glosses[-1])
        if meaning and meaning not in early + late:
            (late if tags & LATE else early).append(meaning)
        uses = examples.setdefault((word, meaning), [])
        for x in sense.get("examples", []):
            dutch = re.sub(r"\s+", " ", x.get("text", "")).strip()
            english = re.sub(r"\s+", " ", x.get("english") or x.get("translation") or "").strip()
            if dutch and english and len(dutch) <= MAX_EXAMPLE_LEN and len(english) <= MAX_EXAMPLE_LEN and len(uses) < MAX_EXAMPLES and "\t" not in dutch + english:
                uses.append((dutch, english))
    if e.get("pos") in FUNCTION:
        function_words.add(word)
    meanings = (early + late)[:MAX_MEANINGS]
    if meanings:
        lemmas.setdefault(word, []).append((e.get("pos", ""), meanings))
    for f in e.get("forms", []):
        tags = set(f.get("tags", []))
        if tags & SKIP_FORM:
            continue
        add_form(f.get("form", ""), word, describe(tags), table_forms)

lines = ["# Dutch to English from the English Wiktionary (kaikki.org), CC BY-SA 4.0: see LICENSES.md.",
         "# =word pos meanings | >form lemma what; built by scripts/prepare_wiktionary_nl.py"]
for word in sorted(lemmas):
    for pos, meanings in lemmas[word]:
        lines.append(f"={word}\t{pos}\t{'|'.join(m.replace('|', '/') for m in meanings)}")
n_examples = 0
for word in sorted(lemmas):
    for pos, meanings in lemmas[word]:
        for meaning in meanings:
            for dutch, english in examples.get((word, meaning), []):
                lines.append(f"~{word}\t{meaning.replace('|', '/')}\t{dutch}\t{english}")
                n_examples += 1
kept = 0
for form in sorted(set(forms) | set(table_forms)):
    readings = forms.get(form, [])
    if not readings and form not in function_words:
        readings = table_forms.get(form, [])
    for lemma, what in [r for r in readings if r[0] in lemmas][:MAX_READINGS]:
        if True:
            lines.append(f">{form}\t{lemma}\t{what}")
            kept += 1
open(out, "w", encoding="utf-8").write("\n".join(lines) + "\n")
print(f"{len(lemmas)} words with meanings, {kept} forms, {n_examples} examples")
