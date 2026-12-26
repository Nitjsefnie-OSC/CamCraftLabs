"""Signs, ranges, values with a unit and code words in the right-to-left guides read from left to right (CamCraftLabs#768).

Provenance: our own code, from the behaviour that Unicode Standard Annex #9 (the bidirectional algorithm) gives digits, signs
and separators in text that goes from right to left: a browser shows "-0.375" as "0.375-", "X-" as "-X", "-90..90" as
"90..90-", "1–5" as "5–1", "0 / 0 / 90" as "90 / 0 / 0" and "0.5 mm" as "mm 0.5". For a machinist that is another value or
an unclear one. `<bdi dir="ltr">` keeps each such text together and in its own order.

What stays as the browser draws it: a number alone, a text that starts and ends with Latin letters or digits after them (G43
H1, X0 Y-21: the browser has these right), and the order of a list of plain numbers ("0.250, 0.170, 0.145": the first is on
the right, as in the rest of the sentence). In Hebrew a hyphen directly after a letter is the prefix of the word (ב-A0 is
"in A0"), not a minus.
"""

from __future__ import annotations

import re

import docs_lib as dl

LANGS = dl.RTL
LRM = "\u200e"
RTL = "\u0590-\u08ff\u200f\ufb1d-\ufdff\ufe70-\ufeff"  # Hebrew, Arabic, their signs and the right-to-left mark
LT, GT, OTHER = "\ue001", "\ue002", 0xE010  # one character for each HTML entity while the text is matched
SIGN = {lang: r"(?:\+/-|[-+\u2212\u00b1])" for lang in LANGS}
SIGN["he"] = r"(?:\+/-|[+\u2212\u00b1]|(?<![\u0590-\u05ff])-)"
NUMBER = r"(?:\d{1,3}(?: \d{3})+(?!\d)|\d+(?:[.,:]\d+)*)"
BETWEEN = r"(?:\.\.| ?/ ?| ?[x\u00d7] ?| ?[-+\u2212\u2013] ?)"  # -90..90, 1/8, 6 x 2, 3+1, 1–5
LETTER = "A-Za-z\u00b5\u00d8"
CODE_OR_TAG = re.compile(r"(<(pre|code|bdi)\b.*?</\2>|<[^>]*>)", re.S)
UNIT = r"(?:mm|cm|in|inch|inches|um|\u00b5m|deg|rpm|kW|W|MiB|GB|(?:mm|in|deg)/(?:min|s|rev))(?![\w/])"
# A number in a code mark with its unit, or with the other end of its range, outside the mark: `0.30` mm, `1`-`1000`.
CODE_NUMBER = rf"<code>(?=[^<]*\d)[^<{RTL}]*</code>"
JOINED = re.compile(rf"{CODE_NUMBER}(?:(?:\.\.|[-\u2013]| ?[/x\u00d7] ?){CODE_NUMBER})*(?: ?(?:{UNIT}|[%\u00b0]))?")
ENTITY = re.compile(r"&(?:#\d+|#[xX][0-9a-fA-F]+|\w+);")


def pattern(lang: str) -> re.Pattern[str]:
    """A text of LANG that has to stay in its own order. The groups say that it ends in Latin text."""
    sign = SIGN[lang]
    value = rf"{LRM}?{sign}?{LRM}?[#\u00a7]*{NUMBER}(?: ?%|\u00b0|\+(?![\w+]))?"  # also 1,000+: a thousand or more
    point = rf"[(\[]{value}(?:, ?{value}){{1,2}}[)\]]"
    row = rf"{value}(?:{BETWEEN}{value})*"
    signed = rf"(?=[\d.,{LRM} ]*[-\u2212\u00b1+]\d){value}(?:, ?{value})+"  # -0.5, 0.16: a point, also with no brackets
    axis = r"(?<![\d.,])[01], ?[01], ?[01](?![\d.,]*\d)"  # 1, 0, 0: a direction
    text = rf"{LT}?{LRM}?(?:{sign}{{1,2}}|/)?{LRM}?[{LETTER}](?:[^{RTL}]*[{LETTER}0-9])?"
    return re.compile(rf"{point}(?:{BETWEEN}{point})*|{signed}|{axis}|{row}(?: ?(?P<unit>{text}))?|(?P<end>{text})")


PATTERNS = {lang: pattern(lang) for lang in LANGS}
NUMBER_ONLY = re.compile(r"\d+(?:[.,:]\d+)*")
LATIN = re.compile(rf"[{LETTER}](?:[^{RTL}]*[{LETTER}0-9])?")


def spans(text: str) -> list[tuple[int, int]]:
    """The parts of TEXT between the letters of the language, cut where a run may not go on: at a bracket whose other half
    is not in the part, at the end of a sentence (not in a quoted English message), and before a count of the next word
    ("CCD030, 4 cuts")."""
    out = []
    for piece in re.finditer(rf"[^{RTL}]+", text):
        a, b = piece.span()
        cuts, opened = [], []
        for i in range(a, b):
            if text[i] in "([" + LT:
                opened.append(i)
            elif text[i] in ")]" + GT:
                cuts += [] if opened else [i]
                opened = opened[:-1]
        cuts += [i for i in opened if text[i] != LT]
        if not re.search(r"[a-z]{2,} [a-z]{2,} ", piece[0]):
            cuts += [m.start() + a for m in re.finditer(r"[.;](?= )", piece[0])]
        if b < len(text) and (m := re.search(rf"[{LETTER}].*(,) \d+ $", piece[0], re.S)):
            cuts.append(m.start(1) + a)
        for cut in sorted(cuts):
            out.append((a, cut))
            a = cut + 1
        out.append((a, b))
    return out


def tail(text: str, start: int, end: int, stop: int) -> int:
    """The end of the run TEXT[START:END] with what belongs to it: X+, X-, "Import…", the `)` of a `(` in it, 115"."""
    while end < stop:
        run, c, after = text[start:end], text[end], text[end + 1:end + 2]
        opened = {")": "(", "]": "[", GT: LT}.get(c)
        if opened:
            if run.count(opened) <= run.count(c):
                break
        elif c == '"':  # the inch mark, not the end of a quotation
            if not run[-1].isdigit() or text.count('"') != 1:
                break
        elif c == "-":  # 5-<word> is a compound of the language
            if re.match(rf"[{RTL}{LETTER}0-9]", after):
                break
        elif text[end:end + 3] == "...":
            end += 2
        elif c not in "+\u2212%\u00b0\u2026":
            break
        end += 1
    return end


def balanced(run: str) -> int:
    """How much of RUN stands before a bracket whose other half is outside it: all of it when there is none."""
    opened: list[int] = []
    for i, c in enumerate(run):
        if c in "([":
            opened.append(i)
        elif c in ")]":
            if not opened:
                return len(run[:i].rstrip())
            opened.pop()
    return len(run[:opened[0]].rstrip()) if opened else len(run)


def isolate(text: str, lang: str) -> str:
    """TEXT, which has no tag, with each run marked."""
    entities = ENTITY.findall(text)
    if len(entities) > 0x1000 or re.search("[\ue000-\uf8ff]", text):
        raise dl.DocsError("a text with characters of the private use area, or with too many entities")
    quote = "&quot;" if "&quot;" in entities else '"'
    known = {"&lt;": LT, "&gt;": GT, "&quot;": '"'}
    text = ENTITY.sub(lambda m: known.get(m[0]) or chr(OTHER + entities.index(m[0])), text)
    out, at = [], 0
    parts = spans(text)
    for i, (a, b) in enumerate(parts):
        # Two Latin texts with only a cut between them would run together again: mark these too.
        near = (i > 0 and parts[i - 1][1] == a - 1) or (i + 1 < len(parts) and parts[i + 1][0] == b + 1)
        while m := PATTERNS[lang].search(text, a, b):
            a = tail(text, m.start(), m.end(), b) if m["end"] or m["unit"] else m.end()
            keep = balanced(text[m.start():a])
            near = near or m.start() + keep < a
            a = m.start() + (keep or 1)
            run = text[m.start():a]
            plain = NUMBER_ONLY.fullmatch(run) or (not near and LATIN.fullmatch(run))
            out += [text[at:m.start()], run if plain else f"\ue003{run}\ue004"]
            at = a
    done = "".join([*out, text[at:]])
    done = done.replace('"', quote).replace(LT, "&lt;").replace(GT, "&gt;")
    done = re.sub("[\ue010-\uf00f]", lambda m: entities[ord(m[0]) - OTHER], done)
    return done.replace("\ue003", '<bdi dir="ltr">').replace("\ue004", "</bdi>")


def put(html: str, lang: str) -> str:
    """HTML in LANG with its signs in place; code is left to right by the style and stays as it is."""
    if lang not in LANGS:
        return html
    html = JOINED.sub(lambda m: m[0] if m[0].endswith("</code>") and m[0].count("<code>") == 1
                      else f'<bdi dir="ltr">{m[0]}</bdi>', html)
    out, at = [], 0
    for m in CODE_OR_TAG.finditer(html):
        out += [isolate(html[at:m.start()], lang), m[0]]
        at = m.end()
    return "".join([*out, isolate(html[at:], lang)])
